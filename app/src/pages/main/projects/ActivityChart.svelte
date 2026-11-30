<!--
  A project's activity (Step 18l, ADR-083): one bar per local day of the page's range (per
  Monday week past 92 days), stacked by model family in the session chart's colors, by cost or
  by tokens. The core sends every day, empty ones too, so the bars add up to the header.

  - A click on a bar (or Enter on the bar the keyboard is on) filters the page's session list to
    it (`span`); the chosen bar stays marked. The page's range does not change.
  - One tab stop: ← → step through bars, Home and End go to the ends; a live region reads the
    tooltip. Canvas, because "All" can span years of weeks.
  - Loaded on demand by the project's page, like the session chart.
-->
<script lang="ts">
import { onMount } from "svelte";
import ChartTooltip, { type TooltipRow } from "../../../lib/chart/ChartTooltip.svelte";
import { resolver } from "../../../lib/chart/theme";
import { locale, t } from "../../../lib/i18n/i18n.svelte";
import type { ActivityStep, TimeRange } from "../../../lib/ipc/bindings";
import { usd } from "../../panel/detail";
import { countOf } from "../overview/view";
import { spanLabel } from "../sessions/filter";
import { axisCount, costAxis, familyLabel, type StackKey } from "../sessions/view";
import { ACTIVITY_HEIGHT, type ActivityChart, type ActivityMetric } from "./view";

interface Props {
  chart: ActivityChart;
  step: ActivityStep;
  metric: ActivityMetric;
  /** The bar the session list is filtered to. */
  selected: TimeRange | null;
  onselect: (span: TimeRange) => void;
}

let { chart, step, metric, selected, onselect }: Props = $props();

const AXIS_W = 52;
const AXIS_H = 20;
const PAD_TOP = 8;
const FONT = '11px "Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif';
const TIP_WIDTH = 200;
/** Least room between two date labels, px. */
const LABEL_GAP = 56;

const uid = $props.id();
let host: HTMLDivElement;
let canvas: HTMLCanvasElement;
let width = $state(0);
let themeEpoch = $state(0);
let hoverAt = $state<number | null>(null);
let keyed = $state(false);

const height = ACTIVITY_HEIGHT;
const plotH = height - AXIS_H - PAD_TOP;
const axis = $derived(costAxis(chart.max));
const plotW = $derived(Math.max(0, width - AXIS_W));
const n = $derived(chart.columns.length);
const slot = $derived(n > 0 ? plotW / n : 0);
const hover = $derived(hoverAt == null ? -1 : chart.columns.findIndex((c) => c.from === hoverAt));
const total = $derived(chart.columns.reduce((a, c) => a + c.total, 0));

function value(v: number): string {
  return metric === "cost" ? t("sessions-usd", { usd: usd(v) }) : t("overview-count", countOf(v));
}

function stackLabel(key: StackKey): string {
  return key === "other" ? t("session-chart-other") : familyLabel(key);
}

/** A bar's date label: day and month, or month and year when the weeks span years. */
function dateLabel(at: number): string {
  const years =
    (chart.columns[n - 1]?.to ?? at) - (chart.columns[0]?.from ?? at) > 400 * 86_400_000;
  const opts: Intl.DateTimeFormatOptions =
    step === "week" && years
      ? { month: "short", year: "2-digit" }
      : { day: "numeric", month: "short" };
  return new Date(at).toLocaleDateString(locale(), opts);
}

const yOf = (v: number) => PAD_TOP + plotH - (v / axis.top) * plotH;

