//! `<data>/agsync.lock`: one run at a time may write `state.json` and `pending.json`.

use std::fs::{File, OpenOptions, TryLockError};
use std::io::ErrorKind;
use std::path::Path;

use anyhow::Context;

use crate::paths::Dirs;

/// Held lock, released when dropped (also when the process dies).
#[derive(Debug)]
pub struct Lock {
    _file: File,
}

impl Lock {
    /// Takes the lock now, or returns `None` when another run holds it.
    pub fn try_take(dirs: &Dirs) -> anyhow::Result<Option<Lock>> {
        let file = open(dirs)?;
        match file.try_lock() {
            Ok(()) => Ok(Some(Lock { _file: file })),
            Err(TryLockError::WouldBlock) => Ok(None),
            Err(TryLockError::Error(e)) => Err(e).context("travar agsync.lock"),
        }
    }

    /// Waits for the lock; says so on stderr when another run holds it.
    pub fn wait(dirs: &Dirs) -> anyhow::Result<Lock> {
        if let Some(lock) = Lock::try_take(dirs)? {
            return Ok(lock);
        }
        crate::say::err!("outro agsync (check ou apply) está rodando; esperando ele terminar...");
        let file = open(dirs)?;
        file.lock().context("esperar agsync.lock")?;
        Ok(Lock { _file: file })
    }
}

fn open(dirs: &Dirs) -> anyhow::Result<File> {
    crate::own::create_dir_all(&dirs.data)
        .with_context(|| format!("criar {}", dirs.data.display()))?;
    open_file(&dirs.lock_file())
}

/// Opens a lock file, making it when missing. A link is refused: through one that leads nowhere,
/// a `sudo` run would create its target as root.
pub(crate) fn open_file(path: &Path) -> anyhow::Result<File> {
    crate::regular::check(path)?;
    anyhow::ensure!(
        !path.is_symlink(),
        "{} é um link; apague-o e rode de novo",
        path.display()
    );
    // `create_new` never follows a link, not even one made after the check above.
    let opened = match OpenOptions::new().write(true).create_new(true).open(path) {
        Ok(file) => {
            crate::own::give(path);
            Ok(file)
        }
        Err(e) if e.kind() == ErrorKind::AlreadyExists => OpenOptions::new().write(true).open(path),
        Err(e) => Err(e),
    };
    opened.with_context(|| format!("abrir {}", path.display()))
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::*;

    fn take_within(dirs: &Dirs, limit: Duration) -> Option<Lock> {
        let deadline = Instant::now() + limit;
        while Instant::now() < deadline {
            if let Some(lock) = Lock::try_take(dirs).unwrap() {
                return Some(lock);
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        None
    }

    #[test]
    fn a_link_is_refused_and_its_target_never_created() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let dirs = Dirs {
            config: tmp.path().join("config"),
            data: tmp.path().join("data"),
        };
        std::fs::create_dir_all(&dirs.data).unwrap();
        let target = tmp.path().join("target");
        #[cfg(unix)]
        let linked = std::os::unix::fs::symlink(&target, dirs.lock_file());
        #[cfg(windows)]
        let linked = std::os::windows::fs::symlink_file(&target, dirs.lock_file());
        // Windows without developer mode cannot make links.
        if linked.is_err() {
            return;
        }
        let error = Lock::try_take(&dirs).unwrap_err().to_string();
        assert!(error.contains("agsync.lock é um link"), "{error}");
        assert!(!target.exists());
    }

    #[test]
    fn second_taker_is_refused_until_release() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let dirs = Dirs {
            config: tmp.path().join("config"),
            data: tmp.path().join("data"),
        };
        let first = Lock::try_take(&dirs).unwrap().expect("free lock");
        assert!(Lock::try_take(&dirs).unwrap().is_none());
        drop(first);
        let again = take_within(&dirs, Duration::from_secs(10)).expect("lock freed by release");
        assert!(Lock::try_take(&dirs).unwrap().is_none());
        drop(again);
        assert!(Lock::wait(&dirs).is_ok());
    }
}
