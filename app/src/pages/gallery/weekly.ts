// Synthetic weekly focus data for the gallery (Step 18g-b): shaped like `week_pace`,
// `threshold_days` and `get_digest`, never real usage. Every number comes from a seeded
// generator; the scenes are 0, 2 and 8 previous weeks, a week that crossed no threshold, one
// crossed in a gap, and a stored and a recomputed summary.

import type {
  MixTrend,
  PaceWeek,
  ThresholdDays,
  ThresholdWeek,
  WeeklySummary,
  WeekPace,
  WindowRow,
} from "../../lib/ipc/bindings";

const HOUR = 3_600_000;
const DAY = 24 * HOUR;
const WEEK = 7 * DAY;
const USD = 1_000_000;
/** The demo's grid: a step every 3 hours (the backend's offsets are the readings' own). */
const STEP = 3 * HOUR;

function rng(seed: number): () => number {
  let s = seed >>> 0;
  return () => {
    s = (s * 1_664_525 + 1_013_904_223) >>> 0;
    return s / 2 ** 32;
  };
}

/** This week's start: 3 days and 5 hours ago, on the hour. */
function weekStart(now: number): number {
  return now - (now % HOUR) - 3 * DAY - 5 * HOUR;
}

/**
 * One week's whole-number step curve on the grid, used in the daytime; `null` in a night gap
 * of `gap` steps from `gapAt`, and after `until`.
 */
function curve(
  start: number,
  r: () => number,
  rate: number,
  until: number,
  gapAt = -1,
  gap = 0,
): (number | null)[] {
  let value = 0;
  const out: (number | null)[] = [];
  for (let i = 0, at = 0; at < WEEK; i++, at += STEP) {
    const hour = new Date(start + at).getHours();
    if (hour >= 9 && hour < 23) value = Math.min(100, value + rate * (0.4 + r()));
    if (at > until) out.push(null);
    else if (i >= gapAt && i < gapAt + gap) out.push(null);
    else out.push(Math.round(value));
  }
  return out;
}

function paceWeek(
  id: number,
  start: number,
  values: (number | null)[],
  nowIndex: number,
): PaceWeek {
  const known = values.filter((v): v is number => v != null);
  return {
    window_id: id,
    starts_at: start,
    resets_at: start + WEEK,
    peak_percent: known.length > 0 ? Math.max(...known) : null,
    values,
    at_now: values[nowIndex] ?? null,
  };
}

/** `previous` measured weeks before this one; one more estimated week is counted, not drawn. */
export function paceDemo(now: number, previous: number): WeekPace {
  const r = rng(41 + previous);
  const start = weekStart(now);
  const nowOffset = now - start;
  const offsets = Array.from({ length: WEEK / STEP }, (_, i) => i * STEP);
  const nowIndex = Math.floor(nowOffset / STEP);
  const current = paceWeek(950, start, curve(start, r, 2.6, nowOffset), nowIndex);
  const weeks = Array.from({ length: previous }, (_, k) => {
    const s = start - (k + 1) * WEEK;
    // The second week back has a night without readings: its line breaks there.
    const values = curve(s, r, 2.2 + r() * 1.6, WEEK, k === 1 ? 20 : -1, k === 1 ? 4 : 0);
    return paceWeek(949 - k, s, values, nowIndex);
  });
  // One line, the rest a band: the backend's `PACE_LINES` (Step 18m, G1).
  const lines = weeks.slice(0, 1);
  const older = weeks.slice(1);
  const band =
    older.length === 0
      ? null
      : {
          low: offsets.map((_, i) => {
            const v = older.map((w) => w.values[i]).filter((x): x is number => x != null);
            return v.length > 0 ? Math.min(...v) : null;
          }),
          high: offsets.map((_, i) => {
            const v = older.map((w) => w.values[i]).filter((x): x is number => x != null);
            return v.length > 0 ? Math.max(...v) : null;
          }),
          weeks: older.length,
          from: older[older.length - 1]?.starts_at ?? start,
          to: older[0]?.resets_at ?? start,
        };
  return {
    starts_at: start,
    resets_at: start + WEEK,
    now_offset: nowOffset,
    offsets,
    current,
    lines,
    band,
    unmeasured: previous > 0 ? 1 : 0,
    // A Fable limit open this week (Step 18i), climbing faster than the whole account.
    scoped: [
      {
        scope: { model: "Fable" },
        window_id: 1950,
        values: current.values.map((v) => (v == null ? null : Math.min(100, Math.round(v * 1.4)))),
        at_now: current.at_now == null ? null : Math.min(100, Math.round(current.at_now * 1.4)),
      },
    ],
    generated_at: now,
  };
}

