//! "Open in terminal" and "Resume" (Step 18k, ADR-081): which terminal and which `claude` to
//! start, with which arguments. The core builds the argument lists and runs the checks; the app
//! only spawns the [`Launch`] it gets.
//!
//! Rules from the spike:
//! - Windows Terminal (`wt.exe`) when it exists, otherwise a new console window.
//! - `wt` splits its command line on `;`, so a `;` in the folder is escaped as `\;`.
//! - `wt` rebuilds the command line it hands to `cmd /C`, so a `.cmd` whose path holds a `cmd`
//!   metacharacter falls back to the console, where Rust's `.cmd` escaping applies.
//! - `claude` is looked up on `PATH` with `PATHEXT`, never in the current folder, so a
//!   `claude.cmd` placed in a project does not run.
//! - Arguments are a list; no shell string is ever built from them.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

/// The terminal a launch opens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Terminal {
    /// `wt.exe`, found on `PATH` or as the app execution alias.
    WindowsTerminal(PathBuf),
    /// A new console window running `cmd.exe` from the system folder.
    Console { cmd: PathBuf },
}

/// The `claude` executable, as `PATH` resolved it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Claude {
    Exe(PathBuf),
    /// A batch shim (`.cmd` or `.bat`), as npm installs it.
    Cmd(PathBuf),
}

/// One process to start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Launch {
    pub program: PathBuf,
    pub args: Vec<OsString>,
    /// The started process's working directory.
    pub cwd: PathBuf,
    /// Start it in a new console window (the console path; `wt` opens its own window).
    pub new_console: bool,
}

/// Why a launch was refused. The frontend's disabled button is not trusted: the command checks
/// again.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum Refusal {
    /// No such session or project in this account.
    Unknown,
    /// The session is running; resuming it would open a second writer on the transcript.
    Running,
    /// Claude Code deleted the transcript, so there is nothing to resume.
    TranscriptDeleted,
    /// The stored session id has characters outside `[A-Za-z0-9-]`.
    InvalidId,
    /// No folder is recorded, or it no longer exists.
    FolderMissing,
    /// `claude` is not on `PATH`.
    ClaudeNotFound,
}

/// What the core knows about a session tree for a launch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionLaunch {
    /// The main session's id, as Claude Code wrote it.
    pub uuid: String,
    /// The main session's first working directory, else its project's path.
    pub dir: Option<String>,
    pub running: bool,
    pub transcript_deleted: bool,
}

/// A session id `claude --resume` may receive: a non-empty run of `[A-Za-z0-9-]`.
pub fn valid_session_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

/// The folder to open a session's terminal in.
pub fn session_folder(
    s: &SessionLaunch,
    is_dir: impl Fn(&Path) -> bool,
) -> Result<PathBuf, Refusal> {
    s.dir
        .as_deref()
        .map(PathBuf::from)
        .filter(|d| is_dir(d))
        .ok_or(Refusal::FolderMissing)
}

/// The id and folder to resume a session with, or why it cannot be resumed.
pub fn resume_target(
    s: &SessionLaunch,
    is_dir: impl Fn(&Path) -> bool,
) -> Result<(String, PathBuf), Refusal> {
    if s.running {
        return Err(Refusal::Running);
    }
    if s.transcript_deleted {
        return Err(Refusal::TranscriptDeleted);
    }
    if !valid_session_id(&s.uuid) {
        return Err(Refusal::InvalidId);
    }
    Ok((s.uuid.clone(), session_folder(s, is_dir)?))
}

/// Absolute directories of `PATH`, in order. Relative entries (`.`, empty) are skipped: they
/// would make the lookup depend on the app's current folder.
fn path_dirs(path: Option<&OsStr>) -> Vec<PathBuf> {
    path.map(|p| {
        std::env::split_paths(p)
            .filter(|d| d.is_absolute())
            .collect()
    })
    .unwrap_or_default()
}

/// `wt.exe` on `PATH`, else the app execution alias in `%LOCALAPPDATA%\Microsoft\WindowsApps`
/// (a reparse point; `is_file` sees it, see ADR-081).
pub fn find_windows_terminal(
    path: Option<&OsStr>,
    local_app_data: Option<&Path>,
    is_file: impl Fn(&Path) -> bool,
) -> Option<PathBuf> {
    path_dirs(path)
        .into_iter()
        .map(|d| d.join("wt.exe"))
        .chain(local_app_data.map(|l| l.join("Microsoft").join("WindowsApps").join("wt.exe")))
        .find(|p| is_file(p))
}

/// `claude` on `PATH`, trying the extensions of `PATHEXT` in order in each folder. Only
/// executables and batch shims count; a `.ps1` or an extensionless shell script does not.
pub fn find_claude(
    path: Option<&OsStr>,
    pathext: Option<&OsStr>,
    is_file: impl Fn(&Path) -> bool,
) -> Option<Claude> {
    let exts: Vec<String> = pathext
        .and_then(OsStr::to_str)
        .unwrap_or(".COM;.EXE;.BAT;.CMD")
        .split(';')
        .map(str::to_ascii_lowercase)
        .filter(|e| matches!(e.as_str(), ".exe" | ".cmd" | ".bat"))
        .collect();
    for dir in path_dirs(path) {
        for ext in &exts {
            let p = dir.join(format!("claude{ext}"));
            if is_file(&p) {
                return Some(if ext == ".exe" {
                    Claude::Exe(p)
                } else {
                    Claude::Cmd(p)
                });
            }
        }
    }
    None
}

