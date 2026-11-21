<!--
  Something could not be loaded (Step 18f): a page module, a page with nothing on screen yet, one
  card, or the next page of a list. Says so where the content would be, with "Retry"; the rest of
  the page keeps working.
-->
<script lang="ts">
import { t } from "../../lib/i18n/i18n.svelte";

interface Props {
  /** The message; the page's by default. */
  text?: string;
  onretry: () => void;
  /** One line inside a list or card, without the box. */
  inline?: boolean;
}

let { text, onretry, inline = false }: Props = $props();
</script>

<div class="error" class:inline role="alert">
  <span>{text ?? t("main-load-failed")}</span>
  <button type="button" onclick={onretry}>{t("main-retry")}</button>
</div>

<style>
  .error {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-3);
    padding: var(--space-2) var(--space-3);
    border-left: 2px solid var(--signal-crit);
    background: var(--surface-1);
    border-radius: var(--radius-control);
    color: var(--text-1);
    font: var(--type-body);
  }
  .inline {
    border-left: 0;
    background: transparent;
    padding: var(--space-2) 0;
    font: var(--type-caption);
  }
  button {
    min-height: 28px;
    padding: 0 var(--space-3);
    border: 1px solid var(--stroke);
    border-radius: var(--radius-control);
    background: var(--surface-1);
    color: var(--text-1);
    font: var(--type-caption);
    cursor: pointer;
  }
  button:hover {
    background: var(--surface-2);
  }
</style>
