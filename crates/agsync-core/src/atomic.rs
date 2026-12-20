//! Atomic file write: temp file in the same folder, then rename.

use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use anyhow::Context;

static COUNTER: AtomicU64 = AtomicU64::new(0);

/// Writes `bytes` to `path` so readers never see a partial file.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> anyhow::Result<()> {
    let parent = path.parent().context("caminho sem pasta pai")?;
    std::fs::create_dir_all(parent).with_context(|| format!("criar pasta {}", parent.display()))?;
    let file_name = path.file_name().context("caminho sem nome")?;
    let tmp = parent.join(format!(
        ".{}.tmp-{}-{}",
        file_name.to_string_lossy(),
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    let result = write_then_rename(&tmp, path, bytes);
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}

fn write_then_rename(tmp: &Path, path: &Path, bytes: &[u8]) -> anyhow::Result<()> {
    let mut file =
        std::fs::File::create(tmp).with_context(|| format!("gravar {}", tmp.display()))?;
    file.write_all(bytes)
        .with_context(|| format!("gravar {}", tmp.display()))?;
    // Without this a crash after the rename can leave the new name over empty contents.
    file.sync_all()
        .with_context(|| format!("sincronizar {}", tmp.display()))?;
    drop(file);
    std::fs::rename(tmp, path).with_context(|| format!("renomear para {}", path.display()))?;
    Ok(())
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
}
