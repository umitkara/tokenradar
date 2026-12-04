<!--
  One project (Step 16b), `#projects/<id>`: totals, its share of the last 8 weekly windows,
  model mix, the 5 most expensive sessions and every session (the sessions list with the
  project fixed). Everything comes from `get_project`; this lays it out.

  - Step 18h (ADR-078): one range selector at the top (default 30 days, "All" among the
    options; the list's range when opened from it). The header, model mix, token breakdown,
    top sessions and the session list follow it; the 8 weekly bars do not. The range is the
    embedded list's own, in this page's fragment, so the two cannot disagree.
  - "Open folder" asks the backend, which opens the path the database records
    (`open_project_dir`); "Copy path" copies it. Neither shows for an unresolved path.
  - Step 18k (ADR-081): "Open in terminal" joins them in one action row (text buttons; the
    action code loads on first click), "First seen" goes under the path, and the header adds
    active days and cost per session.

  - Weekly shares are split from usage, so they are always `≈`. Weeks without a share yet
    (no attribution) are drawn by cost and the note says so.
  - The embedded sessions list keeps its filters in this page's fragment (`#projects/12?range=7d`).
  - Step 18l (ADR-083): an activity card under the range (a bar per day or week, by cost or
    tokens; its code loads on demand) and a branch card. A bar filters the list to its day
    (`span`), a branch row to its branch (`branch`); both show as chips on the list, and a second
    click on the chosen bar or row removes it. Both come from their own commands, so the header
    never waits for them.
-->
<script lang="ts">
import { onMount, untrack } from "svelte";
import Card from "../../../lib/components/Card.svelte";
import Segmented from "../../../lib/components/Segmented.svelte";
import Skeleton from "../../../lib/components/Skeleton.svelte";
import { pct } from "../../../lib/i18n/format";
import { locale, percentText, t } from "../../../lib/i18n/i18n.svelte";
import {
  type BranchFilter,
  type BranchRow,
  type CoreEvent,
  commands,
  type ProjectActivity,
  type ProjectBranches,
  type ProjectDetail,
  type SessionRow,
  type TimeRange,
} from "../../../lib/ipc/bindings";
import { inTauri } from "../../../lib/ipc/runtime";
import { clock } from "../../../lib/time/clock.svelte";
import { usd } from "../../panel/detail";
import ActionStatus from "../ActionStatus.svelte";
import type { ActionId, Outcome, ProjectTarget } from "../actions";
import BackLink from "../BackLink.svelte";
import LoadError from "../LoadError.svelte";
import { createLive } from "../live.svelte";
import { setItemName } from "../nav.svelte";
import BarList, { type BarItem } from "../overview/BarList.svelte";
import { countOf, linkedFamily, modelRows } from "../overview/view";
import RangePicker from "../RangePicker.svelte";
import { hrefFor } from "../router";
import Stale from "../Stale.svelte";
import {
  DEFAULT_QUERY,
  parseQuery,
  type RangeQuery,
  rangeFilter,
  toQuery,
} from "../sessions/filter";
import SessionList from "../sessions/SessionList.svelte";
import { impactOf, modelLabel, realModelRows } from "../sessions/view";
import TokenBreakdown from "../TokenBreakdown.svelte";
import { detailQuery, projectListMemory } from "./filter";
import { ACTIVITY_HEIGHT, type ActivityMetric, activityChart, hasBranches, weekBars } from "./view";

interface Props {
  id: number;
  /** The fragment's query: the embedded sessions list's filters. */
  query: string;
  /** Synthetic data for the gallery; skips the backend. */
  preset?: ProjectDetail | null;
  /** The gallery's rows for the embedded sessions list. */
  presetSessions?: SessionRow[] | null;
  /** The gallery's activity and branches. */
  presetActivity?: ProjectActivity | null;
  presetBranches?: ProjectBranches | null;
}

let {
  id,
  query,
  preset = null,
  presetSessions = null,
  presetActivity = null,
  presetBranches = null,
}: Props = $props();

let detail = $state<ProjectDetail | null>(untrack(() => preset));
let loaded = $state(untrack(() => preset) != null || !inTauri());
let failed = $state(false);
let activity = $state<ProjectActivity | null>(untrack(() => presetActivity));
let branches = $state<ProjectBranches | null>(untrack(() => presetBranches));
/** A side command failed with nothing shown yet: its card says so instead of waiting. */
let sideFailed = $state(false);
let metric = $state<ActivityMetric>("cost");
// The activity chart's code loads with the first project page (Step 18l).
const activityModule = import("./ActivityChart.svelte");

const RELEVANT = new Set<CoreEvent["type"]>(["usage_appended", "calibration_updated"]);

const backHref = $derived(hrefFor("projects", null, projectListMemory.query));
/** The fragment's filters; the page reads their range, the embedded list all of them. */
const filters = $derived(parseQuery(query));
/** The range alone, as text: a change of another filter must not reload the page's totals. */
const rangeKey = $derived(detailQuery(filters));
let generation = 0;
const bars = $derived(activity ? activityChart(activity.bars, metric) : null);
const weeks = $derived(detail ? weekBars(detail.weeks) : { bars: [], byCost: false });
const models = $derived<BarItem[]>(
  detail
    ? modelRows(realModelRows(detail.models)).map((r) => {
        // The mix follows the page's range, so its link lists this range's sessions of the family.
        const family = linkedFamily(r.family);
        const name = r.key ? modelLabel(r.key) : t("overview-model-rest");
        return {
          key: r.key || "__rest",
          label: name,
          width: r.width,
          value: `${money(r.value)} · ${count(r.tokens)}`,
          share: pct(locale(), r.share),
          title: `${name} · ${t("main-tokens", { count: r.tokens.toLocaleString(locale()) })}`,
          href: family
            ? hrefFor(
                "projects",
                String(id),
                toQuery({ ...DEFAULT_QUERY, ...range(filters), family }),
              )
            : undefined,
        };
      })
    : [],
);

// A page opened from here says "Back to <name>".
$effect(() => {
  setItemName(detail?.project.name ?? null);
});

const live = createLive({
  relevant: RELEVANT,
  header: true,
  load: async () => {
    const mine = ++generation;
    const range = rangeFilter(filters, new Date());
    // Not awaited: the header shows as soon as its own query returns.
    void loadSide(mine, range);
    const result = await commands.getProject(id, range);
    if (mine !== generation) return undefined;
    loaded = true;
    if (result.status !== "ok") {
      if (!detail) failed = true;
      return null;
    }
    detail = result.data;
    failed = false;
    return result.data?.generated_at ?? null;
  },
});

// A new range: read the page again (also the first load).
$effect(() => {
  void rangeKey;
  if (preset) return;
  untrack(() => void live.run());
});

onMount(() => {
  if (preset) return;
  return live.start();
});

/** The activity bars and the branch table for the same range as the header. */
async function loadSide(mine: number, range: TimeRange | null) {
  const [a, b] = await Promise.all([
    commands.getProjectActivity(id, range),
    commands.getProjectBranches(id, range),
  ]);
  if (mine !== generation) return;
  if (a.status === "ok") activity = a.data;
  if (b.status === "ok") branches = b.data;
  sideFailed = (a.status !== "ok" && !activity) || (b.status !== "ok" && !branches);
}

/** The page with one list filter changed (a new history entry). */
function filterHref(change: { span?: TimeRange | null; branch?: BranchFilter | null }): string {
  return hrefFor("projects", String(id), toQuery({ ...filters, ...change }));
}

function sameSpan(a: TimeRange | null, b: TimeRange): boolean {
  return a != null && a.from === b.from && a.to === b.to;
}

/** A bar click: filter the list to it, or remove the filter when it is the chosen bar. */
function selectSpan(span: TimeRange) {
  location.hash = filterHref({ span: sameSpan(filters.span, span) ? null : span });
}

function branchOf(row: BranchRow): BranchFilter {
  return row.branch == null ? { kind: "no_branch" } : { kind: "named", name: row.branch };
}

function chosenBranch(row: BranchRow): boolean {
  const b = filters.branch;
  if (!b) return false;
  return row.branch == null ? b.kind === "no_branch" : b.kind === "named" && b.name === row.branch;
}

function branchHref(row: BranchRow): string {
  return filterHref({ branch: chosenBranch(row) ? null : branchOf(row) });
}

function range(f: RangeQuery): RangeQuery {
  return { range: f.range, from: f.from, to: f.to, at: f.at };
}

/** A new range keeps the list's other filters (a new history entry). */
function setRange(next: RangeQuery) {
  location.hash = hrefFor("projects", String(id), toQuery({ ...filters, ...next }));
}

function count(n: number): string {
  return t("overview-count", countOf(n));
}

let outcome = $state<Outcome | null>(null);
let busy = $state(false);

/** Runs an action; its code loads on the first click (Step 18k). */
async function act(action: ActionId) {
  if (!detail || busy) return;
  busy = true;
  outcome = null;
  const p = detail.project;
  const target: ProjectTarget = {
    kind: "project",
    id: p.id,
    name: p.name,
    path: p.path,
    href: hrefFor("projects", String(p.id)),
  };
  try {
    const { runAction } = await import("../actions");
    outcome = await runAction(target, action);
  } finally {
    busy = false;
  }
}

function money(micro: number): string {
  return t("sessions-usd", { usd: usd(micro) });
}

function weekly(p: number | null): string {
  return percentText(p, true);
}

function ago(ms: number | null): string {
  if (ms == null) return t("value-none");
  const d = clock.now - ms;
  return d < 60_000 ? t("sessions-just-now") : t("sessions-ago", { ms: d });
}

function day(ms: number): string {
  return new Date(ms).toLocaleDateString(locale(), { day: "numeric", month: "short" });
}

function span(from: number, to: number): string {
  const f = { dateStyle: "medium", timeStyle: "short" } as const;
  return `${new Date(from).toLocaleString(locale(), f)} – ${new Date(to).toLocaleString(locale(), f)}`;
}
</script>

{#snippet activityPlaceholder()}
  <div class="activity-placeholder">
    <Skeleton width="100%" height="{ACTIVITY_HEIGHT}px" />
    <Skeleton width="40%" height="16px" />
  </div>
{/snippet}

{#snippet branchRow(r: BranchRow)}
  {@const chosen = chosenBranch(r)}
  <tr class:chosen>
    <th scope="row">
      <a
        class="branch"
        class:none={r.branch == null}
        href={branchHref(r)}
        aria-current={chosen ? "true" : undefined}
        title={r.branch == null ? t("branch-none-tip") : t(chosen ? "project-branch-clear" : "project-branch-filter")}
      >{r.branch ?? t("branch-none")}</a>
    </th>
    <td class="num readout">{r.sessions}</td>
    <td class="num readout">{money(r.cost)}</td>
    <td class="num readout">{count(r.tokens)}</td>
    <td class="num readout" title={r.last_active != null ? new Date(r.last_active).toLocaleString(locale()) : undefined}>
      {ago(r.last_active)}
    </td>
  </tr>
{/snippet}

<BackLink href={backHref} label="project-back" self={hrefFor("projects", String(id))} />

{#if !loaded}
  <Card><Skeleton width="100%" height="120px" /></Card>
  <Card><Skeleton width="100%" height="200px" /></Card>
{:else if failed}
  <LoadError onretry={() => void live.run()} />
{:else if !detail}
  <p class="error" role="alert">{t("project-not-found")}</p>
{:else}
  {@const p = detail.project}
  {@const resolved = !p.path.startsWith("unresolved:")}
  <header class="head">
    <h2>
      {#if p.live}<span class="dot" title={t("sessions-running")}></span>
        <span class="visually-hidden">{t("sessions-running")}</span>{/if}
      {p.name}
    </h2>
    <p class="where">
      <code class="path" title={p.path}>{p.path}</code>
      {#if detail.first_seen != null}
        <span class="seen">{t("project-first-seen", { at: new Date(detail.first_seen).toLocaleDateString(locale(), { dateStyle: "medium" }) })}</span>
      {/if}
    </p>
    {#if resolved}
      <div class="actions">
        <button type="button" class="link" onclick={() => void act("terminal")}>{t("action-terminal")}</button>
        <button type="button" class="link" onclick={() => void act("folder")}>{t("session-open-dir")}</button>
        <button type="button" class="link" onclick={() => void act("copy-path")}>{t("project-copy-path")}</button>
        <ActionStatus {outcome} />
      </div>
    {/if}
    <div class="range">
      <RangePicker value={filters} fallback={DEFAULT_QUERY.range} onchange={setRange} />
    </div>
    <dl class="stats">
      <div><dt title={t("main-cost-tip")}>{t("main-cost")}</dt><dd class="readout">{money(p.cost)}</dd></div>
      <div><dt>{t("projects-col-sessions")}</dt><dd class="readout">{p.sessions}</dd></div>
      <div>
        <dt>{t("project-per-session")}</dt>
        <dd class="readout">{detail.per_session != null ? money(detail.per_session) : t("value-none")}</dd>
      </div>
      <div>
        <dt title={t("project-active-days-tip")}>{t("project-active-days")}</dt>
        <dd class="readout">{p.active_days ?? t("value-none")}</dd>
      </div>
      <div>
        <dt>{t("projects-col-last")}</dt>
        <dd class="readout" title={p.last_active != null ? new Date(p.last_active).toLocaleString(locale()) : undefined}>
          {ago(p.last_active)}
        </dd>
      </div>
      <div>
        <dt>{t("project-weekly-average")}</dt>
        <dd class="readout dim" title={t("projects-weekly-tip")}>
          {p.weekly_percent == null ? t("value-none") : t("projects-per-week", { value: weekly(p.weekly_percent) })}
        </dd>
      </div>
    </dl>
  </header>

  <Card title={t("project-activity")}>
    {#snippet corner()}
      <Segmented
        value={metric}
        label={t("project-activity-metric")}
        options={[
          { value: "cost", label: t("main-cost") },
          { value: "tokens", label: t("sessions-col-tokens") },
        ]}
        onchange={(m: ActivityMetric) => (metric = m)}
      />
    {/snippet}
    {#if bars && activity}
      {#if bars.columns.length === 0}
        <p class="note">{t("project-activity-empty")}</p>
      {:else}
        {#await activityModule}
          {@render activityPlaceholder()}
        {:then { default: ActivityChart }}
          <ActivityChart
            chart={bars}
            step={activity.step}
            {metric}
            selected={filters.span}
            onselect={selectSpan}
          />
        {/await}
        <p class="note">{t(activity.step === "week" ? "project-activity-note-week" : "project-activity-note-day")}</p>
      {/if}
    {:else if sideFailed}
      <p class="note">{t("project-side-failed")}</p>
    {:else}
      {@render activityPlaceholder()}
    {/if}
  </Card>

  <Card title={t("project-weeks")}>
    {#if weeks.bars.length === 0}
      <p class="note">{t("project-weeks-empty")}</p>
    {:else}
      <!-- Fewer than 8 weeks share the card's width (Step 18j) instead of leaving its left empty. -->
      <ol class="weeks" aria-label={t("project-weeks")} style:--weeks={weeks.bars.length}>
        {#each weeks.bars as w (w.key)}
          <!-- A week opens its window's drawer (Step 18e). -->
          <li>
            <a href={hrefFor("windows", String(w.key))} title="{span(w.starts, w.resets)} · {weekly(w.percent)} · {money(w.cost)}{w.estimated ? ` · ${t('project-week-estimated')}` : ''}">
              <span class="value readout" class:dim={w.estimated}>
                {weeks.byCost ? money(w.cost) : weekly(w.percent)}
              </span>
              <span class="track" aria-hidden="true">
                {#if w.height > 0}
                  <span class="bar" class:estimated={w.estimated} style:height="max(2px, {w.height}%)"></span>
                {/if}
              </span>
              <span class="when">{day(w.starts)}</span>
            </a>
          </li>
        {/each}
      </ol>
      <p class="note">{t(weeks.byCost ? "project-weeks-by-cost" : "project-weeks-note")}</p>
    {/if}
  </Card>

  <Card title={t("project-branches")}>
    {#if branches && hasBranches(branches)}
      <table class="branches">
        <thead>
          <tr>
            <th scope="col">{t("project-branch")}</th>
            <th scope="col" class="num">{t("projects-col-sessions")}</th>
            <th scope="col" class="num" title={t("main-cost-tip")}>{t("main-cost")}</th>
            <th scope="col" class="num">{t("sessions-col-tokens")}</th>
            <th scope="col" class="num">{t("projects-col-last")}</th>
          </tr>
        </thead>
        <tbody>
          {#each branches.rows as r (r.branch)}
            {@render branchRow(r)}
          {/each}
          {#if branches.other}
            {@const o = branches.other}
            <tr class="other">
              <th scope="row">{t("project-branches-other", { n: o.branches })}</th>
              <td class="num readout">{o.sessions}</td>
              <td class="num readout">{money(o.cost)}</td>
              <td class="num readout">{count(o.tokens)}</td>
              <td class="num readout">{t("value-none")}</td>
            </tr>
          {/if}
          {#if branches.no_branch}
            {@render branchRow(branches.no_branch)}
          {/if}
        </tbody>
      </table>
      <p class="note">{t("project-branches-note")}</p>
    {:else if branches}
      <p class="note">{t("project-branches-empty")}</p>
    {:else if sideFailed}
      <p class="note">{t("project-side-failed")}</p>
    {:else}
      <div class="rows-placeholder">
        {#each [0, 1, 2] as i (i)}<Skeleton width="100%" height="20px" />{/each}
      </div>
    {/if}
  </Card>

  <div class="pair">
    <Card title={t("overview-models")}>
      {#if models.length === 0}
        <p class="note">{t("project-models-empty")}</p>
      {:else}
        <BarList items={models} label={t("overview-models")} />
      {/if}
    </Card>

    <!-- The detail always reads them; only list rows come without (ADR-078). -->
    {#if p.tokens}
      <Card title={t("session-tokens")}>
        <TokenBreakdown tokens={p.tokens} />
      </Card>
    {/if}
  </div>

  <!-- Full width: session titles are long (Step 18h). -->
  <div class="pair">
    <Card title={t("project-top")}>
      {#if detail.top_sessions.length === 0}
        <p class="note">{t("project-top-empty")}</p>
      {:else}
        <ol class="top">
          {#each detail.top_sessions as s (s.id)}
            {@const impact = impactOf(s)}
            <li>
              <a class="title" class:fallback={s.name.fallback} href={hrefFor("sessions", String(s.id))} title={s.name.text}>
                {s.name.text}
              </a>
              <span class="readout dim" class:faint={impact?.dim} title={impact?.dim ? t("main-dim-tip") : undefined}>
                {impact
                  ? percentText(impact.percent, impact.kind === "weekly" || (s.impact_basis?.approx ?? true))
                  : t("value-none")}<Stale on={impact != null && (s.impact_basis?.stale ?? false)} />
              </span>
              <span class="readout">{money(s.cost)}</span>
              <span class="readout dim">{t("overview-count", countOf(s.tokens.input + s.tokens.output + s.tokens.cache_read + s.tokens.cache_write))}</span>
            </li>
          {/each}
        </ol>
      {/if}
    </Card>
  </div>

  <section class="sessions" aria-label={t("project-sessions")}>
    <h3>{t("project-sessions")}</h3>
    <div class="list">
      <SessionList
        {query}
        locked={p.id}
        base={{ route: "projects", param: String(p.id) }}
        preset={presetSessions}
        hideRange
      />
    </div>
  </section>
{/if}

<style>
  .head {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  h2 {
    margin: 0;
    font: var(--type-title);
    color: var(--text-1);
    overflow-wrap: anywhere;
  }
  .where {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--space-1) var(--space-3);
    margin: 0;
  }
  .path {
    font: var(--type-caption);
    font-family: var(--font-mono);
    color: var(--text-2);
    overflow-wrap: anywhere;
  }
  .range {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-3);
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
  .seen {
    font: var(--type-caption);
    color: var(--text-2);
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--space-1) var(--space-3);
  }
  .dot {
    display: inline-block;
    width: 8px;
    height: 8px;
    margin-inline-end: var(--space-2);
    border-radius: 50%;
    background: var(--signal-ok);
    vertical-align: middle;
  }
  .stats {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-5);
    margin: var(--space-2) 0 0;
  }
  .stats dt {
    font: var(--type-caption);
    color: var(--text-2);
  }
  .stats dd {
    margin: 0;
    font: var(--type-title);
    font-family: var(--font-mono);
    color: var(--text-1);
  }
  .stats dd.dim {
    color: var(--text-2);
  }
  .note {
    margin: var(--space-2) 0 0;
    font: var(--type-caption);
    color: var(--text-2);
  }
  .weeks {
    display: grid;
    grid-template-columns: repeat(var(--weeks, 8), minmax(0, 1fr));
    gap: var(--space-3);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .weeks li {
    min-width: 0;
  }
  .weeks a {
    display: flex;
    flex-direction: column;
    align-items: stretch;
    gap: var(--space-1);
    padding-block: var(--space-1);
    border-radius: var(--radius-control);
    color: var(--text-1);
    text-decoration: none;
  }
  .weeks a:hover {
    background: var(--surface-1);
  }
  .weeks a:hover .when {
    color: var(--text-1);
    text-decoration: underline;
  }
  .weeks .value {
    text-align: center;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .track {
    display: flex;
    align-items: flex-end;
    justify-content: center;
    height: 96px;
    border-bottom: 1px solid var(--stroke);
  }
  .bar {
    width: min(100%, 28px);
    border-radius: 3px 3px 0 0;
    background: var(--series-2);
  }
  .bar.estimated {
    background: transparent;
    border: 1px dashed var(--series-2);
    border-bottom: 0;
  }
  .when {
    text-align: center;
    font: var(--type-caption);
    color: var(--text-2);
    white-space: nowrap;
  }
  .readout {
    font-size: 12px;
    font-family: var(--font-mono);
  }
  .dim {
    color: var(--text-2);
  }
  /* Each card is as tall as its own content (Step 18j): stretched to its neighbour, the
     shorter one showed an empty lower half. */
  .pair {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(320px, 1fr));
    align-items: start;
    gap: var(--space-4);
  }
  /* One grid for the whole list, so the number columns line up across rows. */
  .top {
    margin: 0;
    padding: 0;
    list-style: none;
    display: grid;
    grid-template-columns: minmax(0, 1fr) max-content max-content max-content;
    gap: var(--space-2) var(--space-3);
    align-items: baseline;
    font: var(--type-body);
  }
  .top li {
    display: contents;
  }
  .top .readout {
    text-align: right;
  }
  .title {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--text-1);
    text-decoration: none;
  }
  .title:hover {
    text-decoration: underline;
  }
  .fallback {
    color: var(--text-2);
  }
  .activity-placeholder,
  .rows-placeholder {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  .branches {
    width: 100%;
    border-collapse: collapse;
    font: var(--type-body);
  }
  .branches th,
  .branches td {
    padding: var(--space-1) var(--space-2);
    text-align: start;
    border-bottom: 1px solid color-mix(in oklch, var(--stroke) 60%, transparent);
    vertical-align: baseline;
  }
  .branches thead th {
    font: var(--type-caption);
    color: var(--text-2);
  }
  /* The branch takes the spare width; the numbers sit together at the row's end (Step 18j). */
  .branches th:first-child {
    width: 100%;
    max-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .branches th:not(:first-child),
  .branches td {
    white-space: nowrap;
    padding-inline-start: var(--space-5);
  }
  .branches tbody th {
    font-weight: 400;
  }
  .branches .num {
    text-align: end;
  }
  .branch {
    color: var(--text-1);
    text-decoration: none;
    border-radius: 2px;
  }
  .branch:hover {
    text-decoration: underline;
  }
  .branch:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
  }
  .branch.none,
  .other th {
    color: var(--text-2);
  }
  tr.chosen {
    background: color-mix(in oklab, var(--accent) 10%, transparent);
  }
  tr.chosen .branch {
    font-weight: 600;
  }
  .sessions h3 {
    margin: 0 0 var(--space-2);
    font: var(--type-title);
    color: var(--text-1);
  }
  .list {
    display: flex;
    flex-direction: column;
    height: 520px;
  }
  .error {
    padding: var(--space-2) var(--space-3);
    border-left: 2px solid var(--signal-crit);
    background: var(--surface-1);
    border-radius: var(--radius-control);
  }
  /* Low confidence (`basis.dim`): fainter than the secondary text around it. */
  .faint {
    opacity: 0.6;
  }
</style>
