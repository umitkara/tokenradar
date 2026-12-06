<!--
  The patterns page (Step 17a, ADR-070): when the usage happens and how it changes.

  - Week day × hour heat map (cost, tokens or `≈` % of the weekly limit), in the locale's week
    order, with the time-of-day bars (weekday and weekend averages) from the same totals.
  - Limit risk: start hours of 5-hour windows that hit the limit; only with 5-hour windows.
    Without them the card shows the weekly threshold days instead (Step 18g-b, ADR-077): on
    which day of each closed week 75, 90 and 100 % were first crossed.
  - Model mix by week, weeks starting on the locale's first day.
  - Capacity history (Step 18n, ADR-087): per period of the chosen limit, with the verdict on
    the latest. Independent of the range; its code and messages load with its first data.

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
  type CapacityHistory,
  type CapacityLimit,
  type CoreEvent,
  commands,
  type HeatCell,
  type HeatMetric,
  type Heatmap,
  type LimitRef,
  type LimitRisk,
  type MixTrend,
  type ThresholdDays,
  type TimeRange,
} from "../../../lib/ipc/bindings";
import { inTauri } from "../../../lib/ipc/runtime";
import { usd } from "../../panel/detail";
import { capacityChoice } from "../capacity/choice.svelte";
import { type CapacityCardComponent, loadCapacityCard } from "../capacity/lazy";
import { pickLimit } from "../capacity/view";
import ExportButton from "../ExportButton.svelte";
import LoadError from "../LoadError.svelte";
import { createLive } from "../live.svelte";
import { countOf } from "../overview/view";
import { hrefFor } from "../router";
import Stale from "../Stale.svelte";
import {
  HEAT_METRICS,
  heatSessionsQuery,
  MIX_SCALES,
  type MixScale,
  type PatternsQuery,
  parsePatternsQuery,
  resolveSpan,
  spanRange,
  toPatternsQuery,
} from "../windows/filter";
import SpanFilter from "../windows/SpanFilter.svelte";
import { firstWeekday } from "../windows/view";
import HeatGrid from "./HeatGrid.svelte";
import HourBars from "./HourBars.svelte";
import MixChart from "./MixChart.svelte";
import RiskCard from "./RiskCard.svelte";
import ThresholdCard from "./ThresholdCard.svelte";

export interface PatternsPreset {
  heatmap: Heatmap;
  risk: LimitRisk;
  mix: MixTrend;
  thresholds: ThresholdDays;
  capacity?: { history: CapacityHistory; limits: CapacityLimit[] };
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
let thresholds = $state<ThresholdDays | null>(untrack(() => preset?.thresholds) ?? null);
let capacity = $state<CapacityHistory | null>(untrack(() => preset?.capacity?.history) ?? null);
let capLimits = $state<CapacityLimit[]>(untrack(() => preset?.capacity?.limits) ?? []);
let CapacityCard = $state<CapacityCardComponent | null>(null);
/** A new limit's history is loading: the old one stays, faint. */
let capBusy = $state(false);
// Which cards' last load failed; a card with older data keeps it (the title row warns).
let failed = $state({ heat: false, risk: false, mix: false, capacity: false });
let generation = 0;
/** The range the shown data was loaded for (week presets are aligned by the backend). */
let range = $state<TimeRange | null>(null);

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
  const span = await resolveSpan(q, new Date());
  if (mine !== generation) return undefined;
  range = span;
  // The capacity card is the last one and needs two queries: the others do not wait for it.
  const pending = loadCapacity();
  const [h, r, m, d] = await Promise.all([
    commands.getHeatmap(span, q.metric),
    commands.limitRisk(span),
    commands.modelMixTrend(span, weekStart),
    commands.thresholdDays(span),
  ]);
  if (mine !== generation) return undefined;
  if (h.status === "ok") heatmap = h.data;
  if (r.status === "ok") risk = r.data;
  if (m.status === "ok") mix = m.data;
  if (d.status === "ok") thresholds = d.data;
  // The risk card is either of two; it fails if the one it shows failed.
  const riskFailed = r.status === "error" || d.status === "error";
  failed = { ...failed, heat: h.status === "error", risk: riskFailed, mix: m.status === "error" };
  const c = await pending;
  if (mine !== generation) return undefined;
  if (c) {
    capacity = c.history;
    capLimits = c.limits;
  }
  failed = {
    heat: h.status === "error",
    risk: riskFailed,
    mix: m.status === "error",
    capacity: c == null,
  };
  if (h.status !== "ok" || r.status !== "ok" || m.status !== "ok" || d.status !== "ok" || !c) {
    return null;
  }
  return Math.min(
    h.data.generated_at,
    r.data.generated_at,
    m.data.generated_at,
    d.data.generated_at,
    c.history.generated_at,
  );
}

/** The card's code and messages with the chosen limit's history; `null` if any failed. */
async function loadCapacity(): Promise<{
  history: CapacityHistory;
  limits: CapacityLimit[];
} | null> {
  try {
    const [card, l] = await Promise.all([loadCapacityCard(), commands.capacityLimits()]);
    CapacityCard = card;
    if (l.status !== "ok") return null;
    const h = await commands.capacityHistory(pickLimit(l.data, capacityChoice.limit));
    return h.status === "ok" ? { history: h.data, limits: l.data } : null;
  } catch {
    return null;
  }
}

async function pickCapacity(limit: LimitRef) {
  capacityChoice.limit = limit;
  if (preset || !inTauri()) return;
  capBusy = true;
  const h = await commands.capacityHistory(limit);
  capBusy = false;
  if (h.status === "ok") capacity = h.data;
}

