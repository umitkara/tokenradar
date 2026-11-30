// Synthetic counts are tiny; sign and precision casts cannot lose information here.
#![allow(
    clippy::cast_possible_wrap,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]

use std::collections::BTreeMap;

use proptest::prelude::*;
use rusqlite::Connection;

use super::testutil::{Fixture, account_spec, memory_db, seed};
use super::*;
use crate::domain::{
    BUCKET_MS, CompactEvent, LimitKind, Scope, SessionKind, SessionTitle, Source, TitleSource,
};
use crate::pricing::Pricing;

fn upsert(conn: &mut Connection, batch: &[UsageEvent]) -> UpsertStats {
    let tx = conn.transaction().expect("tx");
    let stats = events::upsert(&tx, batch).expect("upsert");
    tx.commit().expect("commit");
    stats
}

/// `usage_5m` as `(session, model, bucket) → [input, output, cache_read, w5m, w1h, cost, events]`.
type Rollup = BTreeMap<(i64, i64, i64), [i64; 7]>;

fn rollup(conn: &Connection) -> Rollup {
    let mut stmt = conn
        .prepare(
            "SELECT session_id, model_id, bucket_ts, input, output, cache_read, cache_w5m,
                    cache_w1h, cost_micro_usd, events FROM usage_5m",
        )
        .expect("prepare");
    stmt.query_map([], |r| {
        Ok((
            (r.get(0)?, r.get(1)?, r.get(2)?),
            [
                r.get(3)?,
                r.get(4)?,
                r.get(5)?,
                r.get(6)?,
                r.get(7)?,
                r.get(8)?,
                r.get(9)?,
            ],
        ))
    })
    .expect("query")
    .collect::<rusqlite::Result<_>>()
    .expect("rows")
}

/// The rollup computed from scratch out of the final event per key.
fn expected_rollup(finals: impl IntoIterator<Item = UsageEvent>) -> Rollup {
    let mut out = Rollup::new();
    for e in finals {
        let t = e.usage.tokens;
        let row = out
            .entry((e.session_id.0, e.model_id.0, e.ts.bucket_5m().as_millis()))
            .or_default();
        for (slot, v) in row.iter_mut().zip([
            t.input as i64,
            t.output as i64,
            t.cache_read as i64,
            t.cache_w5m as i64,
            t.cache_w1h as i64,
            e.cost.0,
            1,
        ]) {
            *slot += v;
        }
    }
    out
}

fn event_count(conn: &Connection) -> i64 {
    conn.query_row("SELECT COUNT(*) FROM usage_events", [], |r| r.get(0))
        .expect("count")
}

// --- Migrations and PRAGMAs ---------------------------------------------------------------

#[test]
fn migrations_run_once_and_reopen_is_idempotent() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("nested").join("tokenradar.db");
    let account = {
        let store = Store::open(&path).expect("first open");
        store
            .writer()
            .upsert_account(account_spec("C:/a"))
            .expect("account")
    };
    let store = Store::open(&path).expect("second open");
    let (version, tables): (i64, i64) = store
        .read(|c| {
            Ok((
                c.query_row("PRAGMA user_version", [], |r| r.get(0))?,
                c.query_row(
                    "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table'",
                    [],
                    |r| r.get(0),
                )?,
            ))
        })
        .expect("read");
    assert_eq!(version, migrate::LATEST);
    // v6 (Step 18g) added `digests`, v7 (Step 18k) `tree_buckets`.
    assert_eq!(tables, 19);
    // Data survives and the account keeps its id.
    assert_eq!(
        store
            .writer()
            .upsert_account(account_spec("C:/a"))
            .expect("account"),
        account
    );
}

#[test]
fn newer_schema_is_refused() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("db");
    drop(Store::open(&path).expect("open"));
    Connection::open(&path)
        .expect("raw")
        .pragma_update(None, "user_version", 99)
        .expect("bump");
    assert!(matches!(
        Store::open(&path),
        Err(StoreError::SchemaTooNew { found: 99, supported }) if supported == migrate::LATEST
    ));
}

