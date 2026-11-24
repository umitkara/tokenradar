<!--
  A native drop-down. `options` carry their own labels; the value keeps its type.
  The arrow is drawn here (Step 18j) so the control matches the project picker beside it; the
  list itself stays the system's.
-->
<script lang="ts" generics="T extends string | number">
interface Option {
  value: T;
  label: string;
}

interface Props {
  id?: string;
  value: T;
  options: readonly Option[];
  disabled?: boolean;
  /** Accessible name when no `<label for>` points here. */
  label?: string;
  onchange?: (value: T) => void;
}

let { id, value, options, disabled = false, label, onchange }: Props = $props();

function change(e: Event & { currentTarget: HTMLSelectElement }) {
  const picked = options[e.currentTarget.selectedIndex];
  if (picked) onchange?.(picked.value);
}
</script>

<span class="select">
  <select {id} {disabled} aria-label={label} onchange={change}>
    {#each options as option (option.value)}
      <option value={String(option.value)} selected={option.value === value}>{option.label}</option>
    {/each}
  </select>
</span>

<style>
  .select {
    position: relative;
    display: inline-block;
  }
  /* The arrow is drawn by the wrapper, not an element of its own: nothing sits over the control
     for assistive tech or the layout audit to trip on. */
  .select::after {
    content: "▾";
    position: absolute;
    inset-inline-end: var(--space-2);
    top: 50%;
    translate: 0 -50%;
    font-size: 10px;
    color: var(--text-2);
    pointer-events: none;
  }
  select {
    appearance: none;
    font: var(--type-body);
    min-height: 28px;
    min-width: 160px;
    padding: 0 calc(var(--space-2) + 14px) 0 var(--space-2);
    text-overflow: ellipsis;
    border-radius: var(--radius-control);
    border: 1px solid var(--stroke);
    background: var(--surface-2);
    color: var(--text-1);
  }
  select:disabled {
    opacity: 0.5;
  }
  option {
    background: var(--surface-0-solid);
    color: var(--text-1);
  }
  @media (forced-colors: active) {
    select {
      border-color: ButtonText;
    }
    .select::after {
      color: ButtonText;
    }
  }
</style>