/// The terminal to use: Windows Terminal when found, else the console's `cmd.exe` from
/// `system_root` (an absolute path, so the parent's folder is never searched).
pub fn pick_terminal(wt: Option<PathBuf>, system_root: &Path) -> Terminal {
    wt.map_or_else(
        || Terminal::Console {
            cmd: system_root.join("System32").join("cmd.exe"),
        },
        Terminal::WindowsTerminal,
    )
}

/// `wt -d` takes the folder through its own parser, where `;` separates subcommands.
fn wt_dir(dir: &Path) -> OsString {
    let s = dir.as_os_str().to_string_lossy();
    if s.contains(';') {
        s.replace(';', "\\;").into()
    } else {
        dir.as_os_str().to_owned()
    }
}

/// A shell in `dir`.
pub fn terminal_launch(term: &Terminal, dir: &Path) -> Launch {
    match term {
        Terminal::WindowsTerminal(wt) => Launch {
            program: wt.clone(),
            args: vec!["-d".into(), wt_dir(dir)],
            cwd: dir.to_owned(),
            new_console: false,
        },
        Terminal::Console { cmd } => Launch {
            program: cmd.clone(),
            args: Vec::new(),
            cwd: dir.to_owned(),
            new_console: true,
        },
    }
}

/// Characters `cmd` interprets even inside the command line `wt` rebuilds; `;` is `wt`'s own.
fn unsafe_under_wt(p: &Path) -> bool {
    p.as_os_str()
        .to_string_lossy()
        .contains(['&', '|', '<', '>', '^', '%', '!', '"', ';'])
}

