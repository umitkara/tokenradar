// Presentation helpers for the capacity card and the week breakdown (Step 18n). Every figure
// comes from the core (`capacity_history`, `week_breakdown`); these only place and word it.

import { estimateDigits, type Locale, num, signed } from "../../../lib/i18n/format";
import type {
  CapacityBand,
  CapacityLimit,
  CapacityPeriod,
  CapacityVerdict,
  LimitRef,
  RingPart,
  TokenPart,
} from "../../../lib/ipc/bindings";

/** A core enum value as a message id part: `no_history` → `no-history` (ids use hyphens). */
export function slug(value: string): string {
  return value.replaceAll("_", "-");
}

/** A stable key for a limit: `weekly_all`, `session`, `weekly_scoped:Fable`. */
export function limitKey(limit: LimitRef): string {
  const kind = typeof limit.kind === "string" ? limit.kind : `other:${limit.kind.other}`;
  const scope = limit.scope ? `:${limit.scope.model ?? ""}/${limit.scope.surface ?? ""}` : "";
  return `${kind}${scope}`;
}

export function sameLimit(a: LimitRef, b: LimitRef): boolean {
  return limitKey(a) === limitKey(b);
}

/** `wanted` if the account has it, else its first limit (the weekly one), else `wanted`. */
export function pickLimit(limits: readonly CapacityLimit[], wanted: LimitRef): LimitRef {
  if (limits.some((l) => sameLimit(l.limit, wanted))) return wanted;
  return limits[0]?.limit ?? wanted;
}

/** `≈ +3.2`, `≈ −12`: an estimated change in points, digits as every estimate (Step 18f). */
export function pointsText(locale: Locale, v: number): string {
  const r = Math.round(estimateDigits(v) * 10) / 10;
  const abs = num(locale, Math.abs(r), r % 1 !== 0 ? 1 : 0);
  const sign = r > 0 ? "+" : r < 0 ? "−" : "";
  return `≈${sign}${abs}`;
}

/** A relative change as a signed whole percent, `+3%` / `−%18`. */
export function changeText(locale: Locale, change: number): string {
  return signed(locale, change * 100, true);
}

/** `after / before − 1`, or `null` when either side is missing or zero. */
export function relChange(before: number | null, after: number | null): number | null {
  if (before == null || after == null || before === 0) return null;
  return after / before - 1;
}

/** The largest absolute contribution, the scale every bar shares; at least 1 point. */
export function barScale(rings: readonly RingPart[], tokens: readonly TokenPart[]): number {
  let max = 1;
  for (const p of [...rings, ...tokens])
    if (p.points != null) max = Math.max(max, Math.abs(p.points));
  return max;
}

/**
 * A bar on a track whose middle is zero: where it starts and how wide it is, in percent of the
 * track. More points go right, fewer go left.
 */
export function barSpan(points: number | null, max: number): { left: number; width: number } {
  if (points == null || max <= 0) return { left: 50, width: 0 };
  const width = (Math.min(Math.abs(points), max) / max) * 50;
  return { left: points < 0 ? 50 - width : 50, width };
}

/** The ring with the largest share of the change: the reading row's default. */
export function largestRing(rings: readonly RingPart[], capacityMeasured: boolean): number {
  let best = -1;
  let size = -1;
  rings.forEach((r, i) => {
    if (r.points == null || (r.ring === "capacity" && !capacityMeasured)) return;
    if (Math.abs(r.points) > size) {
      size = Math.abs(r.points);
      best = i;
    }
  });
  return best;
}

/** The value range the chart shows: measured bands, the reference and the (pooled) subject. */
export function capacityScale(
  periods: readonly CapacityPeriod[],
  reference: CapacityBand | null,
  subject: CapacityBand | null = null,
): { min: number; max: number } | null {
  const values: number[] = [];
  const add = (b: CapacityBand | null) => {
    for (const v of [b?.value, b?.low, b?.high])
      if (v != null && Number.isFinite(v)) values.push(v);
  };
  for (const p of periods) if (p.status === "measured") add(p.capacity);
  add(reference);
  add(subject);
  if (values.length === 0) return null;
  const lo = Math.min(...values);
  const hi = Math.max(...values);
  const pad = Math.max((hi - lo) * 0.15, hi * 0.05, 1e-9);
  return { min: Math.max(0, lo - pad), max: hi + pad };
}

/** `v` on a scale as a fraction from the bottom (0) to the top (1). */
export function scaleAt(v: number, scale: { min: number; max: number }): number {
  const span = scale.max - scale.min;
  return span > 0 ? Math.min(1, Math.max(0, (v - scale.min) / span)) : 0.5;
}

/** Whether a period is (part of) what the verdict judged. */
export function inSubject(p: CapacityPeriod, v: CapacityVerdict): boolean {
  if (v.subject_from == null || v.subject_to == null) return false;
  return p.starts_at >= v.subject_from && p.ends_at <= v.subject_to;
}

/** The period the reading row starts on: the latest judged one, else the latest. */
export function defaultPeriod(periods: readonly CapacityPeriod[], v: CapacityVerdict): number {
  for (let i = periods.length - 1; i >= 0; i--) {
    const p = periods[i];
    if (p && inSubject(p, v)) return i;
  }
  return periods.length - 1;
}

/** "Nov 4 – 11": a period's local days; its end is exclusive (a reset). */
export function periodText(loc: string, p: CapacityPeriod): string {
  const f = new Intl.DateTimeFormat(loc, { day: "numeric", month: "short" });
  return f.formatRange(p.starts_at, Math.max(p.starts_at, p.ends_at - 1));
}
