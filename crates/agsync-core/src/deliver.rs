//! Turning an MCP entry with `${VAR}` references into what one agent gets.

use std::collections::BTreeMap;
use std::path::Path;

use crate::hash::hash_bytes;
use crate::mcp::{McpSpec, RefSpot};
use crate::plan::Want;
use crate::secret::key::Key;
use crate::secret::{Origin, Secrets, refs, substitute};
use crate::state::{Tracked, state_key};
use crate::wrapper;

/// The agent's answer to "may a `${VAR}` at this spot stay a reference?"
pub type KeepsRef<'a> = &'a dyn Fn(RefSpot<'_>) -> bool;

/// One MCP server as agsync wants it in one agent.
#[derive(Debug, Clone)]
pub struct McpWant {
    /// Entry with `${VAR}` still unresolved: safe to show and to hash.
    pub shown: McpSpec,
    /// Entry written to the agent: may hold secret values.
    pub write: McpSpec,
    /// State hash: `shown` plus where each secret comes from, never the values.
    pub hash: String,
    /// Commit of the git source, if any.
    pub sha: Option<String>,
    /// Values taken from `secrets.env`, by name: only their prints go to the state. Empty
    /// once the entry is wrapped by `mcp-run`, which reads them at start.
    pub from_file: BTreeMap<String, String>,
}

impl McpWant {
    /// Resolves every `${VAR}`. A variable from the user's environment stays a reference
    /// at the spots `keeps_ref` accepts; otherwise its value is written.
    /// Returns the missing variable names when any is undefined.
    pub fn new(
        shown: McpSpec,
        secrets: &Secrets,
        keeps_ref: KeepsRef,
        sha: Option<String>,
    ) -> Result<McpWant, Vec<String>> {
        let mut origins = Vec::new();
        let mut missing = Vec::new();
        let mut from_file = BTreeMap::new();
        for name in shown.secret_refs() {
            match secrets.lookup(&name) {
                Some((Origin::File, value)) => {
                    from_file.insert(name.clone(), value);
                    origins.push((name, Origin::File));
                }
                Some((origin, _)) => origins.push((name, origin)),
                None => missing.push(name),
            }
        }
        if !missing.is_empty() {
            return Err(missing);
        }
        let write = written(&shown, secrets, keeps_ref);
        let hash = state_hash(&shown, &origins);
        Ok(McpWant {
            shown,
            write,
            hash,
            sha,
            from_file,
        })
    }

    /// Turns a stdio entry that takes a value from `secrets.env` into the call of
    /// `agsync mcp-run`, by the CLI at `exe`. Its `env` entries with such a value are left
    /// out (`mcp-run` sets them), and in the command and args they become markers.
    /// Returns whether the entry was wrapped.
    pub fn wrap(&mut self, name: &str, exe: &Path, secrets: &Secrets, keeps_ref: KeepsRef) -> bool {
        let McpSpec::Stdio { command, args, env } = &self.shown else {
            return false;
        };
        let McpSpec::Stdio { env: written, .. } = &self.write else {
            return false;
        };
        if self.from_file.is_empty() {
            return false;
        }
        let from_file = |var: &str| self.from_file.contains_key(var);
        let marked = |spot: RefSpot<'_>| {
            let keep = keeps_ref(spot);
            wrapper::mark(spot.text(), from_file, |var| match secrets.lookup(var) {
                Some((Origin::Env, _)) if keep => None,
                other => other.map(|(_, value)| value),
            })
        };
        let mut wrapped_args = vec!["mcp-run".to_string(), name.to_string(), "--".to_string()];
        wrapped_args.push(marked(RefSpot::Command(command)));
        wrapped_args.extend(args.iter().map(|arg| marked(RefSpot::Arg(arg))));
        let has_value = |key: &String| {
            env.get(key)
                .is_some_and(|text| refs(text).iter().any(|var| from_file(var)))
        };
        let exe = exe.display().to_string();
        let env = written
            .iter()
            .filter(|(key, _)| !has_value(key))
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect();
        // Part of the state hash: an entry written literally before, or with the CLI
        // somewhere else, is an update on the next apply.
        self.hash = hash_bytes(format!("{}\nmcp-run={exe}", self.hash).as_bytes());
        self.write = McpSpec::Stdio {
            command: exe,
            args: wrapped_args,
            env,
        };
        // `mcp-run` reads the value when the MCP starts: nothing of it is written, so no
        // print is kept and a changed secret is no news for this entry.
        self.from_file.clear();
        true
    }

    /// State entry, with the prints of the `secrets.env` values written when `key` is set.
    pub fn tracked(&self, key: Option<&Key>) -> Tracked {
        let mut tracked = Tracked {
            hash: self.hash.clone(),
            sha: self.sha.clone(),
            ..Tracked::default()
        };
        if let Some(key) = key.filter(|_| !self.from_file.is_empty()) {
            tracked.secrets = self
                .from_file
                .iter()
                .map(|(name, value)| (name.clone(), key.secret(name, value)))
                .collect();
            tracked.written = Some(key.written(&self.write.hash()));
        }
        tracked
    }

    pub fn want(&self) -> Want {
        Want {
            key: state_key(&self.hash, self.sha.as_deref()),
            write: self.write.hash(),
        }
    }
}

