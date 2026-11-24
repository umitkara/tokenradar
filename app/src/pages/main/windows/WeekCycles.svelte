<!--
  Weekly cycles (Step 17a, ADR-070): one row per weekly window, newest first. Each row is a link
  to the window's drawer; a scoped limit's value opens that limit's own window (Step 18e).

  - Days: seven 24-hour slices from the reset, as bars on one scale for the whole table. Values
    are `≈` (calibrated local use, no "Other"), so they need not add up to the peak; the note
    under the table says so. The day the limit was hit has a critical outline, and the
    "Hit the limit" column names it in words.
  - Change (Step 18g-b): the peak in points and the cost in percent against the week before, the
    weekly summary's own numbers (`WeekDelta`); `≈` when either week is estimated. The open week
    has none: its peak is not final.
  - Scoped limits (Fable) get a column each; Anthropic's breakdown comes last.
  - Narrow (Step 18d): below 1000 px (the wide minimums with one scope; Step 18j) the
    table would scroll sideways, with its scrollbar far
    below the fold. Instead the tracks tighten and the breakdown moves to a second line of its
    row; its header stays for screen readers only.
-->
<script lang="ts">
import { pct, signed, weekdayClock, weekdayName } from "../../../lib/i18n/format";
import { hour12, locale, percentText, t } from "../../../lib/i18n/i18n.svelte";
import type { CycleRow, Scope, WeekCycles, WeekDelta } from "../../../lib/ipc/bindings";
import { usd } from "../../panel/detail";
import { basisStyle, peakStyle } from "../basis";
import { surfaceKey } from "../overview/view";
import { hrefFor } from "../router";
import Stale from "../Stale.svelte";
import { barHeight, dayMax } from "./view";

interface Props {
  data: WeekCycles;
  /** The page's query text, kept on the drawer's link. */
  query: string;
}

let { data, query }: Props = $props();

const scale = $derived(dayMax(data.items));
// Day values are `≈` local use; with a low-confidence calibration they are drawn faint. Costs
// (no calibration) are exact and stay as they are.
const lowDays = $derived(!scale.byCost && data.day_basis.dim);
// Step 18j: "Change" is as wide as its text (`max-content`), so "cost" never parts from its
// value, and the breakdown gets room for one line; the wide form needs about 1000 px.
const columns = $derived(
  `minmax(150px, auto) minmax(126px, 150px) 72px max-content minmax(96px, auto) minmax(150px, 1fr)${" 84px".repeat(data.scopes.length)} minmax(200px, 0.7fr)`,
);
const narrow = $derived(
  `minmax(96px, auto) minmax(72px, 150px) 52px max-content minmax(64px, auto) minmax(132px, 1fr)${" 52px".repeat(data.scopes.length)}`,
);

// Step 18j: the weekday initials over the bars, when every week starts on the same weekday
// (a moved reset would make one header row wrong for some rows; the bar's tip still names it).
const dayLetters = $derived.by(() => {
  const first = data.items[0]?.days.map((d) => new Date(d.starts_at).getDay()) ?? [];
  const same = data.items.every((r) =>
    r.days.every((d, i) => new Date(d.starts_at).getDay() === first[i]),
  );
  return same ? first.map((d) => weekdayName(locale(), d).slice(0, 1)) : [];
});
const scaleText = $derived(
  scale.max > 0 ? (scale.byCost ? money(scale.max) : percentText(scale.max, true)) : null,
);

function money(micro: number): string {
  return t("sessions-usd", { usd: usd(micro) });
}

const value = percentText;

function dayName(ms: number): string {
  const d = new Date(ms);
  return weekdayClock(locale(), d.getDay(), d.getHours(), d.getMinutes(), hour12());
}

function weekSpan(from: number, to: number): string {
  const f = { day: "numeric", month: "short" } as const;
  return `${new Date(from).toLocaleDateString(locale(), f)} – ${new Date(to).toLocaleDateString(locale(), f)}`;
}

function scopeShort(s: Scope): string {
  return s.model ?? s.surface ?? "";
}

function scopeName(s: Scope): string {
  return t("limit-weekly-scoped", { name: scopeShort(s) });
}

function hitText(r: CycleRow): string {
  if (r.window.hit_limit == null) return t("windows-hit-unknown");
  if (!r.window.hit_limit) return t("windows-hit-no");
  if (r.hit_at == null) return t("windows-hit-unknown");
  const d = new Date(r.hit_at);
  return weekdayClock(locale(), d.getDay(), d.getHours(), d.getMinutes(), hour12());
}

function dayTip(r: CycleRow, i: number): string {
  const d = r.days[i];
  if (!d) return "";
  const when = dayName(d.starts_at);
  if (d.future) return t("windows-day-future", { when });
  return t("windows-day-tip", { when, value: value(d.percent, true), cost: money(d.cost) });
}

function deltaParts(d: WeekDelta): { peak: string | null; cost: string | null } {
  const approx = d.approx ? "yes" : "no";
  return {
    peak:
      d.peak_points == null
        ? null
        : t("windows-delta-peak", { delta: signed(locale(), d.peak_points, false), approx }),
    cost:
      d.cost_percent == null
        ? null
        : t("windows-delta-cost", { delta: signed(locale(), d.cost_percent, true), approx }),
  };
}

