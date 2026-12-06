#!/usr/bin/env node
// Checks the gzip size of each page entry against docs/performance-budget.md. Reads the Vite
// manifest of a production build (`pnpm -C app build`) and follows static imports, so shared
// chunks count towards every page that loads them. Also fails if the dev-only gallery leaked
// into the build. Exit code 1 on any violation.
//
// The main window has two JS limits (ADR-075): the first load (the entry, the opening page and
// what they share) and the total (every page chunk the entry can `import()`). The window reopens
// on the last page, so every page it can open on is checked; the settings are never restored.
// The window's messages are a chunk per language loaded before the first render (ADR-084): the
// first load and the total count only the larger one (ADR-088).

import { existsSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { gzipSync } from "node:zlib";

const dist = resolve(dirname(fileURLToPath(import.meta.url)), "../app/dist");
const manifestPath = join(dist, ".vite/manifest.json");

const KB = 1024;

/**
 * Gzip budgets in bytes, per entry.
 * - `js`, `css`: the entry with its static imports.
 * - `first`: the entry plus one page it can open on (static imports followed), JS only. Each
 *   page is checked on its own; the largest is reported.
 * - `total`: the entry with every chunk it can import, statically or with `import()`, JS only;
 *   of each language pair (`*-en.ts` / `*-tr.ts`) only the larger one.
 */
const MAIN_PAGES = ["Overview", "Windows", "Sessions", "Projects", "Patterns"].map(
  (name) => `src/pages/main/routes/${name}.svelte`,
);
const BUDGETS = {
  "panel.html": { js: 60 * KB, css: 15 * KB },
  "main.html": {
    first: {
      js: 100 * KB,
      pages: MAIN_PAGES,
      locales: ["src/pages/main/catalog-en.ts", "src/pages/main/catalog-tr.ts"],
    },
    total: { js: 240 * KB },
  },
};

if (!existsSync(manifestPath)) {
  console.error(`No Vite manifest at ${manifestPath}. Run \`pnpm -C app build\` first.`);
  process.exit(1);
}
const manifest = JSON.parse(readFileSync(manifestPath, "utf8"));

/** Static imports; with `dynamic`, also the chunks `import()` can load (lazy pages). */
function collect(key, dynamic, seen = new Set()) {
  if (seen.has(key)) return seen;
  seen.add(key);
  const chunk = manifest[key];
  const deps = [...(chunk?.imports ?? []), ...(dynamic ? (chunk?.dynamicImports ?? []) : [])];
  for (const dep of deps) collect(dep, dynamic, seen);
  return seen;
}

const gz = (file) => gzipSync(readFileSync(join(dist, file)), { level: 9 }).length;
const kb = (n) => `${(n / KB).toFixed(1)} KB`;

/** Gzip JS and CSS, raw other assets, of a set of manifest keys. */
function measure(keys) {
  const files = { js: new Set(), css: new Set(), other: new Set() };
  for (const key of keys) {
    const chunk = manifest[key];
    if (chunk.file.endsWith(".js")) files.js.add(chunk.file);
    for (const css of chunk.css ?? []) files.css.add(css);
    for (const asset of chunk.assets ?? []) files.other.add(asset);
  }
  const size = (set) => [...set].reduce((sum, f) => sum + gz(f), 0);
  const raw = [...files.other].reduce((sum, f) => sum + readFileSync(join(dist, f)).length, 0);
  return { js: size(files.js), css: size(files.css), assets: raw };
}

let failed = false;

function report(ok, label, text) {
  failed ||= !ok;
  console.log(`${ok ? "ok  " : "FAIL"} ${label}: ${text}`);
}

for (const [entry, budget] of Object.entries(BUDGETS)) {
  if (!manifest[entry]) {
    console.error(`${entry}: not in the manifest`);
    failed = true;
    continue;
  }
  if (budget.js !== undefined) {
    const m = measure(collect(entry, false));
    // Entries without a CSS budget report their CSS only (performance-budget.md has none).
    const ok = m.js <= budget.js && (budget.css === undefined || m.css <= budget.css);
    report(
      ok,
      entry,
      `JS ${kb(m.js)} / ${kb(budget.js)}, ` +
        `CSS ${kb(m.css)}${budget.css === undefined ? "" : ` / ${kb(budget.css)}`} (gzip); ` +
        `other assets ${kb(m.assets)} raw`,
    );
  }
  if (budget.first !== undefined) {
    // The entry, and the larger language chunk: one of them is always loaded before the page.
    const base = collect(entry, false);
    let messages = null;
    for (const key of budget.first.locales ?? []) {
      if (!manifest[key]) {
        console.error(`FAIL ${entry}: language chunk ${key} is not in the manifest`);
        failed = true;
        continue;
      }
      const keys = collect(key, false, new Set(base));
      const js = measure(keys).js;
      if (messages === null || js > messages.js) messages = { js, keys };
    }
    const start = messages?.keys ?? base;
    let largest = null;
    for (const page of budget.first.pages) {
      if (!manifest[page]) {
        console.error(`FAIL ${entry}: first-load page ${page} is not in the manifest`);
        failed = true;
        continue;
      }
      const m = measure(collect(page, false, new Set(start)));
      if (largest === null || m.js > largest.js) largest = { ...m, page };
    }
    if (largest !== null) {
      const name = largest.page.split("/").pop().replace(/\.svelte$/, "");
      report(
        largest.js <= budget.first.js,
        `${entry} first load`,
        `JS ${kb(largest.js)} / ${kb(budget.first.js)}, CSS ${kb(largest.css)} (gzip); ` +
          `largest opening page: ${name}`,
      );
    }
  }
  if (budget.total !== undefined) {
    // Every chunk the entry can load, but one language: the window loads the other only when
    // the user switches (ADR-084), so of each `*-en` / `*-tr` pair only the larger counts
    // (Step 18n-b, ADR-088).
    const all = collect(entry, true);
    const pairs = new Map();
    for (const key of all) {
      const m = /^(.*)-(en|tr)\.ts$/.exec(key);
      if (m) pairs.set(m[1], [...(pairs.get(m[1]) ?? []), key]);
    }
    for (const keys of pairs.values()) {
      if (keys.length < 2) continue;
      const sized = keys
        .map((key) => ({ key, js: measure(collect(key, false)).js }))
        .sort((a, b) => b.js - a.js);
      const kept = collect(sized[0].key, false);
      for (const { key } of sized.slice(1)) {
        for (const dep of collect(key, false)) if (!kept.has(dep)) all.delete(dep);
      }
    }
    const m = measure(all);
    report(
      m.js <= budget.total.js,
      `${entry} total`,
      `JS ${kb(m.js)} / ${kb(budget.total.js)}, CSS ${kb(m.css)} (gzip); ` +
        `other assets ${kb(m.assets)} raw`,
    );
  }
}

if (existsSync(join(dist, "gallery.html"))) {
  console.error("FAIL gallery.html is in the production build (development only)");
  failed = true;
}

process.exit(failed ? 1 : 0);
