//! Capacity history (Step 18n): synthetic accounts whose limit follows `Σ α · cost / K` with a
//! known `K`, and the verdict each scenario must reach.

use super::*;

/// Usage of one simulated week.
#[derive(Clone, Copy)]
struct Week {
    /// USD of weighted cost per point of the weekly limit.
    capacity: f64,
    /// Share of events on Sonnet, 0–1.
    sonnet: f64,
    /// Active days (from the week's first day).
    days: i64,
    /// Events per active day, one every 20 minutes from an hour after the reset time.
    events: i64,
    usd: f64,
}

const NORMAL: Week = Week {
    capacity: 1.5,
    sonnet: 0.2,
    days: 7,
    events: 18,
    usd: 1.0,
};

/// The true weight of Sonnet in the simulated limit.
const ALPHA_SONNET: f64 = 0.5;

fn snap(e: &Env, kind: LimitKind, at: i64, percent: f64, resets: i64, len: i64) {
    e.store
        .writer()
        .record_snapshot(
            LimitObservation {
                account: e.account,
                kind,
                scope: None,
                percent,
                resets_at: Some(ts(resets)),
                severity: None,
                source: Source::Statusline,
                session_uuid: None,
                observed_at: ts(at),
            },
            Some(len),
        )
        .expect("snapshot");
}

/// 5-hour capacity of the simulation: a fixed fraction of the weekly one, low enough that no
/// window reaches 100 % (a capped reading would hide points the cost still counts).
const SESSION_SHARE: f64 = 0.15;

/// Writes `weeks[i]` into the week starting `T0 + i·WEEK`, with weekly readings after every
/// event and, if `five_hour`, 5-hour readings too.
#[allow(clippy::many_single_char_names)]
fn simulate(e: &Env, weeks: &[Week], five_hour: bool) {
    let s = e.session("cap-session", e.proj_a, None);
    for (i, w) in weeks.iter().enumerate() {
        let i = i64::try_from(i).expect("small");
        let start = T0 + i * WEEK;
        let resets = start + WEEK;
        let mut weighted = 0.0;
        let mut window: Option<(i64, f64)> = None;
        for d in 0..w.days {
            for n in 0..w.events {
                let at = start + d * DAY + HOUR + n * 20 * MIN;
                // Deterministic mix: event `n` is Sonnet when its slot falls below the share.
                #[allow(clippy::cast_precision_loss)]
                let slot = ((n * 37 + d * 11 + i * 5) % 100) as f64 / 100.0;
                let sonnet = slot < w.sonnet;
                let (model, alpha) = if sonnet {
                    (e.sonnet, ALPHA_SONNET)
                } else {
                    (e.opus, 1.0)
                };
                e.use_(s, model, at, w.usd, 0);
                weighted += w.usd * alpha;
                snap(
                    e,
                    LimitKind::WeeklyAll,
                    at + MIN,
                    (weighted / w.capacity).floor(),
                    resets,
                    WEEK,
                );
                if five_hour {
                    let (reset, used) = match window {
                        Some((r, u)) if at < r => (r, u),
                        _ => (at - at.rem_euclid(HOUR) + 5 * HOUR, 0.0),
                    };
                    let used = used + w.usd * alpha;
                    window = Some((reset, used));
                    let p = (used / (w.capacity * SESSION_SHARE)).floor().min(100.0);
                    snap(e, LimitKind::Session, at + MIN, p, reset, 5 * HOUR);
                }
            }
        }
    }
}

fn opus_sonnet_cal(kind: LimitKind) -> Calibration {
    Calibration {
        kind,
        alpha: std::collections::BTreeMap::from([(ModelFamily::Sonnet, ALPHA_SONNET)]),
        fitted: vec![ModelFamily::Opus, ModelFamily::Sonnet],
        ..cal(1.0, 0.9, 1)
    }
}

fn weekly() -> LimitRef {
    LimitRef::new(LimitKind::WeeklyAll, None)
}

/// A few hours after the last simulated week closed; the open week has no use yet.
fn after(weeks: usize) -> i64 {
    T0 + i64::try_from(weeks).expect("small") * WEEK + 3 * HOUR
}

