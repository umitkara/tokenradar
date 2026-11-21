<!--
  The sessions list (Step 16a): every session tree with usage in the range, newest activity
  first, 10,000 rows as smooth as 30 (`VirtualList`). Filters live in the URL fragment
  (`filter.ts`), so back and forward step through them and a link reopens the same list.

  - Search is debounced (200 ms) and replaces the fragment instead of pushing one entry per key.
    `Ctrl+F` focuses it.
  - Refreshes while visible on running-session changes and new usage (at most every 10 s),
    keeping the rows already loaded.
  - The project picker is a native select: it finds a project by typing its first letters. It
    leaves out temporary folders (Step 16b).
  - A project's detail embeds this list with `locked` (the project filter fixed, its picker
    hidden) and `base` (filters go to `#projects/<id>?…`).
-->
<script lang="ts">
import { onMount, untrack } from "svelte";
import EmptyState from "../../../lib/components/EmptyState.svelte";
import Segmented from "../../../lib/components/Segmented.svelte";
import Select from "../../../lib/components/Select.svelte";
import Skeleton from "../../../lib/components/Skeleton.svelte";
import Toggle from "../../../lib/components/Toggle.svelte";
import VirtualList from "../../../lib/components/VirtualList.svelte";
import { dur } from "../../../lib/i18n/format";
import { locale, percentText, t } from "../../../lib/i18n/i18n.svelte";
import {
  type CoreEvent,
  commands,
  type MainRoute,
  type ModelFamily,
  type ProjectRef,
  type SessionRow,
  type SessionSort,
} from "../../../lib/ipc/bindings";
import { inTauri } from "../../../lib/ipc/runtime";
import { clock } from "../../../lib/time/clock.svelte";
import { COMPACT_LIST_WIDTH } from "../../../lib/virtual";
import { usd } from "../../panel/detail";
import ExportButton from "../ExportButton.svelte";
import LoadError from "../LoadError.svelte";
import { createLive } from "../live.svelte";
import { reportPage } from "../nav.svelte";
import { countOf } from "../overview/view";
import { hrefFor } from "../router";
import Stale from "../Stale.svelte";
import Badge from "./Badge.svelte";
import {
  DEFAULT_QUERY,
  FAMILIES,
  formatDay,
  listMemory,
  parseQuery,
  RANGE_PRESETS,
  type RangePreset,
  type SessionQuery,
  SORTS,
  toFilter,
  toQuery,
} from "./filter";
import SinceChip from "./SinceChip.svelte";
import { durationOf, familyLabel, impactOf, middleEllipsis, modelLabel } from "./view";

interface Props {
  query: string;
  /** Synthetic rows for the gallery; skips the backend. */
  preset?: SessionRow[] | null;
  /** Only this project's sessions; the project picker is hidden. */
  locked?: number | null;
  /** The page whose fragment keeps the filters. */
  base?: { route: MainRoute; param: string | null };
}

let {
  query,
  preset = null,
  locked = null,
  base = { route: "sessions", param: null },
}: Props = $props();

const PAGE = 100;
const RELEVANT = new Set<CoreEvent["type"]>(["live_sessions_changed", "usage_appended"]);
// The name takes what the fixed columns leave. Compact: the start moves under the name.
const WIDE = "10px minmax(0, 1fr) 7em 5.5em 11.5em 5.5em 4.5em 4.5em 2em";
const COMPACT = "10px minmax(0, 1fr) 5.5em 6.5em 5em 4.5em 4em 1.5em";

// Seeded once; the effect below follows later fragment changes.
let pageWidth = $state(0);
const compact = $derived(pageWidth > 0 && pageWidth < COMPACT_LIST_WIDTH);
let current = $state<SessionQuery>(untrack(() => parseQuery(query)));
let searchText = $state(untrack(() => current.q));
let items = $state<SessionRow[]>(untrack(() => preset) ?? []);
let cursor = $state<string | null>(null);
let loaded = $state(untrack(() => preset) != null || !inTauri());
let loading = $state(false);
let failed = $state(false);
let moreFailed = $state(false);
let projects = $state<ProjectRef[]>([]);
let search: HTMLInputElement;
let list: ReturnType<typeof VirtualList<SessionRow>> | undefined = $state();
let generation = 0;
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
  load: () => {
    const keep = restart ? 0 : items.length;
    restart = false;
    return loadFirst(current, keep);
  },
});

