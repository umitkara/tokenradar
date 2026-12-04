<!--
  The overview chart (Step 15b; range picker Step 18g-b, ADR-077).

  - This week (default): the pace view. This week's weekly-limit curve over the measured weeks
    before it, each aligned to its own start, and one sentence over it: where the last week was
    at this point and where this week is now. Estimated weeks are never drawn; a note counts them.
  - 7 days: the 5-hour and weekly percentages with window bands, hit-limit windows in red and
    estimates dashed, and the lane of the sessions with the largest share of the week.
  - 30 days: the same lines over 30 days, without the session lane.
  - Step 18i (ADR-079): a scoped weekly limit (e.g. Fable) is an optional line in every range,
    off by default and toggled from the legend; the choice is kept in the URL.

  - Step 18m (ADR-085): a range dragged on the chart (or picked with Shift and the arrows) is
    explained in the panel under it: each drawn limit's change, the cost and the top sessions.
    In the pace view the range is on this week's line, with last week's same stretch beside it.

  The page loads what the range needs (`chart.ts`); this section only lays it out. The 7- and
  30-day chart's component loads with its range (Step 18i): the default pace view does not need
  it, and the first-load budget has no room for both (ADR-075).
-->
<script lang="ts">
import type { Component } from "svelte";
import type { LegendToggleItem } from "../../../lib/chart/LegendToggle.svelte";
import type { ChartModel } from "../../../lib/chart/model";
import { shortDate } from "../../../lib/chart/model";
import PaceChart from "../../../lib/chart/PaceChart.svelte";
import { paceSentence } from "../../../lib/chart/pace";
import Card from "../../../lib/components/Card.svelte";
import { limitName } from "../../../lib/components/limit";
import Segmented from "../../../lib/components/Segmented.svelte";
import Skeleton from "../../../lib/components/Skeleton.svelte";
import { locale, percentText, t } from "../../../lib/i18n/i18n.svelte";
import type { LimitRef, Overview, RangeExplanation, TimeRange } from "../../../lib/ipc/bindings";
import ExplainPanel from "../ExplainPanel.svelte";
import LoadError from "../LoadError.svelte";
import { chartOf, scopedId } from "../series";
import { CHART_RANGES, type ChartExtra, type ChartRange } from "./chart";
import { spansOf } from "./view";

interface Props {
  overview: Overview;
  range: ChartRange;
  /** What the range needs beyond the overview; `null` while it loads. */
  extra: ChartExtra | null;
  /** The range's own query failed. */
  failed?: boolean;
  onrange: (range: ChartRange) => void;
  onretry?: () => void;
  scoped?: boolean;
  onscoped?: (on: boolean) => void;
  sel?: TimeRange | null;
  onsel?: (range: TimeRange | null) => void;
  /** The gallery's explanation (no backend there). */
  explained?: RangeExplanation | null;
}

let {
  overview,
  range,
  extra,
  failed = false,
  onrange,
  onretry,
  scoped = false,
  onscoped,
  sel = null,
  onsel,
  explained = null,
}: Props = $props();

const DAY = 86_400_000;

type ChartComponent = Component<{
  model: ChartModel;
  height?: number;
  toggles?: LegendToggleItem[];
  selection?: TimeRange | null;
  onselect?: (span: TimeRange | null) => void;
}>;
let Chart = $state<ChartComponent | null>(null);
let chartLoading = false;
$effect(() => {
  if (range === "week" || Chart || chartLoading) return;
  chartLoading = true;
  import("../../../lib/chart/Chart.svelte")
    .then((m) => {
      Chart = m.default as ChartComponent;
    })
    .catch(() => {
      // Stays on the placeholder; the next range change tries again.
      chartLoading = false;
    });
});
const HEIGHT = 220;

const options = $derived(
  CHART_RANGES.map((value) => ({ value, label: t(`overview-chart-${value}`) })),
);

/** The scoped series of the 7- and 30-day views; drawn only when the toggle is on. */
const scopedSeries = $derived(range !== "week" ? (extra?.scoped ?? []) : []);
const drawn = $derived(scoped ? scopedSeries : []);

