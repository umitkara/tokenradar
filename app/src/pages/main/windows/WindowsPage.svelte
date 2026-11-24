<!--
  The windows page (Step 17a, ADR-070), weekly first:

  - Weekly cycles (default): one row per weekly window.
  - 5-hour windows: the day strip, offered only when the account has 5-hour windows at all
    (verified Ultra has none, ADR-041). Opened by URL without them it explains why it is empty.
  - List: every window of every kind, or one limit's (`limit=`, Step 18i).

  The latest week's summary sits on top of every tab (Step 18g-b), until the user closes it; a
  newer week's summary shows again. Loaded lazily with its messages (`lazyDigest.ts`).

  The range and the tab live in the URL fragment (`filter.ts`). A window opens in a drawer at
  `#windows/<id>` over the page. Refreshes while visible on new usage, at most every 10 s;
  each query fails on its own with a retry (Step 18f). "Export…" writes what the tab shows
  (Step 18i): the weekly cycles, the 5-hour windows, or the list with its limit.
-->
<script lang="ts">
import { onMount, untrack } from "svelte";
import EmptyState from "../../../lib/components/EmptyState.svelte";
import { limitName } from "../../../lib/components/limit";
import Segmented from "../../../lib/components/Segmented.svelte";
import Select from "../../../lib/components/Select.svelte";
import Skeleton from "../../../lib/components/Skeleton.svelte";
import { t } from "../../../lib/i18n/i18n.svelte";
import {
  type CoreEvent,
  commands,
  type LimitRef,
  type WindowStrip as StripData,
  type TimeRange,
  type WeekCycles as WeekData,
  type WeeklySummary,
  type WindowRow,
} from "../../../lib/ipc/bindings";
import { inTauri } from "../../../lib/ipc/runtime";
import ExportButton from "../ExportButton.svelte";
import LoadError from "../LoadError.svelte";
import { createLive } from "../live.svelte";
import { hrefFor } from "../router";
import {
  limitKey,
  limitOf,
  parseWindowsQuery,
  resolveSpan,
  spanRange,
  toWindowsQuery,
  WINDOWS_TABS,
  type WindowsQuery,
  type WindowsTab,
  windowsExport,
} from "./filter";
import {
  type DigestCardComponent,
  dismissDigest,
  dismissedDigest,
  isLastWeek,
  loadDigestCard,
} from "./lazyDigest";
import SpanFilter from "./SpanFilter.svelte";
import WeekCycles from "./WeekCycles.svelte";
import WindowList from "./WindowList.svelte";
import WindowStrip from "./WindowStrip.svelte";

export interface WindowsPreset {
  weeks: WeekData;
  strip: StripData;
  rows: WindowRow[];
  /** The list's limit choices; none hides the filter. */
  limits?: LimitRef[];
  /** The latest week's summary; `null` for none. */
  digest?: WeeklySummary | null;
}

interface Props {
  query: string;
  /** Synthetic data for the gallery; skips the backend. */
  preset?: WindowsPreset | null;
}

let { query, preset = null }: Props = $props();

const PAGE = 100;
const RELEVANT = new Set<CoreEvent["type"]>([
  "usage_appended",
  "calibration_updated",
  "limits_updated",
]);

let current = $state<WindowsQuery>(untrack(() => parseWindowsQuery(query)));
let weeks = $state<WeekData | null>(untrack(() => preset?.weeks) ?? null);
let strip = $state<StripData | null>(untrack(() => preset?.strip) ?? null);
let rows = $state<WindowRow[]>(untrack(() => preset?.rows) ?? []);
let limits = $state<LimitRef[]>(untrack(() => preset?.limits) ?? []);
/** Whether the list's limits were asked yet: until then the filter keeps its place (Step 18j). */
let limitsKnown = $state(untrack(() => preset != null));
let digest = $state<WeeklySummary | null>(null);
let DigestCard = $state<DigestCardComponent | null>(null);
let dismissed = $state<number | null>(dismissedDigest());
let cursor = $state<string | null>(null);
let loading = $state(false);
// Each query fails on its own (Step 18f): the strip only decides the tabs; the tab's own query
// decides what the page shows; a failed next page shows at the end of the list.
let mainFailed = $state(false);
let moreFailed = $state(false);
let fetched = $state(false);
let generation = 0;
/** The range the shown data was loaded for (week presets are aligned by the backend). */
let range = $state<TimeRange | null>(null);

const live = createLive({ relevant: RELEVANT, header: true, load: () => load(current) });

$effect(() => {
  current = parseWindowsQuery(query);
});

$effect(() => {
  const q = current;
  if (preset || !inTauri()) return;
  void q;
  untrack(() => void live.run());
});

/** Returns the oldest `generated_at` of what it got, `null` if a query failed. */
async function load(q: WindowsQuery): Promise<number | null | undefined> {
  const mine = ++generation;
  loading = true;
  const span = await resolveSpan(q, new Date());
  if (mine !== generation) return undefined;
  range = span;
  // The strip says whether the account has 5-hour windows, which decides the tabs.
  const [s, second, latest, choices] = await Promise.all([
    commands.windowStrip(span),
    q.tab === "list"
      ? commands.listWindows({ range: span, limit: limitOf(q.limit) }, null, PAGE)
      : q.tab === "weeks"
        ? commands.listWeeks(span)
        : Promise.resolve(null),
    commands.latestDigest(),
    q.tab === "list" ? commands.windowLimits(span) : Promise.resolve(null),
  ]);
  // The card's code comes with its data, so it appears with the rest instead of moving it.
  if (latest.status === "ok" && latest.data) await showDigest(latest.data);
  if (mine !== generation) return undefined;
  if (choices) {
    if (choices.status === "ok") limits = choices.data;
    limitsKnown = true;
  }
  loading = false;
  fetched = true;
  const stamps: number[] = [];
  if (s.status === "ok") {
    strip = s.data;
    stamps.push(s.data.generated_at);
  }
  mainFailed = false;
  if (second && second.status === "ok") {
    stamps.push(second.data.generated_at);
    if ("items" in second.data && "next" in second.data) {
      rows = second.data.items;
      cursor = second.data.next;
      moreFailed = false;
    } else {
      weeks = second.data as WeekData;
    }
  } else if (second) {
    mainFailed = true;
  }
  return s.status === "ok" && !mainFailed ? Math.min(...stamps) : null;
}

