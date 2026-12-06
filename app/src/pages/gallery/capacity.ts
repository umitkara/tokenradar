// Synthetic capacity histories and week breakdowns for the gallery (Step 18n): shaped like
// `capacity_history`, `capacity_limits` and `week_breakdown`, never real usage. The scenes are
// the weekly limit (unchanged, older weeks estimated), the 5-hour limit after a 20 % step
// (narrowed), light use (pooled), and no calibration over mixed models (can't tell).

import type {
  CapacityBand,
  CapacityHistory,
  CapacityLimit,
  CapacityPeriod,
  CapacityVerdict,
  LimitRef,
  WeekBreakdown,
} from "../../lib/ipc/bindings";

const HOUR = 3_600_000;
const DAY = 24 * HOUR;
const WEEK = 7 * DAY;

const WEEKLY: LimitRef = { kind: "weekly_all", scope: null };
const FIVE: LimitRef = { kind: "session", scope: null };
const FABLE: LimitRef = { kind: "weekly_scoped", scope: { model: "Fable" } };

export const capacityLimitsDemo: CapacityLimit[] = [
  { limit: WEEKLY, retired: false },
  { limit: FABLE, retired: false },
  { limit: FIVE, retired: false },
];

/** The current week's start: 3 days and 5 hours ago, on the hour. */
function weekStart(now: number): number {
  return now - (now % HOUR) - 3 * DAY - 5 * HOUR;
}

function band(value: number, spread: number): CapacityBand {
  return { value, low: value * (1 - spread), high: value * (1 + spread) };
}

type Kind = CapacityPeriod["status"];

/** `n` periods ending with the open one; `value(i)` gives each measured capacity. */
function periods(
  now: number,
  n: number,
  status: (i: number) => Kind,
  value: (i: number) => number,
  extra: (i: number) => Partial<CapacityPeriod> = () => ({}),
): CapacityPeriod[] {
  const open = weekStart(now);
  return Array.from({ length: n }, (_, i) => {
    const starts = open - (n - 1 - i) * WEEK;
    const s = status(i);
    const measured = s === "measured";
    return {
      starts_at: starts,
      ends_at: starts + WEEK,
      open: i === n - 1,
      status: s,
      capacity: measured ? band(value(i), 0.03) : null,
      points: s === "estimated" || s === "empty" ? null : measured ? 40 + ((i * 7) % 30) : 12,
      days: measured ? 6 : s === "thin" ? 2 : 0,
      source: s === "estimated" || s === "empty" ? null : "statusline",
      other_surfaces: null,
      plan_changed: false,
      ...extra(i),
    };
  });
}

function verdict(
  ps: CapacityPeriod[],
  v: Partial<CapacityVerdict> & Pick<CapacityVerdict, "verdict">,
  pooled = false,
): CapacityVerdict {
  // The last closed period is judged unless the open one already measured.
  const last = ps.length - 1;
  const subjectAt = ps[last]?.status === "measured" ? last : last - 1;
  const from = pooled ? Math.max(0, subjectAt - 3) : subjectAt;
  return {
    reason: null,
    change: null,
    pooled,
    subject: ps[subjectAt]?.capacity ?? null,
    reference: null,
    subject_from: ps[from]?.starts_at ?? null,
    subject_to: ps[subjectAt]?.ends_at ?? null,
    reference_periods: 4,
    ...v,
  };
}

function history(
  limit: LimitRef,
  ps: CapacityPeriod[],
  v: CapacityVerdict,
  more: Partial<CapacityHistory> = {},
): CapacityHistory {
  return {
    limit,
    periods: ps,
    verdict: v,
    retired: false,
    alpha: "own",
    surfaces_known: limit.kind === "weekly_all",
    generated_at: Date.now(),
    ...more,
  };
}

/** Twelve weeks: the oldest six estimated, the rest flat within a few percent; open week thin. */
export function capacityWeeklyDemo(now: number): CapacityHistory {
  const wobble = [0, 0, 0, 0, 0, 0, 4.1, 4.3, 4.0, 4.2, 4.15, 0];
  const ps = periods(
    now,
    12,
    (i) => (i < 6 ? "estimated" : i === 11 ? "thin" : "measured"),
    (i) => wobble[i] ?? 4,
    (i) => (i === 9 ? { other_surfaces: 7 } : {}),
  );
  return history(
    WEEKLY,
    ps,
    verdict(ps, { verdict: "unchanged", change: 0.012, reference: band(4.15, 0.02) }),
  );
}

