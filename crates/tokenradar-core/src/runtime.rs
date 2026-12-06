//! Starts and stops the living core: watcher, indexers, live sessions and retention.
//!
//! The core runs on its own named threads rather than on an async runtime (ADR-027); the
//! indexer and the store are blocking code, and plain threads make shutdown easy to verify.
//!
//! ```text
//!  notify ──► core-watch ──(dirty transcripts)──► core-index-<account> ──► store-writer
//!               │  ▲                                    │
//!               │  └──────────(indexed)─────────────────┘
//!               ├─ live-session trackers, credentials mtime
//!               └─ timers: debounce, hot files, liveness, safety scan
//!               └─ live sessions, credentials ──► core-limits ◄── core-api-<account> (S2)
//!  every thread ──► EventBus ──► app
//! ```
//!
//! `core-limits` owns the [`LimitEngine`]: it fuses observations, detects resets and publishes
//! [`CoreEvent::LimitsUpdated`] when the panel would look different. Each account has a
//! `core-api-<id>` poller that only sends requests with the user's consent (ADR-006).
//!
//! The statusline bridge (Step 07): `core-ipc` serves the CLI over a named pipe and turns
//! statusline pushes into observations for `core-limits`, which also imports the spool the
//! CLI wrote while the app was closed (at start and every five minutes).
//!
//! Start-up order (architecture §2): the watcher starts at once; the first full scan waits
//! [`Timings::startup_delay`] so the tray and IPC come up first.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime};

use serde::Serialize;
use specta::Type;

use tokenradar_i18n::Locale;

use crate::attribution;
use crate::calibration::{self, Calibration, CalibrationStatus};
use crate::clock::{LocalClock, SystemClock};
use crate::domain::{AccountId, AccountSpec, LimitObservation, Provider, Timestamp};
use crate::events::{CoreEvent, DriftSource, EventBus, Subscription};
use crate::indexer::{
    self, IndexEvent, IndexMilestone, IndexProgress, IndexReport, Indexer, IndexerConfig,
    RetentionScheduler,
};
use crate::limits::{
    AccountMeta, IndexState, LimitEngine, LimitEvent, PanelSnapshot, SchemaDriftView, VisibleKey,
};
use crate::live_sessions::{self, LiveSession, LiveSessionTracker};
use crate::notifier::{self, DigestState, Fired, Notifier, NotifyPrefs, Outcome, Period};
use crate::pricing::{Pricing, UNPRICED_LOOKBACK_MS};
use crate::providers::claude::credentials::{self, CREDENTIALS_FILE};
use crate::providers::claude::usage_api::{
    HttpTransport, PollInputs, PollUpdate, PollerMsg, UsageApiPoller,
};
use crate::providers::claude::{AccountDescriptor, PROJECTS_DIR, classify_path};
use crate::queries::{self, LocalZone, QueryContext, TimeRange};
use crate::statusline::spool;
use crate::store::{Store, StoreError};
use crate::terminal_font::TerminalKind;
use crate::watcher::{self, Debouncer, FsSignal, FsWatcher, HotFiles, Stamp};

mod bridge;

pub use bridge::IpcConfig;

/// How long shutdown waits for the threads by default (Step 05 acceptance: exit within 2 s).
pub const SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(2);

/// How often liveness is re-checked while sessions are listed. Exits that remove the file are
/// seen at once through the watcher; this only catches crashes that leave the file behind.
pub const LIVENESS_INTERVAL: Duration = Duration::from_secs(15);

/// The panel snapshot is rebuilt at most this often; statusline calls can arrive every second.
pub const LIMITS_REBUILD_GAP: Duration = Duration::from_secs(2);
/// Attribution of the open window is redone at most this often, and only after new data.
/// A summary that could not be built yet is tried again after this long.
const DIGEST_RETRY_MS: i64 = 15 * 60_000;
/// Without an open weekly window to schedule from, the summaries are looked at again after
/// this long (a reset event also triggers a look).
const DIGEST_FALLBACK_MS: i64 = 6 * 3_600_000;
const ATTRIBUTION_GAP: Duration =
    Duration::from_millis(attribution::LIVE_REFRESH_MS.unsigned_abs());
/// A repeated statusline payload (live refresh of an idle session, Step 12r) rebuilds the
/// snapshot at most this often, so "last seen" keeps moving without a rebuild per tick.
pub const REPEAT_REBUILD_GAP: Duration = Duration::from_mins(1);

#[derive(Debug, thiserror::Error)]
pub enum RuntimeError {
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error("could not start a core thread: {0}")]
    Thread(#[from] std::io::Error),
    #[error("could not start the file watcher: {0}")]
    Watch(#[from] notify::Error),
}

/// Timers, all overridable for tests.
#[derive(Debug, Clone)]
pub struct Timings {
    pub debounce: Duration,
    pub startup_delay: Duration,
    pub hot_interval: Duration,
    pub hot_ttl: Duration,
    pub liveness_interval: Duration,
    pub safety_scan: Duration,
    /// Delay of the first calibration after start; later ones follow every
    /// [`calibration::RECOMPUTE_INTERVAL`].
    pub calibration_delay: Duration,
}

impl Default for Timings {
    fn default() -> Self {
        Self {
            debounce: watcher::DEBOUNCE,
            startup_delay: Duration::from_secs(2),
            hot_interval: watcher::HOT_INTERVAL,
            hot_ttl: watcher::HOT_TTL,
            liveness_interval: LIVENESS_INTERVAL,
            safety_scan: watcher::SAFETY_SCAN,
            calibration_delay: Duration::from_secs(30),
        }
    }
}

#[derive(Debug, Clone)]
pub struct CoreConfig {
    pub db_path: PathBuf,
    /// Claude Code config directories to track, e.g. from [`crate::providers::claude::discover`].
    pub accounts: Vec<AccountDescriptor>,
    pub timings: Timings,
    pub indexer: IndexerConfig,
    /// Raw-event retention in days; `None` disables the daily job.
    pub retention_days: Option<u32>,
    /// The user allowed the OAuth usage API (see [`crate::config::AppConfig::api_consent_granted`]).
    /// Without it no request is ever sent and the token is never read.
    pub api_consent: bool,
    /// Serve the CLI; `None` runs without IPC (tests, headless tools).
    pub ipc: Option<IpcConfig>,
    /// Statusline spool to import (see [`crate::paths::Paths::spool_dir`]); `None` skips it.
    pub spool_dir: Option<PathBuf>,
    /// Desktop notifications; `None` runs without the notifier (tests, headless tools).
    pub notify: Option<NotifySetup>,
}

/// What the notifier starts with; later changes arrive through [`CoreHandle`].
#[derive(Clone)]
pub struct NotifySetup {
    pub prefs: NotifyPrefs,
    pub locale: Locale,
    /// The user's wall clock, for quiet hours and weekday texts.
    pub clock: Arc<dyn LocalClock>,
    /// The user's time zone, for the summaries' local days and times (Step 17b).
    pub zone: Arc<dyn LocalZone>,
}

impl std::fmt::Debug for NotifySetup {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NotifySetup")
            .field("prefs", &self.prefs)
            .field("locale", &self.locale)
            .finish_non_exhaustive()
    }
}

impl CoreConfig {
    pub fn new(db_path: PathBuf, accounts: Vec<AccountDescriptor>) -> Self {
        Self {
            db_path,
            accounts,
            timings: Timings::default(),
            indexer: IndexerConfig::default(),
            retention_days: Some(indexer::DEFAULT_KEEP_DAYS),
            api_consent: false,
            ipc: None,
            spool_dir: None,
            notify: None,
        }
    }
}

