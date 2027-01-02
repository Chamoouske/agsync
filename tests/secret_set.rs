//! End to end for `agsync secret set` after an apply: it names the agents and MCPs that
//! use the secret and reapplies only them, with `--yes`; without a TTY it leaves the
//! pending news instead. A fake `codex` is the only agent.

mod common;

use common::{Env, fake_bin, git, path_with};

const OLD: &str = "senha-antiga-set-4417";
const NEW: &str = "senha-nova-set-8820";

fn yaml(other_arg: &str) -> String {
    format!(
        "version: 1\nmcps:\n  echo:\n    command: node\n    env: {{DATABASES: \"${{AGSYNC_SET_DB}}\"}}\n  other:\n    command: node\n    args: [\"{other_arg}\"]\n"
    )
}

/// Applied with the old value; then a commit that changes `other` is pushed, not applied.
fn setup() -> Env {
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
        format!("AGSYNC_SET_DB={OLD}\n"),
    )
    .unwrap();
    env.ok(&["apply", "--yes"]);
    env.push(&yaml("v2.js"));
    env.forbidden = vec![OLD.to_string(), NEW.to_string()];
    env
}

fn codex_config(env: &Env) -> String {
    std::fs::read_to_string(env.codex_dir.join("config.toml")).unwrap()
}

fn set(env: &Env, args: &[&str], value: &str) -> String {
    let mut all = vec!["secret", "set"];
    all.extend_from_slice(args);
    let (ok, out) = env.agsync_with_input(&all, Some(&format!("{value}\n")));
    assert!(ok, "{out}");
    out
}

#[test]
fn without_a_tty_it_names_the_users_and_leaves_the_pending_news() {
    let env = setup();
    let state = env.state();
    let out = set(&env, &["AGSYNC_SET_DB"], NEW);
    assert!(
        out.contains("AGSYNC_SET_DB é usado por:\n  codex: mcp echo\n"),
        "{out}"
    );
    assert!(!out.contains("mcp other"), "{out}");
    assert!(
        out.contains("não reaplicado; agsync: secret AGSYNC_SET_DB alterado (codex: mcp echo)"),
        "{out}"
    );
    assert!(out.contains("rode `agsync apply`"), "{out}");
    let config = codex_config(&env);
    assert!(config.contains(OLD) && !config.contains(NEW), "{config}");
    assert_eq!(env.state(), state);
    let pending = env.pending().expect("changed secret left as news");
    assert_eq!(pending["secrets"][0]["name"], "AGSYNC_SET_DB");
    assert_eq!(pending["secrets"][0]["items"][0], "codex: mcp echo");
    let hook = env.ok(&["hook"]);
    assert!(
        hook.contains("secret AGSYNC_SET_DB alterado (codex: mcp echo)"),
        "{hook}"
    );

    let back = set(&env, &["AGSYNC_SET_DB"], OLD);
    assert!(back.contains("nada a reaplicar"), "{back}");
    let pending = env.pending().map(|p| p.to_string()).unwrap_or_default();
    assert!(!pending.contains("\"secrets\""), "{pending}");
}

#[test]
fn yes_reapplies_only_the_users_at_the_applied_commit() {
    let env = setup();
    let applied = git(&env.remote, &["rev-parse", "HEAD~1"]);
    set(&env, &["AGSYNC_SET_DB"], NEW);
    assert!(env.pending().is_some());

    let out = set(&env, &["AGSYNC_SET_DB", "--yes"], NEW);
    assert!(
        out.contains("codex: mcp echo: ok (secret alterado, reaplicar)"),
        "{out}"
    );
    assert!(out.contains("atualizado: codex: mcp echo\n"), "{out}");
    assert!(out.contains("Reinicie ou reconecte o MCP"), "{out}");
    assert!(!out.contains("mcp other: ok"), "{out}");
    let config = codex_config(&env);
    assert!(config.contains(NEW) && !config.contains(OLD), "{config}");
    assert!(
        config.contains("v1.js") && !config.contains("v2.js"),
        "{config}"
    );
    assert!(env.state().contains(&applied), "{}", env.state());
    assert!(env.pending().is_none(), "{:?}", env.pending());

    let again = set(&env, &["AGSYNC_SET_DB", "--yes"], NEW);
    assert!(again.contains("nada a reaplicar"), "{again}");
}

