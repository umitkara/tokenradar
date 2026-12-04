<!--
  The sessions list (Step 16a): every session tree with usage in the range, newest activity
  first, 10,000 rows as smooth as 30 (`VirtualList`). Filters live in the URL fragment
  (`filter.ts`), so back and forward step through them and a link reopens the same list.

  - Step 18h (ADR-078): a summary line over every page (its own query, after the first paint),
    sortable column headers (time, duration, cost, tokens, impact; `dir=asc`), an end-of-list
    note, and a warning when a custom range's days were given the wrong way round. The time
    column is the last activity; the start is in its tooltip. Compact keeps a sort drop-down.

  - Search is debounced (200 ms) and replaces the fragment instead of pushing one entry per key.
    `Ctrl+F` focuses it.
  - Refreshes while visible on running-session changes and new usage (at most every 10 s),
    keeping the rows already loaded.
  - The project picker is a searchable combobox (`ProjectPicker`, Step 18h) over the projects
    outside temporary folders.
  - A project's detail embeds this list with `locked` (the project filter fixed, its picker
    hidden) and `base` (filters go to `#projects/<id>?…`).
  - Step 18k (ADR-081): the duration column is the active time (5-minute buckets with usage;
    first to last activity in its tooltip), the token tooltip adds the request count, and rows
    have a menu (right click, `⋯`, Shift+F10) loaded on first use.
-->
<script lang="ts">
import { onMount, untrack } from "svelte";
import EmptyState from "../../../lib/components/EmptyState.svelte";
import type { Anchor } from "../../../lib/components/menu";
import Select from "../../../lib/components/Select.svelte";
import Skeleton from "../../../lib/components/Skeleton.svelte";
import Toggle from "../../../lib/components/Toggle.svelte";
import VirtualList from "../../../lib/components/VirtualList.svelte";
import { clock as clockText, dur, weekdayName } from "../../../lib/i18n/format";
import { hour12, locale, percentText, t } from "../../../lib/i18n/i18n.svelte";
import {
  type CoreEvent,
  commands,
  type MainRoute,
  type ModelFamily,
  type ProjectChoice,
  type SessionRow,
  type SessionSort,
  type SessionTotals,
  type TokenSums,
} from "../../../lib/ipc/bindings";
import { inTauri } from "../../../lib/ipc/runtime";
import { clock } from "../../../lib/time/clock.svelte";
import { COMPACT_LIST_WIDTH } from "../../../lib/virtual";
import { usd } from "../../panel/detail";
import type { SessionTarget } from "../actions";
import ExportButton from "../ExportButton.svelte";
import FilterChip from "../FilterChip.svelte";
import ListSummary from "../ListSummary.svelte";
import LoadError from "../LoadError.svelte";
import { createLive } from "../live.svelte";
import { reportPage } from "../nav.svelte";
import { countOf } from "../overview/view";
import RangePicker from "../RangePicker.svelte";
import type RowActionsComponent from "../RowActions.svelte";
import { hrefFor } from "../router";
import SortHeader from "../SortHeader.svelte";
import Stale from "../Stale.svelte";
import { toJsDay } from "../windows/view";
import Badge from "./Badge.svelte";
import {
  DEFAULT_QUERY,
  FAMILIES,
  listMemory,
  nextSort,
  parseQuery,
  type RangeQuery,
  type SessionQuery,
  showsImpact,
  sortsFor,
  spanLabel,
  toFilter,
  toOrder,
  toQuery,
} from "./filter";
import ProjectPicker from "./ProjectPicker.svelte";
import { durationOf, familyLabel, impactOf, middleEllipsis, modelLabel, realModels } from "./view";

interface Props {
  query: string;
  /** Synthetic rows for the gallery; skips the backend. */
  preset?: SessionRow[] | null;
  /** The gallery's summary line and project choices. */
  presetTotals?: SessionTotals | null;
  presetChoices?: ProjectChoice[] | null;
  /** Only this project's sessions; the project picker is hidden. */
  locked?: number | null;
  /** The page whose fragment keeps the filters. */
  base?: { route: MainRoute; param: string | null };
  /** The page shows the range selector itself (a project's page, Step 18h). */
  hideRange?: boolean;
}

