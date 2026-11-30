//! A secret is in no output: the terminal (`status`, an error), the JSON of the views the app
//! draws and `check.log`. One test per binary: it sets the process environment of the temp setup,
//! as `report_json` does.
//!
//! The config repo is a local one that git reaches through `url.<path>.insteadOf`, so
//! `machine.toml` can name it by a URL with a token in it, as a user would.

mod common;

use std::process::Command;

use common::{Env, fake_bin, git, path_with};

const TOKEN: &str = "ghp_redacao0001";
const OTHER_TOKEN: &str = "ghp_redacao0002";
const FILE_SECRET: &str = "valor-do-arquivo-redacao-3";
const YAML: &str =
    "version: 1\nprofiles: [work]\nmcps:\n  plain:\n    command: node\n    args: [\"v1.js\"]\n";

/// Copies the isolated environment agsync runs get into this process.
fn enter(env: &Env) {
    let mut cmd = Command::new("agsync");
    env.isolate(&mut cmd);
    for (key, value) in cmd.get_envs() {
        unsafe {
            match value {
                Some(value) => std::env::set_var(key, value),
                None => std::env::remove_var(key),
            }
        }
    }
}

fn machine(env: &Env, repo: &str) {
    let text = format!("repo = '{repo}'\nref = 'main'\nprofiles = ['work']\n");
    std::fs::write(env.config.join("machine.toml"), text).unwrap();
}

#[test]
fn no_output_carries_a_token_or_a_secret() {
    let mut env = Env::new();
    let bin = fake_bin(&env, &["codex"]);
    env.path = Some(path_with(&["git", "sh"], &[bin]));
    env.vars.push((
        "FAKE_AGENT_LOG".into(),
        env.root
            .path()
            .join("fake.log")
            .to_string_lossy()
            .to_string(),
    ));
    git(&env.remote, &["init", "-q", "-b", "main"]);
    env.push(YAML);
    let local = env.remote.to_string_lossy().to_string();
    env.ok(&["init", &local, "--profile", "work"]);

    // The URL of the config repo carries a token; git reaches the local repo for it.
    let url = format!("https://dono:{TOKEN}@h.test/config.git");
    env.vars.extend([
        ("GIT_CONFIG_COUNT".to_string(), "1".to_string()),
        (
            "GIT_CONFIG_KEY_0".to_string(),
            format!("url.{}.insteadOf", local.replace('\\', "/")),
        ),
        ("GIT_CONFIG_VALUE_0".to_string(), url.clone()),
    ]);
    env.forbidden = vec![TOKEN.into(), OTHER_TOKEN.into(), FILE_SECRET.into()];
    machine(&env, &url);

    // Terminal: `status` shows the repo without the token (`forbidden` fails the run otherwise).
    let status = env.ok(&["status"]);
    assert!(
        status.contains("repo: https://***@h.test/config.git (main)"),
        "{status}"
    );

    // check.log, a value of secrets.env quoted by git: the repo path holds it.
    std::fs::write(
        env.config.join("secrets.env"),
        format!("AGSYNC_REDACAO={FILE_SECRET}\n"),
    )
    .unwrap();
    let gone = env.root.path().join(format!("sem-{FILE_SECRET}"));
    machine(&env, &gone.to_string_lossy());
    env.ok(&["check"]);
    let log = env.check_log();
    assert!(log.contains("remoto inacessivel"), "{log}");
    assert!(log.contains("***"), "o valor do arquivo virou ***: {log}");
    assert!(!log.contains(FILE_SECRET), "{log}");

    // check.log and terminal, the remote at a URL with a token that git cannot reach.
    machine(
        &env,
        &format!("https://dono:{OTHER_TOKEN}@127.0.0.1:9/x.git"),
    );
    env.ok(&["check"]);
    let log = env.check_log();
    assert!(log.contains("remoto inacessivel"), "{log}");
    assert!(!log.contains(OTHER_TOKEN), "{log}");
    let (ok, text) = env.agsync(&["status"]);
    assert!(!ok, "{text}");
    assert!(
        text.starts_with("erro:") || text.contains("erro:"),
        "{text}"
    );

    // JSON of the views: the status and the diff the app asks for. Last: `enter` moves the
    // temp dir of this process, which `isolate` checks.
    machine(&env, &url);
    enter(&env);
    let json = serde_json::to_string(&agsync_core::report::status_view().unwrap()).unwrap();
    assert!(json.contains("https://***@h.test/config.git"), "{json}");
    assert!(!json.contains(TOKEN), "{json}");
    let json = serde_json::to_string(&agsync_core::report::diff_view().unwrap()).unwrap();
    assert!(!json.contains(TOKEN), "{json}");
}
