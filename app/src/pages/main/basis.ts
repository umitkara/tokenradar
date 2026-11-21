// How an attributed or estimated value is drawn (Step 18f, ADR-065 `Basis`). The backend decides
// every flag; these helpers only pick the right one for a value and fill in for a missing basis.

import type { Basis } from "../../lib/ipc/bindings";

export interface Shown {
  /** Write `≈`. */
  approx: boolean;
  /** Draw dimmed (`basis.dim`): low confidence or no measurement behind it. */
  dim: boolean;
  /** Computed with an older calibration; mark it "being recomputed". */
  stale: boolean;
}

const MEASURED: Shown = { approx: false, dim: false, stale: false };

/**
 * A share or other attributed value. Without a basis (not attributed yet) it is an estimate
 * with nothing behind it: `≈` and dimmed.
 */
export function basisStyle(basis: Basis | null | undefined): Shown {
  if (!basis) return { approx: true, dim: true, stale: false };
  return { approx: basis.approx, dim: basis.dim, stale: basis.stale };
}

/**
 * A window's peak. A measured window's peak is a reading, whatever its attribution's basis;
 * an estimated window's peak is the estimate its basis describes.
 */
export function peakStyle(w: { estimated: boolean; basis: Basis | null }): Shown {
  return w.estimated ? { ...basisStyle(w.basis), approx: true } : MEASURED;
}
