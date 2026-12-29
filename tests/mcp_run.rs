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

/// Adds to `yaml` a new MCP with a secret and one whose build always fails, so the apply
/// is partial. `{src}` is the repo of the failing one.
fn with_broken(env: &Env, yaml: &str) -> String {
    let src = env.root.path().join("srcrepo");
    if !src.exists() {
        std::fs::create_dir_all(&src).unwrap();
        git(&src, &["init", "-q", "-b", "main"]);
        std::fs::write(src.join("a.txt"), "x").unwrap();
        git(&src, &["add", "."]);
        git(&src, &["commit", "-q", "-m", "x"]);
    }
    let url = src.to_string_lossy().replace('\\', "/");
    format!(
        "{yaml}  novo:\n    command: node\n    env: {{TOKEN: \"${{MCPRUN_IN_FILE}}\"}}\n  quebrado:\n    command: node\n    source: {{git: '{url}', ref: main, build: ['exit 3']}}\n"
    )
}

fn token_of(env: &Env, name: &str) -> (Option<i32>, String) {
    mcp_run(env, &with_command(&[name], &print_env_and_exit()), "")
}

fn changed_env() -> String {
    YAML.replace(
        "env: {TOKEN: \"${MCPRUN_IN_FILE}\", HOST: \"${MCPRUN_FROM_ENV}\"}",
        "env: {TOKEN: \"novo-valor-literal\", HOST: \"${MCPRUN_FROM_ENV}\"}",
    )
}

#[test]
fn after_a_partial_apply_the_written_mcps_start_with_what_was_applied() {
    let env = applied_env();
    env.push(&with_broken(&env, &changed_env()));
    let (ok, out) = env.agsync(&["apply", "--yes"]);
    assert!(!ok, "the build must fail: {out}");

    let (code, out) = token_of(&env, "novo");
    assert_eq!(code, Some(7), "{out}");
    assert!(out.contains(&format!("T={IN_FILE}")), "{out}");
    let (code, out) = token_of(&env, "srv");
    assert_eq!(code, Some(7), "{out}");
    assert!(out.contains("T=novo-valor-literal"), "{out}");
    let (code, out) = token_of(&env, "quebrado");
    assert_eq!(code, Some(1), "{out}");

    // The secret rewrite works at the clean commit and must not send the others back.
    let (ok, out) = env.agsync_with_input(
        &["secret", "set", "MCPRUN_IN_FILE", "--yes"],
        Some("outro-valor-5521\n"),
    );
    assert!(ok, "{out}");
    let (code, out) = token_of(&env, "novo");
    assert_eq!(code, Some(7), "{out}");

    let (ok, out) = env.agsync(&["rollback", "--yes"]);
    assert!(ok, "{out}");
    let (code, out) = token_of(&env, "srv");
    assert_eq!(code, Some(7), "{out}");
    assert!(!out.contains("novo-valor-literal"), "{out}");
}

#[test]
fn a_clean_apply_after_a_partial_one_is_what_counts() {
    let env = applied_env();
    env.push(&with_broken(&env, &changed_env()));
    env.agsync(&["apply", "--yes"]);
    env.push(YAML);
    env.ok(&["apply", "--yes"]);

    let (code, out) = token_of(&env, "srv");
    assert_eq!(code, Some(7), "{out}");
    assert!(!out.contains("novo-valor-literal"), "{out}");
    let (code, out) = token_of(&env, "novo");
    assert_eq!(code, Some(1), "{out}");
}

#[test]
fn a_first_apply_that_is_partial_still_starts_the_written_mcps() {
    let env = applied_env();
    std::fs::remove_file(env.data.join("state.json")).unwrap();
    env.push(&with_broken(&env, YAML));
    env.agsync(&["apply", "--yes", "--adopt"]);
    let state = env.state();
    assert!(state.contains("\"commit\": null"), "{state}");

    let (code, out) = token_of(&env, "novo");
    assert_eq!(code, Some(7), "{out}");
}

