import { describe, expect, it } from "vitest";
import { backText, nextOrigin, type Origin, originOf, readOrigin } from "./nav.svelte";
import type { Location } from "./router";

const at = (route: Location["route"], param: string | null = null, query = ""): Location => ({
  route,
  param,
  query,
});

const project: Origin = { href: "#projects/12", route: "projects", item: true, name: "orbit-api" };

describe("originOf", () => {
  it("records the full address and names items only", () => {
    expect(originOf(at("sessions", null, "range=7d"), "ignored")).toEqual({
      href: "#sessions?range=7d",
      route: "sessions",
      item: false,
      name: null,
    });
    expect(originOf(at("projects", "12"), "orbit-api")).toEqual(project);
  });
});

describe("nextOrigin", () => {
  it("keeps the drawer's origin when stepping to a neighbouring window (Step 18i)", () => {
    expect(nextOrigin(null, at("windows", "7"), at("windows", "8"), project, null)).toEqual(
      project,
    );
    // Opening a window from the list is a new origin.
    expect(nextOrigin(null, at("windows"), at("windows", "8"), project, null)?.route).toBe(
      "windows",
    );
    expect(nextOrigin(null, at("windows"), at("windows", "8"), project, null)?.item).toBe(false);
  });

  it("keeps the origin a history entry already holds (back and forward)", () => {
    const next = nextOrigin({ from: project }, at("overview"), at("sessions", "4"), null, null);
    expect(next).toEqual(project);
    // A stored "no origin" stays none.
    expect(
      nextOrigin({ from: null }, at("overview"), at("sessions", "4"), project, null),
    ).toBeNull();
  });

  it("keeps the current origin for a filter change on the same page", () => {
    const next = nextOrigin(
      null,
      at("projects", "12"),
      at("projects", "12", "range=all"),
      project,
      "x",
    );
    expect(next).toBe(project);
  });

  it("records the previous page when the page or item changes", () => {
    const next = nextOrigin(null, at("projects", "12"), at("sessions", "4"), null, "orbit-api");
    expect(next).toEqual(project);
    expect(nextOrigin(null, at("sessions", "4"), at("sessions", "5"), null, "fix")?.href).toBe(
      "#sessions/4",
    );
  });
});

describe("readOrigin", () => {
  it("tells unset from none and rejects malformed state", () => {
    expect(readOrigin(null)).toBeUndefined();
    expect(readOrigin({})).toBeUndefined();
    expect(readOrigin({ from: null })).toBeNull();
    expect(readOrigin({ from: "x" })).toBeUndefined();
    expect(
      readOrigin({ from: { href: 1, route: "projects", item: true, name: null } }),
    ).toBeUndefined();
    expect(readOrigin({ from: project })).toEqual(project);
  });
});

describe("backText", () => {
  it("names an item it came from, or its kind while unnamed", () => {
    expect(backText(project, "#sessions/4")).toEqual({
      key: "back-to-project",
      args: { name: "orbit-api" },
    });
    expect(backText({ ...project, name: null }, "#sessions/4")).toEqual({
      key: "back-to-project-item",
    });
    expect(
      backText({ href: "#windows/7", route: "windows", item: true, name: null }, "#x"),
    ).toEqual({
      key: "back-to-window",
    });
  });

  it("names a list page after it", () => {
    const list: Origin = { href: "#overview", route: "overview", item: false, name: null };
    expect(backText(list, "#sessions/4")).toEqual({ key: "back-to-overview" });
  });

  it("is not a way back to the page itself or to the settings", () => {
    expect(backText(project, "#projects/12")).toBeNull();
    expect(
      backText({ href: "#settings/general", route: "settings", item: true, name: null }, "#x"),
    ).toBeNull();
    expect(backText(null, "#x")).toBeNull();
  });
});
