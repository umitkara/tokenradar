//! Step 18l: the session story (context series, compactions, subagent lanes) and a project's
//! activity bars, branch table and the branch and span filters (ADR-083).

use super::*;
use crate::domain::CompactTrigger;
use crate::queries::sessions::SUBAGENT_LANES;

impl Env {
    /// One event with a context of `input + cache_read` tokens; `tag` keeps two events of one
    /// record (an advisor call) apart.
    fn ctx_event(&self, session: SessionId, at: i64, input: u64, cache_read: u64, tag: &str) {
        let k = self.key.get() + 1;
        self.key.set(k);
        let mut usage = Usage::default();
        usage.tokens.input = input;
        usage.tokens.output = 10;
        usage.tokens.cache_read = cache_read;
        self.store
            .writer()
            .upsert_events(vec![UsageEvent {
                account_id: self.account,
                session_id: session,
                model_id: self.opus,
                ts: ts(at),
                msg_key: MsgKey::from_ids_tagged(&format!("c{k}"), &format!("q{k}"), tag),
                usage,
                cost: MicroUsd(1_000),
            }])
            .expect("event");
    }

    fn compact(&self, session_uuid: &str, uuid: &str, at: i64, trigger: &str, pre: Option<i64>) {
        let (s, u, t) = (session_uuid.to_owned(), uuid.to_owned(), trigger.to_owned());
        self.store
            .writer()
            .call(move |c| {
                c.execute(
                    "INSERT INTO compact_events VALUES (?1, ?2, ?3, ?4, ?5)",
                    rusqlite::params![u, s, at, t, pre],
                )?;
                Ok(())
            })
            .expect("compact");
    }

    fn times(&self, sid: SessionId, first: i64, last: i64) {
        self.store
            .writer()
            .call(move |c| {
                c.execute(
                    "UPDATE sessions SET first_ts = ?2, last_ts = ?3 WHERE id = ?1",
                    rusqlite::params![sid.0, first, last],
                )?;
                Ok(())
            })
            .expect("times");
    }

    fn on_branch(&self, uuid: &str, project: ProjectId, branch: Option<&str>) -> SessionId {
        let mut spec = SessionSpec::new(self.account, uuid, SessionKind::Main);
        spec.project_id = Some(project);
        spec.git_branch = branch.map(str::to_owned);
        self.store.writer().upsert_session(spec).expect("session")
    }
}

#[test]
fn context_is_the_last_request_per_bucket_of_the_main_session_only() {
    let e = Env::new();
    let main = e.session("aaaaaaaa-1111", e.proj_a, None);
    let agent = e.subagent("agent-a", main);
    // Bucket 1: two requests, the later one counts.
    e.ctx_event(main, T0, 100, 1_000, "");
    e.ctx_event(main, T0 + MIN, 100, 2_000, "");
    // Bucket 2: a record with an advisor event at the same instant: the larger one counts,
    // whichever is read first.
    e.ctx_event(main, T0 + 5 * MIN, 10, 0, "advisor#1");
    e.ctx_event(main, T0 + 5 * MIN, 100, 3_000, "");
    // The subagent's own context never shows.
    e.ctx_event(agent, T0 + 6 * MIN, 100, 900_000, "");
    e.ctx_event(agent, T0 + 15 * MIN, 100, 900_000, "");
    e.compact("aaaaaaaa-1111", "k2", T0 + 4 * MIN, "manual", None);
    e.compact("aaaaaaaa-1111", "k1", T0 + 2 * MIN, "auto", Some(150_000));
    e.compact("bbbbbbbb-2222", "k3", T0 + 2 * MIN, "auto", Some(1));
    let utc = FixedZone::utc();
    let ctx = e.ctx(&[], &utc, T0 + HOUR);
    let d = get_session(&e.store, &ctx, main, &[])
        .expect("query")
        .expect("found");
    assert_eq!(
        d.context,
        vec![
            ContextPoint {
                at: ts(T0),
                tokens: 2_100
            },
            ContextPoint {
                at: ts(T0 + 5 * MIN),
                tokens: 3_100
            },
        ]
    );
    // Same buckets as the cost chart.
    assert_eq!(d.timeline.first().map(|b| b.at), Some(ts(T0)));
    assert_eq!(d.context_coverage, RawCoverage::Full);
    assert_eq!(
        d.compacts,
        vec![
            CompactMark {
                at: ts(T0 + 2 * MIN),
                trigger: CompactTrigger::Auto,
                pre_tokens: Some(150_000)
            },
            CompactMark {
                at: ts(T0 + 4 * MIN),
                trigger: CompactTrigger::Manual,
                pre_tokens: None
            },
        ]
    );
}

