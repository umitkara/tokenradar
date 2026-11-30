import { readdirSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
import { FluentResource } from "@fluent/bundle";
import { render } from "svelte/server";
import { describe, expect, it } from "vitest";
import { extendI18n, initI18n, t } from "../../lib/i18n/i18n.svelte";
import { settingsCatalog } from "../settings/catalog";
import { TABS, tabKey } from "../settings/tabs";
import { messages as mainEn } from "./catalog-en";
import { messages as mainTr } from "./catalog-tr";
import Settings from "./routes/Settings.svelte";

const mainCatalog = { en: mainEn, tr: mainTr };
const LOCALES = resolve(import.meta.dirname, "../../../../locales");

function ids(locale: string, file: string): string[] {
  const resource = new FluentResource(readFileSync(resolve(LOCALES, locale, file), "utf8"));
  return (resource as unknown as { body: { id: string }[] }).body.map((m) => m.id);
}

describe("the settings in the main window", () => {
  it("adds its messages to the window's, once", () => {
    initI18n(mainCatalog, "tr");
    expect(t("tab-privacy")).toBe("tab-privacy");
    extendI18n(settingsCatalog);
    extendI18n(settingsCatalog);
    expect(TABS.map((tab) => t(tabKey(tab)))).toEqual([
      "Genel",
      "Veri kaynakları",
      "Statusline",
      "Bildirimler",
      "Gizlilik ve veri",
      "Hakkında",
    ]);
    expect(t("main-nav-back")).toBe("Geri");
  });

  // One bundle holds all four files; a second definition of a message would be dropped.
  it("shares no message id with the window's other files", () => {
    for (const locale of readdirSync(LOCALES)) {
      const seen = new Map<string, string>();
      for (const file of ["common.ftl", "panel.ftl", "main.ftl", "settings.ftl"]) {
        for (const id of ids(locale, file)) {
          expect(seen.get(id), `${locale}: ${id} in ${file}`).toBeUndefined();
          seen.set(id, file);
        }
      }
    }
  });

  it("renders the section the address names", () => {
    initI18n(mainCatalog, "tr");
    extendI18n(settingsCatalog);
    const about = render(Settings, { props: { param: "about", query: "" } }).body;
    const fallback = render(Settings, { props: { param: "nope", query: "" } }).body;
    const general = render(Settings, { props: { param: "general", query: "" } }).body;
    expect(fallback).toBe(general);
    expect(about).not.toBe(general);
  });
});
