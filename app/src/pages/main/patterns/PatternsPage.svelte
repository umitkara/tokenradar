<!--
  The patterns page (Step 17a, ADR-070): when the usage happens and how it changes.

  - Week day × hour heat map (cost, tokens or `≈` % of the weekly limit), in the locale's week
    order, with the time-of-day bars (weekday and weekend averages) from the same totals.
  - Limit risk: start hours of 5-hour windows that hit the limit; only with 5-hour windows.
  - Model mix by week, weeks starting on the locale's first day.

  Range and metric live in the URL fragment. Refreshes while visible on new usage, limits or
  calibration, at most every 10 s. Each card fails on its own with a retry (Step 18f).
-->
<script lang="ts">
import { onMount, untrack } from "svelte";
import Card from "../../../lib/components/Card.svelte";
import EmptyState from "../../../lib/components/EmptyState.svelte";
import Segmented from "../../../lib/components/Segmented.svelte";
import Skeleton from "../../../lib/components/Skeleton.svelte";
import { locale, percentText, t } from "../../../lib/i18n/i18n.svelte";
import {
  type CoreEvent,
  commands,
  type HeatMetric,
  type Heatmap,
  type LimitRisk,
  type MixTrend,
} from "../../../lib/ipc/bindings";
import { inTauri } from "../../../lib/ipc/runtime";
import { usd } from "../../panel/detail";
import ExportButton from "../ExportButton.svelte";
import LoadError from "../LoadError.svelte";
import { createLive } from "../live.svelte";
import { countOf } from "../overview/view";
import { hrefFor } from "../router";
import Stale from "../Stale.svelte";
import {
  HEAT_METRICS,
  type PatternsQuery,
  parsePatternsQuery,
  spanRange,
  toPatternsQuery,
} from "../windows/filter";
import SpanFilter from "../windows/SpanFilter.svelte";
import { firstWeekday } from "../windows/view";
import HeatGrid from "./HeatGrid.svelte";
import HourBars from "./HourBars.svelte";
import MixChart from "./MixChart.svelte";
import RiskCard from "./RiskCard.svelte";

export interface PatternsPreset {
  heatmap: Heatmap;
  risk: LimitRisk;
  mix: MixTrend;
}

interface Props {
  query: string;
  /** Synthetic data for the gallery; skips the backend. */
  preset?: PatternsPreset | null;
}

let { query, preset = null }: Props = $props();

const RELEVANT = new Set<CoreEvent["type"]>([
  "usage_appended",
  "limits_updated",
  "calibration_updated",
]);

let current = $state<PatternsQuery>(untrack(() => parsePatternsQuery(query)));
let heatmap = $state<Heatmap | null>(untrack(() => preset?.heatmap) ?? null);
let risk = $state<LimitRisk | null>(untrack(() => preset?.risk) ?? null);
let mix = $state<MixTrend | null>(untrack(() => preset?.mix) ?? null);
// Which cards' last load failed; a card with older data keeps it (the title row warns).
let failed = $state({ heat: false, risk: false, mix: false });
let generation = 0;

const live = createLive({ relevant: RELEVANT, header: true, load: () => load(current, first) });
const retry = () => void live.run();

const first = $derived(
  firstWeekday(locale(), typeof navigator === "undefined" ? undefined : navigator.language),
);

$effect(() => {
  current = parsePatternsQuery(query);
});

$effect(() => {
  const q = current;
  const ws = first;
  if (preset || !inTauri()) return;
  void q;
  void ws;
  untrack(() => void live.run());
});

/** Returns the oldest `generated_at` of what it got, `null` if a query failed. */
async function load(q: PatternsQuery, weekStart: number): Promise<number | null | undefined> {
  const mine = ++generation;
  const range = spanRange(q, new Date());
  const [h, r, m] = await Promise.all([
    commands.getHeatmap(range, q.metric),
    commands.limitRisk(range),
    commands.modelMixTrend(range, weekStart),
  ]);
  if (mine !== generation) return undefined;
  if (h.status === "ok") heatmap = h.data;
  if (r.status === "ok") risk = r.data;
  if (m.status === "ok") mix = m.data;
  failed = { heat: h.status === "error", risk: r.status === "error", mix: m.status === "error" };
  if (h.status !== "ok" || r.status !== "ok" || m.status !== "ok") return null;
  return Math.min(h.data.generated_at, r.data.generated_at, m.data.generated_at);
}

function apply(change: Partial<PatternsQuery>) {
  location.hash = hrefFor("patterns", null, toPatternsQuery({ ...current, ...change }));
}

