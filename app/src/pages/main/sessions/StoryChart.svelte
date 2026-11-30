<!--
  The session detail's chart (Step 16a, Step 18l): three strips on one time axis.

  - Cost per bucket as bars stacked by model family, over the limit windows the session touched
    (faint bands; a window that hit its limit has a critical rule along its top, Step 18j).
  - The main session's context (ADR-083): a stepped line in neutral ink, carried through buckets
    without a request (context is a state), with each compaction as a vertical mark at its own
    moment whose top is the context before it (filled: automatic, hollow: manual). A session
    whose raw events retention pruned shows a one-line note in the strip's place instead.
  - The subagents, one bar per subagent on up to six lanes the core placed; uncolored, the
    tooltip and the "Subagents" card name them. A click scrolls to the card's row.

  - Canvas, because a long session has up to 1,500 buckets. Colors come from the design tokens
    through a probe (`lib/chart/theme.ts`), read again on a theme change.
  - One tooltip for all strips: the bucket under the pointer, whichever strip it is over. The
    chart is one tab stop; ← → step through buckets, Home and End go to the ends, and a live
    region reads the tooltip. The bucket is kept by its time, so a live refresh keeps it.
  - Loaded on demand by the detail (the sessions page's first load stays inside its budget).
-->
<script lang="ts">
import { onMount } from "svelte";
import ChartTooltip, { type TooltipRow } from "../../../lib/chart/ChartTooltip.svelte";
import type { ChartBand } from "../../../lib/chart/model";
import { tickLabel, tooltipTime } from "../../../lib/chart/model";
import { resolver } from "../../../lib/chart/theme";
import { hour12, locale, t } from "../../../lib/i18n/i18n.svelte";
import type {
  CompactMark,
  ContextPoint,
  RawCoverage,
  SubagentRow,
} from "../../../lib/ipc/bindings";
import { usd } from "../../panel/detail";
import { countOf } from "../overview/view";
import {
  axisCount,
  type CostChart,
  compactsIn,
  contextAt,
  contextMax,
  costAxis,
  costTicks,
  familyLabel,
  modelLabel,
  runningIn,
  STORY,
  type StackKey,
  stackMax,
  storyLayout,
  usedLanes,
} from "./view";

interface Props {
  chart: CostChart;
  bands: readonly ChartBand[];
  context: readonly ContextPoint[];
  coverage: RawCoverage;
  compacts: readonly CompactMark[];
  subagents: readonly SubagentRow[];
  /** Subagents without a lane: "and N more". */
  unplaced: number;
  /** A subagent bar was clicked (or Enter on a bucket with one running). */
  onsubagent?: (id: number) => void;
}

let { chart, bands, context, coverage, compacts, subagents, unplaced, onsubagent }: Props =
  $props();

const AXIS_W = 52;
const FONT = '11px "Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif';
const TIP_WIDTH = 220;
/** Height of the rule that marks a window which hit its limit, px. */
const HIT_RULE = 3;
/** Radius of a compaction mark's head, px. */
const MARK_R = 3;
/** Subagents the tooltip names before "and N more". */
const TIP_AGENTS = 3;

const uid = $props.id();
let host: HTMLDivElement;
let canvas: HTMLCanvasElement;
let width = $state(0);
let themeEpoch = $state(0);
/** Start of the bucket the tooltip reads; kept across refreshes. */
let hoverAt = $state<number | null>(null);
/** The keyboard moved the tooltip: the live region reads it. */
let keyed = $state(false);
let overAgent = $state(false);

const lanes = $derived(usedLanes(subagents));
const layout = $derived(storyLayout(lanes));
const height = $derived(layout.height);
const from = $derived(chart.xs[0] ?? 0);
const to = $derived((chart.xs[chart.xs.length - 1] ?? 0) + chart.bucketMs);
const axis = $derived(costAxis(stackMax(chart)));
const ctxAxis = $derived(costAxis(contextMax(context, compacts)));
const ticks = $derived(costTicks(from, to));
const plotW = $derived(Math.max(0, width - AXIS_W));
const showContext = $derived(coverage !== "none");
const hover = $derived(hoverAt == null ? -1 : chart.xs.indexOf(hoverAt));

const totals = $derived(
  chart.stacks.map((s) => ({ ...s, total: s.values.reduce((a, b) => a + b, 0) })),
);
const total = $derived(totals.reduce((a, s) => a + s.total, 0));
const marks = $derived({
  auto: compacts.some((c) => c.trigger !== "manual"),
  manual: compacts.some((c) => c.trigger === "manual"),
});

function stackLabel(key: StackKey): string {
  return key === "other" ? t("session-chart-other") : familyLabel(key);
}

function money(micro: number): string {
  return t("sessions-usd", { usd: usd(micro) });
}

function tokens(n: number): string {
  return t("overview-count", countOf(n));
}

const xOf = (at: number) => AXIS_W + ((at - from) / Math.max(1, to - from)) * plotW;
const yCost = (micro: number) => STORY.padTop + STORY.cost - (micro / axis.top) * STORY.cost;
const yCtx = (n: number) => layout.context + STORY.context - (n / ctxAxis.top) * STORY.context;
const yLane = (lane: number) => layout.lanes + lane * (STORY.lane + STORY.laneGap);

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
    ink: read("var(--text-2)"),
    grid: read("var(--stroke)"),
    surface: read("var(--surface-1)"),
    hover: read("color-mix(in oklch, var(--text-1) 6%, transparent)"),
    window: read("color-mix(in oklch, var(--text-1) 4%, transparent)"),
    hit: read("color-mix(in oklab, var(--signal-crit) 75%, transparent)"),
    estimated: read("color-mix(in oklch, var(--text-2) 8%, transparent)"),
    agent: read("color-mix(in oklab, var(--text-2) 70%, transparent)"),
    stacks: chart.stacks.map((s) => read(`var(${s.token})`)),
  };
  (read as unknown as { dispose: () => void }).dispose();

  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  ctx.clearRect(0, 0, width, height);
  ctx.font = FONT;

  const slot = (chart.bucketMs / Math.max(1, to - from)) * plotW;
  const plotBottom = height - STORY.axis;

  // The hovered bucket, through every strip.
  if (hover >= 0) {
    ctx.fillStyle = color.hover;
    ctx.fillRect(xOf(chart.xs[hover] ?? 0), STORY.padTop, slot, plotBottom - STORY.padTop);
  }

  // Window bands behind the cost bars, alternating so neighbouring windows stay apart.
  let alt = false;
  for (const band of bands) {
    const x0 = xOf(Math.max(band.from, from));
    const x1 = xOf(Math.min(band.to, to));
    if (x1 <= x0) continue;
    if (band.kind === "window") {
      alt = !alt;
      if (!alt) continue;
    }
    if (band.kind === "hit") {
      ctx.fillStyle = color.hit;
      ctx.fillRect(x0, STORY.padTop, x1 - x0, HIT_RULE);
      continue;
    }
    ctx.fillStyle = band.kind === "estimated" ? color.estimated : color.window;
    ctx.fillRect(x0, STORY.padTop, x1 - x0, STORY.cost);
  }

  // Grid and the axes: cost in four steps, context in two (the strip is short).
  ctx.strokeStyle = color.grid;
  ctx.lineWidth = 1;
  ctx.fillStyle = color.text;
  ctx.textAlign = "right";
  ctx.textBaseline = "middle";
  const rule = (y: number, label: string) => {
    const yy = Math.round(y) + 0.5;
    ctx.beginPath();
    ctx.moveTo(AXIS_W, yy);
    ctx.lineTo(width, yy);
    ctx.stroke();
    ctx.fillText(label, AXIS_W - 8, yy);
  };
  for (let v = 0; v <= axis.top + axis.step / 2; v += axis.step) rule(yCost(v), money(v));
  if (showContext) {
    const step = ctxAxis.step * 2;
    for (let v = 0; v <= ctxAxis.top + step / 2; v += step)
      rule(yCtx(v), t("chart-axis-count", axisCount(v)));
  }

  // Bars: a slot per bucket, stacked bottom up in `STACKS` order.
  const gap = slot >= 4 ? 1 : 0;
  const barW = Math.max(1, slot - gap);
  chart.xs.forEach((at, i) => {
    const x = xOf(at);
    let base = 0;
    chart.stacks.forEach((s, k) => {
      const v = s.values[i] ?? 0;
      if (v <= 0) return;
      const y0 = yCost(base);
      const y1 = yCost(base + v);
      base += v;
      const h = y0 - y1 - (gap && base > v ? gap : 0);
      if (h <= 0) return;
      ctx.fillStyle = color.stacks[k] ?? color.text;
      ctx.fillRect(x, y1, barW, Math.max(0.5, h));
    });
  });

  if (showContext) {
    // A stepped line: each point holds until the next one, the last to its bucket's end.
    ctx.strokeStyle = color.ink;
    ctx.lineWidth = 1.5;
    ctx.lineJoin = "miter";
    ctx.beginPath();
    context.forEach((p, i) => {
      const x = xOf(p.at);
      const y = yCtx(p.tokens);
      if (i === 0) ctx.moveTo(x, y);
      else ctx.lineTo(x, y);
      const next = context[i + 1];
      ctx.lineTo(next ? xOf(next.at) : Math.min(xOf(p.at + chart.bucketMs), width), y);
    });
    ctx.stroke();

    // Compactions at their own moment; the head at the context before, the base when unknown.
    ctx.lineWidth = 1;
    for (const c of compacts) {
      const x = Math.round(xOf(Math.min(Math.max(c.at, from), to))) + 0.5;
      const top = yCtx(c.pre_tokens ?? 0);
      ctx.beginPath();
      ctx.moveTo(x, yCtx(0));
      ctx.lineTo(x, top);
      ctx.stroke();
      ctx.beginPath();
      ctx.arc(x, top, MARK_R, 0, Math.PI * 2);
      if (c.trigger === "manual") {
        ctx.fillStyle = color.surface;
        ctx.fill();
        ctx.stroke();
      } else {
        ctx.fillStyle = color.ink;
        ctx.fill();
      }
    }
  }

  // Subagents on their lanes; at least 2 px so a short one still shows.
  ctx.fillStyle = color.agent;
  for (const a of subagents) {
    if (a.lane == null || a.first_ts == null || a.last_ts == null) continue;
    const x0 = xOf(Math.max(a.first_ts, from));
    const x1 = xOf(Math.min(a.last_ts, to));
    ctx.fillRect(x0, yLane(a.lane), Math.max(2, x1 - x0), STORY.lane);
  }

  // Time labels, in text ink again.
  ctx.fillStyle = color.text;
  ctx.textAlign = "center";
  ctx.textBaseline = "alphabetic";
  const span = to - from;
  for (const at of ticks) {
    const x = xOf(at);
    if (x < AXIS_W + 16 || x > width - 16) continue;
    ctx.fillText(tickLabel(locale(), hour12(), at, span), x, height - 4);
  }
}

