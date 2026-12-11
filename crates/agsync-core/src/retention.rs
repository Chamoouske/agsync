//! Keeps `backups/` and `logs/build-*.log` from growing without limit.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::Context;

use crate::paths::Dirs;

/// How many copies of each label a clean apply keeps.
pub const KEEP: usize = 10;

type LabelOf = fn(&str, bool) -> Option<(String, u128)>;

/// Deletes all but the `KEEP` newest backups and build logs of each label; returns how
/// many it deleted. Names it does not recognize (`legacy-<UTC>`, `check.log`) are kept.
pub fn prune(dirs: &Dirs) -> anyhow::Result<usize> {
    let backups = prune_dir(&dirs.backups(), backup_label)?;
    let logs = prune_dir(&dirs.logs(), build_log_label)?;
    Ok(backups + logs)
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

/// Deletes the entries of `dir` past the `KEEP` newest of their label. Tries every one
/// and fails with the first error; a missing folder has nothing to delete.
fn prune_dir(dir: &Path, label_of: LabelOf) -> anyhow::Result<usize> {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(0),
        Err(e) => return Err(e).with_context(|| format!("ler {}", dir.display())),
    };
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
    let mut first_error = None;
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
                    let error = anyhow::Error::new(e).context(format!("apagar {}", path.display()));
                    first_error.get_or_insert(error);
                }
            }
        }
    }
    match first_error {
        Some(error) => Err(error),
        None => Ok(deleted),
    }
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
    fn missing_folders_prune_nothing() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        assert_eq!(prune(&dirs(tmp.path())).unwrap(), 0);
    }
}
