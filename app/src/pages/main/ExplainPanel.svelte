<!--
  "Explain this range" (Step 18m, ADR-085): under a limit chart, inside its card. Every number is
  `explain_range`'s; this lays it out.

  - Empty: one hint line, the only room it keeps. A released selection opens the panel at a fixed
    height with a placeholder (a user action moves the content below, a load never does) and
    fills it when the answer comes. An older answer never overwrites a newer selection.
  - First line: the snapped range, each drawn limit's two edge readings and change (or why there
    is none), the API-equivalent cost. A change across a reset says so.
  - The pace view adds last week's change over the same stretch.
  - The five most expensive sessions by cost and their share of the range's cost; never points
    per session (attribution is per 24-hour slice, ADR-064).
  - The link to the session list carries the snapped range as `span`, so its summary shows the
    same cost.
-->
<script lang="ts">
import { limitName } from "../../lib/components/limit";
import Skeleton from "../../lib/components/Skeleton.svelte";
import { pct, signed } from "../../lib/i18n/format";
import { hour12, locale, percentText, t } from "../../lib/i18n/i18n.svelte";
import {
  commands,
  type LimitChange,
  type LimitRef,
  type RangeExplanation,
  type TimeRange,
} from "../../lib/ipc/bindings";
import { inTauri } from "../../lib/ipc/runtime";
import { usd } from "../panel/detail";
import { hrefFor } from "./router";
import { spanLabel, spanSessionsQuery } from "./sessions/filter";

interface Props {
  /** The committed selection, epoch ms; `null` shows the hint. */
  range: TimeRange | null;
  /** The limits the chart draws, in its order: only their changes are written. */
  limits: readonly LimitRef[];
  /** The pace view: compare with the same stretch of last week. */
  previous?: boolean;
  onclear: () => void;
  /** The gallery's answer (no backend there). */
  fixture?: RangeExplanation | null;
}

let { range, limits, previous = false, onclear, fixture = null }: Props = $props();

let answer = $state<RangeExplanation | null>(null);
let failed = $state(false);
let generation = 0;

$effect(() => {
  const asked = range;
  const mine = ++generation;
  failed = false;
  if (!asked) {
    answer = null;
    return;
  }
  if (!inTauri()) {
    answer = fixture;
    return;
  }
  answer = null;
  void commands.explainRange(asked).then((r) => {
    if (mine !== generation) return;
    if (r.status === "ok") answer = r.data;
    else failed = true;
  });
});

function sameLimit(a: LimitRef, b: LimitRef): boolean {
  return (
    a.kind === b.kind &&
    (a.scope?.model ?? null) === (b.scope?.model ?? null) &&
    (a.scope?.surface ?? null) === (b.scope?.surface ?? null)
  );
}

const shown = $derived(
  answer ? limits.flatMap((l) => answer?.limits.find((c) => sameLimit(c.limit, l)) ?? []) : [],
);

function money(micro: number): string {
  return t("sessions-usd", { usd: usd(micro) });
}

function points(n: number): string {
  return t("explain-points", { delta: signed(locale(), n, false) });
}

const GAP_KEYS = {
  start: "explain-gap-start",
  end: "explain-gap-end",
  before_reset: "explain-gap-before-reset",
} as const;

function changeText(c: LimitChange): string {
  const name = limitName(c.limit);
  if (c.change == null || c.gap) {
    return t("explain-gap", { name, reason: t(GAP_KEYS[c.gap ?? "end"]) });
  }
  return t(c.resets > 0 ? "explain-change-reset" : "explain-change", {
    name,
    from: percentText(c.start?.percent, false),
    to: percentText(c.end?.percent, false),
    delta: points(c.change),
  });
}

const previousText = $derived.by(() => {
  const p = answer?.previous_week;
  if (!previous || !p) return null;
  const week = t("explain-previous-week");
  if (p.change.change == null) return t("explain-previous-gap", { week });
  return t("explain-previous", { week, delta: points(p.change.change) });
});

const rangeText = $derived(answer ? spanLabel(locale(), answer.range, hour12()) : "");
const total = $derived(answer?.totals.cost ?? 0);
const spoken = $derived(
  answer
    ? [rangeText, ...shown.map(changeText), t("explain-cost", { cost: money(total) }), previousText]
        .filter(Boolean)
        .join(". ")
    : failed
      ? t("explain-error")
      : "",
);
const listHref = $derived(answer ? hrefFor("sessions", null, spanSessionsQuery(answer.range)) : "");
</script>