$effect(draw);

/** The tooltip of the hovered bucket, rebuilt from fresh data on every refresh. */
const tip = $derived.by(() => {
  if (hover < 0 || hoverAt == null) return null;
  const start = hoverAt;
  const end = start + chart.bucketMs;
  const rows: TooltipRow[] = [];
  for (const s of chart.stacks) {
    const v = s.values[hover] ?? 0;
    if (v > 0) rows.push({ label: stackLabel(s.key), value: money(v), color: `var(${s.token})` });
  }
  if (showContext) {
    const c = contextAt(context, start);
    if (c) {
      rows.push({
        label: t(c.carried ? "session-chart-context-carried" : "session-chart-context"),
        value: tokens(c.tokens),
        color: "var(--text-2)",
      });
    }
  }
  for (const c of compactsIn(compacts, start, end)) {
    rows.push({
      label: t(
        c.trigger === "manual" ? "session-chart-compact-manual" : "session-chart-compact-auto",
      ),
      value: c.pre_tokens != null ? tokens(c.pre_tokens) : "",
      color: "",
      note: true,
    });
  }
  const running = runningIn(subagents, start, end);
  for (const a of running.slice(0, TIP_AGENTS)) {
    rows.push({
      label: a.title ?? t("session-subagent-untitled"),
      value: "",
      color: "color-mix(in oklab, var(--text-2) 70%, transparent)",
    });
  }
  if (running.length > TIP_AGENTS) {
    rows.push({
      label: t("session-chart-agents-more", { n: running.length - TIP_AGENTS }),
      value: "",
      color: "",
      note: true,
    });
  }
  if (bands.some((b) => b.kind === "hit" && b.from <= start && start < b.to)) {
    rows.push({ label: t("chart-hit-limit"), value: "", color: "", note: true });
  }
  const x = xOf(start) + (chart.bucketMs / Math.max(1, to - from)) * plotW + 12;
  const left = Math.min(Math.max(0, x), Math.max(0, width - TIP_WIDTH));
  return { title: tooltipTime(locale(), hour12(), start), rows, x: left, y: STORY.padTop };
});

