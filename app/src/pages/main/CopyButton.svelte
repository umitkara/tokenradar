<!--
  A text button that copies `text` to the clipboard (Step 18h): a session's id or resume
  command, a project's path. The WebView's own clipboard API, on the click; no plugin. The
  outcome shows next to it for a few seconds, in a polite live region.
-->
<script lang="ts">
import { onDestroy } from "svelte";
import { t } from "../../lib/i18n/i18n.svelte";

interface Props {
  text: string;
  label: string;
  title?: string;
}

let { text, label, title }: Props = $props();

let status = $state<string | null>(null);
let timer: ReturnType<typeof setTimeout> | undefined;

async function copy() {
  try {
    await navigator.clipboard.writeText(text);
    status = t("main-copied");
  } catch {
    status = t("main-copy-failed");
  }
  clearTimeout(timer);
  timer = setTimeout(() => (status = null), 3000);
}

onDestroy(() => clearTimeout(timer));
</script>

<span class="copy">
  <button type="button" class="link" {title} onclick={copy}>{label}</button>
  <span class="status" role="status">{status ?? ""}</span>
</span>

<style>
  .copy {
    display: inline-flex;
    align-items: baseline;
    gap: var(--space-2);
  }
  .link {
    padding: 0;
    border: 0;
    background: none;
    color: var(--text-1);
    text-decoration: underline;
    font: var(--type-caption);
    cursor: pointer;
    border-radius: 2px;
  }
  .link:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
  }
  .status {
    font: var(--type-caption);
    color: var(--text-2);
  }
  .status:empty {
    display: none;
  }
</style>