#[test]
fn writer_pragmas_are_applied() {
    use rusqlite::types::Value::{Integer, Text};

    let dir = tempfile::tempdir().expect("tempdir");
    let store = Store::open(dir.path().join("db")).expect("open");
    let pragmas = store
        .writer()
        .call(|c| {
            let get = |p: &str| {
                c.query_row(&format!("PRAGMA {p}"), [], |r| {
                    r.get::<_, rusqlite::types::Value>(0)
                })
            };
            Ok([
                get("journal_mode")?,
                get("synchronous")?,
                get("foreign_keys")?,
                get("busy_timeout")?,
                get("temp_store")?,
                get("cache_size")?,
                get("auto_vacuum")?,
            ])
        })
        .expect("pragmas");
    assert_eq!(
        pragmas,
        [
            Text("wal".into()),
            Integer(1),
            Integer(1),
            Integer(5000),
            Integer(2),
            Integer(-8000),
            Integer(2)
        ]
    );
}

#[test]
fn foreign_keys_are_enforced() {
    let mut conn = memory_db();
    let fx = seed(&conn);
    let mut e = fx.event(1, 10, 0, 0, 0);
    e.session_id = SessionId(9999);
    let tx = conn.transaction().expect("tx");
    assert!(events::upsert(&tx, &[e]).is_err());
}

// --- Deduplication ------------------------------------------------------------------------

#[test]
fn same_key_growing_output_replaces_and_diffs_the_rollup() {
    let mut conn = memory_db();
    let fx = seed(&conn);
    let partial = fx.event(1, 5, 1_000, 0, 0);
    let complete = fx.event(1, 900, 1_000, 0, 0);

    assert_eq!(upsert(&mut conn, &[partial]).inserted, 1);
    let stats = upsert(&mut conn, std::slice::from_ref(&complete));
    assert_eq!(
        stats,
        UpsertStats {
            updated: 1,
            ..UpsertStats::default()
        }
    );

    assert_eq!(event_count(&conn), 1);
    assert_eq!(rollup(&conn), expected_rollup([complete]));
}

#[test]
fn same_key_shrinking_output_keeps_the_stored_event() {
    let mut conn = memory_db();
    let fx = seed(&conn);
    let complete = fx.event(1, 900, 1_000, 0, 0);
    let partial = fx.event(1, 5, 1_000, 0, 0);

    upsert(&mut conn, std::slice::from_ref(&complete));
    let stats = upsert(&mut conn, &[partial]);
    assert_eq!(
        stats,
        UpsertStats {
            kept_existing: 1,
            ..UpsertStats::default()
        }
    );
    assert_eq!(rollup(&conn), expected_rollup([complete]));
}

#[test]
fn equal_output_in_one_session_takes_the_latest_line() {
    let mut conn = memory_db();
    let fx = seed(&conn);
    let first = fx.event(1, 50, 1_000, 0, 0);
    let later = fx.event(1, 50, 2_000, 0, 1);
    upsert(&mut conn, &[first, later.clone()]);
    assert_eq!(rollup(&conn), expected_rollup([later]));
}

#[test]
fn equal_output_across_sessions_has_an_order_independent_owner() {
    // `s-0` < `s-1`, both main: `s-0` owns the response whichever copy comes first.
    for order in [[0, 1], [1, 0]] {
        let mut conn = memory_db();
        let fx = seed(&conn);
        let copies = order.map(|s| fx.event(1, 50, 1_000 + s as i64, s, 0));
        upsert(&mut conn, &copies);
        assert_eq!(
            rollup(&conn),
            expected_rollup([fx.event(1, 50, 1_000, 0, 0)])
        );
    }
    // A main session beats a subagent even when the subagent's uuid sorts first.
    for sub_first in [true, false] {
        let mut conn = memory_db();
        let fx = seed(&conn);
        let mut spec = SessionSpec::new(fx.account, "agent-0", SessionKind::Subagent);
        spec.parent_id = Some(fx.sessions[1]);
        let sub = catalog::upsert_session(&conn, &spec).expect("subagent");
        let main = fx.event(1, 50, 1_000, 1, 0);
        let mut copy = main.clone();
        copy.session_id = sub;
        let batch = if sub_first {
            [copy, main.clone()]
        } else {
            [main.clone(), copy]
        };
        upsert(&mut conn, &batch);
        assert_eq!(rollup(&conn), expected_rollup([main]));
    }
}

