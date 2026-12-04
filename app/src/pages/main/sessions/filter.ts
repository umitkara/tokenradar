// The sessions list's filters and their place in the URL fragment (Step 16a): `#sessions?range=7d
// &project=12&model=opus&live=1&q=text&sort=cost&dir=asc`. Kept in the fragment so back and forward step
// through filter changes and a link reopens the same list. Only non-default values are written,
// in a fixed order, so the same filters always give the same text. Unknown or malformed values
// fall back to their default instead of failing.

import type {
  BranchFilter,
  ModelFamily,
  SessionFilter,
  SessionOrder,
  SessionSort,
  SortDir,
  TimeRange,
  WeekSlot,
} from "../../../lib/ipc/bindings";

/**
 * `since`: from an exact moment (`at`, Unix ms) until now. Only links set it ("All sessions" of
 * the week starts at the weekly reset, mid-day, Step 18e); it has no button of its own.
 */
export type RangePreset = "today" | "7d" | "30d" | "all" | "custom" | "since";

/** The presets a person picks from, in order. */
export const RANGE_PRESETS: readonly RangePreset[] = ["today", "7d", "30d", "all", "custom"];
const READABLE_RANGES: readonly RangePreset[] = [...RANGE_PRESETS, "since"];
/** The sorts the list offers (Step 18h: "started" gave way to "duration"; start is in the tooltip). */
export const SORTS: readonly SessionSort[] = [
  "last_active",
  "duration",
  "cost",
  "tokens",
  "impact",
];
/** The families a person can pick; `synthetic` and `unknown` are not models one works with. */
export const FAMILIES: readonly ModelFamily[] = ["fable", "mythos", "opus", "sonnet", "haiku"];

export interface SessionQuery extends RangeQuery {
  project: number | null;
  family: ModelFamily | null;
  live: boolean;
  /** Search text as typed (trimmed when queried). */
  q: string;
  sort: SessionSort;
  /** `asc` is written as `dir=asc`; the default is descending (Step 18h). */
  dir: SortDir;
  /**
   * A local week-day and hour (`slot=0-14`: Monday 14:00, Monday-zero), set by a heat map cell
   * (Step 18i, ADR-079): only usage in that hour counts, so the list adds up to the cell. The
   * weekly share cannot be split by hour, so the impact column and sort are hidden with it.
   */
  slot: WeekSlot | null;
  /**
   * The main session's last seen git branch, exact (Step 18l, ADR-083): `branch=<name>`, or
   * `branch=-` for "no branch" (none recorded, or `HEAD`; git does not allow `-` as a name).
   */
  branch: BranchFilter | null;
  /**
   * A bar of a project's activity chart (Step 18l): `span=<from>-<to>`, Unix ms, as the core
   * sent the bar. Only usage in it counts, so, as with `slot`, impact is hidden.
   */
  span: TimeRange | null;
}

export const DEFAULT_QUERY: SessionQuery = {
  range: "30d",
  from: null,
  to: null,
  at: null,
  project: null,
  family: null,
  live: false,
  q: "",
  sort: "last_active",
  dir: "desc",
  slot: null,
  branch: null,
  span: null,
};

const DAY_MS = 86_400_000;
const DAY_RE = /^\d{4}-\d{2}-\d{2}$/;

export function day(s: string | null): string | null {
  if (s == null || !DAY_RE.test(s)) return null;
  const d = localDay(s);
  return d && formatDay(d) === s ? s : null;
}

/** `YYYY-MM-DD` → local midnight of that day; `null` when it is not a real date. */
export function localDay(s: string): Date | null {
  const [y, m, d] = s.split("-").map(Number);
  if (!y || !m || !d) return null;
  const date = new Date(y, m - 1, d);
  return Number.isNaN(date.getTime()) ? null : date;
}

