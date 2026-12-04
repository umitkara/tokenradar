<!--
  A magnitude list (Step 15b): label, a thin bar sized against the largest row, and the value.
  One hue for every row (the job is magnitude, not identity); 4 px rounded data end on a 2 px
  track-less baseline, values in text ink (dataviz).
  Step 18m (ADR-085): a row's share is a visible column, no longer only in the hover text.
-->
<script lang="ts">
export interface BarItem {
  key: string;
  label: string;
  /** 0–100 of the largest row. */
  width: number;
  value: string;
  /** The row's share of the total, shown after the value (Step 18m). */
  share?: string;
  /** Hover text: exact numbers the value rounds. */
  title?: string;
  /** Where the label leads (a model's sessions, Step 18e). */
  href?: string;
}

let { items, label }: { items: BarItem[]; label: string } = $props();
const shares = $derived(items.some((i) => i.share != null));
</script>

<ul class="bars" class:shares aria-label={label}>
  {#each items as item (item.key)}
    <li title={item.title}>
      {#if item.href}
        <a class="label" href={item.href}>{item.label}</a>
      {:else}
        <span class="label">{item.label}</span>
      {/if}
      <span class="track" aria-hidden="true">
        {#if item.width > 0}
          <span class="bar" style:width="max(4px, {item.width}%)"></span>
        {/if}
      </span>
      <span class="value readout">{item.value}</span>
      {#if shares}<span class="share readout">{item.share ?? ""}</span>{/if}
    </li>
  {/each}
</ul>

<style>
  .bars {
    margin: 0;
    padding: 0;
    list-style: none;
    display: grid;
    grid-template-columns: minmax(0, max-content) minmax(40px, 1fr) max-content;
    column-gap: var(--space-3);
    row-gap: var(--space-2);
    align-items: center;
  }
  .bars.shares {
    grid-template-columns: minmax(0, max-content) minmax(40px, 1fr) max-content max-content;
  }
  .share {
    color: var(--text-2);
    text-align: end;
  }
  li {
    display: contents;
  }
  .label {
    font: var(--type-body);
    color: var(--text-1);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    max-width: 220px;
  }
  a.label {
    text-decoration: none;
  }
  a.label:hover {
    text-decoration: underline;
  }
  .track {
    display: block;
    min-width: 40px;
  }
  .bar {
    display: block;
    height: 6px;
    border-radius: 0 3px 3px 0;
    background: var(--signal-ok);
  }
  .value {
    font-variant-numeric: tabular-nums;
    color: var(--text-2);
    text-align: end;
  }
  @media (forced-colors: active) {
    .bar {
      background: CanvasText;
    }
  }
</style>
