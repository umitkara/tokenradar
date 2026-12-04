//! Step 18i: the heat map cell as a session filter, a window's neighbours and peak cause, and
//! the exports that follow the tab (weekly cycles, one window, the limit filter, the JSON
//! envelope).

use super::*;
use crate::export::{ExportFormat, ExportOptions, ExportRequest, JSON_FORMAT, export, row_count};
use tokenradar_i18n::Locale;

fn opts(locale: Locale) -> ExportOptions<'static> {
    ExportOptions {
        hide_paths: false,
        locale,
        temp: &[],
        live: &[],
    }
}

fn json(e: &Env, ctx: &QueryContext<'_>, req: &ExportRequest) -> serde_json::Value {
    let bytes = export(&e.store, ctx, req, ExportFormat::Json, &opts(Locale::En)).expect("json");
    serde_json::from_slice(&bytes).expect("valid json")
}

fn csv(e: &Env, ctx: &QueryContext<'_>, req: &ExportRequest, locale: Locale) -> String {
    let bytes = export(&e.store, ctx, req, ExportFormat::Csv, &opts(locale)).expect("csv");
    String::from_utf8(bytes).expect("utf-8")
}

#[test]
fn a_slot_lists_the_sessions_and_the_total_of_its_heat_map_cell() {
    let e = Env::new();
    let a = e.session("aaaaaaaa-1111", e.proj_a, Some("Indexer"));
    let b = e.session("bbbbbbbb-2222", e.proj_b, Some("Docs"));
    // Wednesday 13:00 Istanbul twice, a week apart; 14:00 the same day; Friday 02:30.
    e.use_(a, e.opus, T0, 1.0, 0);
    e.use_(a, e.sonnet, T0 + WEEK + 10 * MIN, 2.0, 50);
    e.use_(a, e.opus, T0 + HOUR, 8.0, 0);
    e.use_(b, e.opus, T0 + DAY + 13 * HOUR + 30 * MIN, 4.0, 0);
    let ist = FixedZone::offset(3 * HOUR);
    let ctx = e.ctx(&[], &ist, T0 + 2 * WEEK);
    let range = TimeRange::new(ts(T0 - DAY), ts(T0 + 2 * WEEK));
    let heat = get_heatmap(&e.store, &ctx, range, HeatMetric::Cost).expect("heat");
    let tokens = get_heatmap(&e.store, &ctx, range, HeatMetric::Tokens).expect("heat");
    let slot = WeekSlot {
        weekday: Some(2),
        hour: 13,
    };
    let cell = |h: &Heatmap| {
        h.cells[usize::from(slot.weekday.expect("day")) * 24 + usize::from(slot.hour)].total
    };
    let filter = SessionFilter {
        range: Some(range),
        slot: Some(slot),
        ..SessionFilter::default()
    };
    let totals = session_totals(&e.store, &ctx, &filter, &[]).expect("totals");
    assert_eq!(
        totals.sessions, 1,
        "only the session with usage in that hour"
    );
    #[allow(clippy::cast_precision_loss)]
    let cost = totals.cost.0 as f64;
    assert_eq!(cost, cell(&heat), "the list total is the cell's");
    let t = totals.tokens;
    #[allow(clippy::cast_precision_loss)]
    let sum = (t.input + t.output + t.cache_read + t.cache_write) as f64;
    assert_eq!(sum, cell(&tokens));
    let rows = list_sessions(&e.store, &ctx, &filter, SessionSort::Cost, None, None, &[])
        .expect("list")
        .items;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].id, a);
    assert_eq!(rows[0].cost, MicroUsd(3_000_000), "14:00 is left out");
    assert_eq!(rows[0].models, ["claude-sonnet-5-5", "claude-opus-5-5"]);

    // Friday 02:30 local is Thursday 23:30 UTC.
    let friday = SessionFilter {
        slot: Some(WeekSlot {
            weekday: Some(4),
            hour: 2,
        }),
        ..filter.clone()
    };
    let rows = list_sessions(&e.store, &ctx, &friday, SessionSort::Cost, None, None, &[])
        .expect("list")
        .items;
    assert_eq!(rows.iter().map(|r| r.id).collect::<Vec<_>>(), [b]);

    let outside = SessionFilter {
        slot: Some(WeekSlot {
            weekday: Some(7),
            hour: 0,
        }),
        ..filter
    };
    let none = session_totals(&e.store, &ctx, &outside, &[]).expect("totals");
    assert_eq!(none.sessions, 0, "a slot outside the week matches nothing");

    // An open range is clamped to the usage: the same cell, no probing since 1970.
    let open = SessionFilter {
        slot: Some(slot),
        ..SessionFilter::default()
    };
    let all = session_totals(&e.store, &ctx, &open, &[]).expect("totals");
    assert_eq!(all.cost, MicroUsd(3_000_000));

    // Without a week day, the hour on every day (Step 18m): 13:00 is still Wednesday's only,
    // 02:00 finds Friday's 02:30.
    let hour = |h: u8| SessionFilter {
        slot: Some(WeekSlot {
            weekday: None,
            hour: h,
        }),
        ..SessionFilter::default()
    };
    let at13 = session_totals(&e.store, &ctx, &hour(13), &[]).expect("totals");
    assert_eq!((at13.sessions, at13.cost), (1, MicroUsd(3_000_000)));
    let at02 = session_totals(&e.store, &ctx, &hour(2), &[]).expect("totals");
    assert_eq!((at02.sessions, at02.cost), (1, MicroUsd(4_000_000)));
    let bad = session_totals(&e.store, &ctx, &hour(24), &[]).expect("totals");
    assert_eq!(bad.sessions, 0, "an hour outside the day matches nothing");
}

