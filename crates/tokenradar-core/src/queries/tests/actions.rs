//! Step 18k: active time, requests, thinking, project readings, and what a launch reads.

use super::*;
use crate::export::{ExportFormat, ExportOptions, ExportRequest, export};
use tokenradar_i18n::Locale;

const FIVE: i64 = 5 * MIN;

impl Env {
    /// One event with `thinking` tokens inside its output.
    fn think(&self, session: SessionId, at: i64, thinking: u64) {
        let k = self.key.get() + 1;
        self.key.set(k);
        let mut usage = Usage::default();
        usage.tokens.input = 10;
        usage.tokens.output = 50;
        usage.tokens.thinking = thinking;
        self.store
            .writer()
            .upsert_events(vec![UsageEvent {
                account_id: self.account,
                session_id: session,
                model_id: self.opus,
                ts: ts(at),
                msg_key: MsgKey::from_ids(&format!("t{k}"), &format!("q{k}")),
                usage,
                cost: MicroUsd(1_000),
            }])
            .expect("event");
    }

    fn attr(&self, sid: SessionId, kind: &str, value: &str, first: i64) {
        let (kind, value) = (kind.to_owned(), value.to_owned());
        self.store
            .writer()
            .call(move |c| {
                c.execute(
                    "INSERT INTO session_attrs VALUES (?1, ?2, ?3, ?4, ?4)",
                    rusqlite::params![sid.0, kind, value, first],
                )?;
                Ok(())
            })
            .expect("attr");
    }

    fn first_ts(&self, sid: SessionId, first: i64) {
        self.store
            .writer()
            .call(move |c| {
                c.execute(
                    "UPDATE sessions SET first_ts = ?2, last_ts = ?2 WHERE id = ?1",
                    rusqlite::params![sid.0, first],
                )?;
                Ok(())
            })
            .expect("first_ts");
    }
}

fn opts() -> ExportOptions<'static> {
    ExportOptions {
        hide_paths: true,
        locale: Locale::En,
        temp: &[],
        live: &[],
    }
}

/// main + agent share a bucket; second uses two models in one bucket; third has two buckets.
fn active_fixture(e: &Env) -> (SessionId, SessionId, SessionId) {
    let main = e.session("aaaaaaaa-1111", e.proj_a, Some("main"));
    let agent = e.subagent("agent-a", main);
    let second = e.session("bbbbbbbb-2222", e.proj_a, None);
    let third = e.session("cccccccc-3333", e.proj_b, None);
    e.use_(main, e.opus, T0, 1.0, 0);
    e.use_(main, e.opus, T0 + MIN, 1.0, 0);
    e.use_(main, e.opus, T0 + HOUR, 1.0, 0);
    e.use_(agent, e.sonnet, T0 + HOUR + MIN, 1.0, 0);
    e.use_(agent, e.sonnet, T0 + 2 * HOUR, 1.0, 0);
    e.use_(second, e.opus, T0 + DAY, 1.0, 0);
    e.use_(second, e.sonnet, T0 + DAY + MIN, 1.0, 0);
    e.use_(third, e.opus, T0 + 3 * DAY, 1.0, 0);
    e.use_(third, e.opus, T0 + 3 * DAY + 10 * MIN, 1.0, 0);
    (main, second, third)
}

