//! What the periodic summaries say (Step 17b): the past weekly limit window next to the one
//! before it, and the past local day. The notifier turns these into text; nothing here is
//! localized.
//!
//! **Stored weekly summaries (Step 18g, ADR-077).** A weekly summary is made once, about an
//! hour after the reset, whether or not it is shown as a notification, and kept as
//! [`WeeklySummary`] fields in `digests`. The notification and the window drawer both read that
//! row, so they say the same thing. A week closed before storing began, or while the app was
//! closed past the late limit, is computed from the archive when asked for and marked
//! `recomputed`.

use rusqlite::{OptionalExtension as _, params};
use serde::{Deserialize, Serialize};
use specta::Type;

use super::{
    Basis, CycleProject, CycleRow, ProjectRef, QueryContext, Result, ScopedPeak, TimeRange,
    WeekDelta, WindowRow, list_weeks,
};
use crate::attribution::Method;
use crate::domain::{LimitKind, MicroUsd, ProjectId, Timestamp};
use crate::limits::Confidence;
use crate::store::{Store, StoredDigest, WINDOW_MATCH_TOLERANCE_MS};

const DAY_MS: i64 = 86_400_000;

/// A weekly limit window as the scheduler needs it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WeekBounds {
    pub starts_at: Timestamp,
    pub resets_at: Timestamp,
}

/// The newest weekly window that has reset by `now`, and the reset of the one still open.
pub fn week_bounds(
    store: &Store,
    ctx: &QueryContext<'_>,
) -> Result<(Option<WeekBounds>, Option<Timestamp>)> {
    store.read(|c| {
        let closed = c
            .prepare_cached(
                "SELECT starts_at, resets_at FROM limit_windows
                 WHERE account_id = ?1 AND limit_kind = 'weekly_all' AND scope IS NULL
                   AND resets_at <= ?2
                 ORDER BY resets_at DESC LIMIT 1",
            )?
            .query_row(params![ctx.account.0, ctx.now.as_millis()], |r| {
                Ok(WeekBounds {
                    starts_at: Timestamp::from_millis(r.get(0)?),
                    resets_at: Timestamp::from_millis(r.get(1)?),
                })
            })
            .optional()?;
        let open = c
            .prepare_cached(
                "SELECT resets_at FROM limit_windows
                 WHERE account_id = ?1 AND limit_kind = 'weekly_all' AND scope IS NULL
                   AND resets_at > ?2
                 ORDER BY resets_at LIMIT 1",
            )?
            .query_row(params![ctx.account.0, ctx.now.as_millis()], |r| {
                r.get::<_, i64>(0)
            })
            .optional()?
            .map(Timestamp::from_millis);
        Ok((closed, open))
    })
}

/// 5-hour windows that reset inside the week.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct FiveHourHits {
    pub windows: u32,
    /// Measured windows that reached 100 %; estimated ones are never counted.
    pub hit: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct WeeklyDigest {
    pub window: WindowRow,
    /// First measured reading at 100 %.
    pub hit_at: Option<Timestamp>,
    pub scoped: Vec<ScopedPeak>,
    /// `None` when the account had no 5-hour window that week (ADR-041).
    pub five_hour: Option<FiveHourHits>,
    /// The project with the largest share; sessions without a project are skipped.
    pub top_project: Option<CycleProject>,
    /// The window before, for the comparison line.
    pub previous: Option<WindowRow>,
}

impl WeeklyDigest {
    /// Nothing happened that week: no usage and no reading above zero.
    pub fn is_empty(&self) -> bool {
        self.window.cost.0 == 0 && self.window.peak_percent.is_none_or(|p| p <= 0.0)
    }

    /// Stored attribution exists, so the project line can be trusted.
    pub fn attributed(&self) -> bool {
        self.window.basis.is_some()
    }
}

/// The summary of the weekly window that reset at `resets_at`; `None` when it is not stored.
pub fn weekly_digest(
    store: &Store,
    ctx: &QueryContext<'_>,
    week: WeekBounds,
) -> Result<Option<WeeklyDigest>> {
    // This window and the one before; the open one starts at `resets_at` and is left out.
    let range = TimeRange::new(
        week.starts_at.saturating_sub_millis(7 * DAY_MS),
        week.resets_at,
    );
    let rows = list_weeks(store, ctx, range)?.items;
    let Some(i) = rows.iter().position(|r| {
        (r.window.resets_at.as_millis() - week.resets_at.as_millis()).abs()
            <= WINDOW_MATCH_TOLERANCE_MS
    }) else {
        return Ok(None);
    };
    Ok(Some(digest_of(store, ctx, &rows[i], rows.get(i + 1))?))
}