/** Returns the `generated_at` of what it got, `null` when it failed. */
async function loadFirst(q: SessionQuery, keep = 0): Promise<number | null | undefined> {
  const mine = ++generation;
  loading = true;
  const limit = Math.min(200, Math.max(PAGE, keep));
  const result = await commands.listSessions(toFilter(q, new Date(), locked), q.sort, null, limit);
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
    current.sort,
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

async function loadProjects() {
  const result = await commands.listProjects(
    { range: null, search: null, hide_temp: true },
    "last_active",
    null,
    200,
  );
  if (result.status === "ok") {
    projects = result.data.items
      .map((p) => ({ id: p.id, name: p.name }))
      .sort((a, b) => a.name.localeCompare(b.name, locale()));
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

function setRange(range: RangePreset) {
  if (range !== "custom") {
    apply({ range, from: null, to: null, at: null });
    return;
  }
  const today = new Date();
  const weekAgo = new Date(today);
  weekAgo.setDate(today.getDate() - 6);
  apply({
    range,
    from: current.from ?? formatDay(weekAgo),
    to: current.to ?? formatDay(today),
    at: null,
  });
}

function setDay(which: "from" | "to", value: string) {
  if (!value) return;
  apply({ [which]: value });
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

function money(micro: number): string {
  return t("sessions-usd", { usd: usd(micro) });
}

function tokensOf(row: SessionRow): string {
  const n = row.tokens.input + row.tokens.output + row.tokens.cache_read + row.tokens.cache_write;
  return t("overview-count", countOf(n));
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
    project: locked == null ? current.project : null,
  }) !== "",
);

const rangeOptions = $derived(
  RANGE_PRESETS.map((value) => ({ value, label: t(`sessions-range-${value}`) })),
);
const projectOptions = $derived([
  { value: "", label: t("sessions-project-all") },
  ...projects.map((p) => ({ value: String(p.id), label: p.name })),
]);
const familyOptions = $derived([
  { value: "", label: t("sessions-model-all") },
  ...FAMILIES.map((f) => ({ value: f, label: familyLabel(f) })),
]);
const sortOptions = $derived(
  SORTS.map((value) => ({ value, label: t(`sessions-sort-${value.replace("_", "-")}`) })),
);

onMount(() => {
  if (preset) return;
  if (locked == null) void loadProjects();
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
  <search class="filters" aria-label={t("sessions-filters")}>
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
    <Segmented
      value={current.range}
      options={rangeOptions}
      label={t("sessions-range")}
      onchange={setRange}
    />
    {#if current.range === "since" && current.at != null}
      <SinceChip at={current.at} onclear={() => setRange(DEFAULT_QUERY.range)} />
    {/if}
    {#if current.range === "custom"}
      <label class="day">
        <span>{t("sessions-from")}</span>
        <input type="date" value={current.from ?? ""} onchange={(e) => setDay("from", e.currentTarget.value)} />
      </label>
      <label class="day">
        <span>{t("sessions-to")}</span>
        <input type="date" value={current.to ?? ""} onchange={(e) => setDay("to", e.currentTarget.value)} />
      </label>
    {/if}
    {#if locked == null}
      <Select
        value={current.project != null ? String(current.project) : ""}
        options={projectOptions}
        label={t("sessions-project")}
        onchange={(v: string) => apply({ project: v === "" ? null : Number(v) })}
      />
    {/if}
    <Select
      value={current.family ?? ""}
      options={familyOptions}
      label={t("sessions-model")}
      onchange={(v: string) => apply({ family: v === "" ? null : (v as ModelFamily) })}
    />
    <Toggle checked={current.live} label={t("sessions-live")} onchange={(live) => apply({ live })} />
    <Select
      value={current.sort}
      options={sortOptions}
      label={t("sessions-sort")}
      onchange={(sort: SessionSort) => apply({ sort })}
    />
    <ExportButton
      kind="sessions"
      request={() => ({ kind: "sessions", filter: toFilter(current, new Date(), locked) })}
    />
  </search>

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
      columns={compact ? COMPACT : WIDE}
      hasMore={cursor != null && !moreFailed}
      {loading}
      onmore={loadMore}
      onactivate={open}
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
        {/if}
      {/snippet}
      {#snippet header()}
        <span role="columnheader"><span class="visually-hidden">{t("sessions-running")}</span></span>
        <span role="columnheader">{t("sessions-col-name")}</span>
        {#if !compact}<span role="columnheader">{t("sessions-col-start")}</span>{/if}
        <span role="columnheader" class="num">{t("sessions-col-duration")}</span>
        <span role="columnheader">{t("sessions-col-models")}</span>
        <span role="columnheader" class="num" title={t("main-cost-tip")}>{t("main-cost")}</span>
        <span role="columnheader" class="num">{t("sessions-col-tokens")}</span>
        <span role="columnheader" class="num">{t("sessions-col-impact")}</span>
        <span role="columnheader" class="num" title={t("sessions-col-subagents")}>↳</span>
      {/snippet}
      {#snippet row(r: SessionRow)}
        {@const impact = impactOf(r)}
        {@const duration = durationOf(r)}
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
            {@const sub = [locked == null ? r.project?.name : null, ago(r.first_ts)].filter(Boolean).join(" · ")}
            <span class="sub" title={sub}>{sub}</span>
          {/if}
        </span>
        {#if !compact}
          <span
            role="gridcell"
            class="muted"
            title={r.first_ts != null ? new Date(r.first_ts).toLocaleString(locale()) : undefined}
          >
            {ago(r.first_ts)}
          </span>
        {/if}
        <span role="gridcell" class="num readout">{duration != null ? dur(locale(), duration) : t("value-none")}</span>
        <span role="gridcell" class="models" title={r.models.map(modelLabel).join(", ")}>
          {#each r.models.slice(0, shown) as m (m)}<Badge>{modelLabel(m)}</Badge>{/each}
          {#if r.models.length > shown}<span class="more">+{r.models.length - shown}</span>{/if}
        </span>
        <span role="gridcell" class="num readout">{money(r.cost)}</span>
        <span role="gridcell" class="num readout">{tokensOf(r)}</span>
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
        <span role="gridcell" class="num readout muted">{r.subagents > 0 ? r.subagents : ""}</span>
      {/snippet}
    </VirtualList>
    {#if loading && items.length > 0}
      <p class="visually-hidden" role="status">{t("sessions-loading-more")}</p>
    {/if}
  {/if}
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
  .day {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    font: var(--type-caption);
    color: var(--text-2);
  }
  .day input {
    min-height: 32px;
    padding: 0 var(--space-2);
    border-radius: var(--radius-control);
    border: 1px solid var(--stroke);
    background: var(--surface-1);
    color: var(--text-1);
    font: var(--type-body);
    color-scheme: inherit;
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
</style>