/// A snapshot of the runtime's state; what a subscriber reloads after [`crate::events::Delivery::Resync`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Type)]
pub struct CoreStatus {
    pub live_sessions: Vec<LiveSession>,
    /// End of the last indexing pass that stored something, or of the first full scan.
    pub last_indexed_at: Option<Timestamp>,
    /// The first full scan of every account finished.
    pub initial_scan_done: bool,
    /// Incremental passes since start (diagnostics).
    pub incremental_passes: u64,
    /// The latest panel view model; `None` until the limit engine has built one.
    pub limits: Option<PanelSnapshot>,
    /// The first scan's latest progress; cleared when every account finished it.
    pub index_progress: Option<IndexProgress>,
    /// Some account reached [`IndexMilestone::RecentReady`] in its first scan.
    pub recent_ready: bool,
    /// Unusable records seen since start.
    pub schema_drift: Option<SchemaDriftView>,
    /// Models without a price entry: used in the last week as of start, or seen since.
    pub unpriced_models: BTreeSet<String>,
    /// Terminals statusline calls came from since start, in order of kind (Step 12o).
    pub terminals: Vec<TerminalKind>,
    /// The terminal of the latest statusline call.
    pub last_terminal: Option<TerminalKind>,
    /// Latest calibrations of every account (Step 13).
    pub calibrations: Vec<CalibrationStatus>,
}

impl CoreStatus {
    pub(crate) fn saw_terminal(&mut self, kind: TerminalKind) {
        self.last_terminal = Some(kind);
        if let Err(at) = self.terminals.binary_search(&kind) {
            self.terminals.insert(at, kind);
        }
    }

    /// The panel's view model with the indexing state as of now. The limit engine copies that
    /// state only when it rebuilds, which a long first scan does not trigger.
    pub fn panel_snapshot(&self) -> Option<PanelSnapshot> {
        let mut snapshot = self.limits.clone()?;
        snapshot.index_state = self.index_state();
        Some(snapshot)
    }

    fn index_state(&self) -> IndexState {
        IndexState {
            initial_scan_done: self.initial_scan_done,
            last_indexed_at: self.last_indexed_at,
            progress: self.index_progress,
            recent_ready: self.recent_ready,
            drift: self.schema_drift,
            unpriced_models: self.unpriced_models.iter().cloned().collect(),
        }
    }
}

/// Entry point.
pub struct CoreRuntime;

impl CoreRuntime {
    /// Opens the store and starts every core thread. Returns quickly; indexing starts after
    /// [`Timings::startup_delay`].
    #[allow(clippy::too_many_lines)] // one linear wiring of every core thread, in start order
    pub fn start(config: &CoreConfig) -> Result<CoreHandle, RuntimeError> {
        let store = Store::open(&config.db_path)?;
        // Before the limit engine reads any cost. A no-op unless this build carries a new price
        // table; a failure only leaves the old costs in place until the next start.
        if let Err(error) = store.writer().reprice_if_table_changed() {
            tracing::warn!(%error, "could not re-price stored events");
        }
        let bus = EventBus::default();
        let status = Arc::new(Mutex::new(CoreStatus::default()));
        let cancel = Arc::new(AtomicBool::new(false));
        let (watch_tx, watch_rx) = mpsc::channel::<WatchMsg>();
        let (limits_tx, limits_rx) = mpsc::channel::<LimitsMsg>();
        let mut threads = Vec::new();
        let mut metas = Vec::new();
        let mut pollers = Vec::new();

        let mut watched = Vec::new();
        let mut index_txs = Vec::new();
        let pending_initial = Arc::new(std::sync::atomic::AtomicUsize::new(config.accounts.len()));
        if config.accounts.is_empty() {
            lock(&status).initial_scan_done = true;
        }
        for desc in &config.accounts {
            let meta = register_account(&store, desc)?;
            let account = meta.id;
            metas.push(meta);
            let (thread, link) = spawn_poller(
                account,
                desc.config_dir.clone(),
                config.api_consent,
                &cancel,
                limits_tx.clone(),
            )?;
            threads.push(thread);
            pollers.push(link);
            let mut indexer = Indexer::new(
                store.clone(),
                account,
                &desc.config_dir,
                config.indexer.clone(),
            );
            indexer.set_cancel(cancel.clone());
            let (tx, rx) = mpsc::channel::<IndexCmd>();
            let ctx = IndexCtx {
                account,
                indexer,
                bus: bus.clone(),
                status: status.clone(),
                watch_tx: watch_tx.clone(),
                limits_tx: limits_tx.clone(),
                startup_delay: config.timings.startup_delay,
                pending_initial: pending_initial.clone(),
            };
            threads.push(spawn(&format!("core-index-{account}"), move || {
                index_loop(ctx, &rx);
            })?);
            index_txs.push(tx.clone());
            watched.push(AccountWatch::new(
                account,
                &desc.config_dir,
                store.clone(),
                tx,
            ));
        }

        // Stand-in costs from before this start still shape this week's numbers.
        lock(&status).unpriced_models = unpriced_recently(&store, &metas, Timestamp::now());

        let account_dirs: Vec<(AccountId, PathBuf)> = metas
            .iter()
            .zip(&config.accounts)
            .map(|(m, d)| (m.id, d.config_dir.clone()))
            .collect();
        let engine = LimitEngine::new(store.clone(), metas, config.api_consent, Timestamp::now())?;
        let setup = config.notify.clone();
        let digest_zone = setup.as_ref().map(|s| Arc::clone(&s.zone));
        let (limits_bus, limits_status, limits_store) =
            (bus.clone(), status.clone(), store.clone());
        let (spool_dir, limits_dirs) = (config.spool_dir.clone(), account_dirs.clone());
        let calibration_delay = config.timings.calibration_delay;
        threads.push(spawn("core-limits", move || {
            // Built here: the notifier's Fluent bundle cannot move between threads.
            let notifier = setup.map(|s| start_notifier(&limits_store, &s, Timestamp::now()));
            let ctx = LimitsCtx {
                engine,
                notifier,
                pollers,
                bus: limits_bus,
                status: limits_status,
                store: limits_store,
                spool_dir,
                account_dirs: limits_dirs,
                repeat_built: None,
                calibration: CalibrationState::default(),
                digest_zone,
                next_digest: None,
            };
            limits_loop(ctx, &limits_rx, calibration_delay);
        })?);

        let mut ipc_stop = None;
        if let Some(ipc) = &config.ipc {
            let handler = bridge::CoreIpc {
                limits_tx: limits_tx.clone(),
                status: status.clone(),
                accounts: account_dirs,
                store: store.clone(),
                last_push: Mutex::default(),
                git: crate::statusline::git_status::GitStatusCache::default(),
            };
            let (tx, thread) = spawn_ipc(ipc, handler)?;
            ipc_stop = Some(tx);
            threads.push(thread);
        }

        let fs = FsWatcher::new(watch_tx.clone(), WatchMsg::Fs)?;
        let ctx = WatchCtx {
            accounts: watched,
            fs,
            limits_tx: limits_tx.clone(),
            bus: bus.clone(),
            status: status.clone(),
            timings: config.timings.clone(),
        };
        threads.push(spawn("core-watch", move || watch_loop(ctx, &watch_rx))?);

        let retention = match config.retention_days {
            Some(days) => Some(RetentionScheduler::spawn(
                store.clone(),
                days,
                indexer::CHECK_EVERY,
            )?),
            None => None,
        };

        Ok(CoreHandle {
            store,
            bus,
            status,
            cancel,
            watch_tx,
            limits_tx,
            index_txs,
            threads,
            retention,
            ipc_stop,
        })
    }
}

/// The notifier with what `notification_log` and the mute in `kv` remember.
fn start_notifier(store: &Store, setup: &NotifySetup, now: Timestamp) -> Notifier {
    let since = now.saturating_sub_millis(notifier::HISTORY_MS);
    let history: Vec<Fired> = store
        .notifications_since(since)
        .unwrap_or_else(|error| {
            // Without history a threshold may be announced once more; not worth failing for.
            tracing::warn!(%error, "could not read the notification log");
            Vec::new()
        })
        .iter()
        .filter_map(|(rule, key, at)| Fired::parse(rule, key, *at))
        .collect();
    let muted_until = store
        .kv_get(notifier::KV_MUTED_UNTIL)
        .ok()
        .flatten()
        .and_then(|v| v.parse().ok())
        .map(Timestamp::from_millis);
    Notifier::new(
        setup.prefs.clone(),
        setup.locale,
        Arc::clone(&setup.clock),
        history,
        muted_until,
    )
}

