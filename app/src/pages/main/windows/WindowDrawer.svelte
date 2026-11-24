<!--
  One window at `#windows/<id>` (Step 17a), as a modal side drawer over the page. Escape or
  "Close" goes back where it was opened from (Step 18e), else to the list with its filters.

  - Weekly summary (Step 18g-b): a closed weekly window's summary first, stored or recomputed,
    with the toast's lines (a summary toast opens this drawer).
  - Usage: the measured readings (none for an estimated window, and the note says so).
  - Session contributions: the four largest sessions and the rest, stacked, each share spread
    over time like its cost (`≈`). The share table under it is the same data as text, with
    links to the sessions; "Other" (claude.ai, Desktop) is a separate row because it has no
    time profile.
  - Notifications fired for this window, from the 30-day notification log.
  - Live while open (Step 18f): reloads on new usage, at most every 10 s, with its own
    "Refreshed" row and retry. Low-confidence shares are faint, stale ones marked, and "Other"
    carries the same notes as the overview (suspect, above the breakdown, the breakdown itself).
  - Step 18i (ADR-079): "Previous" and "Next" (← and →) step to the same limit's neighbouring
    windows in place, keeping the old window on screen until the new one arrives; a sentence
    names what made the peak (`≈`, from attribution, never for an estimated window); "Export…"
    writes this window's shares. The action row stays at the drawer's foot, so loading moves
    nothing under it.
-->
<script lang="ts">
import { onMount, untrack } from "svelte";
import Chart from "../../../lib/chart/Chart.svelte";
import type { ChartModel } from "../../../lib/chart/model";
import Skeleton from "../../../lib/components/Skeleton.svelte";
import { clock as clockText, estimateDigits, num } from "../../../lib/i18n/format";
import { hour12, locale, percentText, t } from "../../../lib/i18n/i18n.svelte";
import {
  type CoreEvent,
  commands,
  type LimitKind,
  type PeakCause,
  type Scope,
  type WeeklySummary,
  type WindowDetail,
} from "../../../lib/ipc/bindings";
import { inTauri } from "../../../lib/ipc/runtime";
import { usd } from "../../panel/detail";
import { basisStyle, peakStyle } from "../basis";
import ExportButton from "../ExportButton.svelte";
import Freshness from "../Freshness.svelte";
import LoadError from "../LoadError.svelte";
import { createLive } from "../live.svelte";
import { nav } from "../nav.svelte";
import { hrefFor } from "../router";
import Stale from "../Stale.svelte";
import { middleEllipsis } from "../sessions/view";
import { type DigestCardComponent, isLastWeek, loadDigestCard } from "./lazyDigest";
import { contribColor, contribSeries, nearestIndex, stackMax, stackPaths } from "./view";

interface Props {
  id: number;
  /** The list's query text, for "Close". */
  query: string;
  /** Synthetic data for the gallery; skips the backend. */
  preset?: WindowDetail | null;
  /** The gallery's summary for `preset`. */
  presetDigest?: WeeklySummary | null;
  /** In the page flow, not modal (the gallery). */
  inline?: boolean;
}

let { id, query, preset = null, presetDigest = null, inline = false }: Props = $props();

const W = 600;
const H = 160;
let dialog: HTMLDialogElement;
let detail = $state<WindowDetail | null>(null);
let loaded = $state(false);
let hover = $state<number | null>(null);
let digest = $state<WeeklySummary | null>(null);
/** The id `detail` belongs to: a step to a neighbour keeps the old one until the new arrives. */
let shownId = $state<number | null>(null);
let DigestCard = $state<DigestCardComponent | null>(null);

/** Only a closed weekly window (the whole-account limit) has a summary. */
function summarized(d: WindowDetail | null): boolean {
  const w = d?.window;
  return w != null && w.kind === "weekly_all" && w.scope == null && !w.open;
}

async function loadDigest(summary: WeeklySummary | null) {
  if (!summary) return;
  try {
    DigestCard = await loadDigestCard();
    digest = summary;
  } catch {
    // The summary is extra: the drawer shows the rest without it.
  }
}

