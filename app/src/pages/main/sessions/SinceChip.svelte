<!--
  The "since" range a link set (Step 18e, ADR-075): "Since Wed 11:00 ×". It has no button among
  the presets, so it shows as a chip next to them; removing it returns to the default range.
-->
<script lang="ts">
import { tooltipTime } from "../../../lib/chart/model";
import { hour12, locale, t } from "../../../lib/i18n/i18n.svelte";

interface Props {
  /** Unix ms. */
  at: number;
  onclear: () => void;
}

let { at, onclear }: Props = $props();

// "Çar 18 Kas 11:00", the chart tooltip's format; the message adds the case suffix.
const when = $derived(tooltipTime(locale(), hour12(), at));
</script>

<span class="chip">
  <span title={new Date(at).toLocaleString(locale())}>{t("sessions-range-since", { at: when })}</span>
  <button type="button" aria-label={t("sessions-range-since-clear")} title={t("sessions-range-since-clear")} onclick={onclear}>×</button>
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
