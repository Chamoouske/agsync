//! Atomic file write: temp file in the same folder, then rename.

use std::fs::{File, Metadata, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use anyhow::Context;

static COUNTER: AtomicU64 = AtomicU64::new(0);

/// Temporary names tried before giving up, when each one is already taken.
const TMP_TRIES: u32 = 100;

/// Who may read the written file. Only Unix tells them apart.
enum Access {
    /// The umask's default.
    Default,
    /// Only the owner: a new file of the user, which may hold a secret.
    #[cfg_attr(not(unix), allow(dead_code))]
    Private,
    /// The same permissions, owner and group as the file being replaced.
    #[cfg_attr(not(unix), allow(dead_code))]
    Keep(Metadata),
}

/// Writes `bytes` to `path` so readers never see a partial file. For agsync's own files; a file
/// the user owns goes through [`write_user_file`].
pub fn write_atomic(path: &Path, bytes: &[u8]) -> anyhow::Result<()> {
    replace(path, bytes, Access::Default)
}

/// [`write_atomic`] for a file the user owns (agent configs, shell profiles): a symlink stays one
/// and its target is rewritten. On Unix a new file is readable only by its owner, and an existing
/// one keeps its permissions and, as far as the system allows, its owner and group. A link that
/// leads to no file is an error, with nothing written.
pub fn write_user_file(path: &Path, bytes: &[u8]) -> anyhow::Result<()> {
    let is_link = std::fs::symlink_metadata(path).is_ok_and(|m| m.is_symlink());
    let target = if is_link {
        std::fs::canonicalize(path).with_context(|| {
            format!(
                "{} é um link que não leva a um arquivo; nada foi gravado",
                path.display()
            )
        })?
    } else {
        path.to_path_buf()
    };
    let found = match std::fs::metadata(&target) {
        Ok(found) => Some(found),
        Err(e) if e.kind() == ErrorKind::NotFound => None,
        Err(e) => return Err(e).with_context(|| format!("ler {}", target.display())),
    };
    let access = match found {
        // Windows permissions are the folder's ACL; only its read-only flag would be copied.
        _ if !cfg!(unix) => Access::Default,
        Some(found) => Access::Keep(found),
        None => Access::Private,
    };
    replace(&target, bytes, access)
}

fn replace(path: &Path, bytes: &[u8], access: Access) -> anyhow::Result<()> {
    let parent = path.parent().context("caminho sem pasta pai")?;
    crate::own::create_dir_all(parent)
        .with_context(|| format!("criar pasta {}", parent.display()))?;
    let (tmp, file) = create_tmp(parent, path, &access)?;
    let result = write_then_rename(file, &tmp, path, bytes, access);
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}

/// A new temporary file beside `path`. A name already taken, by a file or a link, is never opened
/// nor removed: the next one is tried.
#[cfg_attr(not(unix), allow(unused_variables))]
fn create_tmp(parent: &Path, path: &Path, access: &Access) -> anyhow::Result<(PathBuf, File)> {
    let file_name = path.file_name().context("caminho sem nome")?;
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    // Closed to others before any byte of a secret reaches it.
    #[cfg(unix)]
    if !matches!(access, Access::Default) {
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    }
    let mut tries = 0;
    loop {
        let tmp = parent.join(format!(
            ".{}.tmp-{}-{}",
            file_name.to_string_lossy(),
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        tries += 1;
        match options.open(&tmp) {
            Ok(file) => {
                // A replaced user file keeps its own owner instead: see `set_access`.
                if !matches!(access, Access::Keep(_)) && !crate::own::is_root(path) {
                    crate::own::give(&tmp);
                }
                return Ok((tmp, file));
            }
            Err(e) if e.kind() == ErrorKind::AlreadyExists && tries < TMP_TRIES => {}
            Err(e) => return Err(e).with_context(|| format!("gravar {}", tmp.display())),
        }
    }
}

fn write_then_rename(
    mut file: File,
    tmp: &Path,
    path: &Path,
    bytes: &[u8],
    access: Access,
) -> anyhow::Result<()> {
    set_access(&file, access).with_context(|| format!("gravar {}", tmp.display()))?;
    file.write_all(bytes)
        .with_context(|| format!("gravar {}", tmp.display()))?;
    // Without this a crash after the rename can leave the new name over empty contents.
    file.sync_all()
        .with_context(|| format!("sincronizar {}", tmp.display()))?;
    drop(file);
    std::fs::rename(tmp, path).with_context(|| format!("renomear para {}", path.display()))?;
    Ok(())
}

#[cfg(unix)]
fn set_access(file: &File, access: Access) -> std::io::Result<()> {
    use std::os::unix::fs::{MetadataExt, PermissionsExt, fchown};
    match access {
        Access::Default => Ok(()),
        // The umask may have taken bits from the mode given at creation.
        Access::Private => chmod(file, std::fs::Permissions::from_mode(0o600)),
        Access::Keep(old) => {
            // Only root may give a file away, and others only to a group of their own; a
            // refusal does not stop the write. Before the mode, so no other group reads it.
            let _ = fchown(file, None, Some(old.gid()));
            let _ = fchown(file, Some(old.uid()), None);
            chmod(file, old.permissions())
        }
    }
}

/// `chmod` on the file being written. A disk that does not take it (vfat or CIFS mounted for
/// another user) does not stop the write: the file was born `0600`, so it is never more open than
/// the mount itself makes its files.
#[cfg(unix)]
fn chmod(file: &File, permissions: std::fs::Permissions) -> std::io::Result<()> {
    let done = || file.set_permissions(permissions);
    #[cfg(test)]
    let done = || match tests::REFUSAL.take() {
        Some(errno) => Err(std::io::Error::from_raw_os_error(errno)),
        None => done(),
    };
    match done() {
        Err(e)
            if matches!(
                e.kind(),
                ErrorKind::PermissionDenied | ErrorKind::Unsupported
            ) =>
        {
            Ok(())
        }
        other => other,
    }
}

#[cfg(not(unix))]
fn set_access(_: &File, _: Access) -> std::io::Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(unix)]
    use std::fs::Permissions;

    #[test]
    fn creates_and_replaces() {
        let dir = crate::tmp::TempDir::new("agsync-test").unwrap();
        let file = dir.path().join("sub").join("f.json");
        write_atomic(&file, b"one").unwrap();
        write_atomic(&file, b"two").unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "two");
        let entries = std::fs::read_dir(file.parent().unwrap()).unwrap().count();
        assert_eq!(entries, 1);
    }

    #[test]
    fn failed_rename_leaves_no_tmp() {
        let dir = crate::tmp::TempDir::new("agsync-test").unwrap();
        let target = dir.path().join("taken");
        std::fs::create_dir(&target).unwrap();
        std::fs::write(target.join("inside"), b"x").unwrap();
        assert!(write_atomic(&target, b"data").is_err());
        let names: Vec<_> = std::fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(names, vec![std::ffi::OsString::from("taken")]);
    }

    #[test]
    fn failed_rename_keeps_destination_contents_and_reports_target() {
        let dir = crate::tmp::TempDir::new("agsync-test").unwrap();
        let target = dir.path().join("taken");
        std::fs::create_dir(&target).unwrap();
        std::fs::write(target.join("inside"), b"x").unwrap();
        let err = write_atomic(&target, b"data").unwrap_err();
        assert!(format!("{err:#}").contains("renomear"));
        assert!(target.is_dir());
        assert_eq!(std::fs::read(target.join("inside")).unwrap(), b"x");
        assert_eq!(std::fs::read_dir(&target).unwrap().count(), 1);
    }

    #[cfg(unix)]
    #[test]
    fn user_file_keeps_its_mode_and_every_link_on_the_way() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let file = tmp.path().join("file");
        std::fs::write(&file, "old").unwrap();
        std::fs::set_permissions(&file, Permissions::from_mode(0o600)).unwrap();
        let (near, far) = (tmp.path().join("near"), tmp.path().join("far"));
        symlink("file", &near).unwrap();
        symlink("near", &far).unwrap();
        for (path, text) in [(&file, "plain"), (&far, "chain")] {
            write_user_file(path, text.as_bytes()).unwrap();
            assert_eq!(std::fs::read_to_string(&file).unwrap(), text);
            let mode = std::fs::metadata(&file).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        assert!(std::fs::symlink_metadata(&near).unwrap().is_symlink());
        assert!(std::fs::symlink_metadata(&far).unwrap().is_symlink());
    }

    #[cfg(unix)]
    #[test]
    fn user_file_refuses_a_link_loop() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let link = tmp.path().join("loop");
        std::os::unix::fs::symlink("loop", &link).unwrap();
        let error = write_user_file(&link, b"x").unwrap_err().to_string();
        assert!(error.contains("é um link"), "{error}");
        assert_eq!(std::fs::read_dir(tmp.path()).unwrap().count(), 1);
    }

    #[cfg(unix)]
    fn mode_of(path: &Path) -> u32 {
        use std::os::unix::fs::PermissionsExt;
        std::fs::metadata(path).unwrap().permissions().mode() & 0o777
    }

    #[cfg(unix)]
    #[test]
    fn a_new_user_file_is_private_and_an_existing_one_keeps_its_mode() {
        use std::os::unix::fs::PermissionsExt;
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let file = tmp.path().join("new").join("mcp_config.json");
        write_user_file(&file, b"secret").unwrap();
        assert_eq!(mode_of(&file), 0o600);
        std::fs::set_permissions(&file, Permissions::from_mode(0o644)).unwrap();
        write_user_file(&file, b"again").unwrap();
        assert_eq!(mode_of(&file), 0o644);
    }

    /// Plants links to `victim` on the next `count` temporary names of `f`.
    #[cfg(unix)]
    fn plant_links(dir: &Path, victim: &Path, count: u64) -> Vec<std::path::PathBuf> {
        let next = COUNTER.load(Ordering::Relaxed);
        (next..next + count)
            .map(|n| {
                let name = dir.join(format!(".f.tmp-{}-{n}", std::process::id()));
                std::os::unix::fs::symlink(victim, &name).unwrap();
                name
            })
            .collect()
    }

    #[cfg(unix)]
    #[test]
    fn a_taken_temporary_name_is_left_alone() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let (file, victim) = (tmp.path().join("f"), tmp.path().join("victim"));
        std::fs::write(&victim, "intact").unwrap();
        let planted = plant_links(tmp.path(), &victim, 50);
        write_user_file(&file, b"new").unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "new");
        assert!(!std::fs::symlink_metadata(&file).unwrap().is_symlink());
        assert_eq!(std::fs::read_to_string(&victim).unwrap(), "intact");
        assert!(planted.iter().all(|p| p.is_symlink()));
    }

    #[cfg(unix)]
    #[test]
    fn with_every_temporary_name_taken_nothing_is_written_or_removed() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let (file, victim) = (tmp.path().join("f"), tmp.path().join("victim"));
        std::fs::write(&victim, "intact").unwrap();
        let planted = plant_links(tmp.path(), &victim, 1000);
        assert!(write_user_file(&file, b"new").is_err());
        assert!(!file.exists());
        assert_eq!(std::fs::read_to_string(&victim).unwrap(), "intact");
        assert!(planted.iter().all(|p| p.is_symlink()));
    }

    /// Changing to another group needs the user to be in one, and another owner needs root.
    #[cfg(unix)]
    #[test]
    fn a_user_file_keeps_its_owner_and_group_when_the_system_allows() {
        use std::os::unix::fs::{MetadataExt, chown};
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let file = tmp.path().join("f");
        std::fs::write(&file, "old").unwrap();
        let groups = crate::process::command("id").arg("-G").output().unwrap();
        let mine = std::fs::metadata(&file).unwrap();
        // Root may pick any id; anyone else only a group they belong to.
        let root = mine.uid() == 0;
        let other = String::from_utf8_lossy(&groups.stdout)
            .split_whitespace()
            .filter_map(|g| g.parse::<u32>().ok())
            .find(|g| *g != mine.gid())
            .or(root.then_some(65534));
        let Some(gid) = other else { return };
        let uid = if root { 65534 } else { mine.uid() };
        chown(&file, Some(uid), Some(gid)).unwrap();
        write_user_file(&file, b"new").unwrap();
        let kept = std::fs::metadata(&file).unwrap();
        assert_eq!((kept.uid(), kept.gid()), (uid, gid));
    }

    /// `sudo -E`: root writes in a folder of the user. Only root can set this up.
    #[cfg(unix)]
    #[test]
    fn a_new_user_file_made_by_root_belongs_to_the_owner_of_the_folder() {
        use std::os::unix::fs::{MetadataExt, chown};
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        if std::fs::metadata(tmp.path()).unwrap().uid() != 0 {
            return;
        }
        chown(tmp.path(), Some(65534), Some(65533)).unwrap();
        // SAFETY: no other test reads this variable with another meaning.
        unsafe { std::env::set_var("SUDO_UID", "65534") };
        // The second one is under folders that do not exist yet.
        for name in ["config.json", "new/sub/config.json"] {
            let file = tmp.path().join(name);
            write_user_file(&file, b"secret").unwrap();
            let made = std::fs::metadata(&file).unwrap();
            assert_eq!((made.uid(), made.gid()), (65534, 65533), "{name}");
            assert_eq!(mode_of(&file), 0o600, "{name}");
        }
        // The folders made on the way, and agsync's own files.
        let own = tmp.path().join("data/state.json");
        write_atomic(&own, b"x").unwrap();
        for made in ["new", "new/sub", "data", "data/state.json"] {
            let made = std::fs::metadata(tmp.path().join(made)).unwrap();
            assert_eq!((made.uid(), made.gid()), (65534, 65533));
        }
        // A third person's folder: what root writes there stays root's.
        let other = tmp.path().join("other");
        std::fs::create_dir(&other).unwrap();
        chown(&other, Some(65532), None).unwrap();
        let file = other.join("sub/config.json");
        write_user_file(&file, b"secret").unwrap();
        assert_eq!(std::fs::metadata(&file).unwrap().uid(), 0);
        assert_eq!(std::fs::metadata(other.join("sub")).unwrap().uid(), 0);
    }

    /// Without root nothing changes: the folder's group is not copied, even one of the user.
    #[cfg(unix)]
    #[test]
    fn a_new_user_file_made_without_root_keeps_the_group_of_the_writer() {
        use std::os::unix::fs::{MetadataExt, chown};
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let mine = std::fs::metadata(tmp.path()).unwrap();
        let groups = crate::process::command("id").arg("-G").output().unwrap();
        let other = String::from_utf8_lossy(&groups.stdout)
            .split_whitespace()
            .filter_map(|g| g.parse::<u32>().ok())
            .find(|g| *g != mine.gid());
        let Some(gid) = other.filter(|_| mine.uid() != 0) else {
            return;
        };
        chown(tmp.path(), None, Some(gid)).unwrap();
        let file = tmp.path().join("config.json");
        write_user_file(&file, b"x").unwrap();
        assert_eq!(std::fs::metadata(&file).unwrap().gid(), mine.gid());
    }

    /// Makes the next `chmod` of this thread fail with `errno`, as a mounted disk would.
    #[cfg(unix)]
    pub(super) fn refuse_chmod(errno: i32) {
        REFUSAL.set(Some(errno));
    }

    #[cfg(unix)]
    thread_local! {
        pub(super) static REFUSAL: std::cell::Cell<Option<i32>> = const { std::cell::Cell::new(None) };
    }

    // Linux numbers: EPERM (vfat, CIFS), EACCES, EOPNOTSUPP and ENOSYS.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_disk_that_refuses_chmod_still_gets_the_user_file() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        for errno in [1, 13, 95, 38] {
            let file = tmp.path().join(format!("f{errno}"));
            for text in ["new", "again"] {
                refuse_chmod(errno);
                write_user_file(&file, text.as_bytes()).unwrap();
                assert_eq!(std::fs::read_to_string(&file).unwrap(), text);
                assert_eq!(mode_of(&file), 0o600, "errno {errno}");
                assert_eq!(REFUSAL.take(), None, "chmod was not tried");
            }
        }
        assert_eq!(std::fs::read_dir(tmp.path()).unwrap().count(), 4);
    }

    // EIO and EROFS.
    #[cfg(target_os = "linux")]
    #[test]
    fn any_other_chmod_failure_still_stops_the_write() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        for errno in [5, 30] {
            refuse_chmod(errno);
            assert!(write_user_file(&tmp.path().join("f"), b"x").is_err());
            assert_eq!(std::fs::read_dir(tmp.path()).unwrap().count(), 0);
        }
    }
}
