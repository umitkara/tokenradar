// Step 18f: how an estimate's percent is written. Whole from 10 up, one decimal below.

import { describe, expect, it } from "vitest";
import { estimateDigits, pct } from "./format";

describe("estimateDigits", () => {
  it("keeps one decimal below 10", () => {
    expect(pct("tr", estimateDigits(3.14))).toBe("%3,1");
    expect(pct("en", estimateDigits(3.14))).toBe("3.1%");
    expect(pct("tr", estimateDigits(0.04))).toBe("%0");
  });

  it("rounds to whole from 10 up", () => {
    expect(pct("tr", estimateDigits(42.46))).toBe("%42");
    expect(pct("en", estimateDigits(42.5))).toBe("43%");
    expect(pct("tr", estimateDigits(10.4))).toBe("%10");
  });

  it("switches where one decimal would already show 10", () => {
    // 9.95 prints as "10,0" with one decimal: it is written as the whole 10 instead.
    expect(pct("tr", estimateDigits(9.95))).toBe("%10");
    expect(pct("tr", estimateDigits(9.94))).toBe("%9,9");
  });

  it("rounds negatives away from zero like the positives", () => {
    expect(estimateDigits(-12.5)).toBe(-13);
    expect(estimateDigits(-3.14)).toBe(-3.14);
  });
});
