//! The weekly focus (Step 18g): the pace against earlier weeks, threshold days, the weekly
//! change column, stored and recomputed summaries, and week-aligned ranges.

use super::*;

/// This week starts at `T0`; week `k` before it starts `k` weeks earlier.
fn week_start(k: i64) -> i64 {
    T0 - k * WEEK
}

/// A reading of the week starting at `start`, `hours` into it.
fn read(e: &Env, start: i64, hours: i64, percent: f64) {
    e.reading(start + hours * HOUR, percent, start + WEEK);
}

#[test]
fn pace_without_earlier_weeks_draws_this_week_with_its_gaps() {
    let e = Env::new();
    read(&e, T0, 1, 2.0);
    read(&e, T0, 5, 5.0);
    read(&e, T0, 30, 10.0);
    let zone = FixedZone::utc();
    let ctx = e.ctx(&[], &zone, T0 + 2 * DAY);
    let p = week_pace(&e.store, &ctx, 12).expect("pace");
    assert_eq!(p.starts_at, Some(ts(T0)));
    assert_eq!(p.resets_at, Some(ts(T0 + WEEK)));
    assert_eq!(p.now_offset, Some(2 * DAY));
    assert_eq!(p.lines.len(), 0);
    assert!(p.band.is_none());
    assert_eq!(p.unmeasured, 0);
    let current = p.current.expect("this week");
    let at = |h: i64| {
        let i = p
            .offsets
            .iter()
            .position(|&x| x == h * HOUR)
            .expect("offset");
        current.values[i]
    };
    assert_eq!(at(1), Some(2.0));
    assert_eq!(at(5), Some(5.0));
    // Six hours after 5 h nothing is known until the 30 h reading.
    assert_eq!(at(11), None);
    assert_eq!(at(30), Some(10.0));
    // 18 hours since the last reading: no value now.
    assert_eq!(current.at_now, None);
    assert!(p.offsets.windows(2).all(|w| w[0] < w[1]));
}

#[test]
fn pace_draws_last_week_bands_the_rest_and_leaves_estimated_weeks_out() {
    let e = Env::new();
    for k in 1..=6 {
        let s = week_start(k);
        #[allow(clippy::cast_precision_loss)]
        let k_ = k as f64;
        read(&e, s, 1, k_);
        read(&e, s, 20, 20.0 + k_);
        read(&e, s, 40, 40.0 + k_);
    }
    e.store
        .writer()
        .insert_estimated_window(
            e.account,
            LimitKind::WeeklyAll,
            ts(week_start(7)),
            ts(week_start(6)),
        )
        .expect("estimated");
    read(&e, T0, 1, 3.0);
    read(&e, T0, 21, 25.0);
    let zone = FixedZone::utc();
    let ctx = e.ctx(&[], &zone, T0 + 22 * HOUR);
    let p = week_pace(&e.store, &ctx, 12).expect("pace");
    assert_eq!(p.current.as_ref().and_then(|c| c.at_now), Some(25.0));
    assert_eq!(p.lines.len(), PACE_LINES);
    let starts: Vec<_> = p.lines.iter().map(|l| l.starts_at).collect();
    // Only last week is a line (Step 18m, G1); the older weeks make the band.
    assert_eq!(starts, [ts(week_start(1))]);
    // The same moment of last week: its 20 h reading, two hours old.
    assert_eq!(p.lines[0].at_now, Some(21.0));
    let band = p.band.expect("band");
    assert_eq!(band.weeks, 5);
    assert_eq!((band.from, band.to), (ts(week_start(6)), ts(week_start(1))));
    let i = p
        .offsets
        .iter()
        .position(|&x| x == 20 * HOUR)
        .expect("offset");
    assert_eq!((band.low[i], band.high[i]), (Some(22.0), Some(26.0)));
    assert_eq!(p.unmeasured, 1, "the estimated week is counted, not drawn");

    // Asking for one week only: no band.
    let p = week_pace(&e.store, &ctx, 1).expect("pace");
    assert_eq!(p.lines.len(), 1);
    assert!(p.band.is_none());
}

#[test]
fn pace_after_a_reset_without_a_reading_starts_at_the_reset() {
    let e = Env::new();
    read(&e, week_start(1), 2, 30.0);
    let zone = FixedZone::utc();
    let ctx = e.ctx(&[], &zone, T0 + 3 * HOUR);
    let p = week_pace(&e.store, &ctx, 12).expect("pace");
    assert_eq!(p.starts_at, Some(ts(T0)));
    assert_eq!(p.resets_at, None);
    assert_eq!(p.now_offset, Some(3 * HOUR));
    assert!(p.current.is_none());
    assert_eq!(p.lines.len(), 1);

    // No weekly window at all.
    let e = Env::new();
    let p = week_pace(&e.store, &e.ctx(&[], &zone, T0), 12).expect("pace");
    assert_eq!((p.starts_at, p.now_offset), (None, None));
    assert_eq!(p.offsets.len(), 0);
}

