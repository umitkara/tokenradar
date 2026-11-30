// A session's and a project's actions (Step 18k, ADR-081): the row menu's items and what each
// does. The row menu and the detail pages' action rows share them.
//
// Only ids cross the bridge. The backend reads folders and session ids from the database and
// checks again what the menu shows as disabled; `api` is replaceable so a test can see every
// argument that leaves the page.

import actionsEn from "../../../../locales/en/actions.ftl?raw";
import actionsTr from "../../../../locales/tr/actions.ftl?raw";
import type { MenuItem } from "../../lib/components/RowMenu.svelte";
import { extendI18n } from "../../lib/i18n/i18n.svelte";
import { commands, type Refusal } from "../../lib/ipc/bindings";
import { hrefFor } from "./router";
import { DEFAULT_QUERY, toQuery } from "./sessions/filter";
import { resumeCommand } from "./sessions/view";

// The menu's and the outcomes' messages come with this module, not with the first load.
extendI18n({ en: [actionsEn], tr: [actionsTr] });

export interface SessionTarget {
  kind: "session";
  id: number;
  uuid: string;
  name: string;
  running: boolean;
  deleted: boolean;
  project: number | null;
  /** In a project's own list: "Open project" is where the user already is. */
  inProject: boolean;
}

export interface ProjectTarget {
  kind: "project";
  id: number;
  name: string;
  path: string;
  /** The project page's own query (its range), for "Open". */
  href: string;
}

export type ActionTarget = SessionTarget | ProjectTarget;

export type ActionId =
  | "open"
  | "resume"
  | "terminal"
  | "folder"
  | "copy-id"
  | "copy-resume"
  | "project"
  | "copy-path"
  | "sessions";

/** What happened, as message keys; the page translates. */
export interface Outcome {
  tone: "ok" | "error";
  key: string;
  args?: Record<string, string>;
  /** Offered next to the message: copy this command (no `claude` on PATH). */
  copy?: string;
}

/** The calls an action makes. Every argument is an id. */
export interface ActionApi {
  openTerminal: typeof commands.openTerminal;
  resumeSession: typeof commands.resumeSession;
  openSessionFolder: typeof commands.openSessionFolder;
  openProjectDir: typeof commands.openProjectDir;
  copy: (text: string) => Promise<void>;
  navigate: (href: string) => void;
}

export const liveApi: ActionApi = {
  openTerminal: commands.openTerminal,
  resumeSession: commands.resumeSession,
  openSessionFolder: commands.openSessionFolder,
  openProjectDir: commands.openProjectDir,
  copy: (text) => navigator.clipboard.writeText(text),
  navigate: (href) => {
    location.hash = href;
  },
};

/** Why "Resume" is disabled, as a message key; `null` when it is enabled. */
export function resumeBlock(s: Pick<SessionTarget, "running" | "deleted">): string | null {
  if (s.running) return "action-refused-running";
  if (s.deleted) return "action-refused-transcript-deleted";
  return null;
}

/** The session menu, in ADR-081's order. `tr` translates a key. */
export function sessionMenu(s: SessionTarget, tr: (key: string) => string): MenuItem[] {
  const block = resumeBlock(s);
  const items: MenuItem[] = [
    { id: "open", label: tr("action-open") },
    {
      id: "resume",
      label: tr("action-resume"),
      disabled: block != null,
      hint: tr(block ?? "action-resume-tip"),
    },
    { id: "terminal", label: tr("action-terminal"), hint: tr("action-terminal-session-tip") },
    { id: "folder", label: tr("session-open-dir") },
    { id: "copy-id", label: tr("session-copy-id"), separated: true },
    { id: "copy-resume", label: tr("session-copy-resume") },
  ];
  if (!s.inProject) {
    items.push({
      id: "project",
      label: tr("session-open-project"),
      disabled: s.project == null,
      separated: true,
    });
  }
  return items;
}

/** The project menu, in ADR-081's order. */
export function projectMenu(_: ProjectTarget, tr: (key: string) => string): MenuItem[] {
  return [
    { id: "open", label: tr("action-open") },
    { id: "terminal", label: tr("action-terminal") },
    { id: "folder", label: tr("session-open-dir") },
    { id: "copy-path", label: tr("project-copy-path"), separated: true },
    { id: "sessions", label: tr("action-list-sessions"), separated: true },
  ];
}

export function menuFor(target: ActionTarget, tr: (key: string) => string): MenuItem[] {
  return target.kind === "session" ? sessionMenu(target, tr) : projectMenu(target, tr);
}

const REFUSALS: Record<Refusal, string> = {
  unknown: "action-refused-unknown",
  running: "action-refused-running",
  transcript_deleted: "action-refused-transcript-deleted",
  invalid_id: "action-refused-invalid-id",
  folder_missing: "action-refused-folder-missing",
  claude_not_found: "action-refused-claude-not-found",
};

type Result<T, E> = { status: "ok"; data: T } | { status: "error"; error: E };

/** A launch's result as an outcome: started, refused (and why) or failed. */
function launched(result: Result<Refusal | null, string>, started: string, uuid?: string): Outcome {
  if (result.status === "error") {
    return { tone: "error", key: "action-failed", args: { error: result.error } };
  }
  const refusal = result.data;
  if (refusal == null) return { tone: "ok", key: started };
  const outcome: Outcome = { tone: "error", key: REFUSALS[refusal] };
  if (refusal === "claude_not_found" && uuid) outcome.copy = resumeCommand(uuid);
  return outcome;
}

async function copied(api: ActionApi, text: string): Promise<Outcome> {
  try {
    await api.copy(text);
    return { tone: "ok", key: "main-copied" };
  } catch {
    return { tone: "error", key: "main-copy-failed" };
  }
}

/** Runs `action` on `target`; `null` when there is nothing to report (it navigated). */
export async function runAction(
  target: ActionTarget,
  action: ActionId,
  api: ActionApi = liveApi,
): Promise<Outcome | null> {
  if (target.kind === "session") {
    const s = target;
    switch (action) {
      case "open":
        api.navigate(hrefFor("sessions", String(s.id)));
        return null;
      case "resume": {
        // The menu disables it; a stale menu still asks the backend, which refuses.
        return launched(await api.resumeSession(s.id), "action-started-resume", s.uuid);
      }
      case "terminal":
        return launched(
          await api.openTerminal({ kind: "session", id: s.id }),
          "action-started-terminal",
        );
      case "folder":
        return launched(await api.openSessionFolder(s.id), "action-started-folder");
      case "copy-id":
        return copied(api, s.uuid);
      case "copy-resume":
        return copied(api, resumeCommand(s.uuid));
      case "project":
        if (s.project != null) api.navigate(hrefFor("projects", String(s.project)));
        return null;
      default:
        return null;
    }
  }
  const p = target;
  switch (action) {
    case "open":
      api.navigate(p.href);
      return null;
    case "terminal":
      return launched(
        await api.openTerminal({ kind: "project", id: p.id }),
        "action-started-terminal",
      );
    case "folder": {
      const result = await api.openProjectDir(p.id);
      if (result.status === "ok") return { tone: "ok", key: "action-started-folder" };
      return result.error === "missing"
        ? { tone: "error", key: "action-refused-folder-missing" }
        : { tone: "error", key: "action-failed", args: { error: result.error } };
    }
    case "copy-path":
      return copied(api, p.path);
    case "sessions":
      api.navigate(hrefFor("sessions", null, toQuery({ ...DEFAULT_QUERY, project: p.id })));
      return null;
    default:
      return null;
  }
}
