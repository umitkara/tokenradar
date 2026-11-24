<!--
  Model mix by week (Step 17a): each local week's API-equivalent cost split by model family, as
  stacked shares (0–100 %). Colour follows the family (design-language.md), the stack order is
  the backend's (Opus at the bottom). A legend names every family; hovering a week lists its
  shares. A single week has no trend to draw: it is one stacked column with its shares written
  in the legend (Step 18g-b).

  Step 18i (ADR-079): `scale` "cost" stacks the weeks' cost itself, so a busy week stands taller
  than a quiet one; a click on a week opens the weekly window it overlaps most (a pointer
  shortcut: the windows page lists the same weeks for the keyboard).
-->
<script lang="ts">
import { pct } from "../../../lib/i18n/format";
import { locale, t } from "../../../lib/i18n/i18n.svelte";
import type { MixTrend, MixWeek, ModelFamily } from "../../../lib/ipc/bindings";
import { usd } from "../../panel/detail";
import { hrefFor } from "../router";
import { familyLabel } from "../sessions/view";
import type { MixScale } from "../windows/filter";
import { familyColor, mixShares, nearestIndex, stackMax, stackPaths } from "../windows/view";

let { trend, scale = "share" }: { trend: MixTrend; scale?: MixScale } = $props();

const W = 600;
const H = 140;
let hover = $state<number | null>(null);

const shares = $derived(mixShares(trend));
const costs = $derived(trend.families.map((_, f) => trend.weeks.map((w) => w.parts[f] ?? 0)));
const byCost = $derived(scale === "cost");
const top = $derived(byCost ? stackMax(costs) : 100);
const paths = $derived(stackPaths(byCost ? costs : shares, W, H, top));
const hoverWeek = $derived(hover != null ? (trend.weeks[hover] ?? null) : null);
const single = $derived(trend.weeks.length === 1);

function name(f: ModelFamily | null): string {
  return f == null ? t("session-chart-other") : familyLabel(f);
}

function week(ms: number): string {
  return new Date(ms).toLocaleDateString(locale(), { day: "numeric", month: "short" });
}

function money(micro: number): string {
  return t("sessions-usd", { usd: usd(micro) });
}

function tip(i: number): string {
  const w = trend.weeks[i];
  if (!w) return "";
  const parts = trend.families
    .map((f, k) => ({ f, v: shares[k]?.[i] ?? 0, c: costs[k]?.[i] ?? 0 }))
    .filter((p) => p.v > 0)
    .map((p) => `${name(p.f)} ${byCost ? money(p.c) : pct(locale(), p.v)}`)
    .join(", ");
  const text = t("patterns-mix-tip", { when: week(w.starts_at), parts: parts || t("value-none") });
  return byCost ? `${text} · ${t("patterns-mix-total", { cost: money(w.total) })}` : text;
}

/**
 * " · click to open the weekly window 4 Nov – 11 Nov": that window runs reset to reset, not along
 * the calendar week, so its days (and cost) differ from the column's; the text says which.
 */
function openText(w: MixWeek): string {
  if (w.window_id == null || w.window_starts_at == null || w.window_resets_at == null) return "";
  return ` · ${t("patterns-mix-open", { from: week(w.window_starts_at), to: week(w.window_resets_at) })}`;
}

function open() {
  const id = hoverWeek?.window_id;
  if (id != null) location.hash = hrefFor("windows", String(id));
}

function onmove(e: PointerEvent) {
  const box = (e.currentTarget as SVGElement).getBoundingClientRect();
  hover = nearestIndex((e.clientX - box.left) / Math.max(1, box.width), trend.weeks.length);
}
</script>

