import { describe, expect, it } from "vitest";
import type { PaceWeek, WeekPace } from "../ipc/bindings";
import {
  DAY,
  dayTicks,
  isLastWeek,
  layerWindow,
  nearestLayer,
  paceLayout,
  paceSentence,
  previousAlpha,
} from "./pace";

const WEEK = 7 * DAY;

function week(
  id: number,
  start: number,
  values: (number | null)[],
  at_now: number | null,
): PaceWeek {
  return {
    window_id: id,
    starts_at: start,
    resets_at: start + WEEK,
    peak_percent: 50,
    values,
    at_now,
  };
}

function pace(previous: number, over: Partial<WeekPace> = {}): WeekPace {
  const start = 10 * WEEK;
  const lines = Array.from({ length: Math.min(previous, 4) }, (_, k) =>
    week(9 - k, start - (k + 1) * WEEK, [0, 10 + k, 20 + k], 15 + k),
  );
  return {
    starts_at: start,
    resets_at: start + WEEK,
    now_offset: DAY,
    offsets: [0, DAY, 2 * DAY],
    current: week(10, start, [0, 8, null], 8),
    lines,
    band:
      previous > 4
        ? { low: [0, 5, 9], high: [0, 30, 44], weeks: previous - 4, from: 0, to: 1 }
        : null,
    unmeasured: 0,
    scoped: [],
    generated_at: start + DAY,
    ...over,
  };
}

describe("paceLayout", () => {
  it("draws the band first, previous weeks oldest first and this week on top", () => {
    const l = paceLayout(pace(6));
    expect(l.layers.map((x) => x.key)).toEqual([
      "low",
      "high",
      "line-3",
      "line-2",
      "line-1",
      "line-0",
      "current",
    ]);
    expect(l.span).toBe(WEEK);
    expect(l.now).toBe(DAY);
  });

  it("has only this week with no previous one", () => {
    expect(paceLayout(pace(0)).layers.map((x) => x.key)).toEqual(["current"]);
  });

  it("fades older lines and ticks every day", () => {
    expect(previousAlpha(0)).toBeGreaterThan(previousAlpha(3));
    expect(previousAlpha(9)).toBe(previousAlpha(3));
    expect(dayTicks(WEEK)).toHaveLength(7);
  });
});

describe("paceSentence", () => {
  it("compares with last week at the same point", () => {
    const s = paceSentence(pace(2));
    expect(s).toMatchObject({ kind: "compare", before: 15, now: 8, last: true });
  });

  it("names an older week when the last one was not measured", () => {
    const p = pace(2);
    const older = p.lines.slice(1);
    expect(paceSentence({ ...p, lines: older })).toMatchObject({ kind: "compare", last: false });
    expect(isLastWeek({ ...p, lines: older })).toBe(false);
  });

  it("says first, gap and empty", () => {
    expect(paceSentence(pace(0)).kind).toBe("first");
    const p = pace(1);
    const gap = { ...p, lines: [{ ...(p.lines[0] as PaceWeek), at_now: null }] };
    expect(paceSentence(gap).kind).toBe("gap");
    expect(paceSentence({ ...p, current: null }).kind).toBe("empty");
  });
});

describe("scoped pace layers (Step 18i)", () => {
  const scoped = [{ scope: { model: "Fable" }, window_id: 77, values: [0, 20, 40], at_now: 20 }];

  it("draws the scoped limits only when asked, on top", () => {
    const p = pace(2, { scoped });
    expect(paceLayout(p).layers.some((l) => l.role === "scoped")).toBe(false);
    const layers = paceLayout(p, true).layers;
    expect(layers.at(-1)?.role).toBe("scoped");
    expect(layers.at(-1)?.key).toBe("scoped-Fable");
    const top = layers.at(-1);
    expect(top && layerWindow(top)).toBe(77);
  });

  it("picks the line nearest to the pointer and skips the band edges", () => {
    const layers = paceLayout(pace(6, { scoped }), true).layers;
    // At day 1: this week 8, scoped 20, previous weeks 10–13, band 5–30.
    expect(nearestLayer(layers, 1, 21)?.role).toBe("scoped");
    expect(nearestLayer(layers, 1, 7)?.role).toBe("current");
    const near = nearestLayer(layers, 1, 7);
    expect(near && layerWindow(near)).toBe(10);
    expect(nearestLayer(layers, 2, 50)?.role).toBe("scoped");
    expect(nearestLayer([], 0, 0)).toBeNull();
  });
});
