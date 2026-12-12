//! Which stream each line of the CLI goes to: stdout or stderr, kept apart.

mod common;

use std::process::Command;
use std::time::{Duration, Instant};

use common::{Env, fake_bin, git, path_with};

struct Split {
    ok: bool,
    out: String,
    err: String,
}

fn split(env: &Env, args: &[&str]) -> Split {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_agsync"));
    cmd.args(args);
    env.isolate(&mut cmd);
    let out = cmd.output().unwrap();
    let split = Split {
        ok: out.status.success(),
        out: String::from_utf8_lossy(&out.stdout).to_string(),
        err: String::from_utf8_lossy(&out.stderr).to_string(),
    };
    eprintln!(
        "$ agsync {}\nstdout:\n{}\nstderr:\n{}",
        args.join(" "),
        split.out,
        split.err
    );
    split
}

fn machine_with_pending() -> (Env, String) {
    let mut env = Env::new();
    let bin = fake_bin(&env, &["codex"]);
    env.path = Some(path_with(&["git", "sh"], &[bin]));
    git(&env.remote, &["init", "-q", "-b", "main"]);
    env.push("version: 1\nmcps:\n  echo:\n    command: node\n");
    let url = env.remote.to_string_lossy().to_string();
    env.ok(&["init", &url, "--profile", "work"]);
    env.ok(&["hook"]);
    let start = Instant::now();
    while env.pending().is_none() {
        assert!(
            start.elapsed() < Duration::from_secs(60),
            "timeout: pending"
        );
        std::thread::sleep(Duration::from_millis(100));
    }
    let head = git(&env.remote, &["rev-parse", "HEAD"]);
    let line = format!(
        "agsync: 1 mudanca pendente ({}); rode `agsync apply`",
        &head[..7]
    );
    (env, line)
}

#[test]
fn hook_pending_line_goes_to_stdout_only() {
    let (env, line) = machine_with_pending();
    let r = split(&env, &["hook"]);
    assert!(r.ok);
    assert_eq!(r.out.trim(), line);
    assert!(r.err.is_empty(), "{}", r.err);
}

#[test]
fn warning_commands_put_the_pending_line_on_stderr() {
    let (env, line) = machine_with_pending();
    for args in [&["status"][..], &["schedule", "status"], &["doctor"]] {
        let r = split(&env, args);
        assert!(r.err.contains(&line), "{args:?}: {}", r.err);
        assert!(!r.out.contains(&line), "{args:?}: {}", r.out);
    }
}

#[test]
fn schedule_results_go_to_stdout() {
    let env = Env::new();
    let r = split(&env, &["schedule", "remove"]);
    assert!(r.ok);
    assert!(r.out.contains("nenhum agendamento encontrado"), "{}", r.out);
    assert!(r.err.is_empty(), "{}", r.err);

    let r = split(&env, &["schedule", "install"]);
    assert!(r.ok);
    assert!(r.out.contains("agendado:"), "{}", r.out);
    assert!(r.err.is_empty(), "{}", r.err);

    let r = split(&env, &["schedule", "status"]);
    assert!(r.out.contains("agendamento ok"), "{}", r.out);
    assert!(r.err.is_empty(), "{}", r.err);
}

#[test]
fn missing_schedule_status_goes_to_stdout() {
    let env = Env::new();
    let r = split(&env, &["schedule", "status"]);
    assert!(!r.ok);
    assert!(r.out.contains("agendamento ausente"), "{}", r.out);
    assert!(!r.err.contains("agendamento ausente"), "{}", r.err);
}

#[test]
fn uninstall_report_goes_to_stdout() {
    let env = Env::new();
    let r = split(&env, &["uninstall", "--yes"]);
    assert!(r.ok);
    assert!(r.out.contains("agsync uninstall vai:"), "{}", r.out);
    assert!(r.out.contains("mantidos:"), "{}", r.out);
    assert!(r.out.contains("o binario continua em"), "{}", r.out);
    assert!(r.err.is_empty(), "{}", r.err);
}
