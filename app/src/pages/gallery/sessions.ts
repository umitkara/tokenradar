// Synthetic sessions for the gallery (Step 16a): shaped like `list_sessions` and `get_session`,
// never real usage. Screenshots and the 10,000-row frame-time measurement come from here, so
// names, folders and amounts are made up.

import type {
  CompactMark,
  ContextPoint,
  ImpactRow,
  SessionDetail,
  SessionRow,
  SessionTotals,
  TimelineBucket,
} from "../../lib/ipc/bindings";

const MINUTE = 60_000;
const HOUR = 60 * MINUTE;
const USD = 1_000_000;

const TITLES = [
  "Refactor the indexer's chunk coordinator",
  "Add keyset paging to the project list",
  "Fix flaky watcher test on network drives",
  "Write the calibration notes for the weekly window and explain why the proportional split is approximate",
  "Tray icon contrast in high-contrast mode",
  "Bump uPlot and check the bundle size",
  "Investigate slow cold start on Windows 10",
  "Sketch the statusline bridge install flow",
];
const PROJECTS = [
  { id: 1, name: "orbit-api" },
  { id: 2, name: "lumen-web" },
  { id: 3, name: "field-notes" },
  { id: 4, name: "kestrel" },
];
const MODELS = [
  ["claude-opus-5-5"],
  ["claude-opus-5-5", "claude-haiku-4-5-20251001"],
  ["claude-sonnet-5-5"],
  ["claude-fable-5-2", "claude-opus-5-5", "claude-haiku-4-5-20251001"],
];

/** A deterministic pseudo-random sequence, so every render shows the same rows. */
function rng(seed: number): () => number {
  let s = seed >>> 0;
  return () => {
    s = (s * 1_664_525 + 1_013_904_223) >>> 0;
    return s / 2 ** 32;
  };
}

export function sessionsDemo(now: number, count = 40): SessionRow[] {
  const r = rng(16);
  const rows: SessionRow[] = [];
  let last = now - 4 * MINUTE;
  for (let i = 0; i < count; i++) {
    const length = (10 + r() * 240) * MINUTE;
    const first = last - length;
    const cost = Math.round((0.2 + r() * r() * 30) * USD);
    const fallback = i % 13 === 7;
    const project = PROJECTS[i % PROJECTS.length] ?? null;
    rows.push({
      id: 1000 + i,
      uuid: `00000000-0000-4000-8000-${String(i).padStart(12, "0")}`,
      name: fallback
        ? { text: `${project?.name ?? "?"} · 0000${String(i).padStart(4, "0")}`, fallback: true }
        : { text: TITLES[i % TITLES.length] ?? "", fallback: false },
      project,
      first_ts: first,
      last_ts: last,
      live: i < 2,
      models: MODELS[i % MODELS.length] ?? [],
      cost,
      tokens: {
        input: Math.round(cost / 40),
        output: Math.round(cost / 12),
        cache_read: Math.round(cost * 1.8),
        cache_write: Math.round(cost / 6),
      },
      subagents: i % 3 === 0 ? Math.round(r() * 6) : 0,
      // Active time is at most the span, in whole 5-minute buckets.
      active_ms: Math.max(1, Math.round((length * (0.3 + 0.6 * r())) / (5 * MINUTE))) * 5 * MINUTE,
      requests: Math.max(1, Math.round(cost / (0.09 * USD))),
      weekly_percent: i % 9 === 4 ? null : Math.round((cost / USD) * 0.6 * 10) / 10,
      session_percent: null,
      impact_basis: {
        method: "proportional",
        confidence: i % 4 === 0 ? 0.42 : 0.81,
        approx: true,
        dim: i % 4 === 0,
        stale: false,
      },
      transcript_deleted: i % 11 === 10,
    });
    last = first - (5 + r() * 600) * MINUTE;
  }
  return rows;
}

