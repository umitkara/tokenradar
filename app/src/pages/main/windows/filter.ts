// The windows and patterns pages' filters in the URL fragment (Step 17a): `#windows?tab=list
// &range=all`, `#patterns?range=4w&metric=percent`. Same rules as the sessions list
// (`sessions/filter.ts`): only non-default values are written, in a fixed order, and anything
// unreadable falls back to its default.
//
// "This week", "4 weeks" and "12 weeks" are aligned to the weekly limit's windows (Step 18g-b,
// ADR-077): the backend's `week_range(n)` is this week and the n−1 closed ones before it. The
// URL keeps the same words (`range=4w`), so an old link still opens; only its span is aligned.

import {
  commands,
  type ExportRequest,
  type HeatMetric,
  type LimitRef,
  type TimeRange,
  type WeekSlot,
} from "../../../lib/ipc/bindings";
import { inTauri } from "../../../lib/ipc/runtime";
import {
  DEFAULT_QUERY,
  day,
  formatDay,
  localDay,
  oneOf,
  queryText,
  toQuery,
} from "../sessions/filter";

export type SpanPreset = "week" | "4w" | "12w" | "all" | "custom";
export const SPAN_PRESETS: readonly SpanPreset[] = ["week", "4w", "12w", "all", "custom"];

/** Weeks of a week-aligned preset. */
const WEEKS: Partial<Record<SpanPreset, number>> = { week: 1, "4w": 4, "12w": 12 };

export interface SpanQuery {
  range: SpanPreset;
  /** Local days `YYYY-MM-DD`, both inclusive; only with `range: "custom"`. */
  from: string | null;
  to: string | null;
}

const DAY_MS = 86_400_000;

/**
 * The range without asking the backend: week presets as whole 7-day spans back from `now`.
 * The fallback of `resolveSpan` (no backend, or `week_range` failed); "all" starts at the epoch.
 */
export function spanRange(q: SpanQuery, now: Date): TimeRange {
  const end = now.getTime();
  switch (q.range) {
    case "week":
      return { from: end - 7 * DAY_MS, to: end };
    case "4w":
      return { from: end - 28 * DAY_MS, to: end };
    case "12w":
      return { from: end - 84 * DAY_MS, to: end };
    case "custom": {
      const from = q.from ? localDay(q.from) : null;
      const to = q.to ? localDay(q.to) : null;
      if (from && to) {
        to.setDate(to.getDate() + 1);
        return { from: from.getTime(), to: to.getTime() };
      }
      return { from: 0, to: end };
    }
    case "all":
      return { from: 0, to: end };
  }
}

/** The range a page queries: week presets aligned to the weekly windows by the backend. */
export async function resolveSpan(q: SpanQuery, now: Date): Promise<TimeRange> {
  const weeks = WEEKS[q.range];
  if (weeks != null && inTauri()) {
    const r = await commands.weekRange(weeks);
    if (r.status === "ok") return r.data;
  }
  return spanRange(q, now);
}

export function parseSpan(p: URLSearchParams, fallback: SpanPreset): SpanQuery {
  const range = oneOf(p.get("range"), SPAN_PRESETS) ?? fallback;
  const from = range === "custom" ? day(p.get("from")) : null;
  const to = range === "custom" ? day(p.get("to")) : null;
  const days = from != null && to != null ? [from, to].sort() : null;
  return {
    range: range === "custom" && days == null ? fallback : range,
    from: days?.[0] ?? null,
    to: days?.[1] ?? null,
  };
}

export function writeSpan(p: URLSearchParams, q: SpanQuery, fallback: SpanPreset) {
  const custom = q.range === "custom" && q.from != null && q.to != null;
  if (q.range !== fallback && (q.range !== "custom" || custom)) p.set("range", q.range);
  if (custom && q.from && q.to) {
    p.set("from", q.from);
    p.set("to", q.to);
  }
}

/** A custom range's starting days when the user switches to it: the last four weeks. */
export function customDefault(q: SpanQuery, now: Date): Pick<SpanQuery, "from" | "to"> {
  const start = new Date(now);
  start.setDate(now.getDate() - 27);
  return { from: q.from ?? formatDay(start), to: q.to ?? formatDay(now) };
}

export type WindowsTab = "weeks" | "strip" | "list";
export const WINDOWS_TABS: readonly WindowsTab[] = ["weeks", "strip", "list"];

export interface WindowsQuery extends SpanQuery {
  tab: WindowsTab;
  /**
   * The list tab's limit (Step 18i): `session`, `weekly`, or a scoped weekly limit as its
   * scope (`model:Fable`, `surface:…`); `null` for every limit. The other tabs ignore it.
   */
  limit: string | null;
}

export const DEFAULT_WINDOWS_QUERY: WindowsQuery = {
  tab: "weeks",
  range: "12w",
  from: null,
  to: null,
  limit: null,
};