/// `claude --resume <id>` in `dir`. `id` must have passed [`valid_session_id`].
pub fn resume_launch(term: &Terminal, claude: &Claude, dir: &Path, id: &str) -> Launch {
    let resume = [OsString::from("--resume"), OsString::from(id)];
    let console = || {
        // Rust escapes the arguments of a `.cmd` itself when it is the program.
        let program = match claude {
            Claude::Exe(p) | Claude::Cmd(p) => p.clone(),
        };
        Launch {
            program,
            args: resume.to_vec(),
            cwd: dir.to_owned(),
            new_console: true,
        }
    };
    let Terminal::WindowsTerminal(wt) = term else {
        return console();
    };
    let mut args = vec![OsString::from("-d"), wt_dir(dir)];
    match claude {
        Claude::Exe(p) if !unsafe_under_wt(p) => args.push(p.into()),
        Claude::Cmd(p) if !unsafe_under_wt(p) => {
            args.extend([OsString::from("cmd.exe"), "/C".into(), p.into()]);
        }
        _ => return console(),
    }
    args.extend(resume);
    Launch {
        program: wt.clone(),
        args,
        cwd: dir.to_owned(),
        new_console: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn os(v: &[&str]) -> Vec<OsString> {
        v.iter().map(OsString::from).collect()
    }

    const ID: &str = "0b9c1e2a-1234-4abc-9def-0123456789ab";

    #[test]
    fn session_ids_are_checked() {
        assert!(valid_session_id(ID));
        for bad in [
            "",
            "a b",
            "x;calc",
            "../x",
            "id\"",
            "agent_1",
            &"a".repeat(65),
        ] {
            assert!(!valid_session_id(bad), "{bad}");
        }
    }

    fn session(dir: Option<&str>) -> SessionLaunch {
        SessionLaunch {
            uuid: ID.into(),
            dir: dir.map(Into::into),
            running: false,
            transcript_deleted: false,
        }
    }

    #[test]
    fn resume_refuses_running_deleted_bad_and_missing() {
        let yes = |_: &Path| true;
        let ok = session(Some(r"D:\Proje ğüş"));
        assert_eq!(
            resume_target(&ok, yes),
            Ok((ID.to_owned(), PathBuf::from(r"D:\Proje ğüş")))
        );
        let running = SessionLaunch {
            running: true,
            ..ok.clone()
        };
        assert_eq!(resume_target(&running, yes), Err(Refusal::Running));
        let deleted = SessionLaunch {
            transcript_deleted: true,
            ..ok.clone()
        };
        assert_eq!(
            resume_target(&deleted, yes),
            Err(Refusal::TranscriptDeleted)
        );
        let bad = SessionLaunch {
            uuid: "x&calc".into(),
            ..ok.clone()
        };
        assert_eq!(resume_target(&bad, yes), Err(Refusal::InvalidId));
        assert_eq!(resume_target(&ok, |_| false), Err(Refusal::FolderMissing));
        assert_eq!(
            resume_target(&session(None), yes),
            Err(Refusal::FolderMissing)
        );
        // A terminal opens in a running session's folder.
        assert!(session_folder(&running, yes).is_ok());
    }

    #[test]
    fn windows_terminal_on_path_then_the_alias() {
        let path = OsString::from(r"C:\bin;relative;C:\tools");
        let local = Path::new(r"C:\Users\u\AppData\Local");
        let alias = local.join(r"Microsoft\WindowsApps\wt.exe");
        assert_eq!(
            find_windows_terminal(Some(&path), Some(local), |p| p
                == Path::new(r"C:\tools\wt.exe")
                || p == alias),
            Some(PathBuf::from(r"C:\tools\wt.exe"))
        );
        assert_eq!(
            find_windows_terminal(Some(&path), Some(local), |p| p == alias),
            Some(alias.clone())
        );
        assert_eq!(
            find_windows_terminal(Some(&path), Some(local), |_| false),
            None
        );
        // A relative PATH entry is never searched.
        assert_eq!(
            find_windows_terminal(Some(&path), None, |p| p == Path::new(r"relative\wt.exe")),
            None
        );
    }

    #[test]
    fn claude_follows_path_and_pathext_order() {
        let path = OsString::from(r".;C:\npm;C:\local");
        let ext = OsString::from(".COM;.EXE;.BAT;.CMD;.PS1");
        let files = [
            r"C:\npm\claude.cmd",
            r"C:\npm\claude.ps1",
            r"C:\local\claude.exe",
        ];
        let is_file = |p: &Path| files.iter().any(|f| Path::new(f) == p);
        assert_eq!(
            find_claude(Some(&path), Some(&ext), is_file),
            Some(Claude::Cmd(r"C:\npm\claude.cmd".into()))
        );
        // `.ps1` alone is not runnable here; the folder after it wins.
        let only_ps1 = [r"C:\npm\claude.ps1", r"C:\local\claude.exe"];
        assert_eq!(
            find_claude(Some(&path), Some(&ext), |p| only_ps1
                .iter()
                .any(|f| Path::new(f) == p)),
            Some(Claude::Exe(r"C:\local\claude.exe".into()))
        );
        // `.` (the current folder) is skipped.
        assert_eq!(
            find_claude(Some(&path), Some(&ext), |p| p == Path::new(r".\claude.exe")),
            None
        );
        // Without PATHEXT the Windows default applies.
        assert_eq!(
            find_claude(Some(&path), None, is_file),
            Some(Claude::Cmd(r"C:\npm\claude.cmd".into()))
        );
    }

    #[test]
    fn terminal_launches() {
        let wt = Terminal::WindowsTerminal(r"C:\wt.exe".into());
        let dir = Path::new(r"D:\Çalışma klasörü");
        let l = terminal_launch(&wt, dir);
        assert_eq!(l.program, PathBuf::from(r"C:\wt.exe"));
        assert_eq!(l.args, os(&["-d", r"D:\Çalışma klasörü"]));
        assert!(!l.new_console);
        let semi = terminal_launch(&wt, Path::new(r"D:\a;b"));
        assert_eq!(semi.args, os(&["-d", r"D:\a\;b"]));

        let con = pick_terminal(None, Path::new(r"C:\Windows"));
        let l = terminal_launch(&con, dir);
        assert_eq!(l.program, PathBuf::from(r"C:\Windows\System32\cmd.exe"));
        assert_eq!(l.args, Vec::<OsString>::new());
        assert_eq!(l.cwd, dir);
        assert!(l.new_console);
    }

    #[test]
    fn resume_launches() {
        let wt = Terminal::WindowsTerminal(r"C:\wt.exe".into());
        let con = pick_terminal(None, Path::new(r"C:\Windows"));
        let dir = Path::new(r"D:\Proje ğüş");
        let exe = Claude::Exe(r"C:\Users\u\.local\bin\claude.exe".into());
        let cmd = Claude::Cmd(r"C:\Program Files (x86)\npm\claude.cmd".into());
        let amp = Claude::Cmd(r"C:\Tom & Jerry\npm\claude.cmd".into());

        let l = resume_launch(&wt, &exe, dir, ID);
        assert_eq!(
            l.args,
            os(&[
                "-d",
                r"D:\Proje ğüş",
                r"C:\Users\u\.local\bin\claude.exe",
                "--resume",
                ID
            ])
        );
        assert!(!l.new_console);

        let l = resume_launch(&wt, &cmd, dir, ID);
        assert_eq!(
            l.args,
            os(&[
                "-d",
                r"D:\Proje ğüş",
                "cmd.exe",
                "/C",
                r"C:\Program Files (x86)\npm\claude.cmd",
                "--resume",
                ID
            ])
        );

        // `&` would be read by `cmd` under `wt`: the console runs the shim instead.
        for (term, claude) in [(&wt, &amp), (&con, &cmd), (&con, &exe)] {
            let l = resume_launch(term, claude, dir, ID);
            let (Claude::Exe(p) | Claude::Cmd(p)) = claude;
            assert_eq!(&l.program, p);
            assert_eq!(l.args, os(&["--resume", ID]));
            assert_eq!(l.cwd, dir);
            assert!(l.new_console);
        }
    }
}
