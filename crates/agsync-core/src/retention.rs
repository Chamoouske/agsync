//! Keeps `backups/` and `logs/build-*.log` from growing without limit.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::paths::Dirs;

/// How many copies of each label a clean apply keeps.
pub const KEEP: usize = 10;

type LabelOf = fn(&str, bool) -> Option<(String, u128)>;

/// Deletes all but the `KEEP` newest backups and build logs of each label; returns how
/// many it deleted. Names it does not recognize (`legacy-<UTC>`, `check.log`) are kept.
/// Tries every entry of both folders and fails with the first error.
pub fn prune(dirs: &Dirs) -> anyhow::Result<usize> {
    let mut errors = Vec::new();
    let backups = prune_dir(&dirs.backups(), backup_label, &mut errors);
    let logs = prune_dir(&dirs.logs(), build_log_label, &mut errors);
    match errors.into_iter().next() {
        Some(error) => Err(error),
        None => Ok(backups + logs),
    }
}

/// A file is `<label>.<millis>` (`agent::backup::copy`), a folder `<label>-<millis>`
/// (`agent::link`); a file and a folder never share a label.
fn backup_label(name: &str, folder: bool) -> Option<(String, u128)> {
    let split = if folder { '-' } else { '.' };
    let (label, millis) = name.rsplit_once(split)?;
    let millis = millis.parse().ok()?;
    if label.is_empty() {
        return None;
    }
    let kind = if folder { "folder" } else { "file" };
    Some((format!("{kind}:{label}"), millis))
}

/// `build-<name>-<sha>-<millis>.log` (`source::log_path`), labeled by `<name>` so the
/// builds of a source at every commit count together.
fn build_log_label(name: &str, folder: bool) -> Option<(String, u128)> {
    if folder {
        return None;
    }
    let stem = name.strip_prefix("build-")?.strip_suffix(".log")?;
    let (rest, millis) = stem.rsplit_once('-')?;
    let (source, _sha) = rest.rsplit_once('-')?;
    if source.is_empty() {
        return None;
    }
    Some((source.to_string(), millis.parse().ok()?))
}

