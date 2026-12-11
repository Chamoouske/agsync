use std::collections::BTreeMap;

use super::*;
use crate::pending::Build;
use crate::tmp::TempDir;

fn dirs(tmp: &TempDir) -> Dirs {
    let dirs = Dirs {
        config: tmp.path().join("config"),
        data: tmp.path().join("data"),
    };
    std::fs::create_dir_all(&dirs.config).unwrap();
    std::fs::create_dir_all(&dirs.data).unwrap();
    dirs
}

fn configure(dirs: &Dirs) {
    std::fs::write(
        dirs.machine_file(),
        "repo = \"git@github.com:exemplo/agsync-config.git\"\nref = \"main\"\nprofiles = [\"base\", \"trabalho\"]\ncheck_interval_minutes = 30\n",
    )
    .unwrap();
}

fn write_state(dirs: &Dirs, json: &str) {
    std::fs::write(dirs.state_file(), json).unwrap();
}

fn agent(name: &'static str, reason: Option<&str>) -> AgentView {
    AgentView {
        name,
        detected: reason.is_none(),
        reason: reason.map(str::to_string),
    }
}

fn all_here() -> Vec<AgentView> {
    vec![agent("claude", None), agent("codex", None)]
}

fn summary(added: &[&str], changed: &[&str], removed: &[&str], conflicts: &[&str]) -> Summary {
    let own = |items: &[&str]| items.iter().map(|i| i.to_string()).collect();
    Summary {
        added: own(added),
        changed: own(changed),
        removed: own(removed),
        conflicts: own(conflicts),
    }
}

fn pending(commit: &str, agents: &[(&str, Summary)], builds: usize) -> Pending {
    Pending {
        commit: commit.to_string(),
        checked_at: "2026-11-29T10:00:00Z".to_string(),
        sources: Vec::new(),
        secrets: Vec::new(),
        found: Found::Changes {
            agents: agents
                .iter()
                .map(|(name, s)| (name.to_string(), s.clone()))
                .collect::<BTreeMap<_, _>>(),
            builds: (0..builds)
                .map(|i| Build {
                    name: format!("b{i}"),
                    repo: "https://github.com/exemplo/b.git".into(),
                    sha: "a1b2c3d".into(),
                })
                .collect(),
        },
    }
}

fn row<'a>(view: &'a PanelView, kind: &str, name: &str, status: ItemStatus) -> &'a ItemView {
    view.items
        .iter()
        .find(|i| i.kind == kind && i.name == name && i.status == status)
        .unwrap_or_else(|| panic!("sem a linha {kind} {name} {status:?}: {:?}", view.items))
}

#[test]
fn without_machine_toml_nothing_is_configured() {
    let tmp = TempDir::new("agsync-panel").unwrap();
    let view = load_with(&dirs(&tmp), all_here()).unwrap();
    assert!(!view.configured);
    assert!(view.repo.is_none() && view.items.is_empty() && view.pending.is_none());
    assert_eq!(view.agents.len(), 2, "o painel ainda mostra os agentes");
}

#[test]
fn a_token_in_the_repo_url_never_reaches_the_view() {
    let tmp = TempDir::new("agsync-panel").unwrap();
    let dirs = dirs(&tmp);
    for (written, shown) in [
        (
            "https://usuario:ghp_segredo123@github.com/exemplo/config.git",
            "https://***@github.com/exemplo/config.git",
        ),
        (
            "https://ghp_segredo123@github.com/exemplo/config.git",
            "https://***@github.com/exemplo/config.git",
        ),
        (
            "ssh://git@github.com/exemplo/config.git",
            "ssh://git@github.com/exemplo/config.git",
        ),
    ] {
        std::fs::write(
            dirs.machine_file(),
            format!("repo = \"{written}\"\nref = \"main\"\n"),
        )
        .unwrap();
        let view = load_with(&dirs, all_here()).unwrap();
        assert_eq!(view.repo.as_ref().unwrap().repo, shown);
        let json = serde_json::to_string(&view).unwrap();
        assert!(!json.contains("segredo123"), "{json}");
    }
}