export function formatDay(d: Date): string {
  const p = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}`;
}

export function oneOf<T extends string>(value: string | null, allowed: readonly T[]): T | null {
  return value != null && (allowed as readonly string[]).includes(value) ? (value as T) : null;
}

/** The fragment's query text (without `?`) → filters; anything unreadable is the default. */
export function parseQuery(text: string): SessionQuery {
  const p = new URLSearchParams(text);
  const project = Number(p.get("project"));
  return {
    ...parseRange(p, DEFAULT_QUERY.range),
    project: Number.isSafeInteger(project) && project > 0 ? project : null,
    family: oneOf(p.get("model"), FAMILIES),
    live: p.get("live") === "1",
    q: p.get("q") ?? "",
    sort: oneOf(p.get("sort"), SORTS) ?? DEFAULT_QUERY.sort,
    dir: parseDir(p),
    slot: parseSlot(p.get("slot")),
    branch: parseBranch(p.get("branch")),
    span: parseSpan(p.get("span")),
  };
}

/** `-` is "no branch", any other non-empty text a branch name (case kept). */
export function parseBranch(raw: string | null): BranchFilter | null {
  if (raw == null || raw === "") return null;
  return raw === "-" ? { kind: "no_branch" } : { kind: "named", name: raw };
}

export function branchText(b: BranchFilter): string {
  return b.kind === "no_branch" ? "-" : b.name;
}

/** `"<from>-<to>"`, whole Unix ms, `from < to`; anything else is no span. */
export function parseSpan(raw: string | null): TimeRange | null {
  const m = raw != null ? /^(\d{1,15})-(\d{1,15})$/.exec(raw) : null;
  if (!m) return null;
  const from = Number(m[1]);
  const to = Number(m[2]);
  return from < to ? { from, to } : null;
}

export function spanText(span: TimeRange): string {
  return `${Math.floor(span.from)}-${Math.floor(span.to)}`;
}

/**
 * Whether the list shows the impact column and sort: not under a slot or a span, whose usage
 * is a part of each session's and cannot carry its weekly share (the core's `shows_impact`).
 */
export function showsImpact(f: Pick<SessionQuery, "slot" | "span">): boolean {
  return f.slot == null && f.span == null;
}

/**
 * `"<weekday>-<hour>"`, Monday-zero, local time: a heat map cell. A bare `"<hour>"` is that hour
 * on every day, a bar of the time-of-day chart (Step 18m). Anything else is no slot.
 */
export function parseSlot(raw: string | null): WeekSlot | null {
  const m = raw != null ? /^(?:([0-6])-)?(\d{1,2})$/.exec(raw) : null;
  const hour = m ? Number(m[2]) : 24;
  if (!m || hour >= 24) return null;
  return { weekday: m[1] != null ? Number(m[1]) : null, hour };
}

export function slotText(slot: WeekSlot): string {
  return slot.weekday != null ? `${slot.weekday}-${slot.hour}` : String(slot.hour);
}

/** `dir=asc` → ascending; anything else is the default, descending. */
export function parseDir(p: URLSearchParams): SortDir {
  return p.get("dir") === "asc" ? "asc" : "desc";
}

/**
 * A click on a sortable column's header: the column already sorted flips its direction, another
 * one starts descending (most, longest, latest first).
 */
export function nextSort<S extends string>(
  current: { sort: S; dir: SortDir },
  by: S,
): { sort: S; dir: SortDir } {
  if (current.sort !== by) return { sort: by, dir: "desc" };
  return { sort: by, dir: current.dir === "desc" ? "asc" : "desc" };
}

/** The sort a list can offer: no impact with a slot or a span (it is hidden). */
export function sortsFor(f: Pick<SessionQuery, "slot" | "span">): readonly SessionSort[] {
  return showsImpact(f) ? SORTS : SORTS.filter((s) => s !== "impact");
}

/** The order asked of the backend; a hidden impact sort falls back to cost. */
export function toOrder(f: SessionQuery): SessionOrder {
  return { by: !showsImpact(f) && f.sort === "impact" ? "cost" : f.sort, dir: f.dir };
}

/** Filters → the fragment's query text, defaults left out; `""` for the default list. */
export function toQuery(f: SessionQuery): string {
  const p = new URLSearchParams();
  writeRange(p, f, DEFAULT_QUERY.range);
  if (f.project != null) p.set("project", String(f.project));
  if (f.family != null) p.set("model", f.family);
  if (f.live) p.set("live", "1");
  if (f.slot) p.set("slot", slotText(f.slot));
  if (f.branch) p.set("branch", branchText(f.branch));
  if (f.span) p.set("span", spanText(f.span));
  if (f.q.trim() !== "") p.set("q", f.q);
  if (f.sort !== DEFAULT_QUERY.sort) p.set("sort", f.sort);
  if (f.dir === "asc") p.set("dir", "asc");
  return queryText(p);
}

/** URLSearchParams writes spaces as `+`; `%20` reads the same and survives copy and paste. */
export function queryText(p: URLSearchParams): string {
  return p.toString().replace(/\+/g, "%20");
}

/** A range preset and its custom days, as the sessions and projects lists keep them. */
export interface RangeQuery {
  range: RangePreset;
  /** Local calendar days `YYYY-MM-DD`, both inclusive; only with `range: "custom"`. */
  from: string | null;
  to: string | null;
  /** Unix ms; only with `range: "since"`. */
  at: number | null;
}

/** The query text of a list that starts at `at` (Unix ms), for a link. */
export function sinceQuery(at: number): string {
  return `range=since&at=${Math.floor(at)}`;
}

/**
 * The backend range for `now`: presets count back from now ("today" from local midnight), a
 * custom range covers its local days whole; `null` for all time.
 */
export function rangeFilter(f: RangeQuery, now: Date): TimeRange | null {
  const end = now.getTime();
  switch (f.range) {
    case "today": {
      const start = new Date(now);
      start.setHours(0, 0, 0, 0);
      return { from: start.getTime(), to: end };
    }
    case "7d":
      return { from: end - 7 * DAY_MS, to: end };
    case "30d":
      return { from: end - 30 * DAY_MS, to: end };
    case "custom": {
      const from = f.from ? localDay(f.from) : null;
      const to = f.to ? localDay(f.to) : null;
      if (!from || !to) return null;
      // The day after `to`, at local midnight (`setDate` keeps it across DST changes).
      to.setDate(to.getDate() + 1);
      return { from: from.getTime(), to: to.getTime() };
    }
    case "since":
      return f.at != null ? { from: f.at, to: Math.max(end, f.at) } : null;
    case "all":
      return null;
  }
}

/** Reads `range`, `from`, `to` and `at`; a custom range needs both days, earlier first, and a
 * `since` range a positive whole `at`. */
export function parseRange(p: URLSearchParams, fallback: RangePreset): RangeQuery {
  const range = oneOf(p.get("range"), READABLE_RANGES) ?? fallback;
  const from = range === "custom" ? day(p.get("from")) : null;
  const to = range === "custom" ? day(p.get("to")) : null;
  // ISO days compare as text.
  const days = from != null && to != null ? [from, to].sort() : null;
  const raw = p.get("at");
  const at = range === "since" && raw != null && /^\d{1,15}$/.test(raw) ? Number(raw) : null;
  const usable = (range !== "custom" || days != null) && (range !== "since" || (at ?? 0) > 0);
  return {
    range: usable ? range : fallback,
    from: days?.[0] ?? null,
    to: days?.[1] ?? null,
    at: usable && range === "since" ? at : null,
  };
}

/** Writes `range`, `from`, `to` and `at` unless the range is `fallback`. */
export function writeRange(p: URLSearchParams, f: RangeQuery, fallback: RangePreset) {
  const custom = f.range === "custom" && f.from != null && f.to != null;
  const since = f.range === "since" && f.at != null;
  const complete = (f.range !== "custom" || custom) && (f.range !== "since" || since);
  if (f.range !== fallback && complete) p.set("range", f.range);
  if (custom && f.from && f.to) {
    p.set("from", f.from);
    p.set("to", f.to);
  }
  if (since && f.at != null) p.set("at", String(f.at));
}

/** The backend filter for `now`. `locked` pins the project (a project's detail). */
export function toFilter(f: SessionQuery, now: Date, locked: number | null = null): SessionFilter {
  const search = f.q.trim();
  return {
    range: rangeFilter(f, now),
    project: locked ?? f.project,
    family: f.family,
    live_only: f.live,
    search: search === "" ? null : search,
    slot: f.slot,
    branch: f.branch,
    span: f.span,
  };
}

/**
 * The sessions behind a stretch of time (Step 18m): all time, cut to `span`, by cost. The list's
 * summary then adds up to the cost the chart or panel showed.
 */
export function spanSessionsQuery(span: TimeRange): string {
  return toQuery({ ...DEFAULT_QUERY, range: "all", sort: "cost", span });
}

/**
 * The list's last query text, so "Back to sessions" from a detail returns to the same filters
 * even when the detail was opened by a link rather than from the list.
 */
export const listMemory = { query: "" };

/**
 * A span's chip text: its local day ("Nov 30, 2026"), or its days for a weekly bar
 * ("Nov 24 – 30, 2026"). The span's end is exclusive, so the last day is the one before it.
 * A span that does not run midnight to midnight (an explained range, Step 18m) shows its times:
 * "Dec 4, 2026, 10:00 – 13:30".
 */
export function spanLabel(loc: string, span: TimeRange, hour12?: boolean): string {
  if (!atMidnight(span.from) || !atMidnight(span.to)) {
    const timed = new Intl.DateTimeFormat(loc, { dateStyle: "medium", timeStyle: "short", hour12 });
    return timed.formatRange(span.from, span.to);
  }
  const f = new Intl.DateTimeFormat(loc, { dateStyle: "medium" });
  const last = Math.max(span.from, span.to - 1);
  const one = f.format(span.from) === f.format(last);
  return one ? f.format(span.from) : f.formatRange(span.from, last);
}

function atMidnight(ms: number): boolean {
  const d = new Date(ms);
  return d.getHours() === 0 && d.getMinutes() === 0 && d.getSeconds() === 0;
}
