//! Step 18m: "explain this range" (ADR-085).

use super::*;

/// The weekly window under test starts at `T0` and resets at `R`.
const R: i64 = T0 + WEEK;

fn range(from: i64, to: i64) -> TimeRange {
    TimeRange::new(ts(from), ts(to))
}

fn weekly(x: &RangeExplanation) -> &LimitChange {
    x.limits
        .iter()
        .find(|l| l.limit.kind == LimitKind::WeeklyAll)
        .expect("weekly limit")
}

fn explain(e: &Env, from: i64, to: i64, now: i64) -> RangeExplanation {
    let zone = FixedZone::utc();
    let ctx = e.ctx(&[], &zone, now);
    explain_range(&e.store, &ctx, range(from, to)).expect("explain")
}

#[test]
fn change_comes_from_the_known_values_at_both_edges() {
    let e = Env::new();
    e.reading(T0 + HOUR, 10.0, R);
    e.reading(T0 + 3 * HOUR, 14.0, R);
    e.reading(T0 + 5 * HOUR, 20.0, R);
    // 02:03 – 05:07 snaps out to 02:00 – 05:10.
    let x = explain(
        &e,
        T0 + 2 * HOUR + 3 * MIN,
        T0 + 5 * HOUR + 7 * MIN,
        T0 + DAY,
    );
    assert_eq!(x.range, range(T0 + 2 * HOUR, T0 + 5 * HOUR + 10 * MIN));
    let w = weekly(&x);
    assert_eq!(w.start.map(|s| s.percent), Some(10.0));
    assert_eq!(w.start.map(|s| s.read_at), Some(ts(T0 + HOUR)));
    assert_eq!(w.end.map(|s| s.percent), Some(20.0));
    assert_eq!((w.change, w.resets, w.gap), (Some(10.0), 0, None));
}

#[test]
fn a_range_is_cut_at_the_clock() {
    let e = Env::new();
    e.reading(T0 + HOUR, 10.0, R);
    e.reading(T0 + 2 * HOUR, 12.0, R);
    // The pace view runs to the week's end; the explanation stops at now's bucket.
    let x = explain(&e, T0 + 90 * MIN, R, T0 + 2 * HOUR + MIN);
    assert_eq!(x.range.to, ts(T0 + 2 * HOUR + 5 * MIN));
    assert_eq!(weekly(&x).change, Some(2.0));
}

#[test]
fn an_edge_in_a_reading_gap_has_no_change() {
    let e = Env::new();
    e.reading(T0 + HOUR, 10.0, R);
    e.reading(T0 + 20 * HOUR, 30.0, R);
    // Nine hours after a reading, and the next one differs: unknown.
    let x = explain(&e, T0 + 10 * HOUR, T0 + 21 * HOUR, T0 + DAY);
    let w = weekly(&x);
    assert_eq!(
        (w.start, w.change, w.gap),
        (None, None, Some(RangeGap::Start))
    );
    assert_eq!(
        w.end.map(|s| s.percent),
        Some(30.0),
        "the known end is still given"
    );
    // The same gap at the end.
    let x = explain(&e, T0 + 2 * HOUR, T0 + 10 * HOUR, T0 + DAY);
    assert_eq!(weekly(&x).gap, Some(RangeGap::End));
}

#[test]
fn a_value_holds_across_a_long_gap_when_the_next_reading_matches() {
    let e = Env::new();
    e.reading(T0 + HOUR, 10.0, R);
    e.reading(T0 + 20 * HOUR, 10.0, R);
    e.reading(T0 + 22 * HOUR, 15.0, R);
    let x = explain(&e, T0 + 10 * HOUR, T0 + 23 * HOUR, T0 + DAY);
    let w = weekly(&x);
    assert_eq!(w.start.map(|s| s.percent), Some(10.0));
    assert_eq!(w.change, Some(5.0));
}

#[test]
fn a_window_starts_at_zero() {
    let e = Env::new();
    e.reading(T0 + 2 * HOUR, 4.0, R);
    // An hour into the window, before its first reading: 0 %, held from the window's start.
    let x = explain(&e, T0 + HOUR, T0 + 3 * HOUR, T0 + DAY);
    let w = weekly(&x);
    assert_eq!(w.start.map(|s| (s.percent, s.read_at)), Some((0.0, ts(T0))));
    assert_eq!(w.change, Some(4.0));
}

#[test]
fn a_reset_inside_the_range_adds_each_windows_gain() {
    let e = Env::new();
    e.reading(R - 5 * HOUR, 70.0, R);
    e.reading(R - 2 * HOUR, 80.0, R);
    e.reading(R + 3 * HOUR, 6.0, R + WEEK);
    let x = explain(&e, R - 4 * HOUR, R + 4 * HOUR, R + DAY);
    let w = weekly(&x);
    // (80 − 70) before the reset, (6 − 0) after it.
    assert_eq!((w.change, w.resets, w.gap), (Some(16.0), 1, None));
    assert_eq!(w.start.map(|s| s.percent), Some(70.0));
    assert_eq!(w.end.map(|s| s.percent), Some(6.0));
}

