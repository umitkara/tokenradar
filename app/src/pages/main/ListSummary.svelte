<!--
  A list's summary line (Step 18h, ADR-078): how many rows the filters list, their cost and
  tokens, over every page rather than the ones loaded. It comes from its own query after the
  list has painted, so it keeps its height while it loads (`parts` null) and the list does not
  move when it arrives. The figures are the export's: the same filter, the same conditions.
  `extra` is a last part with its own markup (the projects' hidden count and its link): it
  arrives with the figures, inside the reserved line, so it cannot push the list down either.
-->
<script lang="ts">
import type { Snippet } from "svelte";

interface Props {
  /** The figures, in order; `null` while they load. */
  parts: string[] | null;
  /** Whole-row tooltip (what the figures count). */
  title?: string;
  /** A last part after the figures, shown with them. */
  extra?: Snippet;
}

let { parts, title, extra }: Props = $props();
</script>

<p class="summary" {title} aria-busy={parts == null}>
  {#if parts}
    {#each parts as part, i (i)}
      {#if i > 0}<span class="sep" aria-hidden="true">·</span>{/if}<span class="part">{part}</span>
    {/each}
    {#if extra}<span class="sep" aria-hidden="true">·</span><span class="part">{@render extra()}</span>{/if}
  {/if}
</p>

<style>
  .summary {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0 var(--space-2);
    min-height: 1.5em;
    margin: 0;
    font: var(--type-caption);
    color: var(--text-2);
  }
  .part {
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }
  .sep {
    color: var(--text-3);
  }
</style>
