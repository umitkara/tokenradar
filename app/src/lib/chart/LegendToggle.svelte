<!--
  A legend entry that shows or hides its line (Step 18i, ADR-079): the scoped weekly limit on the
  overview chart, off by default. A toggle button (`aria-pressed`) with the line's swatch, so the
  name and the colour stay together; off, the swatch is hollow.
-->
<script lang="ts">
export interface LegendToggleItem {
  id: string;
  label: string;
  /** The line's colour token, e.g. `--series-3`. */
  token: string;
  on: boolean;
  onchange: (on: boolean) => void;
}

let { item }: { item: LegendToggleItem } = $props();
</script>

<li>
  <button
    type="button"
    class="toggle"
    aria-pressed={item.on}
    onclick={() => item.onchange(!item.on)}
  >
    <span class="swatch" class:off={!item.on} style:--tone="var({item.token})" aria-hidden="true"></span>
    {item.label}
  </button>
</li>

<style>
  li {
    display: inline-flex;
  }
  .toggle {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    min-height: 24px;
    margin: -4px 0;
    padding: 0 var(--space-1);
    border: 1px solid transparent;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--text-2);
    font: var(--type-caption);
    cursor: pointer;
  }
  .toggle[aria-pressed="true"] {
    color: var(--text-1);
  }
  .toggle:hover {
    border-color: var(--stroke);
  }
  .toggle:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 1px;
  }
  .swatch {
    width: 12px;
    border-top: 2px solid var(--tone);
  }
  /* Off: an outline of the line, so the entry still says which colour it would be. */
  .swatch.off {
    height: 6px;
    border: 1px solid var(--tone);
    border-radius: 1px;
  }
</style>
