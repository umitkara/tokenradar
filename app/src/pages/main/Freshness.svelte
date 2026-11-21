<!--
  When the data on screen was last read, and a refresh button (Step 18f). In the shell's title row
  for the page and in the window drawer's header for the drawer.

  - The time is the backend's `generated_at`: when the page last read the database, not how old
    the readings are (a limit reading's age is on the overview's source badge). The words say
    "Refreshed", and the tooltip explains it.
  - A failed refresh keeps the old data on screen and turns the row into a warning with a retry.
  - Nothing before the first load (the skeletons say that).
-->
<script lang="ts">
import IconButton from "../../lib/components/IconButton.svelte";
import { clock, weekdayClock } from "../../lib/i18n/format";
import { hour12, locale, t } from "../../lib/i18n/i18n.svelte";
import Icon from "../panel/Icon.svelte";
import type { Freshness } from "./live.svelte";

interface Props {
  state: Freshness;
  onrefresh: () => void;
}

let { state, onrefresh }: Props = $props();

function when(ms: number): string {
  const d = new Date(ms);
  const today = new Date().toDateString() === d.toDateString();
  return today
    ? clock(locale(), d.getHours(), d.getMinutes(), hour12())
    : weekdayClock(locale(), d.getDay(), d.getHours(), d.getMinutes(), hour12());
}
</script>

{#if state.failed}
  <p class="fresh failed" role="status">
    <span>{t("main-refresh-failed")}</span>
    <button type="button" class="retry" disabled={state.busy} onclick={onrefresh}>{t("main-retry")}</button>
  </p>
{:else if state.at != null}
  <p class="fresh" title={t("main-refreshed-tip")}>
    <span>{t("main-refreshed", { at: when(state.at) })}</span>
    <IconButton label={t("main-refresh")} disabled={state.busy} aria-busy={state.busy} onclick={onrefresh}>
      <Icon name="refresh" />
    </IconButton>
  </p>
{/if}

<style>
  .fresh {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    margin: 0;
    font: var(--type-caption);
    color: var(--text-2);
    white-space: nowrap;
  }
  .failed {
    color: var(--signal-warn);
    gap: var(--space-2);
  }
  .retry {
    min-height: 28px;
    padding: 0 var(--space-2);
    border: 1px solid var(--stroke);
    border-radius: var(--radius-control);
    background: var(--surface-1);
    color: var(--text-1);
    font: var(--type-caption);
    cursor: pointer;
  }
  .retry:hover:not(:disabled) {
    background: var(--surface-2);
  }
</style>
