<!--
  The pace chart (Step 18g-b, ADR-077): this week's weekly-limit curve over the weeks before it,
  every week aligned to its own start. Same frame as `Chart.svelte` (tokens, observers, tooltip,
  no animation), a different x: time since the week's start, with a tick per day named after
  this week's weekday.

  - This week: the limit's colour, 2 px, with the area under it. The newest previous week: the
    same colour, dashed (Step 18m, G1: four faint lines could not be told apart). Every older
    week: one low–high band.
  - Step lines (readings are whole numbers and hold until the next one); a gap the backend could
    not fill breaks the line.
  - A dashed vertical line marks "now"; the 75/90 thresholds are the overview chart's.
  - Step 18i (ADR-079): a scoped weekly limit open now (e.g. Fable) is an optional line in its
    own colour, shown from its legend toggle. A click opens the window of the line nearest to the
    pointer (a pointer shortcut: the windows page lists the same weeks).
  - Step 18m (ADR-085): with `onselect`, a range of this week can be selected by dragging or with
    Shift and the arrow keys (`select.ts`), up to now. `selection` and the callback carry epoch
    ms; the chart turns them into offsets from this week's start.
-->
<script lang="ts">
import { onMount } from "svelte";
import uPlot from "uplot";
import "uplot/dist/uPlot.min.css";
import { pct, weekdayName } from "../i18n/format";
import { locale, percentText, t } from "../i18n/i18n.svelte";
import type { PaceWeek, WeekPace } from "../ipc/bindings";
import ChartTooltip, { type TooltipRow } from "./ChartTooltip.svelte";
import LegendToggle from "./LegendToggle.svelte";
import { shortDate } from "./model";
import { dayTicks, layerWindow, nearestLayer, type PaceLayer, paceLayout } from "./pace";
import { RangeSelect, type Span } from "./select";
import { chartColors, resolver } from "./theme";
import { tipTop } from "./tooltip";

interface Props {
  pace: WeekPace;
  height?: number;
  /** Screen reader summary (the pace sentence). */
  label: string;
  /** Draw the scoped limits (Step 18i); the legend toggles it through `onscoped`. */
  scoped?: boolean;
  onscoped?: (on: boolean) => void;
  /** The selected range, epoch ms (Step 18m). */
  selection?: Span | null;
  /** Makes the plot selectable; the range is epoch ms. */
  onselect?: (span: Span | null) => void;
}

let {
  pace,
  height = 220,
  label,
  scoped = false,
  onscoped,
  selection = null,
  onselect,
}: Props = $props();
const uid = $props.id();
let keyed = $state(false);
/** The selection as offsets from this week's start. */
const local = $derived(
  selection && pace.starts_at != null
    ? { from: selection.from - pace.starts_at, to: selection.to - pace.starts_at }
    : null,
);
const selectable = $derived(onselect != null && pace.starts_at != null);
const select = new RangeSelect({
  // Up to now: the rest of the week has not happened.
  bounds: () => ({ min: 0, max: Math.min(layout.span, layout.now ?? layout.span) }),
  selected: () => local,
  onselect: (span) => {
    const start = pace.starts_at;
    if (start == null) return;
    onselect?.(span ? { from: start + span.from, to: start + span.to } : null);
  },
  onclick: () => follow(),
});
/** The window a click opens: the line nearest to the pointer. */
let link = $state<number | null>(null);

let host: HTMLDivElement;
let plot: uPlot | null = null;
let visible = $state(false);
let width = $state(0);
let themeEpoch = $state(0);
let tip = $state<{ title: string; rows: TooltipRow[]; x: number; y: number } | null>(null);

const FONT = '11px "Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif';
const Y_SPLITS = [0, 25, 50, 75, 100];
const THRESHOLDS = [75, 90];
const TIP_WIDTH = 200;
/** The weekly limit's colour (`series.ts` `toneOf`). */
const TONE = "--series-2";
/** A scoped limit's colour (`chart/theme.ts`, tone `scoped`). */
const SCOPED_TONE = "--series-3";

const layout = $derived(paceLayout(pace, scoped));
const empty = $derived(layout.xs.length === 0 || layout.layers.length === 0);

