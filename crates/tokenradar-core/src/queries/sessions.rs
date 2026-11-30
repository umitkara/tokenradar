//! Session trees (a main session with its subagents): the list, one session, and its share of
//! every window it touched.

use std::collections::{BTreeMap, HashMap};

use rusqlite::{Connection, OptionalExtension, params, params_from_iter, types::Value};
use serde::{Deserialize, Serialize};
use specta::Type;

use super::{
    Basis, Cursor, ModelSlice, ProjectRef, QueryContext, Result, SessionName, SortDir, TimeRange,
    TokenSums, page_size, session_name,
};
use crate::attribution::Method;
use crate::domain::{
    BUCKET_MS, LimitKind, MicroUsd, ModelFamily, ProjectId, Scope, SessionAttrKind, SessionId,
    Timestamp,
};
use crate::pricing::Pricing;
use crate::store::Store;

/// Which sessions a list shows. Cost and tokens count the range only.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, Type)]
pub struct SessionFilter {
    pub range: Option<TimeRange>,
    pub project: Option<ProjectId>,
    /// Sessions that used this model family in the range.
    pub family: Option<ModelFamily>,
    /// Only the sessions whose uuid the caller lists as running.
    pub live_only: bool,
    /// Matches title, project name, uuid and git branch.
    pub search: Option<String>,
    /// Only the usage in this local week day and hour, as the heat map counts it (Step 18i):
    /// the sessions with usage in that hour of the range, their cost and tokens there only.
    pub slot: Option<WeekSlot>,
}

/// A heat map cell: a local week day (Monday = 0) and hour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct WeekSlot {
    pub weekday: u8,
    pub hour: u8,
}

/// A [`WeekSlot`] over a range, as SQL on a bucket column: the zone's offsets are fixed per
/// span ([`super::zone::spans`]), so the condition matches the heat map's local hours across
/// DST changes.
pub(crate) struct SlotSql {
    /// `(end, offset)` of each span, oldest first; empty when the range holds no usage.
    spans: Vec<(i64, i64)>,
    /// Week hour, Monday 00:00 = 0; `None` for a slot outside the week.
    target: Option<i64>,
}

impl SlotSql {
    /// The range is clamped to the account's usage and the core's clock, as in
    /// [`super::get_heatmap`], so an open range does not probe the zone for decades.
    pub(crate) fn new(
        store: &Store,
        ctx: &QueryContext<'_>,
        range: Option<TimeRange>,
        slot: WeekSlot,
    ) -> Result<Self> {
        let (from, to) = super::bounds(range);
        let to = to.min(ctx.now.as_millis());
        let from = match store.earliest_bucket(ctx.account)? {
            Some(e) => from.max(e.as_millis()),
            None => to,
        };
        let spans = super::zone::spans(ctx.zone, from, to)
            .into_iter()
            .map(|(_, end, offset)| (end, offset))
            .collect();
        let target = (slot.weekday < 7 && slot.hour < 24)
            .then(|| i64::from(slot.weekday) * 24 + i64::from(slot.hour));
        Ok(Self { spans, target })
    }

    /// `AND …` keeping the buckets of `col` in the slot. 1970-01-01 was a Thursday, so the
    /// local hour count plus 72 is a Monday-zero week hour.
    pub(crate) fn condition(&self, col: &str) -> String {
        let (Some(target), Some(offset)) = (self.target, super::zone::offset_sql(&self.spans, col))
        else {
            return "AND 0".to_owned();
        };
        format!("AND (({col} + {offset}) / {HOUR_MS} + 72) % 168 = {target}")
    }
}

const HOUR_MS: i64 = 3_600_000;

/// What a session list sorts by.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum SessionSort {
    #[default]
    LastActive,
    Started,
    /// Active time: distinct 5-minute buckets with usage in the tree (Step 18k, ADR-081).
    Duration,
    Cost,
    Tokens,
    /// Weekly share.
    Impact,
}

/// A session list's sort key and direction (Step 18h). A bare [`SessionSort`] sorts descending.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct SessionOrder {
    pub by: SessionSort,
    pub dir: SortDir,
}

impl From<SessionSort> for SessionOrder {
    fn from(by: SessionSort) -> Self {
        Self {
            by,
            dir: SortDir::Desc,
        }
    }
}

/// Totals of every session tree a filter lists, not just the pages loaded (Step 18h). Read
/// with the list's own conditions, so the two cannot disagree.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Type)]
pub struct SessionTotals {
    pub sessions: u32,
    pub cost: MicroUsd,
    pub tokens: TokenSums,
    pub generated_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct SessionRow {
    pub id: SessionId,
    pub uuid: String,
    pub name: SessionName,
    pub project: Option<ProjectRef>,
    pub first_ts: Option<Timestamp>,
    pub last_ts: Option<Timestamp>,
    pub live: bool,
    /// Model names used in the range, most expensive first.
    pub models: Vec<String>,
    pub cost: MicroUsd,
    pub tokens: TokenSums,
    /// Active time in ms: distinct 5-minute buckets with usage anywhere in the tree, × 5 min
    /// (Step 18k). A bucket where the main session and a subagent both ran counts once.
    pub active_ms: i64,
    /// Deduplicated model responses, subagents and advisor calls included (Step 18k).
    pub requests: i64,
    pub subagents: u32,
    /// `≈` points of weekly windows in the range, summed; `None` without a percentage.
    pub weekly_percent: Option<f64>,
    /// Points of 5-hour windows in the range, summed (accounts that have them).
    pub session_percent: Option<f64>,
    /// The weakest basis behind the two sums.
    pub impact_basis: Option<Basis>,
    /// Claude Code deleted the main transcript; the stored totals remain.
    pub transcript_deleted: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct SessionPage {
    pub items: Vec<SessionRow>,
    pub next: Option<String>,
    /// When the query ran (the core's clock): the page's "updated" time (Step 18f).
    pub generated_at: Timestamp,
}

/// One window a session took part in.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct ImpactRow {
    pub window_id: i64,
    pub kind: LimitKind,
    pub scope: Option<Scope>,
    pub starts_at: Timestamp,
    pub resets_at: Timestamp,
    pub peak_percent: Option<f64>,
    /// `None` for an estimated window.
    pub hit_limit: Option<bool>,
    pub estimated: bool,
    pub percent: Option<f64>,
    pub cost: MicroUsd,
    pub basis: Basis,
}

/// Cost of one model in one 5-minute bucket.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct TimelineBucket {
    pub at: Timestamp,
    pub model: String,
    /// The model's family: the chart colors stacks by family, so a color names the same
    /// models on every session.
    pub family: ModelFamily,
    pub cost: MicroUsd,
}

