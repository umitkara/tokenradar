<!--
  A list's time range (Step 18h): the presets, a link's "since" chip, and a custom range's two
  days. The sessions list, the projects list and a project's page share it.

  - Picking "Custom" starts from the last 7 days (or the days already in the fragment).
  - The fragment keeps a custom range earlier day first; when a pick comes the wrong way round
    the days are swapped and a note says so, until the next change.
  - Renders inline items, for the caller's filter bar to wrap.
-->
<script lang="ts">
import Segmented from "../../lib/components/Segmented.svelte";
import { t } from "../../lib/i18n/i18n.svelte";
import { formatDay, RANGE_PRESETS, type RangePreset, type RangeQuery } from "./sessions/filter";
import SinceChip from "./sessions/SinceChip.svelte";

interface Props {
  value: RangeQuery;
  /** The range "since" returns to when its chip is removed. */
  fallback: RangePreset;
  onchange: (next: RangeQuery) => void;
}

let { value, fallback, onchange }: Props = $props();

let swapped = $state(false);

const options = $derived(RANGE_PRESETS.map((v) => ({ value: v, label: t(`sessions-range-${v}`) })));

function setRange(range: RangePreset) {
  swapped = false;
  if (range !== "custom") {
    onchange({ range, from: null, to: null, at: null });
    return;
  }
  const today = new Date();
  const weekAgo = new Date(today);
  weekAgo.setDate(today.getDate() - 6);
  onchange({
    range,
    from: value.from ?? formatDay(weekAgo),
    to: value.to ?? formatDay(today),
    at: null,
  });
}

function setDay(which: "from" | "to", day: string) {
  if (!day) return;
  const other = which === "from" ? value.to : value.from;
  // ISO days compare as text.
  swapped = other != null && (which === "from" ? day > other : day < other);
  onchange({ ...value, [which]: day });
}
</script>

<Segmented value={value.range} {options} label={t("sessions-range")} onchange={setRange} />
{#if value.range === "since" && value.at != null}
  <SinceChip at={value.at} onclear={() => setRange(fallback)} />
{/if}
{#if value.range === "custom"}
  <label class="day">
    <span>{t("sessions-from")}</span>
    <input type="date" value={value.from ?? ""} onchange={(e) => setDay("from", e.currentTarget.value)} />
  </label>
  <label class="day">
    <span>{t("sessions-to")}</span>
    <input type="date" value={value.to ?? ""} onchange={(e) => setDay("to", e.currentTarget.value)} />
  </label>
  {#if swapped}<span class="swapped" role="status">{t("sessions-range-swapped")}</span>{/if}
{/if}

<style>
  .day {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    font: var(--type-caption);
    color: var(--text-2);
  }
  .day input {
    min-height: 32px;
    padding: 0 var(--space-2);
    border-radius: var(--radius-control);
    border: 1px solid var(--stroke);
    background: var(--surface-1);
    color: var(--text-1);
    font: var(--type-body);
    color-scheme: inherit;
  }
  .swapped {
    font: var(--type-caption);
    color: var(--signal-warn);
  }
</style>
