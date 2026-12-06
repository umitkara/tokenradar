<!--
  Capacity history on the patterns page (Step 18n, ADR-087): how much weighted usage 1 % of the
  chosen limit stood for, per period, and the core's verdict on the latest one.

  - The verdict sentence first (unchanged, narrowed, widened, or "can't tell" with its reason),
    then what it compared with (median of earlier periods, or pooled).
  - One column per period, oldest left: a dot at its capacity with its band (jackknife, in the
    core), the reference as a dashed line. Periods without a measurement (estimated, thin,
    empty) draw no dot, only a dotted base line: "no measurement" is never a value. A plan
    change is a dashed line before its period. The open period's dot is hollow.
  - Categorical (ADR-085): the reading row names the hovered or keyboard period, by default the
    judged one. One tab stop; ←/→ move, Home/End go to the ends, Esc goes back. A period may
    span several windows (the 5-hour limit), so a dot opens nothing.
  - Every value is `≈`; with equal model weights (no calibration) the chart is faint.
-->
<script lang="ts">
import Segmented from "../../../lib/components/Segmented.svelte";
import { locale, t } from "../../../lib/i18n/i18n.svelte";
import type {
  CapacityHistory,
  CapacityLimit,
  CapacityPeriod,
  LimitRef,
} from "../../../lib/ipc/bindings";
import { loadMessages } from "./lazy";
import {
  capacityScale,
  changeText,
  defaultPeriod,
  inSubject,
  limitKey,
  periodText,
  scaleAt,
  slug,
} from "./view";

interface Props {
  history: CapacityHistory;
  limits: CapacityLimit[];
  onlimit: (limit: LimitRef) => void;
  busy?: boolean;
}

let { history, limits, onlimit, busy = false }: Props = $props();

const uid = $props.id();
// A language switch: this language's messages (the window loads its own catalog meanwhile).
$effect(() => {
  void loadMessages(locale()).catch(() => {});
});
const periods = $derived(history.periods);
const verdict = $derived(history.verdict);
const scale = $derived(capacityScale(periods, verdict.reference, verdict.subject));
const faint = $derived(history.alpha === "equal");
const anyPlan = $derived(periods.some((p) => p.plan_changed));

let hovered = $state<number | null>(null);
let keyed = $state(false);
const start = $derived(defaultPeriod(periods, verdict));
const shown = $derived(hovered ?? (start >= 0 ? start : null));

function money(v: number | null | undefined): string {
  return v == null ? t("value-none") : `≈${t("sessions-usd", { usd: v })}`;
}

const sentence = $derived.by(() => {
  const change = verdict.change == null ? "" : changeText(locale(), verdict.change);
  if (verdict.verdict !== "unknown") return t(`capacity-verdict-${verdict.verdict}`, { change });
  return t(`capacity-unknown-${slug(verdict.reason ?? "no_history")}`, {
    change: change || t("value-none"),
  });
});

function periodReading(p: CapacityPeriod): string {
  const range = periodText(locale(), p);
  let head: string;
  if (p.status === "measured" && p.capacity) {
    head = t("capacity-read-measured", {
      range,
      value: money(p.capacity.value),
      low: money(p.capacity.low),
      high: money(p.capacity.high),
      points: p.points ?? 0,
      days: p.days,
    });
  } else if (p.status === "thin") {
    head = t("capacity-read-thin", { range, points: p.points ?? 0, days: p.days });
  } else if (p.status === "estimated") {
    head = t("capacity-read-estimated", { range });
  } else {
    head = t("capacity-read-empty", { range });
  }
  const extra: string[] = [];
  if (p.open) extra.push(t("capacity-read-open"));
  if (p.plan_changed) extra.push(t("capacity-read-plan"));
  if (p.other_surfaces != null)
    extra.push(t("capacity-read-surfaces", { points: p.other_surfaces }));
  return [head, ...extra].join(" · ");
}

const readout = $derived.by(() => {
  const p = shown == null ? null : periods[shown];
  if (!p) return "";
  const lead = hovered == null && inSubject(p, verdict) ? `${t("capacity-read-latest")} ` : "";
  return `${lead}${periodReading(p)}`;
});

function colAt(e: Event): number | null {
  const el = (e.target as HTMLElement).closest<HTMLElement>("[data-col]");
  return el ? Number(el.dataset.col) : null;
}

function onmove(e: PointerEvent) {
  keyed = false;
  const i = colAt(e);
  if (i != null) hovered = i;
}

function onkeydown(e: KeyboardEvent) {
  const n = periods.length;
  if (n === 0) return;
  const i = hovered ?? start;
  let next: number;
  if (e.key === "ArrowRight") next = Math.min(n - 1, i + 1);
  else if (e.key === "ArrowLeft") next = Math.max(0, i - 1);
  else if (e.key === "Home") next = 0;
  else if (e.key === "End") next = n - 1;
  else if (e.key === "Escape" && hovered != null) next = -1;
  else return;
  e.preventDefault();
  keyed = next >= 0;
  hovered = next >= 0 ? next : null;
}