let {
  query,
  preset = null,
  presetTotals = null,
  presetChoices = null,
  locked = null,
  base = { route: "sessions", param: null },
  hideRange = false,
}: Props = $props();

const PAGE = 100;
const RELEVANT = new Set<CoreEvent["type"]>(["live_sessions_changed", "usage_appended"]);
// The name takes what the fixed columns leave. Compact: the last activity moves under the name.
// The last column is as wide as its header ("Agents", Step 18j), not just a digit.
const WIDE = "10px minmax(0, 1fr) 7em 5.5em 11.5em 5.5em 4.5em 4.5em 3.5em";
const COMPACT = "10px minmax(0, 1fr) 5.5em 6.5em 5em 4.5em 4em 3.5em";
// With a heat map slot or an activity span the impact column is gone (Steps 18i, 18l): its weekly
// share is the session's.
const WIDE_SLOT = "10px minmax(0, 1fr) 7em 5.5em 11.5em 5.5em 4.5em 3.5em";
const COMPACT_SLOT = "10px minmax(0, 1fr) 5.5em 6.5em 5em 4.5em 3.5em";

// Seeded once; the effect below follows later fragment changes.
let pageWidth = $state(0);
const compact = $derived(pageWidth > 0 && pageWidth < COMPACT_LIST_WIDTH);
// Below this the filters do not fit one row (Step 18j): the search's 220 px, the range, both
// drop-downs, the toggle and the export button; a project's embedded list has fewer.
const split = $derived(pageWidth > 0 && pageWidth < (untrack(() => locked) == null ? 1140 : 700));
let current = $state<SessionQuery>(untrack(() => parseQuery(query)));
let searchText = $state(untrack(() => current.q));
let items = $state<SessionRow[]>(untrack(() => preset) ?? []);
let cursor = $state<string | null>(null);
let loaded = $state(untrack(() => preset) != null || !inTauri());
let loading = $state(false);
let failed = $state(false);
let moreFailed = $state(false);
let totals = $state<SessionTotals | null>(untrack(() => presetTotals));
let search: HTMLInputElement;
let list: ReturnType<typeof VirtualList<SessionRow>> | undefined = $state();
let generation = 0;
let totalsGeneration = 0;
// The next load starts over (new filters) instead of refreshing the rows already loaded.
let restart = true;
let debounce: ReturnType<typeof setTimeout> | null = null;

// The fragment changed (a filter, back or forward): read it again.
$effect(() => {
  const next = parseQuery(query);
  if (locked == null) listMemory.query = query;
  current = next;
  // Only the fragment drives this effect; typing must not re-run it.
  untrack(() => {
    if (next.q !== searchText.trim()) searchText = next.q;
  });
});

// New filters: start over from the first page.
$effect(() => {
  const q = current;
  if (preset) return;
  // Untracked: the list binding itself (a list appearing) is not a new set of filters, and a
  // reset then would drop the position it is restoring.
  untrack(() => list?.reset());
  void q;
  restart = true;
  untrack(() => void live.run());
});

// A list inside a project's page leaves the title row to that page.
const live = createLive({
  relevant: RELEVANT,
  header: untrack(() => locked == null),
  load: async () => {
    const fresh = restart;
    const keep = restart ? 0 : items.length;
    restart = false;
    const q = current;
    if (fresh) totals = null;
    const got = await loadFirst(q, keep);
    // After the rows, so the first paint does not wait for it (Step 18h).
    if (got != null) void loadTotals(q);
    return got;
  },
});

async function loadTotals(q: SessionQuery) {
  const mine = ++totalsGeneration;
  const result = await commands.sessionTotals(toFilter(q, new Date(), locked));
  if (mine !== totalsGeneration) return;
  // A failed summary leaves the line empty; the list itself is what matters.
  totals = result.status === "ok" ? result.data : null;
}

