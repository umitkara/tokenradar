//! Export of sessions, projects, windows, weekly cycles, one window's shares and daily totals
//! as CSV or JSON (Step 17a, ADR-070; projects since Step 18h; cycles, one window and the JSON
//! envelope since Step 18i, ADR-079).
//!
//! - **Metadata and usage only:** names, projects, times, models, tokens, cost and shares.
//!   Project paths are included unless the caller hides them.
//! - **CSV for Excel:** UTF-8 with a byte-order mark, `;` and a decimal comma in Turkish
//!   (where `,` is the decimal separator), `,` and a decimal point in English. Headers are in
//!   the chosen language; times are local `YYYY-MM-DD HH:MM`. A text cell that starts like a
//!   formula gets a leading `'`, so a session title cannot run as one in a spreadsheet.
//! - **JSON for programs:** English keys, ISO 8601 UTC times, plain numbers. The rows sit in
//!   an envelope that says what they are: `{ kind, format, version, generated_at, range,
//!   rows }`.

use std::collections::{HashMap, HashSet};

use rusqlite::params;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use specta::Type;
use tokenradar_i18n::{Domain, Locale, Localizer};

use crate::domain::{LimitKind, LimitRef, MicroUsd, Timestamp};
use crate::queries::{
    self, ProjectFilter, QueryContext, SessionFilter, SessionSort, TimeRange, WindowFilter,
    WindowRow,
};
use crate::store::{Store, StoreError};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum ExportFormat {
    Csv,
    Json,
}

impl ExportFormat {
    pub const fn extension(self) -> &'static str {
        match self {
            Self::Csv => "csv",
            Self::Json => "json",
        }
    }
}

/// What to export: the list a page shows.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ExportRequest {
    Sessions {
        filter: SessionFilter,
    },
    Projects {
        filter: ProjectFilter,
    },
    /// The windows list, of one limit or all (the limit since Step 18i).
    Windows {
        range: Option<TimeRange>,
        limit: Option<LimitRef>,
    },
    /// The weekly cycles tab, one row per weekly window (Step 18i).
    Weeks {
        range: TimeRange,
    },
    /// One window's shares, from its drawer (Step 18i).
    Window {
        id: i64,
    },
    Daily {
        range: TimeRange,
    },
}

impl ExportRequest {
    /// A file name stem: `tokenradar-sessions`.
    pub const fn stem(&self) -> &'static str {
        match self {
            Self::Sessions { .. } => "tokenradar-sessions",
            Self::Projects { .. } => "tokenradar-projects",
            Self::Windows { .. } => "tokenradar-windows",
            Self::Weeks { .. } => "tokenradar-weeks",
            Self::Window { .. } => "tokenradar-window",
            Self::Daily { .. } => "tokenradar-daily",
        }
    }

    /// The JSON envelope's `kind`.
    const fn kind(&self) -> &'static str {
        match self {
            Self::Sessions { .. } => "sessions",
            Self::Projects { .. } => "projects",
            Self::Windows { .. } => "windows",
            Self::Weeks { .. } => "weeks",
            Self::Window { .. } => "window",
            Self::Daily { .. } => "daily",
        }
    }
}

/// `tokenradar-sessions-2026-11-21.csv`, dated in local time.
pub fn file_name(
    request: &ExportRequest,
    format: ExportFormat,
    now: Timestamp,
    zone: &dyn queries::LocalZone,
) -> String {
    let ms = now.as_millis() + zone.offset_ms(now);
    let date = jiff::Timestamp::from_millisecond(ms)
        .map(|t| t.to_zoned(jiff::tz::TimeZone::UTC).date().to_string())
        .unwrap_or_default();
    format!("{}-{date}.{}", request.stem(), format.extension())
}

/// Rows a session export reads per page.
const PAGE: u32 = queries::MAX_PAGE;

/// How to write an export, and what the lists it reads need besides their filter.
#[derive(Debug, Clone, Copy)]
pub struct ExportOptions<'a> {
    /// Leave project paths out.
    pub hide_paths: bool,
    pub locale: Locale,
    /// `LIKE` patterns of temporary folders, for a projects filter that hides them.
    pub temp: &'a [String],
    /// Uuids of the running sessions, for a sessions filter that keeps only those.
    pub live: &'a [String],
}

