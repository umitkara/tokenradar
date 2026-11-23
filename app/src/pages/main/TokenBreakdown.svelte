<!--
  Tokens by kind (Step 18h): input, output, cache reads and cache writes as magnitude bars, the
  overview's own form (`BarList`), with the total under them. A session's and a project's
  detail show it.
-->
<script lang="ts">
import { pct } from "../../lib/i18n/format";
import { locale, t } from "../../lib/i18n/i18n.svelte";
import type { TokenSums } from "../../lib/ipc/bindings";
import BarList, { type BarItem } from "./overview/BarList.svelte";
import { countOf, tokenSumRows } from "./overview/view";

let { tokens }: { tokens: TokenSums } = $props();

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
    title: `${r.value.toLocaleString(locale())} · ${pct(locale(), r.share)}`,
  })),
);
</script>

{#if total === 0}
  <p class="note">{t("project-models-empty")}</p>
{:else}
  <BarList {items} label={t("session-tokens")} />
  <p class="note">{t("main-tokens-total", { count: total.toLocaleString(locale()) })}</p>
{/if}

<style>
  .note {
    margin: var(--space-2) 0 0;
    font: var(--type-caption);
    color: var(--text-2);
  }
</style>