/** The tooltip as one sentence, for the live region. */
const spoken = $derived(
  tip && keyed
    ? [tip.title, ...tip.rows.map((r) => (r.value ? `${r.label} ${r.value}` : r.label))].join(", ")
    : "",
);

/** The bucket at `x` px, or none in a gap between buckets. */
function bucketAt(x: number): number | null {
  if (x < AXIS_W || chart.xs.length === 0) return null;
  const at = from + ((x - AXIS_W) / Math.max(1, plotW)) * (to - from);
  let found: number | null = null;
  for (let i = 0; i < chart.xs.length; i++) {
    const start = chart.xs[i] ?? 0;
    if (start > at) break;
    if (at < start + chart.bucketMs) found = start;
  }
  return found;
}

/** The subagent bar at a point of the strip; bars are at least 2 px wide, so is the hit. */
function agentAt(x: number, y: number): SubagentRow | null {
  if (lanes === 0 || y < layout.lanes) return null;
  const lane = Math.floor((y - layout.lanes) / (STORY.lane + STORY.laneGap));
  if (lane >= lanes) return null;
  return (
    subagents.find((a) => {
      if (a.lane !== lane || a.first_ts == null || a.last_ts == null) return false;
      const x0 = xOf(Math.max(a.first_ts, from));
      return x >= x0 - 1 && x <= Math.max(x0 + 2, xOf(Math.min(a.last_ts, to))) + 1;
    }) ?? null
  );
}