#[test]
fn the_repo_comes_from_machine_state_and_the_last_plan() {
    let tmp = TempDir::new("agsync-panel").unwrap();
    let dirs = dirs(&tmp);
    configure(&dirs);
    write_state(&dirs, r#"{"commit":"3f2a9c1","agents":{}}"#);
    Watch {
        commit: "8d41e07".into(),
        sources: Vec::new(),
    }
    .save(&dirs.watch_file())
    .unwrap();
    let repo = load_with(&dirs, all_here()).unwrap().repo.unwrap();
    assert_eq!(repo.repo, "git@github.com:exemplo/agsync-config.git");
    assert_eq!(repo.git_ref, "main");
    assert_eq!(repo.profiles, ["base", "trabalho"]);
    assert_eq!(repo.check_interval_minutes, 30);
    assert_eq!(repo.applied.as_deref(), Some("3f2a9c1"));
    assert!(repo.applied_at.as_deref().is_some_and(|t| t.ends_with('Z')));
    assert_eq!(
        repo.remote.as_deref(),
        Some("8d41e07"),
        "sem pendência, o último commit planejado"
    );
    assert_eq!(repo.checked_at, None, "nenhum check chegou ao remoto ainda");
}

#[test]
fn the_pending_commit_is_the_remote_and_the_check_log_gives_the_time() {
    let tmp = TempDir::new("agsync-panel").unwrap();
    let dirs = dirs(&tmp);
    configure(&dirs);
    pending(
        "9e8d7c6",
        &[("claude", summary(&["mcp novo"], &[], &[], &[]))],
        0,
    )
    .save(&dirs.pending_file())
    .unwrap();
    // Only a line of check.log counts: the file that marks the last success does not.
    std::fs::write(dirs.last_check_file(), "x").unwrap();
    assert_eq!(
        load_with(&dirs, all_here())
            .unwrap()
            .repo
            .unwrap()
            .checked_at,
        None
    );
    checklog::write(&dirs, "sem novidade em 9e8d7c6");
    let repo = load_with(&dirs, all_here()).unwrap().repo.unwrap();
    assert_eq!(repo.remote.as_deref(), Some("9e8d7c6"));
    assert!(
        repo.checked_at
            .as_deref()
            .is_some_and(|t| t.len() == 20 && t.ends_with('Z'))
    );
    assert_eq!(repo.applied, None, "nada aplicado ainda");
}

#[test]
fn a_check_that_failed_still_gives_the_time_of_the_last_check() {
    let tmp = TempDir::new("agsync-panel").unwrap();
    let dirs = dirs(&tmp);
    configure(&dirs);
    let before = checklog::utc_now();
    checklog::write(
        &dirs,
        "erro: git ls-remote falhou: fatal: Could not read from remote repository.\n\nPlease make sure you have the correct access rights",
    );
    let after = checklog::utc_now();
    let repo = load_with(&dirs, all_here()).unwrap().repo.unwrap();
    assert!(
        repo.checked_at
            .as_deref()
            .is_some_and(|t| before.as_str() <= t && t <= after.as_str()),
        "{:?}",
        repo.checked_at
    );
}

#[test]
fn each_item_has_its_situation() {
    let tmp = TempDir::new("agsync-panel").unwrap();
    let dirs = dirs(&tmp);
    configure(&dirs);
    write_state(
        &dirs,
        r#"{"commit":"3f2a9c1","agents":{"claude":{
            "mcps":{"github":{"hash":"h1"},"linear":{"hash":"h2"}},
            "skills":{"review":{"hash":"h3"},"antiga":{"hash":"h4"}}}}}"#,
    );
    let claude = summary(&["mcp novo"], &["mcp linear"], &["skill antiga"], &[]);
    let codex = summary(&[], &[], &[], &["plugin linear"]);
    pending("8d41e07", &[("claude", claude), ("codex", codex)], 1)
        .save(&dirs.pending_file())
        .unwrap();
    let view = load_with(&dirs, all_here()).unwrap();
    assert_eq!(
        row(&view, "mcp", "github", ItemStatus::UpToDate).agents,
        ["claude"]
    );
    row(&view, "skill", "review", ItemStatus::UpToDate);
    row(&view, "mcp", "linear", ItemStatus::Changed);
    row(&view, "skill", "antiga", ItemStatus::Removed);
    row(&view, "mcp", "novo", ItemStatus::New);
    assert_eq!(
        row(&view, "plugin", "linear", ItemStatus::Manual).agents,
        ["codex"]
    );
    assert_eq!(view.items.len(), 6);
    assert_eq!((view.changes, view.manual), (3, 1));
}