#[test]
fn active_time_counts_each_tree_bucket_once_and_sorts_both_ways() {
    let e = Env::new();
    let (main, second, third) = active_fixture(&e);
    let cals = [];
    let zone = FixedZone::utc();
    let ctx = e.ctx(&cals, &zone, T0 + 4 * DAY);
    let all = SessionFilter::default();
    let list = |order: SessionOrder| -> Vec<(SessionId, i64)> {
        // One row per page, so the keyset cursor is exercised in both directions.
        let mut out = Vec::new();
        let mut cursor = None;
        loop {
            let page = list_sessions(&e.store, &ctx, &all, order, cursor.as_deref(), Some(1), &[])
                .expect("list");
            out.extend(page.items.iter().map(|r| (r.id, r.active_ms)));
            match page.next {
                Some(n) => cursor = Some(n),
                None => return out,
            }
        }
    };
    let desc = list(SessionSort::Duration.into());
    assert_eq!(
        desc,
        [(main, 3 * FIVE), (third, 2 * FIVE), (second, FIVE)],
        "a bucket shared by the main session and its subagent counts once"
    );
    let asc = list(SessionOrder {
        by: SessionSort::Duration,
        dir: SortDir::Asc,
    });
    assert_eq!(asc, desc.iter().rev().copied().collect::<Vec<_>>());

    // The detail and the export carry the same value.
    let d = get_session(&e.store, &ctx, main, &[])
        .expect("get")
        .expect("found");
    assert_eq!(d.session.active_ms, 3 * FIVE);
    assert_eq!(d.session.requests, 5);
    let json = export(
        &e.store,
        &ctx,
        &ExportRequest::Sessions {
            filter: all.clone(),
        },
        ExportFormat::Json,
        &opts(),
    )
    .expect("json");
    let v: serde_json::Value = serde_json::from_slice(&json).expect("json");
    let row = v["rows"]
        .as_array()
        .expect("rows")
        .iter()
        .find(|r| r["uuid"] == "aaaaaaaa-1111")
        .expect("main row");
    assert_eq!(row["active_ms"], 3 * FIVE);
    assert_eq!(row["requests"], 5);

    // A range counts its own buckets only.
    let ranged = SessionFilter {
        range: Some(TimeRange::new(ts(T0 + 30 * MIN), ts(T0 + DAY))),
        ..SessionFilter::default()
    };
    let rows = list_sessions(
        &e.store,
        &ctx,
        &ranged,
        SessionSort::Duration,
        None,
        None,
        &[],
    )
    .expect("list")
    .items;
    assert_eq!(
        rows.iter()
            .map(|r| (r.id, r.active_ms, r.requests))
            .collect::<Vec<_>>(),
        [(main, 2 * FIVE, 3)]
    );
}

#[test]
fn requests_add_up_to_the_model_table() {
    let e = Env::new();
    let (main, ..) = active_fixture(&e);
    let cals = [];
    let zone = FixedZone::utc();
    let ctx = e.ctx(&cals, &zone, T0 + 4 * DAY);
    let d = get_session(&e.store, &ctx, main, &[])
        .expect("get")
        .expect("found");
    assert_eq!(d.by_model.len(), 2);
    assert_eq!(
        d.by_model.iter().map(|m| m.requests).sum::<i64>(),
        d.session.requests
    );
    let listed = list_sessions(
        &e.store,
        &ctx,
        &SessionFilter::default(),
        SessionSort::Cost,
        None,
        None,
        &[],
    )
    .expect("list");
    let row = listed.items.iter().find(|r| r.id == main).expect("main");
    assert_eq!(row.requests, d.session.requests);
}

#[test]
fn thinking_is_unknown_once_retention_pruned_events() {
    let e = Env::new();
    let main = e.session("dddddddd-4444", e.proj_a, None);
    let agent = e.subagent("agent-d", main);
    e.think(main, T0, 30);
    e.think(agent, T0 + HOUR, 12);
    let cals = [];
    let zone = FixedZone::utc();
    let ctx = e.ctx(&cals, &zone, T0 + DAY);
    let thinking = || {
        get_session(&e.store, &ctx, main, &[])
            .expect("get")
            .expect("found")
            .thinking
    };
    assert_eq!(thinking(), Some(42), "the subagent's thinking counts");
    e.store
        .writer()
        .prune_raw_events(ts(T0 + 30 * MIN))
        .expect("prune");
    assert_eq!(thinking(), None, "a partial sum is never shown");
}

#[test]
fn project_detail_reads_active_days_first_seen_and_per_session() {
    let e = Env::new();
    let early = e.session("eeeeeeee-5555", e.proj_a, None);
    let late = e.session("ffffffff-6666", e.proj_a, None);
    // T0 is 10:00 UTC: 23:00 UTC is still day 0 in UTC, but day 1 at UTC+3.
    e.use_(early, e.opus, T0, 2.0, 0);
    e.use_(late, e.opus, T0 + 13 * HOUR, 1.0, 0);
    e.first_ts(early, T0);
    e.first_ts(late, T0 + 13 * HOUR);
    let cals = [];
    let detail = |zone: &dyn LocalZone, range: Option<TimeRange>| {
        let ctx = e.ctx(&cals, zone, T0 + 2 * DAY);
        get_project(&e.store, &ctx, e.proj_a, range, &[])
            .expect("get")
            .expect("found")
    };
    let utc = FixedZone::utc();
    let d = detail(&utc, None);
    assert_eq!(d.project.active_days, Some(1));
    assert_eq!(d.first_seen, Some(ts(T0)));
    assert_eq!(d.per_session, Some(MicroUsd(1_500_000)));
    let plus3 = FixedZone::offset(3 * HOUR);
    assert_eq!(detail(&plus3, None).project.active_days, Some(2));
    // A range without usage: zero days, no average, first seen is still all time.
    let empty = detail(&utc, Some(TimeRange::new(ts(T0 + DAY), ts(T0 + 2 * DAY))));
    assert_eq!(empty.project.active_days, Some(0));
    assert_eq!(empty.per_session, None);
    assert_eq!(empty.first_seen, Some(ts(T0)));

    // The export carries the same count.
    let ctx = e.ctx(&cals, &plus3, T0 + 2 * DAY);
    let json = export(
        &e.store,
        &ctx,
        &ExportRequest::Projects {
            filter: ProjectFilter::default(),
        },
        ExportFormat::Json,
        &opts(),
    )
    .expect("json");
    let v: serde_json::Value = serde_json::from_slice(&json).expect("json");
    assert_eq!(v["rows"][0]["active_days"], 2);
}