const live = createLive({
  relevant: new Set<CoreEvent["type"]>([
    "usage_appended",
    "limits_updated",
    "calibration_updated",
    "calibration_suspect",
  ]),
  load: async () => {
    const asked = id;
    const r = await commands.getWindow(asked);
    if (asked !== id) return undefined;
    if (shownId !== asked) digest = null;
    if (r.status === "ok" && summarized(r.data) && !digest) {
      // Its code and data before the first paint, so the summary does not push the rest down.
      const g = await commands.getDigest(id);
      if (g.status === "ok") await loadDigest(g.data);
    }
    if (asked !== id) return undefined;
    loaded = true;
    if (r.status !== "ok") return null;
    detail = r.data;
    shownId = asked;
    hover = null;
    return r.data?.generated_at ?? null;
  },
});

// A step to a neighbour (the drawer stays open): load the new window; the first load is onMount's.
let seenId: number | null = null;
$effect(() => {
  const asked = id;
  untrack(() => {
    if (seenId != null && seenId !== asked && !preset && inTauri()) void live.run();
    seenId = asked;
  });
});

/** Steps to the same limit's older (`previous`) or newer window, if there is one. */
function step(to: "previous" | "next") {
  const target = detail?.[to];
  if (target == null || inline) return;
  location.hash = hrefFor("windows", String(target), query);
}

function onkeydown(e: KeyboardEvent) {
  if (e.defaultPrevented || e.altKey || e.ctrlKey || e.metaKey || e.shiftKey) return;
  // Keys that belong to a control, or to the export dialog opened over the drawer.
  const el = e.target as HTMLElement | null;
  if (el?.closest("input, textarea, select, [contenteditable], dialog dialog")) return;
  if (el?.closest("dialog") !== dialog) return;
  if (e.key === "ArrowLeft" && detail?.previous != null) {
    e.preventDefault();
    step("previous");
  } else if (e.key === "ArrowRight" && detail?.next != null) {
    e.preventDefault();
    step("next");
  }
}

/** "orbit-api took ≈35 % of this window's use; the 3 largest sessions together ≈76 %." */
/** `≈` points as the share table rounds them (`estimateDigits`), without the percent sign. */
function pointsText(v: number): string {
  const r = Math.round(estimateDigits(v) * 10) / 10;
  return num(locale(), r, r % 1 !== 0 ? 1 : 0);
}

function causeText(c: PeakCause): string {
  return t("window-cause", {
    name: middleEllipsis(c.name.text, 60),
    points: c.top_points == null ? "" : pointsText(c.top_points),
    top: value(c.top_share, true),
    all: value(c.sessions_share, true),
    sessions: c.sessions,
    unit: c.top_points == null ? "cost" : c.unit,
  });
}

onMount(() => {
  if (inline) dialog.show();
  else dialog.showModal();
  if (preset) {
    detail = preset;
    void loadDigest(presetDigest);
    loaded = true;
    live.state.at = preset.generated_at;
    return;
  }
  if (!inTauri()) {
    loaded = true;
    return;
  }
  const stop = live.start();
  void live.run();
  return stop;
});

// Closing returns to the page the drawer was opened from (a session, a project, the overview,
// Step 18e); opened by a link from outside the app, to the windows list with its filters.
function close() {
  if (inline) return;
  const self = hrefFor("windows", String(id));
  const from = nav.from;
  location.hash =
    from && from.href !== self && from.route !== "settings"
      ? from.href
      : hrefFor("windows", null, query);
}

function money(micro: number): string {
  return t("sessions-usd", { usd: usd(micro) });
}

const value = percentText;

function when(ms: number): string {
  return new Date(ms).toLocaleString(locale(), {
    weekday: "short",
    day: "numeric",
    month: "short",
    hour: "2-digit",
    minute: "2-digit",
    hour12: hour12(),
  });
}

function limitName(kind: LimitKind, scope: Scope | null): string {
  if (kind === "session") return t("limit-five-hour");
  if (scope) return t("limit-weekly-scoped", { name: scope.model ?? scope.surface ?? "" });
  return t("limit-weekly");
}