/// Starts `core-ipc`. A pipe that cannot be created (another instance owns it) is logged;
/// the app keeps running and the CLI spools instead.
#[cfg(windows)]
fn spawn_ipc(
    ipc: &IpcConfig,
    handler: bridge::CoreIpc,
) -> std::io::Result<(tokio::sync::oneshot::Sender<()>, JoinHandle<()>)> {
    use crate::ipc::server::{self, ServerConfig};

    let (tx, rx) = tokio::sync::oneshot::channel();
    let config = ServerConfig::new(ipc.pipe_name.clone(), ipc.server_id.clone());
    let thread = spawn("core-ipc", move || {
        server::run(&config, Arc::new(handler), rx, |ready| {
            if let Err(error) = ready {
                tracing::warn!(%error, "could not start the IPC server");
            }
        });
    })?;
    Ok((tx, thread))
}

/// IPC is Windows-only until Step 21.
#[cfg(not(windows))]
fn spawn_ipc(
    _ipc: &IpcConfig,
    _handler: bridge::CoreIpc,
) -> std::io::Result<(tokio::sync::oneshot::Sender<()>, JoinHandle<()>)> {
    let (tx, _rx) = tokio::sync::oneshot::channel();
    Ok((tx, spawn("core-ipc", || {})?))
}

/// Handle to a running core. Dropping it without [`CoreHandle::shutdown`] also stops the
/// threads, but without a time limit.
pub struct CoreHandle {
    store: Store,
    bus: EventBus,
    status: Arc<Mutex<CoreStatus>>,
    cancel: Arc<AtomicBool>,
    watch_tx: mpsc::Sender<WatchMsg>,
    limits_tx: mpsc::Sender<LimitsMsg>,
    index_txs: Vec<mpsc::Sender<IndexCmd>>,
    threads: Vec<JoinHandle<()>>,
    retention: Option<RetentionScheduler>,
    /// Stops `core-ipc`; dropping it does too.
    ipc_stop: Option<tokio::sync::oneshot::Sender<()>>,
}

/// What [`CoreHandle::shutdown`] managed to stop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShutdownReport {
    pub joined: usize,
    /// Names of threads still running when the timeout passed. They are detached.
    pub timed_out: Vec<String>,
}

impl CoreHandle {
    pub fn subscribe(&self) -> Subscription {
        self.bus.subscribe()
    }

    /// Read access for queries. Writes go through the core's own threads.
    pub fn store(&self) -> &Store {
        &self.store
    }

    pub fn status(&self) -> CoreStatus {
        lock(&self.status).clone()
    }

    /// Feeds a limit reading into the engine, e.g. from the statusline bridge (Step 07).
    pub fn ingest_limit(&self, obs: LimitObservation) {
        let _ = self.limits_tx.send(LimitsMsg::Observe(obs));
    }

    /// The panel opened: the usage API refreshes data older than 60 s (with consent).
    pub fn panel_opened(&self) {
        let _ = self.limits_tx.send(LimitsMsg::PanelOpened);
    }

    /// Grants or withdraws consent for the usage API at runtime (settings, Step 11).
    pub fn set_api_consent(&self, granted: bool) {
        let _ = self.limits_tx.send(LimitsMsg::Consent(granted));
    }

    /// New notification settings; they apply from the next snapshot.
    pub fn set_notify_prefs(&self, prefs: NotifyPrefs) {
        let _ = self.limits_tx.send(LimitsMsg::NotifyPrefs(Box::new(prefs)));
    }

    /// The language of later notifications.
    pub fn set_notify_locale(&self, locale: Locale) {
        let _ = self.limits_tx.send(LimitsMsg::NotifyLocale(locale));
    }

    /// Notifications are muted until then (`None`: not muted). The caller keeps the value in
    /// `kv` under [`notifier::KV_MUTED_UNTIL`], where the notifier finds it after a restart.
    pub fn set_muted_until(&self, until: Option<Timestamp>) {
        let _ = self.limits_tx.send(LimitsMsg::Muted(until));
    }

    /// Raw-event retention from the next daily run on. No effect if retention is disabled.
    pub fn set_retention_days(&self, days: u32) {
        if let Some(retention) = &self.retention {
            retention.set_keep_days(days);
        }
    }

    /// Stops every core thread and waits up to `timeout`. An indexing pass in progress stops
    /// after its current file; what it stored stays consistent.
    pub fn shutdown(mut self, timeout: Duration) -> ShutdownReport {
        self.stop_all(timeout)
    }

    fn stop_all(&mut self, timeout: Duration) -> ShutdownReport {
        // `None`: wait as long as it takes (drop without an explicit shutdown).
        let deadline = Instant::now().checked_add(timeout);
        self.cancel.store(true, Ordering::Relaxed);
        let _ = self.watch_tx.send(WatchMsg::Stop);
        let _ = self.limits_tx.send(LimitsMsg::Stop);
        if let Some(tx) = self.ipc_stop.take() {
            let _ = tx.send(());
        }
        for tx in self.index_txs.drain(..) {
            let _ = tx.send(IndexCmd::Stop);
        }
        while deadline.is_none_or(|d| Instant::now() < d)
            && self.threads.iter().any(|t| !t.is_finished())
        {
            thread::sleep(Duration::from_millis(5));
        }
        let mut report = ShutdownReport {
            joined: 0,
            timed_out: Vec::new(),
        };
        for t in self.threads.drain(..) {
            if t.is_finished() {
                let _ = t.join();
                report.joined += 1;
            } else {
                report
                    .timed_out
                    .push(t.thread().name().unwrap_or("?").to_owned());
            }
        }
        // Joins the retention thread; its wait wakes as soon as its channel closes.
        if self.retention.take().is_some() {
            report.joined += 1;
        }
        if !report.timed_out.is_empty() {
            tracing::warn!(threads = ?report.timed_out, "core threads did not stop in time");
        }
        report
    }
}

impl Drop for CoreHandle {
    fn drop(&mut self) {
        if !self.threads.is_empty() {
            self.stop_all(Duration::MAX);
        }
    }
}

/// Upserts a discovered account with its plan. Plan metadata needs no consent: the token
/// fields are never deserialized.
fn register_account(store: &Store, desc: &AccountDescriptor) -> Result<AccountMeta, StoreError> {
    let plan = credentials::read_plan(&desc.config_dir).unwrap_or_default();
    let id = store.writer().upsert_account(AccountSpec {
        provider: Provider::Claude,
        label: desc.label.clone(),
        config_dir: desc.config_dir.to_string_lossy().into_owned(),
        plan: plan.subscription_type.clone(),
        tier: plan.rate_limit_tier.clone(),
        environment: "native".into(),
    })?;
    record_plan(store, id, &plan);
    Ok(AccountMeta {
        id,
        label: desc.label.clone(),
        plan: plan.subscription_type,
        tier: plan.rate_limit_tier,
    })
}

/// Remembers a plan change for the capacity history (Step 18n); a failure only loses the mark.
fn record_plan(store: &Store, account: AccountId, plan: &credentials::PlanInfo) {
    if let Err(error) = store.writer().record_plan(
        account,
        plan.subscription_type.clone(),
        plan.rate_limit_tier.clone(),
        Timestamp::now(),
    ) {
        tracing::warn!(%error, "could not record the plan");
    }
}

