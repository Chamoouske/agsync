//! Temporary directory removed on drop, built on std only.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static COUNTER: AtomicU64 = AtomicU64::new(0);

/// A fresh directory under the system temp dir, deleted when dropped.
#[derive(Debug)]
pub struct TempDir {
    path: PathBuf,
}

impl TempDir {
    /// Creates `<temp>/<prefix>-<pid>-<nanos>-<n>`.
    pub fn new(prefix: &str) -> std::io::Result<TempDir> {
        TempDir::new_in(&std::env::temp_dir(), prefix)
    }

    /// Creates `<parent>/<prefix>-<pid>-<nanos>-<n>`, `parent` included.
    pub fn new_in(parent: &Path, prefix: &str) -> std::io::Result<TempDir> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let name = format!("{prefix}-{}-{nanos}-{n}", std::process::id());
        let path = parent.join(name);
        std::fs::create_dir_all(&path)?;
        Ok(TempDir { path })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Deletes the directory now and reports failure instead of ignoring it.
    pub fn close(self) -> std::io::Result<()> {
        let path = self.path.clone();
        std::mem::forget(self);
        remove(&path)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = remove(&self.path);
    }
}

fn remove(path: &Path) -> std::io::Result<()> {
    match std::fs::remove_dir_all(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        other => other,
    }
}

/// A user file `real/<name>`, mode 0600, behind the link `home/<name>`, as a dotfiles repo leaves it.
#[cfg(test)]
#[cfg(unix)]
pub fn linked(root: &Path, name: &str, text: &str) -> (PathBuf, PathBuf) {
    use std::os::unix::fs::PermissionsExt;
    let (home, real) = (root.join("home"), root.join("real"));
    std::fs::create_dir_all(&home).unwrap();
    std::fs::create_dir_all(&real).unwrap();
    let (link, file) = (home.join(name), real.join(name));
    std::fs::write(&file, text).unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600)).unwrap();
    std::os::unix::fs::symlink(&file, &link).unwrap();
    (link, file)
}

/// Checks that `link` still is one and that `file` behind it kept mode 0600; returns its text.
#[cfg(test)]
#[cfg(unix)]
pub fn still_linked(link: &Path, file: &Path) -> String {
    use std::os::unix::fs::PermissionsExt;
    assert!(
        std::fs::symlink_metadata(link).unwrap().is_symlink(),
        "o link virou arquivo"
    );
    let mode = std::fs::metadata(file).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600, "permissão mudou");
    std::fs::read_to_string(file).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removed_on_drop_and_close() {
        let a = TempDir::new("agsync-test").unwrap();
        let b = TempDir::new("agsync-test").unwrap();
        assert_ne!(a.path(), b.path());
        std::fs::write(a.path().join("f"), "x").unwrap();
        let (pa, pb) = (a.path().to_path_buf(), b.path().to_path_buf());
        drop(a);
        b.close().unwrap();
        assert!(!pa.exists());
        assert!(!pb.exists());
    }
}
