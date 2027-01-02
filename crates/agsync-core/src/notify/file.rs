//! Notifier that appends `title<TAB>text` lines to a file, so tests can count them.

use std::io::Write;
use std::path::PathBuf;

use anyhow::Context;

use super::Notifier;

pub struct FileNotifier(pub PathBuf);

impl Notifier for FileNotifier {
    fn notify(&self, title: &str, text: &str) -> anyhow::Result<()> {
        let mut file = crate::regular::open_own(&self.0, std::fs::OpenOptions::new().append(true))?;
        writeln!(file, "{title}\t{text}")
            .with_context(|| format!("gravar {}", self.0.display()))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_is_refused_and_its_target_never_created() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let (log, target) = (tmp.path().join("notify.log"), tmp.path().join("target"));
        #[cfg(unix)]
        let linked = std::os::unix::fs::symlink(&target, &log);
        #[cfg(windows)]
        let linked = std::os::windows::fs::symlink_file(&target, &log);
        // Windows without developer mode cannot make links.
        if linked.is_err() {
            return;
        }
        let error = FileNotifier(log).notify("agsync", "x").unwrap_err();
        assert!(
            error.to_string().contains("notify.log é um link"),
            "{error:#}"
        );
        assert!(!target.exists());
    }
}
