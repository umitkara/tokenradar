// Where a chart's tooltip sits vertically (Step 18j). It follows the pointer sideways, but
// beside the pointer it covered the very stretch of line being read; so it is pinned to the
// plot's top or bottom, whichever holds fewer of the hovered values.

/** Padding, border and the title line of `ChartTooltip`, px. */
const TIP_CHROME = 36;
/** One row of `ChartTooltip` with its gap, px. */
const TIP_ROW = 18;
/** Distance from the plot's edge, px. */
const TIP_INSET = 4;

/** The tooltip's height for `rows` rows, px (an estimate: the tooltip is not measured). */
export function tipHeight(rows: number): number {
  return TIP_CHROME + rows * TIP_ROW;
}

/**
 * The tooltip's top inside the chart: at the plot's top unless more of the hovered values
 * (`ys`, px from the plot's top) lie under it there than at the bottom.
 */
export function tipTop(
  plotTop: number,
  plotHeight: number,
  rows: number,
  ys: readonly number[],
): number {
  const h = tipHeight(rows) + TIP_INSET * 2;
  const above = ys.filter((y) => y <= h).length;
  const below = ys.filter((y) => y >= plotHeight - h).length;
  return below < above ? plotTop + Math.max(0, plotHeight - h + TIP_INSET) : plotTop + TIP_INSET;
}
