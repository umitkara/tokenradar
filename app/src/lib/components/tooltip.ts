// Where a tooltip goes (Step 18d): next to its trigger, inside the window. Pure, so the flip
// and the clamp are tested without a layout engine; `Tooltip.svelte` measures and applies.

export interface Size {
  width: number;
  height: number;
}

export interface Box extends Size {
  left: number;
  top: number;
}

/** Distance from the trigger, and the least distance from the window's edges, in CSS px. */
export const TIP_GAP = 4;

/**
 * The tip's top-left corner in window coordinates.
 *
 * - Vertically: on the preferred side when it fits; otherwise on the other side when that
 *   fits; with room on neither side, the preferred one.
 * - Horizontally: centered on the trigger, then pulled back inside the window.
 */
export function tipPosition(
  anchor: Box,
  tip: Size,
  view: Size,
  placement: "above" | "below",
): { left: number; top: number } {
  const above = anchor.top - tip.height - TIP_GAP;
  const below = anchor.top + anchor.height + TIP_GAP;
  const fitsAbove = above >= TIP_GAP;
  const fitsBelow = below + tip.height <= view.height - TIP_GAP;
  const preferAbove = placement === "above";
  const useAbove = preferAbove ? fitsAbove || !fitsBelow : !fitsBelow && fitsAbove;
  const centered = anchor.left + anchor.width / 2 - tip.width / 2;
  const left = Math.max(TIP_GAP, Math.min(centered, view.width - tip.width - TIP_GAP));
  return { left, top: useAbove ? above : below };
}
