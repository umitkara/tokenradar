import { describe, expect, it } from "vitest";
import type { Basis } from "../../lib/ipc/bindings";
import { basisStyle, peakStyle } from "./basis";

const basis = (over: Partial<Basis> = {}): Basis => ({
  method: "calibrated",
  confidence: 0.9,
  approx: true,
  dim: false,
  stale: false,
  ...over,
});

describe("basisStyle", () => {
  it("passes the backend's flags through", () => {
    expect(basisStyle(basis({ dim: true, stale: true }))).toEqual({
      approx: true,
      dim: true,
      stale: true,
    });
    expect(basisStyle(basis({ approx: false }))).toEqual({
      approx: false,
      dim: false,
      stale: false,
    });
  });

  it("treats a missing basis as an estimate with nothing behind it", () => {
    expect(basisStyle(null)).toEqual({ approx: true, dim: true, stale: false });
    expect(basisStyle(undefined)).toEqual({ approx: true, dim: true, stale: false });
  });
});

describe("peakStyle", () => {
  it("draws a measured window's peak as a reading, whatever its attribution", () => {
    const w = { estimated: false, basis: basis({ dim: true, stale: true }) };
    expect(peakStyle(w)).toEqual({ approx: false, dim: false, stale: false });
  });

  it("draws an estimated window's peak by its basis, always with ≈", () => {
    const w = { estimated: true, basis: basis({ approx: false, dim: true, stale: true }) };
    expect(peakStyle(w)).toEqual({ approx: true, dim: true, stale: true });
    expect(peakStyle({ estimated: true, basis: null })).toEqual({
      approx: true,
      dim: true,
      stale: false,
    });
  });
});