#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct SubagentRow {
    pub id: SessionId,
    pub uuid: String,
    /// Agent title or type when known.
    pub title: Option<String>,
    pub first_ts: Option<Timestamp>,
    pub last_ts: Option<Timestamp>,
    pub cost: MicroUsd,
    pub tokens: TokenSums,
    pub models: Vec<String>,
}

/// One `/effort` level of a session tree and when it was first and last seen.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct EffortRow {
    pub level: String,
    pub first_ts: Timestamp,
    pub last_ts: Timestamp,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Type)]
pub struct CacheStats {
    /// `cache_read / (input + cache_read + cache_write)`, 0–1; `None` without input.
    pub hit_ratio: Option<f64>,
    pub write_5m: i64,
    pub write_1h: i64,
    /// What the cache reads would have cost as plain input, minus what they cost.
    pub savings: MicroUsd,
}

/// One working directory of a session tree.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct CwdRow {
    /// As Claude Code wrote it.
    pub path: String,
    pub first_ts: Timestamp,
    pub last_ts: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct SessionDetail {
    /// Totals over the session's whole life.
    pub session: SessionRow,
    pub git_branch: Option<String>,
    pub cc_version: Option<String>,
    pub entrypoint: Option<String>,
    /// The project's normalized path (`unresolved:<dir>` when the cwd is unknown).
    pub path: Option<String>,
    /// Working directories of the tree, first used first; empty for files indexed before
    /// schema v4 that Claude Code has since deleted.
    pub cwds: Vec<CwdRow>,
    /// `/effort` levels of the tree, most recently used first.
    pub efforts: Vec<EffortRow>,
    /// Cost and tokens per model over the tree's life, most expensive first (Step 18h).
    pub by_model: Vec<ModelSlice>,
    /// Some request ran in fast mode.
    pub fast: bool,
    /// Cost per model per 5 minutes; merged into wider buckets beyond 1,500 buckets.
    pub timeline: Vec<TimelineBucket>,
    /// Width of a `timeline` bucket in ms.
    pub bucket_ms: i64,
    pub subagents: Vec<SubagentRow>,
    pub cache: CacheStats,
    pub impact: Vec<ImpactRow>,
    /// Thinking tokens inside `session.tokens.output` (Step 18k). Raw events are the only
    /// source: `None` once retention has pruned some of the tree's events (ADR-020).
    pub thinking: Option<i64>,
    /// When the query ran (the core's clock): the page's "updated" time (Step 18f).
    pub generated_at: Timestamp,
}

fn sort_expr(order: SessionOrder) -> String {
    match order.by {
        SessionSort::LastActive => "COALESCE(s.last_ts, 0)".to_owned(),
        SessionSort::Started => "COALESCE(s.first_ts, 0)".to_owned(),
        // The list puts its active-time subquery here (it needs the slot).
        SessionSort::Duration => String::new(),
        SessionSort::Cost => "u.cost".to_owned(),
        SessionSort::Tokens => "u.tokens".to_owned(),
        SessionSort::Impact => format!("COALESCE(i.weekly, {})", order.dir.missing()),
    }
}

/// The part of a session list that decides which trees it holds, shared by the list and its
/// totals so the two cannot disagree: the `ps` and `u` CTEs (usage per tree in the range) and
/// the conditions on the joined `sessions s` and `projects p`. `?1..?3` are the account and
/// the range.
struct TreeQuery {
    ctes: String,
    /// The tree's bucket count in the range and slot (active time), as a column of
    /// `sessions s`. Only the list reads it.
    active: String,
    conditions: String,
    args: Vec<Value>,
}

