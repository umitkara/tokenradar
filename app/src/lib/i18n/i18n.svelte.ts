// The page's language: one rune-backed state, `t()` for messages and `<html lang>`.
// Each page passes only the `.ftl` domains it uses (see lib/i18n/domains.ts).

import type { FluentBundle } from "@fluent/bundle";
import { type Args, createBundle, format } from "./fluent";
import { estimateDigits, type Locale } from "./format";

export type Catalog = Record<Locale, readonly string[]>;

/**
 * A page's messages per language, loaded on first use (ADR-084): the main window ships only the
 * language it opens in, the other one loads when the user switches.
 */
export type CatalogLoaders = Record<Locale, () => Promise<readonly string[]>>;

const state = $state({ locale: "en" as Locale, hour12: false, revision: 0 });
let catalog: Catalog = { en: [], tr: [] };
const bundles = new Map<Locale, FluentBundle>();
/** With `initI18nLazy`: how to load a language, and which ones are in `catalog`. */
let loaders: CatalogLoaders | null = null;
const loaded = new Set<Locale>();
const loading = new Map<Locale, Promise<void>>();
/** Bumped by every `setLocale`, so a slow load cannot undo a later switch. */
let switching = 0;

/** Registers the page's messages. Call once, before the first render. */
export function initI18n(messages: Catalog, locale: Locale, hour12 = false): void {
  catalog = messages;
  loaders = null;
  loaded.clear();
  loading.clear();
  bundles.clear();
  setLocale(locale, hour12);
}

/** Registers loaders and loads `locale`'s messages; render once it resolves. */
export async function initI18nLazy(load: CatalogLoaders, locale: Locale, hour12 = false) {
  catalog = { en: [], tr: [] };
  loaders = load;
  loaded.clear();
  loading.clear();
  bundles.clear();
  await ensure(locale);
  setLocale(locale, hour12);
}

/** Loads a language's messages once; messages a lazy page added before stay after them. */
function ensure(l: Locale): Promise<void> {
  if (!loaders || loaded.has(l)) return Promise.resolve();
  let pending = loading.get(l);
  if (!pending) {
    pending = loaders[l]().then(
      (messages) => {
        catalog = { ...catalog, [l]: [...messages, ...catalog[l]] };
        loaded.add(l);
        bundles.delete(l);
        state.revision += 1;
      },
      (error: unknown) => {
        // A later switch tries again.
        loading.delete(l);
        throw error;
      },
    );
    loading.set(l, pending);
  }
  return pending;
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

/**
 * Switches the language without a reload; every `t()` in a template re-renders. A language not
 * loaded yet switches once its messages arrive; until then the page stays in the old one.
 */
export function setLocale(locale: Locale, hour12 = state.hour12): void {
  const mine = ++switching;
  const apply = () => {
    if (mine !== switching) return;
    state.locale = locale;
    state.hour12 = locale === "en" && hour12;
    if (typeof document !== "undefined") document.documentElement.lang = locale;
  };
  if (loaders && !loaded.has(locale)) {
    ensure(locale).then(apply, () => {});
    return;
  }
  apply();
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