#[test]
fn a_secret_nobody_uses_is_only_saved() {
    let env = setup();
    let config = codex_config(&env);
    let out = set(&env, &["AGSYNC_SET_UNUSED", "--yes"], NEW);
    assert!(
        out.contains("nenhum agente ou MCP aplicado usa AGSYNC_SET_UNUSED"),
        "{out}"
    );
    assert!(!out.contains("Reaplicar"), "{out}");
    assert_eq!(codex_config(&env), config);
    assert!(env.pending().is_none());
    let file = std::fs::read_to_string(env.config.join("secrets.env")).unwrap();
    assert!(file.contains("AGSYNC_SET_UNUSED="));
}

#[test]
fn a_user_edited_by_hand_is_left_for_apply() {
    let env = setup();
    let file = env.codex_dir.join("config.toml");
    let edited = codex_config(&env).replace(OLD, "editado-a-mao");
    std::fs::write(&file, &edited).unwrap();
    let out = set(&env, &["AGSYNC_SET_DB", "--yes"], NEW);
    assert!(
        out.contains("com outras mudanças, ficam para `agsync apply`: codex: mcp echo"),
        "{out}"
    );
    assert!(out.contains("nada a reaplicar"), "{out}");
    assert!(!out.contains("atualizado"), "{out}");
    assert_eq!(codex_config(&env), edited);
}

const FUTURE: &str =
    r#"{"format":2,"commit":"c","checked_at":"t","kind":"invalid","line":3,"reason":"x"}"#;

#[test]
fn an_unreadable_pending_file_is_replaced_by_a_format_1_file_without_a_tty() {
    for text in [FUTURE, "{ corrupt"] {
        let env = setup();
        std::fs::write(env.data.join("pending.json"), text).unwrap();
        let out = set(&env, &["AGSYNC_SET_DB"], NEW);
        assert!(
            out.contains("não reaplicado; agsync: secret AGSYNC_SET_DB alterado"),
            "{out}"
        );
        let pending = env.pending().expect("a format 1 file was written");
        assert_eq!(pending["format"], 1, "{pending}");
        assert_eq!(pending["secrets"][0]["name"], "AGSYNC_SET_DB");
    }
}

#[test]
fn yes_with_an_unreadable_pending_file_still_reapplies_the_secret() {
    for text in [FUTURE, "{ corrupt"] {
        let env = setup();
        std::fs::write(env.data.join("pending.json"), text).unwrap();
        let out = set(&env, &["AGSYNC_SET_DB", "--yes"], NEW);
        assert!(out.contains("atualizado: codex: mcp echo\n"), "{out}");
        let config = codex_config(&env);
        assert!(config.contains(NEW) && !config.contains(OLD), "{config}");
    }
}

#[cfg(unix)]
#[test]
fn an_open_file_behind_a_link_is_to_be_closed_with_chmod() {
    use std::os::unix::fs::PermissionsExt;
    let env = setup();
    let folder = env.root.path().join("dot files");
    std::fs::create_dir(&folder).unwrap();
    let target = folder.join("secrets.env");
    let link = env.config.join("secrets.env");
    std::fs::rename(&link, &target).unwrap();
    std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o644)).unwrap();
    std::os::unix::fs::symlink(&target, &link).unwrap();
    let fix = format!(
        "rode `chmod 600 '{}'`",
        target.canonicalize().unwrap().display()
    );

    let out = set(&env, &["AGSYNC_SET_DB"], NEW);
    assert!(out.contains(&fix) && !out.contains("vfat"), "{out}");
    let (_, out) = env.agsync(&["doctor"]);
    assert!(
        out.contains(&fix) && !out.contains("secret set <NOME>"),
        "{out}"
    );

    // The command as it is written closes the file, and the warnings go.
    let command = fix.split('`').nth(1).unwrap();
    let ran = std::process::Command::new("sh")
        .args(["-c", command])
        .status();
    assert!(ran.unwrap().success());
    let out = set(&env, &["AGSYNC_SET_DB"], OLD);
    assert!(!out.contains("outros usuários"), "{out}");
    let (_, out) = env.agsync(&["doctor"]);
    assert!(!out.contains(&fix), "{out}");
}
