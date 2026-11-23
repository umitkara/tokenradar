<!--
  A sortable column header of a list (Step 18h, ADR-078). The header cell carries `aria-sort`
  when its column is the sorted one; the button inside takes the focus (Tab from the grid) and
  a click or Enter sorts by it: the sorted column flips its direction, another one starts
  descending. The arrow shows the direction of the sorted column only, in the gap beside the
  label.
-->
<script lang="ts">
import type { SortDir } from "../../lib/ipc/bindings";

interface Props {
  label: string;
  /** This column is the sorted one. */
  active: boolean;
  dir: SortDir;
  /** Numbers: the label and arrow align to the end. */
  num?: boolean;
  title?: string;
  onsort: () => void;
}

let { label, active, dir, num = false, title, onsort }: Props = $props();

const sort = $derived(active ? (dir === "asc" ? "ascending" : "descending") : undefined);
</script>

<span role="columnheader" class:num aria-sort={sort}>
  <button
    type="button"
    class="sort"
    class:active
    {title}
    onclick={onsort}
  >
    <span class="label">{label}</span>
    <span class="arrow" aria-hidden="true">{active ? (dir === "asc" ? "↑" : "↓") : ""}</span>
  </button>
</span>

<style>
  [role="columnheader"] {
    display: flex;
    min-width: 0;
  }
  .num {
    justify-content: flex-end;
  }
  .sort {
    position: relative;
    display: inline-flex;
    align-items: center;
    min-width: 0;
    max-width: 100%;
    min-height: 24px;
    padding: 0;
    border: none;
    background: none;
    color: inherit;
    font: inherit;
    cursor: pointer;
    border-radius: 4px;
  }
  .sort:hover,
  .sort.active {
    color: var(--text-1);
  }
  .sort:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 1px;
  }
  .label {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  /* The arrow sits in the column gap, outside the label: sorting neither moves the label nor
     takes width from it (a narrow column keeps its whole header). */
  .arrow {
    position: absolute;
    inset-inline-start: 100%;
    padding-inline-start: 2px;
  }
  .num .arrow {
    inset-inline-start: auto;
    inset-inline-end: 100%;
    padding-inline: 0 2px;
  }
</style>
