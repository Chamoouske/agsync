//! What a front end's status panel shows, as plain data: the machine, what was applied, what
//! the last `check` found, which agents are here, and every managed item with its situation.
//!
//! Read from local files only (`machine.toml`, `state.json`, `pending.json`, `watch.json`,
//! `last-check`) and from the `PATH`. No network and no agent CLI is run, so it is cheap to
//! read again each time the user comes back to the panel. What is on the remote now is only
//! what the last `check` saw.

use std::collections::{BTreeMap, BTreeSet};
use std::time::SystemTime;

use serde::Serialize;

use crate::agent;
use crate::checklog;
use crate::machine::Machine;
use crate::paths::Dirs;
use crate::pending::{Found, Pending, Summary};
use crate::state::{AgentState, State};
use crate::watch::Watch;

/// Everything the panel draws.
#[derive(Debug, Serialize)]
pub struct PanelView {
    /// False without a `machine.toml`: nothing was set up here; the front end sends the user
    /// to the first use.
    pub configured: bool,
    pub repo: Option<RepoView>,
    /// Every agent agsync knows, in the order it plans them.
    pub agents: Vec<AgentView>,
    pub items: Vec<ItemView>,
    /// What the last `check` found, if anything is pending or the `agsync.yaml` is invalid.
    pub pending: Option<Pending>,
    /// Changes apply would make (builds count when no item changes); 0 when invalid.
    pub changes: usize,
    /// Manual installs with the same name as a declared item.
    pub manual: usize,
}