/// A weekly window's summary from its cycle row and the row before it.
fn digest_of(
    store: &Store,
    ctx: &QueryContext<'_>,
    row: &CycleRow,
    before: Option<&CycleRow>,
) -> Result<WeeklyDigest> {
    let (starts_at, resets_at) = (row.window.starts_at, row.window.resets_at);
    let five_hour = store.read(|c| {
        let (windows, hit): (u32, u32) = c
            .prepare_cached(
                "SELECT COUNT(*), COALESCE(SUM(hit_limit = 1 AND estimated = 0), 0)
                 FROM limit_windows
                 WHERE account_id = ?1 AND limit_kind = ?2
                   AND resets_at > ?3 AND resets_at <= ?4",
            )?
            .query_row(
                params![
                    ctx.account.0,
                    LimitKind::Session.as_str(),
                    starts_at.as_millis(),
                    resets_at.as_millis()
                ],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )?;
        Ok((windows > 0).then_some(FiveHourHits { windows, hit }))
    })?;
    let top_project = row.projects.iter().find(|p| p.project.is_some()).cloned();
    Ok(WeeklyDigest {
        window: row.window.clone(),
        hit_at: row.hit_at,
        scoped: row.scoped.clone(),
        five_hour,
        top_project,
        previous: before.map(|r| r.window.clone()),
    })
}

/// Version of the stored [`WeeklySummary`] fields.
pub const SUMMARY_VERSION: i64 = 1;
const WEEKLY: &str = "weekly";

/// The weekly window before a summary's, for the comparison line.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Type)]
pub struct PreviousWeek {
    pub window_id: i64,
    pub peak_percent: Option<f64>,
    pub estimated: bool,
    pub cost: MicroUsd,
}

/// A weekly summary as it is shown and stored: the notification's content and the drawer's.
/// Stored as JSON; a field added later needs `#[serde(default)]` so older rows still read.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct WeeklySummary {
    pub window_id: i64,
    pub starts_at: Timestamp,
    pub resets_at: Timestamp,
    /// When it was made.
    pub generated_at: Timestamp,
    /// Computed from the archive when asked for, not stored when the week closed. Never
    /// stored itself.
    #[serde(default)]
    pub recomputed: bool,
    /// Measured peak, or the `≈` estimate of an estimated week.
    pub peak_percent: Option<f64>,
    pub estimated: bool,
    /// `None` for an estimated week.
    pub hit_limit: Option<bool>,
    /// First measured reading at 100 %.
    pub hit_at: Option<Timestamp>,
    pub cost: MicroUsd,
    #[serde(default)]
    pub scoped: Vec<ScopedPeak>,
    /// `None` when the account had no 5-hour window that week (ADR-041).
    #[serde(default)]
    pub five_hour: Option<FiveHourHits>,
    /// The project with the largest share; sessions without a project are skipped.
    #[serde(default)]
    pub top_project: Option<CycleProject>,
    #[serde(default)]
    pub previous: Option<PreviousWeek>,
    /// The attribution behind the project line; `None` before the window was attributed.
    #[serde(default)]
    pub basis: Option<Basis>,
    /// [`Self::delta`], filled when read so the UI shows it without computing it (Step 18g-b).
    /// Never stored: it follows from the fields above.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub change: Option<WeekDelta>,
}

impl WeeklySummary {
    pub fn from_digest(d: &WeeklyDigest, generated_at: Timestamp) -> Self {
        let w = &d.window;
        let mut s = Self {
            window_id: w.id,
            starts_at: w.starts_at,
            resets_at: w.resets_at,
            generated_at,
            recomputed: false,
            peak_percent: w.peak_percent,
            estimated: w.estimated,
            hit_limit: w.hit_limit,
            hit_at: d.hit_at,
            cost: w.cost,
            scoped: d.scoped.clone(),
            five_hour: d.five_hour,
            top_project: d.top_project.clone(),
            previous: d.previous.as_ref().map(|p| PreviousWeek {
                window_id: p.id,
                peak_percent: p.peak_percent,
                estimated: p.estimated,
                cost: p.cost,
            }),
            basis: w.basis,
            change: None,
        };
        s.change = s.delta();
        s
    }