#[test]
fn session_launch_uses_the_first_cwd_and_flags_running_and_deleted() {
    let e = Env::new();
    let main = e.session("abcdef01-7777", e.proj_a, None);
    let agent = e.subagent("agent-l", main);
    e.use_(main, e.opus, T0, 1.0, 0);
    let cals = [];
    let zone = FixedZone::utc();
    let ctx = e.ctx(&cals, &zone, T0 + DAY);
    let launch = |id: SessionId, live: &[String]| {
        session_launch(&e.store, &ctx, id, live)
            .expect("launch")
            .expect("found")
    };

    // No cwd recorded: the project's path.
    let l = launch(main, &[]);
    assert_eq!(l.uuid, "abcdef01-7777");
    assert_eq!(l.dir.as_deref(), Some("d:/work/alpha"));
    assert!(!l.running && !l.transcript_deleted);

    // The main session's oldest cwd wins; a subagent's does not count.
    e.attr(main, "cwd", "D:/work/alpha/sub", T0 + HOUR);
    e.attr(main, "cwd", "D:/work/alpha", T0);
    e.attr(agent, "cwd", "D:/work/elsewhere", T0 - HOUR);
    let l = launch(agent, &[]);
    assert_eq!(l.uuid, "abcdef01-7777", "a subagent id stands for its tree");
    assert_eq!(l.dir.as_deref(), Some("D:/work/alpha"));

    // A running subagent makes the tree running.
    assert!(launch(main, &["agent-l".to_owned()]).running);

    assert_eq!(
        session_launch(&e.store, &ctx, SessionId(9_999), &[]).expect("launch"),
        None
    );
}

/// `tree_buckets` equals what `usage_5m` gives per tree and bucket.
fn assert_tree_buckets_match(e: &Env) {
    let read = |sql: &'static str| -> Vec<(i64, i64, i64)> {
        e.store
            .read(|c| {
                Ok(c.prepare(sql)?
                    .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
                    .collect::<rusqlite::Result<_>>()?)
            })
            .expect("read")
    };
    let stored = read("SELECT root_id, bucket_ts, events FROM tree_buckets ORDER BY 1, 2");
    let derived = read(
        "SELECT COALESCE(s.root_id, s.id), u.bucket_ts, SUM(u.events)
         FROM usage_5m u JOIN sessions s ON s.id = u.session_id
         GROUP BY 1, 2 HAVING SUM(u.events) > 0 ORDER BY 1, 2",
    );
    assert_eq!(stored, derived);
}

#[test]
fn tree_buckets_follow_events_and_a_late_root() {
    let e = Env::new();
    active_fixture(&e);
    assert_tree_buckets_match(&e);

    // A subagent indexed before its main session was known: its own tree first.
    let main = e.session("99999999-0000", e.proj_a, None);
    let orphan = e
        .store
        .writer()
        .upsert_session(SessionSpec::new(
            e.account,
            "agent-late",
            SessionKind::Subagent,
        ))
        .expect("orphan");
    e.use_(main, e.opus, T0 + 5 * DAY, 1.0, 0);
    e.use_(orphan, e.opus, T0 + 5 * DAY + MIN, 1.0, 0);
    e.use_(orphan, e.opus, T0 + 5 * DAY + HOUR, 1.0, 0);
    assert_tree_buckets_match(&e);
    // The root arrives: the subagent's buckets move into the main session's tree.
    e.subagent("agent-late", main);
    assert_tree_buckets_match(&e);
    let cals = [];
    let zone = FixedZone::utc();
    let ctx = e.ctx(&cals, &zone, T0 + 6 * DAY);
    let d = get_session(&e.store, &ctx, main, &[])
        .expect("get")
        .expect("found");
    assert_eq!(
        d.session.active_ms,
        2 * FIVE,
        "the shared bucket counts once"
    );
}
