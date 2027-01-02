//! Text of imported `agsync.yaml` files by url and commit, saved once they parsed
//! and their skill folders were found. A commit never changes, so an entry never
//! goes stale; entries unused for [`MAX_AGE`] are removed, except the imports of the MCPs
//! applied on this machine: an agent not opened for long would not have read them.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use crate::manifest::Manifest;
use crate::paths::IMPORTED_MCPS_FILE;
use crate::state::ImportedMcps;

/// Entries not read for this long are removed on the next save.
pub const MAX_AGE: Duration = Duration::from_secs(30 * 24 * 60 * 60);

/// A hit marks the entry as used only when it was last marked longer ago than this.
const TOUCH_AFTER: Duration = Duration::from_secs(24 * 60 * 60);

/// Manifest saved for `url` at `sha`, or `None` when missing or unreadable.
/// A hit marks the entry as used.
pub fn load(dir: &Path, url: &str, sha: &str) -> Option<Manifest> {
    let path = entry(dir, url, sha);
    let text = std::fs::read_to_string(&path).ok()?;
    let manifest = Manifest::parse(&text).ok()?;
    touch(&path, SystemTime::now());
    Some(manifest)
}

/// Saves the checked `text` for `url` at `sha`, then removes old entries.
pub fn save(dir: &Path, url: &str, sha: &str, text: &str) -> anyhow::Result<()> {
    crate::atomic::write_atomic(&entry(dir, url, sha), text.as_bytes())?;
    evict_unused(dir, SystemTime::now());
    Ok(())
}

fn entry(dir: &Path, url: &str, sha: &str) -> PathBuf {
    let key = crate::hash::hash_bytes(format!("{url}\n{sha}").as_bytes());
    dir.join(format!("{key}.yaml"))
}

/// Whether `path` has a name [`entry`] gives. The cache may be a link to a folder of the user
/// with other files in it, which are never removed.
fn is_entry(path: &Path) -> bool {
    let name = path.file_name().and_then(|name| name.to_str());
    name.and_then(|name| name.strip_suffix(".yaml"))
        .is_some_and(|key| key.len() == 64 && key.bytes().all(|b| b.is_ascii_hexdigit()))
}

fn touch(path: &Path, now: SystemTime) {
    let stale = age(path, now).is_some_and(|age| age > TOUCH_AFTER);
    if !stale {
        return;
    }
    if let Ok(file) = std::fs::File::options().write(true).open(path) {
        file.set_modified(now).ok();
    }
}

/// Time since `path` was last modified; `None` for anything but a regular file, so a
/// symlink planted in the cache never has its target touched or removed.
fn age(path: &Path, now: SystemTime) -> Option<Duration> {
    let meta = std::fs::symlink_metadata(path).ok()?;
    if !meta.file_type().is_file() {
        return None;
    }
    let modified = meta.modified().ok()?;
    now.duration_since(modified).ok()
}

/// [`evict`] sparing the imports in use. `dir` is [`Dirs::import_cache`], so the record of
/// them is beside it. When it cannot be read, nothing is removed.
fn evict_unused(dir: &Path, now: SystemTime) {
    let Some(data) = dir.parent() else {
        return;
    };
    let Ok(imported) = ImportedMcps::load(&data.join(IMPORTED_MCPS_FILE)) else {
        return;
    };
    let keep: Vec<PathBuf> = imported
        .0
        .values()
        .map(|from| entry(dir, &from.git, &from.sha))
        .collect();
    evict(dir, now, &keep);
}

