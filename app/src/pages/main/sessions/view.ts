// Formatting steps of the sessions pages (Step 16a). Values come finished from the backend
// (`list_sessions`, `get_session`); these only shorten names, label models, choose which share a
// row shows and lay out the detail's chart and tables.

import { type ChartBand, timeTicks } from "../../../lib/chart/model";
import type {
  CompactMark,
  ContextPoint,
  ImpactRow,
  ModelFamily,
  SessionRow,
  SubagentRow,
  TimelineBucket,
} from "../../../lib/ipc/bindings";

/**
 * A long name shortened in the middle, so both the start and the distinguishing end stay
 * visible: `refactor the indexer … retention watermark`. Counts characters, not pixels; the cell
 * still clips with an end ellipsis if the font runs wide.
 */
export function middleEllipsis(text: string, max = 64): string {
  const chars = [...text];
  if (chars.length <= max) return text;
  const keep = max - 1;
  const head = Math.ceil(keep / 2);
  const tail = keep - head;
  return `${chars.slice(0, head).join("").trimEnd()}…${chars
    .slice(chars.length - tail)
    .join("")
    .trimStart()}`;
}

/** Claude Code's placeholder "model" for records written without an API call. */
const SYNTHETIC = "<synthetic>";

/**
 * Model ids without the placeholder (Step 18j): it costs nothing and is not a model anyone
 * chose, so lists of models leave it out.
 */
export function realModels(ids: readonly string[]): string[] {
  return ids.filter((id) => id !== SYNTHETIC);
}

/** The same for rows that carry a model id. */
export function realModelRows<T extends { model: string }>(rows: readonly T[]): T[] {
  return rows.filter((r) => r.model !== SYNTHETIC);
}

/** A model family as text: `opus` → `Opus` (the same word `modelLabel` starts with). */
export function familyLabel(family: string): string {
  return family.charAt(0).toUpperCase() + family.slice(1);
}

/**
 * A model id as a badge: `claude-opus-5-5` → `Opus 5.5`, `claude-haiku-4-5-20251001` →
 * `Haiku 4.5`. Ids that do not follow the pattern are shown without the `claude-` prefix.
 */
export function modelLabel(id: string): string {
  const name = id.replace(/^claude-/, "");
  const m = /^([a-z]+)-(\d+)(?:-(\d{1,2}))?(?:-\d{8})?$/.exec(name);
  if (!m?.[1] || !m[2]) return name;
  const family = familyLabel(m[1]);
  return `${family} ${m[2]}${m[3] ? `.${m[3]}` : ""}`;
}

/**
 * The share a row shows in its "Impact" column: the weekly limit's (always `≈`, attribution is an
 * estimate), or the 5-hour windows' when the account has no weekly share for it. `kind` names
 * which, for the column's tooltip.
 */
export function impactOf(
  row: Pick<SessionRow, "weekly_percent" | "session_percent" | "impact_basis">,
): { kind: "weekly" | "session"; percent: number; dim: boolean } | null {
  const dim = row.impact_basis?.dim ?? true;
  if (row.weekly_percent != null) return { kind: "weekly", percent: row.weekly_percent, dim };
  if (row.session_percent != null) return { kind: "session", percent: row.session_percent, dim };
  return null;
}

/** How long a session ran; `null` without both ends. */
export function durationOf(row: Pick<SessionRow, "first_ts" | "last_ts">): number | null {
  if (row.first_ts == null || row.last_ts == null) return null;
  return Math.max(0, row.last_ts - row.first_ts);
}

/** A stack of the detail's cost chart: a model family, or `other` for the rest. */
export type StackKey = "opus" | "fable" | "sonnet" | "haiku" | "other";

/**
 * Stacks in a fixed order, bottom up, each with a fixed color token: color follows the family,
 * never its rank, so Opus is the same blue on every session (validated palette, ADR-068).
 */
export const STACKS: readonly { key: StackKey; token: string }[] = [
  { key: "opus", token: "--series-2" },
  { key: "fable", token: "--series-3" },
  { key: "sonnet", token: "--series-4" },
  { key: "haiku", token: "--series-5" },
  { key: "other", token: "--text-3" },
];

