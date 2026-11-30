// Languages loaded on first use (ADR-084): the main window ships only the language it opens in.

import { describe, expect, it } from "vitest";
import { extendI18n, initI18nLazy, locale, setLocale, t } from "./i18n.svelte";

function deferred() {
  let resolve: (messages: readonly string[]) => void = () => {};
  const promise = new Promise<readonly string[]>((r) => {
    resolve = r;
  });
  return { promise, resolve };
}

describe("lazy languages", () => {
  it("loads only the opening language, the other on the first switch", async () => {
    const calls: string[] = [];
    const tr = deferred();
    await initI18nLazy(
      {
        en: async () => {
          calls.push("en");
          return ["hello = Hello"];
        },
        tr: () => {
          calls.push("tr");
          return tr.promise;
        },
      },
      "en",
    );
    expect(calls).toEqual(["en"]);
    expect(t("hello")).toBe("Hello");

    // A page added its own messages before Turkish arrived; they survive the load.
    extendI18n({ en: ["extra = Extra"], tr: ["extra = Ek"] });
    setLocale("tr");
    // Until the messages arrive the page stays in English rather than showing ids.
    expect(locale()).toBe("en");
    expect(t("hello")).toBe("Hello");
    tr.resolve(["hello = Merhaba"]);
    await tr.promise;
    await Promise.resolve();
    expect(locale()).toBe("tr");
    expect(t("hello")).toBe("Merhaba");
    expect(t("extra")).toBe("Ek");
    expect(calls).toEqual(["en", "tr"]);
  });

  it("lets a later switch win over a slow load", async () => {
    const tr = deferred();
    await initI18nLazy({ en: async () => ["hello = Hello"], tr: () => tr.promise }, "en");
    setLocale("tr");
    setLocale("en");
    tr.resolve(["hello = Merhaba"]);
    await tr.promise;
    await Promise.resolve();
    expect(locale()).toBe("en");
  });
});
