<!--
  Week day × hour heat map (Step 17a): seven rows in the locale's week order, 24 hour columns,
  local time. One hue, light to dark (sequential, dataviz): five steps of the accent mixed into
  the track colour, and an empty cell stays the track. Hovering or focusing a cell names it in the
  readout line under the grid.

  Step 18i (ADR-079): an ARIA grid with one tab stop. Arrow keys move between cells (Home/End to
  the row's ends, Ctrl+Home/End to the corners); at an edge the key is left to the page, so it
  scrolls. With `href`, a click, Enter or Space on a cell with usage opens the sessions of that
  hour; an empty cell opens nothing.

  Step 18m (G2): with no cell hovered or focused, the readout names the busiest cell, so the line
  under the grid is never an empty band.
-->
<script lang="ts">
import { clock, weekdayName } from "../../../lib/i18n/format";
import { hour12, locale, t } from "../../../lib/i18n/i18n.svelte";
import type { HeatCell } from "../../../lib/ipc/bindings";
import { HEAT_STEPS, heatCell, heatStep, toJsDay, weekOrder } from "../windows/view";

interface Props {
  cells: HeatCell[];
  max: number;
  first: number;
  format: (v: number) => string;
  /** Where a cell with usage leads (its sessions); none makes the cells read-only. */
  href?: ((c: HeatCell) => string) | null;
}

let { cells, max, first, format, href = null }: Props = $props();

const HOURS = 24;
const hours = Array.from({ length: HOURS }, (_, h) => h);
const order = $derived(weekOrder(first));
/** The shown cell (hover or focus), and the grid's one tab stop, as a display row × hour. */
let hovered = $state<HeatCell | null>(null);
let active = $state({ row: 0, hour: 0 });
let grid: HTMLDivElement;
/** The placeholder grid (no cells) takes no focus. */
const live = $derived(cells.length > 0);
/** The busiest cell: the readout's default. */
const busiest = $derived.by(() => {
  let best: HeatCell | null = null;
  for (const c of cells) if ((c.total ?? 0) > (best?.total ?? 0)) best = c;
  return best;
});

function tip(c: HeatCell): string {
  return t("patterns-cell-tip", {
    day: weekdayName(locale(), toJsDay(c.weekday)),
    hour: clock(locale(), c.hour, 0, hour12()),
    total: format(c.total ?? 0),
    mean: format(c.mean ?? 0),
    days: c.active_days,
  });
}

function opens(c: HeatCell | null): c is HeatCell {
  return href != null && c != null && (c.total ?? 0) > 0;
}

function label(c: HeatCell | null, day: number, hour: number): string {
  if (!c) {
    return `${weekdayName(locale(), toJsDay(day))} ${clock(locale(), hour, 0, hour12())}`;
  }
  return opens(c) ? `${tip(c)} · ${t("patterns-cell-open")}` : tip(c);
}

function cellAt(row: number, hour: number): HeatCell | null {
  const d = order[row];
  return d == null ? null : heatCell(cells, d, hour);
}

function onmove(e: PointerEvent) {
  const el = (e.target as HTMLElement).closest<HTMLElement>("[data-row]");
  if (el) hovered = cellAt(Number(el.dataset.row), Number(el.dataset.hour));
}

function open(row: number, hour: number) {
  const c = cellAt(row, hour);
  if (opens(c) && href) location.hash = href(c);
}

function onclick(e: MouseEvent) {
  const el = (e.target as HTMLElement).closest<HTMLElement>("[data-row]");
  if (!el) return;
  const row = Number(el.dataset.row);
  const hour = Number(el.dataset.hour);
  active = { row, hour };
  open(row, hour);
}

function onkeydown(e: KeyboardEvent) {
  if (e.defaultPrevented || e.altKey || e.metaKey || e.shiftKey) return;
  const { row, hour } = active;
  const last = order.length - 1;
  let next: { row: number; hour: number } | null = null;
  if (e.ctrlKey) {
    if (e.key === "Home") next = { row: 0, hour: 0 };
    else if (e.key === "End") next = { row: last, hour: HOURS - 1 };
  } else if (e.key === "Enter" || e.key === " ") {
    e.preventDefault();
    open(row, hour);
    return;
  } else if (e.key === "ArrowLeft" && hour > 0) next = { row, hour: hour - 1 };
  else if (e.key === "ArrowRight" && hour < HOURS - 1) next = { row, hour: hour + 1 };
  else if (e.key === "ArrowUp" && row > 0) next = { row: row - 1, hour };
  else if (e.key === "ArrowDown" && row < last) next = { row: row + 1, hour };
  else if (e.key === "Home") next = { row, hour: 0 };
  else if (e.key === "End") next = { row, hour: HOURS - 1 };
  // No cell that way: the key stays the page's (it scrolls).
  if (!next) return;
  e.preventDefault();
  active = next;
  const el = grid.querySelector<HTMLElement>(`[data-row="${next.row}"][data-hour="${next.hour}"]`);
  el?.focus();
  el?.scrollIntoView({ block: "nearest", inline: "nearest" });
}

function shade(step: number): string {
  return step === 0
    ? "var(--surface-2)"
    : `color-mix(in oklab, var(--accent) ${Math.round((step / HEAT_STEPS) * 90 + 10)}%, var(--surface-2))`;
}
</script>

<!-- svelte-ignore a11y_click_events_have_key_events (keys are handled on the grid) -->
<div
  class="heat"
  bind:this={grid}
  role="grid"
  aria-label={t("patterns-heat-label")}
  aria-readonly={href == null}
  tabindex="-1"
  {onkeydown}
  {onclick}
  onpointermove={onmove}
  onpointerleave={() => (hovered = null)}
  onfocusout={(e) => {
    if (!grid.contains(e.relatedTarget as Node | null)) hovered = null;
  }}
>
  <div class="row" role="row">
    <span role="columnheader"></span>
    {#each hours as h (h)}
      {@const name = clock(locale(), h, 0, hour12())}
      <span class="hour" role="columnheader" aria-label={name}>{h % 3 === 0 ? name : ""}</span>
    {/each}
  </div>
  {#each order as d, row (d)}
    <div class="row" role="row">
      <span class="wd" role="rowheader">{weekdayName(locale(), toJsDay(d))}</span>
      {#each hours as h (h)}
        {@const c = heatCell(cells, d, h)}
        {@const here = active.row === row && active.hour === h}
        <span
          class="cell"
          class:on={c != null && hovered === c}
          class:link={opens(c)}
          role="gridcell"
          tabindex={live && here ? 0 : -1}
          aria-label={label(c, d, h)}
          style:background={shade(heatStep(c?.total ?? 0, max))}
          data-row={row}
          data-hour={h}
          onfocus={() => {
            active = { row, hour: h };
            hovered = c;
          }}
        ></span>
      {/each}
    </div>
  {/each}
</div>
<div class="foot">
  <!-- The cells carry the same text as their names; this line is for the eye. -->
  <p class="readout" aria-hidden="true">
    {#if hovered}
      {tip(hovered)}{opens(hovered) ? ` · ${t("patterns-cell-open")}` : ""}
    {:else if busiest}
      {t("patterns-hour-busiest")} {tip(busiest)}
    {/if}
  </p>
  <span class="legend" aria-hidden="true">
    {t("patterns-heat-legend-low")}
    {#each Array.from({ length: HEAT_STEPS + 1 }, (_, i) => i) as s (s)}
      <span class="swatch" style:background={shade(s)}></span>
    {/each}
    {t("patterns-heat-legend-high")}
  </span>
</div>

<style>
  .heat {
    display: grid;
    grid-template-columns: 40px repeat(24, minmax(10px, 1fr));
    gap: 2px;
    align-items: center;
  }
  .heat:focus {
    outline: none;
  }
  .row {
    display: contents;
  }
  .hour {
    font: 400 10px / 14px var(--font-mono);
    color: var(--text-3);
    white-space: nowrap;
    overflow: visible;
  }
  .wd {
    font: var(--type-caption);
    color: var(--text-2);
  }
  .cell {
    aspect-ratio: 1.4;
    border-radius: 2px;
  }
  .cell.link {
    cursor: pointer;
  }
  .cell.on {
    outline: 2px solid var(--text-1);
    outline-offset: 0;
  }
  .cell:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 1px;
  }
  .foot {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: var(--space-3);
    min-height: 24px;
    margin-top: var(--space-2);
  }
  .readout {
    margin: 0;
    font: var(--type-caption);
    /* A sentence in the UI face, not a mono value: no tightened word gap (base.css). */
    word-spacing: normal;
    color: var(--text-1);
  }
  .legend {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    font: var(--type-caption);
    color: var(--text-2);
    white-space: nowrap;
  }
  .swatch {
    width: 12px;
    height: 12px;
    border-radius: 2px;
  }
  @media (forced-colors: active) {
    .cell,
    .swatch {
      forced-color-adjust: none;
    }
  }
</style>