#[test]
fn same_key_in_another_bucket_moves_between_buckets() {
    let mut conn = memory_db();
    let fx = seed(&conn);
    let early = fx.event(1, 5, BUCKET_MS - 1, 0, 0);
    let late = fx.event(1, 500, BUCKET_MS + 1, 0, 1);
    // A second event keeps the old bucket alive to check it is decremented, not dropped.
    let neighbour = fx.event(2, 7, 10, 0, 0);

    upsert(&mut conn, &[early, neighbour.clone()]);
    upsert(&mut conn, std::slice::from_ref(&late));
    assert_eq!(rollup(&conn), expected_rollup([neighbour, late.clone()]));

    // When the moved event was alone in its bucket, the emptied row disappears.
    let mut conn = memory_db();
    let fx = seed(&conn);
    upsert(&mut conn, &[fx.event(1, 5, 0, 0, 0)]);
    upsert(&mut conn, &[fx.event(1, 6, BUCKET_MS * 3, 0, 0)]);
    let rows = rollup(&conn);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows.keys().next().map(|k| k.2), Some(BUCKET_MS * 3));
}

#[test]
fn rollup_totals_match_the_raw_events() {
    let mut conn = memory_db();
    let fx = seed(&conn);
    let batch: Vec<_> = (0..20)
        .map(|i| fx.event(i, u64::from(i) * 10, i64::from(i) * 60_000, 0, 0))
        .collect();
    upsert(&mut conn, &batch);
    let totals = events::rollup_totals(&conn, fx.account).expect("totals");
    let raw: [i64; 7] = conn
        .query_row(
            "SELECT SUM(input), SUM(output), SUM(cache_read), SUM(cache_w5m), SUM(cache_w1h),
                    SUM(cost_micro_usd), COUNT(*) FROM usage_events",
            [],
            |r| {
                Ok([
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                    r.get(6)?,
                ])
            },
        )
        .expect("raw");
    assert_eq!(totals.map(|v| v as i64), raw);
}

/// One generated line: `(key, output, ts, session, model)`.
type Line = (u8, u64, i64, usize, usize);

fn line() -> impl Strategy<Value = Line> {
    (
        0u8..6,
        0u64..40,
        0i64..(4 * BUCKET_MS),
        0usize..2,
        0usize..2,
    )
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(1000))]

    /// Duplicate and partial lines in any order and any batch split give the same rollup as
    /// summing only the final event of each key.
    #[test]
    fn rollup_equals_rollup_of_final_events(
        lines in prop::collection::vec(line(), 1..40),
        splits in prop::collection::vec(1usize..8, 1..10),
    ) {
        let mut conn = memory_db();
        let fx: Fixture = seed(&conn);
        let events: Vec<UsageEvent> =
            lines.iter().map(|&(k, out, ts, s, m)| fx.event(k, out, ts, s, m)).collect();

        let mut rest = &events[..];
        let mut sizes = splits.iter().cycle();
        while !rest.is_empty() {
            let n = (*sizes.next().unwrap_or(&1)).min(rest.len());
            upsert(&mut conn, &rest[..n]);
            rest = &rest[n..];
        }

        // Oracle: per key, the largest output; on ties the smaller session index (`s-0` sorts
        // before `s-1`), then the latest line.
        let mut finals: BTreeMap<u8, (u64, UsageEvent)> = BTreeMap::new();
        for (&(key, output, ..), e) in lines.iter().zip(&events) {
            let replace = match finals.get(&key) {
                None => true,
                Some((best, b)) => {
                    output > *best || (output == *best && e.session_id <= b.session_id)
                }
            };
            if replace {
                finals.insert(key, (output, e.clone()));
            }
        }
        prop_assert_eq!(event_count(&conn), finals.len() as i64);
        prop_assert_eq!(rollup(&conn), expected_rollup(finals.into_values().map(|(_, e)| e)));
    }
}

// --- Retention ----------------------------------------------------------------------------

#[test]
fn pruning_deletes_raw_events_but_keeps_the_rollup() {
    let mut conn = memory_db();
    let fx = seed(&conn);
    let batch: Vec<_> = (0..30)
        .map(|i| fx.event(i, 100 + u64::from(i), i64::from(i) * BUCKET_MS, 0, 0))
        .collect();
    upsert(&mut conn, &batch);
    let before = rollup(&conn);

    let cutoff = Timestamp::from_millis(20 * BUCKET_MS);
    let stats = retention::prune_raw_events(&mut conn, cutoff).expect("prune");
    assert_eq!(stats.deleted, 20);
    assert_eq!(event_count(&conn), 10);
    assert_eq!(rollup(&conn), before);

    // Re-indexing a pruned line must not count it twice.
    let again = upsert(&mut conn, &batch);
    assert_eq!(again.skipped_pruned, 20);
    assert_eq!(again.updated, 10);
    assert_eq!(rollup(&conn), before);

    // The watermark never moves back.
    retention::prune_raw_events(&mut conn, Timestamp::from_millis(0)).expect("prune");
    assert_eq!(
        retention::watermark(&conn, fx.account).expect("wm"),
        Some(cutoff)
    );
}

