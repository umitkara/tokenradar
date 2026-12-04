//! "Explain this range" (Step 18m, ADR-085): what each limit did between two instants and which
//! sessions spent in them.
//!
//! - **Snapped to buckets.** Cost comes from `usage_5m`, so the range is widened to whole
//!   5-minute buckets. The readings are taken at the same edges, and the session list's `span`
//!   carries the snapped range: only then do the panel and the list add up to the same cost.
//! - **Raw readings.** The edges come from `limit_snapshots`, fused per window (ADR-060), never
//!   from a thinned chart series: LTTB would move the edges and so the change.
//! - **Known values** follow the pace rule ([`HOLD_MS`]): a reading's value holds for six hours,
//!   and across a longer gap when the next reading has the same value. A window starts at 0 %.
//!   An edge with no known value has no change, and the reason is given.
//! - **Resets.** A range that crosses a reset adds each window's gain: up to the last reading
//!   before the reset, then from 0 % (user decision). Without a known value before the reset
//!   there is no change.
//! - **No points per session.** Attribution is per 24-hour slice (ADR-064); the panel names
//!   sessions by cost only.

use std::collections::BTreeMap;

use rusqlite::params;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::sessions::{SessionFilter, SessionRow, SessionSort, SessionTotals};
use super::{HOLD_MS, QueryContext, Result, TimeRange, list_sessions, session_totals};
use crate::domain::{LimitKind, LimitRef, Source, Timestamp};
use crate::limits::fusion;
use crate::limits::window_length_ms;
use crate::store::{Store, WINDOW_MATCH_TOLERANCE_MS};

/// Sessions the panel lists at most.
pub const EXPLAIN_SESSIONS: u32 = 5;
const BUCKET_MS: i64 = 5 * 60_000;
/// Slack for float comparisons of percentages.
const EPS: f64 = 1e-9;

/// The answer for one range.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct RangeExplanation {
    /// The asked range widened to whole 5-minute buckets and cut at the core's clock: what every
    /// number here counts, and the `span` the session list must use to agree.
    pub range: TimeRange,
    /// Each limit with readings around the range: weekly first, then the 5-hour limit, then the
    /// scoped weekly limits by scope.
    pub limits: Vec<LimitChange>,
    /// The sessions with usage in the range, their cost and tokens there only.
    pub totals: SessionTotals,
    /// The most expensive of them, at most [`EXPLAIN_SESSIONS`].
    pub sessions: Vec<SessionRow>,
    /// The same stretch of the newest earlier measured weekly window, aligned to the window's
    /// start as the pace view is. `None` when the range crosses a reset or there is no such week.
    pub previous_week: Option<PreviousStretch>,
}

/// What one limit did in the range.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct LimitChange {
    pub limit: LimitRef,
    /// The known value at the range's start.
    pub start: Option<RangeEdge>,
    /// The known value at the range's end.
    pub end: Option<RangeEdge>,
    /// Points gained in the range, every window's gain added; `None` exactly when `gap` is set.
    pub change: Option<f64>,
    /// Resets inside the range.
    pub resets: u32,
    /// Why there is no change.
    pub gap: Option<RangeGap>,
}

/// A known value at an edge of the range.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Type)]
pub struct RangeEdge {
    /// The value, fused (ADR-060): a measurement, never an estimate.
    pub percent: f64,
    /// The reading it comes from; the window's start when no reading came before.
    pub read_at: Timestamp,
}

/// Why a change cannot be given.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum RangeGap {
    /// No known value at the start.
    Start,
    /// No known value at the end.
    End,
    /// No known value just before a reset inside the range.
    BeforeReset,
}

/// The pace view's comparison: the same part of an earlier week.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct PreviousStretch {
    pub range: TimeRange,
    /// The earlier window's start: the week the line belongs to.
    pub week_start: Timestamp,
    pub change: LimitChange,
}

/// One window's readings, as fusion takes them.
type Readings = Vec<(Timestamp, Source, f64)>;

/// One window's fused values, oldest first, with its start as a 0 % point.
struct Window {
    starts: i64,
    resets: i64,
    /// `(at, value)`; the first one is `(starts, 0)`.
    points: Vec<(i64, f64)>,
}

fn same(a: f64, b: f64) -> bool {
    (a - b).abs() < EPS
}

impl Window {
    /// The known value at `t` inside the window.
    fn value_at(&self, t: i64) -> Option<RangeEdge> {
        let i = self
            .points
            .partition_point(|&(at, _)| at <= t)
            .checked_sub(1)?;
        let (at, value) = self.points[i];
        let held = t - at <= HOLD_MS
            || self
                .points
                .get(i + 1)
                .is_some_and(|&(_, next)| same(next, value));
        held.then(|| RangeEdge {
            percent: value,
            read_at: Timestamp::from_millis(at),
        })
    }

