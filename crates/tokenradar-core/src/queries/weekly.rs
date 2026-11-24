//! The weekly focus (Step 18g, ADR-077): where this week stands against the weeks before, when
//! closed weeks crossed 75, 90 and 100 %, and week-aligned ranges.
//!
//! - **Measurements only.** Both read stored weekly readings, fused as the panel fuses them
//!   (ADR-060). Weeks without readings (estimated from transcripts) are left out and counted.
//! - **Known values.** Readings are whole numbers and only grow within a window, so the value
//!   between two readings is the earlier one. It counts as known for [`HOLD_MS`] after a
//!   reading (user decision), and across a longer gap when the next reading has the same
//!   value: the value cannot have moved and come back.
//! - **Aligned to the window's start**, not to the local calendar. A week whose reset moved
//!   (another account) is aligned to its own start.

use std::collections::BTreeSet;

use rusqlite::{OptionalExtension as _, params};
use serde::Serialize;
use specta::Type;

use super::{QueryContext, Result, TimeRange};
use crate::domain::{LimitKind, LimitRef, Scope, Timestamp};
use crate::limits::fusion;
use crate::store::{Store, WINDOW_MATCH_TOLERANCE_MS};

const MINUTE_MS: i64 = 60_000;
const HOUR_MS: i64 = 60 * MINUTE_MS;
const DAY_MS: i64 = 24 * HOUR_MS;
const WEEK_MS: i64 = 7 * DAY_MS;

/// How long a reading's value counts as known without a newer reading (user decision,
/// 2026-11-22).
pub const HOLD_MS: i64 = 6 * HOUR_MS;
/// Previous weeks drawn as their own line; older ones make one band.
pub const PACE_LINES: usize = 4;
/// Previous weeks the pace looks at, at most.
pub const MAX_PACE_WEEKS: u32 = 12;
/// The crossings the threshold days report.
pub const THRESHOLDS: [u8; 3] = [75, 90, 100];
/// Closed measured weeks before the threshold days name a typical day.
pub const MIN_TYPICAL_WEEKS: u32 = 4;

/// A weekly window as these queries need it.
#[derive(Debug, Clone, Copy)]
struct Week {
    id: i64,
    starts_at: i64,
    resets_at: i64,
    estimated: bool,
    peak: Option<f64>,
}

fn week_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<Week> {
    Ok(Week {
        id: r.get(0)?,
        starts_at: r.get(1)?,
        resets_at: r.get(2)?,
        estimated: r.get::<_, i64>(3)? != 0,
        peak: r.get(4)?,
    })
}

const WEEK_COLUMNS: &str = "id, starts_at, resets_at, estimated, peak_percent";

/// The weekly window open at `now`, if one is stored.
fn open_week(store: &Store, ctx: &QueryContext<'_>) -> Result<Option<Week>> {
    store.read(|c| {
        Ok(c.prepare_cached(&format!(
            "SELECT {WEEK_COLUMNS} FROM limit_windows
             WHERE account_id = ?1 AND limit_kind = 'weekly_all' AND scope IS NULL
               AND starts_at <= ?2 AND resets_at > ?2
             ORDER BY resets_at LIMIT 1"
        ))?
        .query_row(params![ctx.account.0, ctx.now.as_millis()], week_row)
        .optional()?)
    })
}

/// Weekly windows that reset at or before `until` (and by now), newest first, at most `limit`.
fn closed_weeks(
    store: &Store,
    ctx: &QueryContext<'_>,
    until: i64,
    limit: u32,
) -> Result<Vec<Week>> {
    store.read(|c| {
        Ok(c.prepare_cached(&format!(
            "SELECT {WEEK_COLUMNS} FROM limit_windows
             WHERE account_id = ?1 AND limit_kind = 'weekly_all' AND scope IS NULL
               AND resets_at <= ?2
             ORDER BY resets_at DESC, id DESC LIMIT ?3"
        ))?
        .query_map(
            params![
                ctx.account.0,
                until.min(ctx.now.as_millis()),
                i64::from(limit)
            ],
            week_row,
        )?
        .collect::<rusqlite::Result<_>>()?)
    })
}