#[test]
fn after_a_partial_apply_each_imported_mcp_runs_from_the_import_it_was_written_from() {
    let env = applied_env();
    let team = env.root.path().join("team");
    std::fs::create_dir_all(&team).unwrap();
    git(&team, &["init", "-q", "-b", "main"]);
    let publish = |dir: &std::path::Path, text: &str| {
        std::fs::write(dir.join("agsync.yaml"), text).unwrap();
        git(dir, &["add", "."]);
        git(dir, &["commit", "-q", "-m", "x"]);
    };
    let slashed = |dir: &std::path::Path| dir.to_string_lossy().replace('\\', "/");
    let entry = |name: &str, mode: &str| {
        format!(
            "  {name}:\n    command: node\n    env: {{TOKEN: \"${{MCPRUN_IN_FILE}}\", HOST: \"{mode}\"}}\n"
        )
    };
    let v1 = [entry("team-ok", "v1"), entry("team-bad", "v1")].concat();
    publish(&team, &format!("version: 1\nmcps:\n{v1}"));
    let main = format!(
        "version: 1\nimports:\n  mcps:\n    - git: '{}'\n      ref: main\n      secrets: [MCPRUN_IN_FILE]\n{}",
        slashed(&team),
        YAML.replace("version: 1\n", "")
    );
    env.push(&main);
    env.ok(&["apply", "--yes"]);

    // v2 changes both, but team-bad stops being one agsync wrote, so the existing entry is a
    // conflict and is not rewritten; the build of a main MCP fails, so the apply is partial.
    let mut state: serde_json::Value = serde_json::from_str(&env.state()).unwrap();
    let mcps = state["agents"]["codex"]["mcps"].as_object_mut().unwrap();
    assert!(mcps.remove("team-bad").is_some());
    std::fs::write(env.data.join("state.json"), state.to_string()).unwrap();
    let v2 = [entry("team-ok", "v2"), entry("team-bad", "v2")].concat();
    publish(&team, &format!("version: 1\nmcps:\n{v2}"));
    env.push(&with_broken(&env, &main));
    let (ok, out) = env.agsync(&["apply", "--yes"]);
    assert!(!ok, "the build must fail: {out}");

    let (_, out) = token_of(&env, "team-ok");
    assert!(out.contains("H=v2"), "{out}");
    let (_, out) = token_of(&env, "team-bad");
    assert!(out.contains("H=v1"), "{out}");

    let (ok, out) = env.agsync_with_input(
        &["secret", "set", "MCPRUN_IN_FILE", "--yes"],
        Some("outro-valor-5521\n"),
    );
    assert!(ok, "{out}");
    let (_, out) = token_of(&env, "team-ok");
    assert!(out.contains("H=v2"), "{out}");
    let (_, out) = token_of(&env, "team-bad");
    assert!(out.contains("H=v1"), "{out}");
}

/// Marks every cached snapshot as unused for 31 days.
fn age_snapshots(env: &Env) {
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(31 * 86400);
    for entry in std::fs::read_dir(env.data.join("snapshots")).unwrap() {
        let used = entry.unwrap().path().join("used");
        let file = std::fs::File::options().write(true).open(used).unwrap();
        file.set_modified(old).unwrap();
    }
}

fn snapshots(env: &Env) -> usize {
    common::count(&env.data.join("snapshots"))
}

/// A new commit in the config repo, seen by `check`, which caches it.
fn check_new_commit(env: &Env, yaml: &str) {
    env.push(yaml);
    env.ok(&["check"]);
}

#[test]
fn a_month_old_cache_keeps_what_is_applied_and_drops_the_rest() {
    let env = applied_env();
    env.push(&format!("{YAML}# b\n"));
    env.ok(&["apply", "--yes"]);
    check_new_commit(&env, &format!("{YAML}# seen, never applied\n"));
    age_snapshots(&env);
    let before = snapshots(&env);
    check_new_commit(&env, &format!("{YAML}# newer\n"));
    // One entry in, the unused one out: the applied and the previous commit stay.
    assert_eq!(snapshots(&env), before);

    let (code, out) = token_of(&env, "srv");
    assert_eq!(code, Some(7), "{out}");

    let away = env.root.path().join("remote-away");
    std::fs::rename(&env.remote, away).unwrap();
    let (ok, out) = env.agsync(&["rollback", "--yes"]);
    assert!(ok, "rollback without the remote: {out}");
}

#[test]
fn a_month_old_cache_keeps_the_commit_of_a_partial_apply() {
    let env = applied_env();
    env.push(&with_broken(&env, YAML));
    env.agsync(&["apply", "--yes"]);
    age_snapshots(&env);
    check_new_commit(&env, &format!("{YAML}# newer\n"));

    let (code, out) = token_of(&env, "novo");
    assert_eq!(code, Some(7), "{out}");
}
