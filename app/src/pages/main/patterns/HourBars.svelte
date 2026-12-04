<!--
  Time of day (Step 17a): for each hour, the average per weekday next to the average per weekend
  day, on one scale. Two series, so a legend.

  Step 18m (ADR-085): the pair fills about 70 % of its slot (G3: full-width bars ran into one
  block), the tallest value is written on the top line, and the reading row under the bars names
  the hovered (or keyboard) hour; with neither, the busiest one. A click, or Enter, opens that
  hour's sessions on every day of the range (`href`). The bars are one tab stop: ←/→ move,
  Home/End go to the ends, Esc lets go.
-->
<script lang="ts">
import { clock } from "../../../lib/i18n/format";
import { hour12, locale, t } from "../../../lib/i18n/i18n.svelte";
import type { HourSplit } from "../../../lib/ipc/bindings";
import { barHeight } from "../windows/view";

interface Props {
  hours: HourSplit[];
  format: (v: number) => string;
  /** An hour's sessions on every day of the range; without it the bars are an image. */
  href?: (hour: number) => string;
}

let { hours, format, href }: Props = $props();

const uid = $props.id();
let hovered = $state<number | null>(null);
let keyed = $state(false);
const max = $derived(Math.max(0, ...hours.flatMap((h) => [h.weekday ?? 0, h.weekend ?? 0])));
/** The busiest hour: the reading row's default. */
const busiest = $derived.by(() => {
  let best: HourSplit | null = null;
  for (const h of hours) {
    const v = Math.max(h.weekday ?? 0, h.weekend ?? 0);
    if (v > 0 && (!best || v > Math.max(best.weekday ?? 0, best.weekend ?? 0))) best = h;
  }
  return best;
});
const shown = $derived(hovered != null ? (hours.find((h) => h.hour === hovered) ?? null) : busiest);

function hourAt(e: Event): number | null {
  const el = (e.target as HTMLElement).closest<HTMLElement>("[data-hour]");
  return el ? Number(el.dataset.hour) : null;
}

function onmove(e: PointerEvent) {
  keyed = false;
  const h = hourAt(e);
  if (h != null) hovered = h;
}

function open(hour: number) {
  if (href) location.hash = href(hour);
}

function onclick(e: MouseEvent) {
  const h = hourAt(e);
  if (h != null) open(h);
}

function onkeydown(e: KeyboardEvent) {
  const n = hours.length;
  if (n === 0) return;
  const i = hovered == null ? -1 : hours.findIndex((h) => h.hour === hovered);
  let next = i;
  if (e.key === "ArrowRight") next = i < 0 ? 0 : Math.min(n - 1, i + 1);
  else if (e.key === "ArrowLeft") next = i < 0 ? n - 1 : Math.max(0, i - 1);
  else if (e.key === "Home") next = 0;
  else if (e.key === "End") next = n - 1;
  else if (e.key === "Escape" && hovered != null) next = -1;
  else if ((e.key === "Enter" || e.key === " ") && hovered != null) {
    e.preventDefault();
    open(hovered);
    return;
  } else return;
  e.preventDefault();
  keyed = next >= 0;
  hovered = next >= 0 ? (hours[next]?.hour ?? null) : null;
}

function tip(h: HourSplit): string {
  return t("patterns-hour-tip", {
    hour: clock(locale(), h.hour, 0, hour12()),
    weekday: format(h.weekday ?? 0),
    weekend: format(h.weekend ?? 0),
  });
}

const reading = $derived(
  shown
    ? `${hovered == null ? `${t("patterns-hour-busiest")} ` : ""}${tip(shown)}${href ? ` · ${t("patterns-hour-open")}` : ""}`
    : "",
);
</script>

<ul class="legend">
  <li><span class="swatch weekday"></span>{t("patterns-weekday")}</li>
  <li><span class="swatch weekend"></span>{t("patterns-weekend")}</li>
</ul>
<div class="plot">
  {#if max > 0}<span class="ymax">{format(max)}</span>{/if}
  <!-- With `href`, an application: the arrows move between hours and Enter opens one; the hint
       says so (Svelte's a11y table does not count `application` as interactive). -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions, a11y_click_events_have_key_events -->
  <div
    class="bars"
    class:linked={href != null}
    role={href ? "application" : "img"}
    tabindex={href ? 0 : undefined}
    aria-label={t("patterns-hours")}
    aria-describedby={href ? `${uid}-keys` : undefined}
    onpointermove={onmove}
    onpointerleave={() => {
      if (!keyed) hovered = null;
    }}
    onclick={href ? onclick : undefined}
    onkeydown={href ? onkeydown : undefined}
    onblur={() => {
      if (!keyed) return;
      keyed = false;
      hovered = null;
    }}
  >
    {#each hours as h (h.hour)}
      <span class="hour" class:on={hovered === h.hour} data-hour={h.hour}>
        <span class="bar weekday" style:height="{barHeight(h.weekday ?? 0, max)}%"></span>
        <span class="bar weekend" style:height="{barHeight(h.weekend ?? 0, max)}%"></span>
      </span>
    {/each}
  </div>
</div>
<div class="axis" aria-hidden="true">
  {#each hours as h (h.hour)}
    <span>{h.hour % 3 === 0 ? clock(locale(), h.hour, 0, hour12()) : ""}</span>
  {/each}
</div>
<p class="readout" aria-live={keyed ? "polite" : "off"}>{reading}</p>
{#if href}<p class="visually-hidden" id="{uid}-keys">{t("patterns-hour-keys")}</p>{/if}
<!-- The bars have no axis; the top line's label and the note give their scale (Step 18j). -->
<p class="note">{t("patterns-hours-note")}</p>

<style>
  .legend {
    display: flex;
    gap: var(--space-3);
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
  .bars,
  .axis {
    display: grid;
    grid-template-columns: repeat(24, 1fr);
    gap: 4px;
  }
  /* The room above the top line holds the scale label, clear of the legend. */
  .plot {
    position: relative;
    padding-top: var(--space-4);
  }
  /* The tallest value, just above the top line (Step 18m, G3). */
  .ymax {
    position: absolute;
    top: 0;
    left: 0;
    font: 400 11px / 1 var(--font-mono);
    color: var(--text-2);
    pointer-events: none;
  }
  .bars {
    height: 120px;
    border-top: 1px dashed var(--stroke);
    border-bottom: 1px solid var(--stroke);
  }
  .bars.linked {
    cursor: pointer;
  }
  .bars:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
    border-radius: var(--radius-control);
  }
  /* The pair fills about 70 % of its slot, centred (Step 18m, G3). */
  .hour {
    display: flex;
    align-items: flex-end;
    justify-content: center;
    gap: 1px;
    padding: 0 15%;
    border-radius: 2px;
  }
  .hour.on {
    background: var(--surface-2);
  }
  .bar {
    flex: 1 1 0;
    border-radius: 2px 2px 0 0;
  }
  .weekday {
    background: var(--series-2);
  }
  .weekend {
    background: var(--series-3);
  }
  .axis span {
    font: 400 10px / 14px var(--font-mono);
    color: var(--text-3);
    white-space: nowrap;
  }
  .readout {
    margin: var(--space-1) 0 0;
    min-height: 18px;
    font: var(--type-caption);
    /* A sentence in the UI face, not a mono value: no tightened word gap (base.css). */
    word-spacing: normal;
  }
  .note {
    margin: 0;
    font: var(--type-caption);
    color: var(--text-2);
  }
</style>