function apply(change: Partial<PatternsQuery>) {
  location.hash = hrefFor("patterns", null, toPatternsQuery({ ...current, ...change }));
}

/** A cell's sessions: the same span, that week-day and hour (Step 18i). */
function cellHref(c: HeatCell): string {
  const slot = { weekday: c.weekday, hour: c.hour };
  return hrefFor("sessions", null, heatSessionsQuery(current, range, slot));
}

/** An hour's sessions on every day of the span (Step 18m). */
function hourHref(hour: number): string {
  return hrefFor("sessions", null, heatSessionsQuery(current, range, { weekday: null, hour }));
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
const mixScales = $derived(
  MIX_SCALES.map((value) => ({ value, label: t(`patterns-mix-scale-${value}`) })),
);
const weeklyOnly = $derived(thresholds != null && !thresholds.five_hour);
const noPercent = $derived(heatmap?.metric === "percent" && heatmap.basis == null);
const emptyHeat = $derived(heatmap != null && (heatmap.max_total ?? 0) <= 0);

// The cards under the heat map come in together with their data (open items sweep, after
// Step 18d's placeholders): the threshold days card is as tall as its weeks, unknown before the
// query, and grew over the cards below it. Inserted at once, nothing that was drawn moves. The
// data is never dropped again, so a new range keeps the old cards until the new data lands.
const settled = $derived(
  (heatmap != null || failed.heat) &&
    ((risk != null && thresholds != null) || failed.risk) &&
    (mix != null || failed.mix),
);
// The capacity card loads after the others: its placeholder is as tall as the card (ADR-087).
const CAPACITY_BODY = "300px";

onMount(() => {
  if (preset) {
    if (preset.capacity) void loadCapacityCard().then((c) => (CapacityCard = c));
    return;
  }
  return live.start();
});
</script>

<div class="page">
  <search class="filters" aria-label={t("patterns-filters")}>
    <SpanFilter value={current} onchange={apply} />
    <span class="grow"></span>
    <ExportButton kind="daily" request={() => ({ kind: "daily", range: range ?? spanRange(current, new Date()) })} />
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
      <!-- The note's line, as below: what loads is as tall as what it replaces. -->
      <p class="note after"></p>
    {:else if noPercent}
      <p class="note">{t("patterns-percent-none")}</p>
    {:else if emptyHeat}
      <EmptyState title={t("patterns-empty")} />
    {:else}
      <!-- Percent cells over a low-confidence calibration are drawn faint (`basis.dim`). -->
      <div class:faint={heatmap.basis?.dim} title={heatmap.basis?.dim ? t("main-dim-tip") : undefined}>
        <HeatGrid cells={heatmap.cells} max={heatmap.max_total ?? 0} {first} format={format(heatmap.metric)} href={cellHref} />
      </div>
      <!-- The line is kept for every metric (Step 18j), so switching to the percentage does
           not push the cards below. -->
      <p class="note after">
        {#if heatmap.basis}{t("patterns-percent-note")}<Stale on={heatmap.basis.stale} />{/if}
      </p>
    {/if}
  </Card>

  {#if settled}
  <div class="pair">
    <Card title={t("patterns-hours")}>
      {#if !heatmap}
        <LoadError inline text={t("main-section-failed")} onretry={retry} />
      {:else if noPercent || emptyHeat}
        <p class="note">{t(noPercent ? "patterns-percent-none" : "patterns-empty")}</p>
      {:else}
        <HourBars hours={heatmap.hours} format={format(heatmap.metric)} href={hourHref} />
      {/if}
    </Card>

    <!-- Accounts without 5-hour windows get the weekly threshold days (ADR-077). -->
    <Card title={t(weeklyOnly ? "patterns-thresholds" : "patterns-risk")}>
      {#if !risk || !thresholds}
        <LoadError inline text={t("main-section-failed")} onretry={retry} />
      {:else if weeklyOnly}
        <ThresholdCard data={thresholds} />
      {:else}
        <RiskCard {risk} />
      {/if}
    </Card>
  </div>

  <Card title={t("patterns-mix")}>
    {#snippet corner()}
      <Segmented
        value={current.mix}
        options={mixScales}
        label={t("patterns-mix-scale")}
        onchange={(m: MixScale) => apply({ mix: m })}
      />
    {/snippet}
    {#if !mix}
      <LoadError inline text={t("main-section-failed")} onretry={retry} />
    {:else if mix.weeks.length === 0 || mix.weeks.every((w) => w.total <= 0)}
      <EmptyState title={t("patterns-empty")} />
    {:else}
      <MixChart trend={mix} scale={current.mix} />
    {/if}
  </Card>

  <Card title={t("patterns-capacity")}>
    {#if (!capacity || !CapacityCard) && failed.capacity}
      <LoadError inline text={t("main-section-failed")} onretry={retry} />
    {:else if !capacity || !CapacityCard}
      <Skeleton width="100%" height={CAPACITY_BODY} />
    {:else}
      <CapacityCard history={capacity} limits={capLimits} onlimit={pickCapacity} busy={capBusy} />
    {/if}
  </Card>
  {/if}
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
  /* Each card is as tall as its own content (Step 18j): stretched to its neighbour, the
     shorter one showed an empty lower half. */
  .pair {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(340px, 1fr));
    align-items: start;
    gap: var(--space-3);
  }
  .pending {
    opacity: 0.6;
    pointer-events: none;
  }
  .note.after {
    margin-top: var(--space-2);
    min-height: 16px;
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