/** Returns the `generated_at` of what it got, `null` when it failed. */
async function loadFirst(q: SessionQuery, keep = 0): Promise<number | null | undefined> {
  const mine = ++generation;
  loading = true;
  const limit = Math.min(200, Math.max(PAGE, keep));
  const result = await commands.listSessions(
    toFilter(q, new Date(), locked),
    toOrder(q),
    null,
    limit,
  );
  if (mine !== generation) return undefined;
  loading = false;
  loaded = true;
  if (result.status === "error") {
    if (items.length === 0) failed = true;
    return null;
  }
  failed = false;
  const head = result.data.items;
  if (keep > head.length && result.data.next) {
    // A refresh beyond one page: keep the older rows that the new head does not repeat.
    const ids = new Set(head.map((r) => r.id));
    items = [...head, ...items.slice(head.length).filter((r) => !ids.has(r.id))];
    return result.data.generated_at;
  }
  items = head;
  cursor = result.data.next;
  moreFailed = false;
  return result.data.generated_at;
}

async function loadMore() {
  if (!cursor || loading) return;
  const mine = generation;
  loading = true;
  const result = await commands.listSessions(
    toFilter(current, new Date(), locked),
    toOrder(current),
    cursor,
    PAGE,
  );
  if (mine !== generation) return;
  loading = false;
  moreFailed = result.status !== "ok";
  if (result.status === "ok") {
    const ids = new Set(items.map((r) => r.id));
    items = [...items, ...result.data.items.filter((r) => !ids.has(r.id))];
    cursor = result.data.next;
  }
}

/** A filter change: a new history entry (back returns to the previous filters). */
function apply(change: Partial<SessionQuery>) {
  const next = { ...current, ...change };
  location.hash = hrefFor(base.route, base.param, toQuery(next));
}

function onsearch() {
  if (debounce) clearTimeout(debounce);
  debounce = setTimeout(() => {
    debounce = null;
    if (searchText.trim() === current.q.trim()) return;
    const next = { ...current, q: searchText };
    const text = toQuery(next);
    // One entry per search, not per key: replace the fragment and read it ourselves.
    history.replaceState(history.state, "", hrefFor(base.route, base.param, text));
    if (locked == null) listMemory.query = text;
    current = next;
    reportPage();
  }, 200);
}

function sortBy(by: SessionSort) {
  apply(nextSort({ sort: shownSort, dir: current.dir }, by));
}

function onkeydown(e: KeyboardEvent) {
  if ((e.ctrlKey || e.metaKey) && !e.altKey && e.key.toLowerCase() === "f") {
    e.preventDefault();
    search.focus();
    search.select();
  }
}

function open(row: SessionRow) {
  location.hash = hrefFor("sessions", String(row.id));
}

// The row menu, loaded on first use (Step 18k).
let RowActions = $state<typeof RowActionsComponent | null>(null);
let menu = $state<{ target: SessionTarget; anchor: Anchor; nonce: number } | null>(null);
let menuNonce = 0;

async function openMenu(r: SessionRow, _index: number, anchor: Anchor) {
  RowActions ??= (await import("../RowActions.svelte")).default;
  menu = {
    target: {
      kind: "session",
      id: r.id,
      uuid: r.uuid,
      name: r.name.text,
      running: r.live,
      deleted: r.transcript_deleted,
      project: r.project?.id ?? null,
      inProject: locked != null,
    },
    anchor,
    nonce: ++menuNonce,
  };
}

function closeMenu(refocus: boolean) {
  menu = null;
  if (refocus) list?.focus();
}

function money(micro: number): string {
  return t("sessions-usd", { usd: usd(micro) });
}

function tokenTotal(s: TokenSums): number {
  return s.input + s.output + s.cache_read + s.cache_write;
}

function tokensOf(row: SessionRow): string {
  return t("overview-count", countOf(tokenTotal(row.tokens)));
}

/** The token cell's tooltip: the four kinds (ADR-078) and the request count (Step 18k). */
function tokenTip(s: TokenSums, requests: number): string {
  const c = (n: number) => t("overview-count", countOf(n));
  return [
    `${t("overview-token-input")} ${c(s.input)}`,
    `${t("overview-token-output")} ${c(s.output)}`,
    `${t("overview-token-cache-read")} ${c(s.cache_read)}`,
    `${t("overview-token-cache-write")} ${c(s.cache_write)}`,
    t("sessions-requests", { n: requests }),
  ].join(" · ");
}

