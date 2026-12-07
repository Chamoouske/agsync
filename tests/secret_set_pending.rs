//! `agsync secret set --yes` after a `check` found a newer commit: the reapply writes only
//! the users of the secret at the applied commit, so the news about the newer commit stay
//! in `pending.json`, and no secret value reaches the pending file or the state.

mod common;

use common::{Env, fake_bin, git, path_with};

const OLD: &str = "senha-antiga-pend-5521";
const NEW: &str = "senha-nova-pend-9034";

fn yaml(other_arg: &str) -> String {
    format!(
        "version: 1\nmcps:\n  echo:\n    command: node\n    env: {{DATABASES: \"${{AGSYNC_PEND_DB}}\"}}\n  other:\n    command: node\n    args: [\"{other_arg}\"]\n"
    )
}

#[test]
fn news_of_a_newer_commit_survive_a_reapply_and_no_value_is_stored_in_them() {
    let mut env = Env::new();
    let bin = fake_bin(&env, &["codex"]);
    env.path = Some(path_with(&["git", "sh"], &[bin]));
    let log = env.root.path().join("fake.log");
    env.vars = vec![(
        "FAKE_AGENT_LOG".to_string(),
        log.to_string_lossy().to_string(),
    )];
    git(&env.remote, &["init", "-q", "-b", "main"]);
    env.push(&yaml("v1.js"));
    let url = env.remote.to_string_lossy().to_string();
    env.ok(&["init", &url, "--profile", "work"]);
    std::fs::write(
        env.config.join("secrets.env"),
        format!("AGSYNC_PEND_DB={OLD}\n"),
    )
    .unwrap();
    env.ok(&["apply", "--yes"]);
    env.push(&yaml("v2.js"));
    env.forbidden = vec![OLD.to_string(), NEW.to_string()];
    let applied = git(&env.remote, &["rev-parse", "HEAD~1"]);
    let newer = git(&env.remote, &["rev-parse", "HEAD"]);

    env.ok(&["check"]);
    let before = env.pending().expect("check found the newer commit");
    assert_eq!(before["commit"], newer.trim());
    assert_eq!(before["agents"]["codex"]["changed"][0], "mcp other");

    let (ok, out) = env.agsync_with_input(
        &["secret", "set", "AGSYNC_PEND_DB", "--yes"],
        Some(&format!("{NEW}\n")),
    );
    assert!(ok, "{out}");
    assert!(out.contains("atualizado: codex: mcp echo\n"), "{out}");

    let after = env.pending().expect("news of the newer commit survive");
    assert_eq!(after["commit"], newer.trim());
    assert_eq!(after["agents"]["codex"]["changed"][0], "mcp other");
    assert_eq!(
        after["agents"]["codex"]["changed"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert!(after.get("secrets").is_none(), "{after}");
    assert!(env.state().contains(applied.trim()), "{}", env.state());

    let config = std::fs::read_to_string(env.codex_dir.join("config.toml")).unwrap();
    assert!(config.contains(NEW) && !config.contains(OLD), "{config}");
    assert!(
        config.contains("v1.js") && !config.contains("v2.js"),
        "{config}"
    );

    let raw = std::fs::read_to_string(env.data.join("pending.json")).unwrap();
    for value in [OLD, NEW] {
        assert!(!raw.contains(value), "{raw}");
        assert!(!env.state().contains(value));
    }
}