/** Six closed weeks: one crossed nothing, one crossed 90 % in a gap; enough for typical days. */
export function thresholdsDemo(now: number): ThresholdDays {
  const start = weekStart(now);
  const week = (k: number, peak: number, crossings: [number, number, boolean][]): ThresholdWeek => {
    const s = start - (k + 1) * WEEK;
    return {
      window_id: 949 - k,
      starts_at: s,
      resets_at: s + WEEK,
      peak_percent: peak,
      crossings: crossings.map(([threshold, hours, after_gap]) => ({
        threshold,
        at: s + hours * HOUR,
        day: Math.floor(hours / 24),
        after_gap,
      })),
    };
  };
  return {
    five_hour: false,
    weeks: [
      week(0, 96, [
        [75, 74, false],
        [90, 110, false],
      ]),
      week(1, 53, []),
      week(2, 100, [
        [75, 60, false],
        [90, 99, true],
        [100, 131, false],
      ]),
      week(3, 88, [[75, 90, false]]),
      week(4, 100, [
        [75, 52, false],
        [90, 104, false],
        [100, 150, false],
      ]),
      week(5, 91, [
        [75, 80, false],
        [90, 141, false],
      ]),
    ],
    unmeasured: 1,
    typical: [
      { threshold: 75, day: 3, reached: 5 },
      { threshold: 90, day: 4, reached: 4 },
      { threshold: 100, day: 5, reached: 2 },
    ],
    generated_at: now,
  };
}

/**
 * Last week's summary, or `of` another weekly window's (a drawer's): stored when it closed, or
 * computed later from the archive. A drawer's summary repeats its window's peak and hit, so the
 * two never disagree on one screen; the hit time is the one the week table shows.
 */
export function digestDemo(
  now: number,
  recomputed: boolean,
  of?: Pick<WindowRow, "id" | "starts_at" | "resets_at" | "peak_percent" | "hit_limit">,
): WeeklySummary {
  const start = of?.starts_at ?? weekStart(now) - WEEK;
  const hit = of?.hit_limit === true;
  return {
    window_id: of?.id ?? (recomputed ? 948 : 949),
    starts_at: start,
    resets_at: of?.resets_at ?? start + WEEK,
    generated_at: recomputed ? now : start + WEEK + HOUR,
    recomputed,
    peak_percent: of?.peak_percent ?? 96,
    estimated: false,
    hit_limit: hit,
    hit_at: hit ? start + 5 * DAY + 14 * HOUR : null,
    cost: Math.round(412.37 * USD),
    scoped: [
      {
        window_id: 1949,
        scope: { model: "Fable" },
        peak_percent: 38,
        hit_limit: false,
        estimated: false,
      },
    ],
    five_hour: null,
    top_project: { project: { id: 101, name: "orbit-api" }, percent: 31.5, cost: 128 * USD },
    previous: { window_id: 948, peak_percent: 84, estimated: false, cost: Math.round(366.1 * USD) },
    basis: null,
    change: { peak_points: 12, cost_percent: 12.6, approx: false },
  };
}

/** A range with a single week: the model mix as one column. */
export function mixSingleDemo(now: number): MixTrend {
  return {
    generated_at: now,
    families: ["opus", "fable", "sonnet", null],
    weeks: [
      {
        starts_at: weekStart(now),
        total: 100 * USD,
        parts: [58, 24, 16, 2].map((v) => v * USD),
        window_id: 900,
        window_starts_at: weekStart(now) + 2 * DAY,
        window_resets_at: weekStart(now) + 9 * DAY,
      },
    ],
  };
}