#[test]
fn accounts_added_after_pruning_index_their_history() {
    let mut conn = memory_db();
    let _fx = seed(&conn);
    retention::prune_raw_events(&mut conn, Timestamp::from_millis(10 * BUCKET_MS)).expect("prune");

    let account =
        catalog::upsert_account(&conn, &account_spec("D:/other"), Timestamp::from_millis(0))
            .expect("acct");
    let session =
        catalog::upsert_session(&conn, &SessionSpec::new(account, "x", SessionKind::Main))
            .expect("s");
    let model = catalog::upsert_model(&conn, "claude-opus-5-5", ModelFamily::Opus).expect("m");
    let fx2 = Fixture {
        account,
        sessions: [session; 2],
        models: [model; 2],
    };
    let stats = upsert(&mut conn, &[fx2.event(1, 10, 0, 0, 0)]);
    assert_eq!(stats.inserted, 1);
}

// --- Catalog, snapshots, kv ---------------------------------------------------------------

#[test]
fn session_upsert_merges_fields_and_widens_the_time_range() {
    let conn = memory_db();
    let fx = seed(&conn);
    let mut spec = SessionSpec::new(fx.account, "abc", SessionKind::Main);
    spec.title = Some(title("First title", TitleSource::Ai));
    spec.first_ts = Some(Timestamp::from_millis(500));
    spec.last_ts = Some(Timestamp::from_millis(600));
    let id = catalog::upsert_session(&conn, &spec).expect("insert");

    let mut later = SessionSpec::new(fx.account, "abc", SessionKind::Main);
    later.git_branch = Some("main".into());
    later.first_ts = Some(Timestamp::from_millis(100));
    later.last_ts = Some(Timestamp::from_millis(550));
    assert_eq!(catalog::upsert_session(&conn, &later).expect("merge"), id);

    let stored = catalog::session(&conn, id)
        .expect("read")
        .expect("exists")
        .spec;
    assert_eq!(stored.title, Some(title("First title", TitleSource::Ai)));
    assert_eq!(stored.git_branch.as_deref(), Some("main"));
    assert_eq!(stored.first_ts, Some(Timestamp::from_millis(100)));
    assert_eq!(stored.last_ts, Some(Timestamp::from_millis(600)));
}

fn title(text: &str, source: TitleSource) -> SessionTitle {
    SessionTitle {
        text: text.into(),
        source,
    }
}

#[test]
fn session_title_is_replaced_only_by_an_equal_or_stronger_source() {
    let conn = memory_db();
    let fx = seed(&conn);
    let upsert_title = |t: SessionTitle| {
        let mut spec = SessionSpec::new(fx.account, "titled", SessionKind::Main);
        spec.title = Some(t);
        let id = catalog::upsert_session(&conn, &spec).expect("upsert");
        catalog::session(&conn, id)
            .expect("read")
            .expect("exists")
            .spec
            .title
    };
    assert_eq!(
        upsert_title(title("ai 1", TitleSource::Ai)),
        Some(title("ai 1", TitleSource::Ai))
    );
    assert_eq!(
        upsert_title(title("ai 2", TitleSource::Ai)),
        Some(title("ai 2", TitleSource::Ai))
    );
    let custom = title("mine", TitleSource::Custom);
    assert_eq!(upsert_title(custom.clone()), Some(custom.clone()));
    // A later generated or agent title must not overwrite the user's own name.
    assert_eq!(
        upsert_title(title("ai 3", TitleSource::Ai)),
        Some(custom.clone())
    );
    assert_eq!(
        upsert_title(title("agent", TitleSource::Agent)),
        Some(custom)
    );
    let renamed = title("renamed", TitleSource::Custom);
    assert_eq!(upsert_title(renamed.clone()), Some(renamed));
}