impl TreeQuery {
    fn new(
        ctx: &QueryContext<'_>,
        filter: &SessionFilter,
        live: &[String],
        slot: Option<&SlotSql>,
    ) -> Self {
        let (from, to) = super::bounds(filter.range);
        let mut args: Vec<Value> = vec![ctx.account.0.into(), from.into(), to.into()];
        let (family_col, family_having) = match filter.family {
            Some(f) => {
                args.push(f.as_str().to_owned().into());
                (
                    format!(
                        ", MAX(u.model_id IN (SELECT id FROM models WHERE family = ?{})) AS fam",
                        args.len()
                    ),
                    "HAVING MAX(ps.fam) > 0",
                )
            }
            None => (String::new(), ""),
        };
        let mut wheres = Vec::new();
        let mut only = String::new();
        if let Some(p) = filter.project {
            args.push(p.0.into());
            wheres.push(format!("s.project_id = ?{}", args.len()));
            only = format!(
                "AND u.session_id IN ({})",
                super::project_sessions(args.len())
            );
        }
        if let Some(q) = filter
            .search
            .as_deref()
            .map(str::trim)
            .filter(|q| !q.is_empty())
        {
            args.push(super::like_pattern(q).into());
            let i = args.len();
            wheres.push(format!(
                "(s.title LIKE ?{i} ESCAPE '\\' OR p.display_name LIKE ?{i} ESCAPE '\\'
                  OR s.uuid LIKE ?{i} ESCAPE '\\' OR s.git_branch LIKE ?{i} ESCAPE '\\')"
            ));
        }
        if filter.live_only {
            let start = args.len() + 1;
            let marks: Vec<String> = (start..start + live.len())
                .map(|i| format!("?{i}"))
                .collect();
            args.extend(live.iter().map(|u| Value::from(u.clone())));
            wheres.push(format!("s.uuid IN ({})", marks.join(",")));
        }
        let b = if only.is_empty() {
            super::bucket_col(from, to)
        } else {
            super::TREE_BUCKET
        };
        let bslot = slot.map(|s| s.condition(b)).unwrap_or_default();
        // Per session in key order first, then per tree: joining `sessions` for every bucket
        // row costs more than the aggregation itself.
        let ctes = format!(
            "ps AS MATERIALIZED (
               SELECT u.session_id AS sid, SUM(u.cost_micro_usd) AS cost,
                      SUM(u.input) AS input, SUM(u.output) AS output, SUM(u.cache_read) AS cr,
                      SUM(u.cache_w5m + u.cache_w1h) AS cw, SUM(u.events) AS req {family_col}
               FROM usage_5m u
               WHERE u.account_id = ?1 AND {b} >= ?2 AND {b} < ?3 {only} {bslot}
               GROUP BY u.session_id),
             u AS MATERIALIZED (
               SELECT COALESCE(s.root_id, s.id) AS root, SUM(ps.cost) AS cost,
                      SUM(ps.input) AS input, SUM(ps.output) AS output, SUM(ps.cr) AS cr,
                      SUM(ps.cw) AS cw, SUM(ps.input + ps.output + ps.cr + ps.cw) AS tokens,
                      SUM(ps.req) AS req
               FROM ps JOIN sessions s ON s.id = ps.sid
               GROUP BY root {family_having})"
        );
        // Per root through `tree_buckets`' key: a join from `u` to a CTE found no index and
        // scanned it once per row (ADR-081).
        let tslot = slot.map(|s| s.condition("t.bucket_ts")).unwrap_or_default();
        let active = format!(
            "(SELECT COUNT(*) FROM tree_buckets t
              WHERE t.account_id = ?1 AND t.root_id = s.id
                AND t.bucket_ts >= ?2 AND t.bucket_ts < ?3 {tslot})"
        );
        let conditions = wheres.iter().flat_map(|w| [" AND ", w.as_str()]).collect();
        Self {
            ctes,
            active,
            conditions,
            args,
        }
    }
}

/// How many session trees the filter lists, and their cost and tokens in the range.
pub fn session_totals(
    store: &Store,
    ctx: &QueryContext<'_>,
    filter: &SessionFilter,
    live: &[String],
) -> Result<SessionTotals> {
    if filter.live_only && live.is_empty() {
        return Ok(SessionTotals {
            sessions: 0,
            cost: MicroUsd(0),
            tokens: TokenSums::default(),
            generated_at: ctx.now,
        });
    }
    let TreeQuery {
        ctes,
        conditions,
        args,
        ..
    } = TreeQuery::new(ctx, filter, live, slot_sql(store, ctx, filter)?.as_ref());
    let sql = format!(
        "WITH {ctes}
         SELECT COUNT(*), COALESCE(SUM(u.cost), 0), COALESCE(SUM(u.input), 0),
                COALESCE(SUM(u.output), 0), COALESCE(SUM(u.cr), 0), COALESCE(SUM(u.cw), 0)
         FROM u JOIN sessions s ON s.id = u.root
         LEFT JOIN projects p ON p.id = s.project_id
         WHERE 1 {conditions}"
    );
    store.read(|c| {
        Ok(c.prepare_cached(&sql)?
            .query_row(params_from_iter(args), |r| {
                Ok(SessionTotals {
                    sessions: u32::try_from(r.get::<_, i64>(0)?).unwrap_or(u32::MAX),
                    cost: MicroUsd(r.get(1)?),
                    tokens: TokenSums {
                        input: r.get(2)?,
                        output: r.get(3)?,
                        cache_read: r.get(4)?,
                        cache_write: r.get(5)?,
                    },
                    generated_at: ctx.now,
                })
            })?)
    })
}