function scopedName(name: string): string {
  return t("limit-weekly-scoped", { name });
}

function weekLabel(layer: PaceLayer): string {
  if (layer.role === "current") return t("pace-this-week");
  if (layer.role === "scoped" && layer.scoped) {
    return scopedName(layer.scoped.scope.model ?? layer.scoped.scope.surface ?? "");
  }
  if (layer.role === "previous" && layer.week) return previousName(layer.week);
  return "";
}

/** "Last week" when the line is the week right before this one; its date otherwise (a week
 * without readings in between is not drawn). */
function previousName(week: PaceWeek): string {
  const adjacent = pace.starts_at != null && Math.abs(week.resets_at - pace.starts_at) < 3_600_000;
  return adjacent
    ? t("pace-last-week")
    : t("pace-week-of", { date: shortDate(locale(), week.starts_at) });
}

function dayLabel(offset: number, index: number): string {
  if (pace.starts_at == null) return t("pace-day", { n: index + 1 });
  return weekdayName(locale(), new Date(pace.starts_at + offset).getDay());
}

/** The time a point of the x axis is in this week, for the tooltip title. */
function offsetTitle(offset: number): string {
  if (pace.starts_at == null) return t("pace-day", { n: Math.floor(offset / 86_400_000) + 1 });
  const d = new Date(pace.starts_at + offset);
  return d.toLocaleString(locale(), { weekday: "short", hour: "2-digit", minute: "2-digit" });
}

function drawOverlay(u: uPlot, crit: string, warn: string, ink: string) {
  const { ctx } = u;
  const { left, top, width: w, height: h } = u.bbox;
  ctx.save();
  ctx.lineWidth = Math.max(1, devicePixelRatio);
  ctx.setLineDash([3 * devicePixelRatio, 4 * devicePixelRatio]);
  for (const value of THRESHOLDS) {
    const y = Math.round(u.valToPos(value, "y", true)) + 0.5;
    ctx.strokeStyle = value >= 90 ? crit : warn;
    ctx.beginPath();
    ctx.moveTo(left, y);
    ctx.lineTo(left + w, y);
    ctx.stroke();
  }
  if (layout.now != null && layout.now <= layout.span) {
    const x = Math.round(u.valToPos(layout.now, "x", true)) + 0.5;
    ctx.strokeStyle = ink;
    ctx.setLineDash([2 * devicePixelRatio, 3 * devicePixelRatio]);
    ctx.beginPath();
    ctx.moveTo(x, top);
    ctx.lineTo(x, top + h);
    ctx.stroke();
  }
  ctx.restore();
}

function updateTip(u: uPlot, stroke: (l: PaceLayer) => string) {
  const { left, top, idx } = u.cursor;
  if (idx == null || left == null || top == null || left < 0) {
    tip = null;
    link = null;
    return;
  }
  const at = layout.xs[idx];
  if (at === undefined) return;
  const near = nearestLayer(layout.layers, idx, u.posToVal(top, "y"));
  link = near ? layerWindow(near) : null;
  const rows: TooltipRow[] = [];
  /** Where the hovered values are drawn, px from the plot's top: the tooltip keeps off them. */
  const ys: number[] = [];
  // Scoped limits, this week, then the weeks before it, then the band.
  for (const layer of [...layout.layers].reverse()) {
    if (layer.role === "low" || layer.role === "high") continue;
    const v = layer.values[idx];
    if (v == null) continue;
    ys.push(u.valToPos(v, "y"));
    rows.push({ label: weekLabel(layer), value: percentText(v, false), color: stroke(layer) });
  }
  const low = layout.layers.find((l) => l.role === "low")?.values[idx];
  const high = layout.layers.find((l) => l.role === "high")?.values[idx];
  if (low != null && high != null && pace.band) {
    rows.push({
      label: t("pace-band", { n: pace.band.weeks }),
      value: t("pace-band-value", { low: pct(locale(), low), high: pct(locale(), high) }),
      color: stroke({ key: "band", role: "previous", rank: 3, values: [], week: null }),
    });
  }
  if (rows.length === 0) {
    tip = null;
    return;
  }
  if (link != null && near) {
    rows.push({
      label: t("pace-open", { name: weekLabel(near) }),
      value: "",
      color: "",
      note: true,
    });
  }
  const plotLeft = u.bbox.left / devicePixelRatio;
  const plotTop = u.bbox.top / devicePixelRatio;
  const x = plotLeft + left + 12;
  tip = {
    title: offsetTitle(at),
    rows,
    x: x + TIP_WIDTH > width ? plotLeft + left - TIP_WIDTH - 12 : x,
    y: tipTop(plotTop, u.bbox.height / devicePixelRatio, rows.length, ys),
  };
}