#[test]
fn context_follows_widened_buckets_and_reports_pruned_events() {
    let e = Env::new();
    let main = e.session("aaaaaaaa-1111", e.proj_a, None);
    // Ten days of 5-minute buckets is past 1,500 buckets: the chart widens them.
    e.ctx_event(main, T0, 100, 0, "");
    e.ctx_event(main, T0 + 5 * MIN, 200, 0, "");
    e.ctx_event(main, T0 + 10 * DAY, 300, 0, "");
    let utc = FixedZone::utc();
    let ctx = e.ctx(&[], &utc, T0 + 11 * DAY);
    let d = get_session(&e.store, &ctx, main, &[])
        .expect("query")
        .expect("found");
    assert!(d.bucket_ms > 5 * MIN);
    // The first two requests share a wide bucket: the later one counts.
    assert_eq!(d.context.len(), 2);
    assert_eq!(d.context[0].tokens, 200);
    assert_eq!(d.context[0].at, ts(T0));
    let widened = d.timeline.iter().map(|b| b.at).collect::<Vec<_>>();
    assert!(d.context.iter().all(|p| widened.contains(&p.at)));

    // Retention prunes the oldest events: the series is partial, then gone.
    e.store
        .writer()
        .prune_raw_events(ts(T0 + DAY))
        .expect("prune");
    let d = get_session(&e.store, &ctx, main, &[])
        .expect("query")
        .expect("found");
    assert_eq!(d.context_coverage, RawCoverage::Partial);
    assert_eq!(d.context.len(), 1);
    e.store
        .writer()
        .prune_raw_events(ts(T0 + 20 * DAY))
        .expect("prune");
    let d = get_session(&e.store, &ctx, main, &[])
        .expect("query")
        .expect("found");
    assert_eq!(d.context_coverage, RawCoverage::None);
    assert_eq!(d.context.len(), 0);
    // The cost chart stays: it comes from the permanent rollup.
    assert_ne!(d.timeline.len(), 0);
}

#[test]
fn subagents_take_the_first_free_lane_and_overflow_is_counted() {
    let e = Env::new();
    let main = e.session("aaaaaaaa-1111", e.proj_a, None);
    e.use_(main, e.opus, T0, 1.0, 0);
    let mut agents = Vec::new();
    // Seven overlapping agents, then one that starts after the first ended.
    for i in 0..7 {
        let a = e.subagent(&format!("agent-{i}"), main);
        e.use_(a, e.sonnet, T0 + i * MIN, 1.0, 0);
        e.times(a, T0 + i * MIN, T0 + HOUR);
        agents.push(a);
    }
    let first = e.subagent("agent-early", main);
    e.use_(first, e.sonnet, T0 - 20 * MIN, 1.0, 0);
    e.times(first, T0 - 20 * MIN, T0 - 10 * MIN);
    let late = e.subagent("agent-late", main);
    e.use_(late, e.sonnet, T0 + 2 * HOUR, 1.0, 0);
    e.times(late, T0 + 2 * HOUR, T0 + 3 * HOUR);
    let utc = FixedZone::utc();
    let ctx = e.ctx(&[], &utc, T0 + 4 * HOUR);
    let d = get_session(&e.store, &ctx, main, &[])
        .expect("query")
        .expect("found");
    let lane_of = |id: SessionId| d.subagents.iter().find(|s| s.id == id).and_then(|s| s.lane);
    assert_eq!(lane_of(first), Some(0));
    // agent-0 reuses lane 0 (agent-early ended before it started); the next five take 1–5.
    assert_eq!(lane_of(agents[0]), Some(0));
    for (i, a) in agents.iter().enumerate().take(6).skip(1) {
        assert_eq!(lane_of(*a), u8::try_from(i).ok());
    }
    assert_eq!(lane_of(agents[6]), None);
    assert_eq!(lane_of(late), Some(0));
    assert_eq!(d.subagents_unplaced, 1);
    assert!(
        d.subagents
            .iter()
            .filter_map(|s| s.lane)
            .all(|l| l < SUBAGENT_LANES)
    );
}

