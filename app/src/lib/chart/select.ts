// Range selection on a time chart (Step 18m, ADR-085), shared by `Chart` and `PaceChart`.
//
// - **Pointer.** A drag selects a range; a move shorter than `CLICK_PX` is a click (a band or a
//   pace line opens its window). uPlot draws the box (`cursor.drag.x`, `setScale: false`, so the
//   scale never changes); the box is snapped to 5-minute buckets on release, the grain of cost.
// - **Keyboard.** The plot is one tab stop. ←/→ move the cursor a fixed step (1 h; 6 h past 8
//   days), PageUp/PageDown a day, Home/End to the ends. With Shift they stretch a selection from
//   where it started; Enter explains it (or, without one, does what a click does), Esc clears it.
// - The chart's x is either epoch ms (`Chart`) or ms since the week's start (`PaceChart`); this
//   module only sees x values. The page turns a committed selection into an absolute range.
// - No animation (ADR-019): the box appears and goes in one frame.

import type uPlot from "uplot";

/** Pointer moves shorter than this, in CSS px, are clicks. */
export const CLICK_PX = 4;
/** Cost is stored in 5-minute buckets: a selection is snapped to them. */
export const BUCKET_MS = 300_000;
const HOUR = 3_600_000;
const DAY = 86_400_000;

export interface Span {
  from: number;
  to: number;
}

/** The keyboard's steps for a chart spanning `extent` ms. */
export function keySteps(extent: number): { step: number; page: number } {
  return { step: extent > 8 * DAY ? 6 * HOUR : HOUR, page: DAY };
}

/** `v` on the 5-minute grid that starts at `origin`. */
export function snap(v: number, origin = 0): number {
  return origin + Math.round((v - origin) / BUCKET_MS) * BUCKET_MS;
}

export function spanOf(a: number, b: number): Span {
  return a <= b ? { from: a, to: b } : { from: b, to: a };
}

/** A span snapped outwards to whole buckets, inside `[min, max]`; `null` when nothing is left. */
export function snapSpan(s: Span, min: number, max: number, origin = 0): Span | null {
  const from = Math.max(min, origin + Math.floor((s.from - origin) / BUCKET_MS) * BUCKET_MS);
  const to = Math.min(max, origin + Math.ceil((s.to - origin) / BUCKET_MS) * BUCKET_MS);
  return to > from ? { from, to } : null;
}

export interface KeyState {
  /** Where the keyboard cursor is, x units. */
  cursor: number;
  /** Where a Shift selection started; `null` when none is being stretched. */
  anchor: number | null;
}

export type KeyAction =
  | { kind: "move"; state: KeyState; pending: Span | null }
  | { kind: "commit" }
  | { kind: "click" }
  | { kind: "clear" };

/** What a key does; `null` for a key the chart leaves alone. */
export function keyAction(
  key: string,
  shift: boolean,
  s: KeyState,
  min: number,
  max: number,
  origin = 0,
  hasPending = false,
): KeyAction | null {
  const { step, page } = keySteps(max - min);
  let next: number;
  switch (key) {
    case "ArrowLeft":
      next = s.cursor - step;
      break;
    case "ArrowRight":
      next = s.cursor + step;
      break;
    case "PageUp":
      next = s.cursor - page;
      break;
    case "PageDown":
      next = s.cursor + page;
      break;
    case "Home":
      next = min;
      break;
    case "End":
      next = max;
      break;
    case "Enter":
      return hasPending ? { kind: "commit" } : { kind: "click" };
    case "Escape":
      return { kind: "clear" };
    default:
      return null;
  }
  const cursor = Math.min(
    max,
    Math.max(min, key === "Home" || key === "End" ? next : snap(next, origin)),
  );
  if (!shift) return { kind: "move", state: { cursor, anchor: null }, pending: null };
  const anchor = s.anchor ?? s.cursor;
  const pending = cursor === anchor ? null : spanOf(anchor, cursor);
  return { kind: "move", state: { cursor, anchor }, pending };
}

export interface SelectOptions {
  /** The x range the chart shows. */
  bounds: () => { min: number; max: number };
  /** The bucket grid's origin in x units (a week's start is on it; epoch ms are too). */
  origin?: number;
  /** The committed selection to draw, x units. */
  selected: () => Span | null;
  /** A drag released or Enter pressed: the new selection; `null` clears it. */
  onselect: (span: Span | null) => void;
  /** A click, or Enter without a selection: follow the link under the cursor if there is one. */
  onclick: () => void;
}

/**
 * Glue between uPlot and the helpers above. Create one per chart; pass `drag` and `hooks` into
 * the uPlot options, call `attach` after building, and wire `pointerdown`, `click` and `keydown`
 * on the plot's element.
 */
export class RangeSelect {
  private plot: uPlot | null = null;
  private down: { x: number; y: number } | null = null;
  private moved = false;
  private key: KeyState | null = null;
  private pending: Span | null = null;
  /** Focus came from the pointer: the keyboard cursor stays out of its way. */
  private pointing = false;

