//! Project identity from a session's `cwd` (data-sources.md S3, pitfall 5).
//!
//! The `projects/<dir>` name is a lossy encoding of the folder a session started in (every
//! character other than an ASCII letter or digit becomes `-`), so the cwd recorded in the
//! transcript is the identity. The directory name picks which of the cwd's ancestors that is
//! (ADR-089), and is the fallback for files that carry no cwd at all.

/// `path_norm` prefix of a project known only by its lossy directory name.
pub const UNRESOLVED_PREFIX: &str = "unresolved:";

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ProjectKey {
    /// Unique per account. Windows paths are case-folded so `C:\Work` and `c:\work` match.
    pub path_norm: String,
    pub display_name: String,
    /// The path as recorded, separators and trailing separator normalized but case kept; `None`
    /// when unresolved.
    pub display_path: Option<String>,
}

impl ProjectKey {
    /// Normalizes a recorded cwd. Returns `None` for an empty one.
    ///
    /// - Windows paths (`C:\…`, `\\server\…`): `/` becomes `\`, the drive letter is upper
    ///   case, the rest is lower case (Windows compares paths case-insensitively).
    /// - Other paths (WSL, macOS, Linux) keep their case and use `/`.
    /// - A trailing separator is removed, except for a root such as `C:\` or `/`.
    pub fn from_cwd(cwd: &str) -> Option<Self> {
        let cwd = cwd.trim();
        if cwd.is_empty() {
            return None;
        }
        if is_windows_path(cwd) {
            let mut path = cwd.replace('/', "\\");
            trim_trailing(&mut path, '\\');
            if let Some(drive) = path
                .get(..1)
                .filter(|_| path.as_bytes().get(1) == Some(&b':'))
            {
                path.replace_range(..1, &drive.to_ascii_uppercase());
            }
            let display_name = last_component(&path, '\\');
            let mut path_norm = String::with_capacity(path.len());
            path_norm.push_str(&path[..drive_len(&path)]);
            path_norm.push_str(&path[drive_len(&path)..].to_lowercase());
            Some(Self {
                path_norm,
                display_name,
                display_path: Some(path),
            })
        } else {
            let mut path = cwd.to_owned();
            trim_trailing(&mut path, '/');
            let display_name = last_component(&path, '/');
            Some(Self {
                path_norm: path.clone(),
                display_name,
                display_path: Some(path),
            })
        }
    }

    /// The project of a session whose first usage record has `cwd`, filed by Claude Code under
    /// `projects/<dir>` (ADR-089). The directory encodes the folder the session *started* in;
    /// a session that moved into a subfolder before its first answer records that subfolder.
    /// So the deepest of `cwd` and its ancestors whose encoding is `dir` wins; when none
    /// matches (a name Claude Code shortened, say) the cwd itself is used, as before.
    pub fn from_session(cwd: &str, dir: &str) -> Option<Self> {
        let cwd = cwd.trim();
        let start = ancestors(cwd).find(|c| encode_dir(c).eq_ignore_ascii_case(dir));
        Self::from_cwd(start.unwrap_or(cwd))
    }

    /// Fallback from the `projects/<dir>` name when no record has a cwd. Marked unresolved
    /// with [`UNRESOLVED_PREFIX`]; the name cannot be decoded back into a path.
    pub fn from_dir_name(dir: &str) -> Self {
        Self {
            path_norm: format!("{UNRESOLVED_PREFIX}{dir}"),
            display_name: dir.to_owned(),
            display_path: None,
        }
    }

    pub fn is_resolved(&self) -> bool {
        !self.path_norm.starts_with(UNRESOLVED_PREFIX)
    }
}

/// Claude Code's directory name for a folder: every character other than an ASCII letter or
/// digit becomes `-`, one per UTF-16 unit (it is a JavaScript `replace`).
fn encode_dir(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    for c in path.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else {
            out.extend(std::iter::repeat_n('-', c.len_utf16()));
        }
    }
    out
}

/// `path` without trailing separators, then each parent up to and including the root
/// (`C:\`, `\\`, `/`).
fn ancestors(path: &str) -> impl Iterator<Item = &str> {
    let first = path.trim_end_matches(['\\', '/']);
    let first = if first.is_empty() || first.ends_with(':') {
        &path[..(first.len() + 1).min(path.len())]
    } else {
        first
    };
    std::iter::successors(Some(first), |p| {
        let cut = p.rfind(['\\', '/'])?;
        let parent = &p[..cut];
        if parent.is_empty() || parent.ends_with(':') {
            // The root keeps its separator; it has no parent of its own.
            (cut + 1 < p.len()).then(|| &p[..=cut])
        } else {
            Some(parent)
        }
    })
}

fn is_windows_path(p: &str) -> bool {
    let b = p.as_bytes();
    (b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':')
        || p.starts_with("\\\\")
        || p.starts_with("//")
}

/// Length of a `C:` prefix, or 0.
fn drive_len(p: &str) -> usize {
    if p.as_bytes().get(1) == Some(&b':') {
        2
    } else {
        0
    }
}

