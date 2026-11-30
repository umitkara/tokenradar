<!--
  One session (Step 16a), `#sessions/<id>`: what it was, what it cost over time, how much of each
  limit window it took, its subagents, the cache and where it ran. Everything comes from
  `get_session`; this lays it out. No conversation content anywhere: names are titles, folders
  come from the database.

  - Refreshes from usage events while visible (at most every 10 s), so a running session grows.
  - "Open folder" asks the backend, which only opens folders the database lists for this
    session (`open_session_dir`).
  - Step 18h (ADR-078): start and last activity under the title, the session id with "copy id"
    and "copy resume command" (`claude --resume <id>`: the id only, the tooltip says to run it
    in the session's folder), the token breakdown, cost and tokens per model, subagent times,
    and when each folder and effort level was first and last seen.
  - Step 18k (ADR-081): an action row under the title ("Resume" as a button; open in terminal,
    open folder and the copies as text buttons; the action code loads on first click), active
    time with first to last activity in its tooltip, requests and cost per request, thinking
    inside the output, and requests per model.
  - Step 18l (ADR-083): the chart adds the main session's context with its compactions and a
    subagent strip (`StoryChart`, loaded on demand behind a placeholder of the same height); a
    click on a subagent scrolls to its row here and marks it. "Compactions" joins the readings.
-->
<script lang="ts">
import { onMount, untrack } from "svelte";
import Button from "../../../lib/components/Button.svelte";
import Card from "../../../lib/components/Card.svelte";
import { limitName } from "../../../lib/components/limit";
import Skeleton from "../../../lib/components/Skeleton.svelte";
import Tooltip from "../../../lib/components/Tooltip.svelte";
import { dur } from "../../../lib/i18n/format";
import { locale, percentText, t } from "../../../lib/i18n/i18n.svelte";
import {
  type CoreEvent,
  commands,
  type ImpactRow,
  type SessionDetail,
} from "../../../lib/ipc/bindings";
import { inTauri } from "../../../lib/ipc/runtime";
import { usd } from "../../panel/detail";
import ActionStatus from "../ActionStatus.svelte";
import type { ActionId, Outcome, SessionTarget } from "../actions";
import BackLink from "../BackLink.svelte";
import { basisStyle, peakStyle } from "../basis";
import LoadError from "../LoadError.svelte";
import { createLive } from "../live.svelte";
import { setItemName } from "../nav.svelte";
import { countOf } from "../overview/view";
import { hrefFor } from "../router";
import Stale from "../Stale.svelte";
import TokenBreakdown from "../TokenBreakdown.svelte";
import Badge from "./Badge.svelte";
import { listMemory } from "./filter";
import {
  costChart,
  durationOf,
  impactRows,
  modelLabel,
  realModelRows,
  realModels,
  resumeCommand,
  storyLayout,
  usedLanes,
  windowBands,
} from "./view";

interface Props {
  id: number;
  /** Synthetic data for the gallery; skips the backend. */
  preset?: SessionDetail | null;
}

let { id, preset = null }: Props = $props();

// The gallery's preset is read once: it never changes for a mounted detail.
let detail = $state<SessionDetail | null>(untrack(() => preset));
let loaded = $state(untrack(() => preset) != null || !inTauri());
let failed = $state(false);
let dirError = $state<{ path: string; message: string } | null>(null);

const RELEVANT = new Set<CoreEvent["type"]>(["usage_appended", "calibration_updated"]);

const chart = $derived(detail ? costChart(detail.timeline, detail.bucket_ms) : null);
const bands = $derived(detail ? windowBands(detail.impact) : []);
const impact = $derived(detail ? impactRows(detail.impact) : []);
const backHref = $derived(hrefFor("sessions", null, listMemory.query));
/** The chart's height, also the placeholder's while its code loads. */
const storyHeight = $derived(storyLayout(usedLanes(detail?.subagents ?? [])).height);
// The chart's code loads with the first detail (Step 18l); the sessions list does not carry it.
const story = import("./StoryChart.svelte");

/** The subagent a click on the chart marked; its row scrolls into view. */
let marked = $state<number | null>(null);

function markSubagent(agent: number) {
  marked = agent;
  const row = document.getElementById(`subagent-${agent}`);
  if (!row) return;
  const smooth = !matchMedia("(prefers-reduced-motion: reduce)").matches;
  row.scrollIntoView({ block: "nearest", behavior: smooth ? "smooth" : "auto" });
  row.focus({ preventScroll: true });
}

// A page opened from here says "Back to <name>".
$effect(() => {
  setItemName(detail?.session.name.text ?? null);
});

// Live only while the session runs; the title row's refresh works always.
const live = createLive({
  relevant: RELEVANT,
  header: true,
  active: () => detail?.session.live === true,
  load: async () => {
    const result = await commands.getSession(id);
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

onMount(() => {
  if (preset) return;
  const stop = live.start();
  void live.run();
  return stop;
});

function money(micro: number): string {
  return t("sessions-usd", { usd: usd(micro) });
}

function count(n: number): string {
  return t("overview-count", countOf(n));
}

const share = percentText;

/** A moment as the page writes it: day and time. */
function when(ms: number | null): string {
  if (ms == null) return t("value-none");
  return new Date(ms).toLocaleString(locale(), { dateStyle: "medium", timeStyle: "short" });
}

/** First and last seen, for a folder or an effort level. */
function seen(first: number, last: number): string {
  return t("session-seen", { first: when(first), last: when(last) });
}

function hitText(r: ImpactRow): string {
  if (r.hit_limit == null) return t("session-impact-unknown");
  return r.hit_limit ? t("session-impact-yes") : t("session-impact-no");
}

let outcome = $state<Outcome | null>(null);
let busy = $state(false);

function target(d: SessionDetail): SessionTarget {
  const s = d.session;
  return {
    kind: "session",
    id: s.id,
    uuid: s.uuid,
    name: s.name.text,
    running: s.live,
    deleted: s.transcript_deleted,
    project: s.project?.id ?? null,
    inProject: false,
  };
}

/** Runs an action; its code loads on the first click (Step 18k). */
async function act(action: ActionId) {
  if (!detail || busy) return;
  busy = true;
  outcome = null;
  try {
    const { runAction } = await import("../actions");
    outcome = await runAction(target(detail), action);
  } finally {
    busy = false;
  }
}

async function openDir(path: string) {
  dirError = null;
  if (!inTauri()) return;
  const result = await commands.openSessionDir(id, path);
  if (result.status === "error") {
    dirError = {
      path,
      message: result.error === "missing" ? t("session-dir-missing") : t("session-dir-failed"),
    };
  }
}
</script>

<BackLink href={backHref} label="session-back" self={hrefFor("sessions", String(id))} />

{#if !loaded}
  <Card><Skeleton width="100%" height="120px" /></Card>
  <Card><Skeleton width="100%" height="{storyHeight}px" /></Card>
{:else if failed}
  <LoadError onretry={() => void live.run()} />
{:else if !detail}
  <p class="error" role="alert">{t("session-not-found")}</p>
{:else}
  {@const s = detail.session}
  {@const tokens = s.tokens.input + s.tokens.output + s.tokens.cache_read + s.tokens.cache_write}
  {@const duration = durationOf(s)}
  {@const block = s.live ? "action-refused-running" : s.transcript_deleted ? "action-refused-transcript-deleted" : null}
  <header class="head">
    <h2 class:fallback={s.name.fallback}>
      {#if s.live}<span class="dot" title={t("sessions-running")}></span>{/if}
      {s.name.text}
    </h2>
    <div class="badges">
      {#if s.project}
        <a class="badge-link" href={hrefFor("projects", String(s.project.id))} title={t("session-open-project")}>
          <Badge tone="accent">{s.project.name}</Badge>
        </a>
      {/if}
      {#each realModels(s.models) as m (m)}<Badge>{modelLabel(m)}</Badge>{/each}
      {#each detail.efforts as e (e.level)}
        <span title={seen(e.first_ts, e.last_ts)}><Badge>{t("session-effort", { level: e.level })}</Badge></span>
      {/each}
      {#if detail.fast}
        <Tooltip text={t("session-fast-tip")}>
          <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
          <span tabindex="0"><Badge>{t("session-fast")}</Badge></span>
        </Tooltip>
      {/if}
      {#if s.transcript_deleted}
        <Tooltip text={t("sessions-deleted-tip")}>
          <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
          <span tabindex="0"><Badge tone="muted">{t("sessions-deleted")}</Badge></span>
        </Tooltip>
      {/if}
    </div>
    <p class="times">
      <span>{t("session-started", { at: when(s.first_ts) })}</span>
      <span aria-hidden="true">·</span>
      <span>{t("session-last", { at: when(s.last_ts) })}</span>
    </p>
    <p class="ident"><code title={t("session-id")}>{s.uuid}</code></p>
    <div class="actions">
      <span title={t(block ?? "action-resume-tip")}>
        <Button variant="primary" disabled={block != null || busy} onclick={() => void act("resume")}>
          {t("action-resume")}
        </Button>
      </span>
      <button type="button" class="link" title={t("action-terminal-session-tip")} onclick={() => void act("terminal")}>{t("action-terminal")}</button>
      <button type="button" class="link" onclick={() => void act("folder")}>{t("session-open-dir")}</button>
      <button type="button" class="link" onclick={() => void act("copy-id")}>{t("session-copy-id")}</button>
      <button
        type="button"
        class="link"
        title={t("session-copy-resume-tip", { command: resumeCommand(s.uuid) })}
        onclick={() => void act("copy-resume")}
      >{t("session-copy-resume")}</button>
      <ActionStatus {outcome} />
    </div>
    <dl class="stats">
      <div><dt title={t("main-cost-tip")}>{t("main-cost")}</dt><dd class="readout">{money(s.cost)}</dd></div>
      <div><dt>{t("session-tokens")}</dt><dd class="readout">{count(tokens)}</dd></div>
      <div>
        <dt title={t("sessions-active-tip")}>{t("sessions-col-duration")}</dt>
        <dd
          class="readout"
          title={t("sessions-active-row-tip", { span: duration != null ? dur(locale(), duration) : t("value-none") })}
        >{dur(locale(), s.active_ms)}</dd>
      </div>
      <div>
        <dt title={t("session-requests-tip")}>{t("session-requests")}</dt>
        <dd class="readout">{count(s.requests)}</dd>
      </div>
      <div>
        <dt>{t("session-per-request")}</dt>
        <dd class="readout">{s.requests > 0 ? money(Math.round(s.cost / s.requests)) : t("value-none")}</dd>
      </div>
      <div><dt>{t("sessions-col-subagents")}</dt><dd class="readout">{s.subagents}</dd></div>
      <div>
        <dt title={t("session-compacts-tip")}>{t("session-compacts")}</dt>
        <dd class="readout">{detail.compacts.length}</dd>
      </div>
    </dl>
  </header>

  <Card title={t("session-chart")}>
    {#if chart && chart.xs.length > 0}
      {#await story}
        <Skeleton width="100%" height="{storyHeight}px" />
      {:then { default: StoryChart }}
        <StoryChart
          {chart}
          {bands}
          context={detail.context}
          coverage={detail.context_coverage}
          compacts={detail.compacts}
          subagents={detail.subagents}
          unplaced={detail.subagents_unplaced}
          onsubagent={markSubagent}
        />
      {/await}
      <p class="note">
        {t("session-chart-bucket", { ms: detail.bucket_ms })}{#if detail.context_coverage === "partial"}
          {" "}{t("session-chart-context-partial")}{/if}
      </p>
    {:else}
      <p class="note">{t("session-chart-empty")}</p>
    {/if}
  </Card>

  <Card title={t("session-impact")}>
    {#if impact.length === 0}
      <p class="note">{t("session-impact-empty")}</p>
    {:else}
      <table>
        <thead>
          <tr>
            <th scope="col">{t("session-impact-window")}</th>
            <th scope="col" class="num">{t("session-impact-share")}</th>
            <th scope="col" class="num">{t("session-impact-peak")}</th>
            <th scope="col">{t("session-impact-hit")}</th>
          </tr>
        </thead>
        <tbody>
          {#each impact as r (r.window_id)}
            {@const style = basisStyle(r.basis)}
            {@const peak = peakStyle(r)}
            <tr class:weekly={r.kind !== "session"}>
              <th scope="row">
                <a class="window" href={hrefFor("windows", String(r.window_id))}>{limitName(r)}</a>
                <span class="when">{new Date(r.starts_at).toLocaleString(locale(), { dateStyle: "medium", timeStyle: "short" })}</span>
              </th>
              <td class="num readout" class:dim={style.dim}>
                {share(r.percent, style.approx)}<Stale on={style.stale && r.percent != null} />
                <span class="readout">· {money(r.cost)}</span>
              </td>
              <td class="num readout" class:dim={peak.dim}>{share(r.peak_percent, peak.approx)}<Stale on={peak.stale} /></td>
              <td title={r.estimated ? t("session-impact-estimated") : undefined}>{hitText(r)}</td>
            </tr>
          {/each}
        </tbody>
      </table>
      <p class="note">{t("session-impact-note")}</p>
    {/if}
  </Card>

  <div class="pair">
    <Card title={t("session-tokens")}>
      <TokenBreakdown tokens={s.tokens} thinking={detail.thinking} />
    </Card>
    <Card title={t("session-models")}>
      {#if realModelRows(detail.by_model).length === 0}
        <p class="note">{t("project-models-empty")}</p>
      {:else}
        <table>
          <thead>
            <tr>
              <th scope="col">{t("session-model")}</th>
              <th scope="col" class="num" title={t("main-cost-tip")}>{t("main-cost")}</th>
              <th scope="col" class="num">{t("sessions-col-tokens")}</th>
              <th scope="col" class="num" title={t("session-requests-tip")}>{t("session-requests")}</th>
            </tr>
          </thead>
          <tbody>
            {#each realModelRows(detail.by_model) as m (m.model)}
              <tr>
                <th scope="row">{modelLabel(m.model)}</th>
                <td class="num readout">{money(m.cost)}</td>
                <td class="num readout">{count(m.tokens)}</td>
                <td class="num readout">{count(m.requests)}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      {/if}
    </Card>
  </div>

  <div class="pair">
    <Card title={t("session-subagents")}>
      {#if detail.subagents.length === 0}
        <p class="note">{t("session-subagents-empty")}</p>
      {:else}
        <ul class="tree">
          {#each detail.subagents as a (a.id)}
            {@const at = a.tokens.input + a.tokens.output + a.tokens.cache_read + a.tokens.cache_write}
            {@const span = durationOf(a)}
            <li id="subagent-{a.id}" tabindex="-1" class:marked={marked === a.id}>
              <span class="name" class:fallback={!a.title}>{a.title ?? t("session-subagent-untitled")}</span>
              <span class="models">{a.models.map(modelLabel).join(", ")}</span>
              <span class="readout">{count(at)}</span>
              <span class="readout">{money(a.cost)}</span>
              <span
                class="time"
                title={a.first_ts != null ? t("sessions-times-tip", { start: when(a.first_ts), end: when(a.last_ts) }) : undefined}
              >
                {a.first_ts != null
                  ? new Date(a.first_ts).toLocaleTimeString(locale(), { timeStyle: "short" })
                  : t("value-none")}{span != null ? ` · ${dur(locale(), span)}` : ""}
              </span>
            </li>
          {/each}
        </ul>
      {/if}
    </Card>

    <Card title={t("session-cache")}>
      <dl class="facts">
        <div>
          <dt>{t("session-cache-hit")}</dt>
          <dd class="readout">
            {detail.cache.hit_ratio != null ? share(detail.cache.hit_ratio * 100, false) : t("value-none")}
          </dd>
        </div>
        <div><dt>{t("session-cache-write-5m")}</dt><dd class="readout">{count(detail.cache.write_5m)}</dd></div>
        <div><dt>{t("session-cache-write-1h")}</dt><dd class="readout">{count(detail.cache.write_1h)}</dd></div>
        <div>
          <dt>{t("session-cache-savings")}</dt>
          <dd class="readout" title={t("session-cache-savings-tip")}>
            {t("session-cache-savings-value", { usd: usd(detail.cache.savings) })}
          </dd>
        </div>
      </dl>
    </Card>
  </div>

  <Card title={t("session-meta")}>
    <dl class="facts">
      <div><dt>{t("session-branch")}</dt><dd>{detail.git_branch ?? t("value-none")}</dd></div>
      <div><dt>{t("session-version")}</dt><dd>{detail.cc_version ?? t("value-none")}</dd></div>
      <div><dt>{t("session-entrypoint")}</dt><dd>{detail.entrypoint ?? t("value-none")}</dd></div>
      <div class="dirs">
        <dt>{t("session-efforts")}</dt>
        <dd>
          {#if detail.efforts.length === 0}
            {t("value-none")}
          {:else}
            <ul>
              {#each detail.efforts as e (e.level)}
                <li>
                  <span>{t("session-effort", { level: e.level })}</span>
                  <span class="seen">{seen(e.first_ts, e.last_ts)}</span>
                </li>
              {/each}
            </ul>
          {/if}
        </dd>
      </div>
      <div class="dirs">
        <dt>{t("session-dirs")}</dt>
        <dd>
          {#if detail.cwds.length === 0}
            {t("session-dirs-none")}
          {:else}
            <ul>
              {#each detail.cwds as cwd (cwd.path)}
                <li>
                  <code title={cwd.path}>{cwd.path}</code>
                  <span class="seen">{seen(cwd.first_ts, cwd.last_ts)}</span>
                  <button type="button" class="link" onclick={() => openDir(cwd.path)}>
                    {t("session-open-dir")}
                  </button>
                  {#if dirError?.path === cwd.path}
                    <span class="dir-error" role="status">{dirError.message}</span>
                  {/if}
                </li>
              {/each}
            </ul>
          {/if}
        </dd>
      </div>
    </dl>
  </Card>
{/if}

<style>
  .badge-link {
    display: inline-flex;
    border-radius: var(--radius-control);
    text-decoration: none;
  }
  .badge-link:hover :global(.badge) {
    color: var(--text-1);
    text-decoration: underline;
  }
  .badge-link:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
  }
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
  .fallback {
    color: var(--text-2);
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
  .badges {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
  }
  .times,
  .ident {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--space-1) var(--space-2);
    margin: 0;
    font: var(--type-caption);
    color: var(--text-2);
  }
  .ident code {
    color: var(--text-1);
  }
  /* Step 18k: "Resume" as the one filled button, the other actions as text buttons. */
  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-3);
  }
  .seen,
  .time {
    font: var(--type-caption);
    color: var(--text-2);
    white-space: nowrap;
  }
  .stats {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-5);
    margin: var(--space-2) 0 0;
  }
  .stats dt,
  .facts dt {
    font: var(--type-caption);
    color: var(--text-2);
  }
  .stats dd {
    margin: 0;
    font: var(--type-title);
    font-family: var(--font-mono);
    color: var(--text-1);
  }
  .note {
    margin: var(--space-2) 0 0;
    font: var(--type-caption);
    color: var(--text-2);
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font: var(--type-body);
  }
  th,
  td {
    padding: var(--space-2) var(--space-2);
    text-align: start;
    border-bottom: 1px solid color-mix(in oklch, var(--stroke) 60%, transparent);
    vertical-align: baseline;
  }
  thead th {
    font: var(--type-caption);
    color: var(--text-2);
  }
  /* Step 18j: the name column takes the spare width; the value columns are as wide as their
     text and sit together at the row's end, instead of spreading over the card. */
  th:first-child {
    width: 100%;
  }
  th:not(:first-child),
  td {
    white-space: nowrap;
    padding-inline-start: var(--space-5);
  }
  tbody th {
    font-weight: 400;
  }
  .num {
    text-align: end;
  }
  /* A row link like every other: text color, underlined on hover. */
  .window {
    color: var(--text-1);
    text-decoration: none;
  }
  .window:hover {
    text-decoration: underline;
  }
  .when {
    margin-inline-start: var(--space-2);
    font: var(--type-caption);
    color: var(--text-2);
  }
  tr.weekly .window {
    font-weight: 600;
  }
  .dim {
    color: var(--text-3);
  }
  /* Each card is as tall as its own content (Step 18j): stretched to its neighbour, the
     shorter one showed an empty lower half. */
  .pair {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(320px, 1fr));
    align-items: start;
    gap: var(--space-4);
  }
  .tree {
    margin: 0;
    padding: 0;
    list-style: none;
    display: flex;
    flex-direction: column;
  }
  .tree li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto auto auto;
    align-items: baseline;
    gap: var(--space-3);
    padding: var(--space-1) 0 var(--space-1) var(--space-4);
    border-left: 1px solid var(--stroke);
    font: var(--type-body);
  }
  /* The row a click on the chart's subagent strip pointed at (Step 18l). */
  .tree li.marked {
    border-left-color: var(--accent);
    background: color-mix(in oklab, var(--accent) 10%, transparent);
  }
  .tree li:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: -2px;
  }
  .tree .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .tree .models {
    font: var(--type-caption);
    color: var(--text-2);
  }
  .facts {
    display: grid;
    grid-template-columns: max-content 1fr;
    gap: var(--space-2) var(--space-4);
    margin: 0;
  }
  .facts div {
    display: contents;
  }
  .facts dd {
    margin: 0;
    color: var(--text-1);
    min-width: 0;
  }
  .dirs ul {
    margin: 0;
    padding: 0;
    list-style: none;
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }
  .dirs li {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--space-2);
  }
  code {
    font: var(--type-caption);
    font-family: var(--font-mono);
    overflow-wrap: anywhere;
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
  .dir-error {
    font: var(--type-caption);
    color: var(--text-2);
  }
  .error {
    padding: var(--space-2) var(--space-3);
    border-left: 2px solid var(--signal-crit);
    background: var(--surface-1);
    border-radius: var(--radius-control);
  }
</style>
