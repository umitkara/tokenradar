// The weekly summary card, loaded on first use with the notification's messages (Step 18g-b):
// neither belongs in the main window's first paint. Also keeps the windows page card's "closed"
// choice: the week whose card the user closed (a newer week's card shows again).

import type { Component } from "svelte";
import { extendI18n } from "../../../lib/i18n/i18n.svelte";
import type { WeeklySummary } from "../../../lib/ipc/bindings";

export type DigestCardComponent = Component<{
  summary: WeeklySummary;
  last: boolean;
  href?: string;
  ondismiss?: () => void;
}>;

let loading: Promise<DigestCardComponent> | null = null;

export function loadDigestCard(): Promise<DigestCardComponent> {
  loading ??= Promise.all([import("./DigestCard.svelte"), import("./digestCatalog")]).then(
    ([card, catalog]) => {
      extendI18n(catalog.notifyCatalog);
      return card.default as DigestCardComponent;
    },
  );
  return loading;
}

const DISMISSED = "tokenradar.digest.dismissed";

/** The window whose card was closed on the windows page; `null` if none (or no storage). */
export function dismissedDigest(): number | null {
  try {
    const n = Number(localStorage.getItem(DISMISSED));
    return Number.isSafeInteger(n) && n > 0 ? n : null;
  } catch {
    return null;
  }
}

export function dismissDigest(windowId: number): void {
  try {
    localStorage.setItem(DISMISSED, String(windowId));
  } catch {
    // No storage: the card stays closed until the page reloads.
  }
}

const DAY = 86_400_000;

/** Whether a summary is of the week that just ended (titled like the toast). */
export function isLastWeek(summary: WeeklySummary, now: number): boolean {
  return now - summary.resets_at < 7 * DAY;
}