/// Session trees with usage in the range, one page after `cursor`, in `order` (then id).
/// `live`: uuids of the running sessions.
#[allow(clippy::too_many_lines)] // builds one statement from the filter, then reads it
pub fn list_sessions(
    store: &Store,
    ctx: &QueryContext<'_>,
    filter: &SessionFilter,
    order: impl Into<SessionOrder>,
    cursor: Option<&str>,
    limit: Option<u32>,
    live: &[String],
) -> Result<SessionPage> {
    let order = order.into();
    if filter.live_only && live.is_empty() {
        return Ok(SessionPage {
            generated_at: ctx.now,
            items: Vec::new(),
            next: None,
        });
    }
    let n = page_size(limit);
    let after = Cursor::decode(cursor).unwrap_or(order.dir.start());
    let (from, to) = super::bounds(filter.range);
    let slot = slot_sql(store, ctx, filter)?;
    let TreeQuery {
        ctes,
        active,
        conditions,
        mut args,
    } = TreeQuery::new(ctx, filter, live, slot.as_ref());
    args.push(after.key.into());
    let k = args.len();
    args.push(after.id.into());
    let id = args.len();
    let sql = format!(
        "WITH {ctes},
         i AS (
           SELECT a.root_session_id AS root,
                  SUM(CASE WHEN w.limit_kind = 'weekly_all' THEN a.est_percent END) AS weekly,
                  SUM(CASE WHEN w.limit_kind = 'session' THEN a.est_percent END) AS five
           FROM attributions a JOIN limit_windows w ON w.id = a.window_id
           WHERE w.account_id = ?1 AND w.scope IS NULL AND w.resets_at > ?2 AND w.starts_at < ?3
             AND a.root_session_id IN (SELECT root FROM u)
           GROUP BY a.root_session_id)
         SELECT * FROM (
           SELECT s.id, s.uuid, s.title, s.first_ts, s.last_ts, p.id, p.display_name,
                  u.cost, u.input, u.output, u.cr, u.cw, i.weekly, i.five,
                  (SELECT COUNT(*) FROM sessions c WHERE c.root_id = s.id),
                  0, u.req,
                  {key} AS k
           FROM u JOIN sessions s ON s.id = u.root
           LEFT JOIN projects p ON p.id = s.project_id
           LEFT JOIN i ON i.root = s.id
           WHERE 1 {conditions})
         WHERE {after}
         ORDER BY k {dir}, id {dir} LIMIT {limit}",
        key = match order.by {
            SessionSort::Duration => active.clone(),
            _ => sort_expr(order),
        },
        after = order.dir.after(k, id),
        dir = order.dir.sql(),
        limit = n + 1,
    );
    let (mut items, keys) = store.read(|c| {
        let mut items = Vec::new();
        let mut keys = Vec::new();
        let mut stmt = c.prepare_cached(&sql)?;
        let mut rows = stmt.query(params_from_iter(args))?;
        while let Some(r) = rows.next()? {
            let uuid: String = r.get(1)?;
            let title: Option<String> = r.get(2)?;
            let pid: Option<i64> = r.get(5)?;
            let pname: Option<String> = r.get(6)?;
            items.push(SessionRow {
                id: SessionId(r.get(0)?),
                name: session_name(title.as_deref(), pname.as_deref(), &uuid),
                live: live.contains(&uuid),
                uuid,
                project: pid.zip(pname).map(|(id, name)| ProjectRef {
                    id: ProjectId(id),
                    name,
                }),
                first_ts: r.get(3)?,
                last_ts: r.get(4)?,
                models: Vec::new(),
                cost: MicroUsd(r.get(7)?),
                tokens: TokenSums {
                    input: r.get(8)?,
                    output: r.get(9)?,
                    cache_read: r.get(10)?,
                    cache_write: r.get(11)?,
                },
                weekly_percent: r.get(12)?,
                session_percent: r.get(13)?,
                subagents: u32::try_from(r.get::<_, i64>(14)?).unwrap_or(0),
                active_ms: 0,
                requests: r.get(16)?,
                impact_basis: None,
                transcript_deleted: false,
            });
            keys.push(r.get::<_, f64>(17)?);
        }
        Ok((items, keys))
    })?;
    let more = items.len() > n as usize;
    items.truncate(n as usize);
    let next = more
        .then(|| items.last().zip(keys.get(n as usize - 1)))
        .flatten()
        .map(|(row, key)| {
            Cursor {
                key: *key,
                id: row.id.0,
            }
            .encode()
        });
    store.read(|c| {
        for row in &mut items {
            row.models = tree_models(c, row.id, from, to, slot.as_ref())?;
            row.active_ms = tree_active(c, row.id, from, to, slot.as_ref())? * BUCKET_MS;
            row.impact_basis = impact_basis(c, ctx, row.id, from, to)?;
            row.transcript_deleted = transcript_deleted(c, row.id)?;
        }
        Ok(())
    })?;
    Ok(SessionPage {
        items,
        next,
        generated_at: ctx.now,
    })
}

/// The filter's slot condition, if it has a slot.
fn slot_sql(
    store: &Store,
    ctx: &QueryContext<'_>,
    filter: &SessionFilter,
) -> Result<Option<SlotSql>> {
    filter
        .slot
        .map(|s| SlotSql::new(store, ctx, filter.range, s))
        .transpose()
}

/// Model names a session tree used in `[from, to)` (and the slot), most expensive first.
fn tree_models(
    c: &Connection,
    root: SessionId,
    from: i64,
    to: i64,
    slot: Option<&SlotSql>,
) -> Result<Vec<String>> {
    let b = super::TREE_BUCKET;
    let slot = slot.map(|s| s.condition(b)).unwrap_or_default();
    Ok(c.prepare_cached(&format!(
        "SELECT m.name FROM usage_5m u JOIN models m ON m.id = u.model_id
         WHERE u.account_id = (SELECT account_id FROM sessions WHERE id = ?1)
           AND u.session_id IN (SELECT id FROM sessions WHERE id = ?1 OR root_id = ?1)
           AND {b} >= ?2 AND {b} < ?3 {slot}
         GROUP BY m.name ORDER BY SUM(u.cost_micro_usd) DESC"
    ))?
    .query_map(params![root.0, from, to], |r| r.get(0))?
    .collect::<rusqlite::Result<_>>()?)
}

