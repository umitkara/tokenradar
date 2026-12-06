//! Projects: the list with a weekly cost sparkline, the same rows as a folder tree, and one
//! project's weekly trend, model mix and most expensive sessions. A subagent has no project of
//! its own: its usage counts for its main session's project.
//!
//! Temporary folders (Step 16b) are left out when the filter asks: the caller passes the
//! config's patterns as `LIKE` patterns ([`super::temp_like_patterns`]), matched against
//! `path_norm`.

use std::collections::{HashMap, HashSet};

use rusqlite::{OptionalExtension, params, params_from_iter, types::Value};
use serde::{Deserialize, Serialize};
use specta::Type;

use super::{
    Cursor, QueryContext, Result, SessionFilter, SessionRow, SessionSort, SortDir, TimeRange,
    TokenSums, WEEK_MS, page_size,
};

const DAY_MS: i64 = 86_400_000;
use crate::domain::{MicroUsd, ProjectId, Timestamp};
use crate::store::Store;

/// Weeks in a project sparkline and in the detail's trend.
pub const TREND_WEEKS: usize = 8;
const TREND_WEEKS_I64: i64 = 8;
/// Most expensive sessions in a project's detail.
const TOP_SESSIONS: u32 = 5;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, Type)]
pub struct ProjectFilter {
    /// Cost and impact count this range; projects without usage in it are left out.
    pub range: Option<TimeRange>,
    /// Matches the name and parts of the path.
    pub search: Option<String>,
    /// Leave out projects in temporary folders (the `temp` patterns of the call).
    #[serde(default)]
    pub hide_temp: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum ProjectSort {
    #[default]
    LastActive,
    Cost,
    Impact,
    Sessions,
}

/// A project list's sort key and direction (Step 18h). A bare [`ProjectSort`] sorts descending.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ProjectOrder {
    pub by: ProjectSort,
    pub dir: SortDir,
}