/// Fused readings `(at, percent)` of each week, oldest first and unthinned, from one read.
fn readings(store: &Store, ctx: &QueryContext<'_>, weeks: &[Week]) -> Result<Vec<Vec<(i64, f64)>>> {
    let (Some(from), Some(to)) = (
        weeks.iter().map(|w| w.starts_at).min(),
        weeks.iter().map(|w| w.resets_at).max(),
    ) else {
        return Ok(Vec::new());
    };
    let now = ctx.now.as_millis();
    let snaps = store.unscoped_snapshots_between(
        ctx.account,
        LimitKind::WeeklyAll.as_str(),
        Timestamp::from_millis(from),
        Timestamp::from_millis(to.min(now) + 1),
    )?;
    Ok(weeks
        .iter()
        .map(|w| {
            let end = w.resets_at.min(now);
            let mine: Vec<_> = snaps
                .iter()
                .filter(|o| {
                    let at = o.observed_at.as_millis();
                    at >= w.starts_at
                        && at <= end
                        && o.resets_at.is_some_and(|r| {
                            (r.as_millis() - w.resets_at).abs() <= WINDOW_MATCH_TOLERANCE_MS
                        })
                })
                .map(|o| (o.observed_at, o.source, o.percent))
                .collect();
            fusion::series(&mine)
                .into_iter()
                .map(|(at, p)| (at.as_millis(), p))
                .collect()
        })
        .collect())
}

/// When a week's value is known: `(from, to, value)` as offsets from its start, `to`
/// exclusive, oldest first and never overlapping. `end` (an offset) cuts the last hold: now
/// for the open week, the reset for a closed one.
fn known(points: &[(i64, f64)], start: i64, end: i64) -> Vec<(i64, i64, f64)> {
    let mut out: Vec<(i64, i64, f64)> = Vec::new();
    for (i, &(at, value)) in points.iter().enumerate() {
        let from = at - start;
        let to = match points.get(i + 1) {
            Some(&(next, next_value)) => {
                if next - at <= HOLD_MS || same(next_value, value) {
                    next - start
                } else {
                    from + HOLD_MS
                }
            }
            None => (from + HOLD_MS).min(end),
        };
        if to <= from {
            continue;
        }
        match out.last_mut() {
            Some(last) if last.1 == from && same(last.2, value) => last.1 = to,
            _ => out.push((from, to, value)),
        }
    }
    out
}

fn same(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

/// The value of `segments` at offset `x`.
fn value_at(segments: &[(i64, i64, f64)], x: i64) -> Option<f64> {
    let i = segments.partition_point(|s| s.0 <= x).checked_sub(1)?;
    let (from, to, v) = segments[i];
    (x >= from && x < to).then_some(v)
}

/// One week of the pace chart.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct PaceWeek {
    pub window_id: i64,
    pub starts_at: Timestamp,
    pub resets_at: Timestamp,
    pub peak_percent: Option<f64>,
    /// One per [`WeekPace::offsets`]; `None` where the value is not known (a gap).
    pub values: Vec<Option<f64>>,
    /// The value at [`WeekPace::now_offset`] into this week; `None` when not known.
    pub at_now: Option<f64>,
}

/// A scoped weekly limit (e.g. Fable) open now, on this week's x (Step 18i, ADR-079): the
/// overview chart's optional third line.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct PaceScoped {
    pub scope: Scope,
    pub window_id: i64,
    /// One per [`WeekPace::offsets`], from this week's start; `None` where not known.
    pub values: Vec<Option<f64>>,
    pub at_now: Option<f64>,
}

/// The lowest and highest value of the older weeks, one per offset.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct PaceBand {
    pub low: Vec<Option<f64>>,
    pub high: Vec<Option<f64>>,
    /// How many weeks it spans.
    pub weeks: u32,
    pub from: Timestamp,
    pub to: Timestamp,
}