/// Starts `core-api-<account>`. It idles on its channel until consent and a due request.
fn spawn_poller(
    account: AccountId,
    config_dir: PathBuf,
    consent: bool,
    cancel: &Arc<AtomicBool>,
    out: mpsc::Sender<LimitsMsg>,
) -> std::io::Result<(JoinHandle<()>, PollerLink)> {
    let (tx, rx) = mpsc::channel::<PollerMsg>();
    let poller = UsageApiPoller::new(
        account,
        config_dir.clone(),
        consent,
        HttpTransport::with_cancel(cancel.clone()),
        SystemClock,
    );
    let thread = spawn(&format!("core-api-{account}"), move || {
        poller.run(&rx, |update| {
            let _ = out.send(LimitsMsg::Poll(Box::new(update)));
        });
    })?;
    let link = PollerLink {
        account,
        config_dir,
        tx,
        sent: None,
    };
    Ok((thread, link))
}

fn spawn(name: &str, f: impl FnOnce() + Send + 'static) -> std::io::Result<JoinHandle<()>> {
    thread::Builder::new().name(name.to_owned()).spawn(f)
}

fn lock(status: &Mutex<CoreStatus>) -> std::sync::MutexGuard<'_, CoreStatus> {
    status.lock().unwrap_or_else(PoisonError::into_inner)
}

// ---------------------------------------------------------------------------------------------
// Index thread
// ---------------------------------------------------------------------------------------------

enum IndexCmd {
    Files(Vec<PathBuf>),
    FullScan,
    Stop,
}

/// Work queued while a pass runs; merged so a burst becomes one pass.
#[derive(Default)]
struct Pending {
    full: bool,
    files: HashSet<PathBuf>,
}

impl Pending {
    /// Returns `false` for [`IndexCmd::Stop`].
    fn merge(&mut self, cmd: IndexCmd) -> bool {
        match cmd {
            IndexCmd::Files(files) => self.files.extend(files),
            IndexCmd::FullScan => self.full = true,
            IndexCmd::Stop => return false,
        }
        true
    }

    fn is_empty(&self) -> bool {
        !self.full && self.files.is_empty()
    }
}

struct IndexCtx {
    account: AccountId,
    indexer: Indexer,
    bus: EventBus,
    status: Arc<Mutex<CoreStatus>>,
    watch_tx: mpsc::Sender<WatchMsg>,
    limits_tx: mpsc::Sender<LimitsMsg>,
    startup_delay: Duration,
    pending_initial: Arc<std::sync::atomic::AtomicUsize>,
}

