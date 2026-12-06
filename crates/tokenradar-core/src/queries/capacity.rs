//! Capacity history (Step 18n, ADR-087): how much weighted usage one point of a limit stood
//! for, per period, and whether that changed.
//!
//! - **Independent per period.** Capacity is `Σ α_f · C_f / Σ Δp` over the edge-to-edge
//!   intervals of the period (the calibration's edges, [`intervals`]). The stored `k` is not
//!   used: neighbouring weeks share its observations.
//! - **One `α` per limit.** Every period of a limit uses the same family weights: the limit's
//!   own calibration, else the weekly one, else 1 for all (low confidence). A scoped limit
//!   counts only its family, without weights (ADR-061).
//! - **Periods.** A weekly or scoped limit's period is its window. The 5-hour limit's period is
//!   a seven-day stretch aligned to the weekly windows (local calendar weeks without them); all
//!   of its 5-hour windows' intervals add up.
//! - **Band.** Jackknife over 12-hour blocks: deterministic, no random numbers.
//! - **Estimated windows never count:** their peaks come from `k`, the result would be
//!   circular.
//! - **Verdict.** The latest period against the median of up to four earlier ones, or the last
//!   four pooled against the four before when one period holds too little. A plan change cuts
//!   the history: nothing before it is compared with anything after it.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use rusqlite::params;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::zone::local_day_start;
use super::{QueryContext, Result, bucket_col};
use crate::calibration::intervals::{self, Interval, Reading};
use crate::calibration::{MIN_SOURCE_INTERVALS, scope_family};
use crate::domain::{BUCKET_MS, LimitKind, LimitRef, ModelFamily, Scope, Source, Timestamp};
use crate::store::{PlanMark, Store, WINDOW_MATCH_TOLERANCE_MS};

const HOUR_MS: i64 = 3_600_000;
const DAY_MS: i64 = 24 * HOUR_MS;
const WEEK_MS: i64 = 7 * DAY_MS;

/// Periods a history holds at most: the verdict needs eight, the card shows the rest.
pub const HISTORY_PERIODS: usize = 16;
/// A period needs edges spanning at least this many points …
pub const MIN_POINTS: f64 = 20.0;
/// … on at least this many local days.
pub const MIN_DAYS: u32 = 3;
/// Periods pooled when one holds too little, and periods the median is taken over.
pub const POOL: usize = 4;
/// A change below this is "unchanged" (ADR-086: the formula error alone moves capacity ~10 %).
pub const UNCHANGED_BELOW: f64 = 0.10;
/// A change above this, with bands apart, is "changed".
pub const CHANGED_ABOVE: f64 = 0.15;
/// Points of use outside Claude Code above which a weekly period carries a note.
pub const SURFACE_NOTE_POINTS: f64 = 5.0;
/// Jackknife block length.
const BLOCK_MS: i64 = 12 * HOUR_MS;
/// Without weights, the verdict needs one family to carry at least this share of the cost.
pub const SINGLE_FAMILY_SHARE: f64 = 0.9;
/// A limit without a window for this long, while the weekly limit goes on, is gone.
const RETIRED_AFTER_MS: i64 = 14 * DAY_MS;
/// Two standard errors either side.
const BAND_SE: f64 = 2.0;

/// Weighted cost of local usage per point of the limit, `≈`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Type)]
pub struct CapacityBand {
    /// USD of `Σ α · cost` per point.
    pub value: f64,
    pub low: f64,
    pub high: f64,
}

