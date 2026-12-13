//! `agsync validate`: checks an `agsync.yaml` with the rules of `apply`, without
//! `machine.toml`, `secrets.env`, agents or network.

mod common;

use std::path::Path;
use std::process::{Command, Stdio};

use common::Env;

fn validate_in(env: &Env, dir: &Path, args: &[&str]) -> (bool, String) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_agsync"));
    cmd.arg("validate").args(args).current_dir(dir);
    env.isolate(&mut cmd);
    cmd.env("PATH", "")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let out = cmd.output().unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.success(), text)
}

#[test]
fn a_valid_agsync_yaml_in_the_current_dir_exits_zero_without_machine_or_agents() {
    let env = Env::new();
    let repo = env.root.path().join("repo");
    std::fs::create_dir_all(repo.join("skills/review")).unwrap();
    std::fs::write(repo.join("skills/review/SKILL.md"), "# review\n").unwrap();
    std::fs::write(
        repo.join("agsync.yaml"),
        "version: 1\nprofiles: [work]\nmcps:\n  db:\n    command: node\n    env: {TOKEN: \"${DB_TOKEN}\"}\nskills:\n  - path: skills/review\n    profiles: [work]\n",
    )
    .unwrap();

    let (ok, out) = validate_in(&env, &repo, &[]);

    assert!(ok, "{out}");
    assert_eq!(out, "agsync.yaml valido\n");
}

#[test]
fn an_invalid_file_given_by_path_exits_nonzero_naming_the_line_and_the_field() {
    let env = Env::new();
    let file = env.tmp.join("outro.yaml");
    std::fs::write(
        &file,
        "version: 1\nmcps:\n  ok:\n    command: node\n  db:\n    command: node\n    url: https://x.io\n",
    )
    .unwrap();

    let (ok, out) = validate_in(&env, &env.tmp, &[file.to_str().unwrap()]);

    assert!(!ok, "{out}");
    assert!(
        out.contains("linha 6: mcp 'db': defina exatamente um entre command e url"),
        "{out}"
    );
}

#[test]
fn an_unknown_field_is_named_with_its_line() {
    let env = Env::new();
    std::fs::write(
        env.tmp.join("agsync.yaml"),
        "version: 1\nmcps:\n  db:\n    comand: node\n",
    )
    .unwrap();

    let (ok, out) = validate_in(&env, &env.tmp, &[]);

    assert!(!ok, "{out}");
    assert!(
        out.contains("line 4 column 5: unknown field `comand`"),
        "{out}"
    );
}

#[test]
fn a_missing_file_exits_nonzero() {
    let env = Env::new();

    let (ok, out) = validate_in(&env, &env.tmp, &[]);

    assert!(!ok, "{out}");
    assert!(out.contains("agsync.yaml"), "{out}");
}

#[test]
fn a_local_skill_without_skill_md_is_refused_as_apply_does() {
    let env = Env::new();
    std::fs::create_dir_all(env.tmp.join("skills/review")).unwrap();
    std::fs::write(
        env.tmp.join("agsync.yaml"),
        "version: 1\nskills:\n  - path: skills/review\n",
    )
    .unwrap();

    let (ok, out) = validate_in(&env, &env.tmp, &[]);

    assert!(!ok, "{out}");
    assert!(
        out.contains("linha 3: skill 'skills/review' sem SKILL.md"),
        "{out}"
    );
}

#[test]
fn a_malformed_secret_reference_is_refused_with_field_and_line() {
    let env = Env::new();
    std::fs::write(
        env.tmp.join("agsync.yaml"),
        "version: 1\nmcps:\n  db:\n    url: https://x.io\n    headers: {Authorization: \"Bearer ${DB-TOKEN}\"}\n",
    )
    .unwrap();

    let (ok, out) = validate_in(&env, &env.tmp, &[]);

    assert!(!ok, "{out}");
    assert!(
        out.contains("linha 4: mcp 'db': headers.Authorization"),
        "{out}"
    );
    assert!(out.contains("${DB-TOKEN}"), "{out}");
}

#[test]
fn imports_are_checked_by_shape_without_fetching() {
    let env = Env::new();
    std::fs::write(
        env.tmp.join("agsync.yaml"),
        "version: 1\nimports:\n  skills:\n    - git: https://example.invalid/nada.git\n",
    )
    .unwrap();

    let (ok, out) = validate_in(&env, &env.tmp, &[]);

    assert!(ok, "{out}");
}

#[test]
fn the_pending_line_is_not_printed() {
    let env = Env::new();
    std::fs::write(
        env.data.join("pending.json"),
        r#"{"format":1,"commit":"8b41d07a1b2c3d4e5f60718293a4b5c6d7e8f901","checked_at":"2026-12-12T10:00:00Z","sources":[],"kind":"invalid","line":4,"reason":"x"}"#,
    )
    .unwrap();
    let (_, status) = env.agsync(&["status"]);
    assert!(
        status.contains("agsync.yaml invalido no commit"),
        "fixture must yield a pending line: {status}"
    );
    std::fs::write(env.tmp.join("agsync.yaml"), "version: 1\n").unwrap();

    let (ok, out) = validate_in(&env, &env.tmp, &[]);

    assert!(ok, "{out}");
    assert_eq!(out, "agsync.yaml valido\n");
}