impl From<ProjectSort> for ProjectOrder {
    fn from(by: ProjectSort) -> Self {
        Self {
            by,
            dir: SortDir::Desc,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct ProjectRow {
    pub id: ProjectId,
    pub name: String,
    /// The path as recorded (schema v5), otherwise the normalized one; `unresolved:<dir>` when
    /// the cwd is unknown.
    pub path: String,
    /// Main sessions with usage in the range.
    pub sessions: u32,
    pub last_active: Option<Timestamp>,
    pub cost: MicroUsd,
    /// Tokens in the range (Step 18h): only in the detail and the export. The list shows none,
    /// and summing them costs a quarter of its query.
    pub tokens: Option<TokenSums>,
    /// Local days with usage in the range (Step 18k): only in the detail and the export, like
    /// `tokens`.
    pub active_days: Option<u32>,
    /// `≈` points per weekly window: the project's share of the weekly windows the range
    /// touches, summed over its sessions and divided by the number of those windows.
    pub weekly_percent: Option<f64>,
    /// Cost per 7 days over the last [`TREND_WEEKS`] weeks, oldest first.
    pub trend: Vec<MicroUsd>,
    /// One of its sessions is running (Step 18h).
    pub live: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct ProjectPage {
    pub items: Vec<ProjectRow>,
    pub next: Option<String>,
    /// When the query ran (the core's clock): the page's "updated" time (Step 18f).
    pub generated_at: Timestamp,
}

/// Totals of every project a filter lists, not just the pages loaded (Step 18h). Read with the
/// list's own conditions, so the two cannot disagree.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Type)]
pub struct ProjectTotals {
    pub projects: u32,
    /// Main sessions with usage in the range, over all listed projects.
    pub sessions: u32,
    pub cost: MicroUsd,
    pub tokens: TokenSums,
    /// When the filter hides temporary folders: how many projects with usage in the range it
    /// hides. Read here rather than with a page, so every page and the tree agree.
    pub hidden: Option<u32>,
    pub generated_at: Timestamp,
}

/// A folder or project of [`ProjectTree`]. A folder with one child and no project of its own
/// is merged with that child (`D:\Projects\Tools`), so every level branches.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct ProjectNode {
    /// 0 at the top.
    pub depth: u32,
    /// What this node adds to its parent's path (`Tools\aktif`, or the project's name).
    pub label: String,
    /// The full path up to here.
    pub path: String,
    /// The project at exactly this path, with its own totals.
    pub project: Option<ProjectRow>,
    /// Totals of this node and everything under it.
    pub projects: u32,
    pub sessions: u32,
    pub last_active: Option<Timestamp>,
    pub cost: MicroUsd,
    /// The sum of the projects' weekly averages (one divisor for all, so it adds up).
    pub weekly_percent: Option<f64>,
    pub trend: Vec<MicroUsd>,
    /// Nodes directly under this one; they follow it in [`ProjectTree::nodes`].
    pub children: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct ProjectTree {
    /// Depth first, each level in the requested order.
    pub nodes: Vec<ProjectNode>,
    /// When the query ran (the core's clock): the page's "updated" time (Step 18f).
    pub generated_at: Timestamp,
}

/// One weekly window of a project.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct ProjectWeek {
    pub window_id: i64,
    pub starts_at: Timestamp,
    pub resets_at: Timestamp,
    pub estimated: bool,
    pub percent: Option<f64>,
    pub cost: MicroUsd,
}

#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct ProjectDetail {
    /// Totals in the requested range (zero when it has no usage there).
    pub project: ProjectRow,
    /// The last [`TREND_WEEKS`] weekly windows, oldest first, whatever the range.
    pub weeks: Vec<ProjectWeek>,
    /// Cost and tokens per model in the range.
    pub models: Vec<super::ModelSlice>,
    /// The most expensive session trees in the range.
    pub top_sessions: Vec<SessionRow>,
    /// Start of the project's first session, all time (Step 18k).
    pub first_seen: Option<Timestamp>,
    /// Cost in the range per session; `None` without sessions there (Step 18k).
    pub per_session: Option<MicroUsd>,
    /// When the query ran (the core's clock): the page's "updated" time (Step 18f).
    pub generated_at: Timestamp,
}

/// A project the sessions list's picker offers (Step 18h).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct ProjectChoice {
    pub id: ProjectId,
    pub name: String,
    /// As in [`ProjectRow::path`].
    pub path: String,
}

fn sort_expr(order: ProjectOrder) -> String {
    match order.by {
        ProjectSort::LastActive => "COALESCE(last, 0)".to_owned(),
        ProjectSort::Cost => "cost".to_owned(),
        ProjectSort::Impact => format!("COALESCE(weekly, {})", order.dir.missing()),
        ProjectSort::Sessions => "sessions".to_owned(),
    }
}

/// Project rows over `[?2, ?3)`; `b` is [`super::bucket_col`] of that range. `only`: the
/// parameter holding the one project to read, which then reads just its sessions' keys.
/// `tokens`: sum the four token kinds too (otherwise those columns are NULL).
/// Columns: id, name, path, sessions, last, cost, weekly, input, output, cr, cw.
fn rows_sql(b: &str, only: Option<usize>, tokens: bool) -> String {
    let only = only.map_or_else(String::new, |i| {
        format!("AND u.session_id IN ({})", super::project_sessions(i))
    });
    let (ps_tokens, u_tokens, out_tokens) = if tokens {
        (
            ",
             SUM(u.input) AS input, SUM(u.output) AS output, SUM(u.cache_read) AS cr,
             SUM(u.cache_w5m + u.cache_w1h) AS cw",
            ",
             SUM(ps.input) AS input, SUM(ps.output) AS output, SUM(ps.cr) AS cr,
             SUM(ps.cw) AS cw",
            "SUM(u.input) AS input, SUM(u.output) AS output, SUM(u.cr) AS cr, SUM(u.cw) AS cw",
        )
    } else {
        (
            "",
            "",
            "NULL AS input, NULL AS output, NULL AS cr, NULL AS cw",
        )
    };
    // Per session in key order first: joining `sessions` twice for every bucket row costs
    // more than the aggregation.
    format!(
        "
    WITH ps AS MATERIALIZED (
      SELECT u.session_id AS sid, SUM(u.cost_micro_usd) AS cost,
             MAX(u.bucket_ts) AS last{ps_tokens}
      FROM usage_5m u
      WHERE u.account_id = ?1 AND {b} >= ?2 AND {b} < ?3 {only}
      GROUP BY u.session_id),
    u AS MATERIALIZED (
      SELECT t.project_id AS pid, t.id AS root, SUM(ps.cost) AS cost,
             MAX(ps.last) AS last{u_tokens}
      FROM ps JOIN sessions s ON s.id = ps.sid
      JOIN sessions t ON t.id = COALESCE(s.root_id, s.id)
      WHERE t.project_id IS NOT NULL
      GROUP BY pid, root),
    -- Per weekly window on average: the share summed over the range, divided by the
    -- weekly windows the range touches. One divisor for every row, so folder totals stay
    -- sums and the order is that of the sums; a long range no longer adds up past 100 %.
    weeks AS (
      SELECT COUNT(*) AS n FROM limit_windows w
      WHERE w.account_id = ?1 AND w.limit_kind = 'weekly_all' AND w.scope IS NULL
        AND w.resets_at > ?2 AND w.starts_at < ?3),
    i AS (
      SELECT s.project_id AS pid, SUM(a.est_percent) / NULLIF((SELECT n FROM weeks), 0) AS weekly
      FROM attributions a JOIN limit_windows w ON w.id = a.window_id
      JOIN sessions s ON s.id = a.root_session_id
      WHERE w.account_id = ?1 AND w.limit_kind = 'weekly_all' AND w.scope IS NULL
        AND w.resets_at > ?2 AND w.starts_at < ?3
      GROUP BY s.project_id)
    SELECT p.id AS id, p.display_name, COALESCE(p.display_path, p.path_norm),
           COUNT(DISTINCT u.root) AS sessions,
           MAX(u.last) AS last, SUM(u.cost) AS cost, i.weekly AS weekly,
           {out_tokens}
    FROM u JOIN projects p ON p.id = u.pid LEFT JOIN i ON i.pid = p.id"
    )
}

/// The `WHERE` of the project rows for `filter`, its parameters appended to `args`. `hidden`:
/// the projects the temp patterns leave out instead of those they keep.
fn conditions(
    filter: &ProjectFilter,
    temp: &[String],
    hidden: bool,
    args: &mut Vec<Value>,
) -> String {
    let mut conds = Vec::new();
    if let Some(q) = filter
        .search
        .as_deref()
        .map(str::trim)
        .filter(|q| !q.is_empty())
    {
        args.push(super::like_pattern(q).into());
        let i = args.len();
        conds.push(format!(
            "(p.display_name LIKE ?{i} ESCAPE '\\' OR p.path_norm LIKE ?{i} ESCAPE '\\')"
        ));
    }
    if filter.hide_temp {
        let first = args.len() + 1;
        args.extend(temp.iter().map(|t| Value::from(t.clone())));
        match super::temp::like_any("p.path_norm", first, temp.len()) {
            Some(any) if hidden => conds.push(any),
            Some(any) => conds.push(format!("NOT {any}")),
            // No pattern hides nothing.
            None if hidden => conds.push("0".to_owned()),
            None => {}
        }
    }
    if conds.is_empty() {
        String::new()
    } else {
        format!("WHERE {}", conds.join(" AND "))
    }
}

fn base_args(ctx: &QueryContext<'_>, from: i64, to: i64) -> Vec<Value> {
    vec![ctx.account.0.into(), from.into(), to.into()]
}

/// How many projects with usage in the range the temp patterns hide; `None` when the filter
/// hides none.
fn count_hidden(
    store: &Store,
    ctx: &QueryContext<'_>,
    filter: &ProjectFilter,
    temp: &[String],
) -> Result<Option<u32>> {
    if !filter.hide_temp {
        return Ok(None);
    }
    let (from, to) = super::bounds(filter.range);
    let mut args = base_args(ctx, from, to);
    // Always a `WHERE`: with `hidden`, the temp condition is never left out.
    let cond = conditions(filter, temp, true, &mut args);
    // Only "has usage in the range" matters here, so each matching project is one keyed
    // probe per session instead of the list's whole aggregation.
    let sql = format!(
        "SELECT COUNT(*) FROM projects p {cond}
           AND EXISTS (SELECT 1 FROM usage_5m u
             WHERE u.account_id = ?1 AND {b} >= ?2 AND {b} < ?3
               AND u.session_id IN (
                 SELECT id FROM sessions WHERE project_id = p.id
                 UNION ALL SELECT id FROM sessions
                 WHERE root_id IN (SELECT id FROM sessions WHERE project_id = p.id)))",
        b = super::TREE_BUCKET,
    );
    let n: i64 = store.read(|c| {
        Ok(c.prepare_cached(&sql)?
            .query_row(params_from_iter(args), |r| r.get(0))?)
    })?;
    Ok(Some(u32::try_from(n).unwrap_or(u32::MAX)))
}

/// Projects with usage in the range, one page after `cursor`, in `order` (then id). `temp`:
/// `LIKE` patterns of temporary folders, used when `filter.hide_temp`. `live`: uuids of the
/// running sessions. Rows carry no tokens (see [`ProjectRow::tokens`]).
#[allow(clippy::too_many_arguments)] // the list's inputs; a struct would only rename them
pub fn list_projects(
    store: &Store,
    ctx: &QueryContext<'_>,
    filter: &ProjectFilter,
    order: impl Into<ProjectOrder>,
    cursor: Option<&str>,
    limit: Option<u32>,
    temp: &[String],
    live: &[String],
) -> Result<ProjectPage> {
    page(
        store,
        ctx,
        filter,
        order.into(),
        cursor,
        limit,
        temp,
        live,
        false,
    )
}

/// [`list_projects`] by last activity, with tokens: the export's pages.
pub fn list_projects_for_export(
    store: &Store,
    ctx: &QueryContext<'_>,
    filter: &ProjectFilter,
    cursor: Option<&str>,
    limit: Option<u32>,
    temp: &[String],
) -> Result<ProjectPage> {
    page(
        store,
        ctx,
        filter,
        ProjectSort::LastActive.into(),
        cursor,
        limit,
        temp,
        &[],
        true,
    )
}

#[allow(clippy::too_many_arguments)]
fn page(
    store: &Store,
    ctx: &QueryContext<'_>,
    filter: &ProjectFilter,
    order: ProjectOrder,
    cursor: Option<&str>,
    limit: Option<u32>,
    temp: &[String],
    live: &[String],
    tokens: bool,
) -> Result<ProjectPage> {
    let n = page_size(limit);
    let after = Cursor::decode(cursor).unwrap_or(order.dir.start());
    let (from, to) = super::bounds(filter.range);
    let mut args = base_args(ctx, from, to);
    let cond = conditions(filter, temp, false, &mut args);
    args.push(after.key.into());
    let k = args.len();
    args.push(after.id.into());
    let id = args.len();
    let sql = format!(
        "SELECT * FROM (
           SELECT *, {key} AS k FROM ({rows} {cond} GROUP BY p.id))
         WHERE {after}
         ORDER BY k {dir}, id {dir} LIMIT {limit}",
        key = sort_expr(order),
        after = order.dir.after(k, id),
        dir = order.dir.sql(),
        limit = n + 1,
        rows = rows_sql(super::bucket_col(from, to), None, tokens),
    );
    let (mut items, keys) = store.read(|c| {
        let mut items = Vec::new();
        let mut keys = Vec::new();
        let mut stmt = c.prepare_cached(&sql)?;
        let mut rows = stmt.query(params_from_iter(args))?;
        while let Some(r) = rows.next()? {
            items.push(row_of(r)?);
            keys.push(r.get::<_, f64>(11)?);
        }
        Ok((items, keys))
    })?;
    let more = items.len() > n as usize;
    items.truncate(n as usize);
    let next = more
        .then(|| items.last().zip(keys.get(n as usize - 1)))
        .flatten()
        .map(|(row, key)| {
            Cursor {
                key: *key,
                id: row.id.0,
            }
            .encode()
        });
    fill_trends(store, ctx, &mut items)?;
    fill_live(store, ctx, &mut items, live)?;
    if tokens {
        fill_active_days(store, ctx, &mut items, from, to)?;
    }
    Ok(ProjectPage {
        generated_at: ctx.now,
        items,
        next,
    })
}