function point(e: PointerEvent | MouseEvent) {
  const rect = canvas.getBoundingClientRect();
  return { x: e.clientX - rect.left, y: e.clientY - rect.top };
}

function onpointermove(e: PointerEvent) {
  const { x, y } = point(e);
  keyed = false;
  hoverAt = bucketAt(x);
  overAgent = onsubagent != null && agentAt(x, y) != null;
}

function onpointerleave() {
  if (keyed) return;
  hoverAt = null;
  overAgent = false;
}

function onclick(e: MouseEvent) {
  const { x, y } = point(e);
  const a = agentAt(x, y);
  if (a) onsubagent?.(a.id);
}

function onkeydown(e: KeyboardEvent) {
  const n = chart.xs.length;
  if (n === 0) return;
  let i = hover;
  if (e.key === "ArrowRight") i = i < 0 ? 0 : Math.min(n - 1, i + 1);
  else if (e.key === "ArrowLeft") i = i < 0 ? n - 1 : Math.max(0, i - 1);
  else if (e.key === "Home") i = 0;
  else if (e.key === "End") i = n - 1;
  else if (e.key === "Escape" && hoverAt != null) i = -1;
  else if (e.key === "Enter" && hoverAt != null) {
    const a = runningIn(subagents, hoverAt, hoverAt + chart.bucketMs)[0];
    if (a) onsubagent?.(a.id);
    return;
  } else return;
  e.preventDefault();
  keyed = i >= 0;
  hoverAt = i >= 0 ? (chart.xs[i] ?? null) : null;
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

<div class="story">
  <div class="plot" bind:this={host} style:height="{height}px">
    <!-- An application: the arrow keys belong to the chart, the hint says which (Svelte's a11y
         table does not count `application` as interactive). -->
    <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
    <div
      class="surface"
      class:pointer={overAgent}
      role="application"
      tabindex="0"
      aria-label={t("session-chart-alt", { total: money(total) })}
      aria-describedby="{uid}-keys"
      {onpointermove}
      {onpointerleave}
      {onclick}
      {onkeydown}
      {onblur}
    >
      <canvas bind:this={canvas} style:width="{width}px" style:height="{height}px"></canvas>
    </div>
    {#if !showContext}
      <!-- In the context strip's place, so the strips below keep their position. -->
      <p
        class="pruned"
        style:top="{layout.context}px"
        style:height="{STORY.context}px"
        style:left="{AXIS_W}px"
      >{t("session-chart-context-pruned")}</p>
    {/if}
    {#if tip}
      <ChartTooltip {...tip} />
    {/if}
    <p class="visually-hidden" id="{uid}-keys">{t("session-chart-keys")}</p>
    <p class="visually-hidden" aria-live="polite">{spoken}</p>
  </div>
  <ul class="legend">
    {#each totals as s (s.key)}
      <li title={s.models.map(modelLabel).join(", ")}>
        <span class="swatch" style:--swatch="var({s.token})" aria-hidden="true"></span>
        <span>{stackLabel(s.key)}</span>
        <span class="readout">{money(s.total)}</span>
      </li>
    {/each}
    {#if bands.some((b) => b.kind === "hit")}
      <li>
        <span class="swatch hit" aria-hidden="true"></span>
        <span>{t("chart-hit-limit")}</span>
      </li>
    {/if}
    {#if showContext && context.length > 0}
      <li title={t("session-chart-context-tip")}>
        <span class="swatch line" aria-hidden="true"></span>
        <span>{t("session-chart-context")}</span>
      </li>
    {/if}
    {#if showContext && marks.auto}
      <li>
        <span class="swatch mark" aria-hidden="true"></span>
        <span>{t("session-chart-compact-auto")}</span>
      </li>
    {/if}
    {#if showContext && marks.manual}
      <li>
        <span class="swatch mark hollow" aria-hidden="true"></span>
        <span>{t("session-chart-compact-manual")}</span>
      </li>
    {/if}
    {#if lanes === 0 && unplaced > 0}
      <!-- No lane at all: only unknown times leave a subagent off an empty strip. -->
      <li>{t("session-chart-agents-untimed", { n: unplaced })}</li>
    {:else if lanes > 0}
      <li>
        <span class="swatch agent" aria-hidden="true"></span>
        <span>{t("session-subagents")}</span>
        {#if unplaced > 0}
          <span class="more">{t("session-chart-agents-more", { n: unplaced })}</span>
        {/if}
      </li>
    {/if}
  </ul>
</div>

<style>
  .story {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  .plot {
    position: relative;
  }
  .surface {
    border-radius: var(--radius-control);
  }
  .surface:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
  }
  .surface.pointer {
    cursor: pointer;
  }
  canvas {
    display: block;
  }
  .pruned {
    position: absolute;
    right: 0;
    display: flex;
    align-items: center;
    margin: 0;
    padding: 0 var(--space-3);
    border: 1px dashed var(--stroke);
    border-radius: var(--radius-control);
    font: var(--type-caption);
    color: var(--text-2);
    pointer-events: none;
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
  }
  .more {
    color: var(--text-2);
  }
  .swatch {
    width: 10px;
    height: 10px;
    border-radius: 2px;
    background: var(--swatch);
  }
  /* The rule along the top of a window that hit its limit. */
  .swatch.hit {
    height: 3px;
    border-radius: 0;
    background: color-mix(in oklab, var(--signal-crit) 75%, transparent);
  }
  .swatch.line {
    height: 2px;
    border-radius: 0;
    background: var(--text-2);
  }
  .swatch.mark {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    border: 1px solid var(--text-2);
    background: var(--text-2);
  }
  .swatch.mark.hollow {
    background: var(--surface-1);
  }
  .swatch.agent {
    height: 6px;
    border-radius: 0;
    background: color-mix(in oklab, var(--text-2) 70%, transparent);
  }
  @media (forced-colors: active) {
    .swatch {
      forced-color-adjust: none;
    }
  }
</style>