const model = $derived.by((): ChartModel | null => {
  if (!detail || detail.points.length === 0) return null;
  const w = detail.window;
  return {
    from: w.starts_at,
    to: w.resets_at,
    yMax: 100,
    lines: [
      {
        id: "window",
        label: limitName(w.kind, w.scope),
        tone: w.kind === "session" ? "primary" : "secondary",
        points: detail.points.flatMap((p) =>
          p.percent == null ? [] : [{ at: p.at, value: p.percent }],
        ),
      },
    ],
    bands: [],
    thresholds: [75, 90],
  };
});

const stack = $derived(detail ? contribSeries(detail.contrib.series.map((s) => s.values)) : []);
const top = $derived(stackMax(stack));
const paths = $derived(stackPaths(stack, W, H, top));
const percentUnit = $derived(detail?.contrib.unit === "percent");

function contribValue(v: number): string {
  return percentUnit ? value(v, true) : money(v);
}

function seriesName(i: number): string {
  const s = detail?.contrib.series[i];
  if (!s) return "";
  return s.session_id == null ? t("window-contrib-rest") : (s.name?.text ?? "");
}

function onmove(e: PointerEvent) {
  const box = (e.currentTarget as SVGElement).getBoundingClientRect();
  hover = nearestIndex(
    (e.clientX - box.left) / Math.max(1, box.width),
    detail?.contrib.at.length ?? 0,
  );
}

function time(ms: number): string {
  const d = new Date(ms);
  return clockText(locale(), d.getHours(), d.getMinutes(), hour12());
}
</script>

<dialog
  bind:this={dialog}
  class:inline
  aria-labelledby="window-title"
  aria-busy={detail != null && shownId !== id}
  onclose={close}
  {onkeydown}