/// A session tree's bucket count in `[from, to)` (and the slot): its active time. Per page
/// row, so sorts other than active time never count every tree (ADR-081).
fn tree_active(
    c: &Connection,
    root: SessionId,
    from: i64,
    to: i64,
    slot: Option<&SlotSql>,
) -> Result<i64> {
    let slot = slot.map(|s| s.condition("t.bucket_ts")).unwrap_or_default();
    Ok(c.prepare_cached(&format!(
        "SELECT COUNT(*) FROM tree_buckets t
         WHERE t.account_id = (SELECT account_id FROM sessions WHERE id = ?1)
           AND t.root_id = ?1 AND t.bucket_ts >= ?2 AND t.bucket_ts < ?3 {slot}"
    ))?
    .query_row(params![root.0, from, to], |r| r.get(0))?)
}

/// Basis of every unscoped window share of a tree in the range, combined.
fn impact_basis(
    c: &Connection,
    ctx: &QueryContext<'_>,
    root: SessionId,
    from: i64,
    to: i64,
) -> Result<Option<Basis>> {
    let rows: Vec<(String, Option<f64>, i64, String)> = c
        .prepare_cached(
            "SELECT r.method, r.confidence, r.calibration_version, w.limit_kind
             FROM attributions a JOIN attribution_runs r ON r.window_id = a.window_id
             JOIN limit_windows w ON w.id = a.window_id
             WHERE a.root_session_id = ?1 AND w.scope IS NULL
               AND w.resets_at > ?2 AND w.starts_at < ?3 AND a.est_percent IS NOT NULL",
        )?
        .query_map(params![root.0, from, to], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(Basis::weakest(rows.into_iter().filter_map(
        |(m, conf, version, kind)| {
            let kind = LimitKind::from(kind.as_str());
            let current = ctx
                .calibrations
                .iter()
                .find(|c| c.kind == kind && c.scope.is_none())
                .map_or(0, |c| c.version);
            Method::parse(&m).map(|m| Basis::new(m, conf, version != current))
        },
    )))
}

/// Every window a session tree has a share in, newest first.
pub fn get_session_impact(
    store: &Store,
    ctx: &QueryContext<'_>,
    id: SessionId,
) -> Result<Vec<ImpactRow>> {
    store.read(|c| impact_rows(c, ctx, id))
}

fn impact_rows(c: &Connection, ctx: &QueryContext<'_>, id: SessionId) -> Result<Vec<ImpactRow>> {
    let rows = c
        .prepare_cached(
            "SELECT w.id, w.limit_kind, w.scope, w.starts_at, w.resets_at, w.peak_percent,
                    w.hit_limit, w.estimated, a.est_percent, a.cost_micro_usd,
                    r.method, r.confidence, r.calibration_version
             FROM attributions a JOIN limit_windows w ON w.id = a.window_id
             JOIN attribution_runs r ON r.window_id = a.window_id
             WHERE a.root_session_id = ?1 AND w.account_id = ?2
             ORDER BY w.resets_at DESC, w.id DESC",
        )?
        .query_map(params![id.0, ctx.account.0], |r| {
            let kind: String = r.get(1)?;
            let scope: Option<String> = r.get(2)?;
            let method: String = r.get(10)?;
            let estimated = r.get::<_, i64>(7)? != 0;
            Ok((
                ImpactRow {
                    window_id: r.get(0)?,
                    kind: LimitKind::from(kind.as_str()),
                    scope: scope.and_then(|s| s.parse().ok()),
                    starts_at: r.get(3)?,
                    resets_at: r.get(4)?,
                    peak_percent: r.get(5)?,
                    hit_limit: (!estimated).then_some(r.get::<_, i64>(6)? != 0),
                    estimated,
                    percent: r.get(8)?,
                    cost: MicroUsd(r.get(9)?),
                    basis: Basis::new(Method::CostOnly, None, false),
                },
                Method::parse(&method).unwrap_or(Method::CostOnly),
                r.get::<_, Option<f64>>(11)?,
                r.get::<_, i64>(12)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(rows
        .into_iter()
        .map(|(mut row, method, conf, version)| {
            let current = ctx
                .calibrations
                .iter()
                .find(|c| c.kind == row.kind && c.scope == row.scope)
                .map_or(0, |c| c.version);
            row.basis = Basis::new(method, conf, version != current);
            row
        })
        .collect())
}

/// One session tree over its whole life; `None` for an unknown id. A subagent id opens its
/// main session.
pub fn get_session(
    store: &Store,
    ctx: &QueryContext<'_>,
    id: SessionId,
    live: &[String],
) -> Result<Option<SessionDetail>> {
    let root: Option<i64> = store.read(|c| {
        Ok(c.prepare_cached(
            "SELECT COALESCE(root_id, id) FROM sessions WHERE id = ?1 AND account_id = ?2",
        )?
        .query_row(params![id.0, ctx.account.0], |r| r.get(0))
        .optional()?)
    })?;
    let Some(root) = root.map(SessionId) else {
        return Ok(None);
    };
    let row = store.read(|c| tree_row(c, ctx, root, live))?;
    let Some(session) = row else {
        return Ok(None);
    };
    store
        .read(|c| {
            let (git_branch, cc_version, entrypoint, path): (
                Option<String>,
                Option<String>,
                Option<String>,
                Option<String>,
            ) = c
                .prepare_cached(
                    "SELECT s.git_branch, s.cc_version, s.entrypoint, p.path_norm FROM sessions s
             LEFT JOIN projects p ON p.id = s.project_id WHERE s.id = ?1",
                )?
                .query_row([root.0], |r| {
                    Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
                })?;
            let (timeline, bucket_ms) = timeline(c, root)?;
            let attrs = tree_attrs(c, root)?;
            let mut cwds: Vec<CwdRow> = attrs
                .iter()
                .filter(|a| a.0 == SessionAttrKind::Cwd)
                .map(|a| CwdRow {
                    path: a.1.clone(),
                    first_ts: a.2,
                    last_ts: a.3,
                })
                .collect();
            cwds.sort_by(|a, b| {
                a.first_ts
                    .cmp(&b.first_ts)
                    .then_with(|| a.path.cmp(&b.path))
            });
            let mut efforts: Vec<_> = attrs
                .iter()
                .filter(|a| a.0 == SessionAttrKind::Effort)
                .collect();
            efforts.sort_by(|a, b| b.3.cmp(&a.3).then_with(|| a.1.cmp(&b.1)));
            let by_model = super::overview::model_slices(
                c,
                "WHERE u.account_id = (SELECT account_id FROM sessions WHERE id = ?1)
                   AND u.session_id IN (SELECT id FROM sessions WHERE id = ?1 OR root_id = ?1)",
                [root.0],
            )?;
            Ok(SessionDetail {
                generated_at: ctx.now,
                thinking: thinking(c, root, session.requests)?,
                cwds,
                by_model,
                efforts: efforts
                    .into_iter()
                    .map(|a| EffortRow {
                        level: a.1.clone(),
                        first_ts: a.2,
                        last_ts: a.3,
                    })
                    .collect(),
                fast: attrs.iter().any(|a| a.0 == SessionAttrKind::Speed),
                git_branch,
                cc_version,
                entrypoint,
                path,
                timeline,
                bucket_ms,
                subagents: subagents(c, root)?,
                cache: cache_stats(c, root)?,
                impact: impact_rows(c, ctx, root)?,
                session,
            })
        })
        .map(Some)
}

/// The list row of one tree, all time.
fn tree_row(
    c: &Connection,
    ctx: &QueryContext<'_>,
    root: SessionId,
    live: &[String],
) -> Result<Option<SessionRow>> {
    let row = c
        .prepare_cached(
            "SELECT s.uuid, s.title, s.first_ts, s.last_ts, p.id, p.display_name,
                    COALESCE(SUM(u.cost_micro_usd), 0), COALESCE(SUM(u.input), 0),
                    COALESCE(SUM(u.output), 0), COALESCE(SUM(u.cache_read), 0),
                    COALESCE(SUM(u.cache_w5m + u.cache_w1h), 0),
                    (SELECT COUNT(*) FROM sessions c WHERE c.root_id = s.id),
                    (SELECT COUNT(*) FROM tree_buckets t
                     WHERE t.account_id = s.account_id AND t.root_id = s.id),
                    COALESCE(SUM(u.events), 0)
             FROM sessions s LEFT JOIN projects p ON p.id = s.project_id
             LEFT JOIN usage_5m u
               ON u.account_id = s.account_id
              AND u.session_id IN (SELECT id FROM sessions WHERE id = s.id OR root_id = s.id)
             WHERE s.id = ?1 GROUP BY s.id",
        )?
        .query_row([root.0], |r| {
            let uuid: String = r.get(0)?;
            let title: Option<String> = r.get(1)?;
            let pid: Option<i64> = r.get(4)?;
            let pname: Option<String> = r.get(5)?;
            Ok(SessionRow {
                id: root,
                name: session_name(title.as_deref(), pname.as_deref(), &uuid),
                live: live.contains(&uuid),
                uuid,
                project: pid.zip(pname).map(|(id, name)| ProjectRef {
                    id: ProjectId(id),
                    name,
                }),
                first_ts: r.get(2)?,
                last_ts: r.get(3)?,
                models: Vec::new(),
                cost: MicroUsd(r.get(6)?),
                tokens: TokenSums {
                    input: r.get(7)?,
                    output: r.get(8)?,
                    cache_read: r.get(9)?,
                    cache_write: r.get(10)?,
                },
                subagents: u32::try_from(r.get::<_, i64>(11)?).unwrap_or(0),
                active_ms: r.get::<_, i64>(12)? * BUCKET_MS,
                requests: r.get(13)?,
                weekly_percent: None,
                session_percent: None,
                impact_basis: None,
                transcript_deleted: false,
            })
        })
        .optional()?;
    let Some(mut row) = row else {
        return Ok(None);
    };
    row.models = tree_models(c, root, 0, i64::MAX, None)?;
    row.transcript_deleted = transcript_deleted(c, root)?;
    let impact = impact_rows(c, ctx, root)?;
    let sum = |kind: LimitKind| {
        let v: Vec<f64> = impact
            .iter()
            .filter(|i| i.kind == kind && i.scope.is_none())
            .filter_map(|i| i.percent)
            .collect();
        (!v.is_empty()).then(|| v.iter().sum())
    };
    row.weekly_percent = sum(LimitKind::WeeklyAll);
    row.session_percent = sum(LimitKind::Session);
    row.impact_basis = Basis::weakest(
        impact
            .iter()
            .filter(|i| i.scope.is_none() && i.percent.is_some())
            .map(|i| i.basis),
    );
    Ok(Some(row))
}

/// Distinct `cwd`, `effort` and fast-mode values of a tree, each with its widest span.
fn tree_attrs(
    c: &Connection,
    root: SessionId,
) -> Result<Vec<(SessionAttrKind, String, Timestamp, Timestamp)>> {
    let rows: Vec<(String, String, Timestamp, Timestamp)> = c
        .prepare_cached(
            "SELECT kind, value, MIN(first_ts), MAX(last_ts) FROM session_attrs
             WHERE session_id IN (SELECT id FROM sessions WHERE id = ?1 OR root_id = ?1)
             GROUP BY kind, value",
        )?
        .query_map([root.0], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(rows
        .into_iter()
        .filter_map(|(kind, value, first, last)| {
            let kind = match kind.as_str() {
                "cwd" => SessionAttrKind::Cwd,
                "effort" => SessionAttrKind::Effort,
                "speed" => SessionAttrKind::Speed,
                _ => return None,
            };
            Some((kind, value, first, last))
        })
        .collect())
}

/// Thinking tokens of a tree from its raw events, or `None` when they are incomplete: every
/// event is counted once in `usage_5m.events`, so fewer raw rows than `requests` means
/// retention pruned some of them.
fn thinking(c: &Connection, root: SessionId, requests: i64) -> Result<Option<i64>> {
    let (rows, sum): (i64, i64) = c
        .prepare_cached(
            "SELECT COUNT(*), COALESCE(SUM(thinking), 0) FROM usage_events
             WHERE session_id IN (SELECT id FROM sessions WHERE id = ?1 OR root_id = ?1)",
        )?
        .query_row([root.0], |r| Ok((r.get(0)?, r.get(1)?)))?;
    Ok((rows >= requests).then_some(sum))
}

/// The main transcript was indexed and every file of it is gone now.
fn transcript_deleted(c: &Connection, root: SessionId) -> Result<bool> {
    let (files, present): (i64, i64) = c
        .prepare_cached(
            "SELECT COUNT(*), COALESCE(SUM(deleted_at IS NULL), 0) FROM source_files
             WHERE session_id = ?1",
        )?
        .query_row([root.0], |r| Ok((r.get(0)?, r.get(1)?)))?;
    Ok(files > 0 && present == 0)
}

/// Buckets per model, merged into wider buckets so at most 1,500 bucket times remain.
fn timeline(c: &Connection, root: SessionId) -> Result<(Vec<TimelineBucket>, i64)> {
    let rows: Vec<(i64, String, String, i64)> = c
        .prepare_cached(
            "SELECT u.bucket_ts, m.name, m.family, SUM(u.cost_micro_usd) FROM usage_5m u
             JOIN models m ON m.id = u.model_id
             WHERE u.account_id = (SELECT account_id FROM sessions WHERE id = ?1)
           AND u.session_id IN (SELECT id FROM sessions WHERE id = ?1 OR root_id = ?1)
             GROUP BY +u.bucket_ts, 2 ORDER BY 1",
        )?
        .query_map([root.0], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
        })?
        .collect::<rusqlite::Result<_>>()?;
    let (Some(first), Some(last)) = (rows.first().map(|r| r.0), rows.last().map(|r| r.0)) else {
        return Ok((Vec::new(), BUCKET_MS));
    };
    let span = last - first + BUCKET_MS;
    let max = i64::from(super::MAX_SERIES_POINTS);
    // Whole 5-minute buckets, wide enough that at most `max` remain.
    let buckets = (span + BUCKET_MS - 1) / BUCKET_MS;
    let width = ((buckets + max - 1) / max).max(1) * BUCKET_MS;
    let mut merged: BTreeMap<(i64, String), (String, i64)> = BTreeMap::new();
    for (at, model, family, cost) in rows {
        let b = first + (at - first) / width * width;
        merged.entry((b, model)).or_insert((family, 0)).1 += cost;
    }
    Ok((
        merged
            .into_iter()
            .map(|((at, model), (family, cost))| TimelineBucket {
                at: Timestamp::from_millis(at),
                model,
                family: family.parse().unwrap_or(ModelFamily::Unknown),
                cost: MicroUsd(cost),
            })
            .collect(),
        width,
    ))
}

fn subagents(c: &Connection, root: SessionId) -> Result<Vec<SubagentRow>> {
    let mut rows: Vec<SubagentRow> = c
        .prepare_cached(
            "SELECT s.id, s.uuid, s.title, COALESCE(SUM(u.cost_micro_usd), 0),
                    COALESCE(SUM(u.input), 0), COALESCE(SUM(u.output), 0),
                    COALESCE(SUM(u.cache_read), 0), COALESCE(SUM(u.cache_w5m + u.cache_w1h), 0),
                    s.first_ts, s.last_ts
             FROM sessions s
             LEFT JOIN usage_5m u ON u.account_id = s.account_id AND u.session_id = s.id
             WHERE s.root_id = ?1 GROUP BY s.id ORDER BY 4 DESC, s.id",
        )?
        .query_map([root.0], |r| {
            Ok(SubagentRow {
                id: SessionId(r.get(0)?),
                uuid: r.get(1)?,
                title: r.get(2)?,
                first_ts: r.get(8)?,
                last_ts: r.get(9)?,
                cost: MicroUsd(r.get(3)?),
                tokens: TokenSums {
                    input: r.get(4)?,
                    output: r.get(5)?,
                    cache_read: r.get(6)?,
                    cache_write: r.get(7)?,
                },
                models: Vec::new(),
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    let mut stmt = c.prepare_cached(
        "SELECT m.name FROM usage_5m u JOIN models m ON m.id = u.model_id
         WHERE u.account_id = (SELECT account_id FROM sessions WHERE id = ?1) AND u.session_id = ?1
         GROUP BY m.name ORDER BY SUM(u.cost_micro_usd) DESC",
    )?;
    for row in &mut rows {
        row.models = stmt
            .query_map([row.id.0], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?;
    }
    Ok(rows)
}

/// Hit ratio and the saving of cache reads against full input price, per model.
fn cache_stats(c: &Connection, root: SessionId) -> Result<CacheStats> {
    let rows: Vec<(String, i64, i64, i64, i64)> = c
        .prepare_cached(
            "SELECT m.name, SUM(u.input), SUM(u.cache_read), SUM(u.cache_w5m), SUM(u.cache_w1h)
             FROM usage_5m u JOIN models m ON m.id = u.model_id
             WHERE u.account_id = (SELECT account_id FROM sessions WHERE id = ?1)
           AND u.session_id IN (SELECT id FROM sessions WHERE id = ?1 OR root_id = ?1)
             GROUP BY m.name",
        )?
        .query_map([root.0], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
        })?
        .collect::<rusqlite::Result<_>>()?;
    let pricing = Pricing::claude();
    let (mut input, mut read, mut w5, mut w1) = (0i64, 0i64, 0i64, 0i64);
    let mut savings = 0.0;
    for (model, i, r, a, b) in rows {
        input += i;
        read += r;
        w5 += a;
        w1 += b;
        let (price, _) = pricing.lookup(&model);
        #[allow(clippy::cast_precision_loss)]
        {
            savings += r as f64 * price.input * (1.0 - price.cache_read_mult);
        }
    }
    let all = input + read + w5 + w1;
    #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
    Ok(CacheStats {
        hit_ratio: (all > 0).then(|| read as f64 / all as f64),
        write_5m: w5,
        write_1h: w1,
        savings: MicroUsd(savings.round() as i64),
    })
}

/// Root ids with their cost in `[from, to)`, for the overview and project details.
pub(crate) fn root_costs(
    c: &Connection,
    account: crate::domain::AccountId,
    from: i64,
    to: i64,
) -> Result<HashMap<i64, i64>> {
    let rows = c
        .prepare_cached(&format!(
            "SELECT COALESCE(s.root_id, s.id), SUM(u.cost_micro_usd)
             FROM usage_5m u JOIN sessions s ON s.id = u.session_id
             WHERE u.account_id = ?1 AND {b} >= ?2 AND {b} < ?3 GROUP BY 1",
            b = super::bucket_col(from, to)
        ))?
        .query_map(params![account.0, from, to], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    Ok(rows)
}

/// The folders the session detail may open for a tree: its working directories and the
/// project's path (not an `unresolved:` one). Opening anything else is refused, so the
/// frontend cannot name an arbitrary path.
pub fn session_dirs(store: &Store, ctx: &QueryContext<'_>, id: SessionId) -> Result<Vec<String>> {
    store.read(|c| {
        let root: Option<i64> = c
            .prepare_cached(
                "SELECT COALESCE(root_id, id) FROM sessions WHERE id = ?1 AND account_id = ?2",
            )?
            .query_row(params![id.0, ctx.account.0], |r| r.get(0))
            .optional()?;
        let Some(root) = root.map(SessionId) else {
            return Ok(Vec::new());
        };
        let mut dirs: Vec<String> = tree_attrs(c, root)?
            .into_iter()
            .filter(|a| a.0 == SessionAttrKind::Cwd)
            .map(|a| a.1)
            .collect();
        let project: Option<String> = c
            .prepare_cached(
                "SELECT p.path_norm FROM sessions s JOIN projects p ON p.id = s.project_id
                 WHERE s.id = ?1",
            )?
            .query_row([root.0], |r| r.get(0))
            .optional()?;
        dirs.extend(project.filter(|p| !p.starts_with("unresolved:")));
        Ok(dirs)
    })
}

/// What a launch needs to know about a session tree (Step 18k): the main session's id, its
/// first working directory (else the project's path), and whether it runs or lost its
/// transcript. `None` for an unknown id. A subagent id stands for its main session.
pub fn session_launch(
    store: &Store,
    ctx: &QueryContext<'_>,
    id: SessionId,
    live: &[String],
) -> Result<Option<crate::launch::SessionLaunch>> {
    store.read(|c| {
        let root: Option<(i64, String)> = c
            .prepare_cached(
                "SELECT t.id, t.uuid FROM sessions s JOIN sessions t ON t.id = COALESCE(s.root_id, s.id)
                 WHERE s.id = ?1 AND s.account_id = ?2",
            )?
            .query_row(params![id.0, ctx.account.0], |r| Ok((r.get(0)?, r.get(1)?)))
            .optional()?;
        let Some((root, uuid)) = root else {
            return Ok(None);
        };
        // Claude Code files a transcript under the folder the session started in, and
        // `--resume` looks for it there (ADR-081): the main session's oldest cwd.
        let first_cwd: Option<String> = c
            .prepare_cached(
                "SELECT value FROM session_attrs WHERE session_id = ?1 AND kind = 'cwd'
                 ORDER BY first_ts, value LIMIT 1",
            )?
            .query_row([root], |r| r.get(0))
            .optional()?;
        let project: Option<String> = c
            .prepare_cached(
                "SELECT COALESCE(p.display_path, p.path_norm) FROM sessions s
                 JOIN projects p ON p.id = s.project_id WHERE s.id = ?1",
            )?
            .query_row([root], |r| r.get(0))
            .optional()?
            .filter(|p: &String| !p.starts_with("unresolved:"));
        let tree: Vec<String> = c
            .prepare_cached("SELECT uuid FROM sessions WHERE id = ?1 OR root_id = ?1")?
            .query_map([root], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        Ok(Some(crate::launch::SessionLaunch {
            running: tree.iter().any(|u| live.contains(u)),
            transcript_deleted: transcript_deleted(c, SessionId(root))?,
            dir: first_cwd.or(project),
            uuid,
        }))
    })
}