/// The file's bytes. It holds the rows the page lists with the same filter, so its totals
/// match the page's summary line.
pub fn export(
    store: &Store,
    ctx: &QueryContext<'_>,
    request: &ExportRequest,
    format: ExportFormat,
    opts: &ExportOptions<'_>,
) -> Result<Vec<u8>, StoreError> {
    let (table, range) = table(store, ctx, request, opts)?;
    Ok(match format {
        ExportFormat::Csv => table.csv(ctx, opts.locale),
        ExportFormat::Json => table.json(ctx, request.kind(), range),
    })
}

/// How many rows [`export`] would write: the export dialog names it before saving.
pub fn row_count(
    store: &Store,
    ctx: &QueryContext<'_>,
    request: &ExportRequest,
    opts: &ExportOptions<'_>,
) -> Result<u32, StoreError> {
    let (table, _) = table(store, ctx, request, opts)?;
    Ok(u32::try_from(table.rows.len()).unwrap_or(u32::MAX))
}

/// The table and the range it covers (the envelope's `range`).
fn table(
    store: &Store,
    ctx: &QueryContext<'_>,
    request: &ExportRequest,
    opts: &ExportOptions<'_>,
) -> Result<(Table, Option<TimeRange>), StoreError> {
    Ok(match request {
        ExportRequest::Sessions { filter } => (
            sessions(store, ctx, filter, opts)?,
            filter.effective_range(),
        ),
        ExportRequest::Projects { filter } => (projects(store, ctx, filter, opts)?, filter.range),
        ExportRequest::Windows { range, limit } => {
            (windows(store, ctx, *range, limit.clone())?, *range)
        }
        ExportRequest::Weeks { range } => (weeks(store, ctx, *range, opts.locale)?, Some(*range)),
        ExportRequest::Window { id } => window(store, ctx, *id, opts.locale)?,
        ExportRequest::Daily { range } => (daily(store, ctx, *range)?, Some(*range)),
    })
}

/// Layout version of the JSON envelope (`format`); 1 was the bare array before Step 18i.
pub const JSON_FORMAT: u32 = 2;

/// A typed cell: the CSV and JSON writers format it each in their own way.
#[derive(Debug, Clone, PartialEq)]
enum Cell {
    Text(String),
    Int(i64),
    Num(f64, usize),
    Usd(MicroUsd),
    Time(Timestamp),
    /// Local calendar day, given as its local midnight.
    Day(Timestamp),
    Bool(bool),
    /// A list in one cell: its text in CSV, its value in JSON (Step 18i).
    Nested(String, Value),
    Empty,
}

struct Table {
    /// `(json key, header message id)` per column.
    columns: Vec<(&'static str, &'static str)>,
    rows: Vec<Vec<Cell>>,
}

impl Table {
    fn csv(&self, ctx: &QueryContext<'_>, locale: Locale) -> Vec<u8> {
        let l10n = Localizer::new(locale, &[Domain::Export]);
        let sep = match locale {
            Locale::Tr => ';',
            Locale::En => ',',
        };
        let mut out = String::from('\u{feff}');
        let headers: Vec<String> = self.columns.iter().map(|(_, id)| l10n.msg(id)).collect();
        push_line(&mut out, headers.iter().map(String::as_str), sep);
        for row in &self.rows {
            let cells: Vec<String> = row
                .iter()
                .map(|c| csv_cell(c, ctx, locale, &l10n))
                .collect();
            push_line(&mut out, cells.iter().map(String::as_str), sep);
        }
        out.into_bytes()
    }

