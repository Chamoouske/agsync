//! End to end for `agsync hook`: pending line, background check when the last one is
//! old, and how long the hook takes.

mod common;

use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use common::{Env, fake_bin, git, path_with};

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
    env.push("version: 1\nmcps:\n  echo:\n    command: node\n");
    let url = env.remote.to_string_lossy().to_string();
    env.ok(&["init", &url, "--profile", "work"]);
    env
}

fn wait_for(what: &str, done: impl Fn() -> bool) {
    let start = Instant::now();
    while !done() {
        assert!(start.elapsed() < Duration::from_secs(60), "timeout: {what}");
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn run_millis(env: &Env, arg: &str) -> f64 {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_agsync"));
    cmd.arg(arg).stdout(Stdio::null()).stderr(Stdio::null());
    env.isolate(&mut cmd);
    let start = Instant::now();
    assert!(cmd.status().unwrap().success());
    start.elapsed().as_secs_f64() * 1000.0
}

/// Median over 30 pairs of the extra time `agsync hook` takes over `agsync --version`,
/// in milliseconds. Each pair runs both back to back, so load on the machine hits both
/// sides of the difference alike.
fn median_extra_millis(env: &Env) -> (f64, f64) {
    let mut extra = Vec::new();
    let mut baseline = Vec::new();
    for _ in 0..30 {
        let version = run_millis(env, "--version");
        let hook = run_millis(env, "hook");
        extra.push(hook - version);
        baseline.push(version);
    }
    (median(extra), median(baseline))
}

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    values[values.len() / 2]
}

#[test]
fn hook_prints_pending_and_starts_an_overdue_check() {
    let env = setup();
    assert!(!env.data.join("last-check").exists());

    let out = env.ok(&["hook"]);
    assert!(out.is_empty(), "{out}");
    wait_for("background check", || env.pending().is_some());
    wait_for("check.log", || env.check_log().contains("notificado"));
    assert!(env.data.join("last-check").exists());
    assert_eq!(env.notifications().len(), 1);

    let out = env.ok(&["hook"]);
    let head = git(&env.remote, &["rev-parse", "HEAD"]);
    let line = format!(
        "agsync: 1 mudanca pendente ({}); rode `agsync apply`",
        &head[..7]
    );
    assert_eq!(out.trim(), line);
    let (ok, status) = env.agsync(&["status"]);
    assert!(ok, "{status}");
    assert!(status.contains(&line), "{status}");

    let log_before = env.check_log();
    let (extra, baseline) = median_extra_millis(&env);
    eprintln!(
        "hook: mediana de {extra:.1} ms acima de `agsync --version` ({baseline:.1} ms), 30 pares com pending.json"
    );
    assert!(
        extra < 30.0,
        "hook {extra} ms above `agsync --version` ({baseline} ms)"
    );
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(env.check_log(), log_before, "fresh check started again");

    env.ok(&["apply", "--yes"]);
    let out = env.ok(&["hook"]);
    assert!(out.is_empty(), "{out}");
}

#[test]
fn hook_without_machine_does_nothing() {
    let env = Env::new();
    let out = env.ok(&["hook"]);
    assert!(out.is_empty(), "{out}");
    assert!(!env.data.join("hook-started-check").exists());
}

#[test]
fn hook_with_a_corrupt_or_future_pending_file_prints_nothing_and_exits_zero() {
    let env = setup();
    env.ok(&["check"]);
    for text in [
        r#"{"format":2,"commit":"c","checked_at":"t","kind":"invalid","line":3,"reason":"x"}"#,
        "{ corrupt",
        "",
    ] {
        std::fs::write(env.data.join("pending.json"), text).unwrap();
        let (ok, out) = env.agsync(&["hook"]);
        assert!(ok, "{out}");
        assert!(out.is_empty(), "{text}: {out}");
        let (ok, status) = env.agsync(&["status"]);
        assert!(ok, "{status}");
        assert!(!status.contains("pendente"), "{status}");
    }
}
