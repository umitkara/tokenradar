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
  - Step 18m (ADR-085): a range dragged on the usage curve is explained under it, as on the
    overview. It is kept as `sel=` in the drawer's address; a step to a neighbour or closing
    drops it.
  - Step 18n (ADR-087): on a weekly window, "Why this week differs" splits the change from the
    week before into rings. Its code, messages and first data arrive with the window, so the
    first paint has it; a new limit or comparison keeps the old split on screen, faint.
-->
<script lang="ts">
import { onMount, untrack } from "svelte";
import Chart from "../../../lib/chart/Chart.svelte";
import { type ChartModel, tickLabel, timeTicks } from "../../../lib/chart/model";
import Skeleton from "../../../lib/components/Skeleton.svelte";
import { clock as clockText, estimateDigits, num } from "../../../lib/i18n/format";
import { hour12, locale, percentText, t } from "../../../lib/i18n/i18n.svelte";
import {
  type Against,
  type CapacityLimit,
  type CoreEvent,
  commands,
  type LimitKind,
  type LimitRef,
  type PeakCause,
  type RangeExplanation,
  type Scope,
  type TimeRange,
  type WeekBreakdown,
  type WeeklySummary,
  type WindowDetail,
} from "../../../lib/ipc/bindings";
import { inTauri } from "../../../lib/ipc/runtime";
import { usd } from "../../panel/detail";
import { basisStyle, peakStyle } from "../basis";
import { capacityChoice } from "../capacity/choice.svelte";
import { loadWeekWhy, type WeekWhyComponent } from "../capacity/lazy";
import { pickLimit } from "../capacity/view";
import ExplainPanel from "../ExplainPanel.svelte";
import ExportButton from "../ExportButton.svelte";
import Freshness from "../Freshness.svelte";
import LoadError from "../LoadError.svelte";
import { createLive } from "../live.svelte";
import { nav } from "../nav.svelte";
import { hrefFor } from "../router";
import Stale from "../Stale.svelte";
import { parseSpan, queryText, spanText } from "../sessions/filter";
import { middleEllipsis } from "../sessions/view";
import { type DigestCardComponent, isLastWeek, loadDigestCard } from "./lazyDigest";
import { contribColor, contribSeries, nearestValue, stackMax, stackPaths } from "./view";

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
  /** The gallery's explained range and its answer. */
  presetSel?: TimeRange | null;
  presetExplained?: RangeExplanation | null;
  /** The gallery's week breakdown for `preset`. */
  presetWhy?: { data: WeekBreakdown; limits: CapacityLimit[] } | null;
}

let {
  id,
  query,
  preset = null,
  presetDigest = null,
  inline = false,
  presetSel = null,
  presetExplained = null,
  presetWhy = null,
}: Props = $props();

/** `query` without the drawer's own `sel`: what the list and the neighbours get. */
const listQuery = $derived.by(() => {
  const p = new URLSearchParams(query);
  p.delete("sel");
  return queryText(p);
});
const sel = $derived(inline ? presetSel : parseSpan(new URLSearchParams(query).get("sel")));

function setSel(next: TimeRange | null) {
  if (inline) return;
  const p = new URLSearchParams(listQuery);
  if (next) p.set("sel", spanText(next));
  location.hash = hrefFor("windows", String(id), queryText(p));
}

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
let why = $state<WeekBreakdown | null>(null);
let whyLimits = $state<CapacityLimit[]>([]);
let WeekWhy = $state<WeekWhyComponent | null>(null);
let whyBusy = $state(false);

/** Only the whole-account weekly limit's windows have a breakdown (open or closed). */
function weekly(d: WindowDetail | null): boolean {
  const w = d?.window;
  return w != null && w.kind === "weekly_all" && w.scope == null;
}

/** The breakdown's code and messages with the chosen limit's split; `null` if any failed. */
async function loadWhy(
  windowId: number,
): Promise<{ data: WeekBreakdown; limits: CapacityLimit[] } | null> {
  try {
    const [component, l] = await Promise.all([loadWeekWhy(), commands.capacityLimits()]);
    WeekWhy = component;
    if (l.status !== "ok") return null;
    const limit = pickLimit(l.data, capacityChoice.limit);
    const b = await commands.weekBreakdown(windowId, capacityChoice.against, limit);
    return b.status === "ok" ? { data: b.data, limits: l.data } : null;
  } catch {
    // The breakdown is extra: the drawer shows the rest without it.
    return null;
  }
}

async function rewhy(limit: LimitRef, against: Against) {
  capacityChoice.limit = limit;
  capacityChoice.against = against;
  if (preset || !inTauri()) return;
  const asked = id;
  whyBusy = true;
  const b = await commands.weekBreakdown(asked, against, limit);
  whyBusy = false;
  if (asked === id && b.status === "ok") why = b.data;
}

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
    // Same for the breakdown: with the window, not after it.
    const split = r.status === "ok" && weekly(r.data) ? await loadWhy(asked) : null;
    if (asked !== id) return undefined;
    why = split?.data ?? null;
    whyLimits = split?.limits ?? [];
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
  location.hash = hrefFor("windows", String(target), listQuery);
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
    if (presetWhy) {
      why = presetWhy.data;
      whyLimits = presetWhy.limits;
      void loadWeekWhy().then((c) => (WeekWhy = c));
    }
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
      : hrefFor("windows", null, listQuery);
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
  const atLimit =
    w.hit_limit === true ? (detail.points.find((p) => (p.percent ?? 0) >= 100)?.at ?? null) : null;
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
    // At the limit: tinted from the first reading at 100 % to the reset, as the overview tints
    // a hit window (Step 18m, G5). The whole window would tint the whole plot and say nothing.
    bands: atLimit != null ? [{ from: atLimit, to: w.resets_at, kind: "hit" }] : [],
    thresholds: [75, 90],
  };
});