impl CapacityBand {
    fn apart(&self, other: &Self) -> bool {
        self.high < other.low || other.high < self.low
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum PeriodStatus {
    /// Enough edges: the period has a capacity.
    Measured,
    /// Readings, but fewer than [`MIN_POINTS`] points or [`MIN_DAYS`] days of edges.
    Thin,
    /// Only estimated windows: no capacity by definition.
    Estimated,
    /// No window at all (the 5-hour limit in a week without use).
    Empty,
}

#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct CapacityPeriod {
    pub starts_at: Timestamp,
    pub ends_at: Timestamp,
    pub open: bool,
    pub status: PeriodStatus,
    /// Only for [`PeriodStatus::Measured`].
    pub capacity: Option<CapacityBand>,
    /// Points the edges span.
    pub points: f64,
    /// Local days with an edge.
    pub days: u32,
    /// The series the edges came from; sources are never mixed.
    pub source: Option<Source>,
    /// Points of the weekly limit used outside Claude Code, when above
    /// [`SURFACE_NOTE_POINTS`]: capacity may read low. Not corrected (ADR-087).
    pub other_surfaces: Option<f64>,
    /// A plan change falls in this period: nothing before it is compared with it.
    pub plan_changed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Unchanged,
    /// Less usage per point than before.
    Narrowed,
    /// More usage per point than before.
    Widened,
    /// See the reason.
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum UnknownReason {
    /// Even four periods pooled hold too little.
    LowUsage,
    /// Fewer than two periods to compare with (since a plan change, or at all).
    NoHistory,
    /// The change is between the thresholds, or the bands overlap.
    Unclear,
    /// The limit is no longer on the account.
    Retired,
    /// No measured period: only estimated windows.
    NotMeasured,
    /// No calibration and usage spread over several families: with every weight at 1 a
    /// shift in the model mix would read as a capacity change.
    NoCalibration,
}

#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct CapacityVerdict {
    pub verdict: Verdict,
    pub reason: Option<UnknownReason>,
    /// `subject / reference − 1`; `None` when nothing was compared.
    pub change: Option<f64>,
    /// The last four periods pooled against the four before.
    pub pooled: bool,
    pub subject: Option<CapacityBand>,
    pub reference: Option<CapacityBand>,
    /// What `subject` covers.
    pub subject_from: Option<Timestamp>,
    pub subject_to: Option<Timestamp>,
    /// Periods behind `reference`.
    pub reference_periods: u32,
}

impl CapacityVerdict {
    fn unknown(reason: UnknownReason) -> Self {
        Self {
            verdict: Verdict::Unknown,
            reason: Some(reason),
            change: None,
            pooled: false,
            subject: None,
            reference: None,
            subject_from: None,
            subject_to: None,
            reference_periods: 0,
        }
    }
}

/// Where the family weights came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum AlphaSource {
    /// The limit's own calibration.
    Own,
    /// The weekly limit's calibration.
    Weekly,
    /// No calibration: every family weighs 1, low confidence.
    Equal,
    /// A scoped limit counts one family; weights do not apply.
    Family,
}

#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct CapacityHistory {
    pub limit: LimitRef,
    /// Oldest first.
    pub periods: Vec<CapacityPeriod>,
    pub verdict: CapacityVerdict,
    /// The limit is no longer on the account; the history stays readable.
    pub retired: bool,
    pub alpha: AlphaSource,
    /// Only the weekly limit has a surface split; the others cannot see outside use.
    pub surfaces_known: bool,
    pub generated_at: Timestamp,
}

/// A limit the selector offers.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct CapacityLimit {
    pub limit: LimitRef,
    pub retired: bool,
}

/// One window of the limit, as `limit_windows` has it.
#[derive(Debug, Clone, Copy)]
struct Win {
    starts: i64,
    resets: i64,
    estimated: bool,
    peak: Option<f64>,
}

/// A period before measuring.
#[derive(Debug, Clone)]
struct Slot {
    starts: i64,
    ends: i64,
    /// Measured windows (resets) in the slot.
    measured: Vec<i64>,
    estimated: usize,
    peak: Option<f64>,
}

/// Weighted cost and points of one 12-hour block.
#[derive(Debug, Clone, Copy, Default)]
struct Block {
    cost: f64,
    dp: f64,
}

/// What one period (or a pool) measured.
#[derive(Debug, Clone, Default)]
struct Measure {
    blocks: BTreeMap<(usize, i64), Block>,
    days: BTreeSet<i64>,
}

impl Measure {
    fn points(&self) -> f64 {
        // `fold` from +0: an empty float `sum` is -0, which the UI would print as "-0".
        self.blocks.values().fold(0.0, |total, b| total + b.dp)
    }

    fn days(&self) -> u32 {
        u32::try_from(self.days.len()).unwrap_or(u32::MAX)
    }

