//! A stdio MCP with a secret from `secrets.env` reaches the agent as a call of
//! `agsync mcp-run`, never as the value. Fake Antigravity in a temp HOME.

mod common;

use std::process::Command;

use common::{Env, fake_bin, git, path_with};
use serde_json::Value;

const TOKEN: &str = "tok-wrapper-111";
const ARG: &str = "arg-wrapper-222";

fn yaml(label: &str) -> String {
    format!(
        "version: 1\nmcps:\n  tool:\n    command: sh\n    args: [\"-c\", 'printf \"%s %s %s\" \"$TOKEN\" \"$1\" \"$2\"', x, \"--key=${{WRAP_ARG}}\", {label}]\n    env: {{TOKEN: \"${{WRAP_TOKEN}}\", PLAIN: \"p\"}}\n"
    )
}

fn config(env: &Env) -> String {
    std::fs::read_to_string(env.home.join(".gemini/config/mcp_config.json")).unwrap()
}

fn tool(env: &Env) -> Value {
    serde_json::from_str::<Value>(&config(env)).unwrap()["mcpServers"]["tool"].clone()
}

/// Runs the entry as the agent would.
fn start(env: &Env) -> String {
    let entry = tool(env);
    let mut cmd = Command::new(entry["command"].as_str().unwrap());
    cmd.args(
        entry["args"]
            .as_array()
            .unwrap()
            .iter()
            .map(|a| a.as_str().unwrap()),
    );
    env.isolate(&mut cmd);
    let out = common::output_retrying(&mut cmd).unwrap();
    assert!(out.status.success(), "{}", common::text(&out));
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn assert_wrapped(env: &Env, label: &str) {
    let text = config(env);
    assert!(!text.contains(TOKEN) && !text.contains(ARG), "{text}");
    let entry = tool(env);
    assert_eq!(entry["args"][0], "mcp-run", "{entry}");
    assert_eq!(entry["env"]["PLAIN"], "p", "{entry}");
    assert!(entry["env"].get("TOKEN").is_none(), "{entry}");
    assert_eq!(start(env), format!("{TOKEN} --key={ARG} {label}"));
}

#[test]
fn literal_config_moves_to_the_wrapper_and_stays_there_through_rollback() {
    let mut env = Env::new();
    let bin = fake_bin(&env, &["agy"]);
    env.path = Some(path_with(&["git", "sh"], &[bin]));
    env.vars.push((
        "FAKE_AGENT_LOG".into(),
        env.root.path().join("fake.log").to_string_lossy().into(),
    ));
    env.forbidden = vec![TOKEN.into(), ARG.into()];
    std::fs::create_dir_all(env.home.join(".gemini/config")).unwrap();
    git(&env.remote, &["init", "-q", "-b", "main"]);
    env.push(&yaml("one"));
    env.ok(&["init", &env.remote.to_string_lossy(), "--profile", "work"]);
    for (name, value) in [("WRAP_TOKEN", TOKEN), ("WRAP_ARG", ARG)] {
        let (ok, out) = env.agsync_with_input(&["secret", "set", name], Some(value));
        assert!(ok, "{out}");
    }

    // A binary with no fixed path writes the values, as agsync did before the wrapper.
    let old = env
        .root
        .path()
        .join(format!("old{}", std::env::consts::EXE_SUFFIX));
    std::fs::copy(env!("CARGO_BIN_EXE_agsync"), &old).unwrap();
    let mut cmd = Command::new(&old);
    cmd.args(["apply", "--yes"]);
    env.isolate(&mut cmd);
    let out = common::output_retrying(&mut cmd).unwrap();
    assert!(out.status.success(), "{}", common::text(&out));
    assert!(common::text(&out).contains("sem caminho fixo"));
    assert!(config(&env).contains(TOKEN));

    let out = env.ok(&["apply", "--yes"]);
    assert!(out.contains("mcp tool: ok (atualizar)"), "{out}");
    assert_wrapped(&env, "one");
    assert!(env.ok(&["status"]).contains("nada a mudar"));

    env.push(&yaml("two"));
    env.ok(&["apply", "--yes"]);
    assert_wrapped(&env, "two");
    env.ok(&["rollback", "--yes"]);
    assert_wrapped(&env, "one");
}

/// Runs the agsync installed at `exe`.
fn run(env: &Env, exe: &std::path::Path, args: &[&str]) -> String {
    let mut cmd = Command::new(exe);
    cmd.args(args);
    env.isolate(&mut cmd);
    let out = common::output_retrying(&mut cmd).unwrap();
    assert!(out.status.success(), "{}", common::text(&out));
    common::text(&out)
}

/// A second (or third) installation: the binary under test copied to its own folder.
fn install(env: &Env, folder: &str) -> std::path::PathBuf {
    let dir = env.root.path().join(folder);
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join(format!("agsync{}", std::env::consts::EXE_SUFFIX));
    std::fs::copy(env!("CARGO_BIN_EXE_agsync"), &exe).unwrap();
    exe
}

#[test]
fn two_installations_keep_the_path_already_written_while_it_works() {
    let mut env = Env::new();
    let bin = fake_bin(&env, &["agy"]);
    env.path = Some(path_with(&["git", "sh"], &[bin]));
    env.vars.push((
        "FAKE_AGENT_LOG".into(),
        env.root.path().join("fake.log").to_string_lossy().into(),
    ));
    std::fs::create_dir_all(env.home.join(".gemini/config")).unwrap();
    git(&env.remote, &["init", "-q", "-b", "main"]);
    env.push(&yaml("one"));
    env.ok(&["init", &env.remote.to_string_lossy(), "--profile", "work"]);
    for (name, value) in [("WRAP_TOKEN", TOKEN), ("WRAP_ARG", ARG)] {
        let (ok, out) = env.agsync_with_input(&["secret", "set", name], Some(value));
        assert!(ok, "{out}");
    }
    let (first, second) = (install(&env, "first"), install(&env, "second"));
    let written = |env: &Env| std::path::PathBuf::from(tool(env)["command"].as_str().unwrap());

    run(&env, &first, &["apply", "--yes"]);
    assert_eq!(written(&env), first);

    // The other installation sees nothing to change, and an update keeps the path.
    assert!(run(&env, &second, &["status"]).contains("nada a mudar"));
    run(&env, &second, &["check"]);
    assert!(env.pending().is_none());
    env.push(&yaml("two"));
    run(&env, &second, &["apply", "--yes"]);
    assert_eq!(written(&env), first);
    assert!(run(&env, &first, &["status"]).contains("nada a mudar"));

    // A file that is not an agsync with `mcp-run`, then no file at all.
    std::fs::write(&first, "not a program").unwrap();
    assert!(run(&env, &second, &["status"]).contains("mcp tool: atualizar"));
    std::fs::remove_file(&first).unwrap();
    assert!(run(&env, &second, &["status"]).contains("mcp tool: atualizar"));
    run(&env, &second, &["apply", "--yes"]);
    assert_eq!(written(&env), second);
    assert_wrapped(&env, "two");
}

#[test]
fn imported_mcp_with_a_secret_moves_to_the_wrapper_and_runs_with_it() {
    let mut env = Env::new();
    let bin = fake_bin(&env, &["agy"]);
    env.path = Some(path_with(&["git", "sh"], &[bin]));
    env.vars.push((
        "FAKE_AGENT_LOG".into(),
        env.root.path().join("fake.log").to_string_lossy().into(),
    ));
    env.forbidden = vec![TOKEN.into(), ARG.into()];
    std::fs::create_dir_all(env.home.join(".gemini/config")).unwrap();
    let team = env.root.path().join("team");
    std::fs::create_dir_all(&team).unwrap();
    git(&team, &["init", "-q", "-b", "main"]);
    std::fs::write(team.join("agsync.yaml"), yaml("one")).unwrap();
    git(&team, &["add", "-A"]);
    git(&team, &["commit", "-q", "-m", "team"]);
    let url = team.to_string_lossy().replace('\\', "/");
    git(&env.remote, &["init", "-q", "-b", "main"]);
    env.push(&format!(
        "version: 1\nimports:\n  mcps:\n    - git: \"{url}\"\n      secrets: [WRAP_TOKEN, WRAP_ARG]\n"
    ));
    env.ok(&["init", &env.remote.to_string_lossy(), "--profile", "work"]);
    for (name, value) in [("WRAP_TOKEN", TOKEN), ("WRAP_ARG", ARG)] {
        let (ok, out) = env.agsync_with_input(&["secret", "set", name], Some(value));
        assert!(ok, "{out}");
    }

    // An older binary has no fixed path and writes the values, as before the wrapper.
    let old = env
        .root
        .path()
        .join(format!("old{}", std::env::consts::EXE_SUFFIX));
    std::fs::copy(env!("CARGO_BIN_EXE_agsync"), &old).unwrap();
    let out = run(&env, &old, &["apply", "--yes"]);
    assert!(out.contains("sem caminho fixo"), "{out}");
    assert!(config(&env).contains(TOKEN));

    let out = env.ok(&["apply", "--yes"]);
    assert!(out.contains("mcp tool: ok (atualizar)"), "{out}");
    assert!(!out.contains("texto no agente"), "{out}");
    assert_wrapped(&env, "one");
    // The state stays readable by an agsync without import support; the map lives apart.
    let state: Value = serde_json::from_str(&env.state()).unwrap();
    for key in state.as_object().unwrap().keys() {
        assert!(
            ["commit", "previous", "agents"].contains(&key.as_str()),
            "{key}"
        );
    }
    let file = std::fs::read_to_string(env.data.join("imported-mcps.json")).unwrap();
    assert!(file.contains("\"tool\"") && !file.contains(TOKEN), "{file}");
    assert!(env.ok(&["status"]).contains("nada a mudar"));
}

/// The main `agsync.yaml` has an MCP named like the imported one, for other profiles: it is
/// not this machine's, so the imported one is added, written and run through `mcp-run`.
#[test]
fn an_imported_mcp_runs_when_the_main_yaml_has_the_same_name_for_other_profiles() {
    let mut env = Env::new();
    let bin = fake_bin(&env, &["agy"]);
    env.path = Some(path_with(&["git", "sh"], &[bin]));
    env.vars.push((
        "FAKE_AGENT_LOG".into(),
        env.root.path().join("fake.log").to_string_lossy().into(),
    ));
    env.forbidden = vec![TOKEN.into(), ARG.into()];
    std::fs::create_dir_all(env.home.join(".gemini/config")).unwrap();
    let team = env.root.path().join("team");
    std::fs::create_dir_all(&team).unwrap();
    git(&team, &["init", "-q", "-b", "main"]);
    std::fs::write(team.join("agsync.yaml"), yaml("one")).unwrap();
    git(&team, &["add", "-A"]);
    git(&team, &["commit", "-q", "-m", "team"]);
    let url = team.to_string_lossy().replace('\\', "/");
    git(&env.remote, &["init", "-q", "-b", "main"]);
    env.push(&format!(
        "version: 1\nprofiles: [work, other]\nmcps:\n  tool:\n    command: sh\n    args: [\"-c\", 'printf main']\n    profiles: [other]\nimports:\n  mcps:\n    - git: \"{url}\"\n      secrets: [WRAP_TOKEN, WRAP_ARG]\n"
    ));
    env.ok(&["init", &env.remote.to_string_lossy(), "--profile", "work"]);
    for (name, value) in [("WRAP_TOKEN", TOKEN), ("WRAP_ARG", ARG)] {
        let (ok, out) = env.agsync_with_input(&["secret", "set", name], Some(value));
        assert!(ok, "{out}");
    }
    env.ok(&["apply", "--yes"]);
    assert_wrapped(&env, "one");
}