/// Removes trailing separators but keeps a root (`C:\`, `\\`, `/`).
fn trim_trailing(path: &mut String, sep: char) {
    while path.ends_with(sep) {
        let without = &path[..path.len() - 1];
        let is_root = without.is_empty()
            || (without.len() == 2 && drive_len(without) == 2)
            || without == "\\";
        if is_root {
            break;
        }
        path.pop();
    }
}

fn last_component(path: &str, sep: char) -> String {
    path.rsplit(sep)
        .find(|c| !c.is_empty())
        .unwrap_or(path)
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(cwd: &str) -> (String, String) {
        let k = ProjectKey::from_cwd(cwd).expect("non-empty");
        (k.path_norm, k.display_name)
    }

    #[test]
    fn windows_paths_fold_case_and_separators() {
        let expected = (
            r"D:\projects\araclar\tokenradar".to_owned(),
            "TokenRadar".to_owned(),
        );
        assert_eq!(key(r"D:\Projects\Araclar\TokenRadar"), expected);
        assert_eq!(
            key(r"d:\projects\araclar\TokenRadar\"),
            (expected.0.clone(), "TokenRadar".into())
        );
        assert_eq!(key("D:/Projects/Araclar/TokenRadar/"), expected);
        let k = ProjectKey::from_cwd("d:/Work/Orbit/Api-Server/").expect("cwd");
        assert_eq!(k.display_path.as_deref(), Some(r"D:\Work\Orbit\Api-Server"));
        assert_eq!(
            ProjectKey::from_dir_name("D--x").display_path,
            None,
            "an unresolved key has no path to show"
        );
    }

    #[test]
    fn roots_and_unc_paths_survive() {
        assert_eq!(key(r"c:\"), (r"C:\".into(), r"C:".into()));
        assert_eq!(
            key(r"\\Server\Share\Repo\"),
            (r"\\server\share\repo".into(), "Repo".into())
        );
        assert_eq!(key("/"), ("/".into(), "/".into()));
    }

    #[test]
    fn posix_paths_keep_case() {
        assert_eq!(
            key("/home/Ada/Repo/"),
            ("/home/Ada/Repo".into(), "Repo".into())
        );
    }

    #[test]
    fn non_ascii_names_fold_too() {
        assert_eq!(key(r"C:\Kullanıcılar\ÜMİT\Proje").1, "Proje");
        assert_eq!(key(r"C:\Çalışma").0, key(r"C:\çalışma").0);
    }

    #[test]
    fn empty_cwd_and_dir_fallback() {
        assert!(ProjectKey::from_cwd("  ").is_none());
        let k = ProjectKey::from_dir_name("D--Projects-Araclar-TokenRadar");
        assert!(!k.is_resolved());
        assert_eq!(k.path_norm, "unresolved:D--Projects-Araclar-TokenRadar");
        assert!(ProjectKey::from_cwd(r"C:\x").expect("cwd").is_resolved());
    }

    #[test]
    fn a_session_belongs_to_the_folder_it_started_in() {
        let path = |cwd: &str, dir: &str| {
            ProjectKey::from_session(cwd, dir)
                .expect("cwd")
                .display_path
                .expect("resolved")
        };
        // Moved into a subfolder before the first answer: the directory names the parent.
        assert_eq!(
            path(r"D:\Work\orbit\api", "D--Work-orbit"),
            r"D:\Work\orbit"
        );
        assert_eq!(
            path("/home/dev/orbit/api/", "-home-dev-orbit"),
            "/home/dev/orbit"
        );
        // Started where it records: unchanged, also when only the case differs.
        assert_eq!(path(r"D:\Work\orbit", "D--Work-orbit"), r"D:\Work\orbit");
        assert_eq!(path(r"d:\work\Orbit", "D--Work-orbit"), r"D:\work\Orbit");
        // No ancestor matches (a shortened or foreign name): the cwd itself, as before.
        assert_eq!(
            path(r"D:\Work\orbit\api", "D--Elsewhere"),
            r"D:\Work\orbit\api"
        );
        // Dots, spaces, underscores and non-ASCII letters all encode to `-`.
        assert_eq!(
            path(r"C:\Proje Ç\my_app.v2\src", "C--Proje---my-app-v2"),
            r"C:\Proje Ç\my_app.v2"
        );
        // The root itself.
        assert_eq!(path(r"C:\x", "C--"), r"C:\");
        assert!(ProjectKey::from_session("  ", "C--").is_none());
    }

    #[test]
    fn ancestors_end_at_the_root() {
        fn all(p: &str) -> Vec<&str> {
            ancestors(p).collect()
        }
        assert_eq!(all(r"C:\a\b\"), [r"C:\a\b", r"C:\a", r"C:\"]);
        assert_eq!(all("/a/b"), ["/a/b", "/a", "/"]);
        assert_eq!(all(r"C:\"), [r"C:\"]);
        assert_eq!(all("/"), ["/"]);
    }
}