    fn enough(&self) -> bool {
        self.points() >= MIN_POINTS && self.days() >= MIN_DAYS
    }

    fn absorb(&mut self, other: &Self) {
        self.blocks
            .extend(other.blocks.iter().map(|(k, b)| (*k, *b)));
        self.days.extend(other.days.iter().copied());
    }

    /// Ratio of sums with a leave-one-block-out band.
    fn band(&self) -> Option<CapacityBand> {
        let (cost, dp) = self
            .blocks
            .values()
            .fold((0.0, 0.0), |(c, d), b| (c + b.cost, d + b.dp));
        if dp <= 0.0 || cost <= 0.0 {
            return None;
        }
        let value = cost / dp / 1e6;
        let parts: Vec<f64> = self
            .blocks
            .values()
            .filter(|b| dp - b.dp > 0.0)
            .map(|b| (cost - b.cost) / (dp - b.dp) / 1e6)
            .collect();
        #[allow(clippy::cast_precision_loss)]
        let n = parts.len() as f64;
        let se = if parts.len() >= 2 {
            let mean = parts.iter().sum::<f64>() / n;
            ((n - 1.0) / n * parts.iter().map(|p| (p - mean).powi(2)).sum::<f64>()).sqrt()
        } else {
            value
        };
        Some(CapacityBand {
            value,
            low: (value - BAND_SE * se).max(0.0),
            high: value + BAND_SE * se,
        })
    }
}

