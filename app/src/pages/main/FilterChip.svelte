<!--
  A filter a link set, shown as a removable chip: "Since Wed 11:00 ×" (Step 18e), "Mon 14:00–15:00 ×"
  (Step 18i). It has no control of its own among the filters, so the chip is where it is seen and
  removed.
-->
<script lang="ts">
interface Props {
  text: string;
  /** Tooltip of the text: the full value or what the filter does. */
  title?: string;
  /** The remove button's accessible name. */
  clear: string;
  onclear: () => void;
}

let { text, title, clear, onclear }: Props = $props();
</script>

<span class="chip">
  <span {title}>{text}</span>
  <button type="button" aria-label={clear} title={clear} onclick={onclear}>×</button>
</span>

<style>
  .chip {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    min-height: 32px;
    padding: 0 var(--space-1) 0 var(--space-3);
    border-radius: var(--radius-control);
    border: 1px solid color-mix(in oklab, var(--accent) 60%, transparent);
    background: var(--surface-1);
    color: var(--text-1);
    font: var(--type-body);
    white-space: nowrap;
  }
  button {
    display: inline-grid;
    place-items: center;
    width: 24px;
    height: 24px;
    padding: 0;
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--text-2);
    font: var(--type-body);
    cursor: pointer;
  }
  button:hover {
    background: var(--surface-2);
    color: var(--text-1);
  }
  button:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 1px;
  }
</style>