    fn json(&self, ctx: &QueryContext<'_>, kind: &str, range: Option<TimeRange>) -> Vec<u8> {
        let rows: Vec<Value> = self
            .rows
            .iter()
            .map(|row| {
                let mut obj = serde_json::Map::new();
                for ((key, _), cell) in self.columns.iter().zip(row) {
                    obj.insert((*key).to_owned(), json_cell(cell, ctx));
                }
                Value::Object(obj)
            })
            .collect();
        let time = |t: Timestamp| json_cell(&Cell::Time(t), ctx);
        // An open end of a range is `null`, not a date in year 1970 or 292 million.
        let bound = |t: Timestamp, open: Timestamp| if t == open { Value::Null } else { time(t) };
        let envelope = json!({
            "kind": kind,
            "format": JSON_FORMAT,
            "version": env!("CARGO_PKG_VERSION"),
            "generated_at": time(ctx.now),
            "range": range.map_or(Value::Null, |r| json!({
                "from": bound(r.from, TimeRange::ALL.from),
                "to": bound(r.to, TimeRange::ALL.to),
            })),
            "rows": rows,
        });
        let mut bytes = serde_json::to_vec_pretty(&envelope).unwrap_or_default();
        bytes.push(b'\n');
        bytes
    }
}

fn push_line<'a>(out: &mut String, cells: impl Iterator<Item = &'a str>, sep: char) {
    for (i, cell) in cells.enumerate() {
        if i > 0 {
            out.push(sep);
        }
        if cell.contains([sep, '"', '\n', '\r']) {
            out.push('"');
            out.push_str(&cell.replace('"', "\"\""));
            out.push('"');
        } else {
            out.push_str(cell);
        }
    }
    out.push_str("\r\n");
}

fn local(ctx: &QueryContext<'_>, t: Timestamp) -> Option<jiff::civil::DateTime> {
    let ms = t.as_millis() + ctx.zone.offset_ms(t);
    jiff::Timestamp::from_millisecond(ms)
        .ok()
        .map(|ts| ts.to_zoned(jiff::tz::TimeZone::UTC).datetime())
}

fn number(locale: Locale, n: f64, decimals: usize) -> String {
    let s = format!("{n:.decimals$}");
    match locale {
        // No thousands separator: Excel reads `1234,5` in Turkish and `1234.5` in English.
        Locale::Tr => s.replace('.', ","),
        Locale::En => s,
    }
}

fn csv_cell(cell: &Cell, ctx: &QueryContext<'_>, locale: Locale, l10n: &Localizer) -> String {
    match cell {
        Cell::Text(s) => {
            if s.starts_with(['=', '+', '-', '@', '\t', '\r']) {
                format!("'{s}")
            } else {
                s.clone()
            }
        }
        Cell::Int(n) => n.to_string(),
        Cell::Num(n, d) => number(locale, *n, *d),
        Cell::Usd(m) => number(locale, usd(*m), 2),
        Cell::Time(t) => {
            local(ctx, *t).map_or_else(String::new, |d| d.strftime("%Y-%m-%d %H:%M").to_string())
        }
        Cell::Day(t) => {
            local(ctx, *t).map_or_else(String::new, |d| d.strftime("%Y-%m-%d").to_string())
        }
        Cell::Bool(b) => l10n.msg(if *b { "export-yes" } else { "export-no" }),
        Cell::Nested(s, _) => csv_cell(&Cell::Text(s.clone()), ctx, locale, l10n),
        Cell::Empty => String::new(),
    }
}

#[allow(clippy::cast_precision_loss)]
fn usd(m: MicroUsd) -> f64 {
    m.0 as f64 / 1_000_000.0
}

fn json_cell(cell: &Cell, ctx: &QueryContext<'_>) -> Value {
    match cell {
        Cell::Text(s) => json!(s),
        Cell::Int(n) => json!(n),
        Cell::Num(n, d) => {
            let p = 10f64.powi(i32::try_from(*d).unwrap_or(2));
            json!((n * p).round() / p)
        }
        Cell::Usd(m) => json!((usd(*m) * 1e6).round() / 1e6),
        Cell::Time(t) => jiff::Timestamp::from_millisecond(t.as_millis())
            .map_or(Value::Null, |ts| json!(ts.to_string())),
        // A day stays a local calendar date.
        Cell::Day(t) => local(ctx, *t).map_or(Value::Null, |d| json!(d.date().to_string())),
        Cell::Bool(b) => json!(b),
        Cell::Nested(_, v) => v.clone(),
        Cell::Empty => Value::Null,
    }
}