async function showDigest(summary: WeeklySummary) {
  if (summary.window_id === dismissed) return;
  try {
    DigestCard = await loadDigestCard();
    digest = summary;
  } catch {
    // The card is extra: without its code the page shows the rest.
  }
}

$effect(() => {
  const summary = preset?.digest;
  if (summary) untrack(() => void showDigest(summary));
});

function closeDigest() {
  if (!digest) return;
  dismissDigest(digest.window_id);
  dismissed = digest.window_id;
  digest = null;
}

async function loadMore() {
  if (!cursor || loading) return;
  const mine = generation;
  loading = true;
  const result = await commands.listWindows(
    { range: range ?? spanRange(current, new Date()), limit: limitOf(current.limit) },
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

function apply(change: Partial<WindowsQuery>) {
  location.hash = hrefFor("windows", null, toWindowsQuery({ ...current, ...change }));
}

const tabs = $derived(
  WINDOWS_TABS.filter(
    (tab) => tab !== "strip" || strip?.any === true || current.tab === "strip",
  ).map((value) => ({
    value,
    label: t(`windows-tab-${value}`),
  })),
);
const text = $derived(toWindowsQuery(current));
// The limit in the URL stays a choice even when the range has no window of it.
const limitOptions = $derived.by(() => {
  const keyed = limits.flatMap((l) => {
    const key = limitKey(l);
    return key ? [{ value: key, label: limitName(l) }] : [];
  });
  const asked = limitOf(current.limit);
  if (current.limit && asked && !keyed.some((o) => o.value === current.limit)) {
    keyed.push({ value: current.limit, label: limitName(asked) });
  }
  return [{ value: "", label: t("windows-limit-all") }, ...keyed];
});

onMount(() => {
  if (preset) return;
  return live.start();
});

/** The tab's content is missing because its query failed (not just still loading). */
const missing = $derived(
  mainFailed &&
    (current.tab === "weeks" ? !weeks : current.tab === "list" ? rows.length === 0 : false),
);
</script>

<!-- The strip and the list scroll inside the page; the weekly table grows with its rows. -->
<div class="page" class:fill={current.tab !== "weeks"}>
  <search class="filters" aria-label={t("windows-filters")}>
    <Segmented value={current.tab} options={tabs} label={t("windows-tabs")} onchange={(tab: WindowsTab) => apply({ tab })} />
    <SpanFilter value={current} onchange={apply} />
    <!-- Shown before its choices are known too: nearly every account has them, and a filter
         that arrives late pushes the row (and at narrow widths everything under it). -->
    {#if current.tab === "list" && (limitOptions.length > 2 || !limitsKnown)}
      <Select
        value={current.limit ?? ""}
        options={limitOptions}
        label={t("windows-limit")}
        onchange={(v: string) => apply({ limit: v === "" ? null : v })}
      />
    {/if}
    <span class="grow"></span>
    <ExportButton kind="windows" request={() => windowsExport(current, range ?? spanRange(current, new Date()))} />
  </search>

  {#if digest && DigestCard}
    <DigestCard
      summary={digest}
      last={isLastWeek(digest, Date.now())}
      href={hrefFor("windows", String(digest.window_id), text)}
      ondismiss={closeDigest}
    />
  {/if}

  {#if missing || (current.tab === "strip" && !strip && fetched)}
    <LoadError onretry={() => void live.run()} />
  {:else if current.tab === "weeks"}
    {#if !weeks}
      <Skeleton width="100%" height="320px" />
    {:else if weeks.items.length === 0}
      <EmptyState title={t("windows-empty")} />
    {:else}
      <WeekCycles data={weeks} query={text} />
    {/if}
  {:else if current.tab === "strip"}
    {#if !strip}
      <Skeleton width="100%" height="320px" />
    {:else if !strip.any}
      <EmptyState title={t("windows-strip-none-title")} body={t("windows-strip-none-body")}>
        {#snippet action()}
          <a href={hrefFor("windows", null, toWindowsQuery({ ...current, tab: "weeks" }))}>{t("windows-tab-weeks")}</a>
        {/snippet}
      </EmptyState>
    {:else if strip.days.length === 0}
      <EmptyState title={t("windows-empty")} />
    {:else}
      <WindowStrip data={strip} query={text} />
    {/if}
  {:else if rows.length === 0 && !loading && (preset || fetched)}
    <EmptyState title={t("windows-empty")} />
  {:else if rows.length === 0 && !preset && !fetched}
    <!-- First load: a placeholder like the other tabs', so the summary card that arrives with
         the rows does not push an empty table (Step 18j). -->
    <Skeleton width="100%" height="320px" />
  {:else}
    <WindowList
      {rows}
      hasMore={cursor != null}
      {loading}
      onmore={loadMore}
      {moreFailed}
      onretry={() => {
        moreFailed = false;
        void loadMore();
      }}
      query={text}
    />
  {/if}
</div>

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  .page.fill {
    flex: 1 1 0;
    min-height: 0;
  }
  .filters {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-3);
  }
  .grow {
    flex: 1 1 0;
  }
</style>