function draw() {
  void themeEpoch;
  if (!canvas || width <= 0) return;
  const dpr = devicePixelRatio || 1;
  canvas.width = Math.round(width * dpr);
  canvas.height = Math.round(height * dpr);
  const ctx = canvas.getContext("2d");
  if (!ctx) return;
  const read = resolver(host);
  const color = {
    text: read("var(--text-3)"),
    grid: read("var(--stroke)"),
    hover: read("color-mix(in oklch, var(--text-1) 6%, transparent)"),
    chosen: read("color-mix(in oklab, var(--accent) 16%, transparent)"),
    rule: read("var(--accent)"),
    stacks: chart.stacks.map((s) => read(`var(${s.token})`)),
  };
  (read as unknown as { dispose: () => void }).dispose();

  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  ctx.clearRect(0, 0, width, height);
  ctx.font = FONT;

  // The chosen bar and the hovered one, behind the bars.
  chart.columns.forEach((c, i) => {
    const x = AXIS_W + i * slot;
    if (selected && c.from === selected.from && c.to === selected.to) {
      ctx.fillStyle = color.chosen;
      ctx.fillRect(x, PAD_TOP, slot, plotH);
      ctx.fillStyle = color.rule;
      ctx.fillRect(x, PAD_TOP + plotH, slot, 2);
    } else if (i === hover) {
      ctx.fillStyle = color.hover;
      ctx.fillRect(x, PAD_TOP, slot, plotH);
    }
  });

  ctx.strokeStyle = color.grid;
  ctx.lineWidth = 1;
  ctx.fillStyle = color.text;
  ctx.textAlign = "right";
  ctx.textBaseline = "middle";
  for (let v = 0; v <= axis.top + axis.step / 2; v += axis.step) {
    const y = Math.round(yOf(v)) + 0.5;
    ctx.beginPath();
    ctx.moveTo(AXIS_W, y);
    ctx.lineTo(width, y);
    ctx.stroke();
    ctx.fillText(metric === "cost" ? value(v) : t("chart-axis-count", axisCount(v)), AXIS_W - 8, y);
  }

  // Bars centered in their slot, at most 24 px wide; a 1 px gap once there is room.
  const barW = Math.max(1, Math.min(24, slot * 0.7));
  const gap = barW >= 6 ? 1 : 0;
  chart.columns.forEach((c, i) => {
    const x = AXIS_W + i * slot + (slot - barW) / 2;
    let base = 0;
    c.values.forEach((v, k) => {
      if (v <= 0) return;
      const y0 = yOf(base);
      const y1 = yOf(base + v);
      base += v;
      const h = y0 - y1 - (gap && base > v ? gap : 0);
      if (h <= 0) return;
      ctx.fillStyle = color.stacks[k] ?? color.text;
      ctx.fillRect(x, y1, barW, Math.max(0.5, h));
    });
  });

  // Date labels: every k-th bar so neighbours keep their distance.
  ctx.fillStyle = color.text;
  ctx.textAlign = "center";
  ctx.textBaseline = "alphabetic";
  const every = Math.max(1, Math.ceil(LABEL_GAP / Math.max(1, slot)));
  chart.columns.forEach((c, i) => {
    if ((n - 1 - i) % every !== 0) return;
    const x = AXIS_W + i * slot + slot / 2;
    // The newest bar is always labeled: near the edge its label ends at the edge instead.
    const label = dateLabel(c.from);
    const half = ctx.measureText(label).width / 2;
    if (x - half < AXIS_W) return;
    ctx.fillText(label, Math.min(x, width - half), height - 4);
  });
}

$effect(draw);

const tip = $derived.by(() => {
  const c = hover >= 0 ? chart.columns[hover] : undefined;
  if (!c) return null;
  const rows: TooltipRow[] = [];
  chart.stacks.forEach((s, k) => {
    const v = c.values[k] ?? 0;
    if (v > 0) rows.push({ label: stackLabel(s.key), value: value(v), color: `var(${s.token})` });
  });
  if (rows.length === 0)
    rows.push({ label: t("project-activity-idle"), value: "", color: "", note: true });
  else if (rows.length > 1)
    rows.push({ label: t("project-activity-total"), value: value(c.total), color: "", note: true });
  rows.push({ label: t("project-activity-click"), value: "", color: "", note: true });
  const x = AXIS_W + (hover + 1) * slot + 8;
  const left = Math.min(Math.max(0, x), Math.max(0, width - TIP_WIDTH));
  return { title: spanLabel(locale(), c), rows, x: left, y: PAD_TOP };
});

const spoken = $derived(
  tip && keyed
    ? [tip.title, ...tip.rows.map((r) => (r.value ? `${r.label} ${r.value}` : r.label))].join(", ")
    : "",
);

