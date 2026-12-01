//! What a front end's history screen shows, as plain data: the commit applied now, the one
//! before it (the target of `agsync rollback`), the backups agsync took and the recent lines
//! of `check.log`.
//!
//! Read from local files only (`machine.toml`, `state.json`, the snapshot cache, `backups/`,
//! `logs/check.log`): no network. Nothing new is recorded for it; the dates of the commits are
//! the git dates kept in the snapshot cache.

use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::Serialize;

use crate::checklog;
use crate::machine::Machine;
use crate::paths::Dirs;
use crate::state::{AgentState, State};

/// Most backups listed, newest first.
pub const MAX_BACKUPS: usize = 50;

/// Most lines of `check.log` listed, newest first.
pub const MAX_CHECKS: usize = 20;

/// Everything the history screen draws.
#[derive(Debug, Serialize)]
pub struct HistoryView {
    /// False without a `machine.toml`: nothing was set up here.
    pub configured: bool,
    /// The commit of the last apply without failures; `None` before the first one.
    pub current: Option<CommitView>,
    /// The commit `agsync rollback` goes back to; may be the current one after a partial apply.
    pub previous: Option<CommitView>,
    /// Items agsync manages on this machine now, from `state.json`. After an apply with
    /// failures this counts what it wrote too, so it is not tied to [`HistoryView::current`].
    pub items: usize,
    /// Agents with at least one of those items.
    pub agents: usize,
    /// Where the backups are.
    pub backups_dir: String,
    pub backups: Vec<BackupView>,
    /// Backups in the folder, even past [`MAX_BACKUPS`].
    pub backups_total: usize,
    pub checks: Vec<CheckLine>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct CommitView {
    pub sha: String,
    /// The git date of the commit, UTC; `None` when its snapshot is not cached with one.
    pub committed_at: Option<String>,
}

/// One backup in `backups/`: a copy of an agent's config file, a shell profile, or a skill
/// folder moved aside.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct BackupView {
    /// Its name in `backups/`, the only thing the front end sends back to show it.
    pub name: String,
    /// What was backed up: the config file (`claude.json`) or the folder (`skill review`).
    pub file: String,
    /// The agent whose file it is; `None` for a shell profile or a skill folder.
    pub agent: Option<String>,
    /// When it was taken, UTC.
    pub taken_at: Option<String>,
    pub folder: bool,
}

/// One line of `check.log`, newest first.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct CheckLine {
    pub at: Option<String>,
    pub text: String,
    pub level: CheckLevel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckLevel {
    Info,
    /// The check found changes to apply.
    Pending,
    /// The check failed, could not reach the remote, or found an invalid `agsync.yaml`.
    Error,
}

/// Reads the local files into a [`HistoryView`]; an invalid `machine.toml` or `state.json` is
/// an error naming the file.
pub fn load(dirs: &Dirs) -> anyhow::Result<HistoryView> {
    let backups = backups(&dirs.backups());
    let backups_total = backups.len();
    let mut view = HistoryView {
        configured: dirs.machine_file().is_file(),
        current: None,
        previous: None,
        items: 0,
        agents: 0,
        backups_dir: dirs.backups().display().to_string(),
        backups: backups.into_iter().take(MAX_BACKUPS).collect(),
        backups_total,
        checks: checks(dirs),
    };
    if !view.configured {
        return Ok(view);
    }
    let machine = Machine::load(&dirs.machine_file())?;
    let state = State::load(&dirs.state_file())?;
    let commit = |sha: &String| CommitView {
        sha: sha.clone(),
        committed_at: crate::snapshot_cache::committed_at(
            &dirs.snapshot_cache(),
            &machine.repo,
            sha,
        ),
    };
    view.current = state.commit.as_ref().map(commit);
    view.previous = state.previous.as_ref().map(commit);
    (view.items, view.agents) = applied_items(&state);
    Ok(view)
}

/// The backup called `name` in `backups/`. `name` comes from a front end, so only a plain name
/// of an entry that is there is taken: never a path, nor `..`.
pub fn backup_path(dirs: &Dirs, name: &str) -> anyhow::Result<std::path::PathBuf> {
    let plain = !name.is_empty()
        && name != "."
        && name != ".."
        && !name.contains(['/', '\\', ':'])
        && std::path::Path::new(name).file_name() == Some(std::ffi::OsStr::new(name));
    if !plain {
        anyhow::bail!("backup '{name}' recusado: não é um nome da pasta de backups");
    }
    let path = dirs.backups().join(name);
    if std::fs::symlink_metadata(&path).is_err() {
        anyhow::bail!("backup {} não existe mais", path.display());
    }
    Ok(path)
}

/// Items agsync manages on this machine now and the agents they are on, from `state.json`.
/// After an apply with failures they include what it wrote, past the commit recorded.
fn applied_items(state: &State) -> (usize, usize) {
    let count = |a: &AgentState| a.mcps.len() + a.skills.len() + a.plugins.len();
    let items: usize = state.agents.values().map(count).sum();
    let agents = state.agents.values().filter(|a| count(a) > 0).count();
    (items, agents)
}

