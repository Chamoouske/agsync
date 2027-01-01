//! `<data>/agsync.lock`: one run at a time may write `state.json` and `pending.json`.

use std::fs::{File, OpenOptions, TryLockError};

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
    let path = dirs.lock_file();
    crate::own::create_dir_all(&dirs.data)
        .with_context(|| format!("criar {}", dirs.data.display()))?;
    crate::regular::check(&path)?;
    let of_root = crate::own::is_root(&path);
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&path)
        .with_context(|| format!("abrir {}", path.display()))?;
    if !of_root {
        crate::own::give(&path);
    }
    Ok(file)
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
