import { describe, expect, it } from "vitest";
import { DEFAULT_TAB, TABS, tabOf } from "./tabs";

describe("tabOf", () => {
  it("reads a known section", () => {
    for (const tab of TABS) expect(tabOf(tab)).toBe(tab);
  });

  it("falls back to the first section", () => {
    for (const param of [null, "", "nope", "General", "toString"]) {
      expect(tabOf(param)).toBe(DEFAULT_TAB);
    }
  });
});