function format(metric: HeatMetric): (v: number) => string {
  switch (metric) {
    case "percent":
      return (v) => percentText(v, true);
    case "cost":
      return (v) => t("sessions-usd", { usd: usd(v) });
    case "tokens":
      return (v) => t("overview-count", countOf(v));
  }
}

const metrics = $derived(
  HEAT_METRICS.map((value) => ({ value, label: t(`patterns-metric-${value}`) })),
);
const noPercent = $derived(heatmap?.metric === "percent" && heatmap.basis == null);
const emptyHeat = $derived(heatmap != null && (heatmap.max_total ?? 0) <= 0);

// Placeholders as tall as what replaces them, so loading moves nothing (Step 18d): the legend,
// bars, axis, readout and note of `HourBars` and of `MixChart`.
const PAIR_BODY = "192px";
const MIX_BODY = "212px";

onMount(() => {
  if (preset) return;
  return live.start();
});
</script>

<div class="page">
  <search class="filters" aria-label={t("patterns-filters")}>
    <SpanFilter value={current} onchange={apply} />
    <span class="grow"></span>
    <ExportButton kind="daily" request={() => ({ kind: "daily", range: spanRange(current, new Date()) })} />
  </search>

  <Card title={t("patterns-heatmap")}>
    {#snippet corner()}
      <Segmented
        value={current.metric}
        options={metrics}
        label={t("patterns-metric")}
        onchange={(metric: HeatMetric) => apply({ metric })}
      />
    {/snippet}
    {#if !heatmap && failed.heat}
      <LoadError inline text={t("main-section-failed")} onretry={retry} />
    {:else if !heatmap}
      <!-- The grid's height follows its width, so the placeholder is the grid itself, empty. -->
      <div class="pending" aria-hidden="true">
        <HeatGrid cells={[]} max={0} {first} format={String} />
      </div>
    {:else if noPercent}
      <p class="note">{t("patterns-percent-none")}</p>
    {:else if emptyHeat}
      <EmptyState title={t("patterns-empty")} />
    {:else}
      <!-- Percent cells over a low-confidence calibration are drawn faint (`basis.dim`). -->
      <div class:faint={heatmap.basis?.dim} title={heatmap.basis?.dim ? t("main-dim-tip") : undefined}>
        <HeatGrid cells={heatmap.cells} max={heatmap.max_total ?? 0} {first} format={format(heatmap.metric)} />
      </div>
      {#if heatmap.basis}
        <p class="note after">{t("patterns-percent-note")}<Stale on={heatmap.basis.stale} /></p>
      {/if}
    {/if}
  </Card>

  <div class="pair">
    <Card title={t("patterns-hours")}>
      {#if !heatmap && failed.heat}
        <LoadError inline text={t("main-section-failed")} onretry={retry} />
      {:else if !heatmap}
        <Skeleton width="100%" height={PAIR_BODY} />
      {:else if noPercent || emptyHeat}
        <p class="note">{t(noPercent ? "patterns-percent-none" : "patterns-empty")}</p>
      {:else}
        <HourBars hours={heatmap.hours} format={format(heatmap.metric)} />
      {/if}
    </Card>

    <Card title={t("patterns-risk")}>
      {#if !risk && failed.risk}
        <LoadError inline text={t("main-section-failed")} onretry={retry} />
      {:else if !risk}
        <Skeleton width="100%" height={PAIR_BODY} />
      {:else}
        <RiskCard {risk} />
      {/if}
    </Card>
  </div>

  <Card title={t("patterns-mix")}>
    {#if !mix && failed.mix}
      <LoadError inline text={t("main-section-failed")} onretry={retry} />
    {:else if !mix}
      <Skeleton width="100%" height={MIX_BODY} />
    {:else if mix.weeks.length === 0 || mix.weeks.every((w) => w.total <= 0)}
      <EmptyState title={t("patterns-empty")} />
    {:else}
      <MixChart trend={mix} />
    {/if}
  </Card>
</div>

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  .filters {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-3);
  }
  .grow {
    flex: 1 1 0;
  }
  .pair {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(340px, 1fr));
    gap: var(--space-3);
  }
  .pending {
    opacity: 0.6;
    pointer-events: none;
  }
  .note.after {
    margin-top: var(--space-2);
  }
  .note {
    margin: 0;
    font: var(--type-caption);
    color: var(--text-2);
  }
  /* Low confidence (`basis.dim`): fainter than the secondary text around it. */
  .faint {
    opacity: 0.6;
  }
</style>