/// How many projects the filter lists, with their sessions, cost and tokens in the range, and
/// how many projects the temp patterns hide.
pub fn project_totals(
    store: &Store,
    ctx: &QueryContext<'_>,
    filter: &ProjectFilter,
    temp: &[String],
) -> Result<ProjectTotals> {
    let (from, to) = super::bounds(filter.range);
    let mut args = base_args(ctx, from, to);
    let cond = conditions(filter, temp, false, &mut args);
    let sql = format!(
        "SELECT COUNT(*), COALESCE(SUM(sessions), 0), COALESCE(SUM(cost), 0),
                COALESCE(SUM(input), 0), COALESCE(SUM(output), 0), COALESCE(SUM(cr), 0),
                COALESCE(SUM(cw), 0)
         FROM ({rows} {cond} GROUP BY p.id)",
        rows = rows_sql(super::bucket_col(from, to), None, true),
    );
    let mut totals = store.read(|c| {
        Ok(c.prepare_cached(&sql)?
            .query_row(params_from_iter(args), |r| {
                Ok(ProjectTotals {
                    projects: u32::try_from(r.get::<_, i64>(0)?).unwrap_or(u32::MAX),
                    sessions: u32::try_from(r.get::<_, i64>(1)?).unwrap_or(u32::MAX),
                    cost: MicroUsd(r.get(2)?),
                    tokens: TokenSums {
                        input: r.get(3)?,
                        output: r.get(4)?,
                        cache_read: r.get(5)?,
                        cache_write: r.get(6)?,
                    },
                    hidden: None,
                    generated_at: ctx.now,
                })
            })?)
    })?;
    totals.hidden = count_hidden(store, ctx, filter, temp)?;
    Ok(totals)
}

