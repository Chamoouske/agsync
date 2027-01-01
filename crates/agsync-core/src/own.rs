//! `sudo -E` runs agsync as root in the user's folders. What it creates there goes back to the
//! user, or the user could not write it again. What was root's before stays root's: ask
//! [`is_root`] before writing over a file. Without root, and on Windows, nothing happens.

use std::path::{Path, PathBuf};

/// Whether `path` is there and is root's. A link counts for itself.
#[cfg(unix)]
pub fn is_root(path: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    std::fs::symlink_metadata(path).is_ok_and(|found| found.uid() == 0)
}

#[cfg(not(unix))]
pub fn is_root(_: &Path) -> bool {
    false
}

/// Gives `path`, which agsync has just created, to the owner and group of its folder. Only when
/// root made it and the folder is the user's: of the owner of `HOME`, or of `SUDO_UID`. So
/// nothing goes to a third person. A link is changed itself, never what it points to.
#[cfg(unix)]
pub fn give(path: &Path) {
    use std::os::unix::fs::{MetadataExt, lchown};
    let Some(folder) = receiving_folder(path) else {
        return;
    };
    // Apart, so a refused group does not keep the owner from the user.
    let _ = lchown(path, None, Some(folder.gid()));
    let _ = lchown(path, Some(folder.uid()), None);
}

/// The folder whose owner [`give`] would hand `path` to; `None` when it would leave it as it is.
#[cfg(unix)]
fn receiving_folder(path: &Path) -> Option<std::fs::Metadata> {
    use std::os::unix::fs::MetadataExt;
    if !is_root(path) {
        return None;
    }
    let folder = std::fs::metadata(path.parent()?).ok()?;
    let home = crate::paths::home()
        .ok()
        .and_then(|home| std::fs::metadata(home).ok());
    is_user(folder.uid(), home.map(|home| home.uid()), sudo_uid()).then_some(folder)
}

/// Whether [`give`] would hand the user, in `path`, what belongs to `owner`: neither them nor
/// root. Root reads any file, so a link would take a third person's secret to the user. Ask
/// while `path` is still root's.
#[cfg(unix)]
pub fn is_anothers(path: &Path, owner: u32) -> bool {
    use std::os::unix::fs::MetadataExt;
    owner != 0 && receiving_folder(path).is_some_and(|folder| folder.uid() != owner)
}

#[cfg(not(unix))]
pub fn is_anothers(_: &Path, _: u32) -> bool {
    false
}

#[cfg(not(unix))]
pub fn give(_: &Path) {}

/// Whether what a file of `owner` holds must stay away from the user: agsync is root for one (the
/// owner of `HOME`, or `SUDO_UID` when `HOME` is root's) and the file is neither theirs nor
/// root's.
#[cfg(unix)]
pub fn is_hidden_from_user(owner: u32) -> bool {
    use std::os::unix::fs::MetadataExt;
    let uid = |path: &Path| std::fs::metadata(path).ok().map(|found| found.uid());
    if owner == 0 || !runs_as_root() {
        return false;
    }
    let home = crate::paths::home().ok().and_then(|home| uid(&home));
    user_of_root(home, sudo_uid()).is_some_and(|user| user != owner)
}

/// The one user root runs for; never both, or one would get what is the other's.
#[cfg(unix)]
fn user_of_root(home: Option<u32>, sudo: Option<u32>) -> Option<u32> {
    home.filter(|&uid| uid != 0)
        .or(sudo.filter(|&uid| uid != 0))
}

#[cfg(unix)]
fn sudo_uid() -> Option<u32> {
    std::env::var("SUDO_UID").ok()?.parse().ok()
}

#[cfg(not(unix))]
pub fn is_hidden_from_user(_: u32) -> bool {
    false
}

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

/// The configs of an agent, and their folders, that are not root's. Ask before writing, and
/// [`give`] them after: the agent's own CLI may have written them.
pub fn configs_not_of_root(adapter: &dyn crate::agent::Adapter) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for file in adapter.config_files() {
        // The folder first: the file takes its owner.
        found.extend(file.parent().map(Path::to_path_buf));
        found.push(file);
    }
    found.retain(|path| !is_root(path));
    found
}