export function sessionDetailDemo(now: number): SessionDetail {
  const start = now - 3.2 * HOUR;
  const bucket = 5 * MINUTE;
  const r = rng(5);
  const timeline: TimelineBucket[] = [];
  // The main session's context grows with each bucket and drops at each compaction (Step 18l):
  // automatic above 130k, one manual /compact after the pause. No draws from `r`, so the costs
  // stay what they were.
  const context: ContextPoint[] = [];
  const compacts: CompactMark[] = [];
  let tokens = 42_000;
  let manualDone = false;
  for (let at = start - (start % bucket); at < now; at += bucket) {
    // A lunch-sized pause in the middle.
    if (at > start + 1.3 * HOUR && at < start + 1.8 * HOUR) continue;
    if (!manualDone && at > start + 1.8 * HOUR) {
      manualDone = true;
      compacts.push({ at: at + 90_000, trigger: "manual", pre_tokens: tokens });
      tokens = 31_000;
    } else if (tokens > 130_000) {
      compacts.push({ at: at + 140_000, trigger: "auto", pre_tokens: tokens + 2_400 });
      tokens = 27_000;
    }
    tokens += 4_600 + ((at / bucket) % 5) * 1_100;
    context.push({ at, tokens });
    const busy = 0.3 + r();
    timeline.push({
      at,
      model: "claude-opus-5-5",
      family: "opus",
      cost: Math.round(busy * 0.42 * USD),
    });
    if (r() > 0.55) {
      timeline.push({
        at,
        model: "claude-haiku-4-5-20251001",
        family: "haiku",
        cost: Math.round(r() * 0.05 * USD),
      });
    }
    if (at > start + 2.3 * HOUR && r() > 0.4) {
      timeline.push({
        at,
        model: "claude-fable-5-2",
        family: "fable",
        cost: Math.round(r() * 0.3 * USD),
      });
    }
  }
  const cost = timeline.reduce((a, b) => a + b.cost, 0);
  const basis = {
    method: "proportional" as const,
    confidence: 0.81,
    approx: true,
    dim: false,
    stale: false,
  };
  const weeklyStart = now - 4.5 * 24 * HOUR;
  const impact: ImpactRow[] = [
    {
      window_id: 9,
      kind: "session",
      scope: null,
      starts_at: start - 0.5 * HOUR,
      resets_at: start + 4.5 * HOUR,
      peak_percent: 100,
      hit_limit: true,
      estimated: false,
      percent: 71,
      cost: Math.round(cost * 0.8),
      basis,
    },
    {
      window_id: 7,
      kind: "weekly_all",
      scope: null,
      starts_at: weeklyStart,
      resets_at: weeklyStart + 7 * 24 * HOUR,
      peak_percent: 58,
      hit_limit: false,
      estimated: false,
      percent: 6.4,
      cost: Math.round(cost * 0.92),
      basis,
    },
    {
      window_id: 8,
      kind: "weekly_scoped",
      scope: { model: "Fable" },
      starts_at: weeklyStart,
      resets_at: weeklyStart + 7 * 24 * HOUR,
      peak_percent: 21,
      hit_limit: false,
      estimated: false,
      percent: 3.1,
      cost: Math.round(cost * 0.18),
      basis: { ...basis, confidence: 0.38, dim: true },
    },
  ];
  const row = sessionsDemo(now, 1)[0] as SessionRow;
  return {
    generated_at: now,
    session: {
      ...row,
      name: { text: TITLES[3] ?? "", fallback: false },
      first_ts: start,
      last_ts: now - 2 * MINUTE,
      models: ["claude-opus-5-5", "claude-fable-5-2", "claude-haiku-4-5-20251001"],
      cost,
      subagents: 3,
      weekly_percent: 6.4,
      transcript_deleted: false,
      // 31 of the 38 buckets between first and last activity.
      active_ms: 31 * bucket,
      requests: 412,
    },
    thinking: Math.round(row.tokens.output * 0.38),
    git_branch: "feat/calibration-notes",
    cc_version: "2.4.1",
    entrypoint: "cli",
    path: "D:/work/orbit-api",
    cwds: [
      { path: "D:\\work\\orbit-api", first_ts: start, last_ts: now - 30 * MINUTE },
      {
        path: "D:\\work\\orbit-api\\crates\\core",
        first_ts: start + HOUR,
        last_ts: now - 2 * MINUTE,
      },
    ],
    efforts: [
      { level: "high", first_ts: start + 2 * HOUR, last_ts: now - 2 * MINUTE },
      { level: "medium", first_ts: start, last_ts: start + 2 * HOUR },
    ],
    by_model: [
      {
        model: "claude-opus-5-5",
        family: "opus",
        cost: Math.round(cost * 0.74),
        tokens: 26_300_000,
        requests: 438,
      },
      {
        model: "claude-fable-5-2",
        family: "fable",
        cost: Math.round(cost * 0.21),
        tokens: 7_500_000,
        requests: 125,
      },
      {
        model: "claude-haiku-4-5-20251001",
        family: "haiku",
        cost: Math.round(cost * 0.05),
        tokens: 1_800_000,
        requests: 30,
      },
    ],
    fast: true,
    timeline,
    bucket_ms: bucket,
    context,
    context_coverage: "full",
    compacts,
    subagents_unplaced: 1,
    subagents: [
      {
        id: 2001,
        uuid: "00000000-0000-4000-8000-000000002001",
        title: "Explore the calibration module",
        first_ts: start + 40 * MINUTE,
        last_ts: start + 52 * MINUTE,
        cost: Math.round(0.84 * USD),
        tokens: { input: 21_000, output: 4_800, cache_read: 310_000, cache_write: 18_000 },
        models: ["claude-haiku-4-5-20251001"],
        lane: 0,
      },
      {
        id: 2002,
        uuid: "00000000-0000-4000-8000-000000002002",
        title: "Review the proportional split",
        first_ts: start + 2 * HOUR,
        last_ts: start + 2 * HOUR + 31 * MINUTE,
        cost: Math.round(2.1 * USD),
        tokens: { input: 48_000, output: 9_900, cache_read: 720_000, cache_write: 41_000 },
        models: ["claude-opus-5-5"],
        lane: 0,
      },
      {
        id: 2004,
        uuid: "00000000-0000-4000-8000-000000002004",
        title: "Check the export columns",
        first_ts: start + 2 * HOUR + 12 * MINUTE,
        last_ts: start + 2 * HOUR + 26 * MINUTE,
        cost: Math.round(0.42 * USD),
        tokens: { input: 9_800, output: 2_100, cache_read: 140_000, cache_write: 9_000 },
        models: ["claude-haiku-4-5-20251001"],
        lane: 1,
      },
      {
        id: 2003,
        uuid: "00000000-0000-4000-8000-000000002003",
        title: null,
        first_ts: start + 3 * HOUR,
        last_ts: start + 3 * HOUR + 4 * MINUTE,
        cost: Math.round(0.31 * USD),
        tokens: { input: 6_100, output: 1_200, cache_read: 88_000, cache_write: 5_000 },
        models: ["claude-haiku-4-5-20251001"],
        lane: 0,
      },
    ],
    cache: {
      hit_ratio: 0.912,
      write_5m: 1_840_000,
      write_1h: 260_000,
      savings: Math.round(cost * 0.61),
    },
    impact,
  };
}

/** The summary line of `rows` as `session_totals` would give it (the gallery has every row). */
export function sessionTotalsDemo(rows: readonly SessionRow[], now: number): SessionTotals {
  const sum = (f: (r: SessionRow) => number) => rows.reduce((a, r) => a + f(r), 0);
  return {
    sessions: rows.length,
    cost: sum((r) => r.cost),
    tokens: {
      input: sum((r) => r.tokens.input),
      output: sum((r) => r.tokens.output),
      cache_read: sum((r) => r.tokens.cache_read),
      cache_write: sum((r) => r.tokens.cache_write),
    },
    generated_at: now,
  };
}
