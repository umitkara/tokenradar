<!--
  The overview's sections, top to bottom (design-language.md §5, ADR-067). Shared by the page
  and the gallery, so the gallery shows the real layout with synthetic data.
-->
<script lang="ts">
import type { Overview, RangeExplanation, TimeRange } from "../../../lib/ipc/bindings";
import ChartSection from "./ChartSection.svelte";
import type { ChartExtra, ChartRange } from "./chart";
import NowSection from "./NowSection.svelte";
import OtherSection from "./OtherSection.svelte";
import PlanSection from "./PlanSection.svelte";
import TopSection from "./TopSection.svelte";
import WeekSection from "./WeekSection.svelte";

/** The chart's range and what it needs beyond the overview (`chart.ts`). */
export interface ChartState {
  range: ChartRange;
  extra: ChartExtra | null;
  failed?: boolean;
  onrange: (range: ChartRange) => void;
  onretry?: () => void;
  /** The scoped limits' line (Step 18i) and its toggle. */
  scoped?: boolean;
  onscoped?: (on: boolean) => void;
  /** The range being explained (Step 18m) and its setter. */
  sel?: TimeRange | null;
  onsel?: (range: TimeRange | null) => void;
  /** The gallery's explanation (no backend there). */
  explained?: RangeExplanation | null;
}

let { overview, chart }: { overview: Overview; chart: ChartState } = $props();
</script>

<NowSection {overview} />
<ChartSection {overview} {...chart} />
<WeekSection {overview} />
<TopSection {overview} />
<div class="pair">
  <OtherSection {overview} />
  <PlanSection plan={overview.plan} />
</div>

<style>
  .pair {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(320px, 100%), 1fr));
    gap: var(--space-4);
    align-items: stretch;
  }
</style>
