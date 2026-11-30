//! A project's activity over the page's range (Step 18l, ADR-083): cost and tokens per local
//! day (or week, past [`DAILY_MAX_DAYS`]) stacked by model family, and the same range broken
//! down by git branch. Both come apart from [`super::get_project`] so its header never waits
//! for them.

use std::collections::BTreeMap;

use rusqlite::params;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::sessions::no_branch_sql;
use super::zone::{offset_sql, spans, to_utc};
use super::{QueryContext, Result, TimeRange};
use crate::domain::{MicroUsd, ModelFamily, ProjectId, Timestamp};
use crate::store::Store;

const DAY_MS: i64 = 86_400_000;
/// Longest span drawn as daily bars; a longer one is drawn per week.
pub const DAILY_MAX_DAYS: i64 = 92;
/// Named branches a branch table lists; the rest are summed into one row.
pub const TOP_BRANCHES: usize = 8;

/// What one activity bar covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum ActivityStep {
    Day,
    /// A local week starting on Monday.
    Week,
}

/// One family's part of a bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
pub struct ActivityStack {
    pub family: ModelFamily,
    pub cost: MicroUsd,
    pub tokens: i64,
}

/// One local day or week, clipped to the range: `[from, to)` is also what a click filters the
/// session list to (`SessionFilter.span`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct ActivityBar {
    pub from: Timestamp,
    pub to: Timestamp,
    /// Families with usage, most expensive first; empty for a day without usage.
    pub stacks: Vec<ActivityStack>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct ProjectActivity {
    pub step: ActivityStep,
    /// Every day (or week) of the range, oldest first. An open range starts at the project's
    /// first usage.
    pub bars: Vec<ActivityBar>,
    pub generated_at: Timestamp,
}

/// A project's activity bars over `range` (all time when `None`).
pub fn project_activity(
    store: &Store,
    ctx: &QueryContext<'_>,
    id: ProjectId,
    range: Option<TimeRange>,
) -> Result<ProjectActivity> {
    let (from, to) = super::bounds(range);
    let empty = |step| ProjectActivity {
        step,
        bars: Vec::new(),
        generated_at: ctx.now,
    };
    // The project's first and last bucket in the range bound the zone probe and the bars.
    let b = super::TREE_BUCKET;
    let edges: (Option<i64>, Option<i64>) = store.read(|c| {
        Ok(c.prepare_cached(&format!(
            "SELECT MIN({b}), MAX({b}) FROM usage_5m u
             WHERE u.account_id = ?1 AND {b} >= ?3 AND {b} < ?4 AND u.session_id IN ({})",
            super::project_sessions(2)
        ))?
        .query_row(params![ctx.account.0, id.0, from, to], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })?)
    })?;
    // An open start begins at the first usage; a set one is the range's own start, so the
    // bars line up with the page's range. The end runs to the clock, or to later usage.
    let start = match (range, edges.0) {
        (None, Some(first)) => first,
        (None, None) => return Ok(empty(ActivityStep::Day)),
        // The account's first usage keeps a range from 1970 from probing the zone for decades.
        (Some(_), _) => match store.earliest_bucket(ctx.account)? {
            Some(e) => from.max(e.as_millis()),
            None => return Ok(empty(ActivityStep::Day)),
        },
    };
    let end = to
        .min(ctx.now.as_millis())
        .max(edges.1.map_or(i64::MIN, |l| l + crate::domain::BUCKET_MS))
        .min(to);
    if start >= end {
        return Ok(empty(ActivityStep::Day));
    }
    let step = if end - start > DAILY_MAX_DAYS * DAY_MS {
        ActivityStep::Week
    } else {
        ActivityStep::Day
    };
    let zone_spans: Vec<(i64, i64)> = spans(ctx.zone, start, end)
        .into_iter()
        .map(|(_, e, o)| (e, o))
        .collect();
    let Some(offset) = offset_sql(&zone_spans, "u.bucket_ts") else {
        return Ok(empty(step));
    };
    // Local day number per bucket, then per family; the sums are the header's.
    let sql = format!(
        "SELECT ({b} + {offset}) / {DAY_MS} AS d, m.family, SUM(u.cost_micro_usd),
                SUM(u.input + u.output + u.cache_read + u.cache_w5m + u.cache_w1h)
         FROM usage_5m u JOIN models m ON m.id = u.model_id
         WHERE u.account_id = ?1 AND {b} >= ?3 AND {b} < ?4 AND u.session_id IN ({})
         GROUP BY d, m.family",
        super::project_sessions(2)
    );
    let rows: Vec<(i64, String, i64, i64)> = store.read(|c| {
        Ok(c.prepare_cached(&sql)?
            .query_map(params![ctx.account.0, id.0, from, to], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
            })?
            .collect::<rusqlite::Result<_>>()?)
    })?;
    let bars = bars_of(ctx, step, rows, (start, end), (from, to));
    Ok(ProjectActivity {
        step,
        bars,
        generated_at: ctx.now,
    })
}

