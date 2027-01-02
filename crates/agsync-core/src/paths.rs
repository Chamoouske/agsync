//! Local config and data directories.

use std::path::PathBuf;

use anyhow::Context;

/// Name of the file with the imported MCPs. Also the mark a binary that reads it carries.
pub const IMPORTED_MCPS_FILE: &str = "imported-mcps.json";

/// Where agsync keeps machine config and data.
#[derive(Debug, Clone)]
pub struct Dirs {
    pub config: PathBuf,
    pub data: PathBuf,
}

impl Dirs {
    /// Honors `AGSYNC_CONFIG_DIR` and `AGSYNC_DATA_DIR`, else the OS defaults.
    pub fn from_env() -> anyhow::Result<Dirs> {
        let config = match std::env::var_os("AGSYNC_CONFIG_DIR") {
            Some(dir) => PathBuf::from(dir),
            None => default_config()?,
        };
        let data = match std::env::var_os("AGSYNC_DATA_DIR") {
            Some(dir) => PathBuf::from(dir),
            None => default_data()?,
        };
        // All agsync keeps is in it: as root, never through a link to another's. Without what
        // may end the name, as `/`, which would follow the link before it is looked at.
        let named = std::path::absolute(&data).unwrap_or_else(|_| data.clone());
        crate::own::check_folder(&named.components().collect::<PathBuf>())?;
        Ok(Dirs { config, data })
    }

    pub fn machine_file(&self) -> PathBuf {
        self.config.join("machine.toml")
    }

    pub fn state_file(&self) -> PathBuf {
        self.data.join("state.json")
    }

    /// Next to the state; an agsync without import support never reads it.
    pub fn imported_mcps_file(&self) -> PathBuf {
        self.data.join(IMPORTED_MCPS_FILE)
    }

    /// Next to the state; see [`crate::mcp_commits`].
    pub fn mcp_commits_file(&self) -> PathBuf {
        self.data.join("mcp-commits.json")
    }

    pub fn backups(&self) -> PathBuf {
        self.data.join("backups")
    }

    pub fn skill_cache(&self) -> PathBuf {
        self.data.join("skills")
    }

    /// Checked `agsync.yaml` text of imported repos, by url and commit.
    pub fn import_cache(&self) -> PathBuf {
        self.data.join("imports")
    }

    /// Checkouts of the config repo, by url and commit.
    pub fn snapshot_cache(&self) -> PathBuf {
        self.data.join("snapshots")
    }

    pub fn sources(&self) -> PathBuf {
        self.data.join("sources")
    }

    pub fn logs(&self) -> PathBuf {
        self.data.join("logs")
    }

    pub fn lock_file(&self) -> PathBuf {
        self.data.join("agsync.lock")
    }

    pub fn pending_file(&self) -> PathBuf {
        self.data.join("pending.json")
    }

    pub fn watch_file(&self) -> PathBuf {
        self.data.join("watch.json")
    }

    pub fn last_check_file(&self) -> PathBuf {
        self.data.join("last-check")
    }

    pub fn hook_started_file(&self) -> PathBuf {
        self.data.join("hook-started-check")
    }
}

/// Absolute path of the running agsync binary.
pub fn current_exe() -> anyhow::Result<PathBuf> {
    let exe = std::env::current_exe().context("caminho do agsync")?;
    Ok(std::path::absolute(&exe).unwrap_or(exe))
}

/// User home: `USERPROFILE` on Windows, `HOME` elsewhere.
pub fn home() -> anyhow::Result<PathBuf> {
    let var = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    env_dir(var)
}

#[cfg(windows)]
fn default_config() -> anyhow::Result<PathBuf> {
    Ok(env_dir("APPDATA")?.join("agsync"))
}

#[cfg(windows)]
fn default_data() -> anyhow::Result<PathBuf> {
    Ok(env_dir("LOCALAPPDATA")?.join("agsync"))
}

#[cfg(not(windows))]
fn default_config() -> anyhow::Result<PathBuf> {
    Ok(home()?.join(".config").join("agsync"))
}

#[cfg(not(windows))]
fn default_data() -> anyhow::Result<PathBuf> {
    Ok(home()?.join(".local").join("share").join("agsync"))
}

fn env_dir(var: &str) -> anyhow::Result<PathBuf> {
    let value = std::env::var_os(var).with_context(|| format!("variável {var} não definida"))?;
    Ok(PathBuf::from(value))
}