/// The limits with windows on the account, weekly first.
pub fn capacity_limits(store: &Store, ctx: &QueryContext<'_>) -> Result<Vec<CapacityLimit>> {
    let rows: Vec<(String, Option<String>, i64)> = store.read(|c| {
        Ok(c.prepare_cached(
            "SELECT limit_kind, scope, MAX(resets_at) FROM limit_windows
             WHERE account_id = ?1 GROUP BY limit_kind, scope",
        )?
        .query_map([ctx.account.0], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
        .collect::<rusqlite::Result<_>>()?)
    })?;
    let weekly_last = rows
        .iter()
        .find(|(k, s, _)| k == "weekly_all" && s.is_none())
        .map(|r| r.2);
    let mut out: Vec<CapacityLimit> = rows
        .into_iter()
        .filter_map(|(kind, scope, last)| {
            let limit = LimitRef::new(
                LimitKind::from(kind.as_str()),
                scope.and_then(|s| s.parse::<Scope>().ok()),
            );
            supported(&limit).then(|| CapacityLimit {
                retired: retired(&limit, last, weekly_last, ctx.now.as_millis()),
                limit,
            })
        })
        .collect();
    out.sort_by_key(|l| match l.limit.kind {
        LimitKind::WeeklyAll => 0,
        LimitKind::Session => 1,
        _ => 2,
    });
    Ok(out)
}

fn supported(limit: &LimitRef) -> bool {
    match limit.kind {
        LimitKind::WeeklyAll | LimitKind::Session => limit.scope.is_none(),
        LimitKind::WeeklyScoped => scope_family(limit.scope.as_ref()).is_some(),
        _ => false,
    }
}

fn retired(limit: &LimitRef, last: i64, weekly_last: Option<i64>, now: i64) -> bool {
    limit.kind != LimitKind::WeeklyAll
        && last < now - RETIRED_AFTER_MS
        && weekly_last.is_some_and(|w| w > last + WEEK_MS)
}

/// The capacity history of `limit`: up to [`HISTORY_PERIODS`] periods and the verdict.
pub fn capacity_history(
    store: &Store,
    ctx: &QueryContext<'_>,
    limit: &LimitRef,
) -> Result<CapacityHistory> {
    let now = ctx.now.as_millis();
    let (weights, alpha) = weights(ctx, limit);
    let family = scope_family(limit.scope.as_ref());
    let scope = limit.scope.as_ref().map(ToString::to_string);
    let own = windows(store, ctx, limit.kind.as_str(), scope.as_deref())?;
    let weekly = if limit.kind == LimitKind::WeeklyAll {
        own.clone()
    } else {
        windows(store, ctx, "weekly_all", None)?
    };
    let is_retired = own
        .last()
        .is_some_and(|w| retired(limit, w.resets, weekly.last().map(|w| w.resets), now));
    let slots = if limit.kind == LimitKind::Session {
        session_slots(ctx, &own, &weekly)
    } else {
        own.iter()
            .rev()
            .take(HISTORY_PERIODS)
            .rev()
            .map(|w| Slot {
                starts: w.starts,
                ends: w.resets,
                measured: if w.estimated { vec![] } else { vec![w.resets] },
                estimated: usize::from(w.estimated),
                peak: w.peak,
            })
            .collect()
    };
    let plans = store.plan_history(ctx.account)?;
    let (measures, sources) = measure(store, ctx, limit, &slots, &weights, family)?;
    let surfaces = if limit.kind == LimitKind::WeeklyAll {
        surface_points(store, ctx, &slots)?
    } else {
        vec![None; slots.len()]
    };
    let periods: Vec<CapacityPeriod> = slots
        .iter()
        .zip(&measures)
        .zip(sources)
        .zip(surfaces)
        .map(|(((s, m), source), other)| {
            let status = if !s.measured.is_empty() && !m.blocks.is_empty() {
                if m.enough() {
                    PeriodStatus::Measured
                } else {
                    PeriodStatus::Thin
                }
            } else if !s.measured.is_empty() {
                PeriodStatus::Thin
            } else if s.estimated > 0 {
                PeriodStatus::Estimated
            } else {
                PeriodStatus::Empty
            };
            CapacityPeriod {
                starts_at: Timestamp::from_millis(s.starts),
                ends_at: Timestamp::from_millis(s.ends),
                open: s.ends > now,
                status,
                capacity: if status == PeriodStatus::Measured {
                    m.band()
                } else {
                    None
                },
                points: m.points(),
                days: m.days(),
                source,
                other_surfaces: other.filter(|p| *p > SURFACE_NOTE_POINTS),
                plan_changed: plan_changes(&plans).any(|t| s.starts <= t && t < s.ends),
            }
        })
        .collect();
    let epochs: Vec<usize> = slots
        .iter()
        .map(|s| plan_changes(&plans).filter(|t| *t < s.ends).count())
        .collect();
    let verdict = if is_retired {
        CapacityVerdict::unknown(UnknownReason::Retired)
    } else {
        guarded(
            store,
            ctx,
            alpha,
            &slots,
            verdict(&periods, &measures, &epochs),
        )?
    };
    Ok(CapacityHistory {
        limit: limit.clone(),
        periods,
        verdict,
        retired: is_retired,
        alpha,
        surfaces_known: limit.kind == LimitKind::WeeklyAll,
        generated_at: ctx.now,
    })
}

/// Points of each weekly slot used outside Claude Code: the surface split's other share of
/// the window's peak.
fn surface_points(
    store: &Store,
    ctx: &QueryContext<'_>,
    slots: &[Slot],
) -> Result<Vec<Option<f64>>> {
    store.read(|c| {
        slots
            .iter()
            .map(|s| {
                let share: f64 = super::overview::breakdown_rows(c, ctx, s.starts)?
                    .into_iter()
                    .filter(|(k, _)| k != "claude_code")
                    .map(|(_, p)| p)
                    .sum();
                Ok(s.peak.map(|p| share / 100.0 * p))
            })
            .collect()
    })
}

/// Without weights a comparison over mixed usage gets no verdict (ADR-087 addendum): a shift
/// in the model mix would read as a capacity change, or hide one.
fn guarded(
    store: &Store,
    ctx: &QueryContext<'_>,
    alpha: AlphaSource,
    slots: &[Slot],
    v: CapacityVerdict,
) -> Result<CapacityVerdict> {
    let (Some(from), Some(to)) = (v.subject_from, v.subject_to) else {
        return Ok(v);
    };
    if alpha != AlphaSource::Equal || v.change.is_none() {
        return Ok(v);
    }
    // From the oldest period the comparison may have read.
    let first = slots.first().map_or(from.as_millis(), |s| s.starts);
    if largest_family_share(store, ctx, first, to.as_millis())? >= SINGLE_FAMILY_SHARE {
        return Ok(v);
    }
    Ok(CapacityVerdict {
        verdict: Verdict::Unknown,
        reason: Some(UnknownReason::NoCalibration),
        ..v
    })
}

/// The largest family's share of the cost in `[from, to)`; 1 without cost.
fn largest_family_share(store: &Store, ctx: &QueryContext<'_>, from: i64, to: i64) -> Result<f64> {
    let rows: Vec<i64> = store.read(|c| {
        Ok(c.prepare_cached(&format!(
            "SELECT SUM(u.cost_micro_usd) FROM usage_5m u JOIN models m ON m.id = u.model_id
             WHERE u.account_id = ?1 AND {b} >= ?2 AND {b} < ?3 GROUP BY m.family",
            b = bucket_col(from, to)
        ))?
        .query_map(params![ctx.account.0, from, to], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?)
    })?;
    let all: i64 = rows.iter().sum();
    #[allow(clippy::cast_precision_loss)]
    Ok(if all <= 0 {
        1.0
    } else {
        *rows.iter().max().unwrap_or(&0) as f64 / all as f64
    })
}

/// Times of plan changes; the first mark is where the history starts, not a change.
fn plan_changes(plans: &[PlanMark]) -> impl Iterator<Item = i64> + '_ {
    plans.iter().skip(1).map(|m| m.since.as_millis())
}

pub(super) fn weights(
    ctx: &QueryContext<'_>,
    limit: &LimitRef,
) -> (BTreeMap<ModelFamily, f64>, AlphaSource) {
    if limit.kind == LimitKind::WeeklyScoped {
        return (BTreeMap::new(), AlphaSource::Family);
    }
    let find = |kind: &LimitKind| {
        ctx.calibrations
            .iter()
            .find(|c| &c.kind == kind && c.scope.is_none())
    };
    if let Some(c) = find(&limit.kind) {
        (c.alpha.clone(), AlphaSource::Own)
    } else if let Some(c) = find(&LimitKind::WeeklyAll) {
        (c.alpha.clone(), AlphaSource::Weekly)
    } else {
        (BTreeMap::new(), AlphaSource::Equal)
    }
}

fn windows(
    store: &Store,
    ctx: &QueryContext<'_>,
    kind: &str,
    scope: Option<&str>,
) -> Result<Vec<Win>> {
    store.read(|c| {
        Ok(c.prepare_cached(
            "SELECT starts_at, resets_at, estimated, peak_percent FROM limit_windows
             WHERE account_id = ?1 AND limit_kind = ?2 AND scope IS ?3 AND starts_at < ?4
             ORDER BY resets_at",
        )?
        .query_map(
            params![ctx.account.0, kind, scope, ctx.now.as_millis()],
            |r| {
                Ok(Win {
                    starts: r.get(0)?,
                    resets: r.get(1)?,
                    estimated: r.get::<_, i64>(2)? != 0,
                    peak: r.get(3)?,
                })
            },
        )?
        .collect::<rusqlite::Result<_>>()?)
    })
}

/// Seven-day slots for the 5-hour limit: aligned to the newest weekly reset, or local weeks
/// starting Monday without weekly windows. Only from the first 5-hour window on.
fn session_slots(ctx: &QueryContext<'_>, own: &[Win], weekly: &[Win]) -> Vec<Slot> {
    let Some(first) = own.first() else {
        return Vec::new();
    };
    let now = ctx.now.as_millis();
    let anchor = weekly.last().map_or_else(
        || {
            // The local Monday on or before now.
            let day = local_day_start(ctx.zone, ctx.now);
            let weekday = super::local_weekday(ctx.zone, day);
            local_day_start(
                ctx.zone,
                Timestamp::from_millis(day.as_millis() - i64::from(weekday) * DAY_MS + 3 * HOUR_MS),
            )
            .as_millis()
        },
        |w| w.resets,
    );
    // The slot holding now ends at `end`.
    let end = anchor + (now - anchor).div_euclid(WEEK_MS) * WEEK_MS + WEEK_MS;
    let mut slots: Vec<Slot> = (0..i64::try_from(HISTORY_PERIODS).unwrap_or(16))
        .rev()
        .map(|i| end - (i + 1) * WEEK_MS)
        .filter(|s| s + WEEK_MS > first.starts)
        .map(|starts| Slot {
            starts,
            ends: starts + WEEK_MS,
            measured: Vec::new(),
            estimated: 0,
            peak: None,
        })
        .collect();
    for w in own {
        if let Some(s) = slots
            .iter_mut()
            .find(|s| s.starts < w.resets && w.resets <= s.ends)
        {
            if w.estimated {
                s.estimated += 1;
            } else {
                s.measured.push(w.resets);
            }
        }
    }
    slots
}

/// Edge intervals per slot, costed with `weights`.
fn measure(
    store: &Store,
    ctx: &QueryContext<'_>,
    limit: &LimitRef,
    slots: &[Slot],
    weights: &BTreeMap<ModelFamily, f64>,
    family: Option<ModelFamily>,
) -> Result<(Vec<Measure>, Vec<Option<Source>>)> {
    let mut measures = vec![Measure::default(); slots.len()];
    let mut sources = vec![None; slots.len()];
    let Some((lo, hi)) = slots
        .iter()
        .filter(|s| !s.measured.is_empty())
        .map(|s| (s.starts, s.ends))
        .reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
    else {
        return Ok((measures, sources));
    };
    let scope = limit.scope.as_ref().map(ToString::to_string);
    let readings: Vec<(i64, String, f64, Option<i64>)> = store.read(|c| {
        Ok(c.prepare_cached(
            "SELECT observed_at, source, percent, resets_at FROM limit_snapshots
             WHERE account_id = ?1 AND limit_kind = ?2 AND scope IS ?3
               AND observed_at >= ?4 AND observed_at < ?5 AND source IN ('statusline', 'api')
             ORDER BY observed_at, id",
        )?
        .query_map(
            params![
                ctx.account.0,
                limit.kind.as_str(),
                scope,
                lo,
                hi.min(ctx.now.as_millis() + 1)
            ],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )?
        .collect::<rusqlite::Result<_>>()?)
    })?;
    let series = |source: &str| -> Vec<Interval> {
        let rs: Vec<Reading> = readings
            .iter()
            .filter(|r| r.1 == source)
            .map(|r| Reading {
                at: Timestamp::from_millis(r.0),
                percent: r.2,
                resets_at: r.3.map(Timestamp::from_millis),
            })
            .collect();
        intervals::intervals(&rs)
    };
    let line = series("statusline");
    let api = series("api");
    if line.is_empty() && api.is_empty() {
        return Ok((measures, sources));
    }
    let ranges: Vec<(i64, i64)> = slots
        .iter()
        .filter(|s| !s.measured.is_empty())
        .map(|s| (s.starts, s.ends))
        .collect();
    let costs = CostIndex::load(store, ctx, &ranges, weights, family)?;
    let slot_of = |iv: &Interval| -> Option<usize> {
        let r = iv.resets_at.as_millis();
        slots.iter().position(|s| {
            s.measured
                .iter()
                .any(|m| (m - r).abs() <= WINDOW_MATCH_TOLERANCE_MS)
        })
    };
    let mut per_slot: Vec<[Vec<&Interval>; 2]> = vec![[Vec::new(), Vec::new()]; slots.len()];
    for (k, list) in [&line, &api].into_iter().enumerate() {
        for iv in list {
            if let Some(i) = slot_of(iv) {
                per_slot[i][k].push(iv);
            }
        }
    }
    for (i, [l, a]) in per_slot.into_iter().enumerate() {
        let points = |v: &[&Interval]| v.iter().map(|iv| iv.dp).sum::<f64>();
        let (source, chosen) = if l.len() >= MIN_SOURCE_INTERVALS || points(&l) >= points(&a) {
            (Source::Statusline, l)
        } else {
            (Source::Api, a)
        };
        if chosen.is_empty() {
            continue;
        }
        sources[i] = Some(source);
        let m = &mut measures[i];
        for iv in chosen {
            let to = iv.to.as_millis();
            let block = (to - slots[i].starts).div_euclid(BLOCK_MS);
            let b = m.blocks.entry((i, block)).or_default();
            b.cost += costs.between(iv.from.as_millis(), to);
            b.dp += iv.dp;
            m.days.insert(local_day_start(ctx.zone, iv.to).as_millis());
        }
    }
    Ok((measures, sources))
}

/// Weighted cost per five-minute bucket with prefix sums.
struct CostIndex {
    /// Bucket midpoints, ascending.
    mids: Vec<i64>,
    /// `prefix[i]` = weighted cost of the buckets before `i`, micro-USD.
    prefix: Vec<f64>,
}

impl CostIndex {
    /// Reads `ranges` (ascending, apart) through the time index, one query each: wider reads
    /// would group a whole table scan by bucket. The weights become a `CASE` on the model id,
    /// so SQLite groups by bucket alone, in index order.
    fn load(
        store: &Store,
        ctx: &QueryContext<'_>,
        ranges: &[(i64, i64)],
        weights: &BTreeMap<ModelFamily, f64>,
        family: Option<ModelFamily>,
    ) -> Result<Self> {
        let mut mids: Vec<i64> = Vec::new();
        let mut prefix = vec![0.0];
        store.read(|c| {
            let models: Vec<(i64, String)> = c
                .prepare_cached("SELECT id, family FROM models")?
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
                .collect::<rusqlite::Result<_>>()?;
            let mut case = String::from("CASE u.model_id");
            for (id, fam) in models {
                let fam = fam.parse::<ModelFamily>().unwrap_or(ModelFamily::Unknown);
                let w = if family.is_some_and(|f| f != fam) {
                    0.0
                } else {
                    weights.get(&fam).copied().unwrap_or(1.0)
                };
                if (w - 1.0).abs() > f64::EPSILON {
                    let _ = write!(case, " WHEN {id} THEN {w:?}");
                }
            }
            // Every weight 1: no `WHEN` arm, and a `CASE` without one is not valid SQL.
            let case = if case.contains("WHEN") {
                case + " ELSE 1.0 END"
            } else {
                "1.0".to_owned()
            };
            let sql = format!(
                "SELECT u.bucket_ts, SUM(u.cost_micro_usd * ({case})) FROM usage_5m u
                 WHERE u.account_id = ?1 AND u.bucket_ts >= ?2 AND u.bucket_ts < ?3
                 GROUP BY u.bucket_ts ORDER BY u.bucket_ts"
            );
            let mut stmt = c.prepare(&sql)?;
            let mut last_end = i64::MIN;
            for &(lo, hi) in ranges {
                // Overlapping ranges (the 5-hour slots never overlap; windows may touch).
                let lo = (lo - BUCKET_MS).max(last_end);
                if lo >= hi {
                    continue;
                }
                last_end = hi;
                let rows = stmt.query_map(params![ctx.account.0, lo, hi], |r| {
                    Ok((r.get::<_, i64>(0)?, r.get::<_, f64>(1)?))
                })?;
                for row in rows {
                    let (bucket, w) = row?;
                    let total = *prefix.last().expect("starts with 0");
                    mids.push(bucket + BUCKET_MS / 2);
                    prefix.push(total + w);
                }
            }
            Ok(())
        })?;
        Ok(Self { mids, prefix })
    }

    /// Weighted cost of the buckets whose midpoint is in `(from, to]`.
    fn between(&self, from: i64, to: i64) -> f64 {
        let lo = self.mids.partition_point(|m| *m <= from);
        let hi = self.mids.partition_point(|m| *m <= to);
        self.prefix[hi] - self.prefix[lo]
    }
}

/// The verdict for the latest period (see the module docs).
fn verdict(periods: &[CapacityPeriod], measures: &[Measure], epochs: &[usize]) -> CapacityVerdict {
    if !periods
        .iter()
        .any(|p| matches!(p.status, PeriodStatus::Measured | PeriodStatus::Thin))
    {
        return CapacityVerdict::unknown(UnknownReason::NotMeasured);
    }
    // The open period if it already holds enough, else the newest closed one with a window.
    let candidates: Vec<usize> = (0..periods.len())
        .filter(|&i| periods[i].status != PeriodStatus::Empty)
        .collect();
    let Some(&newest) = candidates.last() else {
        return CapacityVerdict::unknown(UnknownReason::NotMeasured);
    };
    let subject = if periods[newest].open && periods[newest].status != PeriodStatus::Measured {
        candidates
            .iter()
            .rev()
            .copied()
            .find(|&i| !periods[i].open)
            .unwrap_or(newest)
    } else {
        newest
    };
    let p = &periods[subject];
    if p.status == PeriodStatus::Estimated {
        return CapacityVerdict::unknown(UnknownReason::NotMeasured);
    }
    let epoch = epochs[subject];
    // Earlier periods since the last plan change, newest first, skipping estimated ones.
    let earlier: Vec<usize> = (0..subject)
        .rev()
        .filter(|&i| epochs[i] == epoch && periods[i].status != PeriodStatus::Estimated)
        .collect();
    if p.status == PeriodStatus::Measured {
        let refs: Vec<usize> = earlier
            .iter()
            .copied()
            .filter(|&i| periods[i].status == PeriodStatus::Measured)
            .take(POOL)
            .collect();
        if refs.len() < 2 {
            return CapacityVerdict::unknown(UnknownReason::NoHistory);
        }
        let mut bands: Vec<CapacityBand> =
            refs.iter().filter_map(|&i| periods[i].capacity).collect();
        bands.sort_by(|a, b| a.value.total_cmp(&b.value));
        let reference = median(&bands);
        let subject_band = p.capacity.expect("measured periods have a band");
        return judge(subject_band, reference, false, p, p, refs.len());
    }
    // Pooled: the last four (this one included) against the four before.
    let mut recent = Measure::default();
    let mut first = subject;
    for &i in std::iter::once(&subject).chain(earlier.iter()).take(POOL) {
        recent.absorb(&measures[i]);
        first = i;
    }
    if !recent.enough() {
        return CapacityVerdict::unknown(UnknownReason::LowUsage);
    }
    let before: Vec<usize> = earlier
        .iter()
        .copied()
        .filter(|&i| i < first)
        .take(POOL)
        .collect();
    let mut older = Measure::default();
    for &i in &before {
        older.absorb(&measures[i]);
    }
    let (Some(s), Some(r)) = (recent.band(), older.band()) else {
        return CapacityVerdict::unknown(UnknownReason::NoHistory);
    };
    if !older.enough() {
        return CapacityVerdict::unknown(UnknownReason::NoHistory);
    }
    judge(s, r, true, &periods[first], p, before.len())
}

/// The median band: the middle one, or for an even count the mean value with the hull of the
/// two middle bands.
fn median(sorted: &[CapacityBand]) -> CapacityBand {
    let n = sorted.len();
    if n % 2 == 1 {
        sorted[n / 2]
    } else {
        let (a, b) = (sorted[n / 2 - 1], sorted[n / 2]);
        CapacityBand {
            value: f64::midpoint(a.value, b.value),
            low: a.low.min(b.low),
            high: a.high.max(b.high),
        }
    }
}

fn judge(
    subject: CapacityBand,
    reference: CapacityBand,
    pooled: bool,
    from: &CapacityPeriod,
    to: &CapacityPeriod,
    refs: usize,
) -> CapacityVerdict {
    let change = subject.value / reference.value - 1.0;
    let (verdict, reason) = if change.abs() < UNCHANGED_BELOW {
        (Verdict::Unchanged, None)
    } else if change.abs() > CHANGED_ABOVE && subject.apart(&reference) {
        if change < 0.0 {
            (Verdict::Narrowed, None)
        } else {
            (Verdict::Widened, None)
        }
    } else {
        (Verdict::Unknown, Some(UnknownReason::Unclear))
    };
    CapacityVerdict {
        verdict,
        reason,
        change: Some(change),
        pooled,
        subject: Some(subject),
        reference: Some(reference),
        subject_from: Some(from.starts_at),
        subject_to: Some(to.ends_at),
        reference_periods: u32::try_from(refs).unwrap_or(u32::MAX),
    }
}