fn opt_num(n: Option<f64>, d: usize) -> Cell {
    n.map_or(Cell::Empty, |v| Cell::Num(v, d))
}

fn opt_time(t: Option<Timestamp>) -> Cell {
    t.map_or(Cell::Empty, Cell::Time)
}

fn sessions(
    store: &Store,
    ctx: &QueryContext<'_>,
    filter: &SessionFilter,
    opts: &ExportOptions<'_>,
) -> Result<Table, StoreError> {
    let hide_paths = opts.hide_paths;
    let paths: HashMap<i64, String> = if hide_paths {
        HashMap::new()
    } else {
        store.read(|c| {
            Ok(
                c.prepare_cached("SELECT id, COALESCE(display_path, path_norm) FROM projects")?
                    .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
                    .collect::<rusqlite::Result<_>>()?,
            )
        })?
    };
    let mut columns = vec![
        ("uuid", "export-col-uuid"),
        ("name", "export-col-name"),
        ("project", "export-col-project"),
    ];
    if !hide_paths {
        columns.push(("project_path", "export-col-project-path"));
    }
    columns.extend([
        ("started", "export-col-started"),
        ("last_active", "export-col-last-active"),
        ("models", "export-col-models"),
        ("cost_usd", "export-col-cost"),
        ("input_tokens", "export-col-input"),
        ("output_tokens", "export-col-output"),
        ("cache_read_tokens", "export-col-cache-read"),
        ("cache_write_tokens", "export-col-cache-write"),
    ]);
    // A slot or a span counts part of a window; a share cannot be split (ADR-079, ADR-083).
    let shares = filter.shows_impact();
    if shares {
        columns.extend([
            ("weekly_percent_estimate", "export-col-weekly-share"),
            ("five_hour_percent", "export-col-session-share"),
        ]);
    }
    columns.extend([
        ("subagents", "export-col-subagents"),
        ("active_ms", "export-col-active-ms"),
        ("requests", "export-col-requests"),
    ]);
    let mut rows = Vec::new();
    let mut cursor: Option<String> = None;
    loop {
        let page = queries::list_sessions(
            store,
            ctx,
            filter,
            SessionSort::Started,
            cursor.as_deref(),
            Some(PAGE),
            opts.live,
        )?;
        for s in page.items {
            let mut row = vec![
                Cell::Text(s.uuid),
                Cell::Text(s.name.text),
                s.project
                    .as_ref()
                    .map_or(Cell::Empty, |p| Cell::Text(p.name.clone())),
            ];
            if !hide_paths {
                row.push(
                    s.project
                        .as_ref()
                        .and_then(|p| paths.get(&p.id.0))
                        .map_or(Cell::Empty, |p| Cell::Text(p.clone())),
                );
            }
            row.extend([
                opt_time(s.first_ts),
                opt_time(s.last_ts),
                Cell::Text(s.models.join(" ")),
                Cell::Usd(s.cost),
                Cell::Int(s.tokens.input),
                Cell::Int(s.tokens.output),
                Cell::Int(s.tokens.cache_read),
                Cell::Int(s.tokens.cache_write),
            ]);
            if shares {
                row.extend([opt_num(s.weekly_percent, 2), opt_num(s.session_percent, 2)]);
            }
            row.extend([
                Cell::Int(i64::from(s.subagents)),
                Cell::Int(s.active_ms),
                Cell::Int(s.requests),
            ]);
            rows.push(row);
        }
        match page.next {
            Some(n) => cursor = Some(n),
            None => break,
        }
    }
    Ok(Table { columns, rows })
}

