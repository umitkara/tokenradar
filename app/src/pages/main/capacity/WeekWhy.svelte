<!--
  "Why this week differs from the one before" in the window drawer (Step 18n, ADR-087): the
  change in points of the chosen limit, split into rings that add up to it (LMDI, in the core).

  - One row per ring: a bar on a track whose middle is zero (more points right, fewer left) and
    its `≈` points. The token type mix opens into its types; volume (messages) sits apart under
    a line: it is not part of the intensity chain. Every bar shares one scale.
  - A categorical chart (ADR-085): the reading row under the bars names the hovered or keyboard
    row, with neither the largest ring. One tab stop; ↑/↓ (and ←/→) move, Home/End go to the
    ends, Esc goes back to the largest. Rings open nothing.
  - Capacity of an estimated week carries no number ("no measurement"), as everywhere else.
  - The limit and, for a closed week, the comparison (week before, 4-week average) are picked
    above; an open week is always compared with the same moment of the week before.
-->
<script lang="ts">
import Segmented from "../../../lib/components/Segmented.svelte";
import { num, signed } from "../../../lib/i18n/format";
import { locale, percentText, t } from "../../../lib/i18n/i18n.svelte";
import type {
  Against,
  CapacityLimit,
  LimitRef,
  Ring,
  RingPart,
  TokenKind,
  TokenPart,
  WeekBreakdown,
} from "../../../lib/ipc/bindings";
import { countOf } from "../overview/view";
import { familyLabel } from "../sessions/view";
import { loadMessages } from "./lazy";
import {
  barScale,
  barSpan,
  changeText,
  largestRing,
  limitKey,
  pointsText,
  relChange,
  slug,
} from "./view";

interface Props {
  data: WeekBreakdown;
  limits: CapacityLimit[];
  against: Against;
  onlimit: (limit: LimitRef) => void;
  onagainst: (against: Against) => void;
  /** A new comparison is loading: the old one stays, faint. */
  busy?: boolean;
}

let { data, limits, against, onlimit, onagainst, busy = false }: Props = $props();

const uid = $props.id();
// A language switch: this language's messages (the window loads its own catalog meanwhile).
$effect(() => {
  void loadMessages(locale()).catch(() => {});
});

interface Row {
  key: string;
  label: string;
  points: number | null;
  sub: boolean;
  /** Volume: under a line, outside the intensity chain. */
  apart: boolean;
  ring?: RingPart;
  token?: TokenPart;
}

const scoped = $derived(data.limit.kind === "weekly_scoped");

function ringLabel(r: Ring): string {
  return t(`why-ring-${slug(r)}`);
}

function tokenLabel(k: TokenKind): string {
  return t(`why-token-${slug(k)}`);
}

const rows = $derived.by((): Row[] => {
  const out: Row[] = [];
  for (const r of data.rings) {
    out.push({
      key: r.ring,
      label: ringLabel(r.ring),
      points: r.ring === "capacity" && !data.capacity_measured ? null : r.points,
      sub: false,
      apart: r.ring === "volume",
      ring: r,
    });
    if (r.ring === "token_mix") {
      for (const p of data.tokens) {
        if (p.points == null || Math.abs(p.points) < 0.05) continue;
        out.push({
          key: `t-${p.kind}`,
          label: tokenLabel(p.kind),
          points: p.points,
          sub: true,
          apart: false,
          token: p,
        });
      }
    }
  }
  return out;
});

const scale = $derived(barScale(data.rings, data.tokens));
const largest = $derived.by(() => {
  const i = largestRing(data.rings, data.capacity_measured);
  const ring = data.rings[i]?.ring;
  return ring == null ? -1 : rows.findIndex((r) => r.key === ring);
});

let hovered = $state<number | null>(null);
let keyed = $state(false);
const shown = $derived(hovered ?? (largest >= 0 ? largest : null));

function money(v: number | null): string {
  return v == null ? t("value-none") : t("why-usd-point", { usd: t("sessions-usd", { usd: v }) });
}

function ratio(v: number | null): string {
  if (v == null) return t("value-none");
  // A scoped limit's token mix is cost per token: micro-USD per token = USD per million tokens.
  return scoped ? t("why-usd-mtok", { usd: v }) : t("why-ratio", { n: v });
}

function count(v: number | null): string {
  return v == null ? t("value-none") : t("overview-count", countOf(v));
}