fn index_loop(mut ctx: IndexCtx, rx: &mpsc::Receiver<IndexCmd>) {
    let mut pending = Pending {
        full: true, // the initial scan
        files: HashSet::new(),
    };
    // Start-up delay: collect work, but run nothing yet.
    let start = Instant::now() + ctx.startup_delay;
    loop {
        let left = start.saturating_duration_since(Instant::now());
        if left.is_zero() {
            break;
        }
        match rx.recv_timeout(left) {
            Ok(cmd) => {
                if !pending.merge(cmd) {
                    return;
                }
            }
            Err(RecvTimeoutError::Timeout) => break,
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }

    let mut initial = true;
    loop {
        // Drain whatever else arrived so a burst is one pass.
        loop {
            match rx.try_recv() {
                Ok(cmd) => {
                    if !pending.merge(cmd) {
                        return;
                    }
                }
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => return,
            }
        }
        if !pending.is_empty() {
            let work = std::mem::take(&mut pending);
            run_pass(&mut ctx, work, initial);
            initial = false;
        }
        match rx.recv() {
            Ok(cmd) => {
                if !pending.merge(cmd) {
                    return;
                }
            }
            Err(_) => return,
        }
    }
}

fn run_pass(ctx: &mut IndexCtx, work: Pending, initial: bool) {
    let account = ctx.account;
    let bus = ctx.bus.clone();
    let full = work.full;
    let status = Arc::clone(&ctx.status);
    let mut on_event = |e: IndexEvent| match e {
        // Progress is for long scans; incremental passes would only add noise.
        IndexEvent::Progress(progress) if full => {
            if initial {
                lock(&status).index_progress = Some(progress);
            }
            bus.publish(CoreEvent::IndexProgress { account, progress });
        }
        IndexEvent::Milestone(milestone) if initial => {
            if milestone == IndexMilestone::RecentReady {
                lock(&status).recent_ready = true;
            }
            bus.publish(CoreEvent::IndexMilestone { account, milestone });
        }
        _ => {}
    };
    let result = if full {
        // A full scan also covers every queued file.
        ctx.indexer.full_scan(&mut on_event)
    } else {
        let files: Vec<PathBuf> = work.files.into_iter().collect();
        ctx.indexer.index_files(&files, &mut on_event)
    };
    let report = match result {
        Ok(report) => report,
        Err(error) => {
            tracing::warn!(%error, account = %account, "indexing pass failed; the next one retries");
            if initial {
                finish_initial(ctx);
            }
            return;
        }
    };
    tracing::debug!(
        account = %account,
        full,
        files = report.files_indexed,
        inserted = report.events.inserted,
        updated = report.events.updated,
        "indexing pass"
    );
    publish_report(ctx, &report, initial);
    {
        let mut status = lock(&ctx.status);
        if !full {
            status.incremental_passes += 1;
        }
        if initial || !report.sessions.is_empty() {
            status.last_indexed_at = Some(Timestamp::now());
        }
    }
    if initial && !report.cancelled {
        finish_initial(ctx);
    }
    if !report.sessions.is_empty() {
        let _ = ctx.watch_tx.send(WatchMsg::Indexed);
        let _ = ctx.limits_tx.send(LimitsMsg::Indexed);
    }
}

/// Models used within [`UNPRICED_LOOKBACK_MS`] that the price table does not know.
fn unpriced_recently(store: &Store, accounts: &[AccountMeta], now: Timestamp) -> BTreeSet<String> {
    let since = now.saturating_sub_millis(UNPRICED_LOOKBACK_MS);
    let mut names = Vec::new();
    for account in accounts {
        match store.models_used_since(account.id, since) {
            Ok(used) => names.extend(used),
            Err(error) => tracing::warn!(%error, "could not list the models used recently"),
        }
    }
    Pricing::claude().unpriced(names).into_iter().collect()
}

fn publish_report(ctx: &IndexCtx, report: &IndexReport, initial: bool) {
    if !report.unpriced_models.is_empty() {
        // The pass ends with `LimitsMsg::Indexed`; the rebuilt snapshot carries the names.
        lock(&ctx.status)
            .unpriced_models
            .extend(report.unpriced_models.iter().cloned());
    }
    let p = &report.parse;
    let unknown = p.unknown() + p.prefilter_misses + p.oversized_suspect;
    if unknown > 0 {
        let mut status = lock(&ctx.status);
        let total = status.schema_drift.map_or(0, |d| d.unknown_count) + unknown;
        status.schema_drift = Some(SchemaDriftView {
            unknown_count: total,
            last_at: Timestamp::now(),
        });
        drop(status);
        ctx.bus.publish(CoreEvent::SchemaDrift {
            source: DriftSource::ClaudeJsonl,
            unknown_count: unknown,
        });
    }
    // After the first scan every view reloads anyway (`Complete`); listing thousands of
    // sessions here would only cost memory.
    if !initial && let Some((from_ts, to_ts)) = report.ts_range {
        ctx.bus.publish(CoreEvent::UsageAppended {
            account: ctx.account,
            sessions: report.sessions.iter().copied().collect(),
            from_ts,
            to_ts,
        });
    }
}

fn finish_initial(ctx: &IndexCtx) {
    ctx.bus.publish(CoreEvent::IndexMilestone {
        account: ctx.account,
        milestone: IndexMilestone::Complete,
    });
    if ctx.pending_initial.fetch_sub(1, Ordering::AcqRel) == 1 {
        let mut status = lock(&ctx.status);
        status.initial_scan_done = true;
        status.index_progress = None;
        drop(status);
        let _ = ctx.limits_tx.send(LimitsMsg::Indexed);
    }
}

// ---------------------------------------------------------------------------------------------
// Watch thread
// ---------------------------------------------------------------------------------------------

enum WatchMsg {
    Fs(FsSignal),
    /// An index pass stored events; live sessions may now map to indexed sessions.
    Indexed,
    Stop,
}

struct AccountWatch {
    account: AccountId,
    config_dir: PathBuf,
    projects_dir: PathBuf,
    tracker: LiveSessionTracker,
    credentials_mtime: Option<SystemTime>,
    index_tx: mpsc::Sender<IndexCmd>,
}

impl AccountWatch {
    fn new(
        account: AccountId,
        config_dir: &Path,
        store: Store,
        index_tx: mpsc::Sender<IndexCmd>,
    ) -> Self {
        Self {
            account,
            config_dir: config_dir.to_path_buf(),
            projects_dir: config_dir.join(PROJECTS_DIR),
            tracker: LiveSessionTracker::new(account, config_dir, store),
            credentials_mtime: credentials_mtime(config_dir),
            index_tx,
        }
    }

    fn sessions_dir(&self) -> &Path {
        self.tracker.sessions_dir()
    }

    fn ensure_watches(&self, fs: &mut FsWatcher) {
        // Non-recursive on the config dir: the credentials file and the creation of
        // `projects/` or `sessions/` when Claude Code runs for the first time.
        fs.ensure(&self.config_dir, false);
        fs.ensure(&self.projects_dir, true);
        fs.ensure(self.sessions_dir(), false);
    }

    fn is_credentials(&self, path: &Path) -> bool {
        path.parent() == Some(self.config_dir.as_path())
            && path.file_name().is_some_and(|n| {
                if cfg!(windows) {
                    n.eq_ignore_ascii_case(CREDENTIALS_FILE)
                } else {
                    n == CREDENTIALS_FILE
                }
            })
    }

    /// Publishes [`CoreEvent::CredentialsChanged`] when the modification time moved, and
    /// tells the limit thread: a stale API token may have been renewed.
    fn check_credentials(&mut self, bus: &EventBus, limits_tx: &mpsc::Sender<LimitsMsg>) {
        let mtime = credentials_mtime(&self.config_dir);
        if mtime != self.credentials_mtime {
            self.credentials_mtime = mtime;
            bus.publish(CoreEvent::CredentialsChanged {
                account: self.account,
            });
            let _ = limits_tx.send(LimitsMsg::CredentialsChanged(self.account));
        }
    }
}

/// Metadata only: the file is never opened.
fn credentials_mtime(config_dir: &Path) -> Option<SystemTime> {
    std::fs::metadata(config_dir.join(CREDENTIALS_FILE))
        .and_then(|m| m.modified())
        .ok()
}

struct WatchCtx {
    accounts: Vec<AccountWatch>,
    fs: FsWatcher,
    limits_tx: mpsc::Sender<LimitsMsg>,
    bus: EventBus,
    status: Arc<Mutex<CoreStatus>>,
    timings: Timings,
}

impl WatchCtx {
    /// Refreshes every tracker and publishes the combined list if anything changed.
    fn refresh_live(&mut self) {
        let mut changed = false;
        for a in &mut self.accounts {
            changed |= a.tracker.refresh();
        }
        if changed {
            let all: Vec<LiveSession> = self
                .accounts
                .iter()
                .flat_map(|a| a.tracker.sessions().iter().cloned())
                .collect();
            lock(&self.status).live_sessions.clone_from(&all);
            let _ = self.limits_tx.send(LimitsMsg::Live(all.clone()));
            self.bus.publish(CoreEvent::LiveSessionsChanged(all));
        }
    }

    fn has_live(&self) -> bool {
        self.accounts
            .iter()
            .any(|a| !a.tracker.sessions().is_empty())
    }

    /// Everything a lost event could have hidden.
    fn rescan(&mut self) {
        for a in &mut self.accounts {
            a.ensure_watches(&mut self.fs);
            a.check_credentials(&self.bus, &self.limits_tx);
            let _ = a.index_tx.send(IndexCmd::FullScan);
        }
        self.refresh_live();
    }

    /// Routes one debounced batch.
    fn flush(&mut self, batch: &HashSet<PathBuf>, hot: &mut HotFiles, now: Instant) {
        let mut live = false;
        let mut rewatch = false;
        for a in &mut self.accounts {
            let mut files = Vec::new();
            for path in batch {
                if classify_path(&a.projects_dir, path).is_some() {
                    let stamp = Stamp::of(path);
                    if stamp.is_some() {
                        hot.touch(path.clone(), stamp, now);
                    }
                    files.push(path.clone());
                } else if live_sessions::is_session_file(a.tracker.sessions_dir(), path) {
                    live = true;
                } else if a.is_credentials(path) {
                    a.check_credentials(&self.bus, &self.limits_tx);
                } else if (path == &a.projects_dir || path == a.tracker.sessions_dir())
                    && (!self.fs.is_watched(path) || !path.is_dir())
                {
                    // Created, deleted or renamed: (re)attach the watch. Plain "modified"
                    // events on a watched directory are noise and ignored.
                    rewatch = true;
                    self.fs.forget(path);
                }
            }
            if !files.is_empty() {
                let _ = a.index_tx.send(IndexCmd::Files(files));
            }
        }
        if rewatch {
            for a in &self.accounts {
                a.ensure_watches(&mut self.fs);
            }
            // Anything written before the watch existed.
            self.rescan();
        } else if live {
            self.refresh_live();
        }
    }

    /// Re-checks hot transcripts and queues those that changed unseen.
    fn check_hot(&mut self, hot: &mut HotFiles, now: Instant) {
        let changed = hot.changed(now, Stamp::of);
        if changed.is_empty() {
            return;
        }
        tracing::debug!(files = changed.len(), "hot files changed without an event");
        for a in &self.accounts {
            let files: Vec<PathBuf> = changed
                .iter()
                .filter(|p| p.starts_with(&a.projects_dir))
                .cloned()
                .collect();
            if !files.is_empty() {
                let _ = a.index_tx.send(IndexCmd::Files(files));
            }
        }
    }
}

fn watch_loop(mut ctx: WatchCtx, rx: &mpsc::Receiver<WatchMsg>) {
    let t = ctx.timings.clone();
    for a in &ctx.accounts {
        a.ensure_watches(&mut ctx.fs);
    }
    ctx.refresh_live();

    let mut debouncer = Debouncer::new(t.debounce);
    let mut hot = HotFiles::new(t.hot_ttl);
    let now = Instant::now();
    let mut next_safety = now + t.safety_scan;
    let mut next_hot = now + t.hot_interval;
    let mut next_liveness = now + t.liveness_interval;

    loop {
        // Sleep until the earliest timer that applies; with nothing live and nothing hot that
        // is the safety scan, minutes away.
        let mut wake = next_safety;
        if let Some(d) = debouncer.deadline() {
            wake = wake.min(d);
        }
        if !hot.is_empty() {
            wake = wake.min(next_hot);
        }
        if ctx.has_live() {
            wake = wake.min(next_liveness);
        }
        let msg = match rx.recv_timeout(wake.saturating_duration_since(Instant::now())) {
            Ok(msg) => Some(msg),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => return,
        };
        let now = Instant::now();
        match msg {
            Some(WatchMsg::Stop) => return,
            Some(WatchMsg::Fs(FsSignal::Path(path))) => debouncer.add(path, now),
            Some(WatchMsg::Fs(FsSignal::Rescan)) => {
                ctx.rescan();
                next_safety = now + t.safety_scan;
            }
            Some(WatchMsg::Indexed) if ctx.accounts.iter().any(|a| a.tracker.has_unresolved()) => {
                ctx.refresh_live();
            }
            Some(WatchMsg::Indexed) | None => {}
        }

        if let Some(batch) = debouncer.take_due(now) {
            ctx.flush(&batch, &mut hot, now);
        }
        if hot.is_empty() {
            next_hot = now + t.hot_interval;
        } else if now >= next_hot {
            ctx.check_hot(&mut hot, now);
            next_hot = now + t.hot_interval;
        }
        if !ctx.has_live() {
            next_liveness = now + t.liveness_interval;
        } else if now >= next_liveness {
            ctx.refresh_live();
            next_liveness = now + t.liveness_interval;
        }
        if now >= next_safety {
            ctx.rescan();
            next_safety = now + t.safety_scan;
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Limits thread
// ---------------------------------------------------------------------------------------------

enum LimitsMsg {
    Observe(LimitObservation),
    /// One statusline payload's readings (ADR-041: a missing window counts as evidence).
    Statusline(Vec<LimitObservation>),
    /// The same payload as the session's previous push (Step 12r): taken in like
    /// [`LimitsMsg::Statusline`] (the engine stores only changes and its heartbeat), but it
    /// rebuilds the snapshot at most every [`REPEAT_REBUILD_GAP`].
    StatuslineRepeat(Vec<LimitObservation>),
    Poll(Box<PollUpdate>),
    Live(Vec<LiveSession>),
    /// An indexing pass stored events, or the first scan finished.
    Indexed,
    CredentialsChanged(AccountId),
    PanelOpened,
    Consent(bool),
    NotifyPrefs(Box<NotifyPrefs>),
    NotifyLocale(Locale),
    Muted(Option<Timestamp>),
    Stop,
}

struct PollerLink {
    account: AccountId,
    config_dir: PathBuf,
    tx: mpsc::Sender<PollerMsg>,
    /// Last inputs sent, so unchanged ones are not sent again.
    sent: Option<PollInputs>,
}

struct LimitsCtx {
    engine: LimitEngine,
    notifier: Option<Notifier>,
    pollers: Vec<PollerLink>,
    bus: EventBus,
    status: Arc<Mutex<CoreStatus>>,
    store: Store,
    spool_dir: Option<PathBuf>,
    account_dirs: Vec<(AccountId, PathBuf)>,
    /// When a repeated payload last asked for a rebuild.
    repeat_built: Option<Instant>,
    calibration: CalibrationState,
    /// The zone the summaries are scheduled in; `None` without a notifier.
    digest_zone: Option<Arc<dyn LocalZone>>,
    /// When the summaries are next checked; `None`: at the next turn of the loop.
    next_digest: Option<Timestamp>,
}

/// What the limits thread remembers between calibrations.
#[derive(Default)]
struct CalibrationState {
    /// Newest snapshot per account at the last run; nothing new means nothing to do.
    seen: BTreeMap<AccountId, Timestamp>,
    /// Newest stored row per limit, for [`calibration::should_store`].
    stored: BTreeMap<AccountId, Vec<Calibration>>,
}

/// What a calibration change can make visible: level, drift, stored row.
type CalibrationKey = Vec<(String, Option<String>, crate::limits::Confidence, bool, i64)>;

fn calibration_key(cals: &[Calibration], now: Timestamp) -> CalibrationKey {
    cals.iter()
        .map(|c| {
            (
                c.kind.as_str().to_owned(),
                c.scope.as_ref().map(ToString::to_string),
                c.level(),
                c.visible_drift(now).is_some(),
                c.version,
            )
        })
        .collect()
}

impl LimitsCtx {
    /// Loads the stored calibrations so the fallback can use them before the first run.
    fn load_calibrations(&mut self, now: Timestamp) {
        for &(account, _) in &self.account_dirs {
            match self.store.latest_calibrations(account) {
                Ok(rows) => {
                    self.engine.set_calibrations(account, rows.clone());
                    self.calibration.stored.insert(account, rows);
                }
                Err(error) => tracing::warn!(%error, "could not load calibrations"),
            }
        }
        self.publish_calibration_status(now);
    }

    /// Recomputes the calibrations of accounts with new snapshots (Step 13). Returns whether
    /// anything the panel shows changed.
    fn recalibrate(&mut self, now: Timestamp) -> bool {
        let mut visible = false;
        let accounts: Vec<AccountId> = self.account_dirs.iter().map(|a| a.0).collect();
        for account in accounts {
            let newest = match self.store.latest_snapshots(account) {
                Ok(rows) => rows.iter().map(|o| o.observed_at).max(),
                Err(error) => {
                    tracing::warn!(%error, "could not read the newest snapshot");
                    continue;
                }
            };
            let Some(newest) = newest else { continue };
            if self.calibration.seen.get(&account) == Some(&newest) {
                continue;
            }
            let started = Instant::now();
            let fresh = match calibration::calibrate(&self.store, account, now) {
                Ok(c) => c,
                Err(error) => {
                    tracing::warn!(%error, "calibration failed");
                    continue;
                }
            };
            self.calibration.seen.insert(account, newest);
            let next = self.store_calibrations(account, fresh);
            tracing::debug!(
                account = account.0,
                limits = next.len(),
                ms = started.elapsed().as_millis(),
                "calibrated"
            );
            let before = calibration_key(self.engine.calibrations(account), now);
            let after = calibration_key(&next, now);
            self.engine.set_calibrations(account, next);
            if before != after {
                visible = true;
                self.bus.publish(CoreEvent::CalibrationUpdated {
                    account,
                    calibrations: self
                        .engine
                        .calibrations(account)
                        .iter()
                        .map(|c| c.status(account, now))
                        .collect(),
                });
            }
        }
        self.publish_calibration_status(now);
        visible
    }

    /// Stores the calibrations that changed enough; returns all with their row versions.
    fn store_calibrations(
        &mut self,
        account: AccountId,
        fresh: Vec<Calibration>,
    ) -> Vec<Calibration> {
        let stored = self.calibration.stored.entry(account).or_default();
        let mut next = Vec::with_capacity(fresh.len());
        for mut cal in fresh {
            let prev = stored.iter().position(|p| p.same_limit(&cal));
            if calibration::should_store(prev.map(|i| &stored[i]), &cal) {
                match self.store.writer().insert_calibration(account, cal.clone()) {
                    Ok(version) => {
                        cal.version = version;
                        match prev {
                            Some(i) => stored[i] = cal.clone(),
                            None => stored.push(cal.clone()),
                        }
                    }
                    Err(error) => tracing::warn!(%error, "could not store a calibration"),
                }
            } else if let Some(i) = prev {
                cal.version = stored[i].version;
            }
            next.push(cal);
        }
        next
    }

    /// Brings attributions up to date (Step 14a, ADR-064) with the stored calibrations, whose
    /// versions the rows carry. `estimate` also adds the estimated weekly windows. Returns
    /// whether due windows were left for another call.
    fn refresh_attribution(&mut self, now: Timestamp, new_data: bool, estimate: bool) -> bool {
        let mut more = false;
        let accounts: Vec<AccountId> = self.account_dirs.iter().map(|a| a.0).collect();
        for account in accounts {
            if estimate && let Err(error) = attribution::fill_estimated(&self.store, account) {
                tracing::warn!(%error, "could not add estimated windows");
            }
            let cals = self
                .calibration
                .stored
                .get(&account)
                .cloned()
                .unwrap_or_default();
            match attribution::refresh(&self.store, account, &cals, now, new_data, estimate) {
                Ok(done) => {
                    more |= done.more;
                    for window_id in done.newly_suspect {
                        self.bus
                            .publish(CoreEvent::CalibrationSuspect { account, window_id });
                    }
                }
                Err(error) => tracing::warn!(%error, "attribution failed"),
            }
        }
        more
    }

    fn publish_calibration_status(&self, now: Timestamp) {
        let all = self
            .account_dirs
            .iter()
            .flat_map(|&(account, _)| {
                self.engine
                    .calibrations(account)
                    .iter()
                    .map(move |c| c.status(account, now))
            })
            .collect();
        lock(&self.status).calibrations = all;
    }

    /// Imports the statusline spool; `true` if anything was ingested.
    fn import_spool(&mut self, now: Timestamp) -> bool {
        let Some(dir) = &self.spool_dir else {
            return false;
        };
        let mut events = Vec::new();
        let report = bridge::import_spool(dir, &self.store, &self.account_dirs, |all, new| {
            self.engine.note_statusline(all);
            for obs in new {
                events.extend(self.engine.ingest(obs, now));
            }
        });
        self.publish_all(events);
        report.ingested > 0
    }

    /// Publishes the engine's signals; `true` if there were any. Resets also go to the
    /// notifier.
    fn publish_all(&mut self, events: Vec<LimitEvent>) -> bool {
        let any = !events.is_empty();
        let now = Timestamp::now();
        for e in events {
            if let Some(notifier) = &mut self.notifier {
                let outcome = notifier.on_reset(&e, now);
                self.deliver(outcome, now);
            }
            // A reset closes a weekly window: its summary may now be scheduled.
            if matches!(e, LimitEvent::Reset { .. }) {
                self.next_digest = None;
            }
            self.bus.publish(CoreEvent::Limit(e));
        }
        any
    }

    /// Records what fired and publishes what is to be shown.
    fn deliver(&self, outcome: Outcome, now: Timestamp) {
        let Outcome { show, record } = outcome;
        if !record.is_empty() {
            let rows = record
                .iter()
                .map(|f| (f.rule.as_str().to_owned(), f.dedupe_key(), f.at))
                .collect();
            if let Err(error) = self.store.writer().record_notifications(rows, now) {
                // Without the record a restart may repeat the notice once; not worth more.
                tracing::warn!(%error, "could not record a notification");
            }
        }
        for notice in show {
            tracing::info!(rule = notice.rule.as_str(), "notification");
            self.bus.publish(CoreEvent::Notify(notice));
        }
    }

    fn sync_poll_inputs(&mut self) {
        for p in &mut self.pollers {
            let inputs = self.engine.poll_inputs(p.account);
            if p.sent.as_ref() != Some(&inputs) {
                let _ = p.tx.send(PollerMsg::Inputs(inputs.clone()));
                p.sent = Some(inputs);
            }
        }
    }

    fn broadcast(&self, msg: &PollerMsg) {
        for p in &self.pollers {
            let _ = p.tx.send(msg.clone());
        }
    }

    /// Applies one message. Returns `None` on [`LimitsMsg::Stop`], else whether the snapshot
    /// is to be rebuilt.
    fn handle(&mut self, msg: LimitsMsg, now: Timestamp) -> Option<bool> {
        match msg {
            LimitsMsg::Stop => {
                self.broadcast(&PollerMsg::Stop);
                return None;
            }
            LimitsMsg::StatuslineRepeat(readings) => {
                self.engine.note_statusline(&readings);
                let mut events = Vec::new();
                for obs in &readings {
                    events.extend(self.engine.ingest(obs, now));
                }
                let any = self.publish_all(events);
                let due = self
                    .repeat_built
                    .is_none_or(|t| t.elapsed() >= REPEAT_REBUILD_GAP);
                if due {
                    self.repeat_built = Some(Instant::now());
                }
                return Some(any || due);
            }
            LimitsMsg::Observe(obs) => {
                let events = self.engine.ingest(&obs, now);
                self.publish_all(events);
            }
            LimitsMsg::Statusline(readings) => {
                self.engine.note_statusline(&readings);
                let mut events = Vec::new();
                for obs in &readings {
                    events.extend(self.engine.ingest(obs, now));
                }
                self.publish_all(events);
            }
            LimitsMsg::Poll(update) => {
                let events = self.engine.apply_poll(*update, now);
                self.publish_all(events);
            }
            LimitsMsg::Live(list) => self.engine.set_live_sessions(list),
            LimitsMsg::Indexed => {}
            LimitsMsg::CredentialsChanged(account) => {
                if let Some(p) = self.pollers.iter().find(|p| p.account == account) {
                    let _ = p.tx.send(PollerMsg::CredentialsChanged);
                    let plan = credentials::read_plan(&p.config_dir).unwrap_or_default();
                    record_plan(&self.store, account, &plan);
                    self.engine
                        .set_plan(account, plan.subscription_type, plan.rate_limit_tier);
                }
            }
            LimitsMsg::PanelOpened => self.broadcast(&PollerMsg::PanelOpened),
            LimitsMsg::Consent(granted) => self.broadcast(&PollerMsg::Consent(granted)),
            LimitsMsg::NotifyPrefs(prefs) => {
                if let Some(n) = &mut self.notifier {
                    n.set_prefs(*prefs);
                }
                self.next_digest = None;
            }
            LimitsMsg::NotifyLocale(locale) => {
                if let Some(n) = &mut self.notifier {
                    n.set_locale(locale);
                }
            }
            LimitsMsg::Muted(until) => {
                if let Some(n) = &mut self.notifier {
                    n.set_muted_until(until);
                }
                self.next_digest = None;
            }
        }
        Some(true)
    }

    /// Stores the weekly summary and sends the summaries that are due (Step 17b, 18g); returns
    /// when to look again. The weekly summary is stored even with its notification off.
    fn check_digests(&mut self, now: Timestamp) -> Option<Timestamp> {
        let notifier = self.notifier.as_ref()?;
        let zone = Arc::clone(self.digest_zone.as_ref()?);
        // The primary account, as on the main window (one account until Step 19).
        let &(account, _) = self.account_dirs.first()?;
        let weekly_on = notifier.digest_enabled(Period::Weekly);
        let daily_on = notifier.digest_enabled(Period::Daily);
        let prefs = notifier.digest_prefs().clone();
        let cals = self
            .calibration
            .stored
            .get(&account)
            .cloned()
            .unwrap_or_default();
        let ctx = QueryContext {
            account,
            now,
            calibrations: &cals,
            zone: zone.as_ref(),
        };
        let retry = now.saturating_add_millis(DIGEST_RETRY_MS);
        let mut wake: Vec<Timestamp> = Vec::new();

        match queries::week_bounds(&self.store, &ctx) {
            Ok((closed, open)) => {
                if let Some(week) = closed {
                    let slot = notifier::weekly_slot(&prefs, week, zone.as_ref());
                    wake.extend(self.weekly_digest(&ctx, &slot, now, retry));
                }
                // The next summary is stored an hour after the open window resets (and sent
                // then or at the chosen time); without one (no reading yet) a reset event or
                // this fallback looks again.
                wake.push(
                    open.map_or(now.saturating_add_millis(DIGEST_FALLBACK_MS), |r| {
                        let next = queries::WeekBounds {
                            starts_at: r,
                            resets_at: r,
                        };
                        let store_at = r.saturating_add_millis(notifier::AFTER_RESET_MS);
                        if weekly_on {
                            store_at.min(notifier::weekly_slot(&prefs, next, zone.as_ref()).due_at)
                        } else {
                            store_at
                        }
                    }),
                );
            }
            Err(error) => {
                tracing::warn!(%error, "summary: weekly windows not readable");
                wake.push(retry);
            }
        }
        if daily_on {
            let (slot, next) = notifier::daily_slot(&prefs, now, zone.as_ref());
            wake.push(next);
            let state = self
                .notifier
                .as_ref()
                .map_or(DigestState::Off, |n| n.digest_state(&slot, now));
            match state {
                DigestState::Wait(t) => wake.push(t),
                DigestState::Due => {
                    match queries::daily_digest(
                        &self.store,
                        &ctx,
                        TimeRange::new(slot.from, slot.to),
                    ) {
                        Ok(d) => {
                            if let Some(n) = self.notifier.as_mut() {
                                let notice = (!d.is_empty()).then(|| n.daily_notice(&d));
                                let outcome = n.send_digest(&slot, notice, now);
                                self.deliver(outcome, now);
                            }
                        }
                        Err(error) => {
                            tracing::warn!(%error, "summary: daily totals not readable");
                            wake.push(retry);
                        }
                    }
                }
                DigestState::Off | DigestState::Done | DigestState::Missed => {}
            }
        }
        wake.into_iter().filter(|&t| t > now).min()
    }

    /// The weekly part of [`Self::check_digests`]: stores the summary of `slot`'s week (an
    /// hour after the reset, ADR-077) and sends it when due; says when to look again.
    ///
    /// The notification shows the stored summary, so the drawer later reads the same. A week
    /// first looked at past the late limit (the app was closed) is not stored; asked for, it
    /// is computed from the archive and marked `recomputed`.
    fn weekly_digest(
        &mut self,
        ctx: &QueryContext<'_>,
        slot: &notifier::Slot,
        now: Timestamp,
        retry: Timestamp,
    ) -> Option<Timestamp> {
        let state = self.notifier.as_ref()?.digest_state(slot, now);
        let week = queries::WeekBounds {
            starts_at: slot.from,
            resets_at: slot.to,
        };
        let window = match queries::weekly_digest(&self.store, ctx, week) {
            Ok(d) => d,
            Err(error) => {
                tracing::warn!(%error, "summary: weekly window not readable");
                return Some(retry);
            }
        };
        let stored = match &window {
            Some(d) => match queries::stored_weekly_summary(&self.store, d.window.id) {
                Ok(s) => s,
                Err(error) => {
                    tracing::warn!(%error, "summary: stored summary not readable");
                    return Some(retry);
                }
            },
            None => None,
        };
        // Without a window there is nothing to store; a due notice is still recorded.
        let plan = notifier::weekly_plan(state, stored.is_some() || window.is_none(), slot.to, now);
        if !plan.send && !plan.store {
            return plan.wake;
        }
        let summary = match (stored, window) {
            (Some(s), _) => Some(s),
            (None, Some(d)) => {
                // Attribution runs every few minutes; wait a little for the project line.
                let store_at = slot.to.saturating_add_millis(notifier::AFTER_RESET_MS);
                let first = if plan.send {
                    slot.due_at.min(store_at)
                } else {
                    store_at
                };
                let waiting = now.as_millis() < first.as_millis() + notifier::ATTRIBUTION_WAIT_MS;
                if waiting && !d.attributed() && !d.is_empty() {
                    return Some(retry);
                }
                let s = queries::WeeklySummary::from_digest(&d, now);
                if plan.store
                    && let Err(error) = queries::store_weekly_summary(&self.store, ctx, &s)
                {
                    tracing::warn!(%error, "summary: weekly summary not stored");
                }
                Some(s)
            }
            (None, None) => None,
        };
        if plan.send {
            let n = self.notifier.as_mut()?;
            let notice = summary
                .as_ref()
                .filter(|s| !s.is_empty())
                .map(|s| n.weekly_notice(s));
            let outcome = n.send_digest(slot, notice, now);
            self.deliver(outcome, now);
        }
        plan.wake
    }

    /// Rebuilds the snapshot, keeps it in [`CoreStatus`] and publishes it if it looks different.
    fn rebuild(&mut self, now: Timestamp, last: &mut Option<VisibleKey>) {
        {
            let status = lock(&self.status);
            self.engine.set_index_state(status.index_state());
        }
        let (snapshot, events) = self.engine.snapshot(now);
        self.publish_all(events);
        if let Some(notifier) = &mut self.notifier {
            let outcome = notifier.evaluate(&snapshot.limits, now);
            self.deliver(outcome, now);
        }
        let key = snapshot.visible_key();
        lock(&self.status).limits = Some(snapshot.clone());
        if last.as_ref() != Some(&key) {
            *last = Some(key);
            self.bus
                .publish(CoreEvent::LimitsUpdated(Box::new(snapshot)));
        }
    }
}

fn limits_loop(mut ctx: LimitsCtx, rx: &mpsc::Receiver<LimitsMsg>, calibration_delay: Duration) {
    let mut last_key = None;
    let mut dirty = true;
    let mut next_build = Instant::now();
    let mut next_spool = Instant::now();
    let mut next_calibration = Instant::now() + calibration_delay;
    // Attribution waits for new data and runs at most every `LIVE_REFRESH_MS`: no idle wake-ups.
    let mut attribution_due = false;
    let mut next_attribution = Instant::now() + calibration_delay;
    ctx.load_calibrations(Timestamp::now());
    loop {
        let now = Timestamp::now();
        if ctx.spool_dir.is_some() && Instant::now() >= next_spool {
            let imported = ctx.import_spool(now);
            dirty |= imported;
            attribution_due |= imported;
            next_spool = Instant::now() + spool::IMPORT_INTERVAL;
        }
        if Instant::now() >= next_calibration {
            dirty |= ctx.recalibrate(now);
            next_calibration = Instant::now() + calibration::RECOMPUTE_INTERVAL;
            attribution_due = ctx.refresh_attribution(now, true, true);
            next_attribution = Instant::now() + ATTRIBUTION_GAP;
        } else if attribution_due && Instant::now() >= next_attribution {
            attribution_due = ctx.refresh_attribution(now, true, false);
            next_attribution = Instant::now() + ATTRIBUTION_GAP;
        }
        let resets = ctx.engine.tick(now);
        dirty |= ctx.publish_all(resets);
        if ctx.notifier.is_some() && ctx.next_digest.is_none_or(|t| now >= t) {
            ctx.next_digest = ctx
                .check_digests(now)
                .or(Some(Timestamp::from_millis(i64::MAX)));
        }
        ctx.sync_poll_inputs();
        if dirty && Instant::now() >= next_build {
            ctx.rebuild(now, &mut last_key);
            dirty = false;
            next_build = Instant::now() + LIMITS_REBUILD_GAP;
        }

        // Sleep until the engine's next reset or freshness step, the end of a mute or quiet
        // hours that hold notices back, or the pending rebuild.
        let wake = [
            ctx.engine.next_wake(now),
            ctx.notifier.as_ref().and_then(|n| n.next_wake(now)),
            ctx.next_digest.filter(|t| t.as_millis() < i64::MAX),
        ]
        .into_iter()
        .flatten()
        .min();
        let mut wait: Option<Duration> = wake.map(|w| {
            Duration::from_millis(u64::try_from(w.as_millis() - now.as_millis()).unwrap_or(0))
        });
        if dirty {
            let until_build = next_build.saturating_duration_since(Instant::now());
            wait = Some(wait.map_or(until_build, |w| w.min(until_build)));
        }
        if ctx.spool_dir.is_some() {
            let until_spool = next_spool.saturating_duration_since(Instant::now());
            wait = Some(wait.map_or(until_spool, |w| w.min(until_spool)));
        }
        let until_calibration = next_calibration.saturating_duration_since(Instant::now());
        wait = Some(wait.map_or(until_calibration, |w| w.min(until_calibration)));
        if attribution_due {
            let until = next_attribution.saturating_duration_since(Instant::now());
            wait = Some(wait.map_or(until, |w| w.min(until)));
        }
        let msg = match wait {
            Some(wait) => match rx.recv_timeout(wait) {
                Ok(msg) => Some(msg),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => return,
            },
            None => match rx.recv() {
                Ok(msg) => Some(msg),
                Err(_) => return,
            },
        };
        attribution_due |= matches!(
            msg,
            Some(
                LimitsMsg::Observe(_)
                    | LimitsMsg::Statusline(_)
                    | LimitsMsg::Poll(_)
                    | LimitsMsg::Indexed
            )
        );
        // A timeout means time itself changed something (freshness, reset).
        match msg {
            None => dirty = true,
            Some(msg) => match ctx.handle(msg, Timestamp::now()) {
                None => return,
                Some(rebuild) => dirty |= rebuild,
            },
        }
    }
}

#[cfg(test)]
mod tests;