#[test]
fn constant_capacity_with_a_sliding_mix_is_unchanged() {
    let e = Env::new();
    let weeks: Vec<Week> = (0..6)
        .map(|i| Week {
            sonnet: 0.1 + 0.12 * f64::from(i),
            ..NORMAL
        })
        .collect();
    simulate(&e, &weeks, false);
    let cals = [opus_sonnet_cal(LimitKind::WeeklyAll)];
    let zone = FixedZone::utc();
    let h = capacity_history(&e.store, &e.ctx(&cals, &zone, after(6)), &weekly()).expect("history");
    assert_eq!(h.alpha, AlphaSource::Own);
    assert_eq!(h.periods.len(), 6);
    for p in &h.periods {
        assert_eq!(p.status, PeriodStatus::Measured, "{p:?}");
        let c = p.capacity.expect("band");
        assert!((c.value - 1.5).abs() / 1.5 < 0.03, "capacity {c:?}");
        assert!(c.low <= c.value && c.value <= c.high);
    }
    assert_eq!(h.verdict.verdict, Verdict::Unchanged, "{:?}", h.verdict);
    assert!(!h.verdict.pooled);
    assert_eq!(h.verdict.reference_periods, 4);
    // Without the weights the mix slide reads as a capacity change.
    let h = capacity_history(&e.store, &e.ctx(&[], &zone, after(6)), &weekly()).expect("history");
    assert_eq!(h.alpha, AlphaSource::Equal);
    assert_ne!(h.verdict.verdict, Verdict::Unchanged, "{:?}", h.verdict);
}

#[test]
fn a_twenty_percent_step_is_seen_in_the_first_closed_week_after_it() {
    let e = Env::new();
    let mut weeks = vec![NORMAL; 6];
    weeks[5].capacity = 1.5 * 0.8;
    simulate(&e, &weeks, true);
    let cals = [opus_sonnet_cal(LimitKind::WeeklyAll)];
    let zone = FixedZone::utc();
    let ctx = e.ctx(&cals, &zone, after(6));
    let h = capacity_history(&e.store, &ctx, &weekly()).expect("history");
    assert_eq!(h.verdict.verdict, Verdict::Narrowed, "{:?}", h.verdict);
    let change = h.verdict.change.expect("change");
    assert!((change + 0.2).abs() < 0.03, "change {change}");
    // Before the step's week closed: nothing changed.
    let before = e.ctx(&cals, &zone, after(5));
    let h = capacity_history(&e.store, &before, &weekly()).expect("history");
    assert_eq!(h.verdict.verdict, Verdict::Unchanged, "{:?}", h.verdict);

    // The 5-hour limit, pooled per week, sees the same step; it falls back to the weekly
    // weights without its own calibration.
    let session = LimitRef::new(LimitKind::Session, None);
    let h = capacity_history(&e.store, &ctx, &session).expect("history");
    assert_eq!(h.alpha, AlphaSource::Weekly);
    assert!(!h.surfaces_known);
    // Six simulated weeks and the open one, still without use.
    assert_eq!(h.periods.len(), 7, "{:?}", h.periods);
    assert!(
        h.periods[..6]
            .iter()
            .all(|p| p.status == PeriodStatus::Measured)
    );
    assert_eq!(h.periods[6].status, PeriodStatus::Empty);
    assert_eq!(h.verdict.verdict, Verdict::Narrowed, "{:?}", h.verdict);
    let c = h.periods[0].capacity.expect("band");
    assert!((c.value - 0.225).abs() / 0.225 < 0.05, "capacity {c:?}");
    let limits = capacity_limits(&e.store, &ctx).expect("limits");
    let kinds: Vec<_> = limits.iter().map(|l| l.limit.kind.clone()).collect();
    assert_eq!(kinds, [LimitKind::WeeklyAll, LimitKind::Session]);
    assert!(limits.iter().all(|l| !l.retired));
}