/// "This week" against the weeks before, aligned to the window's start.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct WeekPace {
    /// This week's start: the open window's, else the last reset (no reading yet this week);
    /// `None` without any weekly window.
    pub starts_at: Option<Timestamp>,
    /// `None` until this week has a reading.
    pub resets_at: Option<Timestamp>,
    /// How far into this week now is, in milliseconds.
    pub now_offset: Option<i64>,
    /// Milliseconds from each week's start, ascending: the shared x of every series. Each
    /// series is a step function: a value holds until the next offset.
    pub offsets: Vec<i64>,
    /// This week; `None` without readings.
    pub current: Option<PaceWeek>,
    /// The newest previous measured weeks, newest first, at most [`PACE_LINES`].
    pub lines: Vec<PaceWeek>,
    /// Older measured weeks; `None` with [`PACE_LINES`] or fewer.
    pub band: Option<PaceBand>,
    /// Previous weeks in the span without readings (estimated), left out.
    pub unmeasured: u32,
    /// Scoped weekly limits open now with readings, by scope.
    pub scoped: Vec<PaceScoped>,
    /// When the query ran (the core's clock).
    pub generated_at: Timestamp,
}

/// This week's readings against the `weeks` weekly windows before it (1–12).
pub fn week_pace(store: &Store, ctx: &QueryContext<'_>, weeks: u32) -> Result<WeekPace> {
    let now = ctx.now.as_millis();
    let open = open_week(store, ctx)?;
    let before = open.map_or(now, |w| w.starts_at + WINDOW_MATCH_TOLERANCE_MS);
    let previous = closed_weeks(store, ctx, before, weeks.clamp(1, MAX_PACE_WEEKS))?;
    let starts_at = open.map(|w| w.starts_at).or_else(|| {
        previous
            .first()
            .map(|w| w.resets_at)
            .filter(|r| now - r < WEEK_MS)
    });
    let now_offset = starts_at.map(|s| now - s);

    let measured: Vec<Week> = previous.iter().copied().filter(|w| !w.estimated).collect();
    let unmeasured = u32::try_from(previous.len() - measured.len()).unwrap_or(0);
    let mut all: Vec<Week> = Vec::with_capacity(measured.len() + 1);
    all.extend(open.filter(|w| !w.estimated));
    all.extend(measured.iter().copied());
    let points = readings(store, ctx, &all)?;
    let segments: Vec<Vec<(i64, i64, f64)>> = all
        .iter()
        .zip(&points)
        // The open week's value is known up to now, inclusive.
        .map(|(w, p)| known(p, w.starts_at, w.resets_at.min(now + 1) - w.starts_at))
        .collect();

    // Scoped limits open now, on this week's x (they reset with it, give or take).
    let scoped = match starts_at {
        Some(start) => scoped_segments(store, ctx, start)?,
        None => Vec::new(),
    };

    // The shared x: every place a value starts or stops, to the minute, and now.
    let mut grid: BTreeSet<i64> = BTreeSet::new();
    for s in segments
        .iter()
        .chain(scoped.iter().map(|(_, _, seg)| seg))
        .flatten()
    {
        grid.insert(s.0 / MINUTE_MS * MINUTE_MS);
        grid.insert(s.1 / MINUTE_MS * MINUTE_MS);
    }
    if let Some(n) = now_offset {
        grid.insert(n / MINUTE_MS * MINUTE_MS);
    }
    let offsets: Vec<i64> = grid
        .into_iter()
        .filter(|x| (0..=WEEK_MS).contains(x))
        .collect();

    let week = |w: &Week, seg: &[(i64, i64, f64)]| PaceWeek {
        window_id: w.id,
        starts_at: Timestamp::from_millis(w.starts_at),
        resets_at: Timestamp::from_millis(w.resets_at),
        peak_percent: w.peak,
        values: offsets.iter().map(|&x| value_at(seg, x)).collect(),
        at_now: now_offset.and_then(|n| value_at(seg, n)),
    };
    let has_open = open.is_some_and(|w| !w.estimated);
    let mut built: Vec<(Week, PaceWeek)> = Vec::new();
    for (w, seg) in all.iter().zip(&segments) {
        if seg.is_empty() {
            continue;
        }
        built.push((*w, week(w, seg)));
    }
    let mut current = None;
    if has_open
        && built
            .first()
            .is_some_and(|(w, _)| Some(w.id) == open.map(|o| o.id))
    {
        current = Some(built.remove(0).1);
    }
    let older = built.split_off(built.len().min(PACE_LINES));
    let lines = built.into_iter().map(|(_, p)| p).collect();
    let older: Vec<PaceWeek> = older.into_iter().map(|(_, p)| p).collect();
    let band = band_of(&older, offsets.len(), ctx.now);
    let scoped = scoped
        .into_iter()
        .map(|(scope, window_id, seg)| PaceScoped {
            scope,
            window_id,
            values: offsets.iter().map(|&x| value_at(&seg, x)).collect(),
            at_now: now_offset.and_then(|n| value_at(&seg, n)),
        })
        .collect();
    Ok(WeekPace {
        starts_at: starts_at.map(Timestamp::from_millis),
        resets_at: open.map(|w| Timestamp::from_millis(w.resets_at)),
        now_offset,
        offsets,
        current,
        lines,
        band,
        unmeasured,
        scoped,
        generated_at: ctx.now,
    })
}