/** The 5-hour limit: four weeks near 1.0, then a 20 % step down. */
export function capacityFiveDemo(now: number): CapacityHistory {
  const values = [1.02, 0.99, 1.01, 1.0, 0.8, 0.79];
  const ps = periods(
    now,
    6,
    () => "measured",
    (i) => values[i] ?? 1,
  );
  return history(
    FIVE,
    ps,
    verdict(ps, { verdict: "narrowed", change: -0.21, reference: band(1.005, 0.02) }),
    { alpha: "weekly" },
  );
}

/** Light use: no week reaches 20 points, the last four pooled against the four before. */
export function capacityPooledDemo(now: number): CapacityHistory {
  const ps = periods(
    now,
    9,
    () => "thin",
    () => 4,
  );
  return history(
    WEEKLY,
    ps,
    verdict(
      ps,
      {
        verdict: "unchanged",
        change: -0.04,
        subject: band(4.0, 0.06),
        reference: band(4.17, 0.06),
      },
      true,
    ),
  );
}

/** No calibration, usage over several models: periods measured, but no verdict. */
export function capacityUnknownDemo(now: number): CapacityHistory {
  const values = [3.1, 3.6, 3.3, 3.9, 3.4];
  const ps = periods(
    now,
    5,
    (i) => (i === 4 ? "empty" : "measured"),
    (i) => values[i] ?? 3,
    (i) => (i === 2 ? { plan_changed: true } : {}),
  );
  return history(
    WEEKLY,
    ps,
    verdict(ps, { verdict: "unknown", reason: "no_calibration", change: 0.12 }),
    { alpha: "equal" },
  );
}

/** A closed week against the one before: token mix and volume up, model mix down. */
export function weekWhyDemo(windowId: number, from: number): WeekBreakdown {
  return {
    window_id: windowId,
    limit: WEEKLY,
    compared: "previous",
    status: "ready",
    subject: {
      from,
      to: from + WEEK,
      weeks: 1,
      points: 71,
      messages: 1_640,
      active_ms: 31 * HOUR,
      subagent_messages: 210,
      estimated: false,
    },
    reference: {
      from: from - WEEK,
      to: from,
      weeks: 1,
      points: 57,
      messages: 1_480,
      active_ms: 28 * HOUR,
      subagent_messages: 150,
      estimated: false,
    },
    change: 14,
    rings: [
      { ring: "capacity", before: 4.18, after: 4.1, points: 1.3 },
      { ring: "model_mix", before: 1.42, after: 1.37, points: -2.3 },
      { ring: "token_mix", before: 3.1, after: 3.52, points: 8.1 },
      { ring: "tokens_per_message", before: 61_000, after: 64_500, points: 3.6 },
      { ring: "volume", before: 1_480, after: 1_640, points: 3.3 },
    ],
    tokens: [
      { kind: "input", before: 0.06, after: 0.05, points: -0.1 },
      { kind: "output", before: 0.55, after: 0.62, points: 1.4 },
      { kind: "cache_read", before: 0.98, after: 1.04, points: 1.2 },
      { kind: "cache_write5m", before: 0.31, after: 0.29, points: -0.4 },
      { kind: "cache_write1h", before: 1.2, after: 1.52, points: 6.0 },
      { kind: "other", before: 0, after: 0, points: 0 },
    ],
    capacity_measured: true,
    counterfactual: { family: "fable", share: 0.24, messages: 180, points: -9.4 },
    generated_at: Date.now(),
  };
}

/** The same week against an estimated one: capacity without a number. */
export function weekWhyEstimatedDemo(windowId: number, from: number): WeekBreakdown {
  const d = weekWhyDemo(windowId, from);
  return {
    ...d,
    reference: d.reference ? { ...d.reference, estimated: true } : null,
    capacity_measured: false,
    counterfactual: null,
  };
}

/** An open week two days in. */
export function weekWhyEarlyDemo(windowId: number, from: number): WeekBreakdown {
  return {
    ...weekWhyDemo(windowId, from),
    compared: "same_moment",
    status: "early",
    change: null,
    rings: [],
    tokens: [],
    counterfactual: null,
  };
}
