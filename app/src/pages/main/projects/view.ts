// What the projects pages draw (Step 16b), as pure functions. The backend sends the rows, the
// tree with its totals and each project's weeks; these only decide what is visible and how
// long a bar is.

import type {
  ActivityBar,
  ProjectBranches,
  ProjectNode,
  ProjectWeek,
} from "../../../lib/ipc/bindings";
import { STACKS, type StackKey, stackOf } from "../sessions/view";

/**
 * The tree rows a person can see: everything except what lies under a collapsed folder. The
 * nodes come depth first, so a folder's subtree is the run of deeper nodes after it.
 */
export function visibleNodes(
  nodes: readonly ProjectNode[],
  collapsed: ReadonlySet<string>,
): ProjectNode[] {
  const out: ProjectNode[] = [];
  let skipBelow: number | null = null;
  for (const n of nodes) {
    if (skipBelow != null) {
      if (n.depth > skipBelow) continue;
      skipBelow = null;
    }
    out.push(n);
    if (n.children > 0 && collapsed.has(n.path)) skipBelow = n.depth;
  }
  return out;
}

/** The parent of `nodes[index]`: the nearest node before it that is one level up. */
export function parentIndex(nodes: readonly ProjectNode[], index: number): number | null {
  const depth = nodes[index]?.depth ?? 0;
  for (let i = index - 1; i >= 0; i--) {
    if ((nodes[i]?.depth ?? 0) < depth) return i;
  }
  return null;
}

export interface WeekBar {
  key: number;
  starts: number;
  resets: number;
  percent: number | null;
  cost: number;
  estimated: boolean;
  /** Bar height, 0–100 % of the tallest week. */
  height: number;
}

/**
 * The detail's weekly trend: one bar per weekly window, scaled to the largest share. Weeks
 * without a share (no attribution yet) are drawn by cost instead, so an empty trend still
 * shows when the project was used; `byCost` says which.
 *
 * The scale never ends below one point (or one dollar): a project whose only week reads "≈0%"
 * would otherwise get a full-height bar (Step 18j).
 */
const MIN_SHARE_SCALE = 1;
const MIN_COST_SCALE = 1_000_000;

export function weekBars(weeks: readonly ProjectWeek[]): { bars: WeekBar[]; byCost: boolean } {
  const byCost = weeks.every((w) => w.percent == null);
  const value = (w: ProjectWeek) => (byCost ? w.cost : (w.percent ?? 0));
  const max = Math.max(byCost ? MIN_COST_SCALE : MIN_SHARE_SCALE, ...weeks.map(value));
  return {
    byCost,
    bars: weeks.map((w) => ({
      key: w.window_id,
      starts: w.starts_at,
      resets: w.resets_at,
      percent: w.percent,
      cost: w.cost,
      estimated: w.estimated,
      height: (value(w) / max) * 100,
    })),
  };
}

/** The activity chart's height in px, also its placeholder's (with the legend row below). */
export const ACTIVITY_HEIGHT = 160;

/** What the activity chart measures (Step 18l): the card's corner switches it. */
export type ActivityMetric = "cost" | "tokens";

export interface ActivityColumn {
  from: number;
  to: number;
  /** Value per stack in `STACKS` order, `0` where the family was idle. */
  values: number[];
  total: number;
}

export interface ActivityChart {
  /** The stacks with any value over the range, in `STACKS` order. */
  stacks: { key: StackKey; token: string }[];
  columns: ActivityColumn[];
  max: number;
}

/**
 * The core's bars as columns of the chosen metric, families folded into the cost chart's
 * stacks (same colors as the session chart). The bars are already contiguous and clipped.
 */
export function activityChart(bars: readonly ActivityBar[], metric: ActivityMetric): ActivityChart {
  const used = new Set<StackKey>();
  const raw = bars.map((b) => {
    const byKey = new Map<StackKey, number>();
    for (const s of b.stacks) {
      const key = stackOf(s.family);
      const v = metric === "cost" ? s.cost : s.tokens;
      if (v > 0) used.add(key);
      byKey.set(key, (byKey.get(key) ?? 0) + v);
    }
    return { from: b.from, to: b.to, byKey };
  });
  const stacks = STACKS.filter((s) => used.has(s.key));
  let max = 0;
  const columns = raw.map((c) => {
    const values = stacks.map((s) => c.byKey.get(s.key) ?? 0);
    const total = values.reduce((a, b) => a + b, 0);
    max = Math.max(max, total);
    return { from: c.from, to: c.to, values, total };
  });
  return { stacks, columns, max };
}

/** Whether the branch table has anything to show. */
export function hasBranches(b: ProjectBranches | null): boolean {
  return b != null && (b.rows.length > 0 || b.other != null || b.no_branch != null);
}
