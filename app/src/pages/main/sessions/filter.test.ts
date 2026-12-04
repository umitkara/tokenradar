import { describe, expect, it } from "vitest";
import {
  DEFAULT_QUERY,
  nextSort,
  parseQuery,
  parseSlot,
  type SessionQuery,
  showsImpact,
  sinceQuery,
  sortsFor,
  spanLabel,
  spanSessionsQuery,
  toFilter,
  toOrder,
  toQuery,
} from "./filter";

const q = (over: Partial<SessionQuery>): SessionQuery => ({ ...DEFAULT_QUERY, ...over });

describe("toQuery / parseQuery", () => {
  it("writes nothing for the defaults", () => {
    expect(toQuery(DEFAULT_QUERY)).toBe("");
    expect(parseQuery("")).toEqual(DEFAULT_QUERY);
  });

  it("round-trips every field in a fixed order", () => {
    const f = q({
      range: "custom",
      from: "2026-11-01",
      to: "2026-11-10",
      project: 12,
      family: "opus",
      live: true,
      q: "a b&c",
      sort: "cost",
      dir: "asc",
    });
    const text = toQuery(f);
    expect(text).toBe(
      "range=custom&from=2026-11-01&to=2026-11-10&project=12&model=opus&live=1&q=a%20b%26c&sort=cost&dir=asc",
    );
    expect(parseQuery(text)).toEqual(f);
  });

  it("falls back to defaults for unknown or malformed values", () => {
    expect(parseQuery("range=year&model=gpt&sort=x&project=-3&live=yes&dir=up")).toEqual(
      DEFAULT_QUERY,
    );
    // "Started" is no longer a sort the list offers (Step 18h).
    expect(parseQuery("sort=started").sort).toBe("last_active");
    expect(parseQuery("project=1.5").project).toBeNull();
    // A custom range needs two real days.
    expect(parseQuery("range=custom&from=2026-02-30&to=2026-03-01")).toEqual(DEFAULT_QUERY);
    expect(parseQuery("range=custom&from=2026-11-01").range).toBe("30d");
  });

  it("orders a reversed custom range", () => {
    const f = parseQuery("range=custom&from=2026-11-10&to=2026-11-01");
    expect([f.from, f.to]).toEqual(["2026-11-01", "2026-11-10"]);
  });

  it("drops a custom range without days and blank search text", () => {
    expect(toQuery(q({ range: "custom" }))).toBe("");
    expect(toQuery(q({ q: "   " }))).toBe("");
  });

  it("round-trips a since range from a link, with the exact moment", () => {
    const at = new Date(2026, 10, 18, 11, 0).getTime();
    expect(sinceQuery(at)).toBe(`range=since&at=${at}`);
    const f = parseQuery(`${sinceQuery(at)}&model=opus`);
    expect(f).toEqual(q({ range: "since", at, family: "opus" }));
    expect(toQuery(f)).toBe(`range=since&at=${at}&model=opus`);
  });

  it("needs a positive whole moment for a since range", () => {
    for (const bad of ["", "at=", "at=-5", "at=0", "at=1.5", "at=12abc", "at=1e12"]) {
      expect(parseQuery(`range=since&${bad}`)).toEqual(DEFAULT_QUERY);
    }
    // `at` without `since` is ignored, and a since range without one is not written.
    expect(parseQuery("at=123").at).toBeNull();
    expect(toQuery(q({ range: "since" }))).toBe("");
  });
});

describe("toFilter", () => {
  const now = new Date(2026, 10, 20, 15, 30);

  it("counts presets back from now and today from local midnight", () => {
    expect(toFilter(q({ range: "7d" }), now).range).toEqual({
      from: now.getTime() - 7 * 86_400_000,
      to: now.getTime(),
    });
    expect(toFilter(q({ range: "today" }), now).range).toEqual({
      from: new Date(2026, 10, 20).getTime(),
      to: now.getTime(),
    });
    expect(toFilter(q({ range: "all" }), now).range).toBeNull();
  });

  it("covers whole local days of a custom range", () => {
    const f = toFilter(q({ range: "custom", from: "2026-11-01", to: "2026-11-10" }), now);
    expect(f.range).toEqual({
      from: new Date(2026, 10, 1).getTime(),
      to: new Date(2026, 10, 11).getTime(),
    });
  });

  it("starts a since range at its moment and ends it now", () => {
    const at = new Date(2026, 10, 18, 11, 0).getTime();
    expect(toFilter(q({ range: "since", at }), now).range).toEqual({ from: at, to: now.getTime() });
    // A moment after now (a clock change) is an empty range, not a reversed one.
    const later = now.getTime() + 1000;
    expect(toFilter(q({ range: "since", at: later }), now).range).toEqual({
      from: later,
      to: later,
    });
  });

  it("trims the search, keeps the rest and lets a locked project win", () => {
    const f = toFilter(q({ q: "  api ", project: 3, family: "sonnet", live: true }), now, 9);
    expect(f).toMatchObject({ search: "api", project: 9, family: "sonnet", live_only: true });
    expect(toFilter(q({ q: " " }), now).search).toBeNull();
  });
});