const stack = $derived(detail ? contribSeries(detail.contrib.series.map((s) => s.values)) : []);
const top = $derived(stackMax(stack));
// Step 18j: the contributions share the usage curve's time scale and plot box, so a moment is
// at the same place in both; without a curve the axis gutter keeps its usual 44 px.
let curveBox = $state<{ left: number; width: number } | null>(null);
const fractions = $derived.by(() => {
  if (!detail) return [];
  const from = detail.window.starts_at;
  const span = Math.max(1, detail.window.resets_at - from);
  return detail.contrib.at.map((at) => Math.max(0, Math.min(1, (at - from) / span)));
});
const ticks = $derived.by(() => {
  if (!detail) return [];
  const { starts_at: from, resets_at: to } = detail.window;
  return timeTicks(from, to).map((at) => ({
    left: ((at - from) / Math.max(1, to - from)) * 100,
    label: tickLabel(locale(), hour12(), at, to - from),
  }));
});
const paths = $derived(stackPaths(stack, W, H, top, fractions));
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
  hover = nearestValue(fractions, (e.clientX - box.left) / Math.max(1, box.width));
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
        <!-- Labels in the UI face, values as readouts (Step 18j). -->
        <span class="fact" class:dim={peak.dim}>{t("windows-col-peak")} <span class="readout">{value(w.peak_percent, peak.approx)}</span><Stale on={peak.stale} /></span>
        <span class="fact" title={t("main-cost-tip")}>{t("main-cost")} <span class="readout">{money(w.cost)}</span></span>
        <span class="fact">{t("windows-col-sessions")} <span class="readout">{w.sessions}</span></span>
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
        <Chart {model} height={180} bind:box={curveBox} selection={sel} onselect={setSel} />
        <ExplainPanel
          range={sel}
          limits={[{ kind: detail.window.kind, scope: detail.window.scope }]}
          onclear={() => setSel(null)}
          fixture={presetExplained}
        />
      {:else}
        <p class="note">{t("window-curve-none")}</p>
      {/if}
    </section>

    {#if why && WeekWhy}
      <WeekWhy
        data={why}
        limits={whyLimits}
        against={capacityChoice.against}
        onlimit={(l) => void rewhy(l, capacityChoice.against)}
        onagainst={(a) => void rewhy(why?.limit ?? capacityChoice.limit, a)}
        busy={whyBusy}
      />
    {/if}

    <section>
      <h3>{t("window-contrib")}</h3>
      {#if detail.contrib.series.length === 0 || top <= 0}
        <p class="note">{t("window-contrib-empty")}</p>
      {:else}
        <ul class="legend">
          {#each detail.contrib.series as s, i (s.session_id ?? "rest")}
            <li>
              <span class="swatch" class:rest={s.session_id == null} style:background={contribColor(i, s.session_id != null)}></span>
              {seriesName(i)}
            </li>
          {/each}
        </ul>
        <div
          class="plot"
          style:--gutter={curveBox ? `${curveBox.left}px` : undefined}
          style:--plot-width={curveBox ? `${curveBox.width}px` : undefined}
        >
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
                fill-opacity={detail.contrib.series[i]?.session_id != null ? 0.85 : 0.3}
                stroke="var(--surface-0-solid)"
                stroke-width="1"
                vector-effect="non-scaling-stroke"
              />
            {/each}
            {#if hover != null && detail.contrib.at.length > 1}
              {@const x = (fractions[hover] ?? 0) * W}
              <line x1={x} x2={x} y1="0" y2={H} class="cross" vector-effect="non-scaling-stroke" />
            {/if}
          </svg>
          <div class="ticks" aria-hidden="true">
            {#each ticks as tick (tick.left)}
              <span style:left="{tick.left}%">{tick.label}</span>
            {/each}
          </div>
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
            <li><span class="at dim">{when(a.at)}</span> {t("window-alert", { rule: a.rule, threshold: a.threshold ?? 0 })}</li>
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
  .fact {
    font: var(--type-caption);
    color: var(--text-2);
    white-space: nowrap;
  }
  .fact .readout {
    color: var(--text-1);
  }
  .fact.dim .readout {
    color: var(--text-2);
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
    --gutter: 44px;
    position: relative;
    padding-inline-start: var(--gutter);
  }
  svg {
    display: block;
    width: var(--plot-width, 100%);
    height: 160px;
    border-bottom: 1px solid var(--stroke);
  }
  /* The axis's top label, in the gutter like the curve's "100%". */
  .ymax {
    position: absolute;
    top: 0;
    left: 0;
    width: calc(var(--gutter) - 6px);
    text-align: right;
    font-size: 11px;
    /* Centred on the plot's top edge, where the stack's top is (Step 18m, G4). */
    line-height: 1;
    transform: translateY(-50%);
    pointer-events: none;
  }
  .swatch.rest {
    opacity: 0.4;
  }
  .ticks {
    position: relative;
    width: var(--plot-width, 100%);
    height: 20px;
    font: var(--type-caption);
    line-height: 20px;
    color: var(--text-2);
  }
  .ticks span {
    position: absolute;
    translate: -50% 0;
    white-space: nowrap;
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
  /* The name takes the row; the two numbers stay as wide as their text, side by side. */
  td.name {
    width: 100%;
    overflow-wrap: anywhere;
  }
  .at {
    font: var(--type-caption);
    font-variant-numeric: tabular-nums;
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
