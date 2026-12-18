//! A changed `secrets.env` value is news only for the entries that hold the value: an MCP
//! written as a call of `agsync mcp-run` reads it at start. A remote MCP using the same
//! secret still is news. Fake Antigravity in a temp HOME.

mod common;

use common::{Env, fake_bin, git, path_with};

const TOKEN: &str = "tok-old-wrapped-111";
const TOKEN_NEW: &str = "tok-new-wrapped-222";
const ARG: &str = "arg-old-wrapped-333";
const ARG_NEW: &str = "arg-new-wrapped-444";

const YAML: &str = "version: 1
mcps:
  tool:
    command: sh
    args: [\"-c\", 'printf \"%s %s\" \"$TOKEN\" \"$1\"', x, \"--key=${WRAP_ARG}\"]
    env: {TOKEN: \"${WRAP_TOKEN}\"}
  remote:
    url: https://mcp.example.test/mcp
    headers: {Authorization: \"Bearer ${WRAP_TOKEN}\"}
";

fn setup() -> Env {
    let mut env = Env::new();
    let bin = fake_bin(&env, &["agy"]);
    env.path = Some(path_with(&["git", "sh"], &[bin]));
    env.vars.push((
        "FAKE_AGENT_LOG".into(),
        env.root.path().join("fake.log").to_string_lossy().into(),
    ));
    env.forbidden = vec![TOKEN.into(), TOKEN_NEW.into(), ARG.into(), ARG_NEW.into()];
    std::fs::create_dir_all(env.home.join(".gemini/config")).unwrap();
    git(&env.remote, &["init", "-q", "-b", "main"]);
    env.push(YAML);
    env.ok(&["init", &env.remote.to_string_lossy(), "--profile", "work"]);
    std::fs::write(
        env.config.join("secrets.env"),
        format!("WRAP_TOKEN={TOKEN}\nWRAP_ARG={ARG}\n"),
    )
    .unwrap();
    env.ok(&["apply", "--yes"]);
    env
}

/// The items `check` lists for the changed secret `name`, or none.
fn items(env: &Env, name: &str) -> Vec<String> {
    env.ok(&["check"]);
    let Some(pending) = env.pending() else {
        return Vec::new();
    };
    let secrets = pending["secrets"].as_array().cloned().unwrap_or_default();
    secrets
        .iter()
        .filter(|s| s["name"] == name)
        .flat_map(|s| s["items"].as_array().unwrap().clone())
        .map(|i| i.as_str().unwrap().to_string())
        .collect()
}

#[test]
fn an_edit_of_secrets_env_is_news_only_for_the_remote_mcp() {
    let env = setup();
    let wrapped = std::fs::read_to_string(env.home.join(".gemini/config/mcp_config.json")).unwrap();
    assert!(wrapped.contains("mcp-run"), "{wrapped}");

    std::fs::write(
        env.config.join("secrets.env"),
        format!("WRAP_TOKEN={TOKEN_NEW}\nWRAP_ARG={ARG_NEW}\n"),
    )
    .unwrap();

    let token = items(&env, "WRAP_TOKEN");
    assert_eq!(token.len(), 1, "{token:?}");
    assert!(token[0].ends_with("mcp remote"), "{token:?}");
    // Only the wrapped MCP uses this one: nothing to do.
    assert!(items(&env, "WRAP_ARG").is_empty());
}

#[test]
fn secret_set_asks_only_about_the_items_that_hold_the_value() {
    let env = setup();
    let (ok, out) = env.agsync_with_input(
        &["secret", "set", "WRAP_TOKEN", "--yes"],
        Some(&format!("{TOKEN_NEW}\n")),
    );
    assert!(ok, "{out}");
    assert!(out.contains("mcp remote"), "{out}");
    assert!(!out.contains("mcp tool"), "{out}");

    let (ok, out) = env.agsync_with_input(
        &["secret", "set", "WRAP_ARG", "--yes"],
        Some(&format!("{ARG_NEW}\n")),
    );
    assert!(ok, "{out}");
    assert!(out.contains("nenhum agente ou MCP aplicado usa"), "{out}");
    assert!(!out.contains("Reaplicar"), "{out}");
    assert!(env.pending().is_none());
}

/// The state a v0.25.0 apply left: the wrapped `tool` entry also holds the prints of the
/// secrets it takes (any other print would do for the check; these are the real ones).
fn with_v025_prints(env: &Env) {
    let path = env.data.join("state.json");
    let mut state: serde_json::Value = serde_json::from_str(&env.state()).unwrap();
    let mcps = state["agents"]
        .as_object_mut()
        .unwrap()
        .values_mut()
        .map(|agent| &mut agent["mcps"])
        .find(|mcps| mcps.get("remote").is_some())
        .unwrap();
    let token = mcps["remote"]["secrets"]["WRAP_TOKEN"].clone();
    assert!(token.is_string(), "{mcps}");
    mcps["tool"]["secrets"] = serde_json::json!({"WRAP_TOKEN": token, "WRAP_ARG": "print-arg"});
    mcps["tool"]["written"] = serde_json::json!("print-written");
    std::fs::write(path, state.to_string()).unwrap();
}

#[test]
fn the_state_of_v0_25_gives_no_false_news_and_loses_the_old_prints_on_apply() {
    let env = setup();
    with_v025_prints(&env);
    env.ok(&["check"]);
    assert!(env.pending().is_none(), "{:?}", env.pending());

    std::fs::write(
        env.config.join("secrets.env"),
        format!("WRAP_TOKEN={TOKEN_NEW}\nWRAP_ARG={ARG_NEW}\n"),
    )
    .unwrap();
    let token = items(&env, "WRAP_TOKEN");
    assert_eq!(token.len(), 1, "{token:?}");
    assert!(token[0].ends_with("mcp remote"), "{token:?}");
    assert!(items(&env, "WRAP_ARG").is_empty());

    env.ok(&["apply", "--yes"]);
    let state: serde_json::Value = serde_json::from_str(&env.state()).unwrap();
    let tool = state["agents"]
        .as_object()
        .unwrap()
        .values()
        .find_map(|agent| agent["mcps"].get("tool"))
        .unwrap();
    assert!(
        tool.get("secrets").is_none() && tool.get("written").is_none(),
        "{tool}"
    );
}