  constructor(private readonly opts: SelectOptions) {}

  /** `cursor.drag`: a box along x, the scale untouched. */
  readonly drag = { x: true, y: false, setScale: false, dist: CLICK_PX } as const;

  /** `hooks.setSelect`: a released drag. */
  readonly hooks = {
    setSelect: [(u: uPlot) => this.released(u)],
  };

  /** After the plot is built (or rebuilt by a theme or language change): draw the selection. */
  attach(u: uPlot): void {
    this.plot = u;
    this.draw(this.pending ?? this.opts.selected());
  }

  detach(): void {
    this.plot = null;
  }

  /** Draws `span` as uPlot's box, or hides it. */
  draw(span: Span | null): void {
    const u = this.plot;
    if (!u) return;
    if (!span) {
      u.setSelect({ left: 0, width: 0, top: 0, height: 0 }, false);
      return;
    }
    const left = u.valToPos(span.from, "x");
    const right = u.valToPos(span.to, "x");
    u.setSelect(
      { left, width: Math.max(1, right - left), top: 0, height: u.bbox.height / devicePixelRatio },
      false,
    );
  }

  pointerdown(e: PointerEvent): void {
    this.down = { x: e.clientX, y: e.clientY };
    this.pointing = true;
    this.moved = false;
    this.key = null;
    this.pending = null;
  }

  /** The element's click: a click only when the pointer stayed put. */
  click(e: MouseEvent): void {
    const d = this.down;
    this.down = null;
    if (this.moved || (d && Math.abs(e.clientX - d.x) >= CLICK_PX)) return;
    // uPlot hides its box on mousedown; a click keeps the committed selection.
    this.draw(this.opts.selected());
    this.opts.onclick();
  }

  private released(u: uPlot): void {
    // A programmatic draw passes `fire = false` and never lands here. uPlot also fires on a
    // plain click, with the box it last drew (the committed selection): only a pointer that
    // really moved selects.
    const d = this.down;
    const at = u.cursor.left ?? -1;
    const from = d ? d.x - u.over.getBoundingClientRect().left : at;
    if (!d || at < 0 || Math.abs(at - from) < CLICK_PX) return;
    const { left, width } = u.select;
    if (width < CLICK_PX) return;
    this.moved = true;
    const { min, max } = this.opts.bounds();
    const span = snapSpan(
      spanOf(u.posToVal(left, "x"), u.posToVal(left + width, "x")),
      min,
      max,
      this.opts.origin ?? 0,
    );
    this.draw(span);
    this.opts.onselect(span);
  }

  /** The plot's keydown. Returns the cursor's x when it moved, for the page's live reading. */
  keydown(e: KeyboardEvent): number | null {
    const u = this.plot;
    if (!u) return null;
    this.pointing = false;
    const { min, max } = this.opts.bounds();
    const start = this.key ?? { cursor: this.opts.selected()?.to ?? max, anchor: null };
    const action = keyAction(
      e.key,
      e.shiftKey,
      start,
      min,
      max,
      this.opts.origin ?? 0,
      this.pending != null,
    );
    if (!action) return null;
    e.preventDefault();
    switch (action.kind) {
      case "move":
        this.key = action.state;
        this.pending = action.pending;
        if (action.pending || e.shiftKey) this.draw(action.pending);
        this.cursorTo(action.state.cursor);
        return action.state.cursor;
      case "commit": {
        const span = this.pending ? snapSpan(this.pending, min, max, this.opts.origin ?? 0) : null;
        this.pending = null;
        if (this.key) this.key = { ...this.key, anchor: null };
        this.draw(span);
        this.opts.onselect(span);
        return null;
      }
      case "click":
        this.opts.onclick();
        return null;
      case "clear":
        this.pending = null;
        if (this.key) this.key = { ...this.key, anchor: null };
        this.draw(null);
        this.opts.onselect(null);
        return null;
    }
  }

  /** Focus: show the cursor where the keyboard left it (or at the selection's end, or now). */
  focus(): number | null {
    const u = this.plot;
    // A click focuses the plot too; moving uPlot's cursor then would turn the click into a drag.
    if (!u || this.pointing) return null;
    const { max } = this.opts.bounds();
    const at = this.key?.cursor ?? this.opts.selected()?.to ?? max;
    this.key = { cursor: at, anchor: null };
    this.cursorTo(at);
    return at;
  }

  blur(): void {
    this.key = null;
    this.pointing = false;
    if (this.pending) {
      this.pending = null;
      this.draw(this.opts.selected());
    }
    this.plot?.setCursor({ left: -10, top: -10 });
  }

  private cursorTo(x: number): void {
    const u = this.plot;
    if (!u) return;
    u.setCursor({ left: u.valToPos(x, "x"), top: u.bbox.height / devicePixelRatio / 2 });
  }
}
