// Where a row menu goes and how its keys move (Step 18k). Pure, so the flip at the window's
// edges and the key handling are tested without a layout engine; `RowMenu.svelte` measures and
// applies.

import { type Size, TIP_GAP } from "./tooltip";

/** A point (a right click) or a box (a `⋯` button, the active row for Shift+F10). */
export interface Anchor {
  left: number;
  top: number;
  width: number;
  height: number;
}

/**
 * The menu's top-left corner in window coordinates.
 *
 * - Below the anchor and starting at its left edge; above it when it does not fit below but
 *   fits above.
 * - Ending at the anchor's right edge when it does not fit to the right (a `⋯` at the row's
 *   end), then kept inside the window.
 */
export function menuPosition(
  anchor: Anchor,
  menu: Size,
  view: Size,
): { left: number; top: number } {
  const below = anchor.top + anchor.height;
  const above = anchor.top - menu.height;
  const fitsBelow = below + menu.height <= view.height - TIP_GAP;
  const top = fitsBelow || above < TIP_GAP ? below : above;
  const right = anchor.left + menu.width <= view.width - TIP_GAP;
  const left = right ? anchor.left : anchor.left + anchor.width - menu.width;
  return {
    left: Math.max(TIP_GAP, Math.min(left, view.width - menu.width - TIP_GAP)),
    top: Math.max(TIP_GAP, Math.min(top, view.height - menu.height - TIP_GAP)),
  };
}

/** A point as an anchor without size. */
export function pointAnchor(x: number, y: number): Anchor {
  return { left: x, top: y, width: 0, height: 0 };
}

/**
 * The item a key moves the focus to, skipping disabled ones; `null` for other keys.
 * ↑ and ↓ wrap around, Home and End go to the first and last enabled item.
 */
export function menuMove(
  key: string,
  current: number,
  disabled: readonly boolean[],
): number | null {
  const n = disabled.length;
  const enabled = (i: number) => disabled[i] === false;
  const scan = (from: number, step: 1 | -1) => {
    for (let k = 0, i = from; k < n; k++, i = (i + step + n) % n) {
      if (enabled(i)) return i;
    }
    return null;
  };
  switch (key) {
    case "ArrowDown":
      return n === 0 ? null : scan((current + 1 + n) % n, 1);
    case "ArrowUp":
      return n === 0 ? null : scan((current - 1 + n) % n, -1);
    case "Home":
      return scan(0, 1);
    case "End":
      return n === 0 ? null : scan(n - 1, -1);
    default:
      return null;
  }
}

/** Shift+F10 or the context-menu key: open the row menu from the keyboard. */
export function isMenuKey(
  e: Pick<KeyboardEvent, "key" | "shiftKey" | "ctrlKey" | "altKey" | "metaKey">,
): boolean {
  if (e.ctrlKey || e.altKey || e.metaKey) return false;
  return e.key === "ContextMenu" || (e.key === "F10" && e.shiftKey);
}
