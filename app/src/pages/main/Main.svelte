<!--
  The main window's shell (Step 15): the navigation on the left, the page title and the active
  page. Pages load on demand (dynamic `import()`), so the first paint carries only the shell and
  the opening page.

  - Routing is the URL fragment (`router.ts`): links are plain `#route` anchors, back and forward
    work, and a CLI or panel link arrives as `main-route-requested`.
  - `Ctrl+1..5` switch pages, `Ctrl+,` opens the settings.
  - The settings are a page (`#settings/<section>`, Step 18c). On it the navigation lists the
    settings sections under a "Back" link that returns to the page the user came from.
  - The title bar follows `document.title` (`main_window.rs`). After a page change the focus moves
    to the page heading, so a screen reader announces the new page.
  - The window is shown once the first page has painted (`main_ready`).
-->
<script lang="ts">
import { type Component, onMount, tick } from "svelte";
import { extendI18n, t } from "../../lib/i18n/i18n.svelte";
import { commands, events, type SettingsSection } from "../../lib/ipc/bindings";
import { inTauri } from "../../lib/ipc/runtime";
import { TABS, tabKey, tabOf } from "../settings/tabs";
import Freshness from "./Freshness.svelte";
import LoadError from "./LoadError.svelte";
import { fresh, refreshPage } from "./live.svelte";
import NavIcon from "./NavIcon.svelte";
import { nav, nextOrigin, readOrigin, reportPage } from "./nav.svelte";
import {
  DEFAULT_ROUTE,
  hrefFor,
  navKey,
  parseHash,
  ROUTES,
  type Route,
  SETTINGS_ROUTE,
  shortcutFor,
} from "./router";

/** `param`: `#sessions/42` → `"42"`; `query`: the text after `?` (a list's filters). */
type Page = Component<{ param: string | null; query: string }>;

const PAGES: Record<Route, () => Promise<{ default: Page }>> = {
  overview: () => import("./routes/Overview.svelte"),
  windows: () => import("./routes/Windows.svelte"),
  sessions: () => import("./routes/Sessions.svelte"),
  projects: () => import("./routes/Projects.svelte"),
  patterns: () => import("./routes/Patterns.svelte"),
  // The settings bring their own messages, so neither is in the window's first paint.
  settings: async () => {
    const [module, { settingsCatalog }] = await Promise.all([
      import("./routes/Settings.svelte"),
      import("../settings/catalog"),
    ]);
    extendI18n(settingsCatalog);
    return module;
  },
};

let where = $state(parseHash(location.hash));
let page = $state<{ route: Route; component: Page } | null>(null);
// What the shown page was given. While the next page's module loads, the old page keeps its own
// parameter instead of reading the new address.
let shown = $state(parseHash(location.hash));
// Where "Back" leads from the settings: the page the user came from.
let back = $state(hrefFor(DEFAULT_ROUTE));
let failed = $state(false);
// Bumped by "Retry" after a page module failed to load.
let attempt = $state(0);
let heading: HTMLHeadingElement;
let content: HTMLElement;
let revealed = false;

// A reload keeps the entry's origin; a new window has none.
nav.from = readOrigin(history.state) ?? null;
reportPage();

// The navigation and the heading follow the page on screen, not the one still loading.
const inSettings = $derived(page?.route === SETTINGS_ROUTE);
const tab = $derived(tabOf(shown.param));
const pageName = $derived(t(navKey(where.route)));
const title = $derived(inSettings ? t(tabKey(tab)) : t(navKey(page?.route ?? where.route)));
const fill = $derived(inSettings && tab === "statusline");

$effect(() => {
  document.title = t("main-title", { page: pageName });
});

// Load the page module, then paint; the first paint shows the window, later ones move focus.
$effect(() => {
  const route = where.route;
  void attempt;
  let current = true;
  failed = false;
  PAGES[route]()
    .then(async (module) => {
      if (!current) return;
      page = { route, component: module.default };
      shown = where;
      await tick();
      requestAnimationFrame(() => {
        if (!current) return;
        performance.mark("route-painted");
        if (performance.getEntriesByName("route-start").length > 0) {
          performance.measure(`route:${route}`, "route-start", "route-painted");
          performance.clearMarks("route-start");
        }
        if (!revealed) {
          revealed = true;
          if (inTauri()) void commands.mainReady();
        } else if (!content.contains(document.activeElement)) {
          // A section request has already scrolled to and focused its target (Settings.svelte).
          heading.focus({ preventScroll: true });
        }
      });
    })
    .catch(() => {
      if (current) failed = true;
    });
  return () => {
    current = false;
  };
});

function go(route: Route, param: string | null = null) {
  const href = hrefFor(route, param);
  if (location.hash === href) return;
  performance.mark("route-start");
  location.hash = href;
}

function onhashchange() {
  const next = parseHash(location.hash);
  const moved = next.route !== where.route || next.param !== where.param;
  // A new page or item starts at the top; a filter change (only `query`) keeps the place. So does
  // a window's drawer, which opens and closes over the windows page.
  const drawer = next.route === "windows" && where.route === "windows";
  if (moved && !drawer) content.scrollTop = 0;
  if (next.route === SETTINGS_ROUTE && where.route !== SETTINGS_ROUTE) {
    back = hrefFor(where.route, where.param, where.query);
  }
  // Where "Back" on the new page leads, kept in its history entry (nav.svelte.ts). A filter change
  // inherits `nav.from`, a state proxy, which `replaceState` cannot clone: store a plain copy.
  const from = $state.snapshot(nextOrigin(history.state, where, next, nav.from, nav.name));
  history.replaceState({ ...(history.state ?? {}), from }, "");
  nav.from = from;
  if (moved) nav.name = null;
  where = next;
  if (next.route === page?.route) shown = next;
  reportPage();
}

