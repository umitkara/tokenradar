<!--
  The settings, as a page of the main window (Step 18c): `#settings/<section>`. The shell
  (`Main.svelte`) lists the sections in the navigation; this renders the active one.

  A link from the panel, the tray or the widget names a part of a section
  (`#settings?section=api`); `targetFor` turns it into a section and the element to scroll to and
  focus, and the address becomes the section's own.
-->
<script lang="ts">
import { onMount, tick } from "svelte";
import { t } from "../../../lib/i18n/i18n.svelte";
import AboutTab from "../../settings/AboutTab.svelte";
import GeneralTab from "../../settings/GeneralTab.svelte";
import NotificationsTab from "../../settings/NotificationsTab.svelte";
import PrivacyTab from "../../settings/PrivacyTab.svelte";
import SourcesTab from "../../settings/SourcesTab.svelte";
import StatuslineTab from "../../settings/StatuslineTab.svelte";
import { startSettings } from "../../settings/state.svelte";
import { type Tab, tabOf } from "../../settings/tabs";
import { targetFor } from "../../settings/view";
import { hrefFor, SETTINGS_ROUTE } from "../router";

let { param, query }: { param: string | null; query: string } = $props();

const tab = $derived(tabOf(param));
let error = $state<string | null>(null);

function onerror(key: string | null) {
  error = key;
}

/**
 * Shows `next` and, inside it, the element with id `anchor`. The address changes without waiting
 * for the browser's own `hashchange`, so the section is rendered by the time the anchor is looked
 * up. `replace` keeps a section request out of the history.
 */
async function show(next: Tab, anchor: string | null = null, replace = false) {
  const href = hrefFor(SETTINGS_ROUTE, next);
  if (location.hash !== href) {
    if (replace) history.replaceState(null, "", href);
    else history.pushState(null, "", href);
    dispatchEvent(new HashChangeEvent("hashchange"));
  }
  if (!anchor) return;
  await tick();
  const target = document.getElementById(anchor);
  target?.scrollIntoView({ block: "start" });
  target?.focus({ preventScroll: true });
}

$effect(() => {
  const section = new URLSearchParams(query).get("section");
  if (section === null) return;
  const target = targetFor(section);
  void show(target.tab, target.anchor, true);
});

// A message about one section does not follow the user to the next.
$effect(() => {
  void tab;
  error = null;
});

onMount(() => startSettings());
</script>

<!-- The statusline editor scrolls its own columns and keeps the preview in view. -->
<div class="settings" class:fill={tab === "statusline"}>
  {#if error}<p class="error" role="alert">{t(error)}</p>{/if}
  {#if tab === "general"}
    <GeneralTab {onerror} />
  {:else if tab === "sources"}
    <SourcesTab {onerror} onnavigate={show} />
  {:else if tab === "statusline"}
    <StatuslineTab {onerror} onnavigate={show} />
  {:else if tab === "notifications"}
    <NotificationsTab {onerror} />
  {:else if tab === "privacy"}
    <PrivacyTab {onerror} />
  {:else}
    <AboutTab {onerror} />
  {/if}
</div>

<style>
  .settings {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  .settings.fill {
    flex: 1;
    min-height: 0;
  }
  .error {
    padding: var(--space-2) var(--space-3);
    border-left: 2px solid var(--signal-crit);
    background: var(--surface-1);
    border-radius: var(--radius-control);
  }
</style>