/** The active time cell's tooltip: first to last activity, which it is not (ADR-081). */
function activeTip(r: SessionRow): string {
  const span = durationOf(r);
  return t("sessions-active-row-tip", {
    span: span != null ? dur(locale(), span) : t("value-none"),
  });
}

function at(ms: number | null): string | undefined {
  return ms != null ? new Date(ms).toLocaleString(locale()) : undefined;
}

function ago(ms: number | null): string {
  if (ms == null) return t("value-none");
  const d = clock.now - ms;
  return d < 60_000 ? t("sessions-just-now") : t("sessions-ago", { ms: d });
}

// A locked list ignores the project in its fragment.
const filtered = $derived(
  toQuery({
    ...current,
    sort: DEFAULT_QUERY.sort,
    dir: DEFAULT_QUERY.dir,
    project: locked == null ? current.project : null,
  }) !== "",
);

const familyOptions = $derived([
  { value: "", label: t("sessions-model-all") },
  ...FAMILIES.map((f) => ({ value: f, label: familyLabel(f) })),
]);
const sortOptions = $derived(
  sortsFor(current).map((value) => ({
    value,
    label: t(`sessions-sort-${value.replace("_", "-")}`),
  })),
);
// A hidden impact sort shows as cost, the order the backend was asked for.
const shownSort = $derived(toOrder(current).by);
const slotLabel = $derived(
  current.slot
    ? t(current.slot.weekday != null ? "sessions-slot" : "sessions-slot-daily", {
        day:
          current.slot.weekday != null ? weekdayName(locale(), toJsDay(current.slot.weekday)) : "",
        from: clockText(locale(), current.slot.hour, 0, hour12()),
        to: clockText(locale(), (current.slot.hour + 1) % 24, 0, hour12()),
      })
    : "",
);
const summary = $derived(
  totals == null
    ? null
    : [
        t("sessions-count", { n: totals.sessions }),
        money(totals.cost),
        t("main-tokens", { count: t("overview-count", countOf(tokenTotal(totals.tokens))) }),
      ],
);

onMount(() => {
  if (preset) return;
  // Back on screen it refreshes what is loaded; the first load is the filter effect's.
  const stop = live.start();
  return () => {
    stop();
    if (debounce) clearTimeout(debounce);
  };
});
</script>

<svelte:window {onkeydown} />

