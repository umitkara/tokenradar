import { describe, expect, it } from "vitest";
import { isMenuKey, menuMove, menuPosition, pointAnchor } from "./menu";
import { TIP_GAP } from "./tooltip";

const view = { width: 900, height: 600 };
const menu = { width: 220, height: 200 };

describe("menuPosition", () => {
  it("opens below and to the right of a click", () => {
    expect(menuPosition(pointAnchor(100, 120), menu, view)).toEqual({ left: 100, top: 120 });
  });

  it("opens below a button, starting at its left edge", () => {
    const at = menuPosition({ left: 300, top: 100, width: 24, height: 24 }, menu, view);
    expect(at).toEqual({ left: 300, top: 124 });
  });

  it("flips above at the window's bottom edge", () => {
    expect(menuPosition(pointAnchor(100, 500), menu, view).top).toBe(300);
  });

  it("ends at the anchor's right edge at the window's right edge", () => {
    const at = menuPosition({ left: 860, top: 100, width: 24, height: 24 }, menu, view);
    expect(at.left).toBe(860 + 24 - 220);
  });

  it("stays inside a window too small for either side", () => {
    const small = { width: 300, height: 260 };
    const at = menuPosition(pointAnchor(290, 150), menu, small);
    expect(at.left).toBeGreaterThanOrEqual(TIP_GAP);
    expect(at.left + menu.width).toBeLessThanOrEqual(small.width - TIP_GAP);
    expect(at.top).toBeGreaterThanOrEqual(TIP_GAP);
    expect(at.top + menu.height).toBeLessThanOrEqual(small.height - TIP_GAP);
  });
});

describe("menuMove", () => {
  // The second item is disabled.
  const disabled = [false, true, false, false];

  it("skips disabled items and wraps around", () => {
    expect(menuMove("ArrowDown", 0, disabled)).toBe(2);
    expect(menuMove("ArrowDown", 3, disabled)).toBe(0);
    expect(menuMove("ArrowUp", 2, disabled)).toBe(0);
    expect(menuMove("ArrowUp", 0, disabled)).toBe(3);
  });

  it("jumps to the first and last enabled item", () => {
    expect(menuMove("Home", 3, [true, false, false])).toBe(1);
    expect(menuMove("End", 0, [false, false, true])).toBe(1);
  });

  it("ignores other keys and menus without enabled items", () => {
    expect(menuMove("a", 0, disabled)).toBeNull();
    expect(menuMove("ArrowDown", 0, [true, true])).toBeNull();
    expect(menuMove("ArrowDown", 0, [])).toBeNull();
  });
});

describe("isMenuKey", () => {
  const key = (k: string, mods: Partial<KeyboardEvent> = {}) => ({
    key: k,
    shiftKey: false,
    ctrlKey: false,
    altKey: false,
    metaKey: false,
    ...mods,
  });

  it("is Shift+F10 or the context-menu key, without other modifiers", () => {
    expect(isMenuKey(key("F10", { shiftKey: true }))).toBe(true);
    expect(isMenuKey(key("ContextMenu"))).toBe(true);
    expect(isMenuKey(key("F10"))).toBe(false);
    expect(isMenuKey(key("F10", { shiftKey: true, ctrlKey: true }))).toBe(false);
  });
});
