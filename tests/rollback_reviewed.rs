//! `agsync_core::rollback` for the plan a front end reviewed, run in this process against a
//! fake `codex`: the plan view, the refusals that write nothing, the apply, and the JSON shape.
//! Alone in its binary, since it points this process's environment at the temp dirs; the tests
//! take turns on `LOCK` for the same reason.

mod common;

use std::sync::Mutex;

use agsync_core::rollback::{self, Reviewed};
use common::{Env, Untouched, fake_bin, git, path_with};
use serde_json::{Value, json};

static LOCK: Mutex<()> = Mutex::new(());

fn manifest(arg: &str) -> String {
    format!("version: 1\nmcps:\n  plain:\n    command: node\n    args: [\"{arg}\"]\n")
}

/// The process environment of one test, put back as it was when dropped: the next test builds
/// the fake agent with `cargo`, which needs the real `PATH`.
struct Entered(Vec<(&'static str, Option<std::ffi::OsString>)>);

impl Drop for Entered {
    fn drop(&mut self) {
        for (key, old) in self.0.drain(..) {
            match old {
                Some(value) => unsafe { std::env::set_var(key, value) },
                None => unsafe { std::env::remove_var(key) },
            }
        }
    }
}

#[must_use]
fn enter(env: &Env) -> Entered {
    let vars = [
        ("CLAUDE_CONFIG_DIR", Some(env.claude_dir.as_os_str())),
        ("CODEX_HOME", Some(env.codex_dir.as_os_str())),
        (
            "AGSYNC_OPENCODE_CONFIG_DIR",
            Some(env.opencode_dir.as_os_str()),
        ),
        ("HERMES_HOME", Some(env.hermes_dir.as_os_str())),
        ("HOME", Some(env.home.as_os_str())),
        ("USERPROFILE", Some(env.home.as_os_str())),
        ("AGSYNC_CONFIG_DIR", Some(env.config.as_os_str())),
        ("AGSYNC_DATA_DIR", Some(env.data.as_os_str())),
        ("PATH", Some(env.path.as_deref().unwrap())),
        ("OPENCODE_CONFIG_DIR", None),
    ];
    let mut saved = Vec::new();
    for (key, value) in vars {
        saved.push((key, std::env::var_os(key)));
        match value {
            Some(value) => unsafe { std::env::set_var(key, value) },
            None => unsafe { std::env::remove_var(key) },
        }
    }
    Entered(saved)
}

fn fixture() -> Env {
    let mut env = Env::new();
    let bin = fake_bin(&env, &["codex"]);
    env.path = Some(path_with(&["git", "sh"], &[bin]));
    git(&env.remote, &["init", "-q", "-b", "main"]);
    env
}

fn head(env: &Env) -> String {
    git(&env.remote, &["rev-parse", "HEAD"])
}

fn push_apply(env: &Env, arg: &str) -> String {
    env.push(&manifest(arg));
    env.ok(&["apply", "--yes"]);
    head(env)
}

fn start(env: &Env) -> String {
    env.push(&manifest("v1.js"));
    let url = env.remote.to_string_lossy().to_string();
    env.ok(&["init", &url, "--profile", "work"]);
    env.ok(&["apply", "--yes"]);
    head(env)
}

fn state(env: &Env) -> Value {
    serde_json::from_str(&env.state()).unwrap()
}

fn codex_config(env: &Env) -> String {
    std::fs::read_to_string(env.codex_dir.join("config.toml")).unwrap()
}

fn guarded(env: &Env) -> Untouched {
    Untouched::snapshot(&[
        env.codex_dir.join("config.toml"),
        env.data.join("state.json"),
    ])
}

fn refused(done: Reviewed) -> String {
    match done {
        Reviewed::Refused { reason } => reason,
        Reviewed::Applied { .. } => panic!("aplicou um rollback que devia recusar"),
    }
}

#[test]
fn plan_view_shows_the_current_commit_as_applied_and_the_previous_as_remote() {
    let _turn = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let env = fixture();
    let first = start(&env);
    let second = push_apply(&env, "v2.js");
    let before = guarded(&env);

    let _entered = enter(&env);
    let view = rollback::plan_view().unwrap();
    assert_eq!(view.applied.as_deref(), Some(second.as_str()));
    assert_eq!(view.remote, first);
    let json = serde_json::to_value(&view).unwrap();
    assert!(json.to_string().contains("plain"), "{json}");
    before.assert_same();
    assert_eq!(state(&env)["commit"], Value::from(second));
}

#[test]
fn plan_view_without_a_previous_commit_is_an_error_that_writes_nothing() {
    let _turn = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let env = fixture();
    start(&env);
    let before = guarded(&env);

    let _entered = enter(&env);
    let err = rollback::plan_view().expect_err("plan sem commit anterior");
    assert!(err.to_string().contains("sem commit anterior"), "{err:#}");
    before.assert_same();
}

#[test]
fn plan_view_after_a_partial_apply_goes_from_a_commit_to_itself() {
    let _turn = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let env = fixture();
    start(&env);
    let second = push_apply(&env, "v2.js");
    let source = env.root.path().join("source");
    std::fs::create_dir_all(&source).unwrap();
    std::fs::write(source.join("a.txt"), "a").unwrap();
    git(&source, &["init", "-q", "-b", "main"]);
    git(&source, &["add", "-A"]);
    git(&source, &["commit", "-q", "-m", "a"]);
    let url = source.to_string_lossy().replace('\\', "/");
    let broken = format!(
        "version: 1\nmcps:\n  plain:\n    command: node\n    args: [\"v3.js\"]\n  broken:\n    command: node\n    source: {{git: \"{url}\", ref: main, build: [\"exit 7\"]}}\n"
    );
    env.push(&broken);
    let (ok, out) = env.agsync(&["apply", "--yes"]);
    assert!(!ok, "{out}");
    assert_eq!(state(&env)["commit"], Value::from(second.clone()));
    assert_eq!(state(&env)["previous"], Value::from(second.clone()));

    let _entered = enter(&env);
    let view = rollback::plan_view().unwrap();
    assert_eq!(view.applied.as_deref(), Some(second.as_str()));
    assert_eq!(view.remote, second);
}

#[test]
fn a_reviewed_rollback_applies_the_previous_commit_and_records_it() {
    let _turn = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let env = fixture();
    let first = start(&env);
    let second = push_apply(&env, "v2.js");
    assert!(codex_config(&env).contains("v2.js"));

    let _entered = enter(&env);
    let mut events = 0;
    let done = rollback::run_reviewed(&second, &first, &[], false, &mut |_| events += 1).unwrap();
    let Reviewed::Applied { applied } = done else {
        panic!("recusou um rollback revisado");
    };
    assert!(applied.confirmed && applied.pending);
    assert_eq!(applied.failures, 0);
    assert!(codex_config(&env).contains("v1.js"));
    assert!(!codex_config(&env).contains("v2.js"));
    assert_eq!(state(&env)["commit"], Value::from(first));
    assert_eq!(state(&env)["previous"], Value::from(second));
    assert!(events > 0);
}

#[test]
fn a_reviewed_rollback_is_refused_when_the_history_moved_after_the_review() {
    let _turn = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let env = fixture();
    let first = start(&env);
    let second = push_apply(&env, "v2.js");
    let third = push_apply(&env, "v3.js");
    let before = guarded(&env);
    let config = codex_config(&env);
    let state_text = env.state();

    let _entered = enter(&env);
    let reason = refused(rollback::run_reviewed(&second, &first, &[], false, &mut |_| {}).unwrap());
    assert!(reason.contains("o historico mudou"), "{reason}");
    assert!(reason.contains("nada foi aplicado"), "{reason}");
    assert!(
        reason.contains(&format!("{} -> {}", &third[..7], &second[..7])),
        "{reason}"
    );
    before.assert_same();
    assert_eq!(codex_config(&env), config);
    assert_eq!(env.state(), state_text);
}

#[test]
fn a_reviewed_rollback_is_refused_when_only_the_target_differs() {
    let _turn = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let env = fixture();
    let first = start(&env);
    let second = push_apply(&env, "v2.js");
    let before = guarded(&env);

    let _entered = enter(&env);
    let reason =
        refused(rollback::run_reviewed(&second, &second, &[], false, &mut |_| {}).unwrap());
    assert!(reason.contains("o historico mudou"), "{reason}");
    let reason = refused(rollback::run_reviewed(&first, &first, &[], false, &mut |_| {}).unwrap());
    assert!(reason.contains("o historico mudou"), "{reason}");
    before.assert_same();
}

#[test]
fn a_reviewed_rollback_without_a_previous_commit_is_refused_with_nothing_written() {
    let _turn = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let env = fixture();
    let first = start(&env);
    let before = guarded(&env);

    let _entered = enter(&env);
    let reason = refused(rollback::run_reviewed(&first, &first, &[], false, &mut |_| {}).unwrap());
    assert!(reason.contains("sem commit anterior"), "{reason}");
    before.assert_same();
}

#[test]
fn a_reviewed_rollback_whose_previous_commit_cannot_be_read_is_refused() {
    let _turn = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let env = fixture();
    start(&env);
    let second = push_apply(&env, "v2.js");
    let gone = "0123456789abcdef0123456789abcdef01234567";
    let mut moved = state(&env);
    moved["previous"] = Value::from(gone);
    std::fs::write(env.data.join("state.json"), moved.to_string()).unwrap();
    let before = guarded(&env);

    let _entered = enter(&env);
    let reason = refused(rollback::run_reviewed(&second, gone, &[], false, &mut |_| {}).unwrap());
    assert!(!reason.is_empty());
    before.assert_same();
    assert!(codex_config(&env).contains("v2.js"));
}

#[test]
fn reviewed_refused_serializes_with_an_outcome_tag() {
    let refused = Reviewed::Refused {
        reason: "nada foi aplicado".to_string(),
    };
    assert_eq!(
        serde_json::to_value(&refused).unwrap(),
        json!({"outcome": "refused", "reason": "nada foi aplicado"})
    );
}

#[test]
fn an_applied_reviewed_rollback_serializes_with_the_applied_result_under_its_key() {
    let _turn = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let env = fixture();
    let first = start(&env);
    let second = push_apply(&env, "v2.js");

    let _entered = enter(&env);
    let done = rollback::run_reviewed(&second, &first, &[], false, &mut |_| {}).unwrap();
    let json = serde_json::to_value(&done).unwrap();
    assert_eq!(json["outcome"], "applied");
    assert_eq!(json["applied"]["confirmed"], Value::Bool(true));
    assert_eq!(json["applied"]["failures"], Value::from(0));
    assert!(json.get("reason").is_none(), "{json}");
}
