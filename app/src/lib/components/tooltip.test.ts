import { describe, expect, it } from "vitest";
import { TIP_GAP, tipPosition } from "./tooltip";

const view = { width: 900, height: 600 };
const tip = { width: 200, height: 24 };

describe("tipPosition", () => {
  it("sits above the trigger, centered on it", () => {
    const at = tipPosition({ left: 400, top: 300, width: 28, height: 28 }, tip, view, "above");
    expect(at).toEqual({ left: 314, top: 300 - 24 - TIP_GAP });
  });

  it("goes below when there is no room above", () => {
    const at = tipPosition({ left: 400, top: 10, width: 28, height: 28 }, tip, view, "above");
    expect(at.top).toBe(10 + 28 + TIP_GAP);
  });

  it("goes above when a tip placed below would leave the window", () => {
    const at = tipPosition({ left: 400, top: 570, width: 28, height: 28 }, tip, view, "below");
    expect(at.top).toBe(570 - 24 - TIP_GAP);
  });

  it("keeps the preferred side when neither fits", () => {
    const small = { width: 900, height: 40 };
    expect(tipPosition({ left: 400, top: 6, width: 28, height: 28 }, tip, small, "below").top).toBe(
      38,
    );
    expect(tipPosition({ left: 400, top: 6, width: 28, height: 28 }, tip, small, "above").top).toBe(
      -22,
    );
  });

  // The statusline's export and import buttons sit at the window's right edge (18c handoff).
  it("stays inside the window at its right and left edges", () => {
    const right = tipPosition({ left: 860, top: 300, width: 28, height: 28 }, tip, view, "above");
    expect(right.left).toBe(900 - 200 - TIP_GAP);
    const left = tipPosition({ left: 2, top: 300, width: 28, height: 28 }, tip, view, "above");
    expect(left.left).toBe(TIP_GAP);
  });
});
