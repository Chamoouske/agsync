//! End to end for `agsync check`: temp home, data and remote repo; a fake `codex` is
//! the only agent, and notifications go to a file.

mod common;

use std::fs::OpenOptions;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use common::{Env, fake_bin, git, path_with};

fn yaml(arg: &str) -> String {
    format!("version: 1\nmcps:\n  echo:\n    command: node\n    args: [\"{arg}\"]\n")
}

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
    env
}

#[test]
fn check_records_news_once_and_apply_clears_it() {
    let env = setup();
    let head = git(&env.remote, &["rev-parse", "HEAD"]);

    env.ok(&["check"]);
    let pending = env.pending().expect("pending.json after a new commit");
    assert_eq!(pending["format"], 1);
    assert_eq!(pending["commit"], head.as_str());
    assert_eq!(pending["kind"], "changes");
    assert_eq!(pending["agents"]["codex"]["added"][0], "mcp echo");
    assert_eq!(env.notifications().len(), 1);
    assert!(env.notifications()[0].contains("1 mudança pendente; rode `agsync apply`"));

    env.ok(&["check"]);
    assert_eq!(env.notifications().len(), 1, "same commit notified twice");
    assert!(
        env.check_log().contains("sem novidade"),
        "{}",
        env.check_log()
    );

    env.push(&yaml("v2.js"));
    env.ok(&["check"]);
    assert_eq!(env.notifications().len(), 2);
    let head = git(&env.remote, &["rev-parse", "HEAD"]);
    assert_eq!(env.pending().unwrap()["commit"], head.as_str());

    env.ok(&["apply", "--yes"]);
    assert!(env.pending().is_none(), "apply left pending.json");
    env.ok(&["check"]);
    assert!(env.pending().is_none());
    assert_eq!(env.notifications().len(), 2);

    env.push("version: 1\nmcps:\n  echo:\n    command: node\n    bogus: 1\n");
    env.ok(&["check"]);
    let bad = env.pending().expect("pending error for invalid yaml");
    assert_eq!(bad["kind"], "invalid");
    assert_eq!(bad["line"], 5);
    assert!(bad["reason"].as_str().unwrap().contains("bogus"), "{bad}");
    assert!(bad.get("agents").is_none());
    assert_eq!(env.notifications().len(), 3);
    assert!(env.notifications()[2].contains("agsync.yaml inválido no commit"));
    env.ok(&["check"]);
    assert_eq!(env.notifications().len(), 3);
}

#[test]
fn unreachable_remote_is_logged_and_exits_zero() {
    let env = setup();
    let gone = env.root.path().join("no-such-repo");
    let text = format!(
        "repo = '{}'\nref = 'main'\nprofiles = ['work']\n",
        gone.display()
    );
    std::fs::write(env.config.join("machine.toml"), text).unwrap();
    env.ok(&["check"]);
    assert!(
        env.check_log().contains("remoto inacessível"),
        "{}",
        env.check_log()
    );
    assert!(env.pending().is_none());
    assert!(env.notifications().is_empty());
    assert!(!env.data.join("last-check").exists());
}