/// Every backup in `dir`, newest first; a missing folder has none.
fn backups(dir: &Path) -> Vec<BackupView> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut found: Vec<(u128, BackupView)> = entries
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().to_str()?.to_string();
            let folder = entry.file_type().ok()?.is_dir();
            let modified = entry.metadata().and_then(|m| m.modified()).ok();
            Some(backup(name, folder, modified))
        })
        .collect();
    found.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.name.cmp(&b.1.name)));
    found.into_iter().map(|(_, view)| view).collect()
}

/// A file is `<label>.<millis>` (`agent::backup::copy`); a folder is `<label>-<millis>`
/// (`agent::link`). A name without the millis (`legacy-<UTC>` of `migrate-legacy`) is dated
/// by the time it was last modified.
fn backup(name: String, folder: bool, modified: Option<SystemTime>) -> (u128, BackupView) {
    let split = if folder { '-' } else { '.' };
    let stamped = name
        .rsplit_once(split)
        .and_then(|(label, millis)| Some((label, millis.parse::<u128>().ok()?)))
        .filter(|(label, _)| !label.is_empty());
    let (label, millis) = match stamped {
        Some((label, millis)) => (label, Some(millis)),
        None => (name.as_str(), None),
    };
    let millis = millis.or_else(|| {
        let since = modified?.duration_since(UNIX_EPOCH).ok()?;
        Some(since.as_millis())
    });
    let (file, agent) = what(label, folder);
    let view = BackupView {
        file,
        agent: agent.map(str::to_string),
        taken_at: millis.and_then(utc_of_millis),
        folder,
        name: name.clone(),
    };
    (millis.unwrap_or(0), view)
}

/// `ms` since 1970 as UTC; `None` past what the clock can hold.
fn utc_of_millis(ms: u128) -> Option<String> {
    let secs = u64::try_from(ms / 1000).ok()?;
    let time = UNIX_EPOCH.checked_add(Duration::from_secs(secs))?;
    Some(checklog::utc_of(time))
}

/// What a backup label is a copy of, and of which agent.
fn what(label: &str, folder: bool) -> (String, Option<&'static str>) {
    if folder {
        if label.starts_with("legacy-") {
            return ("sistema antigo (migrate-legacy)".to_string(), None);
        }
        for (prefix, kind) in [("skill-", "skill"), ("cache-", "cache da skill")] {
            if let Some(name) = label.strip_prefix(prefix) {
                return (format!("{kind} {name}"), None);
            }
        }
        return (label.to_string(), None);
    }
    if let Some(shell) = label.strip_prefix("shell-") {
        return (format!("perfil do {shell}"), None);
    }
    let agent = match label {
        "claude.json" | "settings.json" => Some("claude"),
        "codex-config.toml" => Some("codex"),
        "opencode.json" | "opencode.jsonc" => Some("opencode"),
        "hermes-config.yaml" => Some("hermes"),
        "antigravity-mcp_config.json" => Some("antigravity"),
        _ => None,
    };
    (label.to_string(), agent)
}

/// The last [`MAX_CHECKS`] lines of `check.log` (then of `check.log.1`), newest first. A
/// line written before the central redaction may hold a secret of `secrets.env`: it is masked
/// again.
fn checks(dirs: &Dirs) -> Vec<CheckLine> {
    let secrets = crate::secret::file_values(&dirs.config);
    let current = checklog::path(dirs);
    let rotated = current.with_extension("log.1");
    let mut lines = Vec::new();
    for file in [current, rotated] {
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        for line in text.lines().rev().filter(|l| !l.trim().is_empty()) {
            if lines.len() == MAX_CHECKS {
                return lines;
            }
            lines.push(check_line(&crate::secret::redact_with(line, &secrets)));
        }
    }
    lines
}

fn check_line(line: &str) -> CheckLine {
    let (at, text) = match line.split_once(' ') {
        Some((time, rest)) if is_utc(time) => (Some(time.to_string()), rest.trim()),
        _ => (None, line.trim()),
    };
    CheckLine {
        at,
        text: text.to_string(),
        level: level(text),
    }
}

fn is_utc(time: &str) -> bool {
    let b = time.as_bytes();
    b.len() == 20 && b[4] == b'-' && b[7] == b'-' && b[10] == b'T' && b[19] == b'Z'
}

/// The level of a line, by the texts `check` writes (`check.rs`, `pending.rs`, `update.rs`).
fn level(text: &str) -> CheckLevel {
    if text.contains("agsync.yaml invalido") {
        return CheckLevel::Error;
    }
    if text.starts_with("agsync: ") {
        return CheckLevel::Pending;
    }
    let failed = text.starts_with("erro:")
        || text.starts_with("remoto inacessivel")
        || text.contains(" falhou");
    if failed {
        return CheckLevel::Error;
    }
    CheckLevel::Info
}

#[cfg(test)]
mod tests;
