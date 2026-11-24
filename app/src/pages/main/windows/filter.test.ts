import { describe, expect, it } from "vitest";
import {
  DEFAULT_PATTERNS_QUERY,
  DEFAULT_WINDOWS_QUERY,
  heatSessionsQuery,
  limitKey,
  limitOf,
  parsePatternsQuery,
  parseWindowsQuery,
  resolveSpan,
  spanRange,
  toPatternsQuery,
  toWindowsQuery,
  windowsExport,
} from "./filter";

const DAY = 86_400_000;

describe("windows query", () => {
  it("writes nothing for the defaults", () => {
    expect(toWindowsQuery(DEFAULT_WINDOWS_QUERY)).toBe("");
    expect(parseWindowsQuery("")).toEqual(DEFAULT_WINDOWS_QUERY);
  });

  it("round-trips a tab and a custom range", () => {
    const q = {
      tab: "list" as const,
      range: "custom" as const,
      from: "2026-11-01",
      to: "2026-11-14",
      limit: "model:Fable",
    };
    const text = toWindowsQuery(q);
    expect(text).toBe("tab=list&range=custom&from=2026-11-01&to=2026-11-14&limit=model%3AFable");
    expect(parseWindowsQuery(text)).toEqual(q);
  });

  it("falls back on unreadable values", () => {
    expect(parseWindowsQuery("tab=chart&range=9w")).toEqual(DEFAULT_WINDOWS_QUERY);
    // A custom range without both days is the default range.
    expect(parseWindowsQuery("range=custom&from=2026-11-01").range).toBe("12w");
  });

  it("orders swapped custom days", () => {
    const q = parseWindowsQuery("range=custom&from=2026-11-14&to=2026-11-01");
    expect([q.from, q.to]).toEqual(["2026-11-01", "2026-11-14"]);
  });
});

describe("patterns query", () => {
  it("round-trips the metric", () => {
    expect(toPatternsQuery(DEFAULT_PATTERNS_QUERY)).toBe("");
    const q = { ...DEFAULT_PATTERNS_QUERY, range: "4w" as const, metric: "percent" as const };
    expect(toPatternsQuery(q)).toBe("range=4w&metric=percent");
    expect(parsePatternsQuery("range=4w&metric=percent")).toEqual(q);
    expect(parsePatternsQuery("metric=joules").metric).toBe("cost");
  });

  it("keeps old week links and reads the new one (Step 18g-b)", () => {
    expect(parsePatternsQuery("range=12w")).toEqual(DEFAULT_PATTERNS_QUERY);
    expect(parseWindowsQuery("range=week").range).toBe("week");
    expect(toWindowsQuery({ ...DEFAULT_WINDOWS_QUERY, range: "week" })).toBe("range=week");
  });
});

describe("spanRange", () => {
  const now = new Date(2026, 10, 21, 12, 0);

  it("counts presets back from now", () => {
    expect(spanRange({ range: "4w", from: null, to: null }, now)).toEqual({
      from: now.getTime() - 28 * DAY,
      to: now.getTime(),
    });
    expect(spanRange({ range: "all", from: null, to: null }, now).from).toBe(0);
  });

  it("falls back to whole weeks back from now without the backend", async () => {
    const week = { range: "week" as const, from: null, to: null };
    expect(spanRange(week, now)).toEqual({ from: now.getTime() - 7 * DAY, to: now.getTime() });
    expect(await resolveSpan(week, now)).toEqual(spanRange(week, now));
  });

  it("includes the whole last custom day", () => {
    const r = spanRange({ range: "custom", from: "2026-11-01", to: "2026-11-02" }, now);
    expect(r.from).toBe(new Date(2026, 10, 1).getTime());
    expect(r.to).toBe(new Date(2026, 10, 3).getTime());
  });
});

describe("heat cell sessions link (Step 18i)", () => {
  const slot = { weekday: 4, hour: 9 };
  it("starts a week preset at the aligned span's start", () => {
    const q = parsePatternsQuery("range=4w");
    expect(heatSessionsQuery(q, { from: 1_700_000_000_000, to: 1_800_000_000_000 }, slot)).toBe(
      "range=since&at=1700000000000&slot=4-9&sort=cost",
    );
  });
  it("keeps a custom span's days and opens all time for all", () => {
    const custom = parsePatternsQuery("range=custom&from=2026-11-01&to=2026-11-07");
    expect(heatSessionsQuery(custom, null, slot)).toBe(
      "range=custom&from=2026-11-01&to=2026-11-07&slot=4-9&sort=cost",
    );
    expect(heatSessionsQuery(parsePatternsQuery("range=all"), null, slot)).toBe(
      "range=all&slot=4-9&sort=cost",
    );
  });
  it("falls back to all time without a span", () => {
    expect(heatSessionsQuery(parsePatternsQuery(""), null, slot)).toBe(
      "range=all&slot=4-9&sort=cost",
    );
  });
});

describe("windows limit and export (Step 18i)", () => {
  it("reads the limit keys and drops unreadable ones", () => {
    expect(limitOf("session")).toEqual({ kind: "session", scope: null });
    expect(limitOf("weekly")).toEqual({ kind: "weekly_all", scope: null });
    expect(limitOf("model:Fable")).toEqual({ kind: "weekly_scoped", scope: { model: "Fable" } });
    expect(limitOf("surface:cowork")).toEqual({
      kind: "weekly_scoped",
      scope: { surface: "cowork" },
    });
    for (const bad of ["spend", "model:", "model: x", "x:y", ""]) expect(limitOf(bad)).toBeNull();
    expect(parseWindowsQuery("tab=list&limit=spend").limit).toBeNull();
  });

  it("round-trips a limit through its key", () => {
    for (const key of ["session", "weekly", "model:Fable", "surface:cowork"]) {
      const l = limitOf(key);
      expect(l && limitKey(l)).toBe(key);
    }
    expect(limitKey({ kind: "spend", scope: null })).toBeNull();
  });

  it("exports what the tab shows", () => {
    const range = { from: 1, to: 2 };
    const q = parseWindowsQuery("limit=weekly");
    expect(windowsExport({ ...q, tab: "weeks" }, range)).toEqual({ kind: "weeks", range });
    expect(windowsExport({ ...q, tab: "strip" }, range)).toEqual({
      kind: "windows",
      range,
      limit: { kind: "session", scope: null },
    });
    expect(windowsExport({ ...q, tab: "list" }, range)).toEqual({
      kind: "windows",
      range,
      limit: { kind: "weekly_all", scope: null },
    });
  });
});
