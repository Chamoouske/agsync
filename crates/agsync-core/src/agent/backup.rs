//! Timestamped copies of agent config files, taken before agsync changes them.

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::Context;

/// Copies `file` to `<dir>/<label>.<millis>`, moving to the next millisecond while that
/// name is taken. A missing file needs no backup.
pub fn copy(file: &Path, dir: &Path, label: &str) -> anyhow::Result<()> {
    if !file.is_file() {
        return Ok(());
    }
    let mut millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    crate::own::create_dir_all(dir)?;
    let mut dest = dir.join(format!("{label}.{millis}"));
    while dest.exists() {
        millis += 1;
        dest = dir.join(format!("{label}.{millis}"));
    }
    std::fs::copy(file, &dest).with_context(|| format!("backup de {}", file.display()))?;
    crate::own::give(&dest);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_files_with_the_same_label_keep_two_backups() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let backups = tmp.path().join("backups");
        let first = tmp.path().join("WindowsPowerShell").join("profile.ps1");
        let second = tmp.path().join("PowerShell").join("profile.ps1");
        for (file, text) in [(&first, "first"), (&second, "second")] {
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, text).unwrap();
        }
        for _ in 0..20 {
            copy(&first, &backups, "shell-profile.ps1").unwrap();
            copy(&second, &backups, "shell-profile.ps1").unwrap();
        }
        let mut kept: Vec<String> = std::fs::read_dir(&backups)
            .unwrap()
            .map(|e| std::fs::read_to_string(e.unwrap().path()).unwrap())
            .collect();
        kept.sort();
        assert_eq!(kept.len(), 40);
        assert_eq!(kept.iter().filter(|t| *t == "first").count(), 20);
    }
}