    /// Nothing happened that week: no usage and no reading above zero.
    pub fn is_empty(&self) -> bool {
        self.cost.0 == 0 && self.peak_percent.is_none_or(|p| p <= 0.0)
    }

    /// Against the week before, as the weekly cycles compute it.
    pub fn delta(&self) -> Option<WeekDelta> {
        let p = self.previous?;
        WeekDelta::between(
            self.peak_percent,
            self.cost,
            self.estimated,
            p.peak_percent,
            p.cost,
            p.estimated,
        )
    }

    fn to_row(&self) -> Option<StoredDigest> {
        let mut kept = self.clone();
        kept.recomputed = false;
        kept.change = None;
        let fields = serde_json::to_string(&kept).ok()?;
        Some(StoredDigest {
            window_id: self.window_id,
            starts_at: self.starts_at,
            ends_at: self.resets_at,
            generated_at: self.generated_at,
            version: SUMMARY_VERSION,
            fields,
        })
    }

    /// `None` for a row this build cannot read (a newer version, damaged JSON): the week is
    /// then computed again and marked `recomputed`.
    fn from_row(row: &StoredDigest) -> Option<Self> {
        if row.version > SUMMARY_VERSION {
            return None;
        }
        match serde_json::from_str::<Self>(&row.fields) {
            Ok(mut s) => {
                s.recomputed = false;
                s.change = s.delta();
                Some(s)
            }
            Err(error) => {
                tracing::warn!(%error, window = row.window_id, "stored summary not readable");
                None
            }
        }
    }
}

/// Stores a weekly summary unless its window has one; returns whether it did.
pub fn store_weekly_summary(
    store: &Store,
    ctx: &QueryContext<'_>,
    summary: &WeeklySummary,
) -> Result<bool> {
    let Some(row) = summary.to_row() else {
        return Ok(false);
    };
    store.writer().insert_digest(ctx.account, WEEKLY, row)
}

/// The stored summary of a weekly window, if it is readable.
pub fn stored_weekly_summary(store: &Store, window_id: i64) -> Result<Option<WeeklySummary>> {
    Ok(store
        .digest(window_id, WEEKLY)?
        .as_ref()
        .and_then(WeeklySummary::from_row))
}

/// The summaries of the closed weekly windows overlapping `range`, newest first: stored ones
/// as they were made, the others computed now and marked `recomputed`.
pub fn list_digests(
    store: &Store,
    ctx: &QueryContext<'_>,
    range: TimeRange,
) -> Result<Vec<WeeklySummary>> {
    let to = range.to.min(ctx.now);
    // A week earlier too: the oldest summary's comparison needs the window before it.
    let rows = list_weeks(
        store,
        ctx,
        TimeRange::new(range.from.saturating_sub_millis(7 * DAY_MS), to),
    )?
    .items;
    let stored = store.digests_ending_between(
        ctx.account,
        WEEKLY,
        range.from.saturating_sub_millis(WINDOW_MATCH_TOLERANCE_MS),
        ctx.now,
    )?;
    let mut out = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let w = &row.window;
        if w.open || w.resets_at > ctx.now || w.resets_at <= range.from || w.starts_at >= to {
            continue;
        }
        let kept = stored
            .iter()
            .find(|d| d.window_id == w.id)
            .and_then(WeeklySummary::from_row);
        out.push(match kept {
            Some(s) => s,
            None => recomputed(store, ctx, row, rows.get(i + 1))?,
        });
    }
    Ok(out)
}

fn recomputed(
    store: &Store,
    ctx: &QueryContext<'_>,
    row: &CycleRow,
    before: Option<&CycleRow>,
) -> Result<WeeklySummary> {
    let d = digest_of(store, ctx, row, before)?;
    let mut s = WeeklySummary::from_digest(&d, ctx.now);
    s.recomputed = true;
    Ok(s)
}

