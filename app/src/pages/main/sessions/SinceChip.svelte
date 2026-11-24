<!--
  The "since" range a link set (Step 18e, ADR-075): "Since Wed 11:00 ×". It has no button among
  the presets, so it shows as a chip next to them; removing it returns to the default range.
-->
<script lang="ts">
import { tooltipTime } from "../../../lib/chart/model";
import { hour12, locale, t } from "../../../lib/i18n/i18n.svelte";
import FilterChip from "../FilterChip.svelte";

interface Props {
  /** Unix ms. */
  at: number;
  onclear: () => void;
}

let { at, onclear }: Props = $props();

// "Çar 18 Kas 11:00", the chart tooltip's format; the message adds the case suffix.
const when = $derived(tooltipTime(locale(), hour12(), at));
</script>

<FilterChip
  text={t("sessions-range-since", { at: when })}
  title={new Date(at).toLocaleString(locale())}
  clear={t("sessions-range-since-clear")}
  {onclear}
/>
