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
  wrapped:
    command: node
    env: {URL: "https://${MCPRUN_FROM_ENV}/v1?k=${MCPRUN_IN_FILE}&z"}
  partial:
    command: node
    env: {TOKEN: "${MCPRUN_IN_FILE}", GONE: "${MCPRUN_NOWHERE}"}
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

/// Puts a program called `shim` that prints its arguments and exits 3 first in `PATH`.
fn with_shim(env: &mut Env) {
    let dir = env.root.path().join("shimbin");
    std::fs::create_dir_all(&dir).unwrap();
    #[cfg(windows)]
    std::fs::write(
        dir.join("shim.cmd"),
        "@echo off\r\necho ARGS=%*\r\nexit /b 3\r\n",
    )
    .unwrap();
    #[cfg(not(windows))]
    {
        use std::os::unix::fs::PermissionsExt;
        let file = dir.join("shim");
        std::fs::write(&file, "#!/bin/sh\necho \"ARGS=$*\"\nexit 3\n").unwrap();
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let mut dirs = vec![dir];
    dirs.extend(std::env::split_paths(env.path.as_ref().unwrap()));
    env.path = Some(std::env::join_paths(dirs).unwrap());
}

#[test]
fn mcp_run_without_a_command_is_a_usage_error() {
    let env = applied_env();

    let (code, out) = mcp_run(&env, &["srv"], "");
    assert_eq!(code, Some(2), "{out}");
    assert!(out.contains("--"), "{out}");

    let (code, out) = mcp_run(&env, &["srv", "--"], "");
    assert_eq!(code, Some(2), "{out}");
}

#[test]
fn mcp_run_finds_a_bare_program_in_path_and_passes_args_unchanged() {
    let mut env = applied_env();
    with_shim(&mut env);

    let (code, out) = mcp_run(
        &env,
        &["srv", "--", "shim", "-x", "--flag", "-", "--", "plain"],
        "",
    );
    assert_eq!(code, Some(3), "{out}");
    assert!(out.contains("ARGS=-x --flag - -- plain"), "{out}");
}

#[test]
fn mcp_run_with_an_unknown_program_fails_with_a_clear_message() {
    let env = applied_env();

    let (code, out) = mcp_run(&env, &["srv", "--", "agsync-no-such-program-4410"], "");
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("agsync-no-such-program-4410"), "{out}");
    assert!(!out.contains(IN_FILE), "{out}");
    assert!(!out.contains(FROM_ENV), "{out}");
}

#[test]
fn mcp_run_keeps_the_text_around_a_variable() {
    let env = applied_env();
    #[cfg(windows)]
    let command = vec!["cmd", "/D", "/C", "echo URL=%URL:&=+%"];
    #[cfg(not(windows))]
    let command = vec!["sh", "-c", "echo URL=$URL"];

    let (code, out) = mcp_run(&env, &with_command(&["wrapped"], &command), "");
    assert_eq!(code, Some(0), "{out}");
    let expected = format!("https://{FROM_ENV}/v1?k={IN_FILE}");
    assert!(out.contains(&format!("URL={expected}")), "{out}");
}

#[test]
fn mcp_run_error_for_a_missing_variable_leaks_no_other_value() {
    let env = applied_env();

    let (code, out) = mcp_run(&env, &with_command(&["partial"], &print_env_and_exit()), "");
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("MCPRUN_NOWHERE"), "{out}");
    assert!(!out.contains(IN_FILE), "{out}");
    assert!(!out.contains(FROM_ENV), "{out}");
    assert!(!out.contains(NOT_DECLARED), "{out}");
    assert!(!out.contains("T="), "child started: {out}");
}

#[cfg(windows)]
#[test]
fn mcp_run_killed_takes_the_child_down_with_it() {
    use std::time::{Duration, Instant};

    let env = applied_env();
    let marks = env.root.path().join("marks");
    std::fs::create_dir_all(&marks).unwrap();
    let script = env.root.path().join("slow.cmd");
    std::fs::write(
        &script,
        "@echo off\r\necho x> \"%~1\\started\"\r\nping -n 6 127.0.0.1 >nul\r\necho x> \"%~1\\done\"\r\n",
    )
    .unwrap();
    let script = script.to_string_lossy().to_string();
    let marks_arg = marks.to_string_lossy().to_string();

    let mut cmd = Command::new(env!("CARGO_BIN_EXE_agsync"));
    cmd.args(["mcp-run", "srv", "--", &script, &marks_arg]);
    env.isolate(&mut cmd);
    cmd.stdout(Stdio::null()).stderr(Stdio::null());
    let mut wrapper = cmd.spawn().unwrap();

    let limit = Instant::now() + Duration::from_secs(15);
    while !marks.join("started").exists() {
        assert!(Instant::now() < limit, "child never started");
        std::thread::sleep(Duration::from_millis(100));
    }
    wrapper.kill().unwrap();
    wrapper.wait().unwrap();

    std::thread::sleep(Duration::from_secs(8));
    assert!(!marks.join("done").exists(), "child outlived the wrapper");
}