function ringReading(r: RingPart): string {
  switch (r.ring) {
    case "capacity":
      if (!data.capacity_measured) return t("why-read-no-measure");
      return t("why-read-capacity", { before: money(r.before), after: money(r.after) });
    case "model_mix": {
      const c = relChange(r.before, r.after);
      return t("why-read-model-mix", {
        change: c == null ? t("value-none") : `≈${changeText(locale(), c)}`,
      });
    }
    case "token_mix":
      return t(scoped ? "why-read-token-mix-scoped" : "why-read-token-mix", {
        before: ratio(r.before),
        after: ratio(r.after),
      });
    case "tokens_per_message":
      return t("why-read-tokens-per-message", { before: count(r.before), after: count(r.after) });
  }
  return t("why-read-volume", {
    before: r.before == null ? t("value-none") : num(locale(), r.before, 0),
    after: r.after == null ? t("value-none") : num(locale(), r.after, 0),
  });
}

function reading(row: Row): string {
  const head = row.ring
    ? ringReading(row.ring)
    : t("why-read-token", {
        name: row.label,
        before: ratio(row.token?.before ?? null),
        after: ratio(row.token?.after ?? null),
      });
  if (row.points == null) return head;
  return `${head} · ${t("why-read-points", { points: pointsText(locale(), row.points) })}`;
}

const readout = $derived.by(() => {
  const row = shown == null ? null : rows[shown];
  if (!row) return "";
  return `${hovered == null ? `${t("why-largest")} ` : ""}${reading(row)}`;
});

function rowAt(e: Event): number | null {
  const el = (e.target as HTMLElement).closest<HTMLElement>("[data-row]");
  return el ? Number(el.dataset.row) : null;
}

function onmove(e: PointerEvent) {
  keyed = false;
  const i = rowAt(e);
  if (i != null) hovered = i;
}

function onkeydown(e: KeyboardEvent) {
  const n = rows.length;
  if (n === 0) return;
  const i = hovered ?? -1;
  let next = i;
  if (e.key === "ArrowDown" || e.key === "ArrowRight") next = i < 0 ? 0 : Math.min(n - 1, i + 1);
  else if (e.key === "ArrowUp" || e.key === "ArrowLeft") next = i < 0 ? n - 1 : Math.max(0, i - 1);
  else if (e.key === "Home") next = 0;
  else if (e.key === "End") next = n - 1;
  else if (e.key === "Escape" && hovered != null) next = -1;
  else return;
  e.preventDefault();
  // The drawer's ←/→ step to the neighbouring window; inside the chart they read rows.
  e.stopPropagation();
  keyed = next >= 0;
  hovered = next >= 0 ? next : null;
}