<section class="explain" aria-label={t("explain-label")}>
  <!-- Only the first line is spoken when an answer arrives; the list is there to browse. -->
  <p class="visually-hidden" aria-live="polite">{spoken}</p>
  {#if !range}
    <p class="hint">{t("explain-hint")}</p>
  {:else if failed}
    <div class="open">
      <p class="hint">{t("explain-error")}</p>
      <button type="button" class="clear" onclick={onclear} aria-label={t("explain-clear")}>×</button>
    </div>
  {:else if !answer}
    <div class="open">
      <Skeleton width="100%" height="168px" />
    </div>
  {:else}
    <div class="open">
      <div class="head">
        <p class="line">
          <span class="range">{rangeText}</span>
          {#each shown as c (c.limit.kind + (c.limit.scope?.model ?? c.limit.scope?.surface ?? ""))}
            <span class="sep" aria-hidden="true">·</span>
            <span class:muted={c.change == null}>{changeText(c)}</span>
          {/each}
          <span class="sep" aria-hidden="true">·</span>
          <span>{t("explain-cost", { cost: money(total) })}</span>
        </p>
        <button type="button" class="clear" onclick={onclear} aria-label={t("explain-clear")} title={t("explain-clear")}>×</button>
      </div>
      {#if previousText}
        <p class="previous">{previousText}</p>
      {/if}
      {#if answer.sessions.length === 0}
        <p class="hint">{t("explain-none")}</p>
      {:else}
        <ol class="sessions" aria-label={t("explain-sessions")}>
          {#each answer.sessions as s (s.id)}
            <li>
              <a class="name" class:fallback={s.name.fallback} href={hrefFor("sessions", String(s.id))}>{s.name.text}</a>
              <span class="project">{s.project?.name ?? ""}</span>
              <span class="readout num">{money(s.cost)}</span>
              <span class="readout num dim">{total > 0 ? pct(locale(), (s.cost / total) * 100) : ""}</span>
            </li>
          {/each}
        </ol>
      {/if}
      <p class="foot">
        <a class="all" href={listHref}>{t("explain-all", { n: answer.totals.sessions })}</a>
        <span class="note">{t("explain-note")}</span>
      </p>
    </div>
  {/if}
</section>

<style>
  .explain {
    margin-top: var(--space-3);
    border-top: 1px solid var(--stroke-divider);
    padding-top: var(--space-2);
  }
  .hint {
    margin: 0;
    font: var(--type-caption);
    color: var(--text-2);
  }
  .open {
    position: relative;
    min-height: 168px;
  }
  .head {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
  }
  .line {
    flex: 1;
    margin: 0;
    font: var(--type-body);
  }
  .range {
    font-weight: 600;
  }
  .sep {
    margin: 0 var(--space-1);
    color: var(--text-3);
  }
  .muted {
    color: var(--text-2);
  }
  .clear {
    flex: none;
    width: 24px;
    height: 24px;
    padding: 0;
    border: 0;
    border-radius: var(--radius-control);
    background: none;
    color: var(--text-2);
    font: var(--type-body);
    cursor: pointer;
  }
  .clear:hover {
    background: var(--fill-subtle);
  }
  .clear:focus-visible {
    outline: 2px solid var(--focus-ring);
  }
  .open > .clear {
    position: absolute;
    top: 0;
    right: 0;
  }
  .previous {
    margin: var(--space-1) 0 0;
    font: var(--type-caption);
    color: var(--text-2);
  }
  .sessions {
    margin: var(--space-2) 0 0;
    padding: 0;
    list-style: none;
  }
  .sessions li {
    display: grid;
    grid-template-columns: minmax(0, 2fr) minmax(0, 1fr) auto 3.5em;
    gap: var(--space-3);
    align-items: baseline;
    padding: 2px 0;
    font: var(--type-body);
  }
  .name,
  .project {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .name {
    color: var(--text-1);
    text-decoration: none;
  }
  .name:hover {
    text-decoration: underline;
  }
  .name.fallback {
    color: var(--text-2);
  }
  .project {
    color: var(--text-2);
    font: var(--type-caption);
  }
  .num {
    text-align: end;
  }
  .dim {
    color: var(--text-2);
  }
  .foot {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1) var(--space-3);
    margin: var(--space-2) 0 0;
    font: var(--type-caption);
  }
  .note {
    color: var(--text-3);
  }
  /* As the overview's other "all … →" links. */
  .all {
    color: var(--text-2);
    text-decoration: none;
  }
  .all:hover {
    color: var(--text-1);
    text-decoration: underline;
  }
</style>