/// The lowest and highest value of `older` (newest first) at each of `n` offsets; `None`
/// without older weeks.
fn band_of(older: &[PaceWeek], n: usize, now: Timestamp) -> Option<PaceBand> {
    if older.is_empty() {
        return None;
    }
    let mut low = Vec::with_capacity(n);
    let mut high = Vec::with_capacity(n);
    for i in 0..n {
        let vals = older.iter().filter_map(|p| p.values[i]);
        let (lo, hi) = vals.fold((None, None), |(lo, hi): (Option<f64>, Option<f64>), v| {
            (
                Some(lo.map_or(v, |l| l.min(v))),
                Some(hi.map_or(v, |h| h.max(v))),
            )
        });
        low.push(lo);
        high.push(hi);
    }
    Some(PaceBand {
        low,
        high,
        weeks: u32::try_from(older.len()).unwrap_or(u32::MAX),
        from: older.last().map_or(now, |p| p.starts_at),
        to: older.first().map_or(now, |p| p.resets_at),
    })
}

/// A scoped limit's known values on this week's x: `(scope, window id, segments)`.
type ScopedSegments = (Scope, i64, Vec<(i64, i64, f64)>);

/// The scoped limits open now with a known value, as offsets from `start` (this week's).
fn scoped_segments(
    store: &Store,
    ctx: &QueryContext<'_>,
    start: i64,
) -> Result<Vec<ScopedSegments>> {
    let now = ctx.now.as_millis();
    let mut out = Vec::new();
    for (scope, w) in open_scoped(store, ctx)? {
        let points = scoped_readings(store, ctx, &scope, &w)?;
        let seg = known(&points, start, w.resets_at.min(now + 1) - start);
        if !seg.is_empty() {
            out.push((scope, w.id, seg));
        }
    }
    Ok(out)
}

/// Measured scoped weekly windows open at `now`, by scope.
fn open_scoped(store: &Store, ctx: &QueryContext<'_>) -> Result<Vec<(Scope, Week)>> {
    let rows: Vec<(String, Week)> = store.read(|c| {
        Ok(c.prepare_cached(&format!(
            "SELECT scope, {WEEK_COLUMNS} FROM limit_windows
             WHERE account_id = ?1 AND limit_kind = 'weekly_scoped' AND scope IS NOT NULL
               AND estimated = 0 AND starts_at <= ?2 AND resets_at > ?2
             ORDER BY scope, resets_at"
        ))?
        .query_map(params![ctx.account.0, ctx.now.as_millis()], |r| {
            Ok((
                r.get(0)?,
                Week {
                    id: r.get(1)?,
                    starts_at: r.get(2)?,
                    resets_at: r.get(3)?,
                    estimated: r.get::<_, i64>(4)? != 0,
                    peak: r.get(5)?,
                },
            ))
        })?
        .collect::<rusqlite::Result<_>>()?)
    })?;
    let mut out: Vec<(Scope, Week)> = Vec::new();
    for (scope, w) in rows {
        let Ok(scope) = scope.parse::<Scope>() else {
            continue;
        };
        if out.last().is_none_or(|(s, _)| *s != scope) {
            out.push((scope, w));
        }
    }
    Ok(out)
}