>
  {#if !loaded}
    <Skeleton width="100%" height="320px" />
  {:else if !detail && live.state.failed}
    <LoadError onretry={() => void live.run()} />
  {:else if !detail}
    <p>{t("window-not-found")}</p>
  {:else}
    {@const w = detail.window}
    {@const peak = peakStyle(w)}
    {@const share = basisStyle(w.basis)}
    {@const other = detail.other}
    <header>
      <div class="top">
        <h2 id="window-title">
          {limitName(w.kind, w.scope)} · {when(w.starts_at)} – {when(w.resets_at)}
        </h2>
        <Freshness state={live.state} onrefresh={() => void live.run()} />
      </div>
      <div class="facts">
        <span class="readout" class:dim={peak.dim}>{t("windows-col-peak")}: {value(w.peak_percent, peak.approx)}<Stale on={peak.stale} /></span>
        <span class="readout" title={t("main-cost-tip")}>{t("main-cost")}: {money(w.cost)}</span>
        <span class="readout">{t("windows-col-sessions")}: {w.sessions}</span>
        {#if w.estimated}<span class="tag">{t("windows-estimated")}</span>{/if}
      </div>
      {#if detail.cause}
        <p class="cause" class:faint={share.dim} title={share.dim ? t("main-dim-tip") : undefined}>
          {causeText(detail.cause)}<Stale on={share.stale} />
        </p>
      {/if}
    </header>

    {#if digest && DigestCard}
      <DigestCard summary={digest} last={isLastWeek(digest, Date.now())} />
    {/if}

    <section>
      <h3>{t("window-curve")}</h3>
      {#if model}
        <Chart {model} height={180} />
      {:else}
        <p class="note">{t("window-curve-none")}</p>
      {/if}
    </section>

    <section>
      <h3>{t("window-contrib")}</h3>
      {#if detail.contrib.series.length === 0 || top <= 0}
        <p class="note">{t("window-contrib-empty")}</p>
      {:else}
        <ul class="legend">
          {#each detail.contrib.series as s, i (s.session_id ?? "rest")}
            <li>
              <span class="swatch" style:background={contribColor(i, s.session_id != null)}></span>
              {seriesName(i)}
            </li>
          {/each}
        </ul>
        <div class="plot">
          <span class="ymax readout dim">{contribValue(top)}</span>
          <svg
            viewBox="0 0 {W} {H}"
            preserveAspectRatio="none"
            role="img"
            aria-label={t("window-contrib")}
            onpointermove={onmove}
            onpointerleave={() => (hover = null)}
          >
            {#each paths as d, i (i)}
              <path
                {d}
                fill={contribColor(i, detail.contrib.series[i]?.session_id != null)}
                fill-opacity="0.85"
                stroke="var(--surface-0-solid)"
                stroke-width="1"
                vector-effect="non-scaling-stroke"
              />
            {/each}
            {#if hover != null && detail.contrib.at.length > 1}
              {@const x = (hover / (detail.contrib.at.length - 1)) * W}
              <line x1={x} x2={x} y1="0" y2={H} class="cross" vector-effect="non-scaling-stroke" />
            {/if}
          </svg>
          {#if hover != null}
            {@const at = detail.contrib.at[hover]}
            <div class="tooltip" role="status">
              {#if at != null}<strong>{time(at)}</strong>{/if}
              {#each stack as series, i (i)}
                <span>{seriesName(i)}: {contribValue(series[hover] ?? 0)}</span>
              {/each}
            </div>
          {/if}
        </div>
        <p class="note">{t(percentUnit ? "window-contrib-note" : "window-contrib-cost")}</p>
      {/if}
    </section>

    <section>
      <h3>{t("window-shares")}</h3>
      {#if detail.shares.length === 0}
        <p class="note">{t("window-shares-empty")}</p>
      {:else}
        <table>
          <tbody>
            {#each detail.shares as s (s.session_id)}
              <tr>
                <td class="name">
                  <a href={hrefFor("sessions", String(s.session_id))}>{s.name.text}</a>
                  {#if s.project}<span class="dim"> · {s.project.name}</span>{/if}
                </td>
                <td class="num readout" class:faint={share.dim}>{value(s.percent, true)}<Stale on={share.stale && s.percent != null} /></td>
                <td class="num readout dim">{money(s.cost)}</td>
              </tr>
            {/each}
            {#if other?.percent != null}
              <tr>
                <td class="name">{t("window-share-other")}</td>
                <td class="num readout" class:faint={share.dim}>{value(other.percent, true)}<Stale on={share.stale} /></td>
                <td></td>
              </tr>
            {/if}
          </tbody>
        </table>
        {#if share.dim}<p class="note">{t("window-shares-dim")}</p>{/if}
      {/if}
      {#if other?.breakdown_other != null}
        <p class="note">{t("window-other-breakdown", { pct: other.breakdown_other })}</p>
      {/if}
      {#if other?.suspect}
        <p class="note warn">{t("overview-other-suspect")}</p>
      {:else if other?.other_excess}
        <p class="note">{t("overview-other-excess")}</p>
      {/if}
    </section>

    <section>
      <h3>{t("window-alerts")}</h3>
      {#if detail.alerts.length === 0}
        <p class="note">{t("window-alerts-empty")}</p>
      {:else}
        <ul class="alerts">
          {#each detail.alerts as a (`${a.rule}-${a.at}`)}
            <li><span class="readout dim">{when(a.at)}</span> {t("window-alert", { rule: a.rule, threshold: a.threshold ?? 0 })}</li>
          {/each}
        </ul>
      {/if}
    </section>
  {/if}
  <div class="actions">
    {#if detail}
      <button
        type="button"
        class="close"
        disabled={detail.previous == null}
        aria-keyshortcuts="ArrowLeft"
        title={t("window-previous-tip")}
        onclick={() => step("previous")}
      >{t("window-previous")}</button>
      <button
        type="button"
        class="close"
        disabled={detail.next == null}
        aria-keyshortcuts="ArrowRight"
        title={t("window-next-tip")}
        onclick={() => step("next")}
      >{t("window-next")}</button>
      <span class="grow"></span>
      <ExportButton kind="window" request={() => ({ kind: "window", id })} />
    {/if}
    <button type="button" class="close" onclick={() => dialog.close()}>{t("window-close")}</button>
  </div>
</dialog>

<style>
  dialog {
    margin: 0 0 0 auto;
    width: min(680px, calc(100vw - 48px));
    max-width: none;
    height: 100vh;
    max-height: none;
    padding: var(--space-4);
    border: 0;
    border-left: 1px solid var(--stroke);
    background: var(--surface-0-solid);
    color: var(--text-1);
    overflow-y: auto;
  }
  dialog[open] {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }
  dialog::backdrop {
    background: oklch(0 0 0 / 0.3);
  }
  dialog.inline {
    position: static;
    margin: 0;
    width: 100%;
    height: auto;
    border: 1px solid var(--stroke);
    border-radius: var(--radius-card);
  }
  .top {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-1) var(--space-3);
  }
  h2 {
    margin: 0;
    font: var(--type-title);
  }
  h3 {
    margin: 0 0 var(--space-2);
    font: var(--type-body-strong, var(--type-body));
  }
  .facts {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1) var(--space-4);
    margin-top: var(--space-2);
  }
  .readout {
    font-size: 12px;
    font-family: var(--font-mono);
    white-space: nowrap;
  }
  .dim {
    color: var(--text-2);
  }
  /* Low confidence (`basis.dim`). */
  .faint {
    opacity: 0.6;
  }
  .tag {
    font: var(--type-caption);
    color: var(--text-2);
    border: 1px dashed var(--stroke);
    border-radius: 999px;
    padding: 0 var(--space-2);
  }
  .note {
    margin: var(--space-1) 0 0;
    font: var(--type-caption);
    color: var(--text-2);
  }
  .note.warn {
    color: var(--signal-warn);
  }
  .legend {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1) var(--space-3);
    margin: 0 0 var(--space-2);
    padding: 0;
    list-style: none;
    font: var(--type-caption);
  }
  .legend li {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
  }
  .swatch {
    width: 10px;
    height: 10px;
    border-radius: 2px;
  }
  .plot {
    position: relative;
  }
  svg {
    display: block;
    width: 100%;
    height: 160px;
    border-bottom: 1px solid var(--stroke);
  }
  .ymax {
    position: absolute;
    top: 0;
    left: 0;
    pointer-events: none;
  }
  .cross {
    stroke: var(--text-2);
    stroke-width: 1;
  }
  .tooltip {
    position: absolute;
    top: var(--space-1);
    right: var(--space-1);
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: var(--space-2);
    border: 1px solid var(--stroke);
    border-radius: var(--radius-control);
    background: var(--surface-0-solid);
    font: var(--type-caption);
    pointer-events: none;
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font: var(--type-body);
  }
  td {
    padding: var(--space-1) 0;
    border-bottom: 1px solid var(--stroke);
  }
  td.name {
    overflow-wrap: anywhere;
  }
  /* A session's name, like every other row link: text color, underlined on hover. */
  td a {
    color: inherit;
    text-decoration: none;
  }
  td a:hover {
    text-decoration: underline;
  }
  .num {
    text-align: right;
    padding-left: var(--space-3);
  }
  .alerts {
    margin: 0;
    padding: 0;
    list-style: none;
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }
  /* Pinned to the drawer's foot, loaded or not, so nothing moves under it (Step 18i). */
  .actions {
    position: sticky;
    bottom: calc(-1 * var(--space-4));
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: flex-end;
    gap: var(--space-2);
    margin: auto calc(-1 * var(--space-4)) calc(-1 * var(--space-4));
    padding: var(--space-3) var(--space-4);
    border-top: 1px solid var(--stroke);
    background: var(--surface-0-solid);
  }
  dialog.inline .actions {
    position: static;
  }
  .grow {
    flex: 1 1 0;
  }
  .cause {
    margin: var(--space-2) 0 0;
    font: var(--type-body);
    color: var(--text-1);
  }
  .close {
    min-height: 32px;
    padding: 0 var(--space-3);
    border-radius: var(--radius-control);
    border: 1px solid var(--stroke);
    background: var(--surface-1);
    color: var(--text-1);
    font: var(--type-body);
  }
  .close:disabled {
    color: var(--text-3);
  }
  @media (forced-colors: active) {
    path {
      forced-color-adjust: none;
    }
  }
</style>