#[test]
fn account_and_project_upserts_are_keyed_by_identity() {
    let conn = memory_db();
    let a = catalog::upsert_account(&conn, &account_spec("C:/x"), Timestamp::from_millis(1))
        .expect("a");
    let mut relabeled = account_spec("C:/x");
    relabeled.label = "Work".into();
    relabeled.plan = Some("max".into());
    assert_eq!(
        catalog::upsert_account(&conn, &relabeled, Timestamp::from_millis(2)).expect("a"),
        a
    );
    let stored = catalog::account(&conn, a).expect("read").expect("exists");
    assert_eq!(stored.spec, relabeled);
    assert_eq!(stored.created_at, Timestamp::from_millis(1));

    let spec = ProjectSpec {
        account_id: a,
        path_norm: "d:\\projects\\x".into(),
        display_name: "x".into(),
        display_path: None,
    };
    let p = catalog::upsert_project(&conn, &spec).expect("p");
    assert_eq!(catalog::upsert_project(&conn, &spec).expect("p"), p);

    // Schema v5: the recorded path fills in, and a key without one keeps it.
    let display = |conn: &rusqlite::Connection| -> Option<String> {
        conn.query_row(
            "SELECT display_path FROM projects WHERE id = ?1",
            [p],
            |r| r.get(0),
        )
        .expect("read")
    };
    assert_eq!(display(&conn), None);
    let cased = ProjectSpec {
        display_path: Some("D:\\Projects\\x".into()),
        ..spec.clone()
    };
    assert_eq!(catalog::upsert_project(&conn, &cased).expect("p"), p);
    assert_eq!(catalog::upsert_project(&conn, &spec).expect("p"), p);
    assert_eq!(display(&conn).as_deref(), Some("D:\\Projects\\x"));
}

#[test]
fn unknown_model_family_is_upgraded_once_known() {
    let conn = memory_db();
    let id = catalog::upsert_model(&conn, "claude-opus-6", ModelFamily::Unknown).expect("m");
    assert_eq!(
        catalog::upsert_model(&conn, "claude-opus-6", ModelFamily::Opus).expect("m"),
        id
    );
    assert_eq!(
        catalog::upsert_model(&conn, "claude-opus-6", ModelFamily::Unknown).expect("m"),
        id
    );
    let family: String = conn
        .query_row("SELECT family FROM models WHERE id = ?1", [id], |r| {
            r.get(0)
        })
        .expect("family");
    assert_eq!(family, "opus");
}

fn observation(
    account: AccountId,
    kind: LimitKind,
    percent: f64,
    at: i64,
    source: Source,
) -> LimitObservation {
    LimitObservation {
        account,
        kind,
        scope: None,
        percent,
        resets_at: Some(Timestamp::from_millis(at + 1000)),
        severity: None,
        source,
        session_uuid: None,
        observed_at: Timestamp::from_millis(at),
    }
}

#[test]
fn snapshots_round_trip_and_estimates_are_refused() {
    let dir = tempfile::tempdir().expect("tempdir");
    let store = Store::open(dir.path().join("db")).expect("open");
    let w = store.writer();
    let a = w.upsert_account(account_spec("C:/x")).expect("a");

    w.insert_snapshot(observation(a, LimitKind::Session, 10.0, 100, Source::Api))
        .expect("s");
    w.insert_snapshot(observation(
        a,
        LimitKind::Session,
        20.0,
        200,
        Source::Statusline,
    ))
    .expect("s");
    let mut scoped = observation(a, LimitKind::WeeklyScoped, 5.0, 150, Source::Api);
    scoped.scope = Some(Scope::Model("Fable".into()));
    w.insert_snapshot(scoped.clone()).expect("s");
    w.insert_snapshot(observation(
        a,
        LimitKind::Other("monthly".into()),
        1.0,
        50,
        Source::Api,
    ))
    .expect("s");

    assert!(matches!(
        w.insert_snapshot(observation(
            a,
            LimitKind::Session,
            99.0,
            300,
            Source::Estimate
        )),
        Err(StoreError::EstimateNotPersisted)
    ));

    let latest = store.latest_snapshots(a).expect("latest");
    assert_eq!(latest.len(), 3);
    assert!(latest.contains(&observation(
        a,
        LimitKind::Session,
        20.0,
        200,
        Source::Statusline
    )));
    assert!(latest.contains(&scoped));

    // Per source: the session's API reading is kept beside the newer statusline one.
    let by_source = store.latest_snapshots_by_source(a).expect("by source");
    assert_eq!(by_source.len(), 4);
    assert!(by_source.contains(&observation(a, LimitKind::Session, 10.0, 100, Source::Api)));

    let window = store
        .snapshots_between(a, Timestamp::from_millis(100), Timestamp::from_millis(200))
        .expect("between");
    assert_eq!(
        window
            .iter()
            .map(|o| o.observed_at.as_millis())
            .collect::<Vec<_>>(),
        [100, 150]
    );
}