export function stackOf(family: ModelFamily): StackKey {
  return family === "opus" || family === "fable" || family === "sonnet" || family === "haiku"
    ? family
    : "other";
}

export interface CostStack {
  key: StackKey;
  token: string;
  /** Model ids in this stack, most expensive first. */
  models: string[];
  /** Micro-USD per bucket, `0` where the stack was idle. */
  values: number[];
}

export interface CostChart {
  /** Bucket starts, Unix ms, oldest first. */
  xs: number[];
  /** Only the stacks with any cost, in `STACKS` order. */
  stacks: CostStack[];
  bucketMs: number;
}

/** The detail's timeline as aligned stacks: one x per bucket with any cost. */
export function costChart(timeline: readonly TimelineBucket[], bucketMs: number): CostChart {
  const xs = [...new Set(timeline.map((b) => b.at))].sort((a, b) => a - b);
  const index = new Map(xs.map((x, i) => [x, i]));
  const byKey = new Map<StackKey, { values: number[]; models: Map<string, number> }>();
  for (const b of timeline) {
    const i = index.get(b.at);
    if (i === undefined) continue;
    const key = stackOf(b.family);
    let s = byKey.get(key);
    if (!s) {
      s = { values: xs.map(() => 0), models: new Map() };
      byKey.set(key, s);
    }
    s.values[i] = (s.values[i] ?? 0) + b.cost;
    s.models.set(b.model, (s.models.get(b.model) ?? 0) + b.cost);
  }
  const stacks = STACKS.flatMap(({ key, token }) => {
    const s = byKey.get(key);
    if (!s) return [];
    const models = [...s.models.entries()]
      .sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]))
      .map(([m]) => m);
    return [{ key, token, models, values: s.values }];
  });
  return { xs, stacks, bucketMs };
}

/**
 * Background bands of the cost chart from the impact rows: each unscoped window the session
 * touched, the ones that reached their limit tinted. Weekly windows only when there is no 5-hour
 * window (the 5-hour boundaries are the finer grid).
 */
export function windowBands(impact: readonly ImpactRow[]): ChartBand[] {
  const unscoped = impact.filter((r) => r.scope == null);
  const five = unscoped.filter((r) => r.kind === "session");
  const rows = five.length > 0 ? five : unscoped.filter((r) => r.kind === "weekly_all");
  return rows
    .map((r) => ({
      from: r.starts_at,
      to: r.resets_at,
      kind: r.hit_limit ? "hit" : r.estimated ? "estimated" : "window",
    }))
    .sort((a, b) => a.from - b.from) as ChartBand[];
}

/** The impact table's order: 5-hour windows first, then weekly, then scoped; newest first. */
export function impactRows(impact: readonly ImpactRow[]): ImpactRow[] {
  const rank = (r: ImpactRow) => (r.scope != null ? 2 : r.kind === "session" ? 0 : 1);
  return [...impact].sort((a, b) => rank(a) - rank(b) || b.resets_at - a.resets_at);
}

/**
 * The cost axis: a round top at or above `max` (1, 2 or 5 times a power of ten) and its step,
 * four steps tall. `max <= 0` gives a unit axis so an empty chart still has a scale.
 */
export function costAxis(max: number): { top: number; step: number } {
  if (!(max > 0)) return { top: 4, step: 1 };
  const raw = max / 4;
  const pow = 10 ** Math.floor(Math.log10(raw));
  const step = [1, 2, 5, 10].map((m) => m * pow).find((s) => s >= raw) ?? 10 * pow;
  return { top: step * 4, step };
}

/** The highest stacked bar: the sum of all stacks per bucket. */
export function stackMax(chart: CostChart): number {
  let max = 0;
  for (let i = 0; i < chart.xs.length; i++) {
    let sum = 0;
    for (const s of chart.stacks) sum += s.values[i] ?? 0;
    max = Math.max(max, sum);
  }
  return max;
}

const MINUTE = 60_000;

/**
 * X ticks for the cost chart's span: the overview's day and hour ticks from six hours up, below
 * that whole 10, 15, 30 or 60 minutes so a short session still gets three to six labels.
 */
