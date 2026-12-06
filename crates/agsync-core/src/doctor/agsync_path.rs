//! More than one `agsync` in `PATH`: the desktop app ships its own next to it, and a CLI
//! from Scoop or WinGet may still be there. Doctor warns; it never removes one.

use std::path::{Path, PathBuf};

const SCOOP: &str = "`scoop uninstall agsync`";
const WINGET: &str = "`winget uninstall Chamoouske.agsync`";

/// The warning for `found`, the `agsync` in `PATH` in lookup order, or `None` with one
/// or none.
pub(super) fn warning(found: &[PathBuf]) -> Option<String> {
    let (active, others) = found.split_first()?;
    if others.is_empty() {
        return None;
    }
    let others: Vec<String> = others.iter().map(|exe| exe.display().to_string()).collect();
    Some(format!(
        "{} agsync no PATH; o ativo e {}; tambem: {}. Remova o que sobra com {} (nada foi removido)",
        found.len(),
        active.display(),
        others.join(", "),
        removal(found)
    ))
}

/// The uninstall commands for the package managers that installed one of `found`, or both
/// when none is recognized.
fn removal(found: &[PathBuf]) -> String {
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
        let text = warning(&paths(&["/opt/a/agsync", "/opt/b/agsync"])).unwrap();
        assert_eq!(
            text,
            "2 agsync no PATH; o ativo e /opt/a/agsync; tambem: /opt/b/agsync. Remova o que sobra com `scoop uninstall agsync` ou `winget uninstall Chamoouske.agsync` (nada foi removido)"
        );
    }

    #[test]
    fn the_command_follows_who_installed_them() {
        let scoop = paths(&[
            "C:/Program Files/agsync/agsync.exe",
            "C:/Users/u/scoop/shims/agsync.exe",
        ]);
        assert!(
            warning(&scoop)
                .unwrap()
                .ends_with(&format!("{SCOOP} (nada foi removido)"))
        );
        let winget = paths(&[
            "C:/Users/u/AppData/Local/Microsoft/WinGet/Links/agsync.exe",
            "C:/Program Files/agsync/agsync.exe",
        ]);
        assert!(
            warning(&winget)
                .unwrap()
                .ends_with(&format!("{WINGET} (nada foi removido)"))
        );
    }
}