#[test]
fn a_slot_follows_dst_changes_like_the_heat_map() {
    let e = Env::new();
    let s = e.session("eeeeeeee-5555", e.proj_a, None);
    let before = Timestamp::parse_iso("2026-03-28T12:00:00Z")
        .expect("ts")
        .as_millis();
    let after = Timestamp::parse_iso("2026-03-30T12:00:00Z")
        .expect("ts")
        .as_millis();
    e.use_(s, e.opus, before, 1.0, 0);
    e.use_(s, e.opus, after, 2.0, 0);
    let cet = FixedZone {
        base_ms: HOUR,
        dst_ms: HOUR,
        dst: vec![(
            Timestamp::parse_iso("2026-03-29T01:00:00Z").expect("ts"),
            Timestamp::parse_iso("2026-10-25T01:00:00Z").expect("ts"),
        )],
    };
    let ctx = e.ctx(&[], &cet, after + DAY);
    let range = TimeRange::new(ts(before - DAY), ts(after + DAY));
    let cost = |weekday: u8, hour: u8| {
        let f = SessionFilter {
            range: Some(range),
            slot: Some(WeekSlot {
                weekday: Some(weekday),
                hour,
            }),
            ..SessionFilter::default()
        };
        session_totals(&e.store, &ctx, &f, &[])
            .expect("totals")
            .cost
    };
    // Saturday 12:00 UTC = 13:00 CET; Monday 12:00 UTC = 14:00 CEST.
    assert_eq!(cost(5, 13), MicroUsd(1_000_000));
    assert_eq!(cost(0, 14), MicroUsd(2_000_000));
    assert_eq!(cost(0, 13), MicroUsd(0));
}

#[test]
fn a_window_names_its_neighbours_and_what_made_its_peak() {
    let e = Env::new();
    week_fixture(&e);
    // The weeks before and after, and a 5-hour window that is no neighbour of a weekly one.
    e.reading(T0 - WEEK + HOUR, 10.0, T0);
    e.reading(T0 + WEEK + HOUR, 1.0, T0 + 2 * WEEK);
    let cals = [cal(0.5, 0.9, 3)];
    let zone = FixedZone::utc();
    let ctx = e.ctx(&cals, &zone, T0 + 4 * DAY);
    let mut weekly: Vec<_> = e
        .store
        .limit_windows(e.account)
        .expect("windows")
        .into_iter()
        .filter(|w| w.kind == LimitKind::WeeklyAll)
        .collect();
    weekly.sort_by_key(|w| w.starts_at);
    let ids: Vec<i64> = weekly.iter().map(|w| w.id).collect();
    assert_eq!(ids.len(), 3);
    let d = get_window(&e.store, &ctx, ids[1])
        .expect("get")
        .expect("found");
    assert_eq!((d.previous, d.next), (Some(ids[0]), Some(ids[2])));
    let first = get_window(&e.store, &ctx, ids[0])
        .expect("get")
        .expect("found");
    assert_eq!((first.previous, first.next), (None, Some(ids[1])));

    let cause = d.cause.expect("attributed, measured");
    let total: f64 =
        d.shares.iter().filter_map(|s| s.percent).sum::<f64>() + d.other.map_or(0.0, |o| o.percent);
    let top = d.shares[0].percent.expect("points");
    assert_eq!(cause.session_id, d.shares[0].session_id);
    assert!((cause.top_share - top / total * 100.0).abs() < 1e-6);
    assert_eq!(cause.sessions, 3);
    let three: f64 = d.shares.iter().take(3).filter_map(|s| s.percent).sum();
    assert!((cause.sessions_share - three / total * 100.0).abs() < 1e-6);
    assert_eq!(cause.unit, ContribUnit::Percent);
}