function surfaces(r: CycleRow): string {
  return r.breakdown
    .filter((b) => (b.percent ?? 0) > 0)
    .map((b) => {
      const k = surfaceKey(b.key);
      // A no-break space keeps each share with its name when the cell wraps (at " · ").
      return `${k ? t(k) : b.key} ${pct(locale(), b.percent ?? 0)}`;
    })
    .join(" · ");
}
</script>

<div class="fit">
<div class="table" role="table" aria-label={t("windows-tab-weeks")} style:--cols={columns} style:--cols-narrow={narrow}>
  <div class="head" role="row">
    <span role="columnheader">{t("windows-col-week")}</span>
    <span role="columnheader" class="days-head">
      {#if dayLetters.length > 0}
        <span class="sr">{t("windows-col-days")}</span>
        <span class="letters" aria-hidden="true">{#each dayLetters as l, i (i)}<span>{l}</span>{/each}</span>
      {:else}
        {t("windows-col-days")}
      {/if}
    </span>
    <span role="columnheader" class="num">{t("windows-col-peak")}</span>
    <span role="columnheader" class="num" title={t("windows-col-delta-tip")}>{t("windows-col-delta")}</span>
    <span role="columnheader">{t("windows-col-hit")}</span>
    <span role="columnheader">{t("windows-col-projects")}</span>
    {#each data.scopes as s (JSON.stringify(s))}
      <!-- Narrow: the name alone fits the 52 px track; the full name stays for screen readers. -->
      <span role="columnheader" class="num scope-head" aria-label={scopeName(s)} title={scopeName(s)}>
        <span class="full">{scopeName(s)}</span><span class="short">{scopeShort(s)}</span>
      </span>
    {/each}
    <span role="columnheader" class="surfaces-head">{t("windows-col-surfaces")}</span>
  </div>
  {#each data.items as r (r.window.id)}
    {@const w = r.window}
    {@const split = surfaces(r)}
    {@const peak = peakStyle(w)}
    {@const share = basisStyle(w.basis)}
    <!-- The week's link covers the row (`::after`); a scoped cell is its own link on top. -->
    <div class="row" role="row">
      <span role="cell" class="week">
        <a class="open" href={hrefFor("windows", String(w.id), query)}>{weekSpan(w.starts_at, w.resets_at)}</a>
        {#if w.open}<span class="tag">{t("windows-open")}</span>{/if}
        {#if w.estimated}<span class="tag dashed">{t("windows-estimated")}</span>{/if}
      </span>
      <span role="cell" class="days" class:low={lowDays} aria-label={r.days.map((_, i) => dayTip(r, i)).join("; ")}>
        {#each r.days as d, i (d.starts_at)}
          {@const h = barHeight(scale.byCost ? d.cost : (d.percent ?? 0), scale.max)}
          <span class="day" class:future={d.future} class:hit={r.hit_day === i} title={dayTip(r, i)}>
            {#if h > 0}<span class="bar" class:est={w.estimated} style:height="max(2px, {h}%)"></span>{/if}
          </span>
        {/each}
      </span>
      <span role="cell" class="num readout" class:dim={peak.dim} title={peak.dim ? t("main-dim-tip") : undefined}>
        {value(w.peak_percent, peak.approx)}<Stale on={peak.stale} />
      </span>
      <span role="cell" class="num delta" title={t("windows-col-delta-tip")}>
        {#if r.delta}
          {@const d = deltaParts(r.delta)}
          <span class="readout">{d.peak ?? t("value-none")}</span>
          {#if d.cost}<span class="readout dim">{d.cost}</span>{/if}
        {:else}
          <span class="readout dim">{t("value-none")}</span>
        {/if}
      </span>
      <span role="cell" class="hit" class:crit={r.hit_at != null}>
        {#if r.hit_at != null}<span class="mark" aria-hidden="true">!</span>{/if}
        {hitText(r)}
      </span>
      <span role="cell" class="projects">
        {#each r.projects as p, i (p.project?.id ?? `none-${i}`)}
          {@const name = p.project?.name ?? t("windows-project-none")}
          <span class="project">
            <span class="name" class:none={p.project == null} title={name}>{name}</span>
            <span class="readout dim" class:faint={p.percent != null && share.dim}>
              {p.percent != null ? value(p.percent, true) : money(p.cost)}<Stale on={p.percent != null && share.stale} />
            </span>
          </span>
        {/each}
      </span>
      {#each data.scopes as s (JSON.stringify(s))}
        {@const sp = r.scoped.find((x) => JSON.stringify(x.scope) === JSON.stringify(s))}
        <span role="cell" class="num readout" class:dim={sp?.estimated}>
          {#if sp}
            <a class="scoped" href={hrefFor("windows", String(sp.window_id), query)} title={scopeName(s)}>
              {value(sp.peak_percent, sp.estimated)}{#if sp.hit_limit} <span class="mark" aria-label={t("patterns-risk-hit")}>!</span>{/if}
            </a>
          {:else}
            {t("value-none")}
          {/if}
        </span>
      {/each}
      <span role="cell" class="surfaces" class:none={split === ""} title={t("windows-col-surfaces")}>
        {split || t("value-none")}
      </span>
    </div>
  {/each}
</div>
</div>
<p class="note">
  {t(scale.byCost ? "windows-days-by-cost" : "windows-days-note")}
  {#if scaleText}{t("windows-days-scale", { value: scaleText })}{/if}
</p>

<style>
  .fit {
    container-type: inline-size;
  }
  .table {
    display: grid;
    grid-template-columns: var(--cols);
    overflow-x: auto;
    font: var(--type-body);
  }
  .head,
  .row {
    /* The containing block of the cells that go off screen when narrow. */
    position: relative;
    display: grid;
    grid-column: 1 / -1;
    grid-template-columns: subgrid;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-3);
  }
  .head {
    font: var(--type-caption);
    color: var(--text-2);
    border-bottom: 1px solid var(--stroke);
  }
  .row {
    color: var(--text-1);
    text-decoration: none;
    border-bottom: 1px solid var(--stroke);
    min-height: 56px;
  }
  .row:hover {
    background: var(--surface-2);
  }
  .open {
    color: inherit;
    text-decoration: none;
  }
  /* The stretched link: the whole row opens the week. */
  .open::after {
    content: "";
    position: absolute;
    inset: 0;
  }
  .open:focus-visible {
    outline: none;
  }
  .open:focus-visible::after {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
  }
  .row:hover .open {
    text-decoration: underline;
  }
  /* Above the row's link: a scoped limit opens its own window. */
  .scoped {
    position: relative;
    z-index: 1;
    color: inherit;
    text-decoration: none;
    border-radius: var(--radius-control);
  }
  .scoped:hover {
    text-decoration: underline;
  }
  .scoped:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
  }
  .week {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-1) var(--space-2);
    white-space: nowrap;
  }
  .tag {
    font: var(--type-caption);
    color: var(--text-2);
    border: 1px solid var(--stroke);
    border-radius: 999px;
    padding: 0 var(--space-2);
  }
  .tag.dashed {
    border-style: dashed;
  }
  .days {
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    gap: 3px;
    height: 36px;
  }
  .letters {
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    gap: 3px;
    text-align: center;
  }
  .sr {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
  .day {
    display: flex;
    align-items: flex-end;
    border-bottom: 1px solid var(--stroke);
    border-radius: 2px 2px 0 0;
  }
  .day.future {
    border-bottom-style: dotted;
  }
  .day.hit {
    outline: 1.5px solid var(--signal-crit);
    outline-offset: 1px;
  }
  .bar {
    width: 100%;
    background: var(--series-2);
    border-radius: 2px 2px 0 0;
  }
  .bar.est {
    background: transparent;
    border: 1px dashed var(--series-2);
    border-bottom: 0;
  }
  .num {
    text-align: right;
  }
  .delta {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    min-width: 0;
    line-height: 16px;
  }
  .short {
    display: none;
  }
  .readout {
    font-size: 12px;
    font-family: var(--font-mono);
    white-space: nowrap;
  }
  .dim {
    color: var(--text-2);
  }
  /* Low confidence (`basis.dim`): fainter than the secondary text around it. */
  .faint,
  .days.low .bar {
    opacity: 0.6;
  }
  .hit {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    white-space: nowrap;
    color: var(--text-2);
  }
  .hit.crit {
    color: var(--text-1);
  }
  .mark {
    display: inline-grid;
    place-items: center;
    width: 14px;
    height: 14px;
    border-radius: 50%;
    background: var(--signal-crit);
    color: var(--on-accent);
    font: 700 10px / 1 var(--font-ui, inherit);
  }
  .projects {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
    max-width: 280px;
  }
  .project {
    display: flex;
    justify-content: space-between;
    gap: var(--space-2);
    min-width: 0;
  }
  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  /* Sessions without a project: a remainder, not a project's name. */
  .name.none {
    color: var(--text-2);
    font-style: italic;
  }
  .surfaces {
    font: var(--type-caption);
    color: var(--text-2);
  }
  .note {
    margin: var(--space-2) 0 0;
    font: var(--type-caption);
    color: var(--text-2);
  }
  @container (width < 1000px) {
    .table {
      grid-template-columns: var(--cols-narrow);
    }
    .head,
    .row {
      gap: var(--space-1) var(--space-2);
    }
    .full {
      display: none;
    }
    .short {
      display: inline;
    }
    /* Off screen but still read out: the header, and a cell with nothing to show. */
    .surfaces-head,
    .surfaces.none {
      position: absolute;
      width: 1px;
      height: 1px;
      overflow: hidden;
      clip-path: inset(50%);
      white-space: nowrap;
    }
    .surfaces {
      grid-column: 6 / -1;
      grid-row: 2;
    }
  }
  @media (forced-colors: active) {
    .bar {
      background: CanvasText;
    }
    .day.hit {
      outline-color: Highlight;
    }
  }
</style>