#[test]
fn busy_lock_makes_check_quiet_and_apply_wait() {
    let env = setup();
    let lock = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(env.data.join("agsync.lock"))
        .unwrap();
    lock.try_lock().unwrap();

    let (ok, out) = env.agsync(&["check"]);
    assert!(ok, "{out}");
    assert!(out.is_empty(), "{out}");
    assert!(env.check_log().is_empty());
    assert!(env.pending().is_none());

    let mut cmd = Command::new(env!("CARGO_BIN_EXE_agsync"));
    cmd.args(["apply", "--yes"]);
    env.isolate(&mut cmd);
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = cmd.spawn().unwrap();
    let start = Instant::now();
    while start.elapsed() < Duration::from_millis(1500) {
        assert!(child.try_wait().unwrap().is_none(), "apply did not wait");
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(!env.data.join("state.json").exists());
    drop(lock);
    let out = child.wait_with_output().unwrap();
    let text = common::text(&out);
    assert!(out.status.success(), "{text}");
    assert!(text.contains("esperando ele terminar"), "{text}");
    assert!(env.data.join("state.json").exists());
}

#[test]
fn moving_source_branch_is_news_at_the_same_commit() {
    let env = setup();
    let src = env.root.path().join("src-repo");
    std::fs::create_dir_all(&src).unwrap();
    git(&src, &["init", "-q", "-b", "main"]);
    std::fs::write(src.join("server.js"), "one").unwrap();
    git(&src, &["add", "-A"]);
    git(&src, &["commit", "-q", "-m", "one"]);
    let url = src.to_string_lossy().replace('\\', "/");
    env.push(&format!(
        "version: 1\nmcps:\n  built:\n    source: {{git: \"{url}\", ref: main}}\n    command: node\n    args: [\"{{dir}}/server.js\"]\n"
    ));
    env.ok(&["apply", "--yes"]);
    env.ok(&["check"]);
    assert!(env.pending().is_none(), "{:?}", env.pending());
    assert!(env.notifications().is_empty());

    std::fs::write(src.join("server.js"), "two").unwrap();
    git(&src, &["commit", "-q", "-am", "two"]);
    let sha = git(&src, &["rev-parse", "HEAD"]);
    env.ok(&["check"]);
    let pending = env.pending().expect("source moved");
    assert_eq!(pending["agents"]["codex"]["changed"][0], "mcp built");
    assert_eq!(pending["builds"][0]["sha"], sha.as_str());
    assert_eq!(pending["sources"][0]["sha"], sha.as_str());
    assert_eq!(env.notifications().len(), 1);
    env.ok(&["check"]);
    assert_eq!(env.notifications().len(), 1);
}

#[test]
fn manual_install_with_the_same_name_is_reported_then_replaced_with_adopt() {
    let env = setup();
    let manual = "[mcp_servers.echo]\ncommand = \"node\"\nargs = [\"manual.js\"]\n\n[mcp_servers.other]\ncommand = \"node\"\nargs = [\"mine.js\"]\n";
    let config = env.codex_dir.join("config.toml");
    std::fs::write(&config, manual).unwrap();

    env.ok(&["check"]);
    let pending = env.pending().expect("manual match is news");
    assert_eq!(pending["agents"]["codex"]["conflicts"][0], "mcp echo");
    assert!(env.notifications()[0].contains("`agsync apply --adopt` substitui"));

    let diff = env.ok(&["diff"]);
    assert!(
        diff.contains("mcp echo: conflito com instalação manual"),
        "{diff}"
    );
    assert!(
        diff.contains("(`agsync apply --adopt` substitui):\n  codex: mcp echo"),
        "{diff}"
    );
    assert!(!diff.contains("mcp other"), "{diff}");

    let kept = env.ok(&["apply", "--yes"]);
    assert!(
        !kept.contains("INSTALAÇÕES MANUAIS que serão substituídas"),
        "{kept}"
    );
    assert!(
        std::fs::read_to_string(&config)
            .unwrap()
            .contains("manual.js")
    );
    assert!(!env.data.join("state.json").exists() || !env.state().contains("\"echo\""));

    let adopted = env.ok(&["apply", "--yes", "--adopt"]);
    assert!(
        adopted.contains("INSTALAÇÕES MANUAIS que serão substituídas pela definição do agsync.yaml:\n  codex: mcp echo"),
        "{adopted}"
    );
    let text = std::fs::read_to_string(&config).unwrap();
    assert!(
        text.contains("v1.js") && !text.contains("manual.js"),
        "{text}"
    );
    assert!(text.contains("mine.js"), "{text}");
    assert!(env.state().contains("\"echo\""));
    assert!(!env.state().contains("\"other\""));
    assert!(env.pending().is_none());
    assert!(env.ok(&["diff"]).contains("codex:\n  nada a mudar"));
}

const DB_YAML: &str = "version: 1\nmcps:\n  echo:\n    command: node\n    env: {DATABASES: \"${AGSYNC_E2E_DATABASES}\"}\n";

fn set_secret(env: &Env, value: &str) {
    let file = env.config.join("secrets.env");
    std::fs::write(file, format!("AGSYNC_E2E_DATABASES={value}\n")).unwrap();
}

fn secret_setup(first: &str) -> Env {
    let mut env = setup();
    env.push(DB_YAML);
    set_secret(&env, first);
    env.ok(&["apply", "--yes"]);
    env.ok(&["check"]);
    assert!(env.pending().is_none(), "{:?}", env.pending());
    env.forbidden = vec![first.to_string()];
    env
}

fn no_value_in_files(env: &Env, values: &[&str]) {
    let pending = env.pending().map(|p| p.to_string()).unwrap_or_default();
    for text in [
        env.state(),
        env.check_log(),
        pending,
        env.notifications().join("\n"),
    ] {
        for value in values {
            assert!(!text.contains(value), "{value} leaked:\n{text}");
        }
    }
}

#[test]
fn a_changed_secret_is_news_at_the_same_commit_and_named_without_its_value() {
    let mut env = secret_setup("senha-antiga-e2e");
    assert!(env.state().contains("\"AGSYNC_E2E_DATABASES\""));
    let before = env.notifications().len();

    set_secret(&env, "senha-nova-e2e");
    env.forbidden.push("senha-nova-e2e".into());
    env.ok(&["check"]);
    let pending = env.pending().expect("changed secret is news");
    assert_eq!(pending["secrets"][0]["name"], "AGSYNC_E2E_DATABASES");
    assert_eq!(pending["secrets"][0]["items"][0], "codex: mcp echo");
    let notes = env.notifications();
    assert_eq!(notes.len(), before + 1);
    assert!(
        notes[before].contains("secret AGSYNC_E2E_DATABASES alterado (codex: mcp echo)"),
        "{notes:?}"
    );
    let hook = env.ok(&["hook"]);
    assert!(
        hook.contains("secret AGSYNC_E2E_DATABASES alterado (codex: mcp echo)"),
        "{hook}"
    );
    env.ok(&["check"]);
    assert_eq!(env.notifications().len(), before + 1, "notified twice");
    no_value_in_files(&env, &["senha-antiga-e2e", "senha-nova-e2e"]);

    set_secret(&env, "senha-antiga-e2e");
    env.ok(&["check"]);
    assert!(env.pending().is_none(), "reverted secret left news behind");
    set_secret(&env, "senha-nova-e2e");
    env.ok(&["check"]);
    assert_eq!(
        env.pending().unwrap()["secrets"][0]["name"],
        "AGSYNC_E2E_DATABASES"
    );

    env.ok(&["apply", "--yes"]);
    let config = std::fs::read_to_string(env.codex_dir.join("config.toml")).unwrap();
    assert!(config.contains("senha-nova-e2e"), "{config}");
    assert!(env.pending().is_none());
    env.ok(&["check"]);
    assert!(env.pending().is_none(), "{:?}", env.pending());
    no_value_in_files(&env, &["senha-antiga-e2e", "senha-nova-e2e"]);
}

#[test]
fn the_same_secret_or_one_removed_from_the_file_is_no_secret_news() {
    let env = secret_setup("mesma-senha-e2e");
    set_secret(&env, "mesma-senha-e2e");
    env.ok(&["check"]);
    assert!(env.pending().is_none(), "{:?}", env.pending());

    std::fs::write(env.config.join("secrets.env"), "").unwrap();
    env.ok(&["check"]);
    let secrets = env.pending().map(|p| p["secrets"].clone());
    assert!(
        secrets.as_ref().is_none_or(|s| s.is_null()),
        "removed secret is not a changed one: {secrets:?}"
    );
}

#[test]
fn a_lost_key_makes_every_item_with_a_secret_pending_and_apply_settles_it() {
    let env = secret_setup("senha-chave-e2e");
    std::fs::remove_file(env.config.join("secrets.key")).unwrap();
    env.ok(&["check"]);
    let pending = env.pending().expect("lost key is news");
    assert_eq!(pending["secrets"][0]["name"], "AGSYNC_E2E_DATABASES");
    env.ok(&["apply", "--yes"]);
    assert!(env.config.join("secrets.key").exists());
    env.ok(&["check"]);
    assert!(env.pending().is_none(), "{:?}", env.pending());
}

#[test]
fn an_old_state_without_prints_is_no_news_until_the_next_apply() {
    let env = secret_setup("senha-velha-e2e");
    let state = env.data.join("state.json");
    let mut json: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&state).unwrap()).unwrap();
    let echo = json["agents"]["codex"]["mcps"]["echo"]
        .as_object_mut()
        .unwrap();
    echo.remove("secrets");
    echo.remove("written");
    std::fs::write(&state, json.to_string()).unwrap();

    set_secret(&env, "senha-nova-velha-e2e");
    env.ok(&["check"]);
    let secrets = env.pending().map(|p| p["secrets"].clone());
    assert!(secrets.as_ref().is_none_or(|s| s.is_null()), "{secrets:?}");
}