#[test]
fn kv_set_get_delete() {
    let dir = tempfile::tempdir().expect("tempdir");
    let store = Store::open(dir.path().join("db")).expect("open");
    assert_eq!(store.kv_get("k").expect("get"), None);
    store.writer().kv_set("k".into(), "1".into()).expect("set");
    store.writer().kv_set("k".into(), "2".into()).expect("set");
    assert_eq!(store.kv_get("k").expect("get").as_deref(), Some("2"));
    store.writer().kv_delete("k".into()).expect("delete");
    assert_eq!(store.kv_get("k").expect("get"), None);
}

// --- Threading ----------------------------------------------------------------------------

#[test]
fn readers_see_commits_while_the_writer_keeps_going() {
    let dir = tempfile::tempdir().expect("tempdir");
    let store = Store::open(dir.path().join("db")).expect("open");
    let fx = store
        .writer()
        .call(|c| {
            let fx = seed(c);
            Ok((fx.account, fx.sessions, fx.models))
        })
        .expect("seed");
    let fx = Fixture {
        account: fx.0,
        sessions: fx.1,
        models: fx.2,
    };

    let reader = {
        let store = store.clone();
        std::thread::spawn(move || {
            let mut last = 0;
            for _ in 0..200 {
                let n: i64 = store
                    .read(|c| {
                        Ok(c.query_row("SELECT COUNT(*) FROM usage_events", [], |r| r.get(0))?)
                    })
                    .expect("read");
                assert!(n >= last, "reads must never go back in time");
                last = n;
            }
        })
    };
    for chunk in 0..50u8 {
        let batch = (0..5)
            .map(|i| fx.event(chunk * 5 + i, 10, 0, 0, 0))
            .collect();
        store.writer().upsert_events(batch).expect("write");
    }
    reader.join().expect("reader thread");
    let n: i64 = store
        .read(|c| Ok(c.query_row("SELECT COUNT(*) FROM usage_events", [], |r| r.get(0))?))
        .expect("read");
    assert_eq!(n, 250);
}

#[test]
fn calls_after_shutdown_fail_cleanly() {
    let dir = tempfile::tempdir().expect("tempdir");
    let store = Store::open(dir.path().join("db")).expect("open");
    store.writer().shutdown();
    assert!(matches!(
        store.writer().kv_set("k".into(), "v".into()),
        Err(StoreError::WriterGone)
    ));
}

#[test]
fn release_memory_keeps_the_store_usable() {
    let dir = tempfile::tempdir().expect("tempdir");
    let store = Store::open(dir.path().join("db")).expect("open");
    store.kv_get("warm").expect("read");
    store.release_memory().expect("release");
    store
        .writer()
        .kv_set("k".into(), "v".into())
        .expect("write");
    assert_eq!(store.kv_get("k").expect("read").as_deref(), Some("v"));
}

// --- Step 12n: compact events -------------------------------------------------------------

fn compact(uuid: &str, session: &str, trigger: crate::domain::CompactTrigger) -> CompactEvent {
    CompactEvent {
        uuid: uuid.into(),
        session_uuid: session.into(),
        at: Timestamp::from_millis(1_000),
        trigger,
        pre_tokens: Some(180_000),
    }
}

#[test]
fn compact_counts_split_by_trigger_and_ignore_copies() {
    use crate::domain::CompactTrigger::{Auto, Manual, Other};
    let mut conn = memory_db();
    seed(&conn);
    let batch = IndexBatch {
        compacts: vec![
            compact("c-1", "s-0", Auto),
            compact("c-2", "s-0", Auto),
            compact("c-3", "s-0", Manual),
            compact("c-4", "s-0", Other),
        ],
        ..IndexBatch::default()
    };
    index::commit(&mut conn, &batch).expect("commit");
    // The same records again, as a resumed session's copy or a re-read file brings them.
    let again = IndexBatch {
        compacts: vec![compact("c-1", "s-0", Auto), compact("c-3", "s-0", Manual)],
        ..IndexBatch::default()
    };
    index::commit(&mut conn, &again).expect("commit");
    assert_eq!(
        index::compact_counts(&conn, "s-0").expect("counts"),
        Some(CompactCounts {
            auto: 2,
            manual: 1,
            other: 1
        })
    );
    // Indexed but never compacted: zero, which is worth showing.
    assert_eq!(
        index::compact_counts(&conn, "s-1").expect("counts"),
        Some(CompactCounts::default())
    );
    // Not indexed (yet): unknown, not zero.
    assert_eq!(index::compact_counts(&conn, "nope").expect("counts"), None);
}