#[test]
fn activity_bars_are_local_days_that_add_up_to_the_header() {
    let e = Env::new();
    let s = e.session("aaaaaaaa-1111", e.proj_a, None);
    let other = e.session("bbbbbbbb-2222", e.proj_b, None);
    let agent = e.subagent("agent-a", s);
    // Around the spring DST change in CET: Saturday 23:30 UTC is Sunday 00:30 CET.
    let sat = Timestamp::parse_iso("2026-03-28T23:30:00Z")
        .expect("ts")
        .as_millis();
    let mon = Timestamp::parse_iso("2026-03-30T22:30:00Z")
        .expect("ts")
        .as_millis();
    e.use_(s, e.opus, sat, 1.0, 0);
    e.use_(agent, e.sonnet, sat, 2.0, 0);
    // Monday 22:30 UTC is Tuesday 00:30 CEST.
    e.use_(s, e.opus, mon, 4.0, 0);
    e.use_(other, e.opus, mon, 8.0, 0);
    // The account's usage begins before the range, so the bars start at the range's start.
    e.use_(other, e.opus, sat - 3 * DAY, 1.0, 0);
    let cet = FixedZone {
        base_ms: HOUR,
        dst_ms: HOUR,
        dst: vec![(
            Timestamp::parse_iso("2026-03-29T01:00:00Z").expect("ts"),
            Timestamp::parse_iso("2026-10-25T01:00:00Z").expect("ts"),
        )],
    };
    let now = mon + DAY;
    let ctx = e.ctx(&[], &cet, now);
    let range = TimeRange::new(ts(sat - 2 * DAY), ts(now));
    let a = project_activity(&e.store, &ctx, e.proj_a, Some(range)).expect("activity");
    assert_eq!(a.step, ActivityStep::Day);
    let with_usage: Vec<&ActivityBar> = a.bars.iter().filter(|b| !b.stacks.is_empty()).collect();
    assert_eq!(with_usage.len(), 2);
    // Sunday 29 March local midnight (CET, +1).
    assert_eq!(
        with_usage[0].from,
        Timestamp::parse_iso("2026-03-28T23:00:00Z").expect("ts")
    );
    // A 23-hour day.
    assert_eq!(
        with_usage[0].to.as_millis() - with_usage[0].from.as_millis(),
        23 * HOUR
    );
    // Tuesday 31 March local midnight (CEST, +2).
    assert_eq!(
        with_usage[1].from,
        Timestamp::parse_iso("2026-03-30T22:00:00Z").expect("ts")
    );
    // Families stacked, most expensive first.
    assert_eq!(with_usage[0].stacks[0].family, ModelFamily::Sonnet);
    assert_eq!(with_usage[0].stacks[1].family, ModelFamily::Opus);
    // Bars are contiguous, and the first one starts at the range's start.
    assert_eq!(a.bars[0].from, range.from);
    assert!(a.bars.windows(2).all(|w| w[0].to == w[1].from));
    let sum: i64 = a
        .bars
        .iter()
        .flat_map(|b| &b.stacks)
        .map(|s| s.cost.0)
        .sum();
    let d = get_project(&e.store, &ctx, e.proj_a, Some(range), &[])
        .expect("query")
        .expect("found");
    assert_eq!(sum, d.project.cost.0);
    assert_eq!(sum, 7_000_000);
    // An open range starts at the project's first usage.
    let open = project_activity(&e.store, &ctx, e.proj_a, None).expect("activity");
    assert_ne!(open.bars[0].stacks.len(), 0);
}

