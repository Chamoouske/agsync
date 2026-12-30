//! `sudo -E` runs agsync as root in the user's folders. What it creates there goes back to the
//! user, or the user could not write it again. Without root, and on Windows, nothing happens.

use std::path::Path;

/// Gives `path`, which agsync has just created, to the owner and group of its folder. Only when
/// root made it and the folder is the user's: of the owner of `HOME`, or of `SUDO_UID`. So
/// nothing goes to a third person. A link is changed itself, never what it points to.
#[cfg(unix)]
pub fn give(path: &Path) {
    use std::os::unix::fs::{MetadataExt, lchown};
    if !std::fs::symlink_metadata(path).is_ok_and(|made| made.uid() == 0) {
        return;
    }
    let Some(folder) = path.parent().and_then(|p| std::fs::metadata(p).ok()) else {
        return;
    };
    let home = crate::paths::home()
        .ok()
        .and_then(|home| std::fs::metadata(home).ok());
    let sudo = std::env::var("SUDO_UID").ok().and_then(|v| v.parse().ok());
    if !is_user(folder.uid(), home.map(|home| home.uid()), sudo) {
        return;
    }
    // Apart, so a refused group does not keep the owner from the user.
    let _ = lchown(path, None, Some(folder.gid()));
    let _ = lchown(path, Some(folder.uid()), None);
}

#[cfg(not(unix))]
pub fn give(_: &Path) {}

#[cfg(unix)]
fn is_user(folder: u32, home: Option<u32>, sudo: Option<u32>) -> bool {
    folder != 0 && (home == Some(folder) || sudo == Some(folder))
}

/// [`give`] to `path` and everything under it, for what another program wrote for agsync (a
/// git checkout, a build). Links are not followed.
pub fn give_tree(path: &Path) {
    // Before its contents, which follow the owner of their folder.
    give(path);
    if !cfg!(unix) || !std::fs::symlink_metadata(path).is_ok_and(|m| m.is_dir()) {
        return;
    }
    for entry in std::fs::read_dir(path).into_iter().flatten().flatten() {
        give_tree(&entry.path());
    }
}

/// [`give`] to the configs an agent's own CLI may have just written, and to their folders.
pub fn give_configs(adapter: &dyn crate::agent::Adapter) {
    for file in adapter.config_files() {
        if let Some(folder) = file.parent() {
            give(folder);
        }
        give(&file);
    }
}

/// `std::fs::create_dir_all`, with each folder it makes given to the user.
pub fn create_dir_all(path: &Path) -> std::io::Result<()> {
    let missing: Vec<&Path> = path
        .ancestors()
        .take_while(|folder| !folder.as_os_str().is_empty() && !folder.exists())
        .collect();
    let made = std::fs::create_dir_all(path);
    // Outermost first: each one takes the owner of the folder above it.
    for folder in missing.into_iter().rev() {
        give(folder);
    }
    made
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn only_the_user_gets_files_back() {
        for (folder, home, sudo, user) in [
            (1000, Some(1000), None, true),
            (1000, Some(0), Some(1000), true),
            (1001, Some(1000), Some(1000), false),
            (0, Some(0), Some(0), false),
            (1000, None, None, false),
        ] {
            assert_eq!(
                is_user(folder, home, sudo),
                user,
                "{folder} {home:?} {sudo:?}"
            );
        }
    }
}
