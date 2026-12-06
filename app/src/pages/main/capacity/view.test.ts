import { describe, expect, it } from "vitest";
import type { CapacityPeriod, CapacityVerdict, RingPart } from "../../../lib/ipc/bindings";
import {
  barScale,
  barSpan,
  capacityScale,
  changeText,
  defaultPeriod,
  inSubject,
  largestRing,
  limitKey,
  pickLimit,
  pointsText,
  relChange,
  sameLimit,
  scaleAt,
} from "./view";

const WEEKLY = { kind: "weekly_all" as const, scope: null };
const FIVE = { kind: "session" as const, scope: null };
const FABLE = { kind: "weekly_scoped" as const, scope: { model: "Fable" } };

function period(starts: number, over: Partial<CapacityPeriod> = {}): CapacityPeriod {
  return {
    starts_at: starts,
    ends_at: starts + 10,
    open: false,
    status: "measured",
    capacity: { value: 4, low: 3.8, high: 4.2 },
    points: 40,
    days: 6,
    source: "statusline",
    other_surfaces: null,
    plan_changed: false,
    ...over,
  };
}

function verdict(over: Partial<CapacityVerdict> = {}): CapacityVerdict {
  return {
    verdict: "unchanged",
    reason: null,
    change: 0,
    pooled: false,
    subject: null,
    reference: null,
    subject_from: null,
    subject_to: null,
    reference_periods: 4,
    ...over,
  };
}

describe("limits", () => {
  it("keys tell scoped limits apart", () => {
    expect(limitKey(WEEKLY)).toBe("weekly_all");
    expect(limitKey(FABLE)).not.toBe(limitKey({ kind: "weekly_scoped", scope: { model: "Opus" } }));
    expect(sameLimit(FABLE, { kind: "weekly_scoped", scope: { model: "Fable" } })).toBe(true);
  });

  it("keeps the wanted limit only if the account has it", () => {
    const limits = [
      { limit: WEEKLY, retired: false },
      { limit: FABLE, retired: false },
    ];
    expect(pickLimit(limits, FABLE)).toEqual(FABLE);
    expect(pickLimit(limits, FIVE)).toEqual(WEEKLY);
    expect(pickLimit([], FIVE)).toEqual(FIVE);
  });
});

describe("numbers", () => {
  it("writes estimated points with a sign and a real minus", () => {
    expect(pointsText("en", 3.24)).toBe("≈+3.2");
    expect(pointsText("tr", -12.4)).toBe("≈−12");
    expect(pointsText("en", 0)).toBe("≈0");
  });

  it("writes a relative change as a signed whole percent", () => {
    expect(changeText("en", 0.034)).toBe("+3%");
    expect(changeText("tr", -0.18)).toBe("−%18");
  });

  it("has no relative change without both sides", () => {
    expect(relChange(null, 2)).toBeNull();
    expect(relChange(0, 2)).toBeNull();
    expect(relChange(2, 2.2)).toBeCloseTo(0.1);
  });
});

describe("bars", () => {
  const rings: RingPart[] = [
    { ring: "capacity", before: 4, after: 4, points: 12 },
    { ring: "model_mix", before: 1, after: 1, points: -2 },
    { ring: "token_mix", before: 1, after: 1, points: 6 },
  ];

  it("share the largest absolute contribution as scale", () => {
    expect(barScale(rings, [])).toBe(12);
    expect(barScale([], [])).toBe(1);
  });

  it("start at the middle and grow towards their sign", () => {
    expect(barSpan(6, 12)).toEqual({ left: 50, width: 25 });
    expect(barSpan(-6, 12)).toEqual({ left: 25, width: 25 });
    expect(barSpan(null, 12)).toEqual({ left: 50, width: 0 });
  });

  it("skip an unmeasured capacity for the default reading", () => {
    expect(largestRing(rings, true)).toBe(0);
    expect(largestRing(rings, false)).toBe(2);
  });
});

describe("capacity chart", () => {
  it("scales over measured bands and the reference only", () => {
    const ps = [
      period(0),
      period(10, { status: "estimated", capacity: { value: 99, low: 99, high: 99 } }),
    ];
    const s = capacityScale(ps, { value: 5, low: 4.9, high: 5.1 });
    expect(s).not.toBeNull();
    expect(s?.max).toBeLessThan(99);
    expect(s?.min).toBeLessThan(3.8);
    expect(s?.max).toBeGreaterThan(5.1);
  });

  it("has no scale without a measurement", () => {
    expect(capacityScale([period(0, { status: "thin", capacity: null })], null)).toBeNull();
  });

  it("places values from bottom to top, clamped", () => {
    expect(scaleAt(5, { min: 0, max: 10 })).toBe(0.5);
    expect(scaleAt(20, { min: 0, max: 10 })).toBe(1);
  });

  it("starts the reading on the judged period", () => {
    const ps = [period(0), period(10), period(20, { open: true, status: "thin" })];
    const v = verdict({ subject_from: 10, subject_to: 20 });
    expect(inSubject(ps[1] as CapacityPeriod, v)).toBe(true);
    expect(inSubject(ps[2] as CapacityPeriod, v)).toBe(false);
    expect(defaultPeriod(ps, v)).toBe(1);
    expect(defaultPeriod(ps, verdict())).toBe(2);
  });
});
