//! Starts what [`tokenradar_core::launch`] builds: a terminal in a folder, or
//! `claude --resume <id>` (Step 18k, ADR-081). The commands take ids only; folders and session
//! ids come from the database, and the core's refusals are checked again here.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::Deserialize;
use tauri::AppHandle;
use tokenradar_core::domain::{ProjectId, SessionId};
use tokenradar_core::launch::{self, Claude, Launch, Refusal, Terminal};
use tokenradar_core::queries;

use crate::history;

/// What "Open in terminal" opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(tag = "kind", content = "id", rename_all = "snake_case")]
pub enum TerminalTarget {
    Session(SessionId),
    Project(ProjectId),
}

/// A second click on the same action within this time starts nothing.
const REPEAT_GUARD: Duration = Duration::from_millis(1500);

static LAST: Mutex<Option<(String, Instant)>> = Mutex::new(None);

/// `true` when `key` was launched less than [`REPEAT_GUARD`] ago; records it otherwise.
fn repeated(key: &str) -> bool {
    let mut last = LAST
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let now = Instant::now();
    if let Some((k, at)) = last.as_ref()
        && k == key
        && now.duration_since(*at) < REPEAT_GUARD
    {
        return true;
    }
    *last = Some((key.to_owned(), now));
    false
}

fn is_dir(p: &Path) -> bool {
    p.is_dir()
}

fn terminal() -> Terminal {
    let wt = launch::find_windows_terminal(
        std::env::var_os("PATH").as_deref(),
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .as_deref(),
        Path::is_file,
    );
    let root =
        std::env::var_os("SystemRoot").map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from);
    launch::pick_terminal(wt, &root)
}

fn claude() -> Option<Claude> {
    launch::find_claude(
        std::env::var_os("PATH").as_deref(),
        std::env::var_os("PATHEXT").as_deref(),
        Path::is_file,
    )
}

#[cfg(windows)]
fn spawn(l: &Launch) -> std::io::Result<()> {
    use std::os::windows::process::CommandExt as _;
    const CREATE_NEW_CONSOLE: u32 = 0x10;
    let mut cmd = std::process::Command::new(&l.program);
    cmd.args(&l.args).current_dir(&l.cwd);
    if l.new_console {
        cmd.creation_flags(CREATE_NEW_CONSOLE);
    }
    // The child outlives the app; it is not waited for.
    cmd.spawn().map(drop)
}

#[cfg(not(windows))]
fn spawn(_: &Launch) -> std::io::Result<()> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "launching a terminal is Windows-only for now",
    ))
}

/// Opens a terminal in a session's first folder or a project's folder. `Ok(None)` when it
/// started (or a repeated click was ignored), `Ok(Some(_))` when refused.
pub fn open_terminal(app: &AppHandle, target: TerminalTarget) -> Result<Option<Refusal>, String> {
    let dir = match target {
        TerminalTarget::Session(id) => {
            let Some(s) = history::run(app, |q, ctx| {
                queries::session_launch(&q.store, ctx, id, &q.live)
            })?
            else {
                return Ok(Some(Refusal::Unknown));
            };
            match launch::session_folder(&s, is_dir) {
                Ok(d) => d,
                Err(r) => return Ok(Some(r)),
            }
        }
        TerminalTarget::Project(id) => {
            match history::run(app, |q, ctx| queries::project_dir(&q.store, ctx, id))?
                .map(PathBuf::from)
                .filter(|d| d.is_dir())
            {
                Some(d) => d,
                None => return Ok(Some(Refusal::FolderMissing)),
            }
        }
    };
    if repeated(&format!("terminal:{target:?}")) {
        return Ok(None);
    }
    spawn(&launch::terminal_launch(&terminal(), &dir)).map_err(|e| {
        tracing::warn!("open_terminal: {e}");
        e.to_string()
    })?;
    Ok(None)
}

/// The folder a session's terminal opens in (its first folder), for the file manager.
pub fn session_folder(app: &AppHandle, id: SessionId) -> Result<Result<PathBuf, Refusal>, String> {
    let Some(s) = history::run(app, |q, ctx| {
        queries::session_launch(&q.store, ctx, id, &q.live)
    })?
    else {
        return Ok(Err(Refusal::Unknown));
    };
    Ok(launch::session_folder(&s, is_dir))
}

/// Runs `claude --resume <id>` in the session's first folder.
pub fn resume_session(app: &AppHandle, id: SessionId) -> Result<Option<Refusal>, String> {
    let Some(s) = history::run(app, |q, ctx| {
        queries::session_launch(&q.store, ctx, id, &q.live)
    })?
    else {
        return Ok(Some(Refusal::Unknown));
    };
    let (uuid, dir) = match launch::resume_target(&s, is_dir) {
        Ok(t) => t,
        Err(r) => return Ok(Some(r)),
    };
    let Some(claude) = claude() else {
        return Ok(Some(Refusal::ClaudeNotFound));
    };
    if repeated(&format!("resume:{}", id.0)) {
        return Ok(None);
    }
    spawn(&launch::resume_launch(&terminal(), &claude, &dir, &uuid)).map_err(|e| {
        tracing::warn!("resume_session: {e}");
        e.to_string()
    })?;
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quick_second_click_is_ignored_but_another_action_is_not() {
        assert!(!repeated("test:a"));
        assert!(repeated("test:a"));
        assert!(!repeated("test:b"));
        assert!(
            !repeated("test:a"),
            "a different key in between resets the guard"
        );
    }
}