function build(): uPlot {
  const colors = chartColors(host);
  const read = resolver(host);
  const toned = (alpha: number) =>
    read(`color-mix(in srgb, var(${TONE}) ${Math.round(alpha * 100)}%, transparent)`);
  const solid = read(`var(${TONE})`);
  const scopedColor = read(`var(${SCOPED_TONE})`);
  const bandFill = toned(0.12);
  const ink = read("var(--text-2)");
  (read as unknown as { dispose: () => void }).dispose();
  // The previous week is dashed in the limit's colour (Step 18m, G1).
  const stroke = (l: PaceLayer) => (l.role === "scoped" ? scopedColor : solid);
  const stepped = uPlot.paths.stepped?.({ align: 1 });
  const ticks = dayTicks(layout.span);
  const axis = {
    stroke: colors.text,
    font: FONT,
    grid: { stroke: colors.grid, width: 1 },
    ticks: { show: false },
  };
  const loc = locale();
  const lowIndex = layout.layers.findIndex((l) => l.role === "low");
  const highIndex = layout.layers.findIndex((l) => l.role === "high");
  const opts: uPlot.Options = {
    width,
    height,
    pxAlign: 0,
    legend: { show: false },
    scales: {
      x: { time: false, range: () => [0, layout.span] },
      y: { range: () => [0, 100] },
    },
    axes: [
      {
        ...axis,
        splits: () => ticks,
        values: (_u, splits) => splits.map((s) => dayLabel(s, ticks.indexOf(s))),
        size: 28,
      },
      {
        ...axis,
        splits: () => Y_SPLITS,
        values: (_u, splits) => splits.map((v) => pct(loc, v)),
        size: 44,
      },
    ],
    series: [
      {},
      ...layout.layers.map((l) => {
        const edge = l.role === "low" || l.role === "high";
        return {
          stroke: edge ? "transparent" : stroke(l),
          width: edge ? 0 : l.role === "current" || l.role === "scoped" ? 2 : 1.5,
          dash: l.role === "previous" ? [5, 4] : undefined,
          fill: l.role === "current" ? colors.fill.secondary : undefined,
          paths: stepped,
          points: { show: false },
          spanGaps: false,
        };
      }),
    ],
    // uPlot's band fills between two series: the high edge above the low one (1-based).
    bands:
      lowIndex >= 0 && highIndex >= 0
        ? [{ series: [highIndex + 1, lowIndex + 1], fill: bandFill }]
        : [],
    cursor: {
      y: false,
      drag: selectable ? select.drag : { x: false, y: false, setScale: false },
      points: {
        size: (_u, i) =>
          layout.layers[i - 1]?.role === "low" || layout.layers[i - 1]?.role === "high" ? 0 : 7,
        width: 2,
        fill: (u, i) => u.series[i]?.stroke?.toString() ?? colors.text,
      },
    },
    hooks: {
      draw: [(u) => drawOverlay(u, colors.crit, colors.warn, ink)],
      setCursor: [(u) => updateTip(u, stroke)],
      ...(selectable ? select.hooks : {}),
    },
  };
  const data = [layout.xs, ...layout.layers.map((l) => l.values)] as unknown as uPlot.AlignedData;
  return new uPlot(opts, data, host);
}

function destroy() {
  select.detach();
  plot?.destroy();
  plot = null;
  tip = null;
  link = null;
}

function follow() {
  if (link != null) location.hash = `#windows/${link}`;
}