#[test]
fn activity_switches_to_monday_weeks_past_92_days() {
    let e = Env::new();
    let s = e.session("aaaaaaaa-1111", e.proj_a, None);
    e.use_(s, e.opus, T0, 1.0, 0);
    e.use_(s, e.opus, T0 + 100 * DAY, 2.0, 0);
    let utc = FixedZone::utc();
    let ctx = e.ctx(&[], &utc, T0 + 101 * DAY);
    let a = project_activity(&e.store, &ctx, e.proj_a, None).expect("activity");
    assert_eq!(a.step, ActivityStep::Week);
    // T0 is a Wednesday. An open range has no start to clip to: the first bar is the whole
    // week from Monday.
    assert_eq!(
        a.bars[0].from,
        Timestamp::parse_iso("2026-11-02T00:00:00Z").expect("ts")
    );
    assert!(
        a.bars
            .iter()
            .skip(1)
            .all(|b| b.to.as_millis() - b.from.as_millis() <= WEEK)
    );
    let sum: i64 = a
        .bars
        .iter()
        .flat_map(|b| &b.stacks)
        .map(|s| s.cost.0)
        .sum();
    assert_eq!(sum, 3_000_000);
    // A set range clips its first week to its own start.
    let range = TimeRange::new(ts(T0), ts(T0 + 101 * DAY));
    let a = project_activity(&e.store, &ctx, e.proj_a, Some(range)).expect("activity");
    assert_eq!(a.bars[0].from, ts(T0));
}

#[test]
fn branch_table_ranks_branches_and_puts_head_with_no_branch() {
    let e = Env::new();
    // Ten named branches, cost 1..=10, plus HEAD and none.
    for i in 1..=10_i32 {
        let s = e.on_branch(
            &format!("s{i:02}-0000"),
            e.proj_a,
            Some(&format!("feat/{i}")),
        );
        e.use_(s, e.opus, T0 + i64::from(i) * MIN, f64::from(i), 0);
    }
    let head = e.on_branch("head-0000", e.proj_a, Some("HEAD"));
    e.use_(head, e.opus, T0, 0.5, 0);
    let none = e.on_branch("none-0000", e.proj_a, None);
    e.use_(none, e.opus, T0, 0.25, 0);
    let agent = e.subagent("agent-a", none);
    e.use_(agent, e.sonnet, T0 + HOUR, 0.25, 0);
    // A branch name that only differs in case is another branch.
    let upper = e.on_branch("upper-0000", e.proj_a, Some("FEAT/1"));
    e.use_(upper, e.opus, T0, 0.1, 0);
    let utc = FixedZone::utc();
    let ctx = e.ctx(&[], &utc, T0 + DAY);
    let b = project_branches(&e.store, &ctx, e.proj_a, None).expect("branches");
    let names: Vec<&str> = b.rows.iter().filter_map(|r| r.branch.as_deref()).collect();
    assert_eq!(
        names,
        [
            "feat/10", "feat/9", "feat/8", "feat/7", "feat/6", "feat/5", "feat/4", "feat/3"
        ]
    );
    let other = b.other.as_ref().expect("other");
    assert_eq!(other.branches, 3);
    assert_eq!(other.cost.0, 3_100_000);
    let nb = b.no_branch.as_ref().expect("no branch");
    assert_eq!(nb.sessions, 2);
    assert_eq!(nb.cost.0, 1_000_000);
    assert_eq!(nb.last_active, Some(ts(T0 + HOUR)));
    let total: i64 = b.rows.iter().map(|r| r.cost.0).sum::<i64>() + other.cost.0 + nb.cost.0;
    let d = get_project(&e.store, &ctx, e.proj_a, None, &[])
        .expect("query")
        .expect("found");
    assert_eq!(total, d.project.cost.0);
    let sessions: u32 =
        b.rows.iter().map(|r| r.sessions).sum::<u32>() + other.sessions + nb.sessions;
    assert_eq!(sessions, d.project.sessions);

    // The list filter gives the same sums as the table's rows.
    let filter = |branch| SessionFilter {
        project: Some(e.proj_a),
        branch: Some(branch),
        ..SessionFilter::default()
    };
    let t = session_totals(&e.store, &ctx, &filter(BranchFilter::NoBranch), &[]).expect("totals");
    assert_eq!((t.sessions, t.cost), (nb.sessions, nb.cost));
    let t = session_totals(
        &e.store,
        &ctx,
        &filter(BranchFilter::Named("feat/1".into())),
        &[],
    )
    .expect("totals");
    assert_eq!((t.sessions, t.cost.0), (1, 1_000_000));
}

