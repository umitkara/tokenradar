import { describe, expect, it } from "vitest";
import type { ProjectNode, ProjectWeek } from "../../../lib/ipc/bindings";
import { activityChart, hasBranches, parentIndex, visibleNodes, weekBars } from "./view";

function node(depth: number, path: string, children = 0): ProjectNode {
  return {
    depth,
    label: path,
    path,
    project: null,
    projects: 1,
    sessions: 1,
    last_active: null,
    cost: 0,
    weekly_percent: null,
    trend: [],
    children,
  };
}

// a
// ├ a/b
// │ ├ a/b/c
// │ └ a/b/d
// └ a/e
// f
const TREE = [
  node(0, "a", 2),
  node(1, "a/b", 2),
  node(2, "a/b/c"),
  node(2, "a/b/d"),
  node(1, "a/e"),
  node(0, "f"),
];
const paths = (nodes: ProjectNode[]) => nodes.map((n) => n.path);

describe("visibleNodes", () => {
  it("shows everything when nothing is collapsed", () => {
    expect(visibleNodes(TREE, new Set())).toHaveLength(TREE.length);
  });

  it("hides the subtree of a collapsed folder only", () => {
    expect(paths(visibleNodes(TREE, new Set(["a/b"])))).toEqual(["a", "a/b", "a/e", "f"]);
    expect(paths(visibleNodes(TREE, new Set(["a"])))).toEqual(["a", "f"]);
  });

  it("ignores a collapsed leaf", () => {
    expect(visibleNodes(TREE, new Set(["a/e"]))).toHaveLength(TREE.length);
  });
});

describe("parentIndex", () => {
  it("finds the nearest shallower node before", () => {
    expect(parentIndex(TREE, 3)).toBe(1);
    expect(parentIndex(TREE, 4)).toBe(0);
    expect(parentIndex(TREE, 0)).toBeNull();
    expect(parentIndex(TREE, 5)).toBeNull();
  });
});

describe("weekBars", () => {
  const week = (id: number, percent: number | null, cost: number): ProjectWeek => ({
    window_id: id,
    starts_at: id * 1000,
    resets_at: id * 1000 + 999,
    estimated: false,
    percent,
    cost,
  });

  it("scales shares to the largest", () => {
    const { bars, byCost } = weekBars([week(1, 5, 900), week(2, 10, 1), week(3, null, 50)]);
    expect(byCost).toBe(false);
    expect(bars.map((b) => b.height)).toEqual([50, 100, 0]);
  });

  it("falls back to cost when no week has a share", () => {
    const { bars, byCost } = weekBars([week(1, null, 2_000_000), week(2, null, 8_000_000)]);
    expect(byCost).toBe(true);
    expect(bars.map((b) => b.height)).toEqual([25, 100]);
  });

  it("keeps a scale of at least one point or one dollar", () => {
    // A lone week that reads "≈0%" is a sliver, not a full bar.
    expect(weekBars([week(1, 0.04, 470_000)]).bars[0]?.height).toBeCloseTo(4);
    expect(weekBars([week(1, null, 470_000)]).bars[0]?.height).toBeCloseTo(47);
  });

  it("draws nothing for all-zero weeks", () => {
    expect(weekBars([week(1, 0, 0)]).bars[0]?.height).toBe(0);
    expect(weekBars([]).bars).toEqual([]);
  });
});

describe("activityChart (Step 18l)", () => {
  const bars = [
    {
      from: 0,
      to: 10,
      stacks: [
        { family: "opus" as const, cost: 300, tokens: 30 },
        { family: "mythos" as const, cost: 5, tokens: 1 },
        { family: "unknown" as const, cost: 7, tokens: 2 },
      ],
    },
    { from: 10, to: 20, stacks: [] },
    { from: 20, to: 30, stacks: [{ family: "haiku" as const, cost: 50, tokens: 500 }] },
  ];

  it("folds families into the session chart's stacks and keeps every bar", () => {
    const c = activityChart(bars, "cost");
    expect(c.stacks.map((s) => s.key)).toEqual(["opus", "haiku", "other"]);
    expect(c.columns.map((col) => col.values)).toEqual([
      [300, 0, 12],
      [0, 0, 0],
      [0, 50, 0],
    ]);
    expect(c.max).toBe(312);
    // The bars add up to what the core sent, so to the header's cost.
    expect(c.columns.reduce((a, col) => a + col.total, 0)).toBe(362);
  });

  it("measures tokens when asked", () => {
    const c = activityChart(bars, "tokens");
    expect(c.columns.map((col) => col.total)).toEqual([33, 0, 500]);
    expect(c.max).toBe(500);
  });

  it("tells whether a branch table has rows", () => {
    expect(hasBranches(null)).toBe(false);
    expect(hasBranches({ rows: [], other: null, no_branch: null, generated_at: 0 })).toBe(false);
    const none = { branch: null, sessions: 1, cost: 1, tokens: 1, last_active: null };
    expect(hasBranches({ rows: [], other: null, no_branch: none, generated_at: 0 })).toBe(true);
  });
});