/// The repo of this machine and the commits around it.
#[derive(Debug, Serialize)]
pub struct RepoView {
    pub repo: String,
    pub git_ref: String,
    pub profiles: Vec<String>,
    /// Commit of the last apply, `None` before the first one.
    pub applied: Option<String>,
    /// When `state.json` was last written, which is when the last apply wrote something. UTC.
    pub applied_at: Option<String>,
    /// The newest commit a check saw: the pending one, else the last one planned.
    pub remote: Option<String>,
    /// When a check last ran: the last line of `check.log`, even if the remote was out of reach.
    /// UTC.
    pub checked_at: Option<String>,
    pub check_interval_minutes: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AgentView {
    pub name: &'static str,
    pub detected: bool,
    /// Why it is not detected, as the agent module words it.
    pub reason: Option<String>,
}

/// One managed item: the same item with the same situation on several agents is one row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ItemView {
    pub name: String,
    pub kind: String,
    pub agents: Vec<String>,
    pub status: ItemStatus,
    /// Why a skipped item is skipped.
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemStatus {
    /// Written by agsync and nothing pending for it.
    UpToDate,
    /// In the repo and not written here yet.
    New,
    /// Written here, and the repo has a newer definition (or someone edited it by hand).
    Changed,
    /// Written here, gone from the repo: apply would remove it.
    Removed,
    /// A manual install with the same name: apply leaves it alone (`--adopt` replaces it).
    Manual,
    /// Written here, but its agent is not detected now.
    Skipped,
}

/// Which agents are on this machine, by looking for their programs in the `PATH`.
pub fn detect_agents() -> Vec<AgentView> {
    agent::AGENTS
        .iter()
        .map(|(name, detect)| match detect() {
            Ok(_) => AgentView {
                name,
                detected: true,
                reason: None,
            },
            Err(reason) => AgentView {
                name,
                detected: false,
                reason: Some(reason),
            },
        })
        .collect()
}

/// [`load_with`] the agents found on this machine now.
pub fn load(dirs: &Dirs) -> anyhow::Result<PanelView> {
    load_with(dirs, detect_agents())
}

/// Reads the local files into a [`PanelView`]; an invalid `machine.toml` or `state.json` is an
/// error naming the file. `agents` is who is detected.
pub fn load_with(dirs: &Dirs, agents: Vec<AgentView>) -> anyhow::Result<PanelView> {
    if !dirs.machine_file().is_file() {
        return Ok(PanelView {
            configured: false,
            repo: None,
            agents,
            items: Vec::new(),
            pending: None,
            changes: 0,
            manual: 0,
        });
    }
    let machine = Machine::load(&dirs.machine_file())?;
    let state = State::load(&dirs.state_file())?;
    let pending = Pending::load(&dirs.pending_file());
    let watch = Watch::load(&dirs.watch_file());
    let repo = RepoView {
        // a URL with a token in it must not reach the screen
        repo: crate::secret::mask_userinfo(&machine.repo),
        git_ref: machine.git_ref,
        profiles: machine.profiles,
        applied: state.commit.clone(),
        applied_at: modified(&dirs.state_file()),
        remote: pending
            .as_ref()
            .map(|p| p.commit.clone())
            .or_else(|| watch.map(|w| w.commit)),
        checked_at: checklog::last_event(dirs),
        check_interval_minutes: machine.check_interval_minutes,
    };
    Ok(PanelView {
        configured: true,
        repo: Some(repo),
        items: items(&state, pending.as_ref(), &agents),
        changes: pending.as_ref().map_or(0, Pending::count),
        manual: pending.as_ref().map_or(0, Pending::manual),
        agents,
        pending,
    })
}

fn modified(path: &std::path::Path) -> Option<String> {
    let time: SystemTime = std::fs::metadata(path).and_then(|m| m.modified()).ok()?;
    Some(checklog::utc_of(time))
}

/// Rows of the table: what is written (from `state.json`) with what the last check found about
/// it, then what the check found that is not written yet.
fn items(state: &State, pending: Option<&Pending>, agents: &[AgentView]) -> Vec<ItemView> {
    // (kind, name, status, reason) -> agents
    let mut rows: BTreeMap<(String, String, ItemStatus, Option<String>), BTreeSet<String>> =
        BTreeMap::new();
    let mut add = |kind: &str, name: &str, status, reason: Option<String>, agent: &str| {
        rows.entry((kind.to_string(), name.to_string(), status, reason))
            .or_default()
            .insert(agent.to_string());
    };
    let summaries: BTreeMap<&str, &Summary> = match pending.map(|p| &p.found) {
        Some(Found::Changes { agents, .. }) => {
            agents.iter().map(|(k, v)| (k.as_str(), v)).collect()
        }
        _ => BTreeMap::new(),
    };
    for (agent, written) in &state.agents {
        let skipped = agents
            .iter()
            .find(|a| a.name == agent && !a.detected)
            .map(|a| {
                a.reason
                    .clone()
                    .unwrap_or_else(|| format!("{agent} nao detectado"))
            });
        let summary = summaries.get(agent.as_str());
        for (kind, name) in tracked(written) {
            let key = format!("{kind} {name}");
            let status = match summary {
                Some(s) if s.changed.contains(&key) => ItemStatus::Changed,
                Some(s) if s.removed.contains(&key) => ItemStatus::Removed,
                _ => ItemStatus::UpToDate,
            };
            match &skipped {
                Some(reason) => add(kind, name, ItemStatus::Skipped, Some(reason.clone()), agent),
                None => add(kind, name, status, None, agent),
            }
        }
    }
    for (agent, summary) in &summaries {
        let written = state.agent(agent);
        let known = |key: &String| wrote(&written, key);
        let groups = [
            (&summary.added, ItemStatus::New),
            (&summary.conflicts, ItemStatus::Manual),
            (&summary.changed, ItemStatus::Changed),
            (&summary.removed, ItemStatus::Removed),
        ];
        for (keys, status) in groups {
            for key in keys.iter().filter(|k| !known(k)) {
                if let Some((kind, name)) = key.split_once(' ') {
                    add(kind, name, status, None, agent);
                }
            }
        }
    }
    let mut out: Vec<ItemView> = rows
        .into_iter()
        .map(|((kind, name, status, reason), agents)| ItemView {
            name,
            kind,
            agents: agents.into_iter().collect(),
            status,
            reason,
        })
        .collect();
    out.sort_by(|a, b| (&a.name, &a.kind, a.status).cmp(&(&b.name, &b.kind, b.status)));
    out
}

/// `(kind, name)` of every entry agsync wrote for one agent.
fn tracked(written: &AgentState) -> impl Iterator<Item = (&'static str, &String)> {
    let mcps = written.mcps.keys().map(|n| ("mcp", n));
    let skills = written.skills.keys().map(|n| ("skill", n));
    let plugins = written.plugins.keys().map(|n| ("plugin", n));
    mcps.chain(skills).chain(plugins)
}

/// True when agsync wrote the item `key` (`mcp x`, `skill y`, `plugin z`) for this agent.
fn wrote(written: &AgentState, key: &str) -> bool {
    let Some((kind, name)) = key.split_once(' ') else {
        return false;
    };
    match kind {
        "mcp" => written.mcps.contains_key(name),
        "skill" => written.skills.contains_key(name),
        "plugin" => written.plugins.contains_key(name),
        _ => false,
    }
}

#[cfg(test)]
mod tests;
