import { describe, expect, it } from "vitest";
import { parseOverviewQuery, toOverviewQuery } from "./chart";

describe("overview chart query", () => {
  it("writes nothing for the defaults", () => {
    expect(parseOverviewQuery("")).toEqual({ chart: "week", scoped: false, sel: null });
    expect(toOverviewQuery({ chart: "week", scoped: false, sel: null })).toBe("");
  });

  it("keeps the range and the scoped line (Step 18i)", () => {
    const q = parseOverviewQuery("chart=30d&scoped=1");
    expect(q).toEqual({ chart: "30d", scoped: true, sel: null });
    expect(toOverviewQuery(q)).toBe("chart=30d&scoped=1");
    expect(parseOverviewQuery("chart=9d&scoped=yes")).toEqual({
      chart: "week",
      scoped: false,
      sel: null,
    });
  });

  it("keeps the explained range (Step 18m)", () => {
    const q = parseOverviewQuery("chart=7d&sel=1000-4000");
    expect(q.sel).toEqual({ from: 1000, to: 4000 });
    expect(toOverviewQuery(q)).toBe("chart=7d&sel=1000-4000");
    expect(parseOverviewQuery("sel=4000-1000").sel).toBeNull();
    expect(parseOverviewQuery("sel=x").sel).toBeNull();
  });
});
