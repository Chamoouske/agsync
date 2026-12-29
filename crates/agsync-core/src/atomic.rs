//! Atomic file write: temp file in the same folder, then rename.

use std::fs::{File, OpenOptions, Permissions};
use std::io::{ErrorKind, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use anyhow::Context;

static COUNTER: AtomicU64 = AtomicU64::new(0);

/// Writes `bytes` to `path` so readers never see a partial file. For agsync's own files; a file
/// the user owns goes through [`write_user_file`].
pub fn write_atomic(path: &Path, bytes: &[u8]) -> anyhow::Result<()> {
    replace(path, bytes, None)
}

/// [`write_atomic`] for a file the user owns (agent configs, shell profiles): a symlink stays one
/// and its target is rewritten, and on Unix the file keeps its permissions. A link that leads to
/// no file is an error, with nothing written.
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
    let keep = match std::fs::metadata(&target) {
        // Windows permissions are the folder's ACL; only its read-only flag would be copied.
        Ok(found) => cfg!(unix).then(|| found.permissions()),
        Err(e) if e.kind() == ErrorKind::NotFound => None,
        Err(e) => return Err(e).with_context(|| format!("ler {}", target.display())),
    };
    replace(&target, bytes, keep)
}

fn replace(path: &Path, bytes: &[u8], keep: Option<Permissions>) -> anyhow::Result<()> {
    let parent = path.parent().context("caminho sem pasta pai")?;
    std::fs::create_dir_all(parent).with_context(|| format!("criar pasta {}", parent.display()))?;
    let file_name = path.file_name().context("caminho sem nome")?;
    let tmp = parent.join(format!(
        ".{}.tmp-{}-{}",
        file_name.to_string_lossy(),
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    let result = write_then_rename(&tmp, path, bytes, keep);
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}

fn write_then_rename(
    tmp: &Path,
    path: &Path,
    bytes: &[u8],
    keep: Option<Permissions>,
) -> anyhow::Result<()> {
    let mut file = create(tmp, keep).with_context(|| format!("gravar {}", tmp.display()))?;
    file.write_all(bytes)
        .with_context(|| format!("gravar {}", tmp.display()))?;
    // Without this a crash after the rename can leave the new name over empty contents.
    file.sync_all()
        .with_context(|| format!("sincronizar {}", tmp.display()))?;
    drop(file);
    std::fs::rename(tmp, path).with_context(|| format!("renomear para {}", path.display()))?;
    Ok(())
}

/// A new file; with `keep`, it has those permissions before any byte of a secret reaches it.
fn create(path: &Path, keep: Option<Permissions>) -> std::io::Result<File> {
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    if keep.is_some() {
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    }
    let file = options.open(path)?;
    if let Some(permissions) = keep {
        file.set_permissions(permissions)?;
    }
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