#[test]
fn upgrading_from_schema_1_rereads_every_live_file() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("tokenradar.db");
    {
        let conn = Connection::open(&path).expect("open");
        conn.execute_batch(include_str!("migrations/0001_init.sql"))
            .expect("schema 1");
        conn.pragma_update(None, "user_version", 1)
            .expect("version");
        let account =
            catalog::upsert_account(&conn, &account_spec("C:/a"), Timestamp::from_millis(0))
                .expect("account");
        for (p, deleted) in [("live.jsonl", None), ("gone.jsonl", Some(5_i64))] {
            conn.execute(
                "INSERT INTO source_files (account_id, path, kind, size, mtime, offset, deleted_at)
                 VALUES (?1, ?2, 'main', 900, 77, 900, ?3)",
                rusqlite::params![account, p, deleted],
            )
            .expect("file");
        }
    }
    let store = Store::open(&path).expect("migrate");
    let rows: Vec<(String, i64, i64, i64)> = store
        .read(|c| {
            let mut stmt =
                c.prepare("SELECT path, size, mtime, offset FROM source_files ORDER BY path")?;
            let rows = stmt
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
                .collect::<rusqlite::Result<_>>()?;
            Ok(rows)
        })
        .expect("read");
    assert_eq!(
        rows,
        vec![
            // A deleted file keeps its state; it is not on disk to read again.
            ("gone.jsonl".into(), 900, 77, 900),
            ("live.jsonl".into(), 0, 0, 0),
        ]
    );
}

#[test]
fn models_used_since_reads_the_rollup() {
    let mut conn = memory_db();
    let fx = seed(&conn);
    upsert(
        &mut conn,
        &[
            fx.event(1, 10, 0, 0, 0),
            fx.event(2, 10, 10 * BUCKET_MS, 0, 1),
        ],
    );
    let names = |since: i64| {
        catalog::models_used_since(&conn, fx.account, Timestamp::from_millis(since))
            .expect("models")
    };
    assert_eq!(names(0), ["claude-opus-5-5", "claude-sonnet-5-5"]);
    // Bucket granularity: a time inside the bucket still counts the bucket.
    assert_eq!(names(10 * BUCKET_MS + 1), ["claude-sonnet-5-5"]);
    assert_eq!(names(11 * BUCKET_MS), Vec::<String>::new());
}

// --- Re-pricing after a price table change (ADR-057) --------------------------------------

/// Two versions of a small price table: the newer one learns `claude-fable-5-2`.
fn price_tables() -> (Pricing, Pricing) {
    const COMMON: &str = r#"
schema = 1
fallback = "claude-opus-5-5"

[defaults]
cache_write_5m_mult = 1.25
cache_write_1h_mult = 2.0
cache_read_mult = 0.10
fast_mult = 2.0
web_search_micro_usd = 10000

[[model]]
id = "claude-fable-5-1"
family = "fable"
input = 10.0
output = 50.0
cache_read_mult = 0.025

[[model]]
id = "claude-opus-5-5"
family = "opus"
input = 4.0
output = 20.0
cache_read_mult = 0.05
"#;
    const FABLE_5_2: &str = r#"
[[model]]
id = "claude-fable-5-2"
family = "fable"
input = 8.0
output = 40.0
cache_read_mult = 0.025
"#;
    let table = |text: String| Pricing::from_toml(&text).expect("table");
    (
        table(format!("version = \"old\"{COMMON}")),
        table(format!("version = \"new\"{COMMON}{FABLE_5_2}")),
    )
}

const REPRICE_MODELS: [&str; 2] = ["claude-fable-5-2", "claude-opus-5-5"];

/// The seeded account with a model the old table does not know and one it does.
fn seed_for_reprice(conn: &Connection) -> Fixture {
    let fx = seed(conn);
    Fixture {
        models: [
            catalog::upsert_model(conn, REPRICE_MODELS[0], ModelFamily::Fable).expect("model"),
            catalog::upsert_model(conn, REPRICE_MODELS[1], ModelFamily::Opus).expect("model"),
        ],
        ..fx
    }
}

/// `events` with the cost `pricing` gives them; `model` indexes [`REPRICE_MODELS`].
fn priced(pricing: &Pricing, events: &[(usize, UsageEvent)]) -> Vec<UsageEvent> {
    events
        .iter()
        .map(|(model, e)| UsageEvent {
            cost: pricing.cost(REPRICE_MODELS[*model], &e.usage).cost,
            ..e.clone()
        })
        .collect()
}