/// Fused readings `(at, percent)` of one scoped window, oldest first and unthinned.
fn scoped_readings(
    store: &Store,
    ctx: &QueryContext<'_>,
    scope: &Scope,
    w: &Week,
) -> Result<Vec<(i64, f64)>> {
    let snaps = store.snapshots_between(
        ctx.account,
        Timestamp::from_millis(w.starts_at),
        Timestamp::from_millis(w.resets_at + WINDOW_MATCH_TOLERANCE_MS),
    )?;
    let limit = LimitRef::new(LimitKind::WeeklyScoped, Some(scope.clone()));
    let end = ctx.now.min(Timestamp::from_millis(w.resets_at));
    Ok(crate::limits::history::window_readings(
        &limit,
        Timestamp::from_millis(w.resets_at),
        w.resets_at - w.starts_at,
        &snaps,
        end,
    )
    .into_iter()
    .map(|r| (r.at.as_millis(), r.percent))
    .collect())
}

/// The first reading at or above a threshold in a closed week.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Type)]
pub struct Crossing {
    /// 75, 90 or 100.
    pub threshold: u8,
    pub at: Timestamp,
    /// 24-hour slice of the week from its start, 0–6 (as the weekly cycles count days).
    pub day: u8,
    /// No reading in the [`HOLD_MS`] before it: the threshold was crossed somewhere in the gap.
    pub after_gap: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct ThresholdWeek {
    pub window_id: i64,
    pub starts_at: Timestamp,
    pub resets_at: Timestamp,
    pub peak_percent: Option<f64>,
    /// Only the thresholds that were reached, lowest first.
    pub crossings: Vec<Crossing>,
}

/// The day a threshold is usually crossed, over at least [`MIN_TYPICAL_WEEKS`] weeks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
pub struct TypicalDay {
    pub threshold: u8,
    /// The median day (the lower one of an even count), 0–6.
    pub day: u8,
    /// Weeks that reached the threshold, of [`ThresholdDays::weeks`].
    pub reached: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct ThresholdDays {
    /// The account has 5-hour windows; the page then shows the limit risk card instead.
    pub five_hour: bool,
    /// Closed measured weekly windows in range, newest first.
    pub weeks: Vec<ThresholdWeek>,
    /// Closed weeks in range without readings (estimated), left out.
    pub unmeasured: u32,
    /// Empty until [`MIN_TYPICAL_WEEKS`] measured weeks; a threshold reached in fewer than two
    /// weeks has no typical day.
    pub typical: Vec<TypicalDay>,
    /// When the query ran (the core's clock).
    pub generated_at: Timestamp,
}

/// When the closed weekly windows overlapping `range` first reached 75, 90 and 100 %.
pub fn threshold_days(
    store: &Store,
    ctx: &QueryContext<'_>,
    range: TimeRange,
) -> Result<ThresholdDays> {
    let (five_hour, closed) = store.read(|c| {
        let five_hour = c
            .prepare_cached(
                "SELECT 1 FROM limit_windows WHERE account_id = ?1 AND limit_kind = 'session'
                 LIMIT 1",
            )?
            .query_row([ctx.account.0], |_| Ok(()))
            .optional()?
            .is_some();
        let closed: Vec<Week> = c
            .prepare_cached(&format!(
                "SELECT {WEEK_COLUMNS} FROM limit_windows
                 WHERE account_id = ?1 AND limit_kind = 'weekly_all' AND scope IS NULL
                   AND resets_at > ?2 AND starts_at < ?3 AND resets_at <= ?4
                 ORDER BY resets_at DESC, id DESC"
            ))?
            .query_map(
                params![
                    ctx.account.0,
                    range.from.as_millis(),
                    range.to.as_millis(),
                    ctx.now.as_millis()
                ],
                week_row,
            )?
            .collect::<rusqlite::Result<_>>()?;
        Ok((five_hour, closed))
    })?;
    let measured: Vec<Week> = closed.iter().copied().filter(|w| !w.estimated).collect();
    let unmeasured = u32::try_from(closed.len() - measured.len()).unwrap_or(0);
    let points = readings(store, ctx, &measured)?;
    let weeks: Vec<ThresholdWeek> = measured
        .iter()
        .zip(&points)
        .filter(|(_, p)| !p.is_empty())
        .map(|(w, p)| ThresholdWeek {
            window_id: w.id,
            starts_at: Timestamp::from_millis(w.starts_at),
            resets_at: Timestamp::from_millis(w.resets_at),
            peak_percent: w.peak,
            crossings: crossings(w, p),
        })
        .collect();
    let n = u32::try_from(weeks.len()).unwrap_or(u32::MAX);
    let typical = if n >= MIN_TYPICAL_WEEKS {
        THRESHOLDS
            .iter()
            .filter_map(|&t| {
                let mut days: Vec<u8> = weeks
                    .iter()
                    .filter_map(|w| w.crossings.iter().find(|c| c.threshold == t))
                    .map(|c| c.day)
                    .collect();
                if days.len() < 2 {
                    return None;
                }
                days.sort_unstable();
                Some(TypicalDay {
                    threshold: t,
                    day: days[(days.len() - 1) / 2],
                    reached: u32::try_from(days.len()).unwrap_or(u32::MAX),
                })
            })
            .collect()
    } else {
        Vec::new()
    };
    Ok(ThresholdDays {
        five_hour,
        weeks,
        unmeasured,
        typical,
        generated_at: ctx.now,
    })
}

fn crossings(w: &Week, points: &[(i64, f64)]) -> Vec<Crossing> {
    THRESHOLDS
        .iter()
        .filter_map(|&t| {
            let i = points.iter().position(|&(_, p)| p >= f64::from(t))?;
            let at = points[i].0;
            let before = if i == 0 { w.starts_at } else { points[i - 1].0 };
            Some(Crossing {
                threshold: t,
                at: Timestamp::from_millis(at),
                day: u8::try_from(((at - w.starts_at) / DAY_MS).clamp(0, 6)).unwrap_or(6),
                after_gap: at - before > HOLD_MS,
            })
        })
        .collect()
}

/// The first fused reading at or above 100 % in a window (the weekly cycles' `hit_at`).
pub(crate) fn first_full(
    store: &Store,
    ctx: &QueryContext<'_>,
    id: i64,
    starts_at: Timestamp,
    resets_at: Timestamp,
) -> Result<Option<Timestamp>> {
    let w = Week {
        id,
        starts_at: starts_at.as_millis(),
        resets_at: resets_at.as_millis(),
        estimated: false,
        peak: None,
    };
    Ok(readings(store, ctx, &[w])?
        .into_iter()
        .next()
        .and_then(|p| p.into_iter().find(|&(_, v)| v >= 100.0))
        .map(|(at, _)| Timestamp::from_millis(at)))
}

/// The last `weeks` weekly windows up to now (this one included), as a range ending now:
/// "this week" is 1. Without enough windows the range reaches back a week per missing one.
pub fn week_span(store: &Store, ctx: &QueryContext<'_>, weeks: u32) -> Result<TimeRange> {
    let weeks = weeks.clamp(1, 520);
    let now = ctx.now.as_millis();
    let rows: Vec<(i64, i64)> = store.read(|c| {
        Ok(c.prepare_cached(
            "SELECT starts_at, resets_at FROM limit_windows
             WHERE account_id = ?1 AND limit_kind = 'weekly_all' AND scope IS NULL
               AND starts_at <= ?2
             ORDER BY resets_at DESC, id DESC LIMIT ?3",
        )?
        .query_map(params![ctx.account.0, now, i64::from(weeks)], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })?
        .collect::<rusqlite::Result<_>>()?)
    })?;
    let Some(&(_, newest_reset)) = rows.first() else {
        return Ok(TimeRange::last_days(ctx.now, i64::from(weeks) * 7));
    };
    // Week starts, newest first. After a reset with no reading yet, this week starts there.
    let mut starts: Vec<i64> = Vec::with_capacity(rows.len() + 1);
    if newest_reset <= now {
        starts.push(newest_reset);
    }
    starts.extend(rows.iter().map(|r| r.0));
    let n = usize::try_from(weeks).unwrap_or(usize::MAX);
    let from = if let Some(&s) = starts.get(n - 1) {
        s
    } else {
        let oldest = *starts.last().unwrap_or(&now);
        let missing = i64::try_from(n - starts.len()).unwrap_or(0);
        oldest - missing * WEEK_MS
    };
    Ok(TimeRange::new(Timestamp::from_millis(from), ctx.now))
}

#[cfg(test)]
mod tests {
    use super::*;

