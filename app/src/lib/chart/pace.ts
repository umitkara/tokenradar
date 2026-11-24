// "This week" against the weeks before (Step 18g-b, ADR-077): `week_pace` laid out for the pace
// chart. The backend sends finished step series on one shared x axis (milliseconds from each
// week's start); these functions only order the layers, pick their weight and say which sentence
// the values support. Nothing here computes a value.

import type { PaceScoped, PaceWeek, WeekPace } from "../ipc/bindings";

export const DAY = 86_400_000;

/**
 * One drawn series. `previous` lines are told apart by weight and opacity, never by colour: the
 * colour belongs to the limit (ADR-066). `band` is the low or high edge of the older weeks.
 * `scoped` is a scoped weekly limit open now (Step 18i), in its own colour.
 */
export interface PaceLayer {
  key: string;
  role: "current" | "previous" | "low" | "high" | "scoped";
  /** Previous lines: 0 is the newest week before this one. */
  rank: number;
  values: (number | null)[];
  week: PaceWeek | null;
  scoped?: PaceScoped;
}

/** The window a layer's line belongs to (a click opens it); none for the band edges. */
export function layerWindow(layer: PaceLayer): number | null {
  return layer.week?.window_id ?? layer.scoped?.window_id ?? null;
}

/**
 * The line nearest to `value` at `index` among the drawn weeks and scoped limits: what a click
 * at that point means. `null` when no line has a value there.
 */
export function nearestLayer(
  layers: readonly PaceLayer[],
  index: number,
  value: number,
): PaceLayer | null {
  let best: PaceLayer | null = null;
  let gap = Number.POSITIVE_INFINITY;
  for (const l of layers) {
    if (l.role === "low" || l.role === "high") continue;
    const v = l.values[index];
    if (v == null) continue;
    const d = Math.abs(v - value);
    // Ties go to the later layer: the one drawn on top.
    if (d <= gap) {
      gap = d;
      best = l;
    }
  }
  return best;
}

export interface PaceLayout {
  /** The shared x: milliseconds from the week's start. */
  xs: number[];
  /** The x range's end: the week's length. */
  span: number;
  /** How far into this week now is; `null` without a weekly window. */
  now: number | null;
  /** Drawing order: band edges, previous weeks oldest first, this week last (on top). */
  layers: PaceLayer[];
}

/** Opacity of a previous week's line by rank, newest first; more than four is a band. */
export const PREVIOUS_ALPHA = [0.62, 0.46, 0.34, 0.26] as const;

export function previousAlpha(rank: number): number {
  return PREVIOUS_ALPHA[Math.min(rank, PREVIOUS_ALPHA.length - 1)] ?? 0.26;
}

/** `scoped`: draw the scoped limits too (the legend's toggle, off by default). */
export function paceLayout(p: WeekPace, scoped = false): PaceLayout {
  const layers: PaceLayer[] = [];
  if (p.band) {
    layers.push({ key: "low", role: "low", rank: 0, values: p.band.low, week: null });
    layers.push({ key: "high", role: "high", rank: 0, values: p.band.high, week: null });
  }
  for (let rank = p.lines.length - 1; rank >= 0; rank--) {
    const week = p.lines[rank];
    if (week)
      layers.push({ key: `line-${rank}`, role: "previous", rank, values: week.values, week });
  }
  if (p.current) {
    layers.push({
      key: "current",
      role: "current",
      rank: 0,
      values: p.current.values,
      week: p.current,
    });
  }
  if (scoped) {
    for (const s of p.scoped) {
      const name = s.scope.model ?? s.scope.surface ?? "";
      layers.push({
        key: `scoped-${name}`,
        role: "scoped",
        rank: 0,
        values: s.values,
        week: null,
        scoped: s,
      });
    }
  }
  const length = p.starts_at != null && p.resets_at != null ? p.resets_at - p.starts_at : 7 * DAY;
  const last = p.offsets[p.offsets.length - 1] ?? 0;
  return { xs: p.offsets, span: Math.max(length, last, DAY), now: p.now_offset, layers };
}

/** Day ticks from the week's start: 0, 24 h, … up to the week's end (exclusive). */
export function dayTicks(span: number): number[] {
  const out: number[] = [];
  for (let at = 0; at < span; at += DAY) out.push(at);
  return out;
}

/** Whether the newest previous line is the week right before this one (not an older one). */
export function isLastWeek(p: WeekPace): boolean {
  const before = p.lines[0];
  if (!before || p.starts_at == null) return false;
  // Windows touch: the previous reset is this week's start, give or take the reset's jitter.
  return Math.abs(p.starts_at - before.resets_at) < 3_600_000;
}

/**
 * The line above the chart (ADR-077):
 * - `empty`: no reading this week yet;
 * - `first`: no measured week before to compare with;
 * - `compare`: then and now, at the same point of the week;
 * - `gap`: the earlier week had no reading at this point.
 */
export type PaceSentence =
  | { kind: "empty" }
  | { kind: "first"; now: number | null }
  | { kind: "compare"; before: number; now: number; last: boolean; week: PaceWeek }
  | { kind: "gap"; now: number | null; last: boolean; week: PaceWeek };

export function paceSentence(p: WeekPace): PaceSentence {
  if (!p.current) return { kind: "empty" };
  const now = p.current.at_now;
  const before = p.lines[0];
  if (!before) return { kind: "first", now };
  const last = isLastWeek(p);
  if (before.at_now == null || now == null) return { kind: "gap", now, last, week: before };
  return { kind: "compare", before: before.at_now, now, last, week: before };
}