function onkeydown(e: KeyboardEvent) {
  const shortcut = shortcutFor(e);
  if (!shortcut) return;
  e.preventDefault();
  if (shortcut.kind === "settings") openSettings(null);
  else go(shortcut.route);
}

/** `section`: a part of the settings to scroll to; without one, the settings as they are. */
function openSettings(section: SettingsSection | null) {
  if (section !== null) location.hash = hrefFor(SETTINGS_ROUTE, null, `section=${section}`);
  else if (where.route !== SETTINGS_ROUTE) go(SETTINGS_ROUTE);
}

onMount(() => {
  if (!inTauri()) return;
  const offRoute = events.mainRouteRequested.listen((e) => go(e.payload.route, e.payload.param));
  const offSettings = events.settingsSectionRequested.listen((e) => openSettings(e.payload));
  return () => {
    void offRoute.then((f) => f());
    void offSettings.then((f) => f());
  };
});
</script>

<svelte:window {onhashchange} {onkeydown} />

<div class="window">
  {#if inSettings}
    <nav aria-label={t("settings-tabs")}>
      <div class="group">
        <a href={back}>
          <NavIcon name="back" />
          <span>{t("main-nav-back")}</span>
        </a>
        <p class="caption">{t("main-nav-settings")}</p>
        <ul>
          {#each TABS as id (id)}
            <li>
              <a
                class="section"
                href={hrefFor(SETTINGS_ROUTE, id)}
                aria-current={tab === id ? "page" : undefined}
              >
                {t(tabKey(id))}
              </a>
            </li>
          {/each}
        </ul>
      </div>
    </nav>
  {:else}
    <nav aria-label={t("main-nav")}>
      <ul>
        {#each ROUTES as route, i (route)}
          <li>
            <a
              href={hrefFor(route)}
              aria-current={where.route === route ? "page" : undefined}
              aria-keyshortcuts="Control+{i + 1}"
              onclick={() => performance.mark("route-start")}
            >
              <NavIcon name={route} />
              <span>{t(navKey(route))}</span>
            </a>
          </li>
        {/each}
      </ul>
      <a href={hrefFor(SETTINGS_ROUTE)} aria-keyshortcuts="Control+,">
        <NavIcon name="settings" />
        <span>{t("main-nav-settings")}</span>
      </a>
    </nav>
  {/if}
  <!-- The statusline editor has its own heading row and scrolls its own columns. -->
  <main bind:this={content} class:fill>
    <div class="title" class:visually-hidden={fill}>
      <h1 bind:this={heading} tabindex="-1">{title}</h1>
      {#if !inSettings}<Freshness state={fresh} onrefresh={refreshPage} />{/if}
    </div>
    {#if failed}
      <LoadError onretry={() => attempt++} />
    {:else if page}
      {@const Page = page.component}
      {#key page.route}
        <Page param={shown.param} query={shown.query} />
      {/key}
    {:else}
      <span class="visually-hidden">{t("main-loading")}</span>
    {/if}
  </main>
</div>

<style>
  .window {
    display: grid;
    grid-template-columns: 200px 1fr;
    height: 100vh;
  }
  nav {
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    padding: var(--space-3) var(--space-2);
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .group {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  .caption {
    margin: 0;
    padding: 0 var(--space-3);
    font: var(--type-caption);
    color: var(--text-2);
  }
  a {
    position: relative;
    display: flex;
    align-items: center;
    gap: var(--space-3);
    width: 100%;
    min-height: 36px;
    padding: 0 var(--space-3);
    border-radius: var(--radius-control);
    color: var(--text-1);
    text-decoration: none;
    font: var(--type-body);
    text-align: start;
    transition: background-color var(--dur-fast) var(--ease-out);
  }
  a :global(svg) {
    color: var(--text-2);
  }
  a:hover {
    background: var(--surface-1);
  }
  /* Sections have no icon: their names line up with the page names. */
  a.section {
    padding-left: calc(var(--space-3) + 16px + var(--space-3));
  }
  a[aria-current="page"] {
    background: var(--surface-2);
    font-weight: 600;
  }
  a[aria-current="page"] :global(svg) {
    color: var(--accent);
  }
  /* The Windows 11 selection pill. */
  a[aria-current="page"]::before {
    content: "";
    position: absolute;
    left: 0;
    top: 10px;
    bottom: 10px;
    width: 3px;
    border-radius: var(--radius-pill);
    background: var(--accent);
  }
  /* The scrollbar's place is always kept, so a page does not move sideways when its
     content grows past the window; `min-width` keeps wide content from widening the column. */
  main {
    /* The containing block of screen-reader-only text far down a page: against the window it
       would make the document itself scroll (a second scrollbar). */
    position: relative;
    min-width: 0;
    overflow-y: auto;
    scrollbar-gutter: stable;
    padding: var(--space-4) var(--space-5) var(--space-5);
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }
  /* The statusline editor scrolls its own columns. The gutter stays, so its right edge lines
     up with every other page. */
  main.fill {
    overflow: hidden;
  }
  /* The title and, at the far end, when the page was last read (Step 18f). */
  .title {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-1) var(--space-3);
  }
  h1 {
    margin: 0;
    font: var(--type-heading);
    color: var(--text-1);
  }
  h1:focus {
    outline: none;
  }
  h1:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
    border-radius: var(--radius-control);
  }
  @media (forced-colors: active) {
    a[aria-current="page"]::before {
      background: Highlight;
    }
  }
</style>
