<!--
  Weekly threshold days (Step 18g-b, ADR-077), for accounts without 5-hour windows: on which day
  of each closed, measured week the weekly limit first crossed 75, 90 and 100 %. Measurements,
  not a forecast; estimated weeks are left out and counted in a note.

  - One row per week, newest first, from the first closed week (no minimum). Each row is a 7-day
    track with a lane per threshold and a labelled mark where it was crossed, then the same in
    words. A week that crossed nothing says so with its peak; no row is drawn empty.
  - A crossing right after a gap of more than 6 hours happened somewhere in it: the mark is
    hollow and the words say "by day N", never an exact moment.
  - From four measured weeks a sentence per threshold names its typical day (the backend's
    lower median), when at least two weeks reached it.
-->
<script lang="ts">
import { shortDate } from "../../../lib/chart/model";
import { pct, weekdayClock } from "../../../lib/i18n/format";
import { hour12, locale, percentText, t } from "../../../lib/i18n/i18n.svelte";
import type { Crossing, ThresholdDays, ThresholdWeek } from "../../../lib/ipc/bindings";
import { hrefFor } from "../router";

let { data }: { data: ThresholdDays } = $props();

const THRESHOLDS = [75, 90, 100] as const;
const DAYS = [1, 2, 3, 4, 5, 6, 7];

/** Where in the week a crossing lies, 0–100 % of the track. */
function at(w: ThresholdWeek, c: Crossing): number {
  const span = Math.max(1, w.resets_at - w.starts_at);
  return Math.min(100, Math.max(0, ((c.at - w.starts_at) / span) * 100));
}

function when(ms: number): string {
  const d = new Date(ms);
  return weekdayClock(locale(), d.getDay(), d.getHours(), d.getMinutes(), hour12());
}

function crossingText(c: Crossing): string {
  return t("patterns-threshold-crossed", {
    pct: pct(locale(), c.threshold),
    day: c.day + 1,
    gap: c.after_gap ? "yes" : "no",
  });
}

function markTip(c: Crossing): string {
  return c.after_gap
    ? t("patterns-threshold-gap-tip", { pct: pct(locale(), c.threshold), at: when(c.at) })
    : t("patterns-threshold-tip", { pct: pct(locale(), c.threshold), at: when(c.at) });
}

/** The row in words: each crossing, then the peak when 100 % was not reached. */
function rowText(w: ThresholdWeek): string {
  if (w.crossings.length === 0) {
    return w.peak_percent == null
      ? t("patterns-threshold-none-nopeak")
      : t("patterns-threshold-none", { peak: percentText(w.peak_percent, false) });
  }
  const parts = w.crossings.map(crossingText);
  if (!w.crossings.some((c) => c.threshold >= 100) && w.peak_percent != null) {
    parts.push(t("patterns-threshold-peak", { peak: percentText(w.peak_percent, false) }));
  }
  return parts.join(" · ");
}
</script>