#[test]
fn a_reset_without_a_recent_reading_before_it_has_no_change() {
    let e = Env::new();
    e.reading(R - 10 * HOUR, 80.0, R);
    e.reading(R + 3 * HOUR, 6.0, R + WEEK);
    let x = explain(&e, R - 9 * HOUR, R + 4 * HOUR, R + DAY);
    let w = weekly(&x);
    assert_eq!((w.change, w.gap), (None, Some(RangeGap::BeforeReset)));
    // At the limit the value cannot have moved: the gap does not matter.
    let e = Env::new();
    e.reading(R - 10 * HOUR, 100.0, R);
    e.reading(R + 3 * HOUR, 6.0, R + WEEK);
    let x = explain(&e, R - 9 * HOUR, R + 4 * HOUR, R + DAY);
    assert_eq!(weekly(&x).change, Some(6.0));
}

#[test]
fn a_range_ending_at_the_reset_does_not_cross_it() {
    let e = Env::new();
    e.reading(R - 5 * HOUR, 70.0, R);
    e.reading(R - 2 * HOUR, 80.0, R);
    let x = explain(&e, R - 4 * HOUR, R, R + DAY);
    let w = weekly(&x);
    assert_eq!((w.change, w.resets), (Some(10.0), 0));
    assert_eq!(w.end.map(|s| s.percent), Some(80.0));
}

#[test]
fn cost_and_sessions_match_the_session_list_of_the_same_span() {
    let e = Env::new();
    let big = e.session("aaaaaaaa-1111", e.proj_a, Some("Big"));
    let small = e.session("bbbbbbbb-2222", e.proj_b, Some("Small"));
    let outside = e.session("cccccccc-3333", e.proj_a, Some("Outside"));
    e.use_(big, e.opus, T0 + 2 * HOUR, 3.0, 0);
    e.use_(big, e.opus, T0 + 4 * HOUR, 2.0, 0);
    // Before the range: not counted, though the session is.
    e.use_(big, e.opus, T0 + HOUR, 7.0, 0);
    e.use_(small, e.sonnet, T0 + 3 * HOUR, 1.0, 0);
    e.use_(outside, e.opus, T0 + 9 * HOUR, 50.0, 0);
    for i in 0..6 {
        let s = e.session(&format!("dddddddd-{i}"), e.proj_b, None);
        e.use_(s, e.sonnet, T0 + 3 * HOUR + i * MIN, 0.1, 0);
    }
    let x = explain(&e, T0 + 2 * HOUR, T0 + 5 * HOUR, T0 + DAY);
    assert!(x.limits.is_empty(), "no readings, no limits");
    assert_eq!(x.totals.sessions, 8);
    assert_eq!(x.totals.cost, MicroUsd(6_600_000));
    assert_eq!(x.sessions.len(), EXPLAIN_SESSIONS as usize);
    assert_eq!(x.sessions[0].id, big);
    assert_eq!(x.sessions[0].cost, MicroUsd(5_000_000));
    assert_eq!(x.sessions[1].id, small);
    // The list the panel links to: the same span gives the same totals.
    let zone = FixedZone::utc();
    let ctx = e.ctx(&[], &zone, T0 + DAY);
    let filter = SessionFilter {
        range: Some(TimeRange::ALL),
        span: Some(x.range),
        ..SessionFilter::default()
    };
    assert_eq!(
        session_totals(&e.store, &ctx, &filter, &[]).expect("totals"),
        x.totals
    );
}

#[test]
fn previous_week_is_the_same_stretch_of_the_last_measured_week() {
    let e = Env::new();
    e.reading(T0 + HOUR, 5.0, R);
    e.reading(T0 + 3 * HOUR, 9.0, R);
    e.reading(T0 + 5 * HOUR, 12.0, R);
    e.reading(R + HOUR, 2.0, R + WEEK);
    e.reading(R + 4 * HOUR, 8.0, R + WEEK);
    let x = explain(&e, R + 2 * HOUR, R + 5 * HOUR, R + DAY);
    assert_eq!(weekly(&x).change, Some(6.0));
    let p = x.previous_week.expect("previous week");
    assert_eq!(p.week_start, ts(T0));
    assert_eq!(p.range, range(T0 + 2 * HOUR, T0 + 5 * HOUR));
    // 05:00 is the range's open end: the state just before it is still 9 %.
    assert_eq!(p.change.change, Some(4.0));
    // A range across the reset has no comparison.
    let x = explain(&e, R - HOUR, R + 2 * HOUR, R + DAY);
    assert!(x.previous_week.is_none());
}