/// Every project of the list as a folder tree; see [`ProjectNode`].
pub fn project_tree(
    store: &Store,
    ctx: &QueryContext<'_>,
    filter: &ProjectFilter,
    order: impl Into<ProjectOrder>,
    temp: &[String],
    live: &[String],
) -> Result<ProjectTree> {
    let (from, to) = super::bounds(filter.range);
    let mut args = base_args(ctx, from, to);
    let cond = conditions(filter, temp, false, &mut args);
    let sql = format!(
        "{rows} {cond} GROUP BY p.id",
        rows = rows_sql(super::bucket_col(from, to), None, false),
    );
    let mut items = store.read(|c| {
        Ok(c.prepare_cached(&sql)?
            .query_map(params_from_iter(args), row_of)?
            .collect::<rusqlite::Result<Vec<_>>>()?)
    })?;
    fill_trends(store, ctx, &mut items)?;
    fill_live(store, ctx, &mut items, live)?;
    Ok(ProjectTree {
        generated_at: ctx.now,
        nodes: super::tree::build(items, order.into()),
    })
}

fn row_of(r: &rusqlite::Row<'_>) -> rusqlite::Result<ProjectRow> {
    Ok(ProjectRow {
        id: ProjectId(r.get(0)?),
        name: r.get(1)?,
        path: r.get(2)?,
        sessions: u32::try_from(r.get::<_, i64>(3)?).unwrap_or(0),
        last_active: r.get(4)?,
        cost: MicroUsd(r.get(5)?),
        weekly_percent: r.get(6)?,
        tokens: match r.get::<_, Option<i64>>(7)? {
            None => None,
            Some(input) => Some(TokenSums {
                input,
                output: r.get(8)?,
                cache_read: r.get(9)?,
                cache_write: r.get(10)?,
            }),
        },
        active_days: None,
        trend: Vec::new(),
        live: false,
    })
}