fn projects(
    store: &Store,
    ctx: &QueryContext<'_>,
    filter: &ProjectFilter,
    opts: &ExportOptions<'_>,
) -> Result<Table, StoreError> {
    let mut columns = vec![("project", "export-col-project")];
    if !opts.hide_paths {
        columns.push(("project_path", "export-col-project-path"));
    }
    columns.extend([
        ("sessions", "export-col-sessions"),
        ("last_active", "export-col-last-active"),
        ("cost_usd", "export-col-cost"),
        ("input_tokens", "export-col-input"),
        ("output_tokens", "export-col-output"),
        ("cache_read_tokens", "export-col-cache-read"),
        ("cache_write_tokens", "export-col-cache-write"),
        (
            "weekly_percent_per_window_estimate",
            "export-col-weekly-average",
        ),
        ("active_days", "export-col-active-days"),
    ]);
    let mut rows = Vec::new();
    let mut cursor: Option<String> = None;
    loop {
        let page = queries::list_projects_for_export(
            store,
            ctx,
            filter,
            cursor.as_deref(),
            Some(PAGE),
            opts.temp,
        )?;
        for p in page.items {
            let tokens = p.tokens.unwrap_or_default();
            let mut row = vec![Cell::Text(p.name)];
            if !opts.hide_paths {
                row.push(Cell::Text(p.path));
            }
            row.extend([
                Cell::Int(i64::from(p.sessions)),
                opt_time(p.last_active),
                Cell::Usd(p.cost),
                Cell::Int(tokens.input),
                Cell::Int(tokens.output),
                Cell::Int(tokens.cache_read),
                Cell::Int(tokens.cache_write),
                opt_num(p.weekly_percent, 2),
                p.active_days
                    .map_or(Cell::Empty, |d| Cell::Int(i64::from(d))),
            ]);
            rows.push(row);
        }
        match page.next {
            Some(n) => cursor = Some(n),
            None => break,
        }
    }
    Ok(Table { columns, rows })
}

fn windows(
    store: &Store,
    ctx: &QueryContext<'_>,
    range: Option<TimeRange>,
    limit: Option<LimitRef>,
) -> Result<Table, StoreError> {
    let columns = vec![
        ("limit", "export-col-limit"),
        ("scope", "export-col-scope"),
        ("starts_at", "export-col-starts"),
        ("resets_at", "export-col-resets"),
        ("peak_percent", "export-col-peak"),
        ("hit_limit", "export-col-hit"),
        ("estimated", "export-col-estimated"),
        ("sessions", "export-col-sessions"),
        ("cost_usd", "export-col-cost"),
        ("other_percent", "export-col-other"),
        ("method", "export-col-method"),
        ("confidence", "export-col-confidence"),
        ("stale", "export-col-stale"),
        ("hit_at", "export-col-hit-at"),
    ];
    let filter = WindowFilter { range, limit };
    let mut rows = Vec::new();
    let mut cursor: Option<String> = None;
    loop {
        let page = queries::list_windows(store, ctx, &filter, cursor.as_deref(), Some(PAGE))?;
        for w in page.items {
            let hit = queries::hit_at(store, ctx, &w)?;
            let mut row = window_cells(&w);
            row.extend(basis_cells(w.basis.as_ref()));
            row.push(opt_time(hit));
            rows.push(row);
        }
        match page.next {
            Some(n) => cursor = Some(n),
            None => break,
        }
    }
    Ok(Table { columns, rows })
}

/// The limit as the files name it: `five_hour`, `weekly_all`, …
fn limit_name(kind: &LimitKind) -> String {
    match kind {
        LimitKind::Session => "five_hour".to_owned(),
        other => other.as_str().to_owned(),
    }
}

/// Calibration confidence (0–1) and whether an older calibration computed the shares.
fn basis_cells(basis: Option<&queries::Basis>) -> [Cell; 2] {
    [
        opt_num(basis.and_then(|b| b.confidence), 2),
        basis.map_or(Cell::Empty, |b| Cell::Bool(b.stale)),
    ]
}

fn window_cells(w: &WindowRow) -> Vec<Cell> {
    vec![
        Cell::Text(limit_name(&w.kind)),
        w.scope
            .as_ref()
            .map_or(Cell::Empty, |s| Cell::Text(s.to_string())),
        Cell::Time(w.starts_at),
        Cell::Time(w.resets_at),
        opt_num(w.peak_percent, 1),
        w.hit_limit.map_or(Cell::Empty, Cell::Bool),
        Cell::Bool(w.estimated),
        Cell::Int(i64::from(w.sessions)),
        Cell::Usd(w.cost),
        opt_num(w.other_percent, 2),
        w.basis
            .as_ref()
            .map_or(Cell::Empty, |b| Cell::Text(b.method.as_str().to_owned())),
    ]
}

