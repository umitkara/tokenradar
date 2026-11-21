<!--
  The overview (Step 15b). One page that answers, top to bottom: where am I now, how is this week
  going, what is using it, how much value am I getting (design-language.md §5). Everything comes
  from `get_overview`; the page lays it out.

  - Refreshes from core events while visible (usage, limits, calibration), at most every 10 s,
    and in full whenever the window becomes visible again (`live.svelte.ts`). The title row shows
    when it last read the data; a failed refresh keeps the old data (Step 18f).
-->
<script lang="ts">
import { onMount, tick } from "svelte";
import Card from "../../../lib/components/Card.svelte";
import Skeleton from "../../../lib/components/Skeleton.svelte";
import { type CoreEvent, commands, type Overview } from "../../../lib/ipc/bindings";
import { inTauri } from "../../../lib/ipc/runtime";
import LoadError from "../LoadError.svelte";
import { createLive } from "../live.svelte";
import OverviewBody from "../overview/OverviewBody.svelte";

let _props: { param: string | null } = $props();

let overview = $state<Overview | null>(null);
let loaded = $state(!inTauri());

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
    const result = await commands.getOverview();
    loaded = true;
    if (result.status !== "ok") return null;
    const first = overview == null;
    overview = result.data;
    if (first) void markPainted();
    return result.data.generated_at;
  },
});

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
    <OverviewBody {overview} />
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
