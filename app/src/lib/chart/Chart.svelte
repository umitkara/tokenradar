<!--
  The uPlot wrapper (Step 15): a time chart of percentage lines with window bands and faint
  75/90 thresholds, a crosshair and the shared tooltip.

  - Colors come from the design tokens (`theme.ts`); a theme or language change rebuilds the
    chart, since a canvas cannot follow CSS by itself.
  - Sized by a ResizeObserver; built and fed only while on screen (IntersectionObserver), so a
    chart scrolled away or in a hidden window costs nothing.
  - Lines are 2 px, estimates dashed (design-language.md §2). Bands: alternating limit windows,
    a window that reached its limit in the critical tint, an estimated window in grey.
  - No animation (ADR-019): uPlot draws once per change.
  - `model.spans`: a lane under the plot, one row per session, on the plot's own x scale. Each
    span is a focusable mark; hover or focus shows its name and share in the same tooltip. A span
    with `href` is a link to its session (Step 18e).
  - A band with `href` opens on click (a window's drawer); the tooltip says so.
  - Step 18m (ADR-085): with `onselect` the plot is one tab stop and a range can be selected by
    dragging or with Shift and the arrow keys (`select.ts`); a move under 4 px is still a click.
    The cursor's reading is spoken through a live region.
-->
<script lang="ts">
import { onMount } from "svelte";
import uPlot from "uplot";
import "uplot/dist/uPlot.min.css";
import { pct } from "../i18n/format";
import { hour12, locale, percentText, t } from "../i18n/i18n.svelte";
import ChartTooltip, { type TooltipRow } from "./ChartTooltip.svelte";
import LegendToggle, { type LegendToggleItem } from "./LegendToggle.svelte";
import {
  align,
  bandAt,
  type ChartModel,
  latest,
  spanBox,
  tickLabel,
  timeTicks,
  tooltipTime,
  valueAt,
} from "./model";
import { RangeSelect, type Span } from "./select";
import { type ChartColors, chartColors } from "./theme";
import { tipTop } from "./tooltip";

interface Props {
  model: ChartModel;
  /** Plot height in px; the width follows the container. */
  height?: number;
  /** Screen reader summary; defaults to the first line's latest value. */
  label?: string;
  /** Lines the legend shows or hides (Step 18i); a shown one is also in `model.lines`. */
  toggles?: LegendToggleItem[];
  /** The plot area inside the canvas, CSS px: where the span lane lines up. A page binds it
   * to line another plot up with this one (Step 18j). */
  box?: { left: number; width: number } | null;
  /** The selected range, epoch ms (Step 18m). */
  selection?: Span | null;
  /** Makes the plot selectable: a released drag or Enter gives the range, Esc `null`. */
  onselect?: (span: Span | null) => void;
}

let {
  model,
  height = 200,
  label,
  toggles = [],
  box = $bindable(null),
  selection = null,
  onselect,
}: Props = $props();
const uid = $props.id();
/** The tooltip is the keyboard's: read it out. */
let keyed = $state(false);
const select = new RangeSelect({
  bounds: () => ({ min: model.from, max: model.to }),
  selected: () => selection,
  onselect: (span) => onselect?.(span),
  onclick: () => follow(),
});
const toggled = $derived(new Set(toggles.map((t) => t.id)));
const fixedLines = $derived(model.lines.filter((l) => !toggled.has(l.id)));

let host: HTMLDivElement;
let plot: uPlot | null = null;
let visible = $state(false);
let width = $state(0);
/** Bumped when the page theme changes: rebuild with the new colors. */
let themeEpoch = $state(0);
let tip = $state<{ title: string; rows: TooltipRow[]; x: number; y: number } | null>(null);
/** The band link under the pointer (a window's drawer); a click follows it. */
let link = $state<string | null>(null);

function follow() {
  if (link) location.hash = link;
}

const FONT = '11px "Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif';
const Y_SPLITS = [0, 25, 50, 75, 100];
const TIP_WIDTH = 180;
/** Height of one span row in the lane, px. */
const SPAN_ROW = 16;
/** Gap between a span's bar and its name, px. */
const SPAN_GAP = 6;

const aligned = $derived(align(model.lines));
const empty = $derived(aligned.xs.length === 0);
const summary = $derived.by(() => {
  if (label) return label;
  const first = model.lines[0];
  const last = first ? latest(first) : null;
  return first && last ? t("chart-alt", { name: first.label, pct: last.value }) : t("chart-empty");
});

function drawBands(u: uPlot, colors: ChartColors) {
  const { ctx } = u;
  const { top, height: h } = u.bbox;
  ctx.save();
  let alt = false;
  for (const band of model.bands) {
    const x0 = u.valToPos(Math.max(band.from, model.from), "x", true);
    const x1 = u.valToPos(Math.min(band.to, model.to), "x", true);
    if (x1 <= x0) continue;
    if (band.kind === "window") {
      alt = !alt;
      if (!alt) continue;
    }
    ctx.fillStyle =
      band.kind === "hit"
        ? colors.bandHit
        : band.kind === "estimated"
          ? colors.bandEstimated
          : colors.bandWindow;
    ctx.fillRect(x0, top, x1 - x0, h);
  }
  ctx.restore();
}

function drawThresholds(u: uPlot, colors: ChartColors) {
  const { ctx } = u;
  const { left, width: w } = u.bbox;
  ctx.save();
  ctx.lineWidth = Math.max(1, devicePixelRatio);
  ctx.setLineDash([3 * devicePixelRatio, 4 * devicePixelRatio]);
  for (const value of model.thresholds) {
    const y = Math.round(u.valToPos(value, "y", true)) + 0.5;
    ctx.strokeStyle = value >= 90 ? colors.crit : colors.warn;
    ctx.beginPath();
    ctx.moveTo(left, y);
    ctx.lineTo(left + w, y);
    ctx.stroke();
  }
  ctx.restore();
}

function valueText(value: number, estimated: boolean): string {
  return percentText(value, estimated);
}

function updateTip(u: uPlot, colors: ChartColors) {
  const { left, top, idx } = u.cursor;
  if (idx == null || left == null || top == null || left < 0) {
    tip = null;
    link = null;
    return;
  }
  const at = aligned.xs[idx];
  if (at === undefined) return;
  const rows: TooltipRow[] = [];
  /** Where the hovered values are drawn, px from the plot's top: the tooltip keeps off them. */
  const ys: number[] = [];
  for (const line of model.lines) {
    const p = valueAt(line, at);
    if (!p) continue;
    ys.push(u.valToPos(p.value, "y"));
    rows.push({
      label: line.label,
      value: valueText(p.value, Boolean(p.estimated)),
      color: colors.tone[line.tone],
      dashed: p.estimated,
    });
  }
  if (model.bands.some((b) => b.kind === "hit" && b.from <= at && at < b.to)) {
    rows.push({ label: t("chart-hit-limit"), value: "", color: "", note: true });
  }
  // The window under the pointer, opened by a click; the tooltip says so.
  link =
    bandAt(
      model.bands.filter((b) => b.href),
      u.posToVal(left, "x"),
    )?.href ?? null;
  if (link && rows.length > 0) {
    rows.push({ label: t("chart-band-open"), value: "", color: "", note: true });
  }
  if (rows.length === 0) {
    tip = null;
    return;
  }
  const plotLeft = u.bbox.left / devicePixelRatio;
  const plotTop = u.bbox.top / devicePixelRatio;
  const x = plotLeft + left + 12;
  tip = {
    title: tooltipTime(locale(), hour12(), at),
    rows,
    // Flip to the left of the cursor near the right edge.
    x: x + TIP_WIDTH > width ? plotLeft + left - TIP_WIDTH - 12 : x,
    y: tipTop(plotTop, u.bbox.height / devicePixelRatio, rows.length, ys),
  };
}

function build(colors: ChartColors): uPlot {
  const loc = locale();
  const h12 = hour12();
  const span = model.to - model.from;
  const axis = {
    stroke: colors.text,
    font: FONT,
    grid: { stroke: colors.grid, width: 1 },
    ticks: { show: false },
  };
  const opts: uPlot.Options = {
    width,
    height,
    ms: 1,
    pxAlign: 0,
    legend: { show: false },
    scales: {
      x: { time: true, range: () => [model.from, model.to] },
      y: { range: () => [0, model.yMax] },
    },
    axes: [
      {
        ...axis,
        splits: () => timeTicks(model.from, model.to),
        values: (_u, splits) => splits.map((s) => tickLabel(loc, h12, s, span)),
        size: 28,
      },
      {
        ...axis,
        splits: () => Y_SPLITS.filter((v) => v <= model.yMax),
        values: (_u, splits) => splits.map((v) => pct(loc, v)),
        size: 44,
      },
    ],
    series: [
      {},
      ...aligned.series.map((s) => ({
        stroke: colors.tone[s.tone],
        width: 2,
        dash: s.dashed ? [5, 4] : undefined,
        // A scoped limit is a line over the others, without an area of its own.
        fill: s.dashed || s.tone === "scoped" ? undefined : colors.fill[s.tone],
        points: { show: false },
        spanGaps: false,
      })),
    ],
    cursor: {
      y: false,
      drag: onselect ? select.drag : { x: false, y: false, setScale: false },
      points: { size: 8, width: 2, fill: (u, i) => u.series[i]?.stroke?.toString() ?? colors.text },
    },
    hooks: {
      drawClear: [(u) => drawBands(u, colors)],
      draw: [(u) => drawThresholds(u, colors)],
      setCursor: [(u) => updateTip(u, colors)],
      ...(onselect ? select.hooks : {}),
    },
  };
  const data = [aligned.xs, ...aligned.series.map((s) => s.values)] as unknown as uPlot.AlignedData;
  return new uPlot(opts, data, host);
}

function destroy() {
  select.detach();
  plot?.destroy();
  plot = null;
  tip = null;
  box = null;
  link = null;
}

function measure(u: uPlot) {
  u.syncRect();
  box = { left: u.bbox.left / devicePixelRatio, width: u.bbox.width / devicePixelRatio };
}

const spans = $derived(model.spans ?? []);
/** The lane's height, kept free before the plot is measured so nothing below jumps (Step 18d);
 * the 4 px are the lane's top margin (`--space-1`). */
const lane = $derived(spans.length > 0 && !empty ? spans.length * SPAN_ROW + 4 : 0);

function spanText(percent: number | null): string {
  return percent == null ? t("value-none") : valueText(percent, true);
}

function showSpan(index: number, left: number, w: number) {
  const span = spans[index];
  if (!span || !box) return;
  const x = box.left + left + w / 2;
  tip = {
    title: span.label,
    rows: [{ label: t("chart-span-share"), value: spanText(span.percent), color: "", note: false }],
    x: Math.max(0, Math.min(x - TIP_WIDTH / 2, width - TIP_WIDTH)),
    y: height + index * SPAN_ROW - 56,
  };
}

// Build (or rebuild) whenever the inputs that shape the canvas change; only while on screen.
$effect(() => {
  void themeEpoch;
  void locale();
  void hour12();
  void aligned;
  void model;
  void height;
  if (!visible || width === 0 || empty) {
    destroy();
    return;
  }
  destroy();
  const built = build(chartColors(host));
  plot = built;
  // uPlot caches the plot's screen rect for the cursor; a chart rebuilt under a resting pointer
  // (theme change) or before layout settled would map the pointer to the wrong time.
  const frame = requestAnimationFrame(() => {
    measure(built);
    if (onselect) select.attach(built);
  });
  return () => {
    cancelAnimationFrame(frame);
    destroy();
  };
});

// Width changes only resize: no rebuild.
$effect(() => {
  if (plot && width > 0) {
    plot.setSize({ width, height });
    measure(plot);
    select.draw(selection);
  }
});

// A selection from the address (or cleared from the panel) is drawn without a rebuild.
$effect(() => {
  void selection;
  if (plot) select.draw(selection);
});

const spoken = $derived(
  tip && keyed
    ? [tip.title, ...tip.rows.map((r) => (r.value ? `${r.label} ${r.value}` : r.label))].join(", ")
    : "",
);

function onkeydown(e: KeyboardEvent) {
  if (select.keydown(e) != null) keyed = true;
}

onMount(() => {
  const sizer = new ResizeObserver(([entry]) => {
    width = Math.floor(entry?.contentRect.width ?? 0);
  });
  sizer.observe(host);
  const seen = new IntersectionObserver(([entry]) => {
    visible = entry?.isIntersecting ?? false;
  });
  seen.observe(host);
  // `data-theme` on <html> is the page's theme (lib/settings).
  const theme = new MutationObserver(() => themeEpoch++);
  theme.observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme"] });
  return () => {
    sizer.disconnect();
    seen.disconnect();
    theme.disconnect();
  };
});
</script>

<div class="chart" style:min-height="{height + lane}px">
  <!-- Selectable (Step 18m): an application, so the arrow keys move the chart's cursor and Shift
       stretches a range; the hint says which. Otherwise one image: a click on a band is a
       pointer shortcut, the windows page lists the same windows. -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions, a11y_click_events_have_key_events -->
  <div
    class="plot"
    class:selectable={onselect != null}
    class:linked={link != null}
    bind:this={host}
    role={onselect ? "application" : "img"}
    tabindex={onselect ? 0 : undefined}
    aria-label={summary}
    aria-describedby={onselect ? `${uid}-keys` : undefined}
    onpointerdown={(e) => {
      keyed = false;
      if (onselect) select.pointerdown(e);
    }}
    onclick={(e) => (onselect ? select.click(e) : follow())}
    onkeydown={onselect ? onkeydown : undefined}
    onfocus={() => {
      if (onselect && select.focus() != null) keyed = true;
    }}
    onblur={() => {
      keyed = false;
      if (onselect) select.blur();
    }}
    onpointerleave={() => {
      if (keyed) return;
      tip = null;
      link = null;
    }}
  ></div>
  {#if onselect}
    <p class="visually-hidden" id="{uid}-keys">{t("chart-select-keys")}</p>
    <p class="visually-hidden" aria-live="polite">{spoken}</p>
  {/if}
  {#if empty}
    <p class="empty">{t("chart-empty")}</p>
  {/if}
  {#if box && spans.length > 0 && !empty}
    <ul
      class="spans"
      style:margin-left="{box.left}px"
      style:width="{box.width}px"
      aria-label={t("chart-spans")}
    >
      {#each spans as span, i (span.id)}
        {@const at = spanBox(span, model.from, model.to, box.width)}
        {@const after = at ? box.width - at.left - at.width - SPAN_GAP : 0}
        {@const before = at ? at.left - SPAN_GAP : 0}
        <li style:height="{SPAN_ROW}px">
          {#if at}
            <!-- The session's name and share beside its bar (Step 18j), on the side with more
                 room; the bar carries the accessible name. -->
            <span
              class="span-name"
              class:before={before > after}
              aria-hidden="true"
              style:left={before > after ? "0" : `${at.left + at.width + SPAN_GAP}px`}
              style:width="{Math.max(0, before > after ? before : after)}px"
            >{span.label} · {spanText(span.percent)}</span>
          {/if}
          {#if at && span.href}
            <!-- A session's span opens the session (Step 18e). -->
            <a
              class="span"
              class:none={span.percent == null}
              href={span.href}
              style:left="{at.left}px"
              style:width="{at.width}px"
              aria-label={t("chart-span-alt", { name: span.label, value: spanText(span.percent) })}
              onpointerenter={() => showSpan(i, at.left, at.width)}
              onpointerleave={() => (tip = null)}
              onfocus={() => showSpan(i, at.left, at.width)}
              onblur={() => (tip = null)}
            ></a>
          {:else if at}
            <button
              type="button"
              class="span"
              class:none={span.percent == null}
              style:left="{at.left}px"
              style:width="{at.width}px"
              aria-label={t("chart-span-alt", { name: span.label, value: spanText(span.percent) })}
              onpointerenter={() => showSpan(i, at.left, at.width)}
              onpointerleave={() => (tip = null)}
              onfocus={() => showSpan(i, at.left, at.width)}
              onblur={() => (tip = null)}
            ></button>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
  {#if tip}
    <ChartTooltip {...tip} />
  {/if}
</div>
<!-- Two or more lines: a legend, so identity is never color alone (dataviz). -->
{#if fixedLines.length > 1 || toggles.length > 0}
  <ul class="legend">
    {#each fixedLines as line (line.id)}
      <li><span class="swatch tone-{line.tone}" aria-hidden="true"></span>{line.label}</li>
    {/each}
    {#each toggles as item (item.id)}
      <LegendToggle {item} />
    {/each}
  </ul>
{/if}

<style>
  .chart {
    position: relative;
    width: 100%;
  }
  .plot {
    width: 100%;
  }
  .plot.linked :global(.u-over) {
    cursor: pointer;
  }
  .spans {
    margin-top: var(--space-1);
    margin-bottom: 0;
    padding: 0;
    list-style: none;
  }
  .spans li {
    position: relative;
  }
  .span-name {
    position: absolute;
    top: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font: var(--type-caption);
    line-height: 16px;
    color: var(--text-2);
    pointer-events: none;
  }
  .span-name.before {
    text-align: end;
  }
  /* A session from its start to its end: a 4 px bar with round ends, in muted ink (not a
     series color: identity is the name beside it). Hit target is the whole 16 px row. */
  .span {
    position: absolute;
    top: 0;
    height: 16px;
    padding: 0;
    border: 0;
    background: none;
    cursor: default;
  }
  a.span {
    display: block;
    cursor: pointer;
  }
  .span::before {
    content: "";
    position: absolute;
    left: 0;
    right: 0;
    top: 6px;
    height: 4px;
    border-radius: var(--radius-pill);
    background: var(--text-2);
    opacity: 0.55;
  }
  .span.none::before {
    opacity: 0.3;
  }
  .span:hover::before,
  .span:focus-visible::before {
    opacity: 1;
  }
  .span:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 1px;
    border-radius: var(--radius-control);
  }
  .legend {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-1) var(--space-4);
    margin: var(--space-2) 0 0;
    padding: 0;
    list-style: none;
    font: var(--type-caption);
    color: var(--text-2);
  }
  .legend li {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
  }
  .swatch {
    width: 12px;
    border-top: 2px solid;
  }
  .tone-primary {
    border-color: var(--signal-ok);
  }
  .tone-secondary {
    border-color: var(--series-2);
  }
  .tone-other {
    border-color: var(--signal-other);
  }
  .tone-scoped {
    border-color: var(--series-3);
  }
  .empty {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    margin: 0;
    font: var(--type-body);
    color: var(--text-2);
  }
  .plot.selectable:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
    border-radius: var(--radius-control);
  }
  /* The selected range: a faint neutral wash with edges in muted ink (a series colour would
     read as data); no animation (ADR-019). */
  .plot :global(.u-select) {
    background: color-mix(in srgb, var(--text-1) 6%, transparent);
    border-inline: 1px solid var(--text-2);
  }
  /* uPlot's own crosshair line in the theme's muted ink. */
  .plot :global(.u-cursor-x) {
    border-right: 1px dashed var(--text-3);
  }
  .plot :global(.u-cursor-pt) {
    border-color: var(--surface-1) !important;
  }
</style>
