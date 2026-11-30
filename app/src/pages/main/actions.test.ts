import { describe, expect, it } from "vitest";
import {
  type ActionApi,
  type ActionId,
  type ActionTarget,
  type ProjectTarget,
  projectMenu,
  runAction,
  type SessionTarget,
  sessionMenu,
} from "./actions";

const session: SessionTarget = {
  kind: "session",
  id: 41,
  uuid: "0b9c1e2a-1234-4abc-9def-0123456789ab",
  name: "Fix the parser",
  running: false,
  deleted: false,
  project: 7,
  inProject: false,
};

const project: ProjectTarget = {
  kind: "project",
  id: 7,
  name: "orbit-api",
  path: "D:\\work\\orbit-api",
  href: "#projects/7?range=30d",
};

const ok = <T>(data: T) => Promise.resolve({ status: "ok" as const, data });

/** Records every call that leaves the page, with its arguments. */
function recorder(overrides: Partial<ActionApi> = {}) {
  const calls: { name: string; args: unknown[] }[] = [];
  const record =
    <R>(name: string, result: () => R) =>
    (...args: unknown[]) => {
      calls.push({ name, args });
      return result();
    };
  const api: ActionApi = {
    openTerminal: record("openTerminal", () => ok(null)),
    resumeSession: record("resumeSession", () => ok(null)),
    openSessionFolder: record("openSessionFolder", () => ok(null)),
    openProjectDir: record("openProjectDir", () => ok(null)),
    copy: record("copy", () => Promise.resolve()),
    navigate: record("navigate", () => undefined),
    ...overrides,
  } as ActionApi;
  return { api, calls };
}

const tr = (key: string) => key;

describe("menus", () => {
  it("lists the session actions in ADR-081's order", () => {
    expect(sessionMenu(session, tr).map((i) => i.id)).toEqual([
      "open",
      "resume",
      "terminal",
      "folder",
      "copy-id",
      "copy-resume",
      "project",
    ]);
    expect(projectMenu(project, tr).map((i) => i.id)).toEqual([
      "open",
      "terminal",
      "folder",
      "copy-path",
      "sessions",
    ]);
  });

  it("disables resume for a running session and a deleted transcript, saying why", () => {
    const running = sessionMenu({ ...session, running: true }, tr).find((i) => i.id === "resume");
    expect(running).toMatchObject({ disabled: true, hint: "action-refused-running" });
    const deleted = sessionMenu({ ...session, deleted: true }, tr).find((i) => i.id === "resume");
    expect(deleted).toMatchObject({ disabled: true, hint: "action-refused-transcript-deleted" });
    expect(sessionMenu(session, tr).find((i) => i.id === "resume")?.disabled).toBe(false);
  });

  it("leaves out the project inside its own page and disables it without one", () => {
    expect(sessionMenu({ ...session, inProject: true }, tr).some((i) => i.id === "project")).toBe(
      false,
    );
    const none = sessionMenu({ ...session, project: null }, tr).find((i) => i.id === "project");
    expect(none?.disabled).toBe(true);
  });
});

describe("runAction", () => {
  it("sends only ids across the bridge, never a path or a command", async () => {
    const { api, calls } = recorder();
    const all: [ActionTarget, ActionId[]][] = [
      [session, ["resume", "terminal", "folder"]],
      [project, ["terminal", "folder"]],
    ];
    for (const [target, actions] of all) {
      for (const a of actions) await runAction(target, a, api);
    }
    expect(calls).toEqual([
      { name: "resumeSession", args: [41] },
      { name: "openTerminal", args: [{ kind: "session", id: 41 }] },
      { name: "openSessionFolder", args: [41] },
      { name: "openTerminal", args: [{ kind: "project", id: 7 }] },
      { name: "openProjectDir", args: [7] },
    ]);
    const sent = JSON.stringify(calls);
    expect(sent).not.toContain("orbit-api");
    expect(sent).not.toContain(session.uuid);
    expect(sent).not.toContain("claude");
  });

  it("reports a start, a refusal and a failure", async () => {
    expect(await runAction(session, "terminal", recorder().api)).toEqual({
      tone: "ok",
      key: "action-started-terminal",
    });
    const refused = recorder({ resumeSession: () => ok("running" as const) });
    expect(await runAction(session, "resume", refused.api)).toEqual({
      tone: "error",
      key: "action-refused-running",
    });
    const failed = recorder({
      openTerminal: () => Promise.resolve({ status: "error" as const, error: "access denied" }),
    });
    expect(await runAction(project, "terminal", failed.api)).toEqual({
      tone: "error",
      key: "action-failed",
      args: { error: "access denied" },
    });
  });

  it("offers to copy the command when claude is not on PATH", async () => {
    const { api } = recorder({ resumeSession: () => ok("claude_not_found" as const) });
    expect(await runAction(session, "resume", api)).toEqual({
      tone: "error",
      key: "action-refused-claude-not-found",
      copy: `claude --resume ${session.uuid}`,
    });
  });

  it("copies on the page and navigates without the backend", async () => {
    const { api, calls } = recorder();
    await runAction(session, "copy-resume", api);
    await runAction(project, "copy-path", api);
    await runAction(session, "project", api);
    await runAction(project, "sessions", api);
    expect(calls).toEqual([
      { name: "copy", args: [`claude --resume ${session.uuid}`] },
      { name: "copy", args: ["D:\\work\\orbit-api"] },
      { name: "navigate", args: ["#projects/7"] },
      { name: "navigate", args: ["#sessions?project=7"] },
    ]);
  });

  it("says a missing project folder is missing", async () => {
    const { api } = recorder({
      openProjectDir: () => Promise.resolve({ status: "error" as const, error: "missing" }),
    });
    expect(await runAction(project, "folder", api)).toEqual({
      tone: "error",
      key: "action-refused-folder-missing",
    });
  });
});