/** Every column's date when they fit; else every other one, counted from the newest. */
function labelled(i: number): boolean {
  const n = periods.length;
  return n <= 8 || (n - 1 - i) % 2 === 0;
}

function shortDate(p: CapacityPeriod): string {
  return new Intl.DateTimeFormat(locale(), { day: "numeric", month: "short" }).format(p.starts_at);
}

const limitOptions = $derived(
  limits.map((l) => ({
    value: limitKey(l.limit),
    label:
      l.limit.kind === "session"
        ? t("capacity-limit-five")
        : l.limit.scope
          ? t("capacity-limit-scoped", { name: l.limit.scope.model ?? l.limit.scope.surface ?? "" })
          : t("capacity-limit-weekly"),
  })),
);

function pick(key: string) {
  const l = limits.find((x) => limitKey(x.limit) === key);
  if (l) onlimit(l.limit);
}

const latest = $derived.by(() => {
  for (let i = periods.length - 1; i >= 0; i--) {
    const c = periods[i]?.capacity?.value;
    if (periods[i]?.status === "measured" && c != null) return c;
  }
  return null;
});
/** A pooled verdict's subject: one value over its periods, drawn as a line across them. */
const pooledLine = $derived.by(() => {
  if (!verdict.pooled || !scale || verdict.subject?.value == null) return null;
  const idx = periods.flatMap((p, i) => (inSubject(p, verdict) ? [i] : []));
  const first = idx[0];
  const last = idx[idx.length - 1];
  if (first == null || last == null) return null;
  const n = periods.length;
  return {
    left: (first / n) * 100,
    width: ((last - first + 1) / n) * 100,
    bottom: scaleAt(verdict.subject.value, scale) * 100,
  };
});
const refAt = $derived(
  scale && verdict.reference?.value != null ? scaleAt(verdict.reference.value, scale) : null,
);
</script>