/// The summary of one closed weekly window; `None` for an open or unknown one.
pub fn get_digest(
    store: &Store,
    ctx: &QueryContext<'_>,
    window_id: i64,
) -> Result<Option<WeeklySummary>> {
    if let Some(s) = stored_weekly_summary(store, window_id)? {
        return Ok(Some(s));
    }
    let bounds = store.read(|c| {
        Ok(c.prepare_cached(
            "SELECT starts_at, resets_at FROM limit_windows
             WHERE id = ?1 AND account_id = ?2 AND limit_kind = 'weekly_all' AND scope IS NULL
               AND resets_at <= ?3",
        )?
        .query_row(
            params![window_id, ctx.account.0, ctx.now.as_millis()],
            |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)),
        )
        .optional()?)
    })?;
    let Some((starts_at, resets_at)) = bounds else {
        return Ok(None);
    };
    let range = TimeRange::new(
        Timestamp::from_millis(starts_at - 7 * DAY_MS),
        Timestamp::from_millis(resets_at),
    );
    let rows = list_weeks(store, ctx, range)?.items;
    let Some(i) = rows.iter().position(|r| r.window.id == window_id) else {
        return Ok(None);
    };
    Ok(Some(recomputed(store, ctx, &rows[i], rows.get(i + 1))?))
}

/// The summary of the newest weekly window that has reset (the windows page's card).
pub fn latest_digest(store: &Store, ctx: &QueryContext<'_>) -> Result<Option<WeeklySummary>> {
    let Some(week) = week_bounds(store, ctx)?.0 else {
        return Ok(None);
    };
    Ok(
        list_digests(store, ctx, TimeRange::new(week.starts_at, week.resets_at))?
            .into_iter()
            .next(),
    )
}

#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct DailyDigest {
    pub from: Timestamp,
    pub to: Timestamp,
    pub cost: MicroUsd,
    /// `≈` points of the weekly limit, from the weekly calibration; `None` without a usable
    /// one.
    pub percent: Option<f64>,
    pub basis: Basis,
    /// Session trees with usage that day.
    pub sessions: u32,
    pub top_project: Option<ProjectRef>,
}

impl DailyDigest {
    pub fn is_empty(&self) -> bool {
        self.cost.0 == 0 && self.sessions == 0
    }
}

/// The summary of `[range.from, range.to)`, normally one local day.
pub fn daily_digest(
    store: &Store,
    ctx: &QueryContext<'_>,
    range: TimeRange,
) -> Result<DailyDigest> {
    let cal = ctx
        .calibrations
        .iter()
        .find(|c| c.kind == LimitKind::WeeklyAll && c.scope.is_none())
        .filter(|c| c.level() != Confidence::Low);
    let weight = cal
        .map(|c| super::series::percent_weight(store, c))
        .transpose()?
        .unwrap_or_else(|| "0".to_owned());
    let sql = format!(
        "SELECT COALESCE(SUM(u.cost_micro_usd), 0),
                COALESCE(SUM(u.cost_micro_usd * ({weight})), 0.0),
                COUNT(DISTINCT COALESCE(s.root_id, s.id))
         FROM usage_5m u JOIN sessions s ON s.id = u.session_id
         WHERE u.account_id = ?1 AND u.bucket_ts >= ?2 AND u.bucket_ts < ?3"
    );
    let args = params![ctx.account.0, range.from.as_millis(), range.to.as_millis()];
    let (cost, percent, sessions, top) = store.read(|c| {
        let (cost, percent, sessions): (i64, f64, u32) = c
            .prepare_cached(&sql)?
            .query_row(args, |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
        // A session's project is its root's.
        let top = c
            .prepare_cached(
                "SELECT p.id, p.display_name
                 FROM usage_5m u
                 JOIN sessions s ON s.id = u.session_id
                 JOIN sessions r ON r.id = COALESCE(s.root_id, s.id)
                 JOIN projects p ON p.id = r.project_id
                 WHERE u.account_id = ?1 AND u.bucket_ts >= ?2 AND u.bucket_ts < ?3
                 GROUP BY p.id ORDER BY SUM(u.cost_micro_usd) DESC, p.id LIMIT 1",
            )?
            .query_row(args, |r| {
                Ok(ProjectRef {
                    id: ProjectId(r.get(0)?),
                    name: r.get(1)?,
                })
            })
            .optional()?;
        Ok((cost, percent, sessions, top))
    })?;
    let basis = match cal {
        Some(c) => Basis::new(Method::Estimated, Some(c.confidence), false),
        None => Basis::new(Method::CostOnly, None, false),
    };
    Ok(DailyDigest {
        from: range.from,
        to: range.to,
        cost: MicroUsd(cost),
        percent: cal.map(|_| percent),
        basis,
        sessions,
        top_project: top,
    })
}