function indexAt(e: PointerEvent | MouseEvent): number {
  const x = e.clientX - canvas.getBoundingClientRect().left - AXIS_W;
  if (x < 0 || slot <= 0) return -1;
  const i = Math.floor(x / slot);
  return i < n ? i : -1;
}

function onpointermove(e: PointerEvent) {
  keyed = false;
  const i = indexAt(e);
  hoverAt = i >= 0 ? (chart.columns[i]?.from ?? null) : null;
}

function onpointerleave() {
  if (!keyed) hoverAt = null;
}

function choose(i: number) {
  const c = chart.columns[i];
  if (c) onselect({ from: c.from, to: c.to });
}

function onclick(e: MouseEvent) {
  const i = indexAt(e);
  if (i >= 0) choose(i);
}

function onkeydown(e: KeyboardEvent) {
  if (n === 0) return;
  let i = hover;
  if (e.key === "ArrowRight") i = i < 0 ? 0 : Math.min(n - 1, i + 1);
  else if (e.key === "ArrowLeft") i = i < 0 ? n - 1 : Math.max(0, i - 1);
  else if (e.key === "Home") i = 0;
  else if (e.key === "End") i = n - 1;
  else if (e.key === "Escape" && hoverAt != null) i = -1;
  else if ((e.key === "Enter" || e.key === " ") && hover >= 0) {
    e.preventDefault();
    choose(hover);
    return;
  } else return;
  e.preventDefault();
  keyed = i >= 0;
  hoverAt = i >= 0 ? (chart.columns[i]?.from ?? null) : null;
}

function onblur() {
  if (!keyed) return;
  keyed = false;
  hoverAt = null;
}

onMount(() => {
  const sizer = new ResizeObserver(([entry]) => {
    width = Math.floor(entry?.contentRect.width ?? 0);
  });
  sizer.observe(host);
  const theme = new MutationObserver(() => themeEpoch++);
  theme.observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme"] });
  const scheme = matchMedia("(prefers-color-scheme: dark)");
  const onScheme = () => themeEpoch++;
  scheme.addEventListener("change", onScheme);
  return () => {
    sizer.disconnect();
    theme.disconnect();
    scheme.removeEventListener("change", onScheme);
  };
});
</script>

<div class="activity">
  <div class="plot" bind:this={host} style:height="{height}px">
    <!-- An application: the arrow keys belong to the chart, the hint says which (Svelte's a11y
         table does not count `application` as interactive). -->
    <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
    <div
      class="surface"
      role="application"
      tabindex="0"
      aria-label={t(step === "week" ? "project-activity-alt-week" : "project-activity-alt-day", { total: value(total) })}
      aria-describedby="{uid}-keys"
      {onpointermove}
      {onpointerleave}
      {onclick}
      {onkeydown}
      {onblur}
    >
      <canvas bind:this={canvas} style:width="{width}px" style:height="{height}px"></canvas>
    </div>
    {#if tip}
      <ChartTooltip {...tip} />
    {/if}
    <p class="visually-hidden" id="{uid}-keys">{t("project-activity-keys")}</p>
    <p class="visually-hidden" aria-live="polite">{spoken}</p>
  </div>
  <ul class="legend">
    {#each chart.stacks as s, k (s.key)}
      <li>
        <span class="swatch" style:--swatch="var({s.token})" aria-hidden="true"></span>
        <span>{stackLabel(s.key)}</span>
        <span class="readout">{value(chart.columns.reduce((a, c) => a + (c.values[k] ?? 0), 0))}</span>
      </li>
    {/each}
  </ul>
</div>

<style>
  .activity {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  .plot {
    position: relative;
  }
  .surface {
    cursor: pointer;
    border-radius: var(--radius-control);
  }
  .surface:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
  }
  canvas {
    display: block;
  }
  .legend {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1) var(--space-4);
    margin: 0;
    padding: 0 0 0 52px;
    list-style: none;
    font: var(--type-caption);
    color: var(--text-2);
  }
  .legend li {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
  }
  .readout {
    color: var(--text-1);
    font-family: var(--font-mono);
  }
  .swatch {
    width: 10px;
    height: 10px;
    border-radius: 2px;
    background: var(--swatch);
  }
  @media (forced-colors: active) {
    .swatch {
      forced-color-adjust: none;
    }
  }
</style>