#[test]
fn light_use_pools_four_weeks_and_too_little_says_so() {
    let e = Env::new();
    // About 8 points a week on 3 days: one week is thin, four pooled are enough.
    let light = Week {
        days: 3,
        events: 4,
        ..NORMAL
    };
    simulate(&e, &[light; 8], false);
    let cals = [opus_sonnet_cal(LimitKind::WeeklyAll)];
    let zone = FixedZone::utc();
    let h = capacity_history(&e.store, &e.ctx(&cals, &zone, after(8)), &weekly()).expect("history");
    assert!(
        h.periods.iter().all(|p| p.status == PeriodStatus::Thin),
        "{:?}",
        h.periods
    );
    assert!(h.periods.iter().all(|p| p.capacity.is_none()));
    assert!(h.verdict.pooled, "{:?}", h.verdict);
    assert_eq!(h.verdict.verdict, Verdict::Unchanged, "{:?}", h.verdict);
    assert_eq!(h.verdict.reference_periods, 4);

    let e = Env::new();
    let tiny = Week {
        days: 1,
        events: 3,
        ..NORMAL
    };
    simulate(&e, &[tiny; 8], false);
    let h = capacity_history(&e.store, &e.ctx(&cals, &zone, after(8)), &weekly()).expect("history");
    assert_eq!(h.verdict.verdict, Verdict::Unknown);
    assert_eq!(h.verdict.reason, Some(UnknownReason::LowUsage));
}

#[test]
fn a_plan_change_cuts_the_history() {
    let e = Env::new();
    simulate(&e, &[NORMAL; 6], false);
    let w = e.store.writer();
    w.record_plan(e.account, Some("max".into()), Some("max_5x".into()), ts(T0))
        .expect("plan");
    w.record_plan(
        e.account,
        Some("max".into()),
        Some("max_20x".into()),
        ts(T0 + 5 * WEEK + HOUR),
    )
    .expect("plan");
    let cals = [opus_sonnet_cal(LimitKind::WeeklyAll)];
    let zone = FixedZone::utc();
    let h = capacity_history(&e.store, &e.ctx(&cals, &zone, after(6)), &weekly()).expect("history");
    assert!(h.periods[5].plan_changed);
    assert!(h.periods[..5].iter().all(|p| !p.plan_changed));
    assert_eq!(
        h.verdict.reason,
        Some(UnknownReason::NoHistory),
        "{:?}",
        h.verdict
    );
}

#[test]
fn estimated_weeks_have_no_capacity() {
    let e = Env::new();
    for i in 0..5 {
        e.store
            .writer()
            .insert_estimated_window(
                e.account,
                LimitKind::WeeklyAll,
                ts(T0 + i * WEEK),
                ts(T0 + (i + 1) * WEEK),
            )
            .expect("window");
    }
    let zone = FixedZone::utc();
    let h = capacity_history(&e.store, &e.ctx(&[], &zone, after(5)), &weekly()).expect("history");
    assert_eq!(h.periods.len(), 5);
    assert!(
        h.periods
            .iter()
            .all(|p| p.status == PeriodStatus::Estimated && p.capacity.is_none())
    );
    assert_eq!(h.verdict.reason, Some(UnknownReason::NotMeasured));
}

#[test]
fn a_five_hour_limit_that_went_away_is_retired() {
    let e = Env::new();
    simulate(&e, &[NORMAL; 3], true);
    // Three more weeks of weekly use only.
    let s = e.session("later", e.proj_b, None);
    for i in 3..6 {
        let start = T0 + i * WEEK;
        e.use_(s, e.opus, start + HOUR, 1.0, 0);
        snap(
            &e,
            LimitKind::WeeklyAll,
            start + HOUR + MIN,
            1.0,
            start + WEEK,
            WEEK,
        );
    }
    let zone = FixedZone::utc();
    let ctx = e.ctx(&[], &zone, after(6));
    let session = LimitRef::new(LimitKind::Session, None);
    let h = capacity_history(&e.store, &ctx, &session).expect("history");
    assert!(h.retired);
    assert_eq!(h.verdict.reason, Some(UnknownReason::Retired));
    assert!(
        h.periods.iter().any(|p| p.capacity.is_some()),
        "history stays readable"
    );
    let limits = capacity_limits(&e.store, &ctx).expect("limits");
    assert!(
        limits
            .iter()
            .any(|l| l.limit.kind == LimitKind::Session && l.retired)
    );
    assert!(
        limits
            .iter()
            .any(|l| l.limit.kind == LimitKind::WeeklyAll && !l.retired)
    );
}