<div class="capacity" aria-busy={busy}>
  {#if limitOptions.length > 1}
    <div class="pick">
      <Segmented value={limitKey(history.limit)} options={limitOptions} label={t("capacity-limit")} onchange={pick} />
    </div>
  {/if}
  <div class="body" class:busy>
    <p class="verdict">{sentence}</p>
    {#if verdict.verdict !== "unknown" || verdict.reason === "unclear"}
      <p class="note">
        {verdict.pooled ? t("capacity-pooled") : t("capacity-reference", { n: verdict.reference_periods })}
      </p>
    {/if}

    {#if periods.length === 0}
      <p class="note">{t("capacity-empty")}</p>
    {:else}
      <ul class="legend" aria-hidden="true">
        <li><span class="sw sw-band"></span>{t("capacity-legend-band")}</li>
        {#if refAt != null}<li><span class="sw sw-ref"></span>{t("capacity-legend-reference")}</li>{/if}
        {#if pooledLine}<li><span class="sw sw-pool"></span>{t("capacity-legend-pooled")}</li>{/if}
        {#if anyPlan}<li><span class="sw sw-plan"></span>{t("capacity-legend-plan")}</li>{/if}
      </ul>
      <div class="plot" class:faint title={faint ? t("main-dim-tip") : undefined}>
        {#if scale}
          <span class="y top">{money(scale.max)}</span>
          <span class="y bottom">{money(scale.min)}</span>
        {/if}
        <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
        <div
          class="cols"
          role="application"
          tabindex="0"
          aria-label={t("capacity-chart")}
          aria-describedby="{uid}-keys"
          style:grid-template-columns="repeat({periods.length}, 1fr)"
          onpointermove={onmove}
          onpointerleave={() => {
            if (!keyed) hovered = null;
          }}
          {onkeydown}
          onblur={() => {
            if (!keyed) return;
            keyed = false;
            hovered = null;
          }}
        >
          {#if refAt != null}
            <span class="refline" style:bottom="{refAt * 100}%"></span>
          {/if}
          {#if pooledLine}
            <span
              class="poolline"
              style:left="{pooledLine.left}%"
              style:width="{pooledLine.width}%"
              style:bottom="{pooledLine.bottom}%"
            ></span>
          {/if}
          {#each periods as p, i (p.starts_at)}
            {@const c = p.status === "measured" ? p.capacity : null}
            <span class="col" class:on={shown === i} class:plan={p.plan_changed} data-col={i}>
              {#if c?.value != null && scale}
                {#if c.low != null && c.high != null}
                  <span
                    class="band"
                    style:bottom="{scaleAt(c.low, scale) * 100}%"
                    style:top="{(1 - scaleAt(c.high, scale)) * 100}%"
                  ></span>
                {/if}
                <span
                  class="dot"
                  class:open={p.open}
                  class:subject={inSubject(p, verdict)}
                  style:bottom="{scaleAt(c.value, scale) * 100}%"
                ></span>
              {:else}
                <span class="none"></span>
              {/if}
            </span>
          {/each}
        </div>
      </div>
      <div class="axis" aria-hidden="true" style:grid-template-columns="repeat({periods.length}, 1fr)">
        {#each periods as p, i (p.starts_at)}
          <span class:dim={p.status !== "measured"}>{labelled(i) ? shortDate(p) : ""}</span>
        {/each}
      </div>
      <p class="readout" aria-live={keyed ? "polite" : "off"}>{readout}</p>
      <p class="visually-hidden" id="{uid}-keys">{t("capacity-keys")}</p>
    {/if}

    <p class="note">
      {#if latest != null}{t("capacity-latest", { value: money(latest) })}{/if}
      {#if history.alpha === "equal"}{t("capacity-alpha-equal")}{:else if history.alpha === "weekly"}{t("capacity-alpha-weekly")}{/if}
      {#if history.retired && verdict.reason !== "retired"}{t("capacity-unknown-retired")}{/if}
    </p>
    <p class="note">
      {#if history.limit.kind === "session"}{t("capacity-five-note")}{/if}
      {#if !history.surfaces_known}{t("capacity-surfaces-none")}{/if}
      {t("capacity-note")}
    </p>
  </div>
</div>

<style>
  .capacity {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  .body {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }
  .body.busy {
    opacity: 0.6;
  }
  .verdict {
    margin: 0;
    font: var(--type-body);
    color: var(--text-1);
  }
  .note {
    margin: 0;
    font: var(--type-caption);
    color: var(--text-2);
  }
  .note:empty {
    display: none;
  }
  .legend {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-3);
    margin: var(--space-2) 0 0;
    padding: 0;
    list-style: none;
    font: var(--type-caption);
  }
  .legend li {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
  }
  .sw {
    display: inline-block;
    width: 14px;
  }
  .sw-band {
    height: 10px;
    border-radius: 2px;
    background: color-mix(in oklab, var(--series-2) 30%, transparent);
  }
  .sw-pool {
    border-top: 3px solid var(--series-2);
    border-radius: 2px;
  }
  .sw-ref {
    border-top: 1px dashed var(--text-2);
  }
  .sw-plan {
    width: 0;
    height: 12px;
    border-left: 1px dashed var(--signal-warn);
  }
  .plot {
    --gutter: 64px;
    position: relative;
    padding-inline-start: var(--gutter);
    margin-top: var(--space-2);
  }
  .plot.faint {
    opacity: 0.6;
  }
  .y {
    position: absolute;
    left: 0;
    width: calc(var(--gutter) - 6px);
    text-align: right;
    font: 400 11px / 1 var(--font-mono);
    color: var(--text-2);
    pointer-events: none;
  }
  .y.top {
    top: 0;
    transform: translateY(-50%);
  }
  .y.bottom {
    bottom: 0;
    transform: translateY(50%);
  }
  .cols {
    position: relative;
    display: grid;
    height: 140px;
    border-bottom: 1px solid var(--stroke);
    border-radius: var(--radius-control);
  }
  .cols:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
  }
  .col {
    position: relative;
    border-radius: 2px;
  }
  .col.on {
    background: var(--surface-2);
  }
  /* A plan change: nothing before it is compared with what follows. */
  .col.plan {
    border-left: 1px dashed var(--signal-warn);
  }
  .refline {
    position: absolute;
    left: 0;
    right: 0;
    border-top: 1px dashed var(--text-2);
    pointer-events: none;
  }
  /* The pooled subject: one measurement over several periods. */
  .poolline {
    position: absolute;
    z-index: 1;
    border-top: 3px solid var(--series-2);
    border-radius: 2px;
    translate: 0 50%;
    pointer-events: none;
  }
  .band {
    position: absolute;
    left: 50%;
    width: 10px;
    translate: -50% 0;
    border-radius: 2px;
    background: color-mix(in oklab, var(--series-2) 30%, transparent);
  }
  .dot {
    position: absolute;
    left: 50%;
    width: 8px;
    height: 8px;
    translate: -50% 50%;
    border-radius: 50%;
    background: var(--series-2);
    border: 2px solid var(--series-2);
    box-sizing: border-box;
  }
  .dot.subject {
    width: 12px;
    height: 12px;
    border-color: var(--text-1);
  }
  .dot.open {
    background: var(--surface-0-solid);
  }
  /* No measurement: a dotted base, never a dot. */
  .none {
    position: absolute;
    left: 20%;
    right: 20%;
    bottom: 0;
    border-bottom: 2px dotted var(--text-3);
  }
  .axis {
    display: grid;
    margin-inline-start: 64px;
  }
  .axis span {
    font: 400 10px / 16px var(--font-mono);
    color: var(--text-2);
    text-align: center;
    white-space: nowrap;
  }
  .axis span.dim {
    color: var(--text-3);
  }
  .readout {
    margin: var(--space-1) 0 0;
    min-height: 18px;
    font: var(--type-caption);
    word-spacing: normal;
  }
  @media (forced-colors: active) {
    .dot,
    .band {
      forced-color-adjust: none;
    }
  }
</style>
