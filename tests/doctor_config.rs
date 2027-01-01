//! `agsync doctor` on an agent config it cannot use: a warning that names the file, and the
//! other files of the agent stay checked. Fake CLIs in a temp HOME.

mod common;

use std::path::Path;

use common::{Env, fake_bin, path_with};

const SECRET: &str = "s3cr3t-do-config-malformado";

fn env() -> Env {
    let mut env = Env::new();
    let bin = fake_bin(&env, &["claude", "opencode"]);
    env.path = Some(path_with(&["git", "sh"], &[bin]));
    env.forbidden = vec![SECRET.into()];
    env
}

fn doctor(env: &Env) -> (bool, String) {
    env.agsync(&["doctor"])
}

/// A wrapped entry that calls an `agsync` that is not there, in each agent's format.
fn broken_wrappers(env: &Env) {
    let gone = env.root.path().join("gone").join("agsync");
    let claude = serde_json::json!({"mcpServers": {"tool": {
        "type": "stdio", "command": gone, "args": ["mcp-run", "tool"]
    }}});
    std::fs::write(env.claude_dir.join(".claude.json"), claude.to_string()).unwrap();
    let opencode = serde_json::json!({"mcp": {"tool": {
        "type": "local", "command": [gone, "mcp-run", "tool"]
    }}});
    std::fs::write(
        env.opencode_dir.join("opencode.jsonc"),
        opencode.to_string(),
    )
    .unwrap();
}

fn assert_warns(out: &str, file: &Path, why: &str) {
    let path = file.display().to_string();
    let warned = out
        .lines()
        .any(|l| l.starts_with("AVISO") && l.contains(&path) && l.contains(why));
    assert!(warned, "sem aviso de {path} ({why}):\n{out}");
}

fn assert_both_wrappers_are_problems(ok: bool, out: &str) {
    assert!(!ok, "{out}");
    for agent in ["claude", "opencode"] {
        let problem = format!("{agent}: mcp tool");
        let found = out
            .lines()
            .any(|l| l.starts_with("PROBLEMA") && l.contains(&problem));
        assert!(found, "{agent}:\n{out}");
    }
}

#[test]
fn a_folder_among_the_configs_hides_no_broken_wrapper() {
    let env = env();
    broken_wrappers(&env);
    let settings = env.claude_dir.join("settings.json");
    let json = env.opencode_dir.join("opencode.json");
    std::fs::create_dir(&settings).unwrap();
    std::fs::create_dir(&json).unwrap();

    let (ok, out) = doctor(&env);
    assert_both_wrappers_are_problems(ok, &out);
    assert_warns(&out, &settings, "não é um arquivo comum");
    assert_warns(&out, &json, "não é um arquivo comum");
}

#[test]
fn a_malformed_config_is_named_without_quoting_it() {
    let env = env();
    broken_wrappers(&env);
    let settings = env.claude_dir.join("settings.json");
    let json = env.opencode_dir.join("opencode.json");
    for file in [&settings, &json] {
        std::fs::write(file, format!("{{\"env\": \"{SECRET}\" oops")).unwrap();
    }

    let (ok, out) = doctor(&env);
    assert_both_wrappers_are_problems(ok, &out);
    assert_warns(&out, &settings, "inválido");
    assert_warns(&out, &json, "inválido");

    // The file that holds the MCPs of Claude, malformed too.
    let config = env.claude_dir.join(".claude.json");
    std::fs::write(&config, format!("{{\"env\": \"{SECRET}\" oops")).unwrap();
    let (_, out) = doctor(&env);
    assert_warns(&out, &config, "inválido");
}

#[cfg(unix)]
#[test]
fn a_device_or_fifo_among_the_configs_hides_no_broken_wrapper() {
    let env = env();
    broken_wrappers(&env);
    let settings = env.claude_dir.join("settings.json");
    let json = env.opencode_dir.join("opencode.json");
    std::os::unix::fs::symlink("/dev/null", &json).unwrap();
    let made = std::process::Command::new("mkfifo").arg(&settings).status();
    assert!(made.unwrap().success());
    // Unblocks a doctor that reads the FIFO, so the test fails instead of hanging.
    let fifo = settings.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(60));
        let _ = std::fs::OpenOptions::new().write(true).open(fifo);
    });

    let (ok, out) = doctor(&env);
    assert_both_wrappers_are_problems(ok, &out);
    assert_warns(&out, &settings, "não é um arquivo comum");
    assert_warns(&out, &json, "não é um arquivo comum");
}

#[test]
fn every_agent_names_its_malformed_config() {
    let mut env = Env::new();
    let bin = fake_bin(&env, &["codex", "hermes", "agy"]);
    env.path = Some(path_with(&["git", "sh"], &[bin]));
    env.forbidden = vec![SECRET.into()];
    let gemini = env.home.join(".gemini").join("config");
    std::fs::create_dir_all(&gemini).unwrap();
    let files = [
        env.codex_dir.join("config.toml"),
        env.hermes_dir.join("config.yaml"),
        gemini.join("mcp_config.json"),
    ];
    for file in &files {
        std::fs::write(file, format!("{{\"env\": \"{SECRET}\" [oops")).unwrap();
    }

    let (_, out) = doctor(&env);
    for file in &files {
        assert_warns(&out, file, "inválido");
    }
}

#[test]
fn a_blank_claude_settings_is_no_problem() {
    let env = env();
    let settings = env.claude_dir.join("settings.json");
    let named = |out: &str| out.contains(&settings.display().to_string());
    for blank in ["", " \r\n\t\n"] {
        std::fs::write(&settings, blank).unwrap();
        let (_, out) = doctor(&env);
        assert!(!named(&out), "{blank:?}:\n{out}");
    }
    std::fs::write(&settings, "{").unwrap();
    let (_, out) = doctor(&env);
    assert_warns(&out, &settings, "inválido");
}
