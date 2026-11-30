// The main window's messages (see pages/panel/catalog.ts), one chunk per language (ADR-084):
// the window ships only the language it opens in; the other loads when the user switches. The
// panel's file is included: the overview's "Now" section is the panel's ring and rows, with the
// same projection and empty-state wording.

import type { CatalogLoaders } from "../../lib/i18n/i18n.svelte";

export const mainCatalog: CatalogLoaders = {
  en: async () => (await import("./catalog-en")).messages,
  tr: async () => (await import("./catalog-tr")).messages,
};
