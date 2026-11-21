// The settings sections, in navigation order. Kept apart from `view.ts` so the main window's
// shell can list them without loading the settings pages.

export type Tab = "general" | "sources" | "statusline" | "notifications" | "privacy" | "about";

export const TABS: readonly Tab[] = [
  "general",
  "sources",
  "statusline",
  "notifications",
  "privacy",
  "about",
];

export const DEFAULT_TAB: Tab = "general";

/** The section a route parameter names (`#settings/privacy`); anything else is the first. */
export function tabOf(param: string | null): Tab {
  return param !== null && (TABS as readonly string[]).includes(param)
    ? (param as Tab)
    : DEFAULT_TAB;
}

/** The message key of a section's name (`settings.ftl`). */
export function tabKey(tab: Tab): string {
  return `tab-${tab}`;
}