<div class="page" bind:clientWidth={pageWidth}>
  <search class="filters" class:split class:tight={compact} aria-label={t("sessions-filters")}>
    <div class="lead">
    <input
      bind:this={search}
      bind:value={searchText}
      oninput={onsearch}
      type="search"
      class="search"
      aria-label={t("sessions-search")}
      aria-keyshortcuts="Control+F"
      placeholder={t("sessions-search-placeholder")}
    />
    {#if !hideRange}
      <RangePicker
        value={current}
        fallback={DEFAULT_QUERY.range}
        onchange={(range: RangeQuery) => apply(range)}
      />
    {/if}
    {#if current.slot}
      <FilterChip
        text={slotLabel}
        title={t("sessions-slot-tip")}
        clear={t("sessions-slot-clear")}
        onclear={() => apply({ slot: null })}
      />
    {/if}
    {#if current.span}
      <FilterChip
        text={spanLabel(locale(), current.span, hour12())}
        title={t("sessions-span-tip")}
        clear={t("sessions-span-clear")}
        onclear={() => apply({ span: null })}
      />
    {/if}
    {#if current.branch}
      <FilterChip
        text={current.branch.kind === "named" ? current.branch.name : t("branch-none")}
        title={t(current.branch.kind === "named" ? "sessions-branch-tip" : "branch-none-tip")}
        clear={t("sessions-branch-clear")}
        onclear={() => apply({ branch: null })}
      />
    {/if}
    </div>
    <div class="rest">
    {#if locked == null}
      <ProjectPicker
        value={current.project}
        preset={presetChoices}
        onpick={(project) => apply({ project })}
      />
    {/if}
    <Select
      value={current.family ?? ""}
      options={familyOptions}
      label={t("sessions-model")}
      onchange={(v: string) => apply({ family: v === "" ? null : (v as ModelFamily) })}
    />
    <Toggle checked={current.live} label={t("sessions-live")} onchange={(live) => apply({ live })} />
    {#if compact}
      <!-- Narrow, the headers are small targets: the drop-down stays (Step 18h). -->
      <Select
        value={shownSort}
        options={sortOptions}
        label={t("sessions-sort")}
        onchange={(sort: SessionSort) => apply({ sort, dir: "desc" })}
      />
    {/if}
    </div>
    <ExportButton
      kind="sessions"
      request={() => ({ kind: "sessions", filter: toFilter(current, new Date(), locked) })}
    />
  </search>

  <!-- A gallery list without a summary of its own shows none. -->
  {#if loaded && !failed && (items.length > 0 || loading) && (!preset || presetTotals)}
    <ListSummary parts={summary} title={t("main-summary-tip")} />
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
  {:else if items.length === 0 && !loading}
    {#if filtered}
      <EmptyState title={t("sessions-empty-filtered")} body={t("sessions-empty-filtered-body")}>
        {#snippet action()}
          <a class="clear" href={hrefFor(base.route, base.param)}>{t("sessions-clear")}</a>
        {/snippet}
      </EmptyState>
    {:else}
      <EmptyState title={t("sessions-empty")} body={t("sessions-empty-body")} />
    {/if}
  {:else}
    <VirtualList
      bind:this={list}
      {items}
      memoryKey={hrefFor(base.route, base.param, toQuery(current))}
      key={(r) => r.id}
      label={t("sessions-list")}
      columns={!showsImpact(current) ? (compact ? COMPACT_SLOT : WIDE_SLOT) : compact ? COMPACT : WIDE}
      hasMore={cursor != null && !moreFailed}
      {loading}
      onmore={loadMore}
      onactivate={open}
      onmenu={openMenu}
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
      {#snippet header()}
        <span role="columnheader"><span class="visually-hidden">{t("sessions-running")}</span></span>
        <span role="columnheader">{t("sessions-col-name")}</span>
        {#if !compact}
          <SortHeader
            label={t("sessions-col-last")}
            active={shownSort === "last_active"}
            dir={current.dir}
            onsort={() => sortBy("last_active")}
          />
        {/if}
        <SortHeader
          num
          label={t("sessions-col-duration")}
          title={t("sessions-active-tip")}
          active={shownSort === "duration"}
          dir={current.dir}
          onsort={() => sortBy("duration")}
        />
        <span role="columnheader">{t("sessions-col-models")}</span>
        <SortHeader
          num
          label={t("main-cost")}
          title={t("main-cost-tip")}
          active={shownSort === "cost"}
          dir={current.dir}
          onsort={() => sortBy("cost")}
        />
        <SortHeader
          num
          label={t("sessions-col-tokens")}
          active={shownSort === "tokens"}
          dir={current.dir}
          onsort={() => sortBy("tokens")}
        />
        {#if showsImpact(current)}
          <SortHeader
            num
            label={t("sessions-col-impact")}
            active={current.sort === "impact"}
            dir={current.dir}
            onsort={() => sortBy("impact")}
          />
        {/if}
        <span role="columnheader" class="num" title={t("sessions-col-subagents")}>{t("sessions-col-subagents-short")}</span>
      {/snippet}
      {#snippet row(r: SessionRow)}
        {@const impact = impactOf(r)}
        <span role="gridcell">
          {#if r.live}<span class="dot" title={t("sessions-running")}></span>
            <span class="visually-hidden">{t("sessions-running")}</span>{/if}
        </span>
        {@const shown = compact ? 1 : 2}
        <span role="gridcell" class="name" class:stacked={compact}>
          <span class="line">
            <span class="title" class:fallback={r.name.fallback} title={r.name.text}>
              {middleEllipsis(r.name.text, 72)}
            </span>
            {#if r.transcript_deleted}
              <span title={t("sessions-deleted-tip")}><Badge tone="muted">{t("sessions-deleted")}</Badge></span>
            {/if}
            {#if r.project && locked == null && !compact}
              <span class="project" title={r.project.name}>{r.project.name}</span>
            {/if}
          </span>
          {#if compact}
            {@const sub = [locked == null ? r.project?.name : null, ago(r.last_ts)].filter(Boolean).join(" · ")}
            <span class="sub" title={sub}>{sub}</span>
          {/if}
        </span>
        {#if !compact}
          <span
            role="gridcell"
            class="muted"
            title={r.first_ts != null ? t("sessions-times-tip", { start: at(r.first_ts) ?? "", end: at(r.last_ts) ?? "" }) : undefined}
          >
            {ago(r.last_ts)}
          </span>
        {/if}
        <span role="gridcell" class="num readout" title={activeTip(r)}>{dur(locale(), r.active_ms)}</span>
        {@const models = realModels(r.models)}
        <span role="gridcell" class="models" title={models.map(modelLabel).join(", ")}>
          {#each models.slice(0, shown) as m (m)}<Badge>{modelLabel(m)}</Badge>{/each}
          {#if models.length > shown}<span class="more">+{models.length - shown}</span>{/if}
        </span>
        <span role="gridcell" class="num readout">{money(r.cost)}</span>
        <span role="gridcell" class="num readout" title={tokenTip(r.tokens, r.requests)}>{tokensOf(r)}</span>
        {#if showsImpact(current)}
          <span
            role="gridcell"
            class="num readout"
            class:dim={impact?.dim}
            title={impact
              ? `${t(impact.kind === "weekly" ? "sessions-impact-weekly" : "sessions-impact-session")}${impact.dim ? ` ${t("sessions-impact-dim")}` : ""}`
              : undefined}
          >
            {impact
              ? percentText(impact.percent, impact.kind === "weekly" || (r.impact_basis?.approx ?? true))
              : t("value-none")}<Stale on={impact != null && (r.impact_basis?.stale ?? false)} />
          </span>
        {/if}
        <span role="gridcell" class="num readout muted">{r.subagents > 0 ? r.subagents : ""}</span>
      {/snippet}
    </VirtualList>
    {#if loading && items.length > 0}
      <p class="visually-hidden" role="status">{t("sessions-loading-more")}</p>
    {/if}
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
  .num {
    text-align: end;
    white-space: nowrap;
  }
  .muted {
    color: var(--text-2);
    font: var(--type-caption);
  }
  .dim {
    color: var(--text-3);
  }
  .dot {
    display: block;
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--signal-ok);
  }
  /* Loading the options must not resize the drop-downs and reflow the bar (Step 18d). */
  .filters :global(select) {
    width: 180px;
  }
  .name {
    display: flex;
    min-width: 0;
    font: var(--type-body);
    color: var(--text-1);
  }
  .name.stacked {
    flex-direction: column;
  }
  .line {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-width: 0;
    flex: 1 1 auto;
  }
  .sub {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font: var(--type-caption);
    color: var(--text-2);
  }
  .title {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .fallback {
    color: var(--text-2);
  }
  .project {
    flex: none;
    max-width: 40%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font: var(--type-caption);
    color: var(--text-2);
  }
  .models {
    display: flex;
    align-items: center;
    gap: 4px;
    min-width: 0;
    overflow: hidden;
  }
  /* As a block the badge can end in an ellipsis; a flex container cuts its text mid-glyph. */
  .models :global(.badge) {
    display: block;
    min-width: 0;
    line-height: 16px;
  }
  .more {
    flex: none;
    font: var(--type-caption);
    color: var(--text-2);
  }
  .readout {
    font-size: 12px;
  }
  .clear {
    color: var(--text-1);
    font: var(--type-body);
  }
  .end {
    margin: 0;
    padding: var(--space-2) 0;
    text-align: center;
    font: var(--type-caption);
    color: var(--text-3);
  }
</style>
