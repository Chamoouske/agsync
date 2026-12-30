//! `agsync doctor` on an agent config that holds a secret and that other users can read.
#![cfg(unix)]

mod common;

use std::os::unix::fs::PermissionsExt;

use std::path::PathBuf;

use common::{Env, git};

const SECRET: &str = "s3cr3t-\"quoted\"-value";

/// Only a fake `agy` in PATH, besides the system folders: no real agent is detected.
fn antigravity_env() -> Env {
    let mut env = Env::new();
    let bin = env.root.path().join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let agy = bin.join("agy");
    std::fs::write(&agy, "#!/bin/sh\n").unwrap();
    std::fs::set_permissions(&agy, std::fs::Permissions::from_mode(0o755)).unwrap();
    env.path = Some(format!("{}:/usr/bin:/bin", bin.display()).into());
    env
}

fn antigravity_config(env: &Env) -> PathBuf {
    let file = env.home.join(".gemini/config/mcp_config.json");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    file
}

#[test]
fn doctor_warns_about_a_readable_config_with_a_secret() {
    let mut env = antigravity_env();
    std::fs::write(env.config.join("secrets.env"), format!("TOKEN={SECRET}\n")).unwrap();
    env.forbidden.push("s3cr3t".to_string());

    let file = antigravity_config(&env);
    let with_secret = serde_json::json!({"mcpServers": {"x": {"env": {"T": SECRET}}}});
    let without = r#"{"mcpServers": {}}"#.to_string();
    let chmod = format!("chmod 600 '{}'", file.display());
    let mode = |bits| std::fs::set_permissions(&file, std::fs::Permissions::from_mode(bits));

    for (text, bits, warns) in [
        (with_secret.to_string(), 0o644, true),
        (with_secret.to_string(), 0o640, true),
        (with_secret.to_string(), 0o600, false),
        (without, 0o644, false),
    ] {
        std::fs::write(&file, &text).unwrap();
        mode(bits).unwrap();
        let (_, out) = env.agsync(&["doctor"]);
        assert_eq!(out.contains(&chmod), warns, "mode {bits:o}:\n{out}");
        // Doctor only warns.
        let kept = std::fs::metadata(&file).unwrap().permissions().mode();
        assert_eq!(kept & 0o777, bits);
    }
}

/// A `${HOME}` in `agsync.yaml` is no secret, and the path it is part of must not be masked in
/// the command to paste.
#[test]
fn a_variable_that_is_part_of_the_path_is_no_secret() {
    let mut env = antigravity_env();
    env.vars.push(("E2E_EXPOSED".into(), SECRET.into()));
    env.forbidden.push("s3cr3t".to_string());
    git(&env.remote, &["init", "-q", "-b", "main"]);
    env.push(
        "version: 1\nprofiles: [work]\nmcps:\n  x:\n    command: node\n    args: [\"${HOME}/srv.js\"]\n    env: {T: \"${E2E_EXPOSED}\"}\n",
    );
    let remote = env.remote.to_string_lossy().to_string();
    env.ok(&["init", &remote, "--profile", "work"]);
    let file = antigravity_config(&env);
    let script = format!("{}/srv.js", env.home.display());

    for (secret, warns) in [("none", false), (SECRET, true)] {
        let entry = serde_json::json!({"args": [script], "env": {"T": secret}});
        let text = serde_json::json!({"mcpServers": {"x": entry}}).to_string();
        std::fs::write(&file, text).unwrap();
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
        let (_, out) = env.agsync(&["doctor"]);
        assert_eq!(out.contains("chmod 600"), warns, "{out}");
        let command = r#"chmod 600 "$HOME"/'.gemini/config/mcp_config.json'"#;
        assert_eq!(out.contains(command), warns, "{out}");
    }
}

const PARTIAL: &str = "checagem parcial de segredo";

fn readable(file: &std::path::Path, value: &str) {
    let text = serde_json::json!({"mcpServers": {"x": {"args": [value]}}}).to_string();
    std::fs::write(file, text).unwrap();
    std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o644)).unwrap();
}

/// `init` over a manifest that asks the environment for `E2E_EXPOSED`.
fn init(env: &mut Env, value: &str) {
    env.vars.push(("E2E_EXPOSED".into(), value.into()));
    git(&env.remote, &["init", "-q", "-b", "main"]);
    env.push(
        "version: 1\nprofiles: [work]\nmcps:\n  x:\n    command: node\n    env: {T: \"${E2E_EXPOSED}\"}\n",
    );
    let remote = env.remote.to_string_lossy().to_string();
    env.ok(&["init", &remote, "--profile", "work"]);
}

#[test]
fn a_check_without_the_manifest_says_it_is_partial() {
    let mut env = antigravity_env();
    init(&mut env, SECRET);
    env.forbidden.push("s3cr3t".to_string());
    let (_, out) = env.agsync(&["doctor"]);
    assert!(!out.contains(PARTIAL), "{out}");

    env.push("not: [valid");
    let (_, out) = env.agsync(&["doctor"]);
    assert!(out.contains(PARTIAL), "{out}");
}

#[test]
fn an_unreadable_secrets_file_does_not_skip_the_check() {
    let mut env = antigravity_env();
    init(&mut env, SECRET);
    env.forbidden.push("s3cr3t".to_string());
    readable(&antigravity_config(&env), SECRET);
    let secrets = env.config.join("secrets.env");
    let _ = std::fs::remove_file(&secrets);
    std::fs::create_dir(&secrets).unwrap();

    let (ok, out) = env.agsync(&["doctor"]);
    assert!(!ok, "{out}");
    assert!(out.contains(PARTIAL), "{out}");
    assert!(out.contains("chmod 600"), "{out}");
}

#[test]
fn a_variable_that_holds_a_path_of_the_machine_is_no_secret() {
    let mut env = antigravity_env();
    let folder = env.root.path().join("projetos");
    std::fs::create_dir_all(&folder).unwrap();
    let folder = folder.display().to_string();
    init(&mut env, &folder);
    readable(&antigravity_config(&env), &folder);
    let (_, out) = env.agsync(&["doctor"]);
    assert!(!out.contains("chmod 600"), "{out}");
}

#[test]
fn doctor_ends_with_a_fifo_where_the_config_should_be() {
    let env = antigravity_env();
    let file = antigravity_config(&env);
    let made = std::process::Command::new("mkfifo").arg(&file).status();
    assert!(made.unwrap().success());
    // Unblocks a doctor that reads the FIFO, so the test fails instead of hanging.
    let fifo = file.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(60));
        let _ = std::fs::OpenOptions::new().write(true).open(fifo);
    });
    let start = std::time::Instant::now();
    let (_, out) = env.agsync(&["doctor"]);
    assert!(start.elapsed().as_secs() < 60, "{out}");
    assert!(out.contains("não é um arquivo comum"), "{out}");
}