#[test]
fn a_changed_secret_is_shown_apart_from_drift_and_reapplied_without_conflict() {
    let mut env = secret_setup("senha-status-velha");
    set_secret(&env, "senha-status-nova");
    env.forbidden.push("senha-status-nova".into());
    for command in ["status", "diff"] {
        let out = env.ok(&[command]);
        assert!(
            out.contains("mcp echo: secret alterado, reaplicar"),
            "{out}"
        );
        assert!(!out.contains("desvio manual"), "{out}");
    }
    env.ok(&["apply", "--yes"]);
    let config = std::fs::read_to_string(env.codex_dir.join("config.toml")).unwrap();
    assert!(config.contains("senha-status-nova"), "{config}");
    assert!(env.ok(&["diff"]).contains("codex:\n  nada a mudar"));
    no_value_in_files(&env, &["senha-status-velha", "senha-status-nova"]);
}

#[test]
fn a_changed_secret_on_an_entry_edited_by_hand_stays_manual_drift() {
    let mut env = secret_setup("senha-manual-velha");
    let config = env.codex_dir.join("config.toml");
    let text = std::fs::read_to_string(&config).unwrap();
    std::fs::write(
        &config,
        text.replace("command = \"node\"", "command = \"nodejs\""),
    )
    .unwrap();
    set_secret(&env, "senha-manual-nova");
    env.forbidden.push("senha-manual-nova".into());
    let out = env.ok(&["status"]);
    assert!(out.contains("mcp echo: desvio manual"), "{out}");
    assert!(!out.contains("secret alterado, reaplicar"), "{out}");
}