/// `std::fs::remove_dir_all` of a folder of a cache. A `sudo -E` run that died may have left it
/// root's: the user cannot delete it, only move it aside, as a hidden sibling. Only on Unix: on
/// Windows the refusal is a program still running, and the next run deletes the folder.
pub fn discard(dir: &Path) -> std::io::Result<()> {
    let denied = match std::fs::remove_dir_all(dir) {
        Err(e) if cfg!(unix) && e.kind() == std::io::ErrorKind::PermissionDenied => e,
        done => return done,
    };
    let Some(name) = dir.file_name() else {
        return Err(denied);
    };
    let millis = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis());
    let aside = dir.with_file_name(format!(".sobra-{millis}-{}", name.to_string_lossy()));
    std::fs::rename(dir, &aside).map_err(|_| denied)?;
    crate::say::err!(
        "sem permissão para apagar {}; movida para {}, apague com `sudo rm -r`",
        dir.display(),
        aside.display()
    );
    Ok(())
}

/// An error for a folder of agsync that is a link root must not go through: one that leads
/// nowhere, or to a folder of someone else than the owner of the folder the link is in. Through
/// it root would change, delete or close what is not the user's. Without root, the system itself
/// keeps the folders of others safe.
#[cfg(unix)]
pub fn check_folder(dir: &Path) -> anyhow::Result<()> {
    use std::os::unix::fs::MetadataExt;
    if !dir.is_symlink() || !runs_as_root() {
        return Ok(());
    }
    let owner = |folder: &Path| {
        let found = std::fs::metadata(folder).ok()?;
        found.is_dir().then(|| found.uid())
    };
    let there = owner(dir);
    anyhow::ensure!(
        there.is_some() && there == dir.parent().and_then(owner),
        "{} é um link que não leva a uma pasta do mesmo dono; como root, nada é feito através dele",
        dir.display()
    );
    Ok(())
}

#[cfg(not(unix))]
pub fn check_folder(_: &Path) -> anyhow::Result<()> {
    Ok(())
}

#[cfg(unix)]
fn runs_as_root() -> bool {
    use std::os::unix::fs::MetadataExt;
    std::fs::metadata("/proc/self").is_ok_and(|found| found.uid() == 0)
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

#[cfg(all(test, windows))]
mod windows_tests {
    use super::*;

    #[test]
    fn a_folder_with_a_running_program_stays_where_it_is() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let dir = tmp.path().join("abc123");
        std::fs::create_dir(&dir).unwrap();
        let exe = dir.join("running.exe");
        let system = std::env::var_os("SystemRoot").unwrap();
        std::fs::copy(Path::new(&system).join("System32").join("PING.EXE"), &exe).unwrap();
        let mut child = crate::process::command(&exe)
            .args(["-n", "30", "127.0.0.1"])
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let done = discard(&dir);
        let there = exe.exists();
        child.kill().unwrap();
        child.wait().unwrap();
        assert!(done.is_err() && there, "{done:?}");
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    /// A folder that refuses to lose its files stands for one of root: CI is not root.
    #[test]
    fn a_folder_that_cannot_be_deleted_is_moved_aside() {
        use std::os::unix::fs::PermissionsExt;
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let dir = tmp.path().join("abc123");
        std::fs::create_dir(&dir).unwrap();
        std::fs::write(dir.join("file"), "x").unwrap();
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o555)).unwrap();
        discard(&dir).unwrap();
        assert!(!dir.exists());
        // Root deletes it instead; either way the name is free and the test leaves nothing shut.
        for entry in std::fs::read_dir(tmp.path()).unwrap() {
            let aside = entry.unwrap().path();
            let name = aside.file_name().unwrap().to_string_lossy().into_owned();
            assert!(name.starts_with(".sobra-") && name.ends_with("-abc123"));
            std::fs::set_permissions(&aside, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
    }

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