describe("nextSort / toOrder", () => {
  it("flips the sorted column and starts another one descending", () => {
    const start = { sort: "cost" as const, dir: "desc" as const };
    expect(nextSort(start, "cost")).toEqual({ sort: "cost", dir: "asc" });
    expect(nextSort({ sort: "cost", dir: "asc" }, "cost")).toEqual({ sort: "cost", dir: "desc" });
    expect(nextSort<string>({ sort: "cost", dir: "asc" }, "duration")).toEqual({
      sort: "duration",
      dir: "desc",
    });
  });

  it("gives the backend order", () => {
    expect(toOrder(q({ sort: "duration", dir: "asc" }))).toEqual({ by: "duration", dir: "asc" });
    expect(toOrder(DEFAULT_QUERY)).toEqual({ by: "last_active", dir: "desc" });
  });
});

describe("heat map slot (Step 18i)", () => {
  it("reads and writes a week-day and hour", () => {
    const q = parseQuery("slot=0-14");
    expect(q.slot).toEqual({ weekday: 0, hour: 14 });
    expect(toQuery(q)).toBe("slot=0-14");
    expect(toFilter(q, new Date(0)).slot).toEqual({ weekday: 0, hour: 14 });
  });

  it("reads and writes an hour on every day (Step 18m)", () => {
    const q = parseQuery("slot=14");
    expect(q.slot).toEqual({ weekday: null, hour: 14 });
    expect(toQuery(q)).toBe("slot=14");
    expect(parseQuery("slot=24").slot).toBeNull();
  });

  it("drops a malformed slot", () => {
    for (const raw of ["7-1", "0-24", "a-1", "0-", "-1-2", "0-1-2"]) {
      expect(parseSlot(raw)).toBeNull();
    }
    expect(parseQuery("slot=0-24").slot).toBeNull();
  });

  it("hides the impact sort under a slot and asks for cost instead", () => {
    const q = parseQuery("slot=3-9&sort=impact");
    expect(sortsFor(q)).not.toContain("impact");
    expect(toOrder(q)).toEqual({ by: "cost", dir: "desc" });
    expect(toOrder(parseQuery("sort=impact"))).toEqual({ by: "impact", dir: "desc" });
    expect(sortsFor(DEFAULT_QUERY)).toContain("impact");
  });
});

describe("branch and span (Step 18l)", () => {
  it("round-trips a branch name, case and slashes kept", () => {
    const p = parseQuery("branch=Feat%2FTopic-1");
    expect(p.branch).toEqual({ kind: "named", name: "Feat/Topic-1" });
    expect(parseQuery(toQuery(p)).branch).toEqual(p.branch);
    expect(toFilter(p, new Date(0)).branch).toEqual({ kind: "named", name: "Feat/Topic-1" });
  });

  it("reads `-` as no branch and an empty value as none", () => {
    expect(parseQuery("branch=-").branch).toEqual({ kind: "no_branch" });
    expect(toQuery(q({ branch: { kind: "no_branch" } }))).toBe("branch=-");
    expect(parseQuery("branch=").branch).toBeNull();
  });

  it("round-trips a span and drops a malformed one", () => {
    const p = parseQuery("span=1000-2000");
    expect(p.span).toEqual({ from: 1000, to: 2000 });
    expect(toQuery(p)).toBe("span=1000-2000");
    expect(toFilter(p, new Date(0)).span).toEqual({ from: 1000, to: 2000 });
    for (const bad of ["2000-1000", "1000-1000", "a-b", "1000", "-1000-2000"]) {
      expect(parseQuery(`span=${bad}`).span).toBeNull();
    }
  });

  it("hides the impact sort under a span but not under a branch", () => {
    const spanned = parseQuery("span=1000-2000&sort=impact");
    expect(sortsFor(spanned)).not.toContain("impact");
    expect(toOrder(spanned).by).toBe("cost");
    expect(showsImpact(spanned)).toBe(false);
    const branched = parseQuery("branch=main&sort=impact");
    expect(sortsFor(branched)).toContain("impact");
    expect(toOrder(branched).by).toBe("impact");
    expect(showsImpact(branched)).toBe(true);
  });

  it("labels a day span as its day and a week span as its days", () => {
    const day = { from: new Date(2026, 10, 30).getTime(), to: new Date(2026, 11, 1).getTime() };
    expect(spanLabel("en-US", day)).toBe("Nov 30, 2026");
    const week = { from: new Date(2026, 10, 23).getTime(), to: new Date(2026, 10, 30).getTime() };
    expect(spanLabel("en-US", week)).toMatch(/^Nov 23\s*–\s*29, 2026$/);
  });

  it("shows the times of a span that is not whole days (Step 18m)", () => {
    const span = {
      from: new Date(2026, 11, 3, 14, 0).getTime(),
      to: new Date(2026, 11, 3, 20, 30).getTime(),
    };
    const text = spanLabel("en-GB", span, false);
    expect(text).toContain("14:00");
    expect(text).toContain("20:30");
  });

  it("lists a span's sessions over all time, by cost (Step 18m)", () => {
    const q = new URLSearchParams(spanSessionsQuery({ from: 1000, to: 5000 }));
    expect(q.get("span")).toBe("1000-5000");
    expect(q.get("range")).toBe("all");
    expect(q.get("sort")).toBe("cost");
    expect(parseQuery(spanSessionsQuery({ from: 1000, to: 5000 })).span).toEqual({
      from: 1000,
      to: 5000,
    });
  });
});