/// Hint for a missing secret.
pub fn missing_hint(name: &str) -> String {
    format!("segredo {name} ausente; defina com `agsync secret set {name}` ou exporte {name}")
}

/// The entry with each `${VAR}` either kept (user environment, at a spot the agent
/// accepts a reference) or resolved to its value.
fn written(shown: &McpSpec, secrets: &Secrets, keeps_ref: KeepsRef) -> McpSpec {
    let values = |text: &str| substitute(text, |name| secrets.lookup(name).map(|(_, v)| v));
    let refs = |text: &str| {
        substitute(text, |name| match secrets.lookup(name) {
            Some((Origin::Env, _)) => None,
            other => other.map(|(_, v)| v),
        })
    };
    shown.map_spots(|spot| match keeps_ref(spot) {
        true => refs(spot.text()),
        false => values(spot.text()),
    })
}

fn state_hash(shown: &McpSpec, origins: &[(String, Origin)]) -> String {
    if origins.is_empty() {
        return shown.hash();
    }
    let mut text = shown.to_json();
    for (name, origin) in origins {
        text.push_str(&format!("\n{name}={}", origin.label()));
    }
    hash_bytes(text.as_bytes())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::agent::codex;

    // Shared by tests that run in parallel: set, never removed.
    const ENV_VAR: &str = "AGSYNC_TEST_DELIVER_ENV";

    fn spec() -> McpSpec {
        McpSpec::Stdio {
            command: "run".into(),
            args: vec![format!("--a=${{{ENV_VAR}}}"), "--b=${FILE_ONLY}".into()],
            env: BTreeMap::from([("T".to_string(), "${FILE_ONLY}".to_string())]),
        }
    }

    fn secrets(value: &str) -> Secrets {
        let file = BTreeMap::from([("FILE_ONLY".to_string(), value.to_string())]);
        Secrets::from_file_values(file)
    }

    #[test]
    fn env_refs_stay_for_expanding_agents_and_file_values_are_written() {
        unsafe { std::env::set_var(ENV_VAR, "env-value") };
        let want = McpWant::new(spec(), &secrets("file-value"), &|_| true, None).unwrap();
        let json = want.write.to_json();
        assert!(json.contains(&format!("--a=${{{ENV_VAR}}}")), "{json}");
        assert!(json.contains("--b=file-value"), "{json}");
        assert!(json.contains(r#""T":"file-value""#), "{json}");

        let codex = McpWant::new(spec(), &secrets("file-value"), &codex::keeps_ref, None).unwrap();
        assert!(codex.write.to_json().contains("--a=env-value"));

        let rotated = McpWant::new(spec(), &secrets("other-value"), &|_| true, None).unwrap();
        assert_eq!(rotated.hash, want.hash);
        assert_ne!(rotated.want().write, want.want().write);
        assert!(!want.hash.contains("file-value"));
    }

    #[test]
    fn missing_secrets_are_listed() {
        let missing = McpWant::new(spec(), &Secrets::default(), &|_| true, None).unwrap_err();
        assert!(missing.contains(&"FILE_ONLY".to_string()));
        assert!(missing_hint("X").contains("agsync secret set X"));
    }

    #[test]
    fn no_refs_keeps_plain_hash_and_sha_goes_in_key() {
        let plain = McpSpec::Http {
            url: "https://x".into(),
            headers: BTreeMap::new(),
        };
        let want = McpWant::new(
            plain.clone(),
            &Secrets::default(),
            &|_| true,
            Some("abc".into()),
        );
        let want = want.unwrap();
        assert_eq!(want.hash, plain.hash());
        assert_eq!(want.want().key, format!("{}@abc", plain.hash()));
    }

    #[test]
    fn codex_keeps_refs_only_in_its_native_spots() {
        let var = "AGSYNC_TEST_DELIVER_CODEX";
        unsafe { std::env::set_var(var, "env-value") };
        let r = format!("${{{var}}}");
        let stdio = McpSpec::Stdio {
            command: "run".into(),
            args: vec![r.clone()],
            env: BTreeMap::from([
                (var.to_string(), r.clone()),
                ("OTHER".to_string(), r.clone()),
                ("FILE".to_string(), "${FILE_ONLY}".to_string()),
            ]),
        };
        let want = McpWant::new(stdio, &secrets("file-value"), &codex::keeps_ref, None).unwrap();
        let McpSpec::Stdio { args, env, .. } = &want.write else {
            panic!("stdio expected");
        };
        assert_eq!(args, &["env-value"]);
        assert_eq!(env[var], r);
        assert_eq!(env["OTHER"], "env-value");
        assert_eq!(env["FILE"], "file-value");

        let http = McpSpec::Http {
            url: format!("https://x/{r}"),
            headers: BTreeMap::from([
                ("Authorization".to_string(), format!("Bearer {r}")),
                ("X-Key".to_string(), r.clone()),
                ("X-Mixed".to_string(), format!("k={r}")),
                ("X-File".to_string(), "${FILE_ONLY}".to_string()),
            ]),
        };
        let want = McpWant::new(http, &secrets("file-value"), &codex::keeps_ref, None).unwrap();
        let McpSpec::Http { url, headers } = &want.write else {
            panic!("http expected");
        };
        assert_eq!(url, "https://x/env-value");
        assert_eq!(headers["Authorization"], format!("Bearer {r}"));
        assert_eq!(headers["X-Key"], r);
        assert_eq!(headers["X-Mixed"], "k=env-value");
        assert_eq!(headers["X-File"], "file-value");
        unsafe { std::env::remove_var(var) };
    }

    #[test]
    fn tracked_prints_only_file_secrets_and_only_with_a_key() {
        unsafe { std::env::set_var(ENV_VAR, "env-value") };
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let key = Key::load_or_create(tmp.path()).unwrap();
        let want = McpWant::new(spec(), &secrets("file-value"), &|_| true, None).unwrap();

        let with = want.tracked(Some(&key));
        assert_eq!(
            with.secrets,
            BTreeMap::from([(
                "FILE_ONLY".to_string(),
                key.secret("FILE_ONLY", "file-value")
            )])
        );
        assert_eq!(with.written, Some(key.written(&want.write.hash())));
        assert_eq!(with.hash, want.hash);
        let json = serde_json::to_string(&with).unwrap();
        assert!(!json.contains("file-value"), "{json}");
        assert!(!json.contains("env-value"), "{json}");

        let without = want.tracked(None);
        assert!(without.secrets.is_empty());
        assert_eq!(without.written, None);
        assert_eq!(without.hash, want.hash);
    }

    #[test]
    fn env_only_secrets_are_never_printed() {
        let var = "AGSYNC_TEST_DELIVER_ENV_ONLY";
        unsafe { std::env::set_var(var, "env-value") };
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let key = Key::load_or_create(tmp.path()).unwrap();
        let env_only = McpSpec::Stdio {
            command: "run".into(),
            args: vec![format!("${{{var}}}")],
            env: BTreeMap::new(),
        };
        let want = McpWant::new(env_only, &Secrets::default(), &|_| true, None).unwrap();
        assert!(want.from_file.is_empty());
        let tracked = want.tracked(Some(&key));
        assert!(tracked.secrets.is_empty());
        assert_eq!(tracked.written, None);
        unsafe { std::env::remove_var(var) };
    }

    #[test]
    fn an_entry_without_refs_has_no_prints() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let key = Key::load_or_create(tmp.path()).unwrap();
        let plain = McpSpec::Http {
            url: "https://x".into(),
            headers: BTreeMap::new(),
        };
        let want = McpWant::new(plain, &Secrets::default(), &|_| true, None).unwrap();
        let tracked = want.tracked(Some(&key));
        assert!(tracked.secrets.is_empty());
        assert_eq!(tracked.written, None);
    }
}
