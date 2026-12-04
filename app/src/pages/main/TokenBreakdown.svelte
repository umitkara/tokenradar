<!--
  Tokens by kind (Step 18h): input, output, cache reads and cache writes as magnitude bars, the
  overview's own form (`BarList`), with the total under them. A session's and a project's
  detail show it.

  Step 18k (ADR-081): a session's detail adds the thinking tokens inside the output under the
  bars. `null` is unknown (raw events pruned) and shows `–` with the reason; `undefined` (a
  project) shows no line.
-->
<script lang="ts">
import Tooltip from "../../lib/components/Tooltip.svelte";
import { pct } from "../../lib/i18n/format";
import { locale, t } from "../../lib/i18n/i18n.svelte";
import type { TokenSums } from "../../lib/ipc/bindings";
import BarList, { type BarItem } from "./overview/BarList.svelte";
import { countOf, tokenSumRows } from "./overview/view";

let { tokens, thinking }: { tokens: TokenSums; thinking?: number | null } = $props();

const KEYS = {
  input: "overview-token-input",
  output: "overview-token-output",
  cache_read: "overview-token-cache-read",
  cache_write: "overview-token-cache-write",
} as const;

const count = (n: number) => t("overview-count", countOf(n));
const rows = $derived(tokenSumRows(tokens));
const total = $derived(tokens.input + tokens.output + tokens.cache_read + tokens.cache_write);
const items = $derived<BarItem[]>(
  rows.map((r) => ({
    key: r.key,
    label: t(KEYS[r.key]),
    width: r.width,
    value: count(r.value),
    share: pct(locale(), r.share),
    title: r.value.toLocaleString(locale()),
  })),
);
</script>

{#if total === 0}
  <p class="note">{t("project-models-empty")}</p>
{:else}
  <BarList {items} label={t("session-tokens")} />
  {#if thinking !== undefined}
    <p class="thinking">
      <span>{t("session-thinking")}</span>
      <Tooltip text={t(thinking == null ? "session-thinking-unknown-tip" : "session-thinking-tip")}>
        <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
        <span class="readout" tabindex="0">{thinking == null ? t("value-none") : count(thinking)}</span>
      </Tooltip>
    </p>
  {/if}
  <p class="note">{t("main-tokens-total", { count: total.toLocaleString(locale()) })}</p>
{/if}

<style>
  .thinking {
    display: flex;
    justify-content: space-between;
    gap: var(--space-3);
    margin: var(--space-2) 0 0;
    font: var(--type-caption);
    color: var(--text-2);
  }
  .thinking .readout {
    color: var(--text-1);
    border-radius: 2px;
  }
  .thinking .readout:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
  }
  .note {
    margin: var(--space-2) 0 0;
    font: var(--type-caption);
    color: var(--text-2);
  }
</style>