fn evict(dir: &Path, now: SystemTime, keep: &[PathBuf]) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let old = age(&entry.path(), now).is_some_and(|age| age > MAX_AGE);
        if old && is_entry(&entry.path()) && !keep.contains(&entry.path()) {
            std::fs::remove_file(entry.path()).ok();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::ImportedMcp;
    use crate::tmp::TempDir;

    const YAML: &str = "version: 1\nmcps:\n  a:\n    command: node\n";

    fn set_mtime(path: &Path, time: SystemTime) {
        let file = std::fs::File::options().write(true).open(path).unwrap();
        file.set_modified(time).unwrap();
    }

    fn mtime(path: &Path) -> SystemTime {
        std::fs::metadata(path).unwrap().modified().unwrap()
    }

    #[test]
    fn saves_and_loads_by_url_and_sha() {
        let tmp = TempDir::new("agsync-test").unwrap();
        let dir = tmp.path();
        assert!(load(dir, "u", "s1").is_none());
        save(dir, "u", "s1", YAML).unwrap();
        assert!(load(dir, "u", "s1").unwrap().mcps.contains_key("a"));
        assert!(load(dir, "u", "s2").is_none());
        assert!(load(dir, "v", "s1").is_none());
    }

    #[test]
    fn corrupt_entry_is_a_miss() {
        let tmp = TempDir::new("agsync-test").unwrap();
        let dir = tmp.path();
        save(dir, "u", "s", YAML).unwrap();
        std::fs::write(entry(dir, "u", "s"), "version: [").unwrap();
        assert!(load(dir, "u", "s").is_none());
    }

    #[test]
    fn evicts_only_old_entries() {
        let tmp = TempDir::new("agsync-test").unwrap();
        let dir = tmp.path();
        save(dir, "u", "old", YAML).unwrap();
        save(dir, "u", "new", YAML).unwrap();
        let later = SystemTime::now() + MAX_AGE + Duration::from_secs(60);
        set_mtime(&entry(dir, "u", "new"), later);
        evict(dir, later, &[]);
        assert!(!entry(dir, "u", "old").exists());
        assert!(entry(dir, "u", "new").exists());
    }

    #[test]
    fn only_entries_are_evicted() {
        let tmp = TempDir::new("agsync-test").unwrap();
        let dir = tmp.path();
        let old = SystemTime::now() - 2 * MAX_AGE;
        let others = ["notes.txt", "agsync.yaml", "passwd"].map(|name| dir.join(name));
        for path in &others {
            std::fs::write(path, "x").unwrap();
            set_mtime(path, old);
        }
        save(dir, "u", "s", YAML).unwrap();
        assert!(others.iter().all(|path| path.is_file()));
    }

    #[test]
    fn an_old_import_of_an_applied_mcp_stays() {
        let tmp = TempDir::new("agsync-test").unwrap();
        let dir = tmp.path().join("imports");
        save(&dir, "u", "applied", YAML).unwrap();
        save(&dir, "u", "unused", YAML).unwrap();
        let from = ImportedMcp {
            git: "u".into(),
            git_ref: "main".into(),
            sha: "applied".into(),
        };
        ImportedMcps([("a".to_string(), from)].into())
            .save(&tmp.path().join(IMPORTED_MCPS_FILE))
            .unwrap();
        let old = SystemTime::now() - MAX_AGE - Duration::from_secs(60);
        set_mtime(&entry(&dir, "u", "applied"), old);
        set_mtime(&entry(&dir, "u", "unused"), old);
        save(&dir, "u", "new", YAML).unwrap();
        assert!(entry(&dir, "u", "applied").exists());
        assert!(!entry(&dir, "u", "unused").exists());
    }

    #[test]
    fn hit_marks_use_at_most_once_a_day() {
        let tmp = TempDir::new("agsync-test").unwrap();
        let dir = tmp.path();
        let path = entry(dir, "u", "s");
        save(dir, "u", "s", YAML).unwrap();
        let hour_ago = SystemTime::now() - Duration::from_secs(60 * 60);
        set_mtime(&path, hour_ago);
        let before = mtime(&path);
        assert!(load(dir, "u", "s").is_some());
        assert_eq!(mtime(&path), before);
        set_mtime(&path, SystemTime::now() - 2 * TOUCH_AFTER);
        assert!(load(dir, "u", "s").is_some());
        assert!(mtime(&path) > hour_ago);
    }

    #[cfg(unix)]
    #[test]
    fn symlinked_entry_is_never_touched_or_evicted() {
        let tmp = TempDir::new("agsync-test").unwrap();
        let dir = tmp.path().join("cache");
        std::fs::create_dir_all(&dir).unwrap();
        let target = tmp.path().join("target.yaml");
        std::fs::write(&target, YAML).unwrap();
        let old = SystemTime::now() - 2 * MAX_AGE;
        set_mtime(&target, old);
        let before = mtime(&target);
        let link = entry(&dir, "u", "s");
        std::os::unix::fs::symlink(&target, &link).unwrap();
        load(&dir, "u", "s");
        assert_eq!(mtime(&target), before);
        evict(&dir, SystemTime::now(), &[]);
        assert!(std::fs::symlink_metadata(&link).is_ok());
        assert!(target.is_file());
    }
}
