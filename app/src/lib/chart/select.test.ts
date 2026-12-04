import { describe, expect, it } from "vitest";
import { BUCKET_MS, keyAction, keySteps, snap, snapSpan, spanOf } from "./select";

const HOUR = 3_600_000;
const DAY = 24 * HOUR;
const MIN = 60_000;

describe("range selection helpers (Step 18m)", () => {
  it("steps an hour up to eight days, six hours beyond", () => {
    expect(keySteps(7 * DAY).step).toBe(HOUR);
    expect(keySteps(30 * DAY).step).toBe(6 * HOUR);
    expect(keySteps(30 * DAY).page).toBe(DAY);
  });

  it("snaps to the 5-minute grid of its origin", () => {
    expect(snap(7 * MIN)).toBe(5 * MIN);
    expect(snap(8 * MIN)).toBe(10 * MIN);
    expect(snap(9 * MIN, 2 * MIN)).toBe(7 * MIN);
  });

  it("snaps a span outwards and keeps it inside the chart", () => {
    expect(snapSpan({ from: 3 * MIN, to: 12 * MIN }, 0, DAY)).toEqual({ from: 0, to: 15 * MIN });
    expect(snapSpan({ from: -MIN, to: 2 * MIN }, 0, DAY)).toEqual({ from: 0, to: BUCKET_MS });
    expect(snapSpan({ from: DAY, to: DAY }, 0, DAY)).toBeNull();
  });

  it("orders a span either way", () => {
    expect(spanOf(5, 2)).toEqual({ from: 2, to: 5 });
  });

  it("moves the cursor, clamped, and stretches a selection with Shift", () => {
    const s = { cursor: 10 * HOUR, anchor: null };
    const right = keyAction("ArrowRight", false, s, 0, 7 * DAY);
    expect(right).toEqual({
      kind: "move",
      state: { cursor: 11 * HOUR, anchor: null },
      pending: null,
    });
    expect(keyAction("Home", false, s, 0, 7 * DAY)).toMatchObject({ state: { cursor: 0 } });
    expect(keyAction("ArrowLeft", false, { cursor: 0, anchor: null }, 0, DAY)).toMatchObject({
      state: { cursor: 0 },
    });
    const a = keyAction("ArrowLeft", true, s, 0, 7 * DAY);
    expect(a).toEqual({
      kind: "move",
      state: { cursor: 9 * HOUR, anchor: 10 * HOUR },
      pending: { from: 9 * HOUR, to: 10 * HOUR },
    });
    const b = keyAction("PageUp", true, { cursor: 9 * HOUR, anchor: 10 * HOUR }, 0, 7 * DAY);
    expect(b).toMatchObject({ pending: { from: 0, to: 10 * HOUR } });
  });

  it("commits, clicks and clears", () => {
    const s = { cursor: HOUR, anchor: null };
    expect(keyAction("Enter", false, s, 0, DAY, 0, true)).toEqual({ kind: "commit" });
    expect(keyAction("Enter", false, s, 0, DAY)).toEqual({ kind: "click" });
    expect(keyAction("Escape", false, s, 0, DAY)).toEqual({ kind: "clear" });
    expect(keyAction("a", false, s, 0, DAY)).toBeNull();
  });
});