/// Marks the projects that have a running session: a running subagent counts for its main
/// session's project.
fn fill_live(
    store: &Store,
    ctx: &QueryContext<'_>,
    items: &mut [ProjectRow],
    live: &[String],
) -> Result<()> {
    if items.is_empty() || live.is_empty() {
        return Ok(());
    }
    let marks: Vec<String> = (2..2 + live.len()).map(|i| format!("?{i}")).collect();
    let sql = format!(
        "SELECT DISTINCT t.project_id FROM sessions s
         JOIN sessions t ON t.id = COALESCE(s.root_id, s.id)
         WHERE s.account_id = ?1 AND s.uuid IN ({}) AND t.project_id IS NOT NULL",
        marks.join(",")
    );
    let mut args: Vec<Value> = vec![ctx.account.0.into()];
    args.extend(live.iter().map(|u| Value::from(u.clone())));
    let running: HashSet<i64> = store.read(|c| {
        Ok(c.prepare(&sql)?
            .query_map(params_from_iter(args), |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?)
    })?;
    for p in items {
        p.live = running.contains(&p.id.0);
    }
    Ok(())
}

/// Cost per 7 days ending at `now`, [`TREND_WEEKS`] of them, for the listed projects.
fn fill_trends(store: &Store, ctx: &QueryContext<'_>, items: &mut [ProjectRow]) -> Result<()> {
    if items.is_empty() {
        return Ok(());
    }
    let now = ctx.now.as_millis();
    let start = now - TREND_WEEKS_I64 * WEEK_MS;
    let ids: Vec<String> = items.iter().map(|p| p.id.0.to_string()).collect();
    // One project (the detail) reads its sessions' keys; a page reads the weeks by time.
    let (only, b) = match items {
        [one] => (
            format!(
                "AND u.session_id IN ({})",
                super::project_sessions(4).replace("?4", &one.id.0.to_string())
            ),
            super::TREE_BUCKET,
        ),
        _ => (String::new(), super::bucket_col(start, now)),
    };
    let sql = format!(
        "WITH ps AS MATERIALIZED (
           SELECT u.session_id AS sid, (u.bucket_ts - ?2) / {WEEK_MS} AS wk,
                  SUM(u.cost_micro_usd) AS cost
           FROM usage_5m u
           WHERE u.account_id = ?1 AND {b} >= ?2 AND {b} < ?3 {only}
           GROUP BY 1, 2)
         SELECT t.project_id, ps.wk, SUM(ps.cost)
         FROM ps JOIN sessions s ON s.id = ps.sid
         JOIN sessions t ON t.id = COALESCE(s.root_id, s.id)
         WHERE t.project_id IN ({ids})
         GROUP BY 1, 2",
        ids = ids.join(","),
    );
    let rows: Vec<(i64, i64, i64)> = store.read(|c| {
        Ok(c.prepare(&sql)?
            .query_map(params![ctx.account.0, start, now], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?))
            })?
            .collect::<rusqlite::Result<_>>()?)
    })?;
    let mut by: HashMap<i64, Vec<MicroUsd>> = HashMap::new();
    for (pid, week, cost) in rows {
        let v = by
            .entry(pid)
            .or_insert_with(|| vec![MicroUsd(0); TREND_WEEKS]);
        if let Some(slot) = usize::try_from(week).ok().and_then(|w| v.get_mut(w)) {
            slot.0 += cost;
        }
    }
    for p in items {
        p.trend = by
            .remove(&p.id.0)
            .unwrap_or_else(|| vec![MicroUsd(0); TREND_WEEKS]);
    }
    Ok(())
}

