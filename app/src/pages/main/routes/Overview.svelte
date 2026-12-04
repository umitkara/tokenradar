<!--
  The overview (Step 15b). One page that answers, top to bottom: where am I now, how is this week
  going, what is using it, how much value am I getting (design-language.md §5). Everything comes
  from `get_overview`; the page lays it out.

  - The chart's range lives in the URL fragment (`#overview?chart=30d`); what it needs beyond
    `get_overview` loads with it, so the first paint has the pace view (Step 18g-b).
  - Refreshes from core events while visible (usage, limits, calibration), at most every 10 s,
    and in full whenever the window becomes visible again (`live.svelte.ts`). The title row shows
    when it last read the data; a failed refresh keeps the old data (Step 18f).
-->
<script lang="ts">
import { onMount, tick, untrack } from "svelte";
import Card from "../../../lib/components/Card.svelte";
import Skeleton from "../../../lib/components/Skeleton.svelte";
import { type CoreEvent, commands, type Overview, type TimeRange } from "../../../lib/ipc/bindings";
import { inTauri } from "../../../lib/ipc/runtime";
import LoadError from "../LoadError.svelte";
import { createLive } from "../live.svelte";
import {
  type ChartExtra,
  type ChartRange,
  loadChartExtra,
  parseOverviewQuery,
  toOverviewQuery,
} from "../overview/chart";
import OverviewBody from "../overview/OverviewBody.svelte";
import { hrefFor } from "../router";

let { query }: { param: string | null; query: string } = $props();

let overview = $state<Overview | null>(null);
let loaded = $state(!inTauri());
const parsed = $derived(parseOverviewQuery(query));
const range = $derived(parsed.chart);
const scoped = $derived(parsed.scoped);
const sel = $derived(parsed.sel);
let extra = $state<ChartExtra | null>(null);
let extraFailed = $state(false);
/** The range `extra` belongs to: a range change shows a placeholder, not the old range's data. */
let extraRange = $state<ChartRange | null>(null);
let chartGeneration = 0;

/** Events that change what the page shows. */
const RELEVANT = new Set<CoreEvent["type"]>([
  "usage_appended",
  "limits_updated",
  "calibration_updated",
  "calibration_suspect",
]);

const live = createLive({
  relevant: RELEVANT,
  header: true,
  load: async () => {
    const asked = range;
    const [result] = await Promise.all([commands.getOverview(), loadChart(asked)]);
    loaded = true;
    if (result.status !== "ok") return null;
    const first = overview == null;
    overview = result.data;
    if (first) void markPainted();
    return extraFailed ? null : result.data.generated_at;
  },
});

async function loadChart(asked: ChartRange) {
  const mine = ++chartGeneration;
  const got = await loadChartExtra(asked, Date.now());
  if (mine !== chartGeneration) return;
  extraFailed = got == null;
  if (got) {
    extra = got;
    extraRange = asked;
  }
}

// A range change loads only the chart; the first load is `live.run`'s.
let seen: ChartRange | null = null;
$effect(() => {
  const asked = range;
  untrack(() => {
    if (seen != null && seen !== asked && inTauri()) void loadChart(asked);
    seen = asked;
  });
});

function setRange(next: ChartRange) {
  location.hash = hrefFor("overview", null, toOverviewQuery({ chart: next, scoped, sel: null }));
}

/** The legend's scoped toggle, kept in the URL like the range; the data is already loaded. */
function setScoped(on: boolean) {
  location.hash = hrefFor("overview", null, toOverviewQuery({ chart: range, scoped: on, sel }));
}

/** The range being explained (Step 18m), kept in the URL; no reload, the panel asks itself. */
function setSel(next: TimeRange | null) {
  location.hash = hrefFor("overview", null, toOverviewQuery({ chart: range, scoped, sel: next }));
}

/** `overview:data`: from navigation to the first paint with data (perf budget, Step 15b). */
async function markPainted() {
  await tick();
  requestAnimationFrame(() => {
    if (performance.getEntriesByName("overview:data").length > 0) return;
    performance.measure("overview:data", { start: 0, end: performance.now() });
  });
}

onMount(() => {
  const stop = live.start();
  if (inTauri()) void live.run();
  return stop;
});
</script>

<div class="overview">
  {#if !loaded}
    <Card><Skeleton width="100%" height="168px" /></Card>
    <Card><Skeleton width="100%" height="220px" /></Card>
  {:else if !overview}
    <LoadError onretry={() => void live.run()} />
  {:else}
    <OverviewBody
      {overview}
      chart={{
        range,
        extra: extraRange === range ? extra : null,
        failed: extraFailed,
        onrange: setRange,
        scoped,
        onscoped: setScoped,
        sel,
        onsel: setSel,
        onretry: () => void loadChart(range),
      }}
    />
  {/if}
</div>

<style>
  .overview {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    container-type: inline-size;
    min-width: 0;
  }
</style>
