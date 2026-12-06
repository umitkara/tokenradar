//! Capacity history (Step 18n): synthetic accounts whose limit follows `Σ α · cost / K` with a
//! known `K`, and the verdict each scenario must reach.

use super::*;

/// Tokens of one simulated message.
#[derive(Clone, Copy)]
struct Tok {
    input: u64,
    output: u64,
    read: u64,
    w5: u64,
    w1: u64,
}

/// About $1 on Opus 5.5, half on Sonnet 5.5.
const TOKENS: Tok = Tok {
    input: 30_000,
    output: 15_000,
    read: 1_000_000,
    w5: 0,
    w1: 50_000,
};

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
    tokens: Tok,
}

const NORMAL: Week = Week {
    capacity: 1.5,
    sonnet: 0.2,
    days: 7,
    events: 18,
    tokens: TOKENS,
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

/// One message priced by the table; returns its cost in USD.
fn message(e: &Env, session: SessionId, sonnet: bool, at: i64, t: Tok) -> f64 {
    let k = e.key.get() + 1;
    e.key.set(k);
    let (model, name) = if sonnet {
        (e.sonnet, "claude-sonnet-5-5")
    } else {
        (e.opus, "claude-opus-5-5")
    };
    let mut usage = Usage::default();
    usage.tokens.input = t.input;
    usage.tokens.output = t.output;
    usage.tokens.cache_read = t.read;
    usage.tokens.cache_w5m = t.w5;
    usage.tokens.cache_w1h = t.w1;
    let cost = crate::pricing::Pricing::claude().cost(name, &usage).cost;
    e.store
        .writer()
        .upsert_events(vec![UsageEvent {
            account_id: e.account,
            session_id: session,
            model_id: model,
            ts: ts(at),
            msg_key: MsgKey::from_ids(&format!("c{k}"), &format!("r{k}")),
            usage,
            cost,
        }])
        .expect("event");
    #[allow(clippy::cast_precision_loss)]
    let usd = cost.0 as f64 / 1e6;
    usd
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
                let alpha = if sonnet { ALPHA_SONNET } else { 1.0 };
                let used = message(e, s, sonnet, at, w.tokens) * alpha;
                weighted += used;
                snap(
                    e,
                    LimitKind::WeeklyAll,
                    at + MIN,
                    (weighted / w.capacity).floor(),
                    resets,
                    WEEK,
                );
                if five_hour {
                    let (reset, so_far) = match window {
                        Some((r, u)) if at < r => (r, u),
                        _ => (at - at.rem_euclid(HOUR) + 5 * HOUR, 0.0),
                    };
                    let so_far = so_far + used;
                    window = Some((reset, so_far));
                    let p = (so_far / (w.capacity * SESSION_SHARE)).floor().min(100.0);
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
    // Without weights the mix slide would read as a capacity change: no verdict.
    let h = capacity_history(&e.store, &e.ctx(&[], &zone, after(6)), &weekly()).expect("history");
    assert_eq!(h.alpha, AlphaSource::Equal);
    assert_eq!(h.verdict.verdict, Verdict::Unknown, "{:?}", h.verdict);
    assert_eq!(h.verdict.reason, Some(UnknownReason::NoCalibration));
    assert!(h.verdict.change.is_some(), "the comparison stays visible");

    // One family only: the weights do not matter and the verdict stands.
    let e = Env::new();
    let opus = Week {
        sonnet: 0.0,
        ..NORMAL
    };
    simulate(&e, &[opus; 6], false);
    let h = capacity_history(&e.store, &e.ctx(&[], &zone, after(6)), &weekly()).expect("history");
    assert_eq!(h.verdict.verdict, Verdict::Unchanged, "{:?}", h.verdict);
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
    // An empty sum, not -0 (which would print as "-0").
    assert!(h.periods.iter().all(|p| p.points.is_sign_positive()));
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

/// Id of the weekly window of simulated week `i`.
fn week_id(e: &Env, i: i64) -> i64 {
    e.store
        .read(|c| {
            Ok(c.query_row(
                "SELECT id FROM limit_windows WHERE limit_kind = 'weekly_all' AND resets_at = ?1",
                [T0 + (i + 1) * WEEK],
                |r| r.get(0),
            )?)
        })
        .expect("window")
}

/// The ring's part of the change, and checks that the parts add up to it.
fn share_of(b: &WeekBreakdown, ring: Ring) -> f64 {
    let change = b.change.expect("change");
    let sum: f64 = b.rings.iter().map(|r| r.points).sum();
    assert!(
        (sum - change).abs() <= 0.1,
        "parts {sum} vs change {change}"
    );
    let tokens: f64 = b.tokens.iter().map(|t| t.points).sum();
    let mix = b
        .rings
        .iter()
        .find(|r| r.ring == Ring::TokenMix)
        .expect("token mix")
        .points;
    assert!(
        (tokens - mix).abs() <= 0.01,
        "token parts {tokens} vs ring {mix}"
    );
    b.rings
        .iter()
        .find(|r| r.ring == ring)
        .expect("ring")
        .points
        / change
}

fn breakdown(e: &Env, now: i64, week: i64, against: Against) -> WeekBreakdown {
    let cals = [opus_sonnet_cal(LimitKind::WeeklyAll)];
    let zone = FixedZone::utc();
    week_breakdown(
        &e.store,
        &e.ctx(&cals, &zone, now),
        week_id(e, week),
        against,
        &weekly(),
    )
    .expect("breakdown")
}

#[test]
fn a_model_mix_shift_lands_on_the_model_ring() {
    let e = Env::new();
    let weeks = [
        Week {
            sonnet: 0.1,
            ..NORMAL
        },
        Week {
            sonnet: 0.6,
            ..NORMAL
        },
    ];
    simulate(&e, &weeks, false);
    let b = breakdown(&e, after(2), 1, Against::Previous);
    assert_eq!(b.status, BreakdownStatus::Ready);
    assert_eq!(b.compared, Comparison::Previous);
    assert!(b.capacity_measured);
    assert!(b.change.expect("change") < -10.0, "{b:?}");
    let cap = b
        .rings
        .iter()
        .find(|r| r.ring == Ring::Capacity)
        .expect("ring");
    assert!(
        (cap.after - 1.5).abs() < 0.15,
        "capacity in USD per point: {cap:?}"
    );
    let share = share_of(&b, Ring::ModelMix);
    assert!(share >= 0.8, "model mix share {share}: {:?}", b.rings);
    // Sonnet carries a quarter of the weighted cost: as Opus it would have cost more.
    let cf = b.counterfactual.expect("counterfactual");
    assert_eq!(cf.family, ModelFamily::Sonnet);
    assert!(cf.share > COUNTERFACTUAL_SHARE && cf.points > 0.0, "{cf:?}");
}

#[test]
fn a_token_type_shift_lands_on_the_token_ring_and_its_type() {
    let e = Env::new();
    // The same tokens per message, 100k of them moved from cache reads to 1-hour writes.
    let heavy = Tok {
        read: TOKENS.read - 100_000,
        w1: TOKENS.w1 + 100_000,
        ..TOKENS
    };
    let weeks = [
        NORMAL,
        Week {
            tokens: heavy,
            ..NORMAL
        },
    ];
    simulate(&e, &weeks, false);
    let b = breakdown(&e, after(2), 1, Against::Previous);
    assert!(b.change.expect("change") > 10.0, "{b:?}");
    let share = share_of(&b, Ring::TokenMix);
    assert!(share >= 0.8, "token mix share {share}: {:?}", b.rings);
    let top = b
        .tokens
        .iter()
        .max_by(|x, y| x.points.abs().total_cmp(&y.points.abs()))
        .expect("parts");
    assert_eq!(top.kind, TokenKind::CacheWrite1h);
}

#[test]
fn more_messages_land_on_volume_and_the_average_holds_four_weeks() {
    let e = Env::new();
    let mut weeks = vec![NORMAL; 5];
    weeks[4].events = 24;
    simulate(&e, &weeks, false);
    let b = breakdown(&e, after(5), 4, Against::Average);
    assert_eq!(b.compared, Comparison::Average);
    assert_eq!(b.reference.expect("reference").weeks, 4);
    let share = share_of(&b, Ring::Volume);
    assert!(share >= 0.8, "volume share {share}: {:?}", b.rings);
    // The oldest week has nothing before it.
    let b = breakdown(&e, after(5), 0, Against::Previous);
    assert_eq!(b.status, BreakdownStatus::NoReference);
}

#[test]
fn an_open_week_waits_then_meets_the_same_moment_of_last_week() {
    let e = Env::new();
    let weeks = [NORMAL, Week { days: 4, ..NORMAL }];
    simulate(&e, &weeks, false);
    // One active day, about 11 points.
    let early = breakdown(&e, T0 + WEEK + 8 * HOUR, 1, Against::Previous);
    assert_eq!(early.status, BreakdownStatus::Early);
    assert_eq!(early.compared, Comparison::SameMoment);
    let b = breakdown(&e, T0 + WEEK + 3 * DAY + 8 * HOUR, 1, Against::Average);
    assert_eq!(b.status, BreakdownStatus::Ready);
    assert_eq!(b.compared, Comparison::SameMoment);
    // Both sides cut at the same moment: about the same points.
    let (s, r) = (b.subject.expect("subject"), b.reference.expect("reference"));
    assert!((s.points - r.points).abs() <= 3.0, "{s:?} {r:?}");
    assert_eq!(s.messages, r.messages);
}
