//! More than one `agsync` in `PATH`: the desktop app ships its own next to it, and a CLI
//! from Scoop, WinGet or `install.sh` may still be there. Doctor warns; it never removes one.

use std::path::{Path, PathBuf};

const SCOOP: &str = "`scoop uninstall agsync`";
const WINGET: &str = "`winget uninstall Chamoouske.agsync`";
const ELSEWHERE: &str = "apague o binario avulso ou desinstale o pacote que o trouxe";

/// The warning for `found`, the `agsync` in `PATH` in lookup order, or `None` with one
/// or none.
pub(super) fn warning(found: &[PathBuf]) -> Option<String> {
    text(found, cfg!(windows))
}

/// [`warning`] on Windows (`windows`), where Scoop and WinGet install agsync, or elsewhere.
fn text(found: &[PathBuf], windows: bool) -> Option<String> {
    let (active, others) = found.split_first()?;
    if others.is_empty() {
        return None;
    }
    let others: Vec<String> = others.iter().map(|exe| exe.display().to_string()).collect();
    Some(format!(
        "{} agsync no PATH; o ativo e {}; tambem: {}. Remova o que sobra: {} (nada foi removido)",
        found.len(),
        active.display(),
        others.join(", "),
        removal(found, windows)
    ))
}

/// The uninstall commands for the package managers that installed one of `found`, or both
/// when none is recognized; off Windows, where neither exists, a plain hint.
fn removal(found: &[PathBuf], windows: bool) -> String {
    if !windows {
        return ELSEWHERE.to_string();
    }
    let scoop = found.iter().any(|exe| from_scoop(exe));
    let winget = found.iter().any(|exe| from_winget(exe));
    match (scoop, winget) {
        (true, false) => SCOOP.to_string(),
        (false, true) => WINGET.to_string(),
        _ => format!("{SCOOP} ou {WINGET}"),
    }
}

fn from_scoop(exe: &Path) -> bool {
    crate::self_update::installed_by_scoop(exe)
}

fn from_winget(exe: &Path) -> bool {
    let path = exe.to_string_lossy().to_lowercase().replace('/', "\\");
    path.contains("\\winget\\")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(list: &[&str]) -> Vec<PathBuf> {
        list.iter().map(PathBuf::from).collect()
    }

    #[test]
    fn none_or_one_is_no_warning() {
        assert_eq!(warning(&[]), None);
        assert_eq!(warning(&paths(&["/usr/bin/agsync"])), None);
    }

    #[test]
    fn two_name_the_active_one_first() {
        let found = paths(&["C:/a/agsync.exe", "D:/b/agsync.exe"]);
        assert_eq!(
            text(&found, true).unwrap(),
            "2 agsync no PATH; o ativo e C:/a/agsync.exe; tambem: D:/b/agsync.exe. Remova o que sobra: `scoop uninstall agsync` ou `winget uninstall Chamoouske.agsync` (nada foi removido)"
        );
    }

    #[test]
    fn off_windows_no_windows_package_manager_is_named() {
        let found = paths(&["/usr/bin/agsync", "/home/u/.local/bin/agsync"]);
        assert_eq!(
            text(&found, false).unwrap(),
            "2 agsync no PATH; o ativo e /usr/bin/agsync; tambem: /home/u/.local/bin/agsync. Remova o que sobra: apague o binario avulso ou desinstale o pacote que o trouxe (nada foi removido)"
        );
    }

    #[test]
    fn the_command_follows_who_installed_them() {
        let scoop = paths(&[
            "C:/Program Files/agsync/agsync.exe",
            "C:/Users/u/scoop/shims/agsync.exe",
        ]);
        assert!(
            text(&scoop, true)
                .unwrap()
                .ends_with(&format!("{SCOOP} (nada foi removido)"))
        );
        let winget = paths(&[
            "C:/Users/u/AppData/Local/Microsoft/WinGet/Links/agsync.exe",
            "C:/Program Files/agsync/agsync.exe",
        ]);
        assert!(
            text(&winget, true)
                .unwrap()
                .ends_with(&format!("{WINGET} (nada foi removido)"))
        );
    }
}
