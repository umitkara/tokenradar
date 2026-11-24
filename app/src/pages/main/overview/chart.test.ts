import { describe, expect, it } from "vitest";
import { parseOverviewQuery, toOverviewQuery } from "./chart";

describe("overview chart query", () => {
  it("writes nothing for the defaults", () => {
    expect(parseOverviewQuery("")).toEqual({ chart: "week", scoped: false });
    expect(toOverviewQuery({ chart: "week", scoped: false })).toBe("");
  });

  it("keeps the range and the scoped line (Step 18i)", () => {
    const q = parseOverviewQuery("chart=30d&scoped=1");
    expect(q).toEqual({ chart: "30d", scoped: true });
    expect(toOverviewQuery(q)).toBe("chart=30d&scoped=1");
    expect(parseOverviewQuery("chart=9d&scoped=yes")).toEqual({ chart: "week", scoped: false });
  });
});
