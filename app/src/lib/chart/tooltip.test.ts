import { describe, expect, it } from "vitest";
import { tipHeight, tipTop } from "./tooltip";

describe("tipTop", () => {
  it("stays at the top while the values are below it", () => {
    expect(tipTop(10, 220, 2, [150, 180])).toBe(14);
    expect(tipTop(10, 220, 2, [])).toBe(14);
  });

  it("moves to the bottom when the values are at the top", () => {
    const h = tipHeight(2);
    expect(tipTop(10, 220, 2, [20, 40])).toBe(10 + 220 - h - 4);
  });

  it("takes the side with fewer values when both hold some", () => {
    expect(tipTop(0, 220, 2, [10, 20, 210])).toBeGreaterThan(100);
    expect(tipTop(0, 220, 2, [10, 200, 210])).toBe(4);
  });

  it("never leaves a plot shorter than the tooltip", () => {
    expect(tipTop(5, 40, 6, [1, 2])).toBe(9);
  });
});
