import { describe, expect, it } from "vitest";
import {
  DEFAULT_PROJECT_QUERY,
  detailQuery,
  type ProjectQuery,
  parseProjectQuery,
  toProjectFilter,
  toProjectOrder,
  toProjectQuery,
} from "./filter";

const q = (over: Partial<ProjectQuery>): ProjectQuery => ({ ...DEFAULT_PROJECT_QUERY, ...over });

describe("toProjectQuery / parseProjectQuery", () => {
  it("writes nothing for the defaults", () => {
    expect(toProjectQuery(DEFAULT_PROJECT_QUERY)).toBe("");
    expect(parseProjectQuery("")).toEqual(DEFAULT_PROJECT_QUERY);
  });

  it("round-trips every field in a fixed order", () => {
    const f = q({
      range: "custom",
      from: "2026-11-01",
      to: "2026-11-10",
      q: "web/api",
      sort: "impact",
      dir: "asc",
      view: "tree",
      showTemp: true,
    });
    const text = toProjectQuery(f);
    expect(text).toBe(
      "range=custom&from=2026-11-01&to=2026-11-10&q=web%2Fapi&sort=impact&dir=asc&view=tree&temp=1",
    );
    expect(parseProjectQuery(text)).toEqual(f);
  });

  it("falls back to defaults for unknown values", () => {
    expect(parseProjectQuery("sort=size&view=grid&temp=yes&range=2y")).toEqual(
      DEFAULT_PROJECT_QUERY,
    );
  });

  it("writes the 7-day range because the default is 30 days", () => {
    expect(toProjectQuery(q({ range: "7d" }))).toBe("range=7d");
    expect(parseProjectQuery("range=7d").range).toBe("7d");
  });

  it("round-trips the since range of the overview's link", () => {
    const at = new Date(2026, 10, 18, 11, 0).getTime();
    const f = q({ range: "since", at, sort: "impact" });
    const text = toProjectQuery(f);
    expect(text).toBe(`range=since&at=${at}&sort=impact`);
    expect(parseProjectQuery(text)).toEqual(f);
    expect(toProjectFilter(f, new Date(2026, 10, 21, 12)).range?.from).toBe(at);
  });
});

describe("toProjectFilter", () => {
  const now = new Date(2026, 10, 21, 12);

  it("hides temporary folders unless asked", () => {
    expect(toProjectFilter(DEFAULT_PROJECT_QUERY, now).hide_temp).toBe(true);
    expect(toProjectFilter(q({ showTemp: true }), now).hide_temp).toBe(false);
  });

  it("sends a trimmed search or none", () => {
    expect(toProjectFilter(q({ q: "  orbit " }), now).search).toBe("orbit");
    expect(toProjectFilter(q({ q: "   " }), now).search).toBeNull();
  });

  it("has no time range for all time", () => {
    expect(toProjectFilter(q({ range: "all" }), now).range).toBeNull();
    expect(toProjectFilter(DEFAULT_PROJECT_QUERY, now).range).not.toBeNull();
  });
});

describe("detailQuery / toProjectOrder", () => {
  it("carries only the range to a project's page", () => {
    expect(detailQuery(q({ q: "web", sort: "cost", view: "tree", showTemp: true }))).toBe("");
    expect(detailQuery(q({ range: "7d", q: "web" }))).toBe("range=7d");
    expect(detailQuery(q({ range: "custom", from: "2026-11-01", to: "2026-11-10" }))).toBe(
      "range=custom&from=2026-11-01&to=2026-11-10",
    );
  });

  it("gives the backend order", () => {
    expect(toProjectOrder(q({ sort: "sessions", dir: "asc" }))).toEqual({
      by: "sessions",
      dir: "asc",
    });
  });
});
