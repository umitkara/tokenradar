// The overview's time series (`get_overview().series`) as a chart model. Field mapping and the
// color role only: values, thinning and window flags come from the backend.

import type { ChartBand, ChartModel, Tone } from "../../lib/chart/model";
import { limitName } from "../../lib/components/limit";
import type { TimeSeries } from "../../lib/ipc/bindings";
import { hrefFor } from "./router";

/** Color follows the limit, never its rank: weekly keeps its tone on a single-limit account. */
export function toneOf(series: TimeSeries): Tone {
  if (series.limit.kind === "weekly_scoped") return "scoped";
  return series.limit.kind === "session" ? "primary" : "secondary";
}

/** A scoped limit's line id, the same in the chart and its legend toggle. */
export function scopedId(series: Pick<TimeSeries, "limit">): string {
  const s = series.limit.scope;
  return `scoped-${s?.model ?? s?.surface ?? ""}`;
}

/**
 * Lines for the 5-hour window and the weekly limit, in that order, then the `scoped` weekly limits
 * shown (Step 18i). Window bands come from the shortest-window line shown (5-hour if present);
 * hit-limit and estimated windows from the 5-hour and weekly lines. A scoped line adds no bands:
 * its windows reset with the weekly one, and a point in time keeps leading to one window.
 */
export function chartOf(
  series: readonly TimeSeries[],
  from: number,
  to: number,
  scoped: readonly TimeSeries[] = [],
): ChartModel {
  const shown = series
    .filter((s) => s.limit.kind === "session" || s.limit.kind === "weekly_all")
    .sort((a, b) => Number(b.limit.kind === "session") - Number(a.limit.kind === "session"));
  const bands: ChartBand[] = [];
  const first = shown[0];
  // A click inside one of these opens its window (Step 18e); only the shortest window links, so a
  // point in time always leads to the same, most specific window.
  for (const w of first?.windows ?? []) {
    bands.push({
      from: w.starts_at,
      to: w.resets_at,
      kind: "window",
      href: hrefFor("windows", String(w.window_id)),
    });
  }
  for (const s of shown) {
    for (const w of s.windows) {
      if (w.estimated) bands.push({ from: w.starts_at, to: w.resets_at, kind: "estimated" });
      else if (w.hit_limit === true)
        bands.push({ from: w.starts_at, to: w.resets_at, kind: "hit" });
    }
  }
  return {
    from,
    to,
    yMax: 100,
    thresholds: [75, 90],
    bands,
    lines: [...shown, ...scoped].map((s) => ({
      id:
        s.limit.kind === "weekly_scoped"
          ? scopedId(s)
          : s.limit.kind === "session"
            ? "five_hour"
            : "weekly",
      label: limitName(s.limit),
      tone: toneOf(s),
      points: s.points.flatMap((p) =>
        p.percent == null
          ? []
          : [{ at: p.at, value: p.percent, estimated: p.source === "estimate" }],
      ),
    })),
  };
}