fn stored_costs(conn: &Connection) -> Vec<i64> {
    conn.prepare("SELECT cost_micro_usd FROM usage_events ORDER BY id")
        .expect("prepare")
        .query_map([], |r| r.get(0))
        .expect("query")
        .collect::<rusqlite::Result<_>>()
        .expect("rows")
}

#[test]
fn a_new_price_table_reprices_stored_events_and_shifts_the_rollup() {
    let (old, new) = price_tables();
    let mut conn = memory_db();
    let fx = seed_for_reprice(&conn);

    // Fast mode and web searches are part of the cost, so they must survive the round trip.
    let mut fast = fx.event(4, 400, BUCKET_MS, 1, 1);
    fast.usage.speed = crate::domain::Speed::Fast;
    let mut searched = fx.event(5, 500, BUCKET_MS, 0, 0);
    searched.usage.web_search = 3;
    let events = [
        (0, fx.event(1, 100, 0, 0, 0)),
        (0, fx.event(2, 200, 10, 0, 0)), // same bucket as the first
        (1, fx.event(3, 300, 0, 0, 1)),
        (1, fast),
        (0, searched),
    ];
    upsert(&mut conn, &priced(&old, &events));

    // A database from before this feature has no recorded table: it is checked once.
    let first = reprice::reprice_if_table_changed(&mut conn, &old).expect("first");
    assert_eq!(
        first,
        Some(RepriceStats {
            scanned: 5,
            repriced: 0
        })
    );
    assert_eq!(
        reprice::reprice_if_table_changed(&mut conn, &old).expect("same table"),
        None
    );

    let stats = reprice::reprice_if_table_changed(&mut conn, &new).expect("new table");
    assert_eq!(
        stats,
        Some(RepriceStats {
            scanned: 5,
            repriced: 3
        })
    );
    let expected = priced(&new, &events);
    assert_eq!(
        stored_costs(&conn),
        expected.iter().map(|e| e.cost.0).collect::<Vec<_>>()
    );
    assert_eq!(rollup(&conn), expected_rollup(expected));
    assert_eq!(
        kv::get(&conn, "pricing.table").expect("kv").as_deref(),
        Some(new.fingerprint())
    );
    assert_eq!(
        reprice::reprice_if_table_changed(&mut conn, &new).expect("again"),
        None
    );
}

#[test]
fn repricing_leaves_the_rollup_share_of_pruned_events_alone() {
    let (old, new) = price_tables();
    let mut conn = memory_db();
    let fx = seed_for_reprice(&conn);
    let events: Vec<_> = (0..4)
        .map(|i| (0, fx.event(i, 100, i64::from(i) * BUCKET_MS, 0, 0)))
        .collect();
    let before = priced(&old, &events);
    upsert(&mut conn, &before);
    retention::prune_raw_events(&mut conn, Timestamp::from_millis(2 * BUCKET_MS)).expect("prune");

    let stats = reprice::reprice_if_table_changed(&mut conn, &new)
        .expect("reprice")
        .expect("ran");
    assert_eq!((stats.scanned, stats.repriced), (2, 2));

    let after = priced(&new, &events);
    assert!(after[0].cost < before[0].cost, "the tables must differ");
    let mixed = before[..2].iter().chain(&after[2..]).cloned();
    assert_eq!(rollup(&conn), expected_rollup(mixed));
}

#[test]
fn repricing_walks_every_chunk() {
    let (old, new) = price_tables();
    let mut conn = memory_db();
    let fx = seed_for_reprice(&conn);
    let n = reprice::CHUNK as usize + 5;
    let events: Vec<_> = (0..n)
        .map(|i| {
            let mut e = fx.event(
                0,
                50 + (i % 9) as u64,
                (i % 40) as i64 * BUCKET_MS,
                i % 2,
                0,
            );
            e.msg_key = crate::domain::MsgKey::from_ids(&format!("msg_{i}"), "req");
            (0, e)
        })
        .collect();
    upsert(&mut conn, &priced(&old, &events));

    let stats = reprice::reprice_if_table_changed(&mut conn, &new)
        .expect("reprice")
        .expect("ran");
    assert_eq!((stats.scanned, stats.repriced), (n, n));
    assert_eq!(rollup(&conn), expected_rollup(priced(&new, &events)));
}