/// Day columns of the weekly cycles: `≈` points, or cost when there is no calibration.
const DAY_POINTS: [(&str, &str); 7] = [
    ("day_1_percent_estimate", "export-col-day-1-points"),
    ("day_2_percent_estimate", "export-col-day-2-points"),
    ("day_3_percent_estimate", "export-col-day-3-points"),
    ("day_4_percent_estimate", "export-col-day-4-points"),
    ("day_5_percent_estimate", "export-col-day-5-points"),
    ("day_6_percent_estimate", "export-col-day-6-points"),
    ("day_7_percent_estimate", "export-col-day-7-points"),
];
const DAY_COST: [(&str, &str); 7] = [
    ("day_1_cost_usd", "export-col-day-1-cost"),
    ("day_2_cost_usd", "export-col-day-2-cost"),
    ("day_3_cost_usd", "export-col-day-3-cost"),
    ("day_4_cost_usd", "export-col-day-4-cost"),
    ("day_5_cost_usd", "export-col-day-5-cost"),
    ("day_6_cost_usd", "export-col-day-6-cost"),
    ("day_7_cost_usd", "export-col-day-7-cost"),
];

/// A list in one cell: `; `-separated text in CSV, an array in JSON.
fn nested<T>(items: &[T], text: impl Fn(&T) -> String, value: impl Fn(&T) -> Value) -> Cell {
    Cell::Nested(
        items.iter().map(text).collect::<Vec<_>>().join("; "),
        Value::Array(items.iter().map(value).collect()),
    )
}

/// A percentage in a list cell: `31.2 %` in English, `%31,2` in Turkish.
fn percent_text(locale: Locale, v: f64) -> String {
    let n = number(locale, v, 1);
    match locale {
        Locale::Tr => format!("%{n}"),
        Locale::En => format!("{n} %"),
    }
}

/// The weekly cycles tab: one row per weekly window, newest first, as the tab lists them.
/// The lists of a row (largest projects, scoped peaks, the `seven_day_breakdown`) are one
/// cell each.
fn weeks(
    store: &Store,
    ctx: &QueryContext<'_>,
    range: TimeRange,
    locale: Locale,
) -> Result<Table, StoreError> {
    let data = queries::list_weeks(store, ctx, range)?;
    let points = data.day_basis.method != crate::attribution::Method::CostOnly;
    let mut columns = vec![
        ("starts_at", "export-col-starts"),
        ("resets_at", "export-col-resets"),
        ("peak_percent", "export-col-peak"),
        ("hit_limit", "export-col-hit"),
        ("hit_at", "export-col-hit-at"),
        ("estimated", "export-col-estimated"),
        ("sessions", "export-col-sessions"),
        ("cost_usd", "export-col-cost"),
    ];
    columns.extend(if points { DAY_POINTS } else { DAY_COST });
    columns.extend([
        ("peak_change_points", "export-col-peak-change"),
        ("cost_change_percent", "export-col-cost-change"),
        ("top_projects", "export-col-top-projects"),
        ("scoped_peaks", "export-col-scoped-peaks"),
        ("breakdown", "export-col-breakdown"),
        ("confidence", "export-col-confidence"),
        ("stale", "export-col-stale"),
    ]);
    let l10n = Localizer::new(locale, &[Domain::Export]);
    let rows = data
        .items
        .into_iter()
        .map(|r| {
            let w = &r.window;
            let mut row = vec![
                Cell::Time(w.starts_at),
                Cell::Time(w.resets_at),
                opt_num(w.peak_percent, 1),
                w.hit_limit.map_or(Cell::Empty, Cell::Bool),
                opt_time(r.hit_at),
                Cell::Bool(w.estimated),
                Cell::Int(i64::from(w.sessions)),
                Cell::Usd(w.cost),
            ];
            for i in 0..7 {
                row.push(match r.days.get(i) {
                    Some(d) if d.future => Cell::Empty,
                    Some(d) if points => opt_num(d.percent, 2),
                    Some(d) => Cell::Usd(d.cost),
                    None => Cell::Empty,
                });
            }
            let delta = r.delta.as_ref();
            row.extend([
                opt_num(delta.and_then(|d| d.peak_points), 0),
                opt_num(delta.and_then(|d| d.cost_percent), 1),
            ]);
            let unnamed = l10n.msg("export-no-project");
            row.push(nested(
                &r.projects,
                |p| {
                    let name = p.project.as_ref().map_or(unnamed.as_str(), |p| &p.name);
                    p.percent.map_or_else(
                        || name.to_owned(),
                        |v| format!("{name} (≈{})", percent_text(locale, v)),
                    )
                },
                |p| {
                    json!({
                        "project": p.project.as_ref().map(|p| p.name.clone()),
                        "percent_estimate": p.percent.map(|v| (v * 100.0).round() / 100.0),
                        "cost_usd": json_cell(&Cell::Usd(p.cost), ctx),
                    })
                },
            ));
            row.push(nested(
                &r.scoped,
                |s| match s.peak_percent {
                    Some(v) => {
                        let approx = if s.estimated { "≈" } else { "" };
                        format!("{} {approx}{}", s.scope, percent_text(locale, v))
                    }
                    None => s.scope.to_string(),
                },
                |s| {
                    json!({
                        "scope": s.scope.to_string(),
                        "peak_percent": s.peak_percent,
                        "hit_limit": s.hit_limit,
                        "estimated": s.estimated,
                    })
                },
            ));
            row.push(nested(
                &r.breakdown,
                |b| format!("{} {}", b.key, percent_text(locale, b.percent)),
                |b| json!({ "surface": b.key, "percent": b.percent }),
            ));
            row.extend(basis_cells(w.basis.as_ref()));
            row
        })
        .collect();
    Ok(Table { columns, rows })
}

