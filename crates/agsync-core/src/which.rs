//! Executable lookup in `PATH`, honoring `PATHEXT` on Windows. Executables of another
//! OS reachable from here (Windows programs seen from WSL) are skipped.

use std::path::{Path, PathBuf};

/// First executable named `name` in `PATH` that belongs to this OS.
pub fn find(name: &str) -> Option<PathBuf> {
    let host = crate::host::current();
    candidates(&extensions(name), name).find(|exe| !host.foreign(exe))
}

/// Every executable named `name` in `PATH` that belongs to this OS, in lookup order: the
/// first is the one a shell runs. A folder counts once, however `PATH` spells it (twice,
/// another case, a symlink), and so does a file reached through a link; within a folder only
/// the match a shell runs counts, not a wrapper next to it.
pub fn find_all(name: &str) -> Vec<PathBuf> {
    let host = crate::host::current();
    let mut found: Vec<PathBuf> = Vec::new();
    let mut seen: Vec<(PathBuf, PathBuf)> = Vec::new();
    for exe in candidates(&extensions(name), name) {
        if host.foreign(&exe) {
            continue;
        }
        let file = identity(&exe);
        let folder = exe.parent().map(identity).unwrap_or_default();
        let again = seen.iter().any(|(f, d)| *f == file || *d == folder);
        if !again {
            seen.push((file, folder));
            found.push(exe);
        }
    }
    found
}

/// `path` with links and case resolved by the file system, or as given when that fails.
fn identity(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

/// First executable named `name` (or `name.exe`) that [`find`] skipped as foreign.
pub fn foreign(name: &str) -> Option<PathBuf> {
    let host = crate::host::current();
    let exe_name = format!("{name}.exe");
    candidates(&extensions(name), name)
        .chain(candidates(&[String::new()], &exe_name))
        .find(|exe| host.foreign(exe))
}

/// [`find`], or why `name` is not used.
pub fn require(name: &str) -> Result<PathBuf, String> {
    if let Some(exe) = find(name) {
        return Ok(exe);
    }
    match foreign(name) {
        Some(exe) => Err(format!(
            "{name} achado só no Windows (interop), ignorado: {}",
            exe.display()
        )),
        None => Err(format!("{name} não encontrado no PATH")),
    }
}

/// Executables `<dir>/<name><ext>` for every `PATH` dir and ext, in lookup order. Lazy: a
/// caller that stops at the first match checks no further file.
fn candidates<'a>(exts: &'a [String], name: &'a str) -> impl Iterator<Item = PathBuf> + 'a {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let dirs: Vec<PathBuf> = std::env::split_paths(&path).collect();
    candidates_in(dirs, exts, name, is_executable)
}

fn candidates_in<'a>(
    dirs: Vec<PathBuf>,
    exts: &'a [String],
    name: &'a str,
    executable: impl Fn(&Path) -> bool + 'a,
) -> impl Iterator<Item = PathBuf> + 'a {
    dirs.into_iter()
        .flat_map(move |dir| {
            exts.iter()
                .map(move |ext| dir.join(format!("{name}{ext}")))
                .collect::<Vec<_>>()
        })
        .filter(move |candidate| executable(candidate))
}

/// Suffixes to try: `PATHEXT` entries on Windows (plus the bare name if it already has
/// an extension); just the bare name elsewhere.
fn extensions(name: &str) -> Vec<String> {
    if !cfg!(windows) {
        return vec![String::new()];
    }
    let pathext = std::env::var("PATHEXT").unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".into());
    let mut exts: Vec<String> = pathext
        .split(';')
        .filter(|e| !e.is_empty())
        .map(|e| e.to_lowercase())
        .collect();
    if Path::new(name).extension().is_some() {
        exts.insert(0, String::new());
    }
    exts
}

#[cfg(unix)]
fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

#[cfg(windows)]
fn is_executable(path: &Path) -> bool {
    path.is_file()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_git_and_not_nonsense() {
        assert!(find("git").is_some());
        assert!(find("agsync-no-such-tool-xyz").is_none());
    }

    #[test]
    fn candidates_stop_checking_after_the_first_match() {
        let checked = std::cell::Cell::new(0);
        let dirs: Vec<PathBuf> = ["a", "b", "c"].iter().map(PathBuf::from).collect();
        let exts = [String::new(), ".x".to_string()];
        let mut found = candidates_in(dirs, &exts, "tool", |p| {
            checked.set(checked.get() + 1);
            p.starts_with("b")
        });
        assert_eq!(found.next(), Some(PathBuf::from("b").join("tool")));
        assert_eq!(checked.get(), 3);
    }

    #[cfg(windows)]
    #[test]
    fn windows_uses_pathext_and_explicit_extension() {
        let exts = extensions("node");
        assert!(exts.contains(&".exe".to_string()), "{exts:?}");
        assert!(!exts.contains(&String::new()));
        assert_eq!(extensions("tool.exe")[0], "");
        assert!(find("git.exe").is_some());
    }
}