{#if data.weeks.length === 0}
  <p class="note">{t("patterns-thresholds-empty")}</p>
{:else}
  {#if data.typical.length > 0}
    <ul class="typical">
      {#each data.typical as d (d.threshold)}
        <li>
          {t("patterns-threshold-typical", {
            pct: pct(locale(), d.threshold),
            day: d.day + 1,
            reached: d.reached,
            n: data.weeks.length,
          })}
        </li>
      {/each}
    </ul>
  {/if}
  <div class="table" role="table" aria-label={t("patterns-thresholds")}>
    <div class="head" role="row">
      <span role="columnheader">{t("windows-col-week")}</span>
      <span role="columnheader" class="days" aria-label={t("patterns-threshold-days")}>
        {#each DAYS as n (n)}<span aria-hidden="true">{n}</span>{/each}
      </span>
      <span role="columnheader" class="sr">{t("patterns-threshold-words")}</span>
    </div>
    {#each data.weeks as w (w.window_id)}
      <div class="row" role="row">
        <span role="cell" class="week">
          <a href={hrefFor("windows", String(w.window_id))}>{shortDate(locale(), w.starts_at)}</a>
        </span>
        <!-- A week that crossed nothing has one lane, not three empty ones (Step 18j). -->
        <span role="cell" class="track" class:none={w.crossings.length === 0} aria-hidden="true">
          {#each THRESHOLDS as level (level)}
            {@const c = w.crossings.find((x) => x.threshold === level)}
            <span class="lane">
              {#if c}
                <span
                  class="mark t{level}"
                  class:gap={c.after_gap}
                  style:left="{at(w, c)}%"
                  title={markTip(c)}
                >{level}</span>
              {/if}
            </span>
          {/each}
        </span>
        <span role="cell" class="words">{rowText(w)}</span>
      </div>
    {/each}
  </div>
  <ul class="legend">
    <li><span class="mark t75 static">75</span><span class="mark t90 static">90</span><span class="mark t100 static">100</span>{t("patterns-threshold-legend")}</li>
    <li><span class="mark gap static">90</span>{t("patterns-threshold-legend-gap")}</li>
  </ul>
{/if}
{#if data.unmeasured > 0}
  <p class="note">{t("patterns-threshold-unmeasured", { n: data.unmeasured })}</p>
{/if}

<style>
  .typical {
    margin: 0 0 var(--space-2);
    padding: 0;
    list-style: none;
    font: var(--type-body);
  }
  .table {
    display: grid;
    grid-template-columns: auto minmax(140px, 1fr) minmax(0, 1.2fr);
    column-gap: var(--space-3);
    font: var(--type-caption);
  }
  .head,
  .row {
    display: grid;
    grid-column: 1 / -1;
    grid-template-columns: subgrid;
    align-items: center;
  }
  .head {
    color: var(--text-3);
    padding-bottom: 2px;
  }
  .row {
    padding: var(--space-1) 0;
    border-top: 1px solid var(--stroke);
  }
  .days {
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    font: 400 10px / 14px var(--font-mono);
  }
  .days span {
    padding-inline-start: 2px;
  }
  .week a {
    color: var(--text-2);
    text-decoration: none;
    font: var(--type-caption);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
  .week a:hover {
    color: var(--text-1);
    text-decoration: underline;
  }
  /* Seven day cells behind three lanes, one per threshold, so marks never overlap. */
  .track {
    position: relative;
    display: grid;
    grid-template-rows: repeat(3, 12px);
    background: repeating-linear-gradient(
      to right,
      var(--stroke) 0 1px,
      transparent 1px calc(100% / 7)
    );
    border-inline-end: 1px solid var(--stroke);
  }
  .track.none {
    grid-template-rows: 12px;
  }
  .track.none .lane:not(:first-child) {
    display: none;
  }
  .lane {
    position: relative;
  }
  .mark {
    position: absolute;
    top: 0;
    transform: translateX(-50%);
    min-width: 20px;
    padding: 0 3px;
    border-radius: var(--radius-pill);
    font: 600 9px / 12px var(--font-mono);
    text-align: center;
    color: var(--on-accent);
  }
  .mark.static {
    position: static;
    display: inline-block;
    transform: none;
    margin-inline-end: 3px;
  }
  .t75 {
    background: var(--signal-warn);
  }
  .t90 {
    background: color-mix(in srgb, var(--signal-crit) 70%, var(--surface-2));
  }
  .t100 {
    background: var(--signal-crit);
  }
  /* Crossed somewhere in a gap: hollow, the moment is not known. */
  .mark.gap {
    background: transparent;
    color: var(--text-1);
    border: 1px dashed var(--text-2);
    line-height: 10px;
  }
  .words {
    color: var(--text-2);
    min-width: 0;
  }
  .sr {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }
  .legend {
    display: flex;
    flex-wrap: wrap;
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
  }
  .note {
    margin: var(--space-2) 0 0;
    font: var(--type-caption);
    color: var(--text-2);
  }
  .note:first-child {
    margin-top: 0;
  }
  @media (forced-colors: active) {
    .mark {
      forced-color-adjust: none;
      background: CanvasText;
      color: Canvas;
    }
    .mark.gap {
      background: Canvas;
      color: CanvasText;
    }
  }
</style>
