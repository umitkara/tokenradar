// The overview chart's range (Step 18g-b, ADR-077): "This week" (the pace view, against the
// weeks before), 7 days or 30 days. Kept in the URL fragment like the list pages' filters
// (`#overview?chart=30d`); the default is not written, anything unreadable is the default.

import { commands, type TimeSeries, type WeekPace } from "../../../lib/ipc/bindings";
import { oneOf, queryText } from "../sessions/filter";

export type ChartRange = "week" | "7d" | "30d";
export const CHART_RANGES: readonly ChartRange[] = ["week", "7d", "30d"];
export const DEFAULT_CHART_RANGE: ChartRange = "week";

/** Previous weeks the pace view asks for (the backend's own cap, ADR-077). */
export const PACE_WEEKS = 12;

const DAY = 86_400_000;

export function parseOverviewQuery(text: string): { chart: ChartRange } {
  const p = new URLSearchParams(text);
  return { chart: oneOf(p.get("chart"), CHART_RANGES) ?? DEFAULT_CHART_RANGE };
}

export function toOverviewQuery(q: { chart: ChartRange }): string {
  const p = new URLSearchParams();
  if (q.chart !== DEFAULT_CHART_RANGE) p.set("chart", q.chart);
  return queryText(p);
}

/**
 * What the chart needs beyond `get_overview` (whose series cover the last 7 days):
 * - `pace`: the pace view's data;
 * - `month`: the 5-hour and weekly series of the last 30 days.
 */
export interface ChartExtra {
  pace: WeekPace | null;
  month: TimeSeries[] | null;
}

/**
 * Loads what `range` needs; `null` when a query failed. The 30-day series are the overview's
 * two limits over 30 days, without the ones that have nothing to draw (as `get_overview`).
 */
export async function loadChartExtra(range: ChartRange, now: number): Promise<ChartExtra | null> {
  if (range === "week") {
    const r = await commands.weekPace(PACE_WEEKS);
    return r.status === "ok" ? { pace: r.data, month: null } : null;
  }
  if (range === "30d") {
    const span = { from: now - 30 * DAY, to: now };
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
    return { pace: null, month };
  }
  return { pace: null, month: null };
}
