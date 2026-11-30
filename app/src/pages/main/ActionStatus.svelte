<!--
  What a row or detail action did (Step 18k): "Copied", "Opening a terminal", or why nothing
  started, in a polite live region. With no `claude` on PATH it offers to copy the resume
  command instead. `floating` puts it at the window's bottom edge (the lists, whose menu has
  closed by then); otherwise it sits inline next to the actions.
-->
<script lang="ts">
import { t } from "../../lib/i18n/i18n.svelte";
import type { Outcome } from "./actions";

interface Props {
  outcome: Outcome | null;
  floating?: boolean;
}

let { outcome, floating = false }: Props = $props();
let copied = $state<string | null>(null);

$effect(() => {
  void outcome;
  copied = null;
});

async function copy(text: string) {
  try {
    await navigator.clipboard.writeText(text);
    copied = t("main-copied");
  } catch {
    copied = t("main-copy-failed");
  }
}
</script>

<span class="status" class:floating class:shown={outcome != null} class:error={outcome?.tone === "error"} role="status">
  {#if outcome}
    {t(outcome.key, outcome.args ?? {})}
    {#if outcome.copy}
      {@const command = outcome.copy}
      <button type="button" class="link" onclick={() => copy(command)}>{t("action-copy-command")}</button>
      {#if copied}<span>{copied}</span>{/if}
    {/if}
  {/if}
</span>

<style>
  .status {
    font: var(--type-caption);
    color: var(--text-2);
  }
  .status.error {
    color: var(--text-1);
  }
  .floating {
    position: fixed;
    inset-inline: 0;
    bottom: var(--space-4);
    width: max-content;
    max-width: min(480px, calc(100vw - 32px));
    margin-inline: auto;
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-card);
    border: 1px solid var(--stroke);
    background: var(--surface-0-solid);
    color: var(--text-1);
    z-index: 10;
  }
  .floating:not(.shown) {
    visibility: hidden;
  }
  .link {
    margin-inline-start: var(--space-2);
    padding: 0;
    border: 0;
    background: none;
    color: var(--text-1);
    text-decoration: underline;
    font: inherit;
    cursor: pointer;
    border-radius: 2px;
  }
  .link:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
  }
  @media (forced-colors: active) {
    .floating {
      border-color: CanvasText;
    }
  }
</style>