export function costTicks(from: number, to: number): number[] {
  const span = to - from;
  if (span >= 6 * 60 * MINUTE) return timeTicks(from, to);
  const step = ([10, 15, 30, 60].find((m) => span / (m * MINUTE) <= 6) ?? 60) * MINUTE;
  const out: number[] = [];
  const d = new Date(from);
  d.setSeconds(0, 0);
  const stepMin = step / MINUTE;
  d.setMinutes(Math.ceil(d.getMinutes() / stepMin) * stepMin);
  for (let at = d.getTime(); at <= to; at += step) if (at >= from) out.push(at);
  return out;
}

/**
 * The command that resumes a session in Claude Code (Step 18h): the id only, no folder; it must
 * run in the session's folder, which the button's tooltip says.
 */
export function resumeCommand(uuid: string): string {
  return `claude --resume ${uuid}`;
}

/**
 * The session chart's strips, top down (Step 18l, ADR-083), in px: cost bars, the context line
 * with its compaction marks, and one row per used subagent lane. The page's placeholder uses the
 * same height, so the chart loads in without moving what follows it.
 */
export const STORY = {
  padTop: 8,
  cost: 120,
  gap: 18,
  context: 64,
  lane: 6,
  laneGap: 3,
  axis: 20,
} as const;

/** Subagent lanes the strip draws: one past the highest placed lane, `0` without any. */
export function usedLanes(subagents: readonly Pick<SubagentRow, "lane">[]): number {
  let lanes = 0;
  for (const a of subagents) if (a.lane != null) lanes = Math.max(lanes, a.lane + 1);
  return lanes;
}

/** Top of the context strip and of the subagent strip, and the chart's height. */
export function storyLayout(lanes: number): { context: number; lanes: number; height: number } {
  const context = STORY.padTop + STORY.cost + STORY.gap;
  const strip = context + STORY.context + STORY.gap;
  const laneBlock = lanes > 0 ? lanes * (STORY.lane + STORY.laneGap) - STORY.laneGap : 0;
  const height = (lanes > 0 ? strip + laneBlock : strip - STORY.gap) + STORY.axis;
  return { context, lanes: strip, height };
}

/**
 * The context at a bucket: the last point at or before it. Context is a state, so a bucket
 * without a request of the main session carries the value before it (user decision, Step 18l);
 * `carried` says so. `null` before the first point.
 */
export function contextAt(
  points: readonly ContextPoint[],
  at: number,
): { tokens: number; carried: boolean } | null {
  let lo = 0;
  let hi = points.length;
  while (lo < hi) {
    const mid = (lo + hi) >> 1;
    if ((points[mid]?.at ?? 0) <= at) lo = mid + 1;
    else hi = mid;
  }
  const p = points[lo - 1];
  return p ? { tokens: p.tokens, carried: p.at !== at } : null;
}

/** The highest context the strip must fit: points and the compactions' tops. */
export function contextMax(points: readonly ContextPoint[], compacts: readonly CompactMark[]) {
  let max = 0;
  for (const p of points) max = Math.max(max, p.tokens);
  for (const c of compacts) max = Math.max(max, c.pre_tokens ?? 0);
  return max;
}

/** Compactions inside `[from, to)`. */
export function compactsIn(compacts: readonly CompactMark[], from: number, to: number) {
  return compacts.filter((c) => c.at >= from && c.at < to);
}

/** Subagents running at some point of `[from, to)`, by their first and last activity. */
export function runningIn<T extends Pick<SubagentRow, "first_ts" | "last_ts">>(
  subagents: readonly T[],
  from: number,
  to: number,
): T[] {
  return subagents.filter(
    (a) => a.first_ts != null && a.last_ts != null && a.first_ts < to && a.last_ts >= from,
  );
}

/**
 * Arguments of `chart-axis-count`: the unit, and one decimal only when the step is not whole
 * ("200K", "2.5M"), so axis labels do not read "200.0K".
 */
export function axisCount(v: number): { unit: string; n: number; d: number } {
  const abs = Math.abs(v);
  const [unit, scale] =
    abs >= 1e9 ? ["b", 1e9] : abs >= 1e6 ? ["m", 1e6] : abs >= 1e4 ? ["k", 1e3] : ["one", 1];
  const n = v / (scale as number);
  return { unit: unit as string, n, d: Math.round(n * 10) % 10 === 0 ? 0 : 1 };
}
