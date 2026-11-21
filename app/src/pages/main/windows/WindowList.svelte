<!--
  Every window of every kind in the range, newest first (Step 17a): keyset pages from
  `list_windows` in a virtual grid. Enter or a click opens the window's drawer.
-->
<script lang="ts">
import VirtualList from "../../../lib/components/VirtualList.svelte";
import { hour12, locale, percentText, t } from "../../../lib/i18n/i18n.svelte";
import type { LimitKind, Scope, WindowRow } from "../../../lib/ipc/bindings";
import { COMPACT_LIST_WIDTH } from "../../../lib/virtual";
import { usd } from "../../panel/detail";
import { basisStyle, peakStyle } from "../basis";
import LoadError from "../LoadError.svelte";
import { hrefFor } from "../router";
import Stale from "../Stale.svelte";

interface Props {
  rows: WindowRow[];
  hasMore: boolean;
  loading: boolean;
  onmore: () => void;
  /** The next page failed: show it at the end with a retry (Step 18f). */
  moreFailed?: boolean;
  onretry?: () => void;
  query: string;
}

let { rows, hasMore, loading, onmore, moreFailed = false, onretry, query }: Props = $props();

// Compact (Step 18d): start and end share a cell, one above the other.
const WIDE = "minmax(11em, 1.4fr) minmax(0, 1.3fr) minmax(0, 1.3fr) 5em 6.5em 4.5em 6em 5em";
const COMPACT = "minmax(7.5em, 1fr) minmax(7em, 1fr) 4.5em 5.5em 3.5em 5.5em 4em";
let width = $state(0);
const compact = $derived(width > 0 && width < COMPACT_LIST_WIDTH);

function when(ms: number): string {
  return new Date(ms).toLocaleString(locale(), {
    weekday: "short",
    day: "numeric",
    month: "short",
    hour: "2-digit",
    minute: "2-digit",
    hour12: hour12(),
  });
}

function limitName(kind: LimitKind, scope: Scope | null): string {
  if (kind === "session") return t("limit-five-hour");
  if (scope) return t("limit-weekly-scoped", { name: scope.model ?? scope.surface ?? "" });
  return t("limit-weekly");
}

function hit(r: WindowRow): string {
  if (r.hit_limit == null) return t("windows-hit-unknown");
  return r.hit_limit ? t("patterns-risk-hit") : t("windows-hit-no");
}
</script>

{#snippet header()}
  <span role="columnheader">{t("windows-col-limit")}</span>
  {#if compact}
    <span role="columnheader">{t("windows-col-start")} – {t("windows-col-end")}</span>
  {:else}
    <span role="columnheader">{t("windows-col-start")}</span>
    <span role="columnheader">{t("windows-col-end")}</span>
  {/if}
  <span role="columnheader" class="num">{t("windows-col-peak")}</span>
  <span role="columnheader">{t("windows-col-hit")}</span>
  <span role="columnheader" class="num">{t("windows-col-sessions")}</span>
  <span role="columnheader" class="num" title={t("main-cost-tip")}>{t("main-cost")}</span>
  <span role="columnheader" class="num">{t("windows-col-other")}</span>
{/snippet}

<VirtualList
  items={rows}
  key={(r) => r.id}
  label={t("windows-tab-list")}
  columns={compact ? COMPACT : WIDE}
  bind:width
  {header}
  hasMore={hasMore && !moreFailed}
  {loading}
  {onmore}
  onactivate={(r) => (location.hash = hrefFor("windows", String(r.id), query))}
>
  {#snippet footer()}
    {#if moreFailed && onretry}<LoadError inline text={t("main-more-failed")} {onretry} />{/if}
  {/snippet}
  {#snippet row(r: WindowRow)}
    {@const peak = peakStyle(r)}
    {@const share = basisStyle(r.basis)}
    <span role="gridcell" class="name" class:stacked={compact}>
      <span class="limit">{limitName(r.kind, r.scope)}</span>
      {#if r.open}<span class="tag">{t("windows-open")}</span>{/if}
      {#if r.estimated}<span class="tag dashed">{t("windows-estimated")}</span>{/if}
    </span>
    {#if compact}
      <span role="gridcell" class="muted both">
        <span>{when(r.starts_at)}</span>
        <span>{when(r.resets_at)}</span>
      </span>
    {:else}
      <span role="gridcell" class="muted">{when(r.starts_at)}</span>
      <span role="gridcell" class="muted">{when(r.resets_at)}</span>
    {/if}
    <span role="gridcell" class="num readout" class:muted={peak.dim} title={peak.dim ? t("main-dim-tip") : undefined}>
      {percentText(r.peak_percent, peak.approx)}<Stale on={peak.stale} />
    </span>
    <span role="gridcell" class:crit={r.hit_limit === true}>{hit(r)}</span>
    <span role="gridcell" class="num readout">{r.sessions}</span>
    <span role="gridcell" class="num readout">{t("sessions-usd", { usd: usd(r.cost) })}</span>
    <span role="gridcell" class="num readout" class:muted={share.dim || r.other_percent == null} title={share.dim ? t("main-dim-tip") : undefined}>
      {percentText(r.other_percent, true)}<Stale on={share.stale && r.other_percent != null} />
    </span>
  {/snippet}
</VirtualList>

<style>
  .name {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-width: 0;
    white-space: nowrap;
    overflow: hidden;
  }
  .name.stacked {
    flex-direction: column;
    align-items: flex-start;
    gap: 0;
  }
  .limit {
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .both {
    display: flex;
    flex-direction: column;
    min-width: 0;
    line-height: 16px;
    white-space: nowrap;
  }
  .tag {
    font: var(--type-caption);
    color: var(--text-2);
    border: 1px solid var(--stroke);
    border-radius: 999px;
    padding: 0 var(--space-2);
  }
  .tag.dashed {
    border-style: dashed;
  }
  .muted {
    color: var(--text-2);
  }
  .num {
    text-align: right;
  }
  .readout {
    font-size: 12px;
    font-family: var(--font-mono);
    white-space: nowrap;
  }
  .crit {
    color: var(--text-1);
    font-weight: 600;
  }
</style>
