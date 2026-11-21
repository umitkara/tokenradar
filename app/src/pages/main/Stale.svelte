<!--
  The "being recomputed" mark after a value computed with an older calibration (Step 18f,
  `basis.stale`). A small glyph that fits a table cell; the words are for screen readers and the
  tooltip says why.
-->
<script lang="ts">
import { t } from "../../lib/i18n/i18n.svelte";

let { on }: { on: boolean } = $props();
</script>

{#if on}
  <span class="stale" title="{t('main-stale')}: {t('main-stale-tip')}">
    <span aria-hidden="true">↻</span><span class="visually-hidden">({t("main-stale")})</span>
  </span>
{/if}

<style>
  .stale {
    margin-inline-start: 0.25em;
    color: var(--text-2);
    font-family: var(--font-ui, system-ui);
    cursor: help;
  }
</style>
