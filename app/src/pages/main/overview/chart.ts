// The overview chart's range (Step 18g-b, ADR-077): "This week" (the pace view, against the
// weeks before), 7 days or 30 days. Kept in the URL fragment like the list pages' filters
// (`#overview?chart=30d`); the default is not written, anything unreadable is the default.
// `scoped=1` adds the scoped weekly limits (e.g. Fable) as a line (Step 18i, ADR-079); off by
// default, toggled from the chart's legend.
// `sel=<from>-<to>` (Unix ms) is the range being explained (Step 18m, ADR-085); a range change
// drops it.

import type { TimeRange } from "../../../lib/ipc/bindings";
import { commands, type TimeSeries, type WeekPace } from "../../../lib/ipc/bindings";
import { oneOf, parseSpan, queryText, spanText } from "../sessions/filter";

export type ChartRange = "week" | "7d" | "30d";
export const CHART_RANGES: readonly ChartRange[] = ["week", "7d", "30d"];
export const DEFAULT_CHART_RANGE: ChartRange = "week";

/** Previous weeks the pace view asks for (the backend's own cap, ADR-077). */
export const PACE_WEEKS = 12;

const DAY = 86_400_000;

export interface OverviewQuery {
  chart: ChartRange;
  scoped: boolean;
  sel: TimeRange | null;
}

export function parseOverviewQuery(text: string): OverviewQuery {
  const p = new URLSearchParams(text);
  return {
    chart: oneOf(p.get("chart"), CHART_RANGES) ?? DEFAULT_CHART_RANGE,
    scoped: p.get("scoped") === "1",
    sel: parseSpan(p.get("sel")),
  };
}

export function toOverviewQuery(q: OverviewQuery): string {
  const p = new URLSearchParams();
  if (q.chart !== DEFAULT_CHART_RANGE) p.set("chart", q.chart);
  if (q.scoped) p.set("scoped", "1");
  if (q.sel) p.set("sel", spanText(q.sel));
  return queryText(p);
}

/**
 * What the chart needs beyond `get_overview` (whose series cover the last 7 days):
 * - `pace`: the pace view's data (its scoped limits included);
 * - `month`: the 5-hour and weekly series of the last 30 days;
 * - `scoped`: the scoped weekly limits over 7 or 30 days, so the legend can offer them.
 */
export interface ChartExtra {
  pace: WeekPace | null;
  month: TimeSeries[] | null;
  scoped: TimeSeries[] | null;
}

/**
 * Loads what `range` needs; `null` when a query failed. The 30-day series are the overview's
 * two limits over 30 days, without the ones that have nothing to draw (as `get_overview`).
 */
export async function loadChartExtra(range: ChartRange, now: number): Promise<ChartExtra | null> {
  if (range === "week") {
    const r = await commands.weekPace(PACE_WEEKS);
    return r.status === "ok" ? { pace: r.data, month: null, scoped: null } : null;
  }
  const span = { from: now - (range === "30d" ? 30 : 7) * DAY, to: now };
  // A scoped line is extra: without it the chart shows the rest.
  const scopedLoad = commands.scopedSeries(span);
  if (range === "30d") {
    const results = await Promise.all(
      (["session", "weekly_all"] as const).map((kind) =>
        commands.getTimeseries({ kind, scope: null }, span, null),
      ),
    );
    const month: TimeSeries[] = [];
    for (const r of results) {
      if (r.status !== "ok") return null;
      if (r.data.points.length > 0 || r.data.windows.length > 0) month.push(r.data);
    }
    const s = await scopedLoad;
    return { pace: null, month, scoped: s.status === "ok" ? s.data : [] };
  }
  const s = await scopedLoad;
  return { pace: null, month: null, scoped: s.status === "ok" ? s.data : [] };
}
