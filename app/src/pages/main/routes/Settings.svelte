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
let root: HTMLElement;
/** Ends the current `reveal`. */
let release: (() => void) | null = null;

/** How long a revealed element is kept in place while its section's data arrives. */
const HOLD_MS = 2000;

/**
 * Scrolls to the element with id `anchor` and focuses it. A section fills in as its data
 * arrives, which moves the element (or creates it), so it is brought back on every change of
 * the page's size until the user scrolls, clicks or types, or `HOLD_MS` pass.
 */
function reveal(anchor: string) {
  release?.();
  let focused = false;
  const apply = () => {
    const target = document.getElementById(anchor);
    if (!target) return;
    target.scrollIntoView({ block: "start" });
    if (!focused) target.focus({ preventScroll: true });
    focused = true;
  };
  const observer = new ResizeObserver(apply);
  const events = ["wheel", "pointerdown", "keydown"] as const;
  const stop = () => {
    observer.disconnect();
    clearTimeout(timer);
    for (const type of events) removeEventListener(type, stop);
    release = null;
  };
  const timer = setTimeout(stop, HOLD_MS);
  for (const type of events) addEventListener(type, stop, { passive: true });
  release = stop;
  apply();
  observer.observe(root);
}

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
  reveal(anchor);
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

onMount(() => {
  const stop = startSettings();
  return () => {
    stop();
    release?.();
  };
});
</script>

<!-- The statusline editor scrolls its own columns and keeps the preview in view. -->
<div class="settings" class:fill={tab === "statusline"} bind:this={root}>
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
