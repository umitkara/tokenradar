import { readdirSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
import { FluentResource } from "@fluent/bundle";
import { describe, expect, it } from "vitest";
import { stripFtl } from "./strip";

const LOCALES = resolve(import.meta.dirname, "../../../../locales");

const parsed = (source: string) => JSON.stringify(new FluentResource(source).body);

describe("stripFtl", () => {
  it("drops comments and the blank lines between entries", () => {
    expect(stripFtl("# Note\n\na = A\n\n## Group\nb = B\r\n")).toBe("a = A\nb = B\n");
  });

  it("keeps a blank line inside a multiline value", () => {
    const source = "a =\n    one\n\n    two\n\nb = B\n";
    expect(stripFtl(source)).toBe("a =\n    one\n\n    two\nb = B\n");
    expect(parsed(stripFtl(source))).toBe(parsed(source));
  });

  it("leaves every message of every locale file as it was", () => {
    for (const locale of readdirSync(LOCALES)) {
      for (const file of readdirSync(resolve(LOCALES, locale))) {
        const source = readFileSync(resolve(LOCALES, locale, file), "utf8");
        const stripped = stripFtl(source);
        expect(parsed(stripped), `${locale}/${file}`).toBe(parsed(source));
        expect(stripped.length).toBeLessThanOrEqual(source.length);
        expect(stripped).not.toMatch(/^#/m);
      }
    }
  });
});
