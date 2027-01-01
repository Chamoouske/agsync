//! `state.json`: what agsync wrote, so it only ever touches its own entries.

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::Context;
use serde::{Deserialize, Serialize};

/// How a skill folder was placed in the agent's skills dir.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LinkMode {
    Symlink,
    Junction,
    Copy,
}

/// One entry written by agsync. `hash` never depends on secret values.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tracked {
    pub hash: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<LinkMode>,
    /// Commit of the git source, for items built or copied from one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha: Option<String>,
    /// Id the agent uses to uninstall a plugin (`name@marketplace` or package spec).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plugin: Option<String>,
    /// Print ([`crate::secret::key::Key::secret`]) of each `secrets.env` value written,
    /// by name. Never the value or a plain hash of it.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub secrets: BTreeMap<String, String>,
    /// Print ([`crate::secret::key::Key::written`]) of the entry as written, set when it
    /// holds a `secrets.env` value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub written: Option<String>,
}

impl Tracked {
    /// Identity compared with [`crate::plan::Want::key`].
    pub fn key(&self) -> String {
        state_key(&self.hash, self.sha.as_deref())
    }
}

/// `hash`, plus `@sha` for items from a git source.
pub fn state_key(hash: &str, sha: Option<&str>) -> String {
    match sha {
        Some(sha) => format!("{hash}@{sha}"),
        None => hash.to_string(),
    }
}

/// Entries written for one agent.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AgentState {
    #[serde(default)]
    pub mcps: BTreeMap<String, Tracked>,
    #[serde(default)]
    pub skills: BTreeMap<String, Tracked>,
    #[serde(default)]
    pub plugins: BTreeMap<String, Tracked>,
}

/// Repo, ref and commit an imported MCP was read from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImportedMcp {
    pub git: String,
    #[serde(rename = "ref")]
    pub git_ref: String,
    pub sha: String,
}

/// Where each imported MCP was read from, by name, so `agsync mcp-run` finds it offline.
/// Kept in its own file, not in `state.json`: an older agsync rejects unknown fields there.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ImportedMcps(pub BTreeMap<String, ImportedMcp>);

impl ImportedMcps {
    /// Missing file means no imported MCP.
    pub fn load(path: &Path) -> anyhow::Result<ImportedMcps> {
        let text = match crate::regular::read_to_string(path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Ok(ImportedMcps::default());
            }
            Err(e) => return Err(e).with_context(|| format!("ler {}", path.display())),
        };
        serde_json::from_str(&text).with_context(|| format!("{} inválido", path.display()))
    }

    /// Writes the file; with nothing to write, removes it.
    pub fn save(&self, path: &Path) -> anyhow::Result<()> {
        if self.0.is_empty() {
            return match std::fs::remove_file(path) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                    Err(e).with_context(|| format!("remover {}", path.display()))
                }
                _ => Ok(()),
            };
        }
        let text = serde_json::to_string_pretty(self)?;
        crate::atomic::write_atomic(path, text.as_bytes())
    }
}

/// Whole state file.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct State {
    pub commit: Option<String>,
    /// Commit applied before [`State::commit`], the target of `agsync rollback`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous: Option<String>,
    #[serde(default)]
    pub agents: BTreeMap<String, AgentState>,
}

impl State {
    /// Missing file means empty state.
    pub fn load(path: &Path) -> anyhow::Result<State> {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(State::default()),
            Err(e) => return Err(e).with_context(|| format!("ler {}", path.display())),
        };
        serde_json::from_str(&text).with_context(|| format!("{} inválido", path.display()))
    }

    pub fn save(&self, path: &Path) -> anyhow::Result<()> {
        let text = serde_json::to_string_pretty(self)?;
        crate::atomic::write_atomic(path, text.as_bytes())
    }

    /// Records `commit` as applied; the one before it becomes [`State::previous`].
    pub fn applied(&mut self, commit: &str) {
        if self.commit.as_deref() == Some(commit) {
            return;
        }
        if let Some(old) = self.commit.replace(commit.to_string()) {
            self.previous = Some(old);
        }
    }

    /// Records an apply of `attempted` with failures: [`State::commit`] stays the last
    /// clean commit. When `attempted` is a new commit, the clean one becomes
    /// [`State::previous`], so `rollback` undoes the partial apply; a failed re-apply of
    /// [`State::commit`] or a failed rollback to [`State::previous`] keep the target.
    pub fn partly_applied(&mut self, attempted: &str) {
        let is_current = self.commit.as_deref() == Some(attempted);
        let is_previous = self.previous.as_deref() == Some(attempted);
        if is_current || is_previous {
            return;
        }
        if let Some(clean) = self.commit.clone() {
            self.previous = Some(clean);
        }
    }

    pub fn agent(&self, name: &str) -> AgentState {
        self.agents.get(name).cloned().unwrap_or_default()
    }

    pub fn agent_mut(&mut self, name: &str) -> &mut AgentState {
        self.agents.entry(name.to_string()).or_default()
    }
}