/// One bar per local day (or week) from `span`'s first to its last, widened to any day in
/// `rows`; each bar clipped to `range`.
fn bars_of(
    ctx: &QueryContext<'_>,
    step: ActivityStep,
    rows: Vec<(i64, String, i64, i64)>,
    (start, end): (i64, i64),
    (from, to): (i64, i64),
) -> Vec<ActivityBar> {
    let local_day =
        |utc: i64| (utc + ctx.zone.offset_ms(Timestamp::from_millis(utc))).div_euclid(DAY_MS);
    let key = |day: i64| match step {
        ActivityStep::Day => day,
        // 1970-01-01 was a Thursday: Monday-zero weekday is `(day + 3) % 7`.
        ActivityStep::Week => day - (day + 3).rem_euclid(7),
    };
    let mut sums: BTreeMap<i64, BTreeMap<ModelFamily, (i64, i64)>> = BTreeMap::new();
    for (day, family, cost, tokens) in rows {
        let family = family.parse().unwrap_or(ModelFamily::Unknown);
        let e = sums.entry(key(day)).or_default().entry(family).or_default();
        e.0 += cost;
        e.1 += tokens;
    }
    let first = key(local_day(start));
    let last = key(local_day(end - 1));
    let lo = sums.keys().next().copied().map_or(first, |k| k.min(first));
    let hi = sums
        .keys()
        .next_back()
        .copied()
        .map_or(last, |k| k.max(last));
    let width = match step {
        ActivityStep::Day => 1,
        ActivityStep::Week => 7,
    };
    let mut bars = Vec::new();
    let mut k = lo;
    while k <= hi {
        let bar_from = to_utc(ctx.zone, k * DAY_MS).as_millis().max(from);
        let bar_to = to_utc(ctx.zone, (k + width) * DAY_MS).as_millis().min(to);
        let mut stacks: Vec<ActivityStack> = sums
            .remove(&k)
            .unwrap_or_default()
            .into_iter()
            .map(|(family, (cost, tokens))| ActivityStack {
                family,
                cost: MicroUsd(cost),
                tokens,
            })
            .collect();
        stacks.sort_by(|a, b| b.cost.cmp(&a.cost).then(a.family.cmp(&b.family)));
        bars.push(ActivityBar {
            from: Timestamp::from_millis(bar_from),
            to: Timestamp::from_millis(bar_to),
            stacks,
        });
        k += width;
    }
    bars
}

/// One row of a branch table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct BranchRow {
    /// `None` for the "no branch" row: none recorded, or `HEAD` (ADR-083).
    pub branch: Option<String>,
    pub sessions: u32,
    pub cost: MicroUsd,
    pub tokens: i64,
    /// Start of the last five-minute bucket with usage in the range.
    pub last_active: Option<Timestamp>,
}

/// The branches past [`TOP_BRANCHES`], summed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct OtherBranches {
    pub branches: u32,
    pub sessions: u32,
    pub cost: MicroUsd,
    pub tokens: i64,
}

/// A project's session trees in the range by their main session's last seen branch. The
/// rows, `other` and `no_branch` add up to the project's header.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct ProjectBranches {
    /// The most expensive named branches, at most [`TOP_BRANCHES`].
    pub rows: Vec<BranchRow>,
    pub other: Option<OtherBranches>,
    pub no_branch: Option<BranchRow>,
    pub generated_at: Timestamp,
}

/// A project's branch table over `range` (all time when `None`).
pub fn project_branches(
    store: &Store,
    ctx: &QueryContext<'_>,
    id: ProjectId,
    range: Option<TimeRange>,
) -> Result<ProjectBranches> {
    let (from, to) = super::bounds(range);
    let b = super::TREE_BUCKET;
    // Per session in key order, then per tree as the project header counts it.
    let sql = format!(
        "WITH ps AS MATERIALIZED (
           SELECT u.session_id AS sid, SUM(u.cost_micro_usd) AS cost,
                  SUM(u.input + u.output + u.cache_read + u.cache_w5m + u.cache_w1h) AS tokens,
                  MAX(u.bucket_ts) AS last
           FROM usage_5m u
           WHERE u.account_id = ?1 AND {b} >= ?3 AND {b} < ?4 AND u.session_id IN ({only})
           GROUP BY u.session_id),
         t AS (
           SELECT COALESCE(s.root_id, s.id) AS root, SUM(ps.cost) AS cost,
                  SUM(ps.tokens) AS tokens, MAX(ps.last) AS last
           FROM ps JOIN sessions s ON s.id = ps.sid GROUP BY root)
         SELECT CASE WHEN {none} THEN NULL ELSE r.git_branch END AS branch,
                COUNT(*), SUM(t.cost), SUM(t.tokens), MAX(t.last)
         FROM t JOIN sessions r ON r.id = t.root
         GROUP BY branch ORDER BY 3 DESC, branch",
        only = super::project_sessions(2),
        none = no_branch_sql("r.git_branch"),
    );
    let all: Vec<BranchRow> = store.read(|c| {
        Ok(c.prepare_cached(&sql)?
            .query_map(params![ctx.account.0, id.0, from, to], |r| {
                Ok(BranchRow {
                    branch: r.get(0)?,
                    sessions: u32::try_from(r.get::<_, i64>(1)?).unwrap_or(u32::MAX),
                    cost: MicroUsd(r.get(2)?),
                    tokens: r.get(3)?,
                    last_active: r.get(4)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?)
    })?;
    let (no_branch, named): (Vec<_>, Vec<_>) = all.into_iter().partition(|r| r.branch.is_none());
    let mut rows = named;
    let rest = rows.split_off(rows.len().min(TOP_BRANCHES));
    let other = (!rest.is_empty()).then(|| OtherBranches {
        branches: u32::try_from(rest.len()).unwrap_or(u32::MAX),
        sessions: rest.iter().map(|r| r.sessions).sum(),
        cost: MicroUsd(rest.iter().map(|r| r.cost.0).sum()),
        tokens: rest.iter().map(|r| r.tokens).sum(),
    });
    Ok(ProjectBranches {
        rows,
        other,
        no_branch: no_branch.into_iter().next(),
        generated_at: ctx.now,
    })
}