/// One window's shares as its drawer lists them, largest first, then "Other" (claude.ai,
/// Desktop, other computers) when the window has one. The range is the window's.
fn window(
    store: &Store,
    ctx: &QueryContext<'_>,
    id: i64,
    locale: Locale,
) -> Result<(Table, Option<TimeRange>), StoreError> {
    let columns = vec![
        ("uuid", "export-col-uuid"),
        ("name", "export-col-name"),
        ("project", "export-col-project"),
        ("percent_estimate", "export-col-share"),
        ("cost_usd", "export-col-cost"),
    ];
    let Some(d) = queries::get_window(store, ctx, id)? else {
        return Ok((
            Table {
                columns,
                rows: Vec::new(),
            },
            None,
        ));
    };
    let range = TimeRange {
        from: d.window.starts_at,
        to: d.window.resets_at,
    };
    let mut rows: Vec<Vec<Cell>> = d
        .shares
        .into_iter()
        .map(|s| {
            vec![
                Cell::Text(s.uuid),
                Cell::Text(s.name.text),
                s.project.map_or(Cell::Empty, |p| Cell::Text(p.name)),
                opt_num(s.percent, 2),
                Cell::Usd(s.cost),
            ]
        })
        .collect();
    if let Some(o) = d.other {
        let l10n = Localizer::new(locale, &[Domain::Export]);
        rows.push(vec![
            Cell::Empty,
            Cell::Nested(l10n.msg("export-other-row"), json!("other")),
            Cell::Empty,
            Cell::Num(o.percent, 2),
            Cell::Empty,
        ]);
    }
    Ok((Table { columns, rows }, Some(range)))
}

#[derive(Default)]
struct DaySums {
    roots: HashSet<i64>,
    cost: i64,
    input: i64,
    output: i64,
    cache_read: i64,
    cache_write: i64,
    /// `k · Σ α · cost`: points of the weekly limit (Step 18i).
    points: f64,
}