/// Name to key view, as the planner wants it.
pub fn keys(entries: &BTreeMap<String, Tracked>) -> BTreeMap<String, String> {
    entries
        .iter()
        .map(|(name, t)| (name.clone(), t.key()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_file_is_empty_and_round_trips() {
        let dir = crate::tmp::TempDir::new("agsync-test").unwrap();
        let file = dir.path().join("state.json");
        assert_eq!(State::load(&file).unwrap(), State::default());

        let mut state = State {
            commit: Some("abc".into()),
            ..State::default()
        };
        let claude = state.agent_mut("claude");
        claude.mcps.insert(
            "echo".into(),
            Tracked {
                hash: "h1".into(),
                mode: None,
                sha: None,
                plugin: None,
                ..Tracked::default()
            },
        );
        claude.skills.insert(
            "hello".into(),
            Tracked {
                hash: "h2".into(),
                mode: Some(LinkMode::Junction),
                sha: Some("abc".into()),
                plugin: None,
                ..Tracked::default()
            },
        );
        claude.plugins.insert(
            "p1".into(),
            Tracked {
                hash: "h3".into(),
                mode: None,
                sha: None,
                plugin: Some("p1@mkt".into()),
                ..Tracked::default()
            },
        );
        state.save(&file).unwrap();
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(text.contains("\"junction\""));
        assert_eq!(State::load(&file).unwrap(), state);
        assert!(text.contains("\"plugin\": \"p1@mkt\""));
        assert_eq!(keys(&state.agent("claude").mcps)["echo"], "h1");
        assert_eq!(keys(&state.agent("claude").skills)["hello"], "h2@abc");
        assert_eq!(
            state.agent("claude").plugins["p1"].plugin.as_deref(),
            Some("p1@mkt")
        );
    }

    #[test]
    fn a_new_commit_keeps_the_one_before_as_previous() {
        let mut state = State::default();
        state.applied("a");
        assert_eq!(state.previous, None);
        state.applied("a");
        assert_eq!(state.previous, None);
        state.applied("b");
        assert_eq!(
            (state.commit.as_deref(), state.previous.as_deref()),
            (Some("b"), Some("a"))
        );
        state.applied("b");
        assert_eq!(state.previous.as_deref(), Some("a"));
        state.applied("a");
        assert_eq!(state.previous.as_deref(), Some("b"));
    }

    #[test]
    fn partial_applies_in_a_row_keep_the_last_clean_commit() {
        let mut state = State::default();
        state.applied("a");
        state.applied("b");
        state.partly_applied("c");
        state.partly_applied("d");
        assert_eq!(
            (state.commit.as_deref(), state.previous.as_deref()),
            (Some("b"), Some("b"))
        );
    }

    #[test]
    fn a_partial_apply_makes_the_last_clean_commit_the_rollback_target() {
        let mut state = State::default();
        state.partly_applied("a");
        assert_eq!(
            (state.commit.as_deref(), state.previous.as_deref()),
            (None, None)
        );
        state.applied("a");
        state.applied("b");
        state.partly_applied("c");
        assert_eq!(
            (state.commit.as_deref(), state.previous.as_deref()),
            (Some("b"), Some("b"))
        );
        state.applied("c");
        assert_eq!(
            (state.commit.as_deref(), state.previous.as_deref()),
            (Some("c"), Some("b"))
        );
    }

    #[test]
    fn a_failed_re_apply_or_rollback_keeps_the_rollback_target() {
        let mut state = State::default();
        state.applied("a");
        state.applied("b");
        state.partly_applied("b");
        assert_eq!(state.previous.as_deref(), Some("a"));
        state.partly_applied("a");
        assert_eq!(
            (state.commit.as_deref(), state.previous.as_deref()),
            (Some("b"), Some("a"))
        );
    }

    #[test]
    fn old_state_without_prints_loads_and_prints_round_trip() {
        let dir = crate::tmp::TempDir::new("agsync-test").unwrap();
        let file = dir.path().join("state.json");
        let old = r#"{"agents":{"claude":{"mcps":{"echo":{"hash":"h1"}}}}}"#;
        std::fs::write(&file, old).unwrap();
        let state = State::load(&file).unwrap();
        let echo = &state.agent("claude").mcps["echo"];
        assert!(echo.secrets.is_empty());
        assert_eq!(echo.written, None);

        state.save(&file).unwrap();
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(!text.contains("secrets"), "{text}");
        assert!(!text.contains("written"), "{text}");

        let mut state = state;
        let entry = state.agent_mut("claude").mcps.get_mut("echo").unwrap();
        entry.secrets.insert("DB".into(), "print-a".into());
        entry.written = Some("print-w".into());
        state.save(&file).unwrap();
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(text.contains("\"DB\": \"print-a\""), "{text}");
        assert_eq!(State::load(&file).unwrap(), state);
    }
}