#[test]
fn the_peak_cause_falls_back_to_cost_and_needs_a_share() {
    use super::super::windows::peak_cause;
    let row = |id: i64, percent: Option<f64>, usd: i64| ShareRow {
        session_id: SessionId(id),
        uuid: format!("u{id}"),
        name: session_name(None, None, &format!("u{id}")),
        project: None,
        percent,
        cost: MicroUsd(usd * 1_000_000),
    };
    assert_eq!(peak_cause(&[], Some(10.0)), None);
    let cost = peak_cause(&[row(1, None, 3), row(2, None, 1)], None).expect("cost");
    assert_eq!(cost.unit, ContribUnit::Cost);
    assert!((cost.top_share - 75.0).abs() < 1e-9);
    assert_eq!(cost.top_points, None);
    assert_eq!(cost.sessions, 2);
    assert!((cost.sessions_share - 100.0).abs() < 1e-9);
    let points = peak_cause(&[row(1, Some(2.0), 1)], Some(8.0)).expect("points");
    assert!(
        (points.top_share - 25.0).abs() < 1e-9,
        "Other is in the total"
    );
    assert_eq!(points.sessions, 1);
    assert_eq!(points.top_points, Some(2.0));
    assert_eq!(peak_cause(&[row(1, Some(0.0), 0)], Some(8.0)), None);
}

