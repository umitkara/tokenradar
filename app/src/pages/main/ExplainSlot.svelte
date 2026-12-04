<!--
  Where "explain this range" goes under a limit chart (Step 18m, ADR-085). With no selection only
  the hint line, here; the panel itself loads with the first selection, so the overview's first
  load does not carry it (ADR-075). While it loads, the panel's placeholder height is kept.
-->
<script lang="ts">
import type { Component } from "svelte";
import Skeleton from "../../lib/components/Skeleton.svelte";
import { t } from "../../lib/i18n/i18n.svelte";
import type { LimitRef, RangeExplanation, TimeRange } from "../../lib/ipc/bindings";

interface Props {
  range: TimeRange | null;
  limits: readonly LimitRef[];
  previous?: boolean;
  onclear: () => void;
  fixture?: RangeExplanation | null;
}

let props: Props = $props();

type PanelComponent = Component<Props>;
let Panel = $state<PanelComponent | null>(null);
let loading = false;
$effect(() => {
  if (!props.range || Panel || loading) return;
  loading = true;
  import("./ExplainPanel.svelte")
    .then((m) => {
      Panel = m.default as PanelComponent;
    })
    .catch(() => {
      // Stays on the placeholder; the next selection tries again.
      loading = false;
    });
});
</script>

{#if Panel}
  <Panel {...props} />
{:else}
  <div class="explain">
    {#if props.range}
      <Skeleton width="100%" height="168px" />
    {:else}
      <p class="hint">{t("explain-hint")}</p>
    {/if}
  </div>
{/if}

<style>
  /* As ExplainPanel's frame, so nothing moves when it arrives. */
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
</style>