/// Local days with usage in `[from, to)` for the listed projects. Each span of constant UTC
/// offset shifts its buckets by that offset, so a day is the local calendar day across DST.
fn fill_active_days(
    store: &Store,
    ctx: &QueryContext<'_>,
    items: &mut [ProjectRow],
    from: i64,
    to: i64,
) -> Result<()> {
    if items.is_empty() {
        return Ok(());
    }
    // The zone is probed hourly: clamp an open range to the account's usage and the clock.
    let span_to = to.min(ctx.now.as_millis());
    let span_from = match store.earliest_bucket(ctx.account)? {
        Some(e) => from.max(e.as_millis()),
        None => span_to,
    };
    let spans: Vec<(i64, i64)> = super::zone::spans(ctx.zone, span_from, span_to)
        .into_iter()
        .map(|(_, end, offset)| (end, offset))
        .collect();
    let Some(offset) = super::zone::offset_sql(&spans, "t.bucket_ts") else {
        for p in items.iter_mut() {
            p.active_days = Some(0);
        }
        return Ok(());
    };
    let ids: Vec<String> = items.iter().map(|p| p.id.0.to_string()).collect();
    // Main sessions by project, then their trees' buckets by key: no join per usage row.
    let sql = format!(
        "SELECT r.project_id, COUNT(DISTINCT (t.bucket_ts + {offset}) / {DAY_MS})
         FROM sessions r JOIN tree_buckets t ON t.account_id = r.account_id AND t.root_id = r.id
         WHERE r.account_id = ?1 AND r.project_id IN ({ids}) AND r.root_id IS NULL
           AND t.bucket_ts >= ?2 AND t.bucket_ts < ?3
         GROUP BY 1",
        ids = ids.join(","),
    );
    let days: HashMap<i64, i64> = store.read(|c| {
        Ok(c.prepare(&sql)?
            .query_map(params![ctx.account.0, from, to], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })?
            .collect::<rusqlite::Result<_>>()?)
    })?;
    for p in items {
        let n = days.get(&p.id.0).copied().unwrap_or(0);
        p.active_days = Some(u32::try_from(n).unwrap_or(u32::MAX));
    }
    Ok(())
}

