//! `secrets.env` values changed since the last apply: news for `check`, like a new commit.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::Secrets;
use super::key::Key;
use crate::state::State;

/// One secret, by name only, whose value changed since agsync wrote it, and the items
/// (`agent: mcp name`) that still hold the old value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stale {
    pub name: String,
    pub items: Vec<String>,
}

/// Secrets whose print in `state` no longer matches `secrets.env`. Without `key` every
/// printed secret counts as changed. A name gone from the file is left out: the plan
/// holds that MCP and says the secret is missing. Entries without prints (an apply
/// before they existed) are never news.
pub fn stale(state: &State, secrets: &Secrets, key: Option<&Key>) -> Vec<Stale> {
    let mut found: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for (agent, entries) in &state.agents {
        for (item, tracked) in &entries.mcps {
            for (name, print) in &tracked.secrets {
                let Some(value) = secrets.file_value(name) else {
                    continue;
                };
                let same = key.is_some_and(|key| key.secret(name, value) == *print);
                if !same {
                    found
                        .entry(name)
                        .or_default()
                        .push(format!("{agent}: mcp {item}"));
                }
            }
        }
    }
    found
        .into_iter()
        .map(|(name, items)| Stale {
            name: name.to_string(),
            items,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::Tracked;
    use crate::tmp::TempDir;

    fn state_with(key: &Key, name: &str, value: &str) -> State {
        let mut state = State::default();
        let tracked = Tracked {
            hash: "h".into(),
            secrets: BTreeMap::from([(name.to_string(), key.secret(name, value))]),
            ..Tracked::default()
        };
        state
            .agent_mut("claude")
            .mcps
            .insert("oracle".into(), tracked);
        state
    }

    fn file(name: &str, value: &str) -> Secrets {
        Secrets::from_file_values(BTreeMap::from([(name.to_string(), value.to_string())]))
    }

    fn key() -> (TempDir, Key) {
        let tmp = TempDir::new("agsync-test").unwrap();
        let key = Key::load_or_create(tmp.path()).unwrap();
        (tmp, key)
    }

    #[test]
    fn a_changed_value_names_the_secret_and_the_items() {
        let (_tmp, key) = key();
        let state = state_with(&key, "DATABASES", "velha-senha-1");
        let found = stale(&state, &file("DATABASES", "nova-senha-1"), Some(&key));
        let expected = Stale {
            name: "DATABASES".into(),
            items: vec!["claude: mcp oracle".into()],
        };
        assert_eq!(found, [expected]);
        let json = serde_json::to_string(&found).unwrap();
        assert!(!json.contains("senha"), "{json}");
    }

    #[test]
    fn the_same_value_is_no_news() {
        let (_tmp, key) = key();
        let state = state_with(&key, "DATABASES", "mesma-senha-2");
        assert!(stale(&state, &file("DATABASES", "mesma-senha-2"), Some(&key)).is_empty());
    }

    #[test]
    fn a_secret_removed_from_the_file_is_no_news() {
        let (_tmp, key) = key();
        let state = state_with(&key, "DATABASES", "senha-3");
        assert!(stale(&state, &Secrets::default(), Some(&key)).is_empty());
    }

    #[test]
    fn an_old_state_without_prints_is_no_news() {
        let (_tmp, key) = key();
        let mut state = State::default();
        let tracked = Tracked {
            hash: "h".into(),
            ..Tracked::default()
        };
        state
            .agent_mut("claude")
            .mcps
            .insert("oracle".into(), tracked);
        assert!(stale(&state, &file("DATABASES", "x"), Some(&key)).is_empty());
        assert!(stale(&state, &file("DATABASES", "x"), None).is_empty());
    }

    #[test]
    fn without_the_key_every_printed_secret_is_news() {
        let (_tmp, key) = key();
        let state = state_with(&key, "DATABASES", "mesma-senha-5");
        let found = stale(&state, &file("DATABASES", "mesma-senha-5"), None);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].name, "DATABASES");
    }
}