<ul class="legend">
  {#each trend.families as f, i (f ?? `other-${i}`)}
    <li>
      <span class="swatch" style:background={familyColor(f)}></span>{name(f)}
      {#if single}<span class="share">{pct(locale(), shares[i]?.[0] ?? 0)}</span>{/if}
    </li>
  {/each}
</ul>
{#if single}
  <!-- One week: a column of its shares, bottom to top in the stack's order. -->
  <div class="single" role="img" aria-label={tip(0)}>
    <div class="column">
      {#each trend.families as f, i (f ?? `other-${i}`)}
        {@const v = shares[i]?.[0] ?? 0}
        {#if v > 0}<span style:flex-grow={v} style:background={familyColor(f)}></span>{/if}
      {/each}
    </div>
  </div>
  <div class="axis" aria-hidden="true">
    <span>{trend.weeks[0] ? week(trend.weeks[0].starts_at) : ""}</span>
  </div>
  <p class="readout">{t("patterns-mix-single")}</p>
{:else}
<div class="plot">
{#if byCost}<span class="ymax readout-dim">{money(top)}</span>{/if}
<!-- A click on a week is a pointer shortcut to its window (the windows page has the same weeks). -->
<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
<svg
  viewBox="0 0 {W} {H}"
  preserveAspectRatio="none"
  role="img"
  aria-label={t("patterns-mix")}
  class:linked={hoverWeek?.window_id != null}
  onpointermove={onmove}
  onpointerleave={() => (hover = null)}
  onclick={open}
>
  {#each paths as d, i (i)}
    <path
      {d}
      fill={familyColor(trend.families[i] ?? null)}
      stroke="var(--surface-0-solid)"
      stroke-width="2"
      vector-effect="non-scaling-stroke"
    />
  {/each}
  {#if hover != null && trend.weeks.length > 1}
    {@const x = (hover / (trend.weeks.length - 1)) * W}
    <line x1={x} x2={x} y1="0" y2={H} class="cross" vector-effect="non-scaling-stroke" />
  {/if}
</svg>
</div>
<div class="axis" aria-hidden="true">
  <span>{trend.weeks[0] ? week(trend.weeks[0].starts_at) : ""}</span>
  <span>{trend.weeks.at(-1) ? week(trend.weeks.at(-1)?.starts_at ?? 0) : ""}</span>
</div>
<p class="readout" role="status">
  {hover != null ? tip(hover) : ""}{hoverWeek ? openText(hoverWeek) : ""}
</p>
{/if}
<p class="note">{t("patterns-mix-note")}</p>

<style>
  .legend {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1) var(--space-3);
    margin: 0 0 var(--space-2);
    padding: 0;
    list-style: none;
    font: var(--type-caption);
  }
  .legend li {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
  }
  .swatch {
    width: 10px;
    height: 10px;
    border-radius: 2px;
  }
  .plot {
    position: relative;
  }
  svg {
    display: block;
    width: 100%;
    height: 140px;
  }
  svg.linked {
    cursor: pointer;
  }
  .ymax {
    position: absolute;
    top: 0;
    left: 0;
    padding: 0 var(--space-1);
    font: 400 10px / 14px var(--font-mono);
    color: var(--text-2);
    background: color-mix(in oklab, var(--surface-1) 80%, transparent);
    pointer-events: none;
  }
  .share {
    color: var(--text-2);
    font-family: var(--font-mono);
  }
  .single {
    height: 140px;
  }
  .column {
    display: flex;
    flex-direction: column-reverse;
    width: 56px;
    height: 100%;
    gap: 2px;
  }
  .column span {
    flex: 0 1 0;
    min-height: 2px;
    border-radius: 2px;
  }
  .cross {
    stroke: var(--text-1);
    stroke-width: 1;
  }
  .axis {
    display: flex;
    justify-content: space-between;
    font: 400 10px / 14px var(--font-mono);
    color: var(--text-3);
  }
  .readout {
    margin: var(--space-1) 0 0;
    min-height: 18px;
    font: var(--type-caption);
  }
  .note {
    margin: 0;
    font: var(--type-caption);
    color: var(--text-2);
  }
</style>
