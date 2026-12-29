//! Which commit each MCP entry written on this machine came from. A partial apply does not
//! move [`State::commit`](crate::state::State::commit) (the last clean one), but the entries
//! it did write are of the new commit, and `mcp-run` must read that one.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

/// The `mcp-commits.json` file. An agsync without it never reads it.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct McpCommits {
    /// [`State::commit`](crate::state::State::commit) when the records were written. Once it
    /// moves (a clean apply, also of an agsync that does not write this file), they are stale.
    base: Option<String>,
    mcps: BTreeMap<String, String>,
}

impl McpCommits {
    /// The records made over `base`; empty when the file is missing, invalid or stale.
    pub fn load(path: &Path, base: Option<&str>) -> McpCommits {
        let found = std::fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str::<McpCommits>(&text).ok())
            .filter(|found| found.base.as_deref() == base);
        found.unwrap_or_else(|| McpCommits {
            base: base.map(String::from),
            mcps: BTreeMap::new(),
        })
    }

    pub fn get(&self, name: &str) -> Option<&str> {
        self.mcps.get(name).map(String::as_str)
    }

    /// Every commit some entry came from.
    pub fn commits(&self) -> impl Iterator<Item = &str> {
        self.mcps.values().map(String::as_str)
    }

    /// Records that the entry of `name` now on the machine came from `commit`, and saves.
    pub fn record(&mut self, path: &Path, name: &str, commit: &str) -> anyhow::Result<()> {
        let old = self.mcps.insert(name.to_string(), commit.to_string());
        if old.as_deref() == Some(commit) {
            return Ok(());
        }
        let text = serde_json::to_string_pretty(self)?;
        crate::atomic::write_atomic(path, text.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_count_only_over_the_clean_commit_they_were_made_on() {
        let tmp = crate::tmp::TempDir::new("mcp-commits").unwrap();
        let file = tmp.path().join("mcp-commits.json");
        assert_eq!(McpCommits::load(&file, None).get("a"), None);
        McpCommits::load(&file, Some("clean"))
            .record(&file, "a", "partial")
            .unwrap();
        assert_eq!(
            McpCommits::load(&file, Some("clean")).get("a"),
            Some("partial")
        );
        // Also the case of an agsync without this file applying cleanly afterwards.
        assert_eq!(McpCommits::load(&file, Some("newer")).get("a"), None);
        assert_eq!(McpCommits::load(&file, None).get("a"), None);
        std::fs::write(&file, "{").unwrap();
        assert_eq!(McpCommits::load(&file, Some("clean")).get("a"), None);
    }
}