#[test]
fn threshold_days_list_measured_weeks_and_a_typical_day_after_four() {
    let e = Env::new();
    // Week 1: 75 on day 2 after an overnight gap, 90 two hours later, never 100.
    read(&e, week_start(1), 2, 50.0);
    read(&e, week_start(1), 49, 76.0);
    read(&e, week_start(1), 51, 91.0);
    // Week 2: only up to 60.
    read(&e, week_start(2), 2, 60.0);
    e.store
        .writer()
        .insert_estimated_window(
            e.account,
            LimitKind::WeeklyAll,
            ts(week_start(4)),
            ts(week_start(3)),
        )
        .expect("estimated");
    let zone = FixedZone::utc();
    let ctx = e.ctx(&[], &zone, T0 + HOUR);
    let range = TimeRange::new(ts(week_start(12)), ts(T0 + HOUR));
    let d = threshold_days(&e.store, &ctx, range).expect("days");
    assert!(!d.five_hour);
    assert_eq!(d.unmeasured, 1);
    assert_eq!(d.weeks.len(), 2);
    let w1 = &d.weeks[0];
    assert_eq!(w1.starts_at, ts(week_start(1)));
    assert_eq!(w1.peak_percent, Some(91.0));
    let got: Vec<_> = w1
        .crossings
        .iter()
        .map(|c| (c.threshold, c.day, c.after_gap))
        .collect();
    assert_eq!(got, vec![(75, 2, true), (90, 2, false)]);
    assert_eq!(d.weeks[1].crossings.len(), 0);
    assert_eq!(d.weeks[1].peak_percent, Some(60.0));
    assert_eq!(d.typical.len(), 0, "fewer than four weeks");

    // Two more measured weeks that cross 75 on days 4 and 1 (the estimated one stays out).
    read(&e, week_start(5), 98, 80.0);
    read(&e, week_start(6), 30, 100.0);
    let d = threshold_days(&e.store, &ctx, range).expect("days");
    assert_eq!(d.weeks.len(), 4);
    let t75 = d
        .typical
        .iter()
        .find(|t| t.threshold == 75)
        .expect("typical 75");
    // Days 2, 4, 1: the median is 2.
    assert_eq!((t75.day, t75.reached), (2, 3));
    assert!(
        d.typical
            .iter()
            .all(|t| t.threshold != 90 || t.reached >= 2),
        "a threshold reached in fewer than two weeks has no typical day"
    );
    let w6 = d.weeks.last().expect("week 6");
    assert_eq!(w6.crossings.len(), 3, "100 % also passes 75 and 90");

    // Readings of a 5-hour window make the card give way to the limit risk.
    e.store
        .writer()
        .record_snapshot(
            LimitObservation {
                account: e.account,
                kind: LimitKind::Session,
                scope: None,
                percent: 10.0,
                resets_at: Some(ts(T0 + 3 * HOUR)),
                severity: None,
                source: Source::Statusline,
                session_uuid: None,
                observed_at: ts(T0),
            },
            Some(5 * HOUR),
        )
        .expect("session reading");
    assert!(
        threshold_days(&e.store, &ctx, range)
            .expect("days")
            .five_hour
    );
}

#[test]
fn weekly_cycles_carry_the_change_against_the_week_before() {
    let e = Env::new();
    let s = e.session("aaaaaaaa-1111", e.proj_a, None);
    read(&e, week_start(3), 2, 30.0);
    e.use_(s, e.opus, week_start(3) + 3 * HOUR, 10.0, 0);
    read(&e, week_start(2), 2, 40.4);
    e.use_(s, e.opus, week_start(2) + 3 * HOUR, 12.0, 0);
    read(&e, week_start(1), 2, 35.6);
    e.use_(s, e.opus, week_start(1) + 3 * HOUR, 6.0, 0);
    read(&e, T0, 2, 5.0);
    let zone = FixedZone::utc();
    let ctx = e.ctx(&[], &zone, T0 + 4 * HOUR);
    attribution::refresh(&e.store, e.account, &[], ctx.now, true, true).expect("refresh");
    // Weeks 2, 1 and this one; week 3 is only the comparison for week 2.
    let range = TimeRange::new(ts(week_start(2) + HOUR), ts(T0 + 4 * HOUR));
    let rows = list_weeks(&e.store, &ctx, range).expect("weeks").items;
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0].delta, None, "the open week's peak is not final");
    let d1 = rows[1].delta.expect("week 1");
    assert_eq!(d1.peak_points, Some(36.0 - 40.0));
    assert!((d1.cost_percent.expect("cost") + 50.0).abs() < 1e-9);
    assert!(!d1.approx);
    let d2 = rows[2]
        .delta
        .expect("week 2 against week 3, outside the range");
    assert_eq!(d2.peak_points, Some(10.0));
    assert!((d2.cost_percent.expect("cost") - 20.0).abs() < 1e-9);
}

