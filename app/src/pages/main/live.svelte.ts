// Live refresh and freshness for the main window's pages (Step 18f).
//
// - A page reloads on the core events that change what it shows, at most every 10 s (ADR-067,
//   ADR-068), and in full when the window becomes visible again. A manual refresh skips the wait.
// - Each load reports the backend's `generated_at` of what it got, or `null` when it failed. The
//   page on screen mirrors that into `fresh`, which the shell shows next to the page title
//   ("Updated 14:32", or "Couldn't refresh · Retry" while the old data stays on screen).
// - The window drawer keeps its own state (`live.state`) and shows it in its own header.

import type { CoreEvent } from "../../lib/ipc/bindings";
import { subscribeCoreEvents } from "../../lib/ipc/core-events";

export interface Freshness {
  /** `generated_at` of the data on screen; `null` before the first load. */
  at: number | null;
  /** The last load failed (the data on screen, if any, is older). */
  failed: boolean;
  /** A load is running. */
  busy: boolean;
}

/** The page on screen's freshness, for the shell's title row. */
export const fresh = $state<Freshness>({ at: null, failed: false, busy: false });

let owner = 0;
let ownerRefresh: (() => void) | null = null;
let nextId = 0;

/** The title row's refresh button: reloads the page on screen now. */
export function refreshPage(): void {
  ownerRefresh?.();
}

/** Throttle of event-driven reloads (ADR-067). */
export const MIN_GAP_MS = 10_000;

export interface LiveOptions {
  /** Events that change what the page shows. */
  relevant: ReadonlySet<CoreEvent["type"]>;
  /**
   * Runs the page's queries. Returns the `generated_at` of what it got, `null` when it failed,
   * `undefined` when a newer load superseded it (nothing to report).
   */
  load: () => Promise<number | null | undefined>;
  /** The page on screen (not the drawer): mirror into `fresh` for the title row. */
  header?: boolean;
  /** Event-driven reloads only while this holds (a session detail: while the session runs). */
  active?: () => boolean;
}

export interface Live {
  readonly state: Freshness;
  /** Load now (a filter change, a retry, the refresh button); cancels a waiting reload. */
  run: () => Promise<void>;
  /** Starts listening while visible; returns the stop function for the component's teardown. */
  start: () => () => void;
}

export function createLive(opts: LiveOptions): Live {
  const state = $state<Freshness>({ at: null, failed: false, busy: false });
  const id = ++nextId;
  let lastLoad = 0;
  let pending: ReturnType<typeof setTimeout> | null = null;

  const mirror = () => {
    if (opts.header && owner === id) Object.assign(fresh, state);
  };

  async function run(): Promise<void> {
    if (pending) {
      clearTimeout(pending);
      pending = null;
    }
    lastLoad = Date.now();
    state.busy = true;
    mirror();
    const at = await opts.load();
    if (at === undefined) return;
    state.busy = false;
    if (at === null) state.failed = true;
    else {
      state.at = at;
      state.failed = false;
    }
    mirror();
  }

  function schedule() {
    if (pending || opts.active?.() === false) return;
    const wait = Math.max(0, lastLoad + MIN_GAP_MS - Date.now());
    pending = setTimeout(() => {
      pending = null;
      void run();
    }, wait);
  }

  function start(): () => void {
    if (opts.header) {
      owner = id;
      ownerRefresh = () => void run();
      mirror();
    }
    const stop = subscribeCoreEvents({
      onEvent: (e) => {
        if (opts.relevant.has(e.type)) schedule();
      },
      // The first load comes from the page (its filters); this one is the window coming back.
      onResume: () => {
        if (lastLoad > 0) void run();
      },
    });
    return () => {
      stop();
      if (pending) clearTimeout(pending);
      if (owner === id) {
        owner = 0;
        ownerRefresh = null;
        Object.assign(fresh, { at: null, failed: false, busy: false });
      }
    };
  }

  return { state, run, start };
}