fn daily(store: &Store, ctx: &QueryContext<'_>, range: TimeRange) -> Result<Table, StoreError> {
    const DAY_MS: i64 = 86_400_000;
    let columns = vec![
        ("date", "export-col-date"),
        ("sessions", "export-col-sessions"),
        ("cost_usd", "export-col-cost"),
        ("input_tokens", "export-col-input"),
        ("output_tokens", "export-col-output"),
        ("cache_read_tokens", "export-col-cache-read"),
        ("cache_write_tokens", "export-col-cache-write"),
        ("weekly_percent_estimate", "export-col-weekly-points"),
    ];
    // The heat map's weighting: the account's weekly calibration, unless its confidence is
    // low; without one the points column stays empty.
    let weight = ctx
        .calibrations
        .iter()
        .find(|c| c.kind == LimitKind::WeeklyAll && c.scope.is_none())
        .filter(|c| c.level() != crate::limits::Confidence::Low)
        .map(|c| queries::percent_weight(store, c))
        .transpose()?;
    let points_sql = weight
        .as_deref()
        .map_or_else(|| "0".to_owned(), |w| format!("u.cost_micro_usd * {w}"));
    let to = range.to.min(ctx.now);
    let from = store
        .earliest_bucket(ctx.account)?
        .map_or(to, |e| e.max(range.from));
    // Local day number → sums, and the day's local midnight.
    let mut days: HashMap<i64, (Timestamp, DaySums)> = HashMap::new();
    for (a, b, offset) in queries::local_spans(ctx.zone, from.as_millis(), to.as_millis()) {
        let col = if b - a > 60 * DAY_MS {
            "+u.bucket_ts"
        } else {
            "u.bucket_ts"
        };
        let sql = format!(
            "SELECT u.bucket_ts, COALESCE(s.root_id, s.id), u.cost_micro_usd, u.input, u.output,
                    u.cache_read, u.cache_w5m + u.cache_w1h, {points_sql}
             FROM usage_5m u JOIN sessions s ON s.id = u.session_id
             WHERE u.account_id = ?1 AND {col} >= ?2 AND {col} < ?3"
        );
        store.read(|c| {
            let mut stmt = c.prepare_cached(&sql)?;
            let mut q = stmt.query(params![ctx.account.0, a, b])?;
            while let Some(r) = q.next()? {
                let t: i64 = r.get(0)?;
                let day = (t + offset).div_euclid(DAY_MS);
                let e = days.entry(day).or_insert_with(|| {
                    (
                        queries::local_day_start(ctx.zone, Timestamp::from_millis(t)),
                        DaySums::default(),
                    )
                });
                e.1.roots.insert(r.get(1)?);
                e.1.cost += r.get::<_, i64>(2)?;
                e.1.input += r.get::<_, i64>(3)?;
                e.1.output += r.get::<_, i64>(4)?;
                e.1.cache_read += r.get::<_, i64>(5)?;
                e.1.cache_write += r.get::<_, i64>(6)?;
                e.1.points += r.get::<_, f64>(7)?;
            }
            Ok(())
        })?;
    }
    let mut keys: Vec<i64> = days.keys().copied().collect();
    keys.sort_unstable();
    let rows = keys
        .into_iter()
        .filter_map(|k| days.remove(&k))
        .map(|(midnight, d)| {
            vec![
                Cell::Day(midnight),
                Cell::Int(i64::try_from(d.roots.len()).unwrap_or(i64::MAX)),
                Cell::Usd(MicroUsd(d.cost)),
                Cell::Int(d.input),
                Cell::Int(d.output),
                Cell::Int(d.cache_read),
                Cell::Int(d.cache_write),
                if weight.is_some() {
                    Cell::Num(d.points, 2)
                } else {
                    Cell::Empty
                },
            ]
        })
        .collect();
    Ok(Table { columns, rows })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_lines_quote_separators_and_quotes() {
        let mut out = String::new();
        push_line(&mut out, ["a;b", "say \"hi\"", "plain"].into_iter(), ';');
        assert_eq!(out, "\"a;b\";\"say \"\"hi\"\"\";plain\r\n");
        let mut out = String::new();
        push_line(&mut out, ["1,5", "x"].into_iter(), ';');
        assert_eq!(out, "1,5;x\r\n", "a comma is no separator in Turkish files");
    }

    #[test]
    fn numbers_follow_the_locale() {
        assert_eq!(number(Locale::Tr, 1234.5, 2), "1234,50");
        assert_eq!(number(Locale::En, 1234.5, 2), "1234.50");
    }
}
