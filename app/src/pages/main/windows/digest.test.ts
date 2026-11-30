import { beforeEach, describe, expect, it } from "vitest";
import { extendI18n, initI18n, setLocale } from "../../../lib/i18n/i18n.svelte";
import type { WeeklySummary } from "../../../lib/ipc/bindings";
import { messages as mainEn } from "../catalog-en";
import { messages as mainTr } from "../catalog-tr";
import { summaryText } from "./digest";
import { notifyCatalog } from "./digestCatalog";

const mainCatalog = { en: mainEn, tr: mainTr };

beforeEach(() => {
  initI18n(mainCatalog, "en");
  extendI18n(notifyCatalog);
});

/** The first case of notifier/digest_tests.rs, so the drawer says what the toast says. */
function summary(): WeeklySummary {
  return {
    window_id: 1,
    starts_at: 0,
    resets_at: 7 * 86_400_000,
    generated_at: 7 * 86_400_000,
    recomputed: false,
    peak_percent: 64,
    estimated: false,
    hit_limit: false,
    hit_at: null,
    cost: 123_000_000,
    scoped: [
      {
        window_id: 2,
        scope: { model: "Fable" },
        peak_percent: 40,
        hit_limit: false,
        estimated: false,
      },
    ],
    five_hour: null,
    top_project: { project: { id: 1, name: "radar" }, percent: 30, cost: 1 },
    previous: { window_id: 0, peak_percent: 52, estimated: false, cost: 150_000_000 },
    basis: null,
    change: { peak_points: 12, cost_percent: -18, approx: false },
  };
}

describe("summaryText", () => {
  it("matches the notification's title and body", () => {
    const text = summaryText(summary(), true);
    expect(text.title).toBe("Last week: peak 64%");
    expect(text.lines.join("\n")).toBe(
      "Weekly limit not hit · Fable 40%\n" +
        "$123.00 API-equivalent · Top project: radar\n" +
        "vs previous week: peak +12 pts, cost −18%",
    );
  });

  it("names no week for an older one, and drops the change line without one", () => {
    const text = summaryText({ ...summary(), change: null }, false);
    expect(text.title).toBe("Peak 64%");
    expect(text.lines).toHaveLength(2);
  });

  it("follows the language", () => {
    setLocale("tr");
    const text = summaryText({ ...summary(), estimated: true, hit_limit: null }, true);
    expect(text.title).toBe("Geçen hafta: tepe ≈%64");
    expect(text.lines[0]).toBe("Limite takılıp takılmadığı bilinmiyor (tahmini hafta) · Fable %40");
  });
});