    /// The known value just before the reset: the last reading, if it is recent enough or at
    /// the limit (usage cannot pass 100 %).
    fn value_before_reset(&self) -> Option<f64> {
        let &(at, value) = self.points.last()?;
        (self.resets - at <= HOLD_MS || value >= 100.0 - EPS).then_some(value)
    }
}

/// `limit`'s windows with readings in `[lo, hi)`, oldest first.
fn windows(
    store: &Store,
    ctx: &QueryContext<'_>,
    limit: &LimitRef,
    len: i64,
    lo: i64,
    hi: i64,
) -> Result<Vec<Window>> {
    let scope = limit.scope.as_ref().map(ToString::to_string);
    let readings: Vec<(i64, String, f64, Option<i64>)> = store.read(|c| {
        Ok(c.prepare_cached(
            "SELECT observed_at, source, percent, resets_at FROM limit_snapshots
             WHERE account_id = ?1 AND limit_kind = ?2 AND scope IS ?3
               AND observed_at >= ?4 AND observed_at < ?5 AND source <> 'estimate'
             ORDER BY observed_at, id",
        )?
        .query_map(
            params![ctx.account.0, limit.kind.as_str(), scope, lo, hi],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )?
        .collect::<rusqlite::Result<_>>()?)
    })?;
    // Fusion is per window, as in the chart's series: group by `resets_at`.
    let mut groups: BTreeMap<i64, (i64, Readings)> = BTreeMap::new();
    for (at, source, percent, resets) in readings {
        let (Some(resets), Ok(source)) = (resets, source.parse::<Source>()) else {
            continue;
        };
        groups
            .entry(resets / WINDOW_MATCH_TOLERANCE_MS)
            .or_insert((resets, Vec::new()))
            .1
            .push((Timestamp::from_millis(at), source, percent));
    }
    Ok(groups
        .into_values()
        .map(|(resets, readings)| {
            let starts = resets - len;
            let mut points = vec![(starts, 0.0)];
            points.extend(
                fusion::series(&readings)
                    .into_iter()
                    .map(|(at, v)| (at.as_millis(), v))
                    .filter(|&(at, _)| at >= starts),
            );
            Window {
                starts,
                resets,
                points,
            }
        })
        .collect())
}

fn containing(windows: &[Window], t: i64) -> Option<&Window> {
    windows.iter().find(|w| w.starts <= t && t < w.resets)
}

/// What `limit` did in `[from, to]`.
fn limit_change(
    store: &Store,
    ctx: &QueryContext<'_>,
    limit: &LimitRef,
    from: i64,
    to: i64,
) -> Result<LimitChange> {
    let len = window_length_ms(&limit.kind).unwrap_or(0);
    // Back to the start of the window holding `from`; ahead far enough for the same-value rule.
    let hi = to
        .saturating_add(len)
        .min(ctx.now.as_millis().saturating_add(1));
    let all = windows(store, ctx, limit, len, from - len, hi.max(to + 1))?;
    // The range is `[from, to)`: its end is the state just before `to`, so a reset exactly at
    // `to` is not inside it.
    let last_t = (to - 1).max(from);
    let start = containing(&all, from).and_then(|w| w.value_at(from));
    let end = containing(&all, last_t).and_then(|w| w.value_at(last_t));
    let mut out = LimitChange {
        limit: limit.clone(),
        start,
        end,
        change: None,
        resets: 0,
        gap: None,
    };
    let Some(first) = start else {
        out.gap = Some(RangeGap::Start);
        return Ok(out);
    };
    let mut gained = 0.0;
    let mut level = first.percent;
    let mut at = from;
    loop {
        let Some(w) = containing(&all, at) else {
            out.gap = Some(RangeGap::End);
            return Ok(out);
        };
        if w.resets > last_t {
            break;
        }
        // The range runs past this window's reset.
        let Some(last) = w.value_before_reset() else {
            out.gap = Some(RangeGap::BeforeReset);
            return Ok(out);
        };
        gained += last - level;
        level = 0.0;
        at = w.resets;
        out.resets += 1;
    }
    let Some(last) = end else {
        out.gap = Some(RangeGap::End);
        return Ok(out);
    };
    out.change = Some(gained + last.percent - level);
    Ok(out)
}