    const START: i64 = 1_000 * DAY_MS;

    fn at(hours: i64) -> i64 {
        START + hours * HOUR_MS
    }

    #[test]
    fn a_value_holds_six_hours_then_is_unknown() {
        let seg = known(&[(at(1), 10.0), (at(20), 15.0)], START, WEEK_MS);
        assert_eq!(value_at(&seg, HOUR_MS), Some(10.0));
        assert_eq!(value_at(&seg, 7 * HOUR_MS - 1), Some(10.0));
        assert_eq!(value_at(&seg, 7 * HOUR_MS), None);
        assert_eq!(value_at(&seg, 20 * HOUR_MS), Some(15.0));
        // Before the first reading nothing is known.
        assert_eq!(value_at(&seg, 0), None);
    }

    #[test]
    fn an_unchanged_value_bridges_a_long_gap() {
        // 10 at 1 h and still 10 at 20 h: it cannot have moved in between.
        let seg = known(
            &[(at(1), 10.0), (at(20), 10.0), (at(21), 12.0)],
            START,
            WEEK_MS,
        );
        assert_eq!(
            seg,
            vec![
                (HOUR_MS, 21 * HOUR_MS, 10.0),
                (21 * HOUR_MS, 27 * HOUR_MS, 12.0)
            ]
        );
        assert_eq!(value_at(&seg, 12 * HOUR_MS), Some(10.0));
    }

    #[test]
    fn the_last_hold_stops_at_the_end() {
        let seg = known(&[(at(1), 4.0)], START, 3 * HOUR_MS);
        assert_eq!(seg, vec![(HOUR_MS, 3 * HOUR_MS, 4.0)]);
        // A reading at the very end leaves nothing to hold.
        assert_eq!(known(&[(at(3), 4.0)], START, 3 * HOUR_MS).len(), 0);
    }

    #[test]
    fn a_crossing_after_a_gap_is_flagged() {
        let w = Week {
            id: 1,
            starts_at: START,
            resets_at: START + WEEK_MS,
            estimated: false,
            peak: Some(91.0),
        };
        let c = crossings(&w, &[(at(2), 50.0), (at(49), 76.0), (at(51), 91.0)]);
        assert_eq!(c.len(), 2);
        assert_eq!((c[0].threshold, c[0].day, c[0].after_gap), (75, 2, true));
        assert_eq!((c[1].threshold, c[1].day, c[1].after_gap), (90, 2, false));
        // Already above at the first reading, late in the week: when it crossed is unknown.
        let c = crossings(&w, &[(at(30), 80.0)]);
        assert!(c[0].after_gap);
    }
}