function valueText(row: Row): string {
  if (row.ring?.ring === "capacity" && !data.capacity_measured) return t("why-no-measure");
  if (row.points == null) return t("value-none");
  return t("why-points", { points: pointsText(locale(), row.points) });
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
const againstOptions = $derived(
  (["previous", "average"] as const).map((value) => ({ value, label: t(`why-against-${value}`) })),
);

function pickLimit(key: string) {
  const l = limits.find((x) => limitKey(x.limit) === key);
  if (l) onlimit(l.limit);
}

const change = $derived.by(() => {
  const s = data.subject;
  const r = data.reference;
  if (data.change == null || !s || !r) return null;
  const approx = s.estimated || r.estimated;
  return t("why-change", {
    compared: slug(data.compared),
    before: percentText(r.points, approx),
    after: percentText(s.points, approx),
    delta: signed(locale(), data.change, false),
    approx: approx ? "yes" : "no",
  });
});

const counterfactual = $derived.by(() => {
  const c = data.counterfactual;
  if (!c || c.points == null || Math.abs(c.points) < 0.05) return null;
  return t("why-counterfactual", {
    family: familyLabel(c.family),
    messages: c.messages,
    points: pointsText(locale(), Math.abs(c.points)).replace("+", ""),
    more: c.points > 0 ? "more" : "less",
  });
});
</script>

<section class="why" aria-labelledby="{uid}-title" aria-busy={busy}>
  <div class="head">
    <h3 id="{uid}-title">{t("why-title")}</h3>
    <div class="controls">
      {#if limitOptions.length > 1}
        <Segmented value={limitKey(data.limit)} options={limitOptions} label={t("capacity-limit")} onchange={pickLimit} />
      {/if}
      {#if data.compared !== "same_moment"}
        <Segmented value={against} options={againstOptions} label={t("why-against")} onchange={onagainst} />
      {/if}
    </div>
  </div>

  <div class="body" class:busy>
    {#if data.status === "early"}
      <p class="note">{t("why-early")}</p>
    {:else if data.status === "no_reference"}
      <p class="note">{t("why-no-reference")}</p>
    {:else if data.status === "no_usage" || rows.length === 0}
      <p class="note">{t("why-no-usage")}</p>
    {:else}
      {#if change}
        <p class="change">
          {change}
          {#if data.compared === "average" && data.reference}<span class="dim">{t("why-average-weeks", { n: data.reference.weeks })}</span>{/if}
        </p>
      {/if}
      <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
      <div
        class="rows"
        role="application"
        tabindex="0"
        aria-label={t("why-title")}
        aria-describedby="{uid}-keys"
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
        {#each rows as row, i (row.key)}
          {@const span = barSpan(row.points, scale)}
          <div class="row" class:sub={row.sub} class:apart={row.apart} class:on={shown === i} data-row={i}>
            <span class="label">{row.label}</span>
            <span class="track" aria-hidden="true">
              <span class="zero"></span>
              {#if span.width > 0}
                <span class="bar" style:left="{span.left}%" style:width="{span.width}%"></span>
              {/if}
            </span>
            <span class="value readout-num" class:dim={row.points == null}>{valueText(row)}</span>
          </div>
        {/each}
      </div>
      <p class="readout" aria-live={keyed ? "polite" : "off"}>{readout}</p>
      <p class="visually-hidden" id="{uid}-keys">{t("why-keys")}</p>
      {#if counterfactual}<p class="counter">{counterfactual}</p>{/if}
      <p class="note">
        {t("why-note")}
        {#if (data.subject?.subagent_messages ?? 0) > 0}{t("why-note-subagents")}{/if}
        {#if !data.capacity_measured}{t("why-note-estimated")}{/if}
        {#if scoped}{t("why-note-scoped")}{/if}
        {#if data.limit.kind === "session"}{t("why-note-five")}{/if}
      </p>
    {/if}
  </div>
</section>

<style>
  .head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2) var(--space-3);
    margin-bottom: var(--space-2);
  }
  h3 {
    margin: 0;
    font: var(--type-body-strong, var(--type-body));
  }
  .controls {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
  .body.busy {
    opacity: 0.6;
  }
  .change {
    margin: 0 0 var(--space-2);
    font: var(--type-body);
  }
  .change .dim {
    margin-inline-start: var(--space-1);
  }
  .dim {
    color: var(--text-2);
  }
  .rows {
    display: flex;
    flex-direction: column;
    border-radius: var(--radius-control);
  }
  .rows:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
  }
  .row {
    display: grid;
    grid-template-columns: minmax(8rem, 11.5rem) 1fr 7.5rem;
    align-items: center;
    gap: var(--space-2);
    min-height: 24px;
    padding: 0 var(--space-1);
    border-radius: 2px;
  }
  .row.on {
    background: var(--surface-2);
  }
  .row.apart {
    margin-top: var(--space-1);
    border-top: 1px dashed var(--stroke);
    padding-top: var(--space-1);
  }
  .label {
    font: var(--type-caption);
    color: var(--text-1);
    overflow-wrap: anywhere;
  }
  .row.sub .label {
    padding-inline-start: var(--space-3);
    color: var(--text-2);
  }
  .track {
    position: relative;
    height: 10px;
  }
  .row.sub .track {
    height: 6px;
  }
  .zero {
    position: absolute;
    left: 50%;
    top: -3px;
    bottom: -3px;
    width: 1px;
    background: var(--text-3);
  }
  .bar {
    position: absolute;
    top: 0;
    bottom: 0;
    border-radius: 2px;
    background: var(--series-2);
  }
  .row.sub .bar {
    opacity: 0.6;
  }
  .value {
    text-align: right;
  }
  .readout-num {
    font: 400 12px / 1.2 var(--font-mono);
    white-space: nowrap;
  }
  .readout {
    margin: var(--space-1) 0 0;
    min-height: 18px;
    font: var(--type-caption);
    word-spacing: normal;
  }
  .counter {
    margin: var(--space-2) 0 0;
    font: var(--type-body);
  }
  .note {
    margin: var(--space-2) 0 0;
    font: var(--type-caption);
    color: var(--text-2);
  }
  @media (forced-colors: active) {
    .bar {
      background: CanvasText;
    }
  }
</style>