/// The limits with readings around `[lo, hi)`: weekly, 5-hour, then scoped by scope.
fn limits_around(store: &Store, ctx: &QueryContext<'_>, lo: i64, hi: i64) -> Result<Vec<LimitRef>> {
    let rows: Vec<(String, Option<String>)> = store.read(|c| {
        Ok(c.prepare_cached(
            "SELECT DISTINCT limit_kind, scope FROM limit_snapshots
             WHERE account_id = ?1 AND observed_at >= ?2 AND observed_at < ?3
               AND source <> 'estimate'
               AND limit_kind IN ('weekly_all', 'session', 'weekly_scoped')",
        )?
        .query_map(params![ctx.account.0, lo, hi], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })?
        .collect::<rusqlite::Result<_>>()?)
    })?;
    let mut out: Vec<LimitRef> = rows
        .into_iter()
        .filter_map(|(kind, scope)| {
            let scope = match scope {
                Some(s) => Some(s.parse().ok()?),
                None => None,
            };
            Some(LimitRef::new(LimitKind::from(kind.as_str()), scope))
        })
        .collect();
    let rank = |k: &LimitKind| match k {
        LimitKind::WeeklyAll => 0,
        LimitKind::Session => 1,
        _ => 2,
    };
    out.sort_by(|a, b| {
        rank(&a.kind).cmp(&rank(&b.kind)).then_with(|| {
            a.scope
                .as_ref()
                .map(ToString::to_string)
                .cmp(&b.scope.as_ref().map(ToString::to_string))
        })
    });
    Ok(out)
}

/// The newest measured weekly window before the one holding `from`, and the same offsets into
/// it. `None` when the range crosses this window's reset or there is no earlier week.
fn previous_stretch(
    store: &Store,
    ctx: &QueryContext<'_>,
    from: i64,
    to: i64,
) -> Result<Option<PreviousStretch>> {
    let windows: Vec<(i64, i64, bool)> = store.read(|c| {
        Ok(c.prepare_cached(
            "SELECT starts_at, resets_at, estimated FROM limit_windows
             WHERE account_id = ?1 AND limit_kind = 'weekly_all' AND scope IS NULL
               AND starts_at <= ?2
             ORDER BY starts_at DESC LIMIT 16",
        )?
        .query_map(params![ctx.account.0, from], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get::<_, i64>(2)? != 0))
        })?
        .collect::<rusqlite::Result<_>>()?)
    })?;
    let Some(&(starts, resets, _)) = windows.first() else {
        return Ok(None);
    };
    if from >= resets || to > resets {
        return Ok(None);
    }
    let Some(&(p_starts, p_resets, _)) = windows
        .iter()
        .skip(1)
        .find(|&&(s, _, estimated)| !estimated && s < starts)
    else {
        return Ok(None);
    };
    let p_from = p_starts + (from - starts);
    let p_to = (p_starts + (to - starts)).min(p_resets);
    if p_to <= p_from {
        return Ok(None);
    }
    let limit = LimitRef::new(LimitKind::WeeklyAll, None);
    Ok(Some(PreviousStretch {
        range: TimeRange::new(Timestamp::from_millis(p_from), Timestamp::from_millis(p_to)),
        week_start: Timestamp::from_millis(p_starts),
        change: limit_change(store, ctx, &limit, p_from, p_to)?,
    }))
}

/// The range widened to whole buckets and cut at the core's clock (rounded up to its bucket).
pub fn snap_range(range: TimeRange, now: Timestamp) -> TimeRange {
    let floor = |t: i64| t.div_euclid(BUCKET_MS) * BUCKET_MS;
    let ceil = |t: i64| floor(t.saturating_add(BUCKET_MS - 1));
    let now = ceil(now.as_millis());
    let from = floor(range.from.as_millis()).min(now);
    let to = ceil(range.to.as_millis()).min(now).max(from);
    TimeRange::new(Timestamp::from_millis(from), Timestamp::from_millis(to))
}

/// Explains `range`: the limits' change, the cost and the most expensive sessions in it.
pub fn explain_range(
    store: &Store,
    ctx: &QueryContext<'_>,
    range: TimeRange,
) -> Result<RangeExplanation> {
    let range = snap_range(range, ctx.now);
    let (from, to) = (range.from.as_millis(), range.to.as_millis());
    let mut limits = Vec::new();
    for limit in limits_around(store, ctx, from - super::WEEK_MS, to.saturating_add(1))? {
        limits.push(limit_change(store, ctx, &limit, from, to)?);
    }
    let filter = SessionFilter {
        span: Some(range),
        ..SessionFilter::default()
    };
    let totals = session_totals(store, ctx, &filter, &[])?;
    let sessions = list_sessions(
        store,
        ctx,
        &filter,
        SessionSort::Cost,
        None,
        Some(EXPLAIN_SESSIONS),
        &[],
    )?
    .items;
    let previous_week = previous_stretch(store, ctx, from, to)?;
    Ok(RangeExplanation {
        range,
        limits,
        totals,
        sessions,
        previous_week,
    })
}