#[test]
fn span_filter_counts_one_bar_and_drops_shares_from_the_export() {
    let e = Env::new();
    let s = e.session("aaaaaaaa-1111", e.proj_a, None);
    let quiet = e.session("bbbbbbbb-2222", e.proj_a, None);
    e.use_(s, e.opus, T0, 1.0, 0);
    e.use_(s, e.opus, T0 + DAY, 2.0, 0);
    e.use_(quiet, e.opus, T0 + 2 * DAY, 4.0, 0);
    let utc = FixedZone::utc();
    let ctx = e.ctx(&[], &utc, T0 + 3 * DAY);
    let range = TimeRange::new(ts(T0 - DAY), ts(T0 + 3 * DAY));
    let a = project_activity(&e.store, &ctx, e.proj_a, Some(range)).expect("activity");
    let bar = a
        .bars
        .iter()
        .find(|b| b.from <= ts(T0 + DAY) && ts(T0 + DAY) < b.to)
        .expect("bar");
    let filter = SessionFilter {
        range: Some(range),
        project: Some(e.proj_a),
        span: Some(TimeRange::new(bar.from, bar.to)),
        ..SessionFilter::default()
    };
    assert!(!filter.shows_impact());
    let t = session_totals(&e.store, &ctx, &filter, &[]).expect("totals");
    assert_eq!((t.sessions, t.cost.0), (1, 2_000_000));
    let page =
        list_sessions(&e.store, &ctx, &filter, SessionSort::Cost, None, None, &[]).expect("list");
    assert_eq!(page.items.len(), 1);
    assert_eq!(page.items[0].cost.0, 2_000_000);
    // A span outside the range is empty, not the span.
    let outside = SessionFilter {
        span: Some(TimeRange::new(ts(T0 + 10 * DAY), ts(T0 + 11 * DAY))),
        ..filter.clone()
    };
    let t = session_totals(&e.store, &ctx, &outside, &[]).expect("totals");
    assert_eq!(t.sessions, 0);
    // The export writes the same set, without share columns.
    let out = crate::export::export(
        &e.store,
        &ctx,
        &crate::export::ExportRequest::Sessions { filter },
        crate::export::ExportFormat::Csv,
        &crate::export::ExportOptions {
            hide_paths: true,
            locale: tokenradar_i18n::Locale::En,
            temp: &[],
            live: &[],
        },
    )
    .expect("export");
    let out = String::from_utf8_lossy(&out);
    assert_eq!(out.lines().count(), 2);
    assert!(!out.to_lowercase().contains("weekly"));
}