#[test]
fn the_same_item_on_two_agents_is_one_row() {
    let tmp = TempDir::new("agsync-panel").unwrap();
    let dirs = dirs(&tmp);
    configure(&dirs);
    write_state(
        &dirs,
        r#"{"commit":"a","agents":{
            "claude":{"mcps":{"github":{"hash":"h"}}},
            "codex":{"mcps":{"github":{"hash":"h"}}}}}"#,
    );
    let view = load_with(&dirs, all_here()).unwrap();
    assert_eq!(view.items.len(), 1);
    assert_eq!(view.items[0].agents, ["claude", "codex"]);
}

#[test]
fn an_item_of_an_agent_that_is_gone_is_skipped_with_the_reason() {
    let tmp = TempDir::new("agsync-panel").unwrap();
    let dirs = dirs(&tmp);
    configure(&dirs);
    write_state(
        &dirs,
        r#"{"commit":"a","agents":{
            "claude":{"mcps":{"github":{"hash":"h"}}},
            "codex":{"mcps":{"github":{"hash":"h"}}}}}"#,
    );
    let agents = vec![
        agent("claude", None),
        agent("codex", Some("codex nao encontrado no PATH")),
    ];
    let view = load_with(&dirs, agents).unwrap();
    assert_eq!(view.items.len(), 2);
    assert_eq!(
        row(&view, "mcp", "github", ItemStatus::UpToDate).agents,
        ["claude"]
    );
    let skipped = row(&view, "mcp", "github", ItemStatus::Skipped);
    assert_eq!(skipped.agents, ["codex"]);
    assert_eq!(
        skipped.reason.as_deref(),
        Some("codex nao encontrado no PATH")
    );
}

#[test]
fn an_invalid_agsync_yaml_is_pending_with_no_changes() {
    let tmp = TempDir::new("agsync-panel").unwrap();
    let dirs = dirs(&tmp);
    configure(&dirs);
    write_state(
        &dirs,
        r#"{"commit":"a","agents":{"claude":{"mcps":{"github":{"hash":"h"}}}}}"#,
    );
    Pending::invalid(
        "9e8d7c6",
        "agsync.yaml linha 4: mcp 'context7': url e command juntos",
        "2026-11-29T10:00:00Z".into(),
    )
    .save(&dirs.pending_file())
    .unwrap();
    let view = load_with(&dirs, all_here()).unwrap();
    assert_eq!((view.changes, view.manual), (0, 0));
    row(&view, "mcp", "github", ItemStatus::UpToDate);
    match view.pending.unwrap().found {
        Found::Invalid { line, reason } => {
            assert_eq!(line, Some(4));
            assert!(reason.contains("url e command juntos"), "{reason}");
        }
        other => panic!("esperava Invalid, veio {other:?}"),
    }
}

#[test]
fn an_unreadable_machine_toml_is_an_error_naming_the_file() {
    let tmp = TempDir::new("agsync-panel").unwrap();
    let dirs = dirs(&tmp);
    std::fs::write(dirs.machine_file(), "repo = [isto nao e toml").unwrap();
    let err = format!("{:#}", load_with(&dirs, all_here()).unwrap_err());
    assert!(err.contains("machine.toml"), "{err}");
}

#[test]
fn the_view_serializes_with_snake_case_situations() {
    let tmp = TempDir::new("agsync-panel").unwrap();
    let dirs = dirs(&tmp);
    configure(&dirs);
    write_state(
        &dirs,
        r#"{"commit":"a","agents":{"claude":{"mcps":{"github":{"hash":"h"}}}}}"#,
    );
    let json = serde_json::to_value(load_with(&dirs, all_here()).unwrap()).unwrap();
    assert_eq!(json["items"][0]["status"], "up_to_date");
    assert_eq!(json["configured"], true);
    assert_eq!(json["agents"][0]["name"], "claude");
}
