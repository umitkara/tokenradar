<!--
  The projects list (Step 16b): every project with usage in the range, as a flat list (keyset
  pages) or grouped by folder (the backend's tree with totals per folder). Filters live in the
  URL fragment (`filter.ts`), as on the sessions list.

  - Temporary folders are hidden by default; the backend applies the patterns from the settings
    and says how many projects it hid, and a link shows them.
  - Tree: a folder row opens and closes with a click, Enter, → and ←; a project row opens its
    detail. ← on a project moves to its folder. Closed folders are kept by the backend
    (Step 18e), and "Open all" / "Close all" set every folder at once.
  - Refreshes while visible on new usage, at most every 10 s.
  - Step 18h (ADR-078): a summary line and the hidden-folder count from their own query (the
    same on every page and in the tree), sortable column headers (`dir=asc`; compact keeps the
    drop-down), export, a dot on projects with a running session, an end-of-list note. A
    project opens with the list's range.
  - Step 18k (ADR-081): project rows have a menu (right click, `⋯`, Shift+F10), in the flat
    list and the tree; a folder without a project has none. Loaded on first use.
-->
<script lang="ts">
import { onMount, untrack } from "svelte";
import EmptyState from "../../../lib/components/EmptyState.svelte";
import type { Anchor } from "../../../lib/components/menu";
import Select from "../../../lib/components/Select.svelte";
import Skeleton from "../../../lib/components/Skeleton.svelte";
import Sparkline from "../../../lib/components/Sparkline.svelte";
import Toggle from "../../../lib/components/Toggle.svelte";
import VirtualList from "../../../lib/components/VirtualList.svelte";
import { locale, percentText, t } from "../../../lib/i18n/i18n.svelte";
import {
  type CoreEvent,
  commands,
  type ProjectNode,
  type ProjectRow,
  type ProjectSort,
  type ProjectTotals,
} from "../../../lib/ipc/bindings";
import { inTauri } from "../../../lib/ipc/runtime";
import { clock } from "../../../lib/time/clock.svelte";
import { COMPACT_LIST_WIDTH } from "../../../lib/virtual";
import { usd } from "../../panel/detail";
import type { ProjectTarget } from "../actions";
import ExportButton from "../ExportButton.svelte";
import ListSummary from "../ListSummary.svelte";
import LoadError from "../LoadError.svelte";
import { createLive } from "../live.svelte";
import { reportPage } from "../nav.svelte";
import { countOf } from "../overview/view";
import RangePicker from "../RangePicker.svelte";
import type RowActionsComponent from "../RowActions.svelte";
import { hrefFor } from "../router";
import SortHeader from "../SortHeader.svelte";
import { nextSort, type RangeQuery } from "../sessions/filter";
import { middleEllipsis } from "../sessions/view";
import {
  DEFAULT_PROJECT_QUERY,
  detailQuery,
  PROJECT_SORTS,
  type ProjectQuery,
  parseProjectQuery,
  projectListMemory,
  toProjectFilter,
  toProjectOrder,
  toProjectQuery,
} from "./filter";
import { parentIndex, visibleNodes } from "./view";

interface Props {
  query: string;
  /** Synthetic data for the gallery; skips the backend. */
  preset?: { rows: ProjectRow[]; nodes: ProjectNode[]; totals: ProjectTotals | null } | null;
}

let { query, preset = null }: Props = $props();

const PAGE = 100;
const RELEVANT = new Set<CoreEvent["type"]>(["usage_appended", "live_sessions_changed"]);
// Compact: the path (a folder's project count) moves under the name. The first column is the
// running dot (Step 18h).
const WIDE = "10px minmax(0, 2fr) minmax(0, 2.2fr) 4.5em 7em 6em 7em 64px";
const COMPACT = "10px minmax(0, 1fr) 3.5em 7em 6em 7em 64px";

let pageWidth = $state(0);
const compact = $derived(pageWidth > 0 && pageWidth < COMPACT_LIST_WIDTH);
const columns = $derived(compact ? COMPACT : WIDE);
// The stacked path under a name is cut to what its column holds (Step 18j), not to a fixed
// count: the name column's width, in the mono face's 12 px advance.
const MONO_ADVANCE = 7.3;
let nameWidth = $state(0);
const pathChars = $derived(Math.max(16, Math.floor(nameWidth / MONO_ADVANCE)));
let current = $state<ProjectQuery>(untrack(() => parseProjectQuery(query)));
// Below this the filters do not fit one row (Step 18j); the tree adds its two fold buttons.
const split = $derived(pageWidth > 0 && pageWidth < (current.view === "tree" ? 1140 : 950));
let searchText = $state(untrack(() => current.q));
let rows = $state<ProjectRow[]>(untrack(() => preset?.rows) ?? []);
let nodes = $state<ProjectNode[]>(untrack(() => preset?.nodes) ?? []);
let totals = $state<ProjectTotals | null>(untrack(() => preset?.totals) ?? null);
let cursor = $state<string | null>(null);
let collapsed = $state(new Set<string>());
let loaded = $state(untrack(() => preset) != null || !inTauri());
let loading = $state(false);
let failed = $state(false);
let moreFailed = $state(false);
let search: HTMLInputElement;
let list: ReturnType<typeof VirtualList<ProjectRow>> | undefined = $state();
let treeList: ReturnType<typeof VirtualList<ProjectNode>> | undefined = $state();
let generation = 0;
let totalsGeneration = 0;
// The next load starts over (new filters) instead of refreshing the rows already loaded.
let restart = true;
let debounce: ReturnType<typeof setTimeout> | null = null;

const visible = $derived(visibleNodes(nodes, collapsed));

// The saved closed folders, read once; the first tree waits for them, so it does not open fully
// and then fold.
const savedCollapsed: Promise<void> =
  inTauri() && !untrack(() => preset)
    ? commands.getTreeCollapsed().then(
        (paths) => {
          collapsed = new Set(paths);
        },
        () => {},
      )
    : Promise.resolve();

$effect(() => {
  const next = parseProjectQuery(query);
  projectListMemory.query = query;
  current = next;
  untrack(() => {
    if (next.q !== searchText.trim()) searchText = next.q;
  });
});

$effect(() => {
  const q = current;
  if (preset) return;
  // Untracked: a list appearing is not a new set of filters (it may be restoring its position).
  untrack(() => {
    list?.reset();
    treeList?.reset();
  });
  void q;
  restart = true;
  untrack(() => void live.run());
});

const live = createLive({
  relevant: RELEVANT,
  header: true,
  load: async () => {
    const fresh = restart;
    const keep = restart ? 0 : rows.length;
    restart = false;
    const q = current;
    if (fresh) totals = null;
    const got = await loadFirst(q, keep);
    // After the rows, so the first paint does not wait for it (Step 18h).
    if (got != null) void loadTotals(q);
    return got;
  },
});

async function loadTotals(q: ProjectQuery) {
  const mine = ++totalsGeneration;
  const result = await commands.projectTotals(toProjectFilter(q, new Date()));
  if (mine !== totalsGeneration) return;
  totals = result.status === "ok" ? result.data : null;
}

/** Returns the `generated_at` of what it got, `null` when it failed. */
async function loadFirst(q: ProjectQuery, keep = 0): Promise<number | null | undefined> {
  const mine = ++generation;
  loading = true;
  const filter = toProjectFilter(q, new Date());
  if (q.view === "tree") {
    const [result] = await Promise.all([
      commands.projectTree(filter, toProjectOrder(q)),
      savedCollapsed,
    ]);
    if (mine !== generation) return undefined;
    finish(result.status === "ok");
    if (result.status !== "ok") return null;
    nodes = result.data.nodes;
    return result.data.generated_at;
  }
  const limit = Math.min(200, Math.max(PAGE, keep));
  const result = await commands.listProjects(filter, toProjectOrder(q), null, limit);
  if (mine !== generation) return undefined;
  finish(result.status === "ok");
  if (result.status !== "ok") return null;
  rows = result.data.items;
  cursor = result.data.next;
  moreFailed = false;
  return result.data.generated_at;
}

function finish(ok: boolean) {
  loading = false;
  loaded = true;
  if (ok) failed = false;
  else if (rows.length === 0 && nodes.length === 0) failed = true;
}

async function loadMore() {
  if (!cursor || loading || current.view !== "list") return;
  const mine = generation;
  loading = true;
  const result = await commands.listProjects(
    toProjectFilter(current, new Date()),
    toProjectOrder(current),
    cursor,
    PAGE,
  );
  if (mine !== generation) return;
  loading = false;
  moreFailed = result.status !== "ok";
  if (result.status === "ok") {
    const ids = new Set(rows.map((r) => r.id));
    rows = [...rows, ...result.data.items.filter((r) => !ids.has(r.id))];
    cursor = result.data.next;
  }
}

function apply(change: Partial<ProjectQuery>) {
  location.hash = hrefFor("projects", null, toProjectQuery({ ...current, ...change }));
}

function onsearch() {
  if (debounce) clearTimeout(debounce);
  debounce = setTimeout(() => {
    debounce = null;
    if (searchText.trim() === current.q.trim()) return;
    const next = { ...current, q: searchText };
    const text = toProjectQuery(next);
    history.replaceState(history.state, "", hrefFor("projects", null, text));
    projectListMemory.query = text;
    current = next;
    reportPage();
  }, 200);
}

function onkeydown(e: KeyboardEvent) {
  if ((e.ctrlKey || e.metaKey) && !e.altKey && e.key.toLowerCase() === "f") {
    e.preventDefault();
    search.focus();
    search.select();
  }
}

/** A project's page, with the list's range (Step 18h). */
function projectHref(id: number): string {
  return hrefFor("projects", String(id), detailQuery(current));
}

function open(id: number) {
  location.hash = projectHref(id);
}

// The row menu, loaded on first use (Step 18k).
let RowActions = $state<typeof RowActionsComponent | null>(null);
let menu = $state<{ target: ProjectTarget; anchor: Anchor; nonce: number } | null>(null);
let menuNonce = 0;

async function openMenu(p: ProjectRow, anchor: Anchor) {
  RowActions ??= (await import("../RowActions.svelte")).default;
  menu = {
    target: { kind: "project", id: p.id, name: p.name, path: p.path, href: projectHref(p.id) },
    anchor,
    nonce: ++menuNonce,
  };
}

function closeMenu(refocus: boolean) {
  menu = null;
  if (refocus) (current.view === "tree" ? treeList : list)?.focus();
}

function sortBy(by: ProjectSort) {
  apply(nextSort(current, by));
}

function toggle(node: ProjectNode, open?: boolean) {
  const next = new Set(collapsed);
  const close = open === undefined ? !next.has(node.path) : !open;
  if (close) next.add(node.path);
  else next.delete(node.path);
  setCollapsed(next);
}

/** Closed folders are kept by the backend, so the tree reopens as it was left (Step 18e). */
function setCollapsed(next: Set<string>) {
  collapsed = next;
  if (inTauri() && !preset) void commands.setTreeCollapsed([...next]);
}

/** "Open all" forgets every closed folder; "Close all" closes every folder in the tree. */
function setAll(open: boolean) {
  setCollapsed(open ? new Set() : new Set(nodes.filter((n) => n.children > 0).map((n) => n.path)));
}

function activateNode(node: ProjectNode) {
  if (node.children > 0 && !node.project) toggle(node);
  else if (node.project) open(node.project.id);
}

function treeKey(key: string, node: ProjectNode, index: number): boolean {
  if (key === "ArrowRight" && node.children > 0) {
    // Closed: open it. Open: step down to its first child (the next row).
    if (collapsed.has(node.path)) toggle(node, true);
    else treeList?.select(index + 1);
    return true;
  }
  if (key === "ArrowLeft") {
    if (node.children > 0 && !collapsed.has(node.path)) {
      toggle(node, false);
      return true;
    }
    const parent = parentIndex(visible, index);
    if (parent != null) {
      treeList?.select(parent);
      return true;
    }
  }
  return false;
}

function money(micro: number): string {
  return t("sessions-usd", { usd: usd(micro) });
}

function ago(ms: number | null): string {
  if (ms == null) return t("value-none");
  const d = clock.now - ms;
  return d < 60_000 ? t("sessions-just-now") : t("sessions-ago", { ms: d });
}

/** The share per weekly window, averaged over the range (`≈%4,5/hafta`). */
function weekly(pct: number | null): string {
  if (pct == null) return t("value-none");
  return t("projects-per-week", { value: percentText(pct, true) });
}

function tokenTotal(s: ProjectTotals["tokens"]): number {
  return s.input + s.output + s.cache_read + s.cache_write;
}

function trendLabel(values: readonly number[]): string {
  return t("projects-trend-tip", { usd: usd(values.reduce((a, b) => a + b, 0)) });
}

const filtered = $derived(
  toProjectQuery({
    ...current,
    sort: DEFAULT_PROJECT_QUERY.sort,
    dir: DEFAULT_PROJECT_QUERY.dir,
    view: "list",
  }) !== "",
);
const empty = $derived(current.view === "tree" ? nodes.length === 0 : rows.length === 0);
const sortOptions = $derived(
  PROJECT_SORTS.map((value) => ({ value, label: t(`projects-sort-${value.replace("_", "-")}`) })),
);
const hidden = $derived(totals?.hidden ?? null);
const summary = $derived(
  totals == null
    ? null
    : [
        t("projects-count", { n: totals.projects }),
        t("sessions-count", { n: totals.sessions }),
        money(totals.cost),
        t("main-tokens", { count: t("overview-count", countOf(tokenTotal(totals.tokens))) }),
      ],
);

onMount(() => {
  if (preset) return;
  const stop = live.start();
  return () => {
    stop();
    if (debounce) clearTimeout(debounce);
  };
});
</script>

<svelte:window {onkeydown} />

{#snippet header()}
  <span role="columnheader"><span class="visually-hidden">{t("sessions-running")}</span></span>
  <span role="columnheader" bind:clientWidth={nameWidth}>{t("projects-col-name")}</span>
  {#if !compact}<span role="columnheader">{t("projects-col-path")}</span>{/if}
  <SortHeader
    num
    label={t("projects-col-sessions")}
    active={current.sort === "sessions"}
    dir={current.dir}
    onsort={() => sortBy("sessions")}
  />
  <SortHeader
    label={t("projects-col-last")}
    active={current.sort === "last_active"}
    dir={current.dir}
    onsort={() => sortBy("last_active")}
  />
  <SortHeader
    num
    label={t("main-cost")}
    title={t("main-cost-tip")}
    active={current.sort === "cost"}
    dir={current.dir}
    onsort={() => sortBy("cost")}
  />
  <SortHeader
    num
    label={t("projects-col-weekly")}
    title={t("projects-weekly-tip")}
    active={current.sort === "impact"}
    dir={current.dir}
    onsort={() => sortBy("impact")}
  />
  <span role="columnheader">{t("projects-col-trend")}</span>
{/snippet}

{#snippet dot(live: boolean)}
  <span role="gridcell">
    {#if live}<span class="dot" title={t("sessions-running")}></span>
      <span class="visually-hidden">{t("sessions-running")}</span>{/if}
  </span>
{/snippet}

{#snippet numbers(sessions: number, last: number | null, cost: number, pct: number | null, trend: readonly number[])}
  <span role="gridcell" class="num readout">{sessions}</span>
  <span
    role="gridcell"
    class="muted"
    title={last != null ? new Date(last).toLocaleString(locale()) : undefined}
  >
    {ago(last)}
  </span>
  <span role="gridcell" class="num readout">{money(cost)}</span>
  <span role="gridcell" class="num readout dim" title={t("projects-weekly-tip")}>{weekly(pct)}</span>
  <span role="gridcell" title={trendLabel(trend)}><Sparkline values={trend} /></span>
{/snippet}

<div class="page" bind:clientWidth={pageWidth}>
  <search class="filters" class:split class:tight={compact} aria-label={t("sessions-filters")}>
    <div class="lead">
    <input
      bind:this={search}
      bind:value={searchText}
      oninput={onsearch}
      type="search"
      class="search"
      aria-label={t("projects-search")}
      aria-keyshortcuts="Control+F"
      placeholder={t("projects-search-placeholder")}
    />
    <RangePicker
      value={current}
      fallback={DEFAULT_PROJECT_QUERY.range}
      onchange={(range: RangeQuery) => apply(range)}
    />
    </div>
    <div class="rest">
    <Toggle
      checked={current.view === "tree"}
      label={t("projects-group")}
      onchange={(on) => apply({ view: on ? "tree" : "list" })}
    />
    <Toggle
      checked={!current.showTemp}
      label={t("projects-hide-temp")}
      onchange={(hide) => apply({ showTemp: !hide })}
    />
    {#if compact}
      <Select
        value={current.sort}
        options={sortOptions}
        label={t("sessions-sort")}
        onchange={(sort: ProjectSort) => apply({ sort, dir: "desc" })}
      />
    {/if}
    {#if current.view === "tree" && nodes.some((n) => n.children > 0)}
      <span class="fold">
        <button type="button" class="link" onclick={() => setAll(true)}>{t("projects-open-all")}</button>
        <button type="button" class="link" onclick={() => setAll(false)}>{t("projects-close-all")}</button>
      </span>
    {/if}
    </div>
    <ExportButton
      kind="projects"
      request={() => ({ kind: "projects", filter: toProjectFilter(current, new Date()) })}
    />
  </search>

  {#snippet hiddenPart()}
    {t("projects-hidden-part", { n: hidden ?? 0 })}
    <a class="show" href={hrefFor("projects", null, toProjectQuery({ ...current, showTemp: true }))}>{t("projects-show-temp")}</a>
  {/snippet}

  <!-- The hidden count rides in the summary line, which keeps its height while it loads: as a
       line of its own it arrived after the rows and pushed them down (Step 18h audit). -->
  {#if loaded && !failed && (!empty || loading)}
    <ListSummary
      parts={summary}
      title={t("main-summary-tip")}
      extra={hidden != null && hidden > 0 ? hiddenPart : undefined}
    />
  {:else if hidden != null && hidden > 0}
    <!-- Nothing listed: no rows to move, so the full sentence says why. -->
    <p class="note">
      {t("projects-hidden", { n: hidden })}
      <a href={hrefFor("projects", null, toProjectQuery({ ...current, showTemp: true }))}>{t("projects-show-temp")}</a>
    </p>
  {/if}

  {#if !loaded}
    <Skeleton width="100%" height="320px" />
  {:else if failed}
    <LoadError
      onretry={() => {
        restart = true;
        void live.run();
      }}
    />
  {:else if empty && !loading}
    {#if filtered}
      <EmptyState title={t("projects-empty-filtered")} body={t("projects-empty-filtered-body")}>
        {#snippet action()}
          <a class="clear" href={hrefFor("projects")}>{t("sessions-clear")}</a>
        {/snippet}
      </EmptyState>
    {:else}
      <EmptyState title={t("projects-empty")} body={t("projects-empty-body")} />
    {/if}
  {:else if current.view === "tree"}
    <VirtualList
      bind:this={treeList}
      items={visible}
      memoryKey={hrefFor("projects", null, toProjectQuery(current))}
      key={(n) => n.path}
      label={t("projects-tree")}
      {columns}
      {header}
      onactivate={activateNode}
      onkey={treeKey}
      onmenu={(n, _i, anchor) => {
        if (n.project) void openMenu(n.project, anchor);
      }}
      hasMenu={(n) => n.project != null}
      menuLabel={t("action-menu")}
    >
      {#snippet row(n: ProjectNode)}
        {@const folder = n.children > 0}
        {@const open = folder && !collapsed.has(n.path)}
        {@const count = folder ? t("projects-count", { n: n.projects }) : ""}
        {@render dot(n.project?.live ?? false)}
        <span role="gridcell" class="name" style:padding-inline-start="{n.depth * (compact ? 10 : 16)}px">
          <!-- The keyboard opens and closes folders with → and ← on the grid. -->
          <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
          <span
            class="twisty"
            aria-hidden="true"
            onclick={(e) => {
              if (!folder) return;
              e.stopPropagation();
              toggle(n);
            }}
          >{folder ? (open ? "▾" : "▸") : ""}</span>
          {#if folder}
            <span class="visually-hidden">{t(open ? "projects-expanded" : "projects-collapsed")}</span>
          {/if}
          <!-- Narrow: the folder's project count sits under its name, so the name keeps the row. -->
          <span class="stack">
            {#if n.project}
              <a class="title" href={projectHref(n.project.id)} title={n.path} tabindex="-1">
                {n.label}
              </a>
            {:else}
              <span class="title folder" title={n.path}>{n.label}</span>
            {/if}
            {#if compact && folder}<span class="muted tally">{count}</span>{/if}
          </span>
        </span>
        {#if !compact}<span role="gridcell" class="muted path count">{count}</span>{/if}
        {@render numbers(n.sessions, n.last_active, n.cost, n.weekly_percent, n.trend)}
      {/snippet}
    </VirtualList>
  {:else}
    <VirtualList
      bind:this={list}
      items={rows}
      memoryKey={hrefFor("projects", null, toProjectQuery(current))}
      key={(r) => r.id}
      label={t("projects-list")}
      {columns}
      {header}
      hasMore={cursor != null && !moreFailed}
      {loading}
      onmore={loadMore}
      onactivate={(r) => open(r.id)}
      onmenu={(r, _i, anchor) => void openMenu(r, anchor)}
      menuLabel={t("action-menu")}
    >
      {#snippet footer()}
        {#if moreFailed}
          <LoadError
            inline
            text={t("main-more-failed")}
            onretry={() => {
              moreFailed = false;
              void loadMore();
            }}
          />
        {:else if cursor == null}
          <p class="end">{t("main-list-end")}</p>
        {/if}
      {/snippet}
      {#snippet row(r: ProjectRow)}
        {@render dot(r.live)}
        <span role="gridcell" class="name" class:stacked={compact}>
          <span class="title" title={r.name}>{middleEllipsis(r.name, 48)}</span>
          {#if compact}<span class="muted path" title={r.path}>{middleEllipsis(r.path, pathChars)}</span>{/if}
        </span>
        {#if !compact}
          <span role="gridcell" class="muted path" title={r.path}>{middleEllipsis(r.path, 60)}</span>
        {/if}
        {@render numbers(r.sessions, r.last_active, r.cost, r.weekly_percent, r.trend)}
      {/snippet}
    </VirtualList>
  {/if}
  {#if loading && loaded}
    <p class="visually-hidden" role="status">{t("projects-loading")}</p>
  {/if}
  {#if RowActions}<RowActions request={menu} onclose={closeMenu} />{/if}
</div>

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    flex: 1 1 0;
    min-height: 0;
  }
  .filters {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-3);
  }
  /* Step 18j: when one row cannot hold every filter, two deliberate rows instead of a ragged
     wrap: the search (as wide as the row allows), the range and the export button first, the
     narrowing filters below. */
  .lead,
  .rest {
    display: contents;
  }
  /* On one row the tree's links come after the export button, as before Step 18j: they arrive
     with the tree and would push the button otherwise. */
  .filters:not(.split) .fold {
    order: 1;
  }
  .filters.split {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: start;
  }
  .split .lead,
  .split .rest {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-3);
  }
  .split .rest {
    grid-column: 1 / -1;
    grid-row: 2;
  }
  .split .search {
    max-width: none;
  }
  /* Compact: narrower drop-downs, so the second row stays one row at 900 px. */
  .split.tight .rest :global(select) {
    width: 140px;
    min-width: 0;
  }
  .split.tight .rest :global(.picker) {
    width: 150px;
  }
  .search {
    flex: 1 1 220px;
    max-width: 320px;
    min-height: 32px;
    padding: 0 var(--space-3);
    border-radius: var(--radius-control);
    border: 1px solid var(--stroke);
    background: var(--surface-1);
    color: var(--text-1);
    font: var(--type-body);
  }
  .search::placeholder {
    color: var(--text-3);
  }
  .fold {
    display: inline-flex;
    gap: var(--space-1);
  }
  .link {
    min-height: 32px;
    padding: 0 var(--space-2);
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--text-2);
    font: var(--type-body);
    cursor: pointer;
  }
  .link:hover {
    background: var(--surface-1);
    color: var(--text-1);
  }
  .link:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 1px;
  }
  .note {
    margin: 0;
    font: var(--type-caption);
    color: var(--text-2);
  }
  .note a,
  .clear {
    color: var(--text-1);
  }
  /* The summary line's link (the snippet renders in this component's scope). */
  .show {
    color: var(--text-1);
  }
  .num {
    text-align: end;
    white-space: nowrap;
  }
  .muted {
    color: var(--text-2);
    font: var(--type-caption);
  }
  .dim {
    color: var(--text-2);
  }
  .name {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    min-width: 0;
    font: var(--type-body);
    color: var(--text-1);
  }
  .name.stacked {
    flex-direction: column;
    align-items: stretch;
    gap: 0;
  }
  .stack {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .twisty {
    flex: none;
    width: 1em;
    color: var(--text-2);
  }
  .title {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: inherit;
    text-decoration: none;
  }
  a.title:hover {
    text-decoration: underline;
  }
  .folder {
    color: var(--text-2);
  }
  .path {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-family: var(--font-mono);
  }
  /* A folder's project count sits in the path column but is not a path. */
  .path.count {
    font-family: inherit;
  }
  .readout {
    font-size: 12px;
  }
  .dot {
    display: block;
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--signal-ok);
  }
  .end {
    margin: 0;
    padding: var(--space-2) 0;
    text-align: center;
    font: var(--type-caption);
    color: var(--text-3);
  }
</style>