/// A project's last [`TREND_WEEKS`] weekly windows, oldest first.
fn project_weeks(store: &Store, ctx: &QueryContext<'_>, id: ProjectId) -> Result<Vec<ProjectWeek>> {
    store.read(|c| {
        let mut rows: Vec<ProjectWeek> = c
            .prepare_cached(
                "SELECT w.id, w.starts_at, w.resets_at, w.estimated,
                    SUM(a.est_percent), COALESCE(SUM(a.cost_micro_usd), 0)
             FROM limit_windows w
             LEFT JOIN attributions a ON a.window_id = w.id
               AND a.root_session_id IN (SELECT id FROM sessions WHERE project_id = ?2)
             WHERE w.account_id = ?1 AND w.limit_kind = 'weekly_all' AND w.scope IS NULL
               AND w.starts_at <= ?3
             GROUP BY w.id ORDER BY w.resets_at DESC LIMIT ?4",
            )?
            .query_map(
                params![ctx.account.0, id.0, ctx.now, TREND_WEEKS_I64],
                |r| {
                    Ok(ProjectWeek {
                        window_id: r.get(0)?,
                        starts_at: r.get(1)?,
                        resets_at: r.get(2)?,
                        estimated: r.get::<_, i64>(3)? != 0,
                        percent: r.get(4)?,
                        cost: MicroUsd(r.get(5)?),
                    })
                },
            )?
            .collect::<rusqlite::Result<_>>()?;
        rows.reverse();
        Ok(rows)
    })
}