/// Deletes the entries of `dir` past the `KEEP` newest of their label and returns how many
/// it deleted; each failure goes to `errors`. A missing folder has nothing to delete.
fn prune_dir(dir: &Path, label_of: LabelOf, errors: &mut Vec<anyhow::Error>) -> usize {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return 0,
        Err(e) => {
            errors.push(anyhow::Error::new(e).context(format!("ler {}", dir.display())));
            return 0;
        }
    };
    // What is old there may be someone else's.
    if let Err(e) = crate::own::check_folder(dir) {
        errors.push(e);
        return 0;
    }
    let mut by_label: BTreeMap<String, Vec<(u128, PathBuf, bool)>> = BTreeMap::new();
    for entry in entries.flatten() {
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        let folder = kind.is_dir();
        let Some(name) = entry.file_name().to_str().map(str::to_string) else {
            continue;
        };
        let Some((label, millis)) = label_of(&name, folder) else {
            continue;
        };
        by_label
            .entry(label)
            .or_default()
            .push((millis, entry.path(), folder));
    }
    let mut deleted = 0;
    for mut copies in by_label.into_values() {
        copies.sort_by_key(|a| std::cmp::Reverse(a.0));
        for (_, path, folder) in copies.into_iter().skip(KEEP) {
            let removed = if folder {
                std::fs::remove_dir_all(&path)
            } else {
                std::fs::remove_file(&path)
            };
            match removed {
                Ok(()) => deleted += 1,
                Err(e) => {
                    errors.push(anyhow::Error::new(e).context(format!("apagar {}", path.display())))
                }
            }
        }
    }
    deleted
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dirs(tmp: &Path) -> Dirs {
        Dirs {
            config: tmp.join("config"),
            data: tmp.join("data"),
        }
    }

    fn file(path: PathBuf) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, "x").unwrap();
    }

    fn names(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn keeps_the_ten_newest_of_each_label() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let dirs = dirs(tmp.path());
        let backups = dirs.backups();
        let logs = dirs.logs();
        for millis in 995..1007 {
            file(backups.join(format!("claude.json.{millis}")));
            file(
                backups
                    .join(format!("skill-review-{millis}"))
                    .join("SKILL.md"),
            );
            file(logs.join(format!("build-git-mcp-0123456789ab-{millis}.log")));
        }
        file(backups.join("settings.json.900"));
        file(backups.join("settings.json.901"));
        std::fs::create_dir_all(backups.join("legacy-20261201T000000Z")).unwrap();
        file(logs.join("build-other-aaaaaaaaaaaa-5.log"));
        file(logs.join("check.log"));
        file(logs.join("check.log.1"));
        file(logs.join("app.log"));

        assert_eq!(prune(&dirs).unwrap(), 6);

        let kept = names(&backups);
        assert!(!kept.contains(&"claude.json.995".to_string()));
        assert!(!kept.contains(&"claude.json.996".to_string()));
        assert!(kept.contains(&"claude.json.997".to_string()));
        assert!(!kept.contains(&"skill-review-996".to_string()));
        assert!(kept.contains(&"skill-review-997".to_string()));
        assert!(kept.contains(&"settings.json.900".to_string()));
        assert!(kept.contains(&"legacy-20261201T000000Z".to_string()));
        assert_eq!(kept.len(), 10 + 10 + 2 + 1);

        let kept = names(&logs);
        assert!(!kept.contains(&"build-git-mcp-0123456789ab-996.log".to_string()));
        assert!(kept.contains(&"build-git-mcp-0123456789ab-997.log".to_string()));
        assert!(kept.contains(&"build-other-aaaaaaaaaaaa-5.log".to_string()));
        assert!(kept.contains(&"check.log.1".to_string()));
        assert!(kept.contains(&"app.log".to_string()));
        assert_eq!(kept.len(), 10 + 1 + 3);
    }

    #[test]
    fn builds_of_one_source_at_different_commits_share_a_label() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let dirs = dirs(tmp.path());
        for millis in 1000..1011 {
            let sha = format!("{millis:012}");
            file(dirs.logs().join(format!("build-mcp-{sha}-{millis}.log")));
        }

        assert_eq!(prune(&dirs).unwrap(), 1);
        assert!(!dirs.logs().join("build-mcp-000000001000-1000.log").exists());
    }

    #[test]
    fn exactly_ten_copies_delete_nothing() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let dirs = dirs(tmp.path());
        for millis in 1..=KEEP {
            file(dirs.backups().join(format!("claude.json.{millis}")));
            file(
                dirs.logs()
                    .join(format!("build-x-0123456789ab-{millis}.log")),
            );
        }

        assert_eq!(prune(&dirs).unwrap(), 0);
        assert_eq!(names(&dirs.backups()).len(), KEEP);
        assert_eq!(names(&dirs.logs()).len(), KEEP);
    }

    #[test]
    fn a_file_and_a_folder_of_the_same_label_are_counted_apart() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let dirs = dirs(tmp.path());
        let backups = dirs.backups();
        for millis in 1..=10 {
            file(backups.join(format!("shared.{millis}")));
            file(backups.join(format!("shared-{millis}")).join("f"));
        }

        assert_eq!(prune(&dirs).unwrap(), 0);
        assert_eq!(names(&backups).len(), 20);

        file(backups.join("shared.11"));
        assert_eq!(prune(&dirs).unwrap(), 1);
        assert!(!backups.join("shared.1").exists());
        assert!(backups.join("shared-1").is_dir());
    }

    #[test]
    fn cache_folders_are_pruned_per_name() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let dirs = dirs(tmp.path());
        let backups = dirs.backups();
        for millis in 1..=11 {
            file(backups.join(format!("cache-a-{millis}")).join("f"));
        }
        for millis in 1..=3 {
            file(backups.join(format!("cache-b-{millis}")).join("f"));
        }

        assert_eq!(prune(&dirs).unwrap(), 1);
        assert!(!backups.join("cache-a-1").exists());
        assert!(backups.join("cache-a-2").is_dir());
        assert!(backups.join("cache-b-1").is_dir());
    }

    #[test]
    fn malformed_names_are_never_deleted() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let dirs = dirs(tmp.path());
        let backups = dirs.backups();
        let logs = dirs.logs();
        for i in 1..=12 {
            for name in [
                format!("claude.json.{i}x"),
                format!(".{i}"),
                format!("claude.json{i}"),
                format!("claude.json.-{i}"),
            ] {
                file(backups.join(name));
            }
            for name in [format!("-{i}"), format!("name-{i}x"), format!("plain{i}")] {
                file(backups.join(name).join("f"));
            }
            for name in [
                format!("build--{i}.log"),
                format!("build-x-{i}.log"),
                format!("build--aaaaaaaaaaaa-{i}.log"),
                format!("build-x-aaaaaaaaaaaa-{i}x.log"),
                format!("build-x-aaaaaaaaaaaa-{i}.txt"),
                format!("x-aaaaaaaaaaaa-{i}.log"),
            ] {
                file(logs.join(name));
            }
            file(logs.join(format!("build-d-{i}.log")).join("f"));
        }
        let before = (names(&backups), names(&logs));

        assert_eq!(prune(&dirs).unwrap(), 0);
        assert_eq!((names(&backups), names(&logs)), before);
    }

    #[cfg(unix)]
    #[test]
    fn a_name_that_is_not_utf8_is_kept() {
        use std::os::unix::ffi::OsStrExt;

        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let dirs = dirs(tmp.path());
        for millis in 1..=11 {
            file(dirs.backups().join(format!("claude.json.{millis}")));
        }
        let odd = dirs
            .backups()
            .join(std::ffi::OsStr::from_bytes(b"claude.json.\xff"));
        std::fs::write(&odd, "x").unwrap();

        assert_eq!(prune(&dirs).unwrap(), 1);
        assert!(odd.exists());
    }

    #[test]
    fn a_folder_in_logs_named_like_a_build_log_is_kept() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let dirs = dirs(tmp.path());
        for millis in 1..=11 {
            file(
                dirs.logs()
                    .join(format!("build-x-0123456789ab-{millis}.log"))
                    .join("f"),
            );
        }

        assert_eq!(prune(&dirs).unwrap(), 0);
        assert_eq!(names(&dirs.logs()).len(), 11);
    }

    #[test]
    fn newest_is_decided_by_the_number_not_the_text() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let dirs = dirs(tmp.path());
        for millis in [9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 100] {
            file(dirs.backups().join(format!("claude.json.{millis}")));
        }

        assert_eq!(prune(&dirs).unwrap(), 1);
        assert!(!dirs.backups().join("claude.json.9").exists());
        assert!(dirs.backups().join("claude.json.100").exists());
    }
    #[test]
    fn missing_folders_prune_nothing() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        assert_eq!(prune(&dirs(tmp.path())).unwrap(), 0);
    }

    #[test]
    fn a_backups_failure_still_prunes_the_logs_and_is_reported() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let dirs = dirs(tmp.path());
        file(dirs.backups());
        for millis in 1..=11 {
            file(
                dirs.logs()
                    .join(format!("build-x-0123456789ab-{millis}.log")),
            );
        }

        let err = prune(&dirs).unwrap_err();
        assert!(format!("{err:#}").contains("backups"), "{err:#}");
        assert!(!dirs.logs().join("build-x-0123456789ab-1.log").exists());
        assert!(dirs.logs().join("build-x-0123456789ab-2.log").exists());
    }

    #[test]
    fn a_read_only_backup_is_still_pruned() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let dirs = dirs(tmp.path());
        for millis in 1..=11 {
            let path = dirs.backups().join(format!("claude.json.{millis}"));
            file(path.clone());
            let mut perms = std::fs::metadata(&path).unwrap().permissions();
            perms.set_readonly(true);
            std::fs::set_permissions(&path, perms).unwrap();
        }

        assert_eq!(prune(&dirs).unwrap(), 1);
        assert!(!dirs.backups().join("claude.json.1").exists());
    }
}