#[test]
fn check_replaces_a_future_or_corrupt_pending_file_with_a_format_1_file() {
    for text in [
        r#"{"format":2,"commit":"c","checked_at":"t","kind":"invalid","line":3,"reason":"x"}"#,
        "{ corrupt",
        "",
    ] {
        let env = setup();
        let head = git(&env.remote, &["rev-parse", "HEAD"]);
        std::fs::write(env.data.join("pending.json"), text).unwrap();
        env.ok(&["check"]);
        let pending = env.pending().expect("check rewrote pending.json");
        assert_eq!(pending["format"], 1, "{text}");
        assert_eq!(pending["commit"], head.as_str());
        assert_eq!(pending["kind"], "changes");
        assert_eq!(env.notifications().len(), 1, "{text}");
    }
}

#[test]
fn a_check_at_the_same_commit_rewrites_an_unreadable_pending_file() {
    let env = setup();
    let head = git(&env.remote, &["rev-parse", "HEAD"]);
    env.ok(&["check"]);
    for text in [
        r#"{"format":2,"commit":"c","checked_at":"t","kind":"invalid","line":3,"reason":"x"}"#,
        "{ corrupt",
    ] {
        std::fs::write(env.data.join("pending.json"), text).unwrap();
        env.ok(&["check"]);
        let raw = std::fs::read_to_string(env.data.join("pending.json")).unwrap();
        let pending: serde_json::Value = serde_json::from_str(&raw).expect(&raw);
        assert_eq!(pending["format"], 1, "{text}");
        assert_eq!(pending["commit"], head.as_str());
        assert_eq!(pending["kind"], "changes");
    }
}