const SCOPE_RE = /^(model|surface):[^\s].{0,63}$/;

/** A limit's key in the URL; `null` for kinds the filter does not offer. */
export function limitKey(l: LimitRef): string | null {
  if (l.kind === "session") return "session";
  if (l.kind === "weekly_all" && l.scope == null) return "weekly";
  if (l.kind === "weekly_scoped" && l.scope) {
    return l.scope.model != null ? `model:${l.scope.model}` : `surface:${l.scope.surface}`;
  }
  return null;
}

/** The limit a URL key names; `null` for every limit (or an unreadable key). */
export function limitOf(key: string | null): LimitRef | null {
  if (key === "session") return { kind: "session", scope: null };
  if (key === "weekly") return { kind: "weekly_all", scope: null };
  if (key == null || !SCOPE_RE.test(key)) return null;
  const at = key.indexOf(":");
  const name = key.slice(at + 1);
  const scope = key.startsWith("model:") ? { model: name } : { surface: name };
  return { kind: "weekly_scoped", scope };
}

export function parseWindowsQuery(text: string): WindowsQuery {
  const p = new URLSearchParams(text);
  const raw = p.get("limit");
  return {
    ...parseSpan(p, DEFAULT_WINDOWS_QUERY.range),
    tab: oneOf(p.get("tab"), WINDOWS_TABS) ?? DEFAULT_WINDOWS_QUERY.tab,
    limit: limitOf(raw) ? raw : null,
  };
}

export function toWindowsQuery(q: WindowsQuery): string {
  const p = new URLSearchParams();
  if (q.tab !== DEFAULT_WINDOWS_QUERY.tab) p.set("tab", q.tab);
  writeSpan(p, q, DEFAULT_WINDOWS_QUERY.range);
  if (q.limit != null && limitOf(q.limit)) p.set("limit", q.limit);
  return queryText(p);
}

/**
 * What "Export…" writes on the windows page, following the tab (Step 18i, ADR-079): the weekly
 * cycles, the 5-hour windows of the strip, or the list with its limit.
 */
export function windowsExport(q: WindowsQuery, range: TimeRange): ExportRequest {
  switch (q.tab) {
    case "weeks":
      return { kind: "weeks", range };
    case "strip":
      return { kind: "windows", range, limit: { kind: "session", scope: null } };
    case "list":
      return { kind: "windows", range, limit: limitOf(q.limit) };
  }
}

export const HEAT_METRICS: readonly HeatMetric[] = ["percent", "cost", "tokens"];

/** The model mix as shares of each week (default) or as the weeks' cost (Step 18i). */
export type MixScale = "share" | "cost";
export const MIX_SCALES: readonly MixScale[] = ["share", "cost"];

export interface PatternsQuery extends SpanQuery {
  metric: HeatMetric;
  mix: MixScale;
}

export const DEFAULT_PATTERNS_QUERY: PatternsQuery = {
  range: "12w",
  from: null,
  to: null,
  metric: "cost",
  mix: "share",
};

export function parsePatternsQuery(text: string): PatternsQuery {
  const p = new URLSearchParams(text);
  return {
    ...parseSpan(p, DEFAULT_PATTERNS_QUERY.range),
    metric: oneOf(p.get("metric"), HEAT_METRICS) ?? DEFAULT_PATTERNS_QUERY.metric,
    mix: oneOf(p.get("mix"), MIX_SCALES) ?? DEFAULT_PATTERNS_QUERY.mix,
  };
}

export function toPatternsQuery(q: PatternsQuery): string {
  const p = new URLSearchParams();
  writeSpan(p, q, DEFAULT_PATTERNS_QUERY.range);
  if (q.metric !== DEFAULT_PATTERNS_QUERY.metric) p.set("metric", q.metric);
  if (q.mix !== DEFAULT_PATTERNS_QUERY.mix) p.set("mix", q.mix);
  return queryText(p);
}

/**
 * The sessions list behind a heat map cell (Step 18i, ADR-079): the same span and the cell's
 * week-day and hour, sorted by cost. Week presets start at the aligned span's start (`since`),
 * a custom span keeps its days, "all" is all time.
 */
export function heatSessionsQuery(q: SpanQuery, range: TimeRange | null, slot: WeekSlot): string {
  const base = { ...DEFAULT_QUERY, sort: "cost" as const, slot };
  switch (q.range) {
    case "custom":
      return toQuery({ ...base, range: "custom", from: q.from, to: q.to });
    case "all":
      return toQuery({ ...base, range: "all" });
    default: {
      const at = range?.from ?? null;
      return at != null && at > 0
        ? toQuery({ ...base, range: "since", at: Math.floor(at) })
        : toQuery({ ...base, range: "all" });
    }
  }
}