#[test]
fn summaries_are_stored_once_and_older_weeks_are_recomputed() {
    let e = Env::new();
    let s = e.session("aaaaaaaa-1111", e.proj_a, None);
    for k in 1..=3 {
        read(&e, week_start(k), 2, 20.0);
        e.use_(s, e.opus, week_start(k) + 3 * HOUR, 4.0, 0);
    }
    read(&e, T0, 2, 5.0);
    let zone = FixedZone::utc();
    let ctx = e.ctx(&[], &zone, T0 + 3 * HOUR);
    attribution::refresh(&e.store, e.account, &[], ctx.now, true, true).expect("refresh");

    // Last week's summary as the scheduler stores it.
    let latest = latest_digest(&e.store, &ctx).expect("latest").expect("one");
    assert!(latest.recomputed, "nothing stored yet");
    assert_eq!(latest.starts_at, ts(week_start(1)));
    let made = WeeklySummary {
        recomputed: false,
        generated_at: ts(T0 + HOUR),
        ..latest.clone()
    };
    assert!(store_weekly_summary(&e.store, &ctx, &made).expect("store"));
    assert!(
        !store_weekly_summary(&e.store, &ctx, &made).expect("again"),
        "a window keeps its first summary"
    );
    let back = get_digest(&e.store, &ctx, made.window_id)
        .expect("get")
        .expect("stored");
    assert_eq!(back, made);

    // New usage after the summary was made does not change it; recomputed weeks follow it.
    e.use_(s, e.opus, week_start(1) + 5 * HOUR, 4.0, 0);
    let list =
        list_digests(&e.store, &ctx, TimeRange::new(ts(week_start(3)), ts(T0))).expect("list");
    assert_eq!(list.len(), 3);
    assert_eq!(list[0], made);
    assert!(list[1].recomputed && list[2].recomputed);
    assert_eq!(list[1].previous.map(|p| p.cost), Some(MicroUsd(4_000_000)));
    assert_eq!(list[2].previous, None, "nothing before week 3");
    // The change comes filled, stored or not, so the UI never computes it.
    assert!(list[1].change.is_some());
    assert_eq!(list[1].change, list[1].delta());
    assert_eq!(list[0].change, made.delta());
    assert_eq!(list[2].change, None);

    // The open week has no summary.
    let open = list_weeks(&e.store, &ctx, TimeRange::new(ts(T0), ts(T0 + HOUR)))
        .expect("weeks")
        .items[0]
        .window
        .id;
    assert_eq!(get_digest(&e.store, &ctx, open).expect("get"), None);
}

#[test]
fn a_stored_summary_this_build_cannot_read_is_recomputed() {
    let e = Env::new();
    read(&e, week_start(1), 2, 20.0);
    let zone = FixedZone::utc();
    let ctx = e.ctx(&[], &zone, T0 + HOUR);
    let s = latest_digest(&e.store, &ctx).expect("latest").expect("one");
    e.store
        .writer()
        .insert_digest(
            e.account,
            "weekly",
            crate::store::StoredDigest {
                window_id: s.window_id,
                starts_at: s.starts_at,
                ends_at: s.resets_at,
                generated_at: ts(T0),
                version: SUMMARY_VERSION + 1,
                fields: "{}".into(),
            },
        )
        .expect("insert");
    let got = get_digest(&e.store, &ctx, s.window_id)
        .expect("get")
        .expect("some");
    assert!(got.recomputed);
}

#[test]
fn week_spans_align_to_weekly_windows() {
    let e = Env::new();
    read(&e, week_start(1), 2, 20.0);
    read(&e, T0, 2, 5.0);
    let zone = FixedZone::utc();
    let now = T0 + DAY;
    let ctx = e.ctx(&[], &zone, now);
    assert_eq!(
        week_span(&e.store, &ctx, 1).expect("span"),
        TimeRange::new(ts(T0), ts(now))
    );
    assert_eq!(
        week_span(&e.store, &ctx, 2).expect("span").from,
        ts(week_start(1))
    );
    // Two windows only: a third and fourth week reach back a week each.
    assert_eq!(
        week_span(&e.store, &ctx, 4).expect("span").from,
        ts(week_start(3))
    );

    // After the reset, before this week's first reading.
    let e = Env::new();
    read(&e, week_start(1), 2, 20.0);
    let ctx = e.ctx(&[], &zone, T0 + HOUR);
    assert_eq!(week_span(&e.store, &ctx, 1).expect("span").from, ts(T0));
    assert_eq!(
        week_span(&e.store, &ctx, 2).expect("span").from,
        ts(week_start(1))
    );

    // No weekly window: whole days.
    let e = Env::new();
    let ctx = e.ctx(&[], &zone, now);
    assert_eq!(
        week_span(&e.store, &ctx, 4).expect("span"),
        TimeRange::last_days(ts(now), 28)
    );
}
