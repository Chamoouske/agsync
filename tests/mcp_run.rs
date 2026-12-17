//! `agsync mcp-run`: the MCP child gets only the variables its entry declares, resolved from the
//! process environment and `secrets.env`, talks over the inherited stdio, and its exit code is
//! the wrapper's. A missing variable or an unknown MCP stops before the child starts, without
//! printing a value.

mod common;

use std::io::Write;
use std::process::{Command, Stdio};

use common::{Env, fake_bin, git, path_with, text};

const IN_FILE: &str = "valor-do-arquivo-mcprun-4410";
const FROM_ENV: &str = "valor-do-ambiente-mcprun-8820";
const NOT_DECLARED: &str = "valor-nao-declarado-mcprun-3307";

const YAML: &str = r#"version: 1
profiles: [work]
mcps:
  srv:
    command: node
    env: {TOKEN: "${MCPRUN_IN_FILE}", HOST: "${MCPRUN_FROM_ENV}"}
  lacking:
    command: node
    env: {TOKEN: "${MCPRUN_NOWHERE}"}
"#;

fn applied_env() -> Env {
    let mut env = Env::new();
    let bin = fake_bin(&env, &["codex"]);
    env.path = Some(path_with(&["git", "sh", "cmd", "findstr", "cat"], &[bin]));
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
    let remote = env.remote.to_string_lossy().to_string();
    env.ok(&["init", &remote, "--profile", "work"]);
    env.ok(&["apply", "--yes"]);
    let file = format!(
        "MCPRUN_IN_FILE={IN_FILE}\nMCPRUN_FROM_ENV=perde-para-o-ambiente\nMCPRUN_OTHER={NOT_DECLARED}\n"
    );
    std::fs::write(env.config.join("secrets.env"), file).unwrap();
    env.vars.push(("MCPRUN_FROM_ENV".into(), FROM_ENV.into()));
    env
}

/// Runs `agsync mcp-run <args>` with `input` on its stdin; exit code and stdout+stderr.
fn mcp_run(env: &Env, args: &[&str], input: &str) -> (Option<i32>, String) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_agsync"));
    cmd.arg("mcp-run").args(args);
    env.isolate(&mut cmd);
    cmd.stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    let text = text(&out);
    eprintln!("$ agsync mcp-run {}\n{text}", args.join(" "));
    (out.status.code(), text)
}

#[cfg(windows)]
fn print_env_and_exit() -> Vec<&'static str> {
    vec![
        "cmd",
        "/D",
        "/C",
        "echo T=%TOKEN% H=%HOST% O=%MCPRUN_OTHER%& exit 7",
    ]
}

#[cfg(not(windows))]
fn print_env_and_exit() -> Vec<&'static str> {
    vec!["sh", "-c", "echo T=$TOKEN H=$HOST O=$MCPRUN_OTHER; exit 7"]
}

#[cfg(windows)]
fn echo_stdin() -> Vec<&'static str> {
    vec!["findstr", "^"]
}

#[cfg(not(windows))]
fn echo_stdin() -> Vec<&'static str> {
    vec!["cat"]
}

fn with_command<'a>(head: &[&'a str], command: &[&'a str]) -> Vec<&'a str> {
    let mut args = head.to_vec();
    args.push("--");
    args.extend_from_slice(command);
    args
}

#[test]
fn mcp_run_injects_declared_secrets_passes_stdio_and_keeps_exit_code() {
    let env = applied_env();

    let (code, out) = mcp_run(&env, &with_command(&["srv"], &print_env_and_exit()), "");
    assert_eq!(code, Some(7), "{out}");
    assert!(out.contains(&format!("T={IN_FILE}")), "{out}");
    assert!(out.contains(&format!("H={FROM_ENV}")), "{out}");
    assert!(!out.contains(NOT_DECLARED), "{out}");
    assert!(!out.contains("pendente"), "{out}");

    let (code, out) = mcp_run(
        &env,
        &with_command(&["srv"], &echo_stdin()),
        "ping-mcp-line\n",
    );
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("ping-mcp-line"), "{out}");

    let (code, out) = mcp_run(&env, &with_command(&["lacking"], &print_env_and_exit()), "");
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("MCPRUN_NOWHERE"), "{out}");
    assert!(!out.contains("T="), "child started: {out}");

    let (code, out) = mcp_run(&env, &with_command(&["nope"], &print_env_and_exit()), "");
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("nope"), "{out}");
    assert!(!out.contains("T="), "child started: {out}");
}