#[test]
#[allow(clippy::too_many_lines)] // one fixture, every new export against it
fn exports_follow_the_tab_and_carry_an_envelope() {
    let e = Env::new();
    week_fixture(&e);
    let cals = [cal(0.5, 0.9, 3)];
    let zone = FixedZone::utc();
    let ctx = e.ctx(&cals, &zone, T0 + 4 * DAY);
    let id = e.store.limit_windows(e.account).expect("windows")[0].id;
    // Opening the window attributes it, as the page's background pass would.
    let detail = get_window(&e.store, &ctx, id).expect("get").expect("found");

    // The weekly cycles tab: one row per weekly window, its lists in one cell each.
    let weeks = ExportRequest::Weeks {
        range: TimeRange::ALL,
    };
    let v = json(&e, &ctx, &weeks);
    assert_eq!(v["kind"], "weeks");
    assert_eq!(v["format"], JSON_FORMAT);
    assert_eq!(v["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(v["generated_at"], "2026-11-08T10:00:00Z");
    assert_eq!(v["range"]["from"], serde_json::Value::Null, "an open range");
    let rows = v["rows"].as_array().expect("rows");
    assert_eq!(rows.len(), 1);
    assert!(rows[0]["day_1_percent_estimate"].is_number());
    assert!(rows[0]["day_7_percent_estimate"].is_null(), "a future day");
    assert_eq!(rows[0]["top_projects"][0]["project"], "alpha");
    assert!(rows[0]["confidence"].is_number());
    assert_eq!(
        row_count(&e.store, &ctx, &weeks, &opts(Locale::En)).expect("count"),
        1
    );
    let text = csv(&e, &ctx, &weeks, Locale::En);
    assert!(text.contains("Day 1 (estimate, %)"));
    assert!(text.contains("alpha (≈"), "projects as text: {text}");
    let tr = csv(&e, &ctx, &weeks, Locale::Tr);
    assert!(tr.contains("En çok etkileyen projeler"));
    assert!(tr.contains("alpha (≈%"), "Turkish percent sign first: {tr}");

    // One window's shares, then "Other".
    let one = ExportRequest::Window { id };
    let v = json(&e, &ctx, &one);
    assert_eq!(v["kind"], "window");
    assert_eq!(
        v["range"]["to"], "2026-11-11T10:00:00Z",
        "the window's own range"
    );
    let rows = v["rows"].as_array().expect("rows");
    assert_eq!(rows[0]["uuid"], "aaaaaaaa-1111");
    let other = usize::from(detail.other.is_some());
    assert_eq!(rows.len(), detail.shares.len() + other);
    if other == 1 {
        assert_eq!(rows[rows.len() - 1]["name"], "other");
        let text = csv(&e, &ctx, &one, Locale::Tr);
        assert!(text.contains("Diğer (claude.ai"));
    }
    let missing = json(&e, &ctx, &ExportRequest::Window { id: 9_999 });
    assert_eq!(missing["rows"], serde_json::json!([]));

    // The windows list of one limit, with the new columns.
    let weekly = LimitRef::new(LimitKind::WeeklyAll, None);
    let v = json(
        &e,
        &ctx,
        &ExportRequest::Windows {
            range: None,
            limit: Some(weekly),
        },
    );
    let rows = v["rows"].as_array().expect("rows");
    assert_eq!(rows.len(), 1);
    assert!(rows[0]["confidence"].is_number());
    assert_eq!(rows[0]["stale"], false);
    assert!(rows[0]["hit_at"].is_null(), "below the limit");
    let five = json(
        &e,
        &ctx,
        &ExportRequest::Windows {
            range: None,
            limit: Some(LimitRef::new(LimitKind::Session, None)),
        },
    );
    assert_eq!(five["rows"], serde_json::json!([]));

    // A slot export leaves the share columns out, as the list hides them.
    let slot = ExportRequest::Sessions {
        filter: SessionFilter {
            slot: Some(WeekSlot {
                weekday: Some(2),
                hour: 11,
            }),
            ..SessionFilter::default()
        },
    };
    let text = csv(&e, &ctx, &slot, Locale::En);
    assert!(!text.contains("Weekly share"), "{text}");
    assert!(text.contains("Subagents"));

    // Daily totals carry the `≈` weekly points with a usable calibration.
    let daily = json(
        &e,
        &ctx,
        &ExportRequest::Daily {
            range: TimeRange::ALL,
        },
    );
    let day = daily["rows"]
        .as_array()
        .expect("rows")
        .iter()
        .find(|r| r["date"] == "2026-11-07")
        .expect("the third session's day");
    assert_eq!(day["weekly_percent_estimate"], 1.5, "k · cost: 0.5 × $3");
}

#[test]
fn a_hit_window_exports_when_it_hit() {
    let e = Env::new();
    let s = e.session("aaaaaaaa-1111", e.proj_a, None);
    e.use_(s, e.opus, T0 + HOUR, 1.0, 0);
    e.reading(T0 + HOUR, 60.0, T0 + WEEK);
    e.reading(T0 + DAY, 100.0, T0 + WEEK);
    e.reading(T0 + 2 * DAY, 100.0, T0 + WEEK);
    let zone = FixedZone::utc();
    let ctx = e.ctx(&[], &zone, T0 + 3 * DAY);
    let v = json(
        &e,
        &ctx,
        &ExportRequest::Windows {
            range: None,
            limit: None,
        },
    );
    assert_eq!(v["rows"][0]["hit_limit"], true);
    assert_eq!(v["rows"][0]["hit_at"], "2026-11-05T10:00:00Z");
}

#[test]
fn a_mix_week_opens_the_weekly_window_it_overlaps_most() {
    let e = Env::new();
    week_fixture(&e);
    let zone = FixedZone::utc();
    let ctx = e.ctx(&[], &zone, T0 + 4 * DAY);
    let id = e.store.limit_windows(e.account).expect("windows")[0].id;
    // Monday weeks: 2 Nov holds Wed 10:00 to Sun (4.6 days of the window), 9 Nov the rest.
    let mix = model_mix_trend(&e.store, &ctx, TimeRange::ALL, 0).expect("mix");
    assert_eq!(mix.weeks.len(), 1, "usage only in the first calendar week");
    assert_eq!(mix.weeks[0].window_id, Some(id));
    let w = &e.store.limit_windows(e.account).expect("windows")[0];
    assert_eq!(
        mix.weeks[0].window_starts_at,
        Some(w.starts_at),
        "its own span, not the calendar's"
    );
    assert_eq!(mix.weeks[0].window_resets_at, Some(w.resets_at));
    let none = Env::new();
    let s = none.session("aaaaaaaa-1111", none.proj_a, None);
    none.use_(s, none.opus, T0, 1.0, 0);
    let ctx = none.ctx(&[], &zone, T0 + DAY);
    let mix = model_mix_trend(&none.store, &ctx, TimeRange::ALL, 0).expect("mix");
    assert_eq!(mix.weeks[0].window_id, None, "no weekly window");
}

#[test]
fn the_pace_carries_open_scoped_limits_on_this_weeks_axis() {
    let e = Env::new();
    let resets = T0 + WEEK;
    e.reading(T0 + HOUR, 10.0, resets);
    e.reading(T0 + DAY, 20.0, resets);
    let fable = crate::domain::Scope::Model("Fable".into());
    for (at, percent) in [(T0 + 2 * HOUR, 5.0), (T0 + DAY + 3 * HOUR, 30.0)] {
        e.store
            .writer()
            .record_snapshot(
                LimitObservation {
                    account: e.account,
                    kind: LimitKind::WeeklyScoped,
                    scope: Some(fable.clone()),
                    percent,
                    resets_at: Some(ts(resets)),
                    severity: None,
                    source: Source::Api,
                    session_uuid: None,
                    observed_at: ts(at),
                },
                Some(WEEK),
            )
            .expect("snapshot");
    }
    let zone = FixedZone::utc();
    let ctx = e.ctx(&[], &zone, T0 + DAY + 4 * HOUR);
    let p = week_pace(&e.store, &ctx, 12).expect("pace");
    assert_eq!(p.scoped.len(), 1);
    let s = &p.scoped[0];
    assert_eq!(s.scope, fable);
    assert_eq!(s.values.len(), p.offsets.len(), "the shared x");
    let at = |offset: i64| {
        let i = p
            .offsets
            .iter()
            .position(|&o| o == offset)
            .expect("offset on the grid");
        s.values[i]
    };
    assert_eq!(
        at(2 * HOUR),
        Some(5.0),
        "its own reading times join the grid"
    );
    assert_eq!(at(DAY + 3 * HOUR), Some(30.0));
    assert_eq!(s.at_now, Some(30.0));
    assert_eq!(at(HOUR), None, "unknown before its first reading");
    let current = p.current.expect("this week");
    assert_eq!(current.values.len(), p.offsets.len());
}

#[test]
fn scoped_series_lists_each_scoped_limit_with_data() {
    let e = Env::new();
    let resets = T0 + WEEK;
    e.reading(T0 + HOUR, 10.0, resets);
    let fable = crate::domain::Scope::Model("Fable".into());
    e.store
        .writer()
        .record_snapshot(
            LimitObservation {
                account: e.account,
                kind: LimitKind::WeeklyScoped,
                scope: Some(fable.clone()),
                percent: 12.0,
                resets_at: Some(ts(resets)),
                severity: None,
                source: Source::Api,
                session_uuid: None,
                observed_at: ts(T0 + 2 * HOUR),
            },
            Some(WEEK),
        )
        .expect("snapshot");
    let zone = FixedZone::utc();
    let ctx = e.ctx(&[], &zone, T0 + DAY);
    let all = scoped_series(&e.store, &ctx, TimeRange::new(ts(T0), ts(T0 + DAY))).expect("series");
    assert_eq!(all.len(), 1);
    assert_eq!(
        all[0].limit,
        LimitRef::new(LimitKind::WeeklyScoped, Some(fable))
    );
    assert_eq!(all[0].points.len(), 1);
    let before =
        scoped_series(&e.store, &ctx, TimeRange::new(ts(T0 - WEEK), ts(T0 - DAY))).expect("series");
    assert!(before.is_empty(), "no scoped window in that range");
}

#[test]
fn window_limits_lists_the_limits_with_windows_in_range() {
    let e = Env::new();
    let resets = T0 + WEEK;
    e.reading(T0 + HOUR, 10.0, resets);
    e.store
        .writer()
        .record_snapshot(
            LimitObservation {
                account: e.account,
                kind: LimitKind::WeeklyScoped,
                scope: Some(crate::domain::Scope::Model("Fable".into())),
                percent: 12.0,
                resets_at: Some(ts(resets)),
                severity: None,
                source: Source::Api,
                session_uuid: None,
                observed_at: ts(T0 + 2 * HOUR),
            },
            Some(WEEK),
        )
        .expect("snapshot");
    let zone = FixedZone::utc();
    let ctx = e.ctx(&[], &zone, T0 + DAY);
    let all = window_limits(&e.store, &ctx, None).expect("limits");
    assert_eq!(
        all,
        vec![
            LimitRef::new(LimitKind::WeeklyAll, None),
            LimitRef::new(
                LimitKind::WeeklyScoped,
                Some(crate::domain::Scope::Model("Fable".into()))
            ),
        ]
    );
    let before = window_limits(
        &e.store,
        &ctx,
        Some(TimeRange::new(ts(T0 - WEEK), ts(T0 - DAY))),
    )
    .expect("limits");
    assert_eq!(before, Vec::<LimitRef>::new());
}
