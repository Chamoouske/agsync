//! `agsync doctor` and the `agsync` path inside wrapped MCPs: ok while it answers
//! `mcp-run`, a problem naming the path and the agent when it is gone; no line without a
//! wrapped MCP; no secret in the output. Fake Antigravity in a temp HOME.

mod common;

use std::path::PathBuf;

use common::{Env, fake_bin, git, path_with};

const TOKEN: &str = "tok-doctor-wrapper-777";

fn setup(secret: bool) -> Env {
    let mut env = Env::new();
    let bin = fake_bin(&env, &["agy"]);
    env.path = Some(path_with(&["git", "sh"], &[bin]));
    env.vars.push((
        "FAKE_AGENT_LOG".into(),
        env.root.path().join("fake.log").to_string_lossy().into(),
    ));
    env.forbidden = vec![TOKEN.into()];
    std::fs::create_dir_all(env.home.join(".gemini/config")).unwrap();
    git(&env.remote, &["init", "-q", "-b", "main"]);
    let env_line = if secret {
        "{TOKEN: \"${DOC_TOKEN}\"}"
    } else {
        "{}"
    };
    env.push(&format!(
        "version: 1\nmcps:\n  tool:\n    command: sh\n    args: [\"-c\", 'printf x']\n    env: {env_line}\n"
    ));
    env.ok(&["init", &env.remote.to_string_lossy(), "--profile", "work"]);
    std::fs::write(
        env.config.join("secrets.env"),
        format!("DOC_TOKEN={TOKEN}\n"),
    )
    .unwrap();
    env
}

/// This test binary's `agsync` copied to its own folder, and applied from there.
fn apply_from_copy(env: &Env) -> PathBuf {
    let dir = env.root.path().join("installed");
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join(format!("agsync{}", std::env::consts::EXE_SUFFIX));
    std::fs::copy(env!("CARGO_BIN_EXE_agsync"), &exe).unwrap();
    let mut cmd = std::process::Command::new(&exe);
    cmd.args(["apply", "--yes"]);
    env.isolate(&mut cmd);
    let out = common::output_retrying(&mut cmd).unwrap();
    assert!(out.status.success(), "{}", common::text(&out));
    exe
}

fn lines(env: &Env) -> (bool, Vec<String>) {
    let (ok, out) = env.agsync(&["doctor"]);
    let found = out
        .lines()
        .filter(|l| l.contains("mcp-run"))
        .map(str::to_string)
        .collect();
    (ok, found)
}

#[test]
fn a_wrapped_mcp_with_a_live_path_is_ok_and_a_gone_one_is_a_problem() {
    let env = setup(true);
    let exe = apply_from_copy(&env);

    let (_, found) = lines(&env);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].starts_with("ok") && found[0].contains("mcp tool"),
        "{found:?}"
    );
    assert!(found[0].contains(&format!("{exe:?}")), "{found:?}");

    std::fs::write(&exe, "not an agsync").unwrap();
    let (ok, found) = lines(&env);
    assert!(!ok);
    assert!(found[0].starts_with("PROBLEMA"), "{found:?}");
    assert!(
        found[0].contains("mcp tool") && found[0].contains("agsync apply"),
        "{found:?}"
    );
    assert!(found[0].contains(&format!("{exe:?}")), "{found:?}");

    std::fs::remove_file(&exe).unwrap();
    let (_, found) = lines(&env);
    assert!(found[0].starts_with("PROBLEMA"), "{found:?}");
    assert!(!found[0].contains(TOKEN));
}

#[test]
fn no_wrapped_mcp_means_no_line() {
    let env = setup(false);
    env.ok(&["apply", "--yes"]);
    let (_, found) = lines(&env);
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn a_path_not_named_agsync_is_a_problem_without_being_read() {
    let env = setup(true);
    let exe = apply_from_copy(&env);
    // A real agsync, but under another name: the config could point anywhere.
    let other = exe.with_file_name(format!("other{}", std::env::consts::EXE_SUFFIX));
    std::fs::copy(&exe, &other).unwrap();
    let file = env.home.join(".gemini/config/mcp_config.json");
    let text = std::fs::read_to_string(&file).unwrap();
    let from = serde_json::to_string(&exe.to_string_lossy()).unwrap();
    let to = serde_json::to_string(&other.to_string_lossy()).unwrap();
    assert!(text.contains(&from), "{text}");
    std::fs::write(&file, text.replace(&from, &to)).unwrap();

    let (ok, found) = lines(&env);
    assert!(!ok);
    assert!(
        found[0].starts_with("PROBLEMA") && found[0].contains("other"),
        "{found:?}"
    );
}
