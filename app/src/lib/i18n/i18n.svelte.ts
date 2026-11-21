// The page's language: one rune-backed state, `t()` for messages and `<html lang>`.
// Each page passes only the `.ftl` domains it uses (see lib/i18n/domains.ts).

import type { FluentBundle } from "@fluent/bundle";
import { type Args, createBundle, format } from "./fluent";
import { estimateDigits, type Locale } from "./format";

export type Catalog = Record<Locale, readonly string[]>;

const state = $state({ locale: "en" as Locale, hour12: false, revision: 0 });
let catalog: Catalog = { en: [], tr: [] };
const bundles = new Map<Locale, FluentBundle>();

/** Registers the page's messages. Call once, before the first render. */
export function initI18n(messages: Catalog, locale: Locale, hour12 = false): void {
  catalog = messages;
  bundles.clear();
  setLocale(locale, hour12);
}

/**
 * Adds messages a lazily loaded page brings (the main window's settings). Adding the same text
 * again does nothing; every `t()` in a template re-renders.
 */
export function extendI18n(messages: Catalog): void {
  let changed = false;
  for (const l of Object.keys(messages) as Locale[]) {
    const added = messages[l].filter((source) => !catalog[l].includes(source));
    if (added.length === 0) continue;
    catalog = { ...catalog, [l]: [...catalog[l], ...added] };
    bundles.delete(l);
    changed = true;
  }
  if (changed) state.revision += 1;
}

/** Switches the language without a reload; every `t()` in a template re-renders. */
export function setLocale(locale: Locale, hour12 = state.hour12): void {
  state.locale = locale;
  state.hour12 = locale === "en" && hour12;
  if (typeof document !== "undefined") document.documentElement.lang = locale;
}

export function locale(): Locale {
  return state.locale;
}

/** English follows the OS region's 12/24-hour choice; Turkish is always 24-hour. */
export function hour12(): boolean {
  return state.hour12;
}

function bundle(l: Locale): FluentBundle {
  let b = bundles.get(l);
  if (!b) {
    b = createBundle(l, catalog[l]);
    bundles.set(l, b);
  }
  return b;
}

/** A localized message. Reactive: reads the current language. */
export function t(key: string, args?: Args): string {
  void state.revision;
  return format(bundle(state.locale), key, args);
}

/**
 * A percentage as the UI writes it (`value-pct`): `≈` and whole numbers for an estimate from 10
 * up, so estimates read like the measured whole-number readings (Step 18f); `–` for none.
 */
export function percentText(pct: number | null | undefined, estimate: boolean): string {
  if (pct == null) return t("value-none");
  return t("value-pct", {
    pct: estimate ? estimateDigits(pct) : pct,
    estimate: estimate ? "yes" : "no",
  });
}

/** Locale-aware upper case: Turkish `i` → `İ`. Never use `toUpperCase()` on UI text. */
export function upper(text: string): string {
  return text.toLocaleUpperCase(state.locale);
}