/// One project over `range` (all time when `None`); `None` for an unknown id. A project without
/// usage in the range still opens, with zero totals. The weekly trend ignores the range.
pub fn get_project(
    store: &Store,
    ctx: &QueryContext<'_>,
    id: ProjectId,
    range: Option<TimeRange>,
    live: &[String],
) -> Result<Option<ProjectDetail>> {
    let (from, to) = super::bounds(range);
    let sql = format!(
        "{} WHERE p.id = ?4 GROUP BY p.id",
        rows_sql(super::TREE_BUCKET, Some(4), true)
    );
    let row = store.read(|c| {
        let row = c
            .prepare_cached(&sql)?
            .query_row(params![ctx.account.0, from, to, id.0], row_of)
            .optional()?;
        if row.is_some() {
            return Ok(row);
        }
        // Known, but nothing in the range.
        Ok(c.prepare_cached(
            "SELECT p.display_name, COALESCE(p.display_path, p.path_norm) FROM projects p
             WHERE p.id = ?1 AND p.account_id = ?2",
        )?
        .query_row(params![id.0, ctx.account.0], |r| {
            Ok(ProjectRow {
                id,
                name: r.get(0)?,
                path: r.get(1)?,
                sessions: 0,
                last_active: None,
                cost: MicroUsd(0),
                tokens: Some(TokenSums::default()),
                active_days: Some(0),
                weekly_percent: None,
                trend: Vec::new(),
                live: false,
            })
        })
        .optional()?)
    })?;
    let Some(mut project) = row else {
        return Ok(None);
    };
    fill_trends(store, ctx, std::slice::from_mut(&mut project))?;
    fill_live(store, ctx, std::slice::from_mut(&mut project), live)?;
    if project.sessions > 0 {
        fill_active_days(store, ctx, std::slice::from_mut(&mut project), from, to)?;
    }
    let first_seen: Option<Timestamp> = store.read(|c| {
        Ok(
            c.prepare_cached("SELECT MIN(first_ts) FROM sessions WHERE project_id = ?1")?
                .query_row([id.0], |r| r.get(0))?,
        )
    })?;
    let per_session =
        (project.sessions > 0).then(|| MicroUsd(project.cost.0 / i64::from(project.sessions)));
    let weeks = project_weeks(store, ctx, id)?;
    let models = store.read(|c| {
        super::overview::model_slices(
            c,
            &format!(
                "WHERE u.account_id = ?1 AND {b} >= ?3 AND {b} < ?4 AND u.session_id IN ({})",
                super::project_sessions(2),
                b = super::TREE_BUCKET,
            ),
            params![ctx.account.0, id.0, from, to],
        )
    })?;
    let top = super::list_sessions(
        store,
        ctx,
        &SessionFilter {
            range,
            project: Some(id),
            ..SessionFilter::default()
        },
        SessionSort::Cost,
        None,
        Some(TOP_SESSIONS),
        live,
    )?;
    Ok(Some(ProjectDetail {
        generated_at: ctx.now,
        project,
        weeks,
        models,
        top_sessions: top.items,
        first_seen,
        per_session,
    }))
}

/// The folder "Open folder" may open for a project: its recorded path. `None` for an unknown
/// project or one whose folder was never resolved, so the frontend cannot name a path.
pub fn project_dir(store: &Store, ctx: &QueryContext<'_>, id: ProjectId) -> Result<Option<String>> {
    let path: Option<String> = store.read(|c| {
        Ok(c.prepare_cached(
            "SELECT COALESCE(display_path, path_norm) FROM projects
             WHERE id = ?1 AND account_id = ?2",
        )?
        .query_row(params![id.0, ctx.account.0], |r| r.get(0))
        .optional()?)
    })?;
    Ok(path.filter(|p| !p.starts_with("unresolved:")))
}

/// Every project the sessions list's picker offers, most recently active first: all that have
/// a session, except those in temporary folders (`temp`, as in [`list_projects`]). A project
/// without sessions (one a re-index emptied, ADR-089) would only lead to an empty list.
pub fn project_choices(
    store: &Store,
    ctx: &QueryContext<'_>,
    temp: &[String],
) -> Result<Vec<ProjectChoice>> {
    let mut args: Vec<Value> = vec![ctx.account.0.into()];
    args.extend(temp.iter().map(|t| Value::from(t.clone())));
    let keep = super::temp::like_any("p.path_norm", 2, temp.len())
        .map_or_else(String::new, |any| format!("AND NOT {any}"));
    let sql = format!(
        "SELECT p.id, p.display_name, COALESCE(p.display_path, p.path_norm),
                MAX(s.last_ts) AS last
         FROM projects p LEFT JOIN sessions s ON s.project_id = p.id
         WHERE p.account_id = ?1 {keep}
         GROUP BY p.id HAVING COUNT(s.id) > 0
         ORDER BY last IS NULL, last DESC, p.id DESC"
    );
    store.read(|c| {
        Ok(c.prepare_cached(&sql)?
            .query_map(params_from_iter(args), |r| {
                Ok(ProjectChoice {
                    id: ProjectId(r.get(0)?),
                    name: r.get(1)?,
                    path: r.get(2)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?)
    })
}