const model = $derived.by(() => {
  const to = overview.generated_at;
  if (range === "30d") {
    return extra?.month ? { ...chartOf(extra.month, to - 30 * DAY, to, drawn), spans: [] } : null;
  }
  return {
    ...chartOf(overview.series, to - 7 * DAY, to, drawn),
    spans: spansOf(overview.series),
  };
});

const toggles = $derived<LegendToggleItem[]>(
  onscoped
    ? scopedSeries.map((s) => ({
        id: scopedId(s),
        label: limitName(s.limit),
        token: "--series-3",
        on: scoped,
        onchange: onscoped,
      }))
    : [],
);

const pace = $derived(range === "week" ? (extra?.pace ?? null) : null);

/** The limits the chart draws, in its order: the panel writes their changes only. */
const drawnLimits = $derived.by<LimitRef[]>(() => {
  if (range === "week") {
    const scopedLimits = (pace?.scoped ?? []).map((s) => ({
      kind: "weekly_scoped" as const,
      scope: s.scope,
    }));
    return [{ kind: "weekly_all", scope: null }, ...(scoped ? scopedLimits : [])];
  }
  // The 5-hour line only where the account has one (an account without it draws weekly only).
  const lines = (range === "30d" ? (extra?.month ?? []) : overview.series)
    .filter((s) => s.limit.kind === "session" || s.limit.kind === "weekly_all")
    .sort((a, b) => Number(b.limit.kind === "session") - Number(a.limit.kind === "session"))
    .map((s) => s.limit);
  return [...lines, ...drawn.map((s) => s.limit)];
});
const sentence = $derived(pace ? paceSentence(pace) : null);

const value = (v: number | null) => percentText(v, false);

const sentenceText = $derived.by(() => {
  if (!sentence) return "";
  switch (sentence.kind) {
    case "empty":
      return t("pace-empty");
    case "first":
      return t("pace-first", { now: value(sentence.now) });
    case "compare":
      return t("pace-compare", {
        when: sentence.last ? "last" : "dated",
        date: shortDate(locale(), sentence.week.starts_at),
        before: value(sentence.before),
        now: value(sentence.now),
      });
    case "gap":
      return t("pace-gap", {
        when: sentence.last ? "last" : "dated",
        date: shortDate(locale(), sentence.week.starts_at),
        now: value(sentence.now),
      });
  }
  return "";
});
</script>

<Card title={t("overview-chart")}>
  {#snippet corner()}
    <Segmented value={range} {options} label={t("overview-chart-range")} onchange={onrange} />
  {/snippet}
  {#if range === "week"}
    {#if pace}
      <p class="sentence">{sentenceText}</p>
      <PaceChart
        {pace}
        height={HEIGHT}
        label={sentenceText}
        {scoped}
        {onscoped}
        selection={sel}
        onselect={onsel}
      />
      {#if pace.unmeasured > 0}
        <p class="note">{t("pace-unmeasured", { n: pace.unmeasured })}</p>
      {/if}
      {#if onsel && pace.starts_at != null}
        <ExplainPanel
          range={sel}
          limits={drawnLimits}
          previous
          onclear={() => onsel(null)}
          fixture={explained}
        />
      {/if}
    {:else if failed}
      <LoadError inline text={t("main-section-failed")} onretry={() => onretry?.()} />
    {:else}
      <!-- The sentence, the plot and the legend: as tall as what replaces it (Step 18d). -->
      <Skeleton width="100%" height="{HEIGHT + 56}px" />
    {/if}
  {:else if model && Chart}
    <Chart {model} height={HEIGHT} {toggles} selection={sel} onselect={onsel} />
    {#if model.spans.length > 0}
      <p class="note">{t("overview-spans-note")}</p>
    {/if}
    {#if onsel}
      <ExplainPanel range={sel} limits={drawnLimits} onclear={() => onsel(null)} fixture={explained} />
    {/if}
  {:else if failed}
    <LoadError inline text={t("main-section-failed")} onretry={() => onretry?.()} />
  {:else}
    <Skeleton width="100%" height="{HEIGHT + 28}px" />
  {/if}
</Card>

<style>
  .sentence {
    margin: 0 0 var(--space-2);
    font: var(--type-body);
    color: var(--text-1);
  }
  .note {
    margin: var(--space-2) 0 0;
    font: var(--type-caption);
    color: var(--text-2);
  }
</style>
