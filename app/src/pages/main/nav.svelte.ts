// Where "Back" on a detail page leads (Step 18e, ADR-075). The shell records, in each history
// entry's `state`, the page the user came from when they opened a new page or item; a filter
// change on the same page keeps the entry's origin. A detail page reads `nav.from` and names its
// link after it ("← Back to orbit-api"). With no origin (a deep link, a fresh window) a page
// falls back to its own default target.
//
// Pure helpers are exported for tests; the reactive part is the `nav` object.

import { commands } from "../../lib/ipc/bindings";
import { inTauri } from "../../lib/ipc/runtime";
import { hrefFor, type Location, parseHash, type Route, SETTINGS_ROUTE } from "./router";

/** The page a detail was opened from. */
export interface Origin {
  href: string;
  route: Route;
  /** It was an item (`#projects/12`), not a list. */
  item: boolean;
  /** The item's name when its page reported one (a project or session title). */
  name: string | null;
}

export const nav = $state<{
  /** Where the page on screen was opened from. */
  from: Origin | null;
  /** The name of the item on screen, reported by its detail page. */
  name: string | null;
}>({ from: null, name: null });

/**
 * Tells the backend which analysis page is on screen, so a new window reopens there. Called by
 * the shell on every address change and by a list that rewrites its address in place (search).
 * The settings are never reported (ADR-075).
 */
export function reportPage() {
  if (!inTauri() || parseHash(location.hash).route === SETTINGS_ROUTE) return;
  void commands.mainPage(location.hash.replace(/^#/, ""));
}

/** A detail page names its item, so a page opened from it can say "Back to <name>". */
export function setItemName(name: string | null) {
  nav.name = name;
}

/** The origin a page reached from `prev` records. */
export function originOf(prev: Location, name: string | null): Origin {
  return {
    href: hrefFor(prev.route, prev.param, prev.query),
    route: prev.route,
    item: prev.param != null,
    name: prev.param != null ? name : null,
  };
}

/**
 * The origin of the entry just reached: the one it already holds (back and forward), the
 * current one for a filter change on the same page or a step from one window's drawer to its
 * neighbour (Step 18i: "Close" still returns where the drawer was opened), a new one when the
 * page or item changed.
 */
export function nextOrigin(
  saved: unknown,
  prev: Location,
  next: Location,
  current: Origin | null,
  name: string | null,
): Origin | null {
  const stored = readOrigin(saved);
  if (stored !== undefined) return stored;
  if (prev.route === next.route && prev.param === next.param) return current;
  const drawers = prev.route === "windows" && next.route === "windows";
  if (drawers && prev.param != null && next.param != null) return current;
  return originOf(prev, name);
}

/** `history.state.from` if it is an origin (`null` counts: "no origin"); `undefined` if unset. */
export function readOrigin(state: unknown): Origin | null | undefined {
  if (state == null || typeof state !== "object" || !("from" in state)) return undefined;
  const from = (state as { from: unknown }).from;
  if (from === null) return null;
  if (typeof from !== "object") return undefined;
  const o = from as Partial<Origin>;
  return typeof o.href === "string" &&
    typeof o.route === "string" &&
    typeof o.item === "boolean" &&
    (o.name === null || typeof o.name === "string")
    ? (o as Origin)
    : undefined;
}

/**
 * The message key and arguments of a "Back" link to `from`, or `null` when it should not be
 * used (`self`: the page showing the link, which never leads back to itself).
 */
export function backText(
  from: Origin | null,
  self: string,
): { key: string; args?: Record<string, string> } | null {
  if (from == null || from.href === self || from.route === "settings") return null;
  if (!from.item) return { key: `back-to-${from.route}` };
  if (from.route === "projects" || from.route === "sessions") {
    const kind = from.route === "projects" ? "project" : "session";
    // Named when its page had loaded; otherwise "Back to the project".
    return from.name != null
      ? { key: `back-to-${kind}`, args: { name: from.name } }
      : { key: `back-to-${kind}-item` };
  }
  if (from.route === "windows") return { key: "back-to-window" };
  return { key: `back-to-${from.route}` };
}