$effect(() => {
  void themeEpoch;
  void locale();
  void layout;
  void height;
  if (!visible || width === 0 || empty) {
    destroy();
    return;
  }
  destroy();
  const built = build();
  plot = built;
  const frame = requestAnimationFrame(() => {
    built.syncRect();
    if (selectable) select.attach(built);
  });
  return () => {
    cancelAnimationFrame(frame);
    destroy();
  };
});

$effect(() => {
  if (plot && width > 0) {
    plot.setSize({ width, height });
    plot.syncRect();
    select.draw(local);
  }
});

$effect(() => {
  void local;
  if (plot) select.draw(local);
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
  const theme = new MutationObserver(() => themeEpoch++);
  theme.observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme"] });
  return () => {
    sizer.disconnect();
    seen.disconnect();
    theme.disconnect();
  };
});
</script>

<div class="chart" style:min-height="{height}px">
  <!-- Selectable (Step 18m): an application, the arrow keys move the cursor and Shift stretches
       a range. Otherwise one image: a click is a pointer shortcut to a week's window, the
       windows page lists the same weeks. -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions, a11y_click_events_have_key_events -->
  <div
    class="plot"
    class:selectable
    class:linked={link != null}
    bind:this={host}
    role={selectable ? "application" : "img"}
    tabindex={selectable ? 0 : undefined}
    aria-label={label}
    aria-describedby={selectable ? `${uid}-keys` : undefined}
    onpointerdown={(e) => {
      keyed = false;
      if (selectable) select.pointerdown(e);
    }}
    onclick={(e) => (selectable ? select.click(e) : follow())}
    onkeydown={selectable ? onkeydown : undefined}
    onfocus={() => {
      if (selectable && select.focus() != null) keyed = true;
    }}
    onblur={() => {
      keyed = false;
      if (selectable) select.blur();
    }}
    onpointerleave={() => {
      if (keyed) return;
      tip = null;
      link = null;
    }}
  ></div>
  {#if selectable}
    <p class="visually-hidden" id="{uid}-keys">{t("chart-select-keys")}</p>
    <p class="visually-hidden" aria-live="polite">{spoken}</p>
  {/if}
  {#if empty}
    <p class="empty">{t("chart-empty")}</p>
  {/if}
  {#if tip}
    <ChartTooltip {...tip} />
  {/if}
</div>
{#if !empty}
  <!-- Identity in words, never weight alone (dataviz). -->
  <ul class="legend">
    {#if pace.current}
      <li><span class="swatch current" aria-hidden="true"></span>{t("pace-this-week")}</li>
    {/if}
    {#each pace.lines as week (week.window_id)}
      <li><span class="swatch previous" aria-hidden="true"></span>{previousName(week)}</li>
    {/each}
    {#if pace.band}
      <li><span class="swatch band" aria-hidden="true"></span>{t("pace-band", { n: pace.band.weeks })}</li>
    {/if}
    {#if pace.now_offset != null}
      <li><span class="swatch now" aria-hidden="true"></span>{t("pace-now")}</li>
    {/if}
    {#if onscoped}
      {#each pace.scoped as s (s.window_id)}
        <LegendToggle
          item={{
            id: `scoped-${s.window_id}`,
            label: scopedName(s.scope.model ?? s.scope.surface ?? ""),
            token: SCOPED_TONE,
            on: scoped,
            onchange: onscoped,
          }}
        />
      {/each}
    {/if}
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
    border-top: 1.5px solid var(--series-2);
  }
  .swatch.current {
    border-top-width: 2px;
  }
  .swatch.previous {
    border-top-style: dashed;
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
  .swatch.band {
    height: 8px;
    border: 0;
    background: color-mix(in srgb, var(--series-2) 18%, transparent);
  }
  .swatch.now {
    width: 0;
    height: 12px;
    border-top: 0;
    border-left: 1px dashed var(--text-2);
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
  .plot :global(.u-cursor-x) {
    border-right: 1px dashed var(--text-3);
  }
  .plot :global(.u-cursor-pt) {
    border-color: var(--surface-1) !important;
  }
</style>
