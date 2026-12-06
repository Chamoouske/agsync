use agsync_core::tmp::TempDir;

use super::*;

const COMMIT: &str = "8b41d07a1b2c3d4e5f60718293a4b5c6d7e8f901";

fn machine() -> (TempDir, Dirs) {
    let tmp = TempDir::new("agsync-tray").unwrap();
    let dirs = Dirs {
        config: tmp.path().join("config"),
        data: tmp.path().join("data"),
    };
    std::fs::create_dir_all(&dirs.config).unwrap();
    std::fs::create_dir_all(&dirs.data).unwrap();
    (tmp, dirs)
}

fn configured(repo: &str) -> (TempDir, Dirs) {
    let (tmp, dirs) = machine();
    std::fs::write(
        dirs.machine_file(),
        format!("repo = \"{repo}\"\nref = \"main\"\nprofiles = [\"work\"]\n"),
    )
    .unwrap();
    (tmp, dirs)
}

fn pending(dirs: &Dirs, found: &str) {
    let text = format!(r#"{{"commit":"{COMMIT}","checked_at":"2026-12-01T10:00:00Z",{found}}}"#);
    std::fs::write(dirs.pending_file(), text).unwrap();
}

fn three_changes(dirs: &Dirs) {
    pending(
        dirs,
        r#""kind":"changes","agents":{"claude":{"added":["mcp a","mcp b"],"changed":["skill c"],"removed":[],"conflicts":[]}},"builds":[]"#,
    );
}

fn newer(dirs: &Dirs) {
    std::fs::write(
        dirs.update_file(),
        r#"{"version":"999.0.0","notified":true}"#,
    )
    .unwrap();
}

fn ids(view: &TrayView) -> Vec<Action> {
    view.items.iter().map(|i| i.id).collect()
}

#[test]
fn a_machine_with_nothing_found_is_up_to_date() {
    let (_tmp, dirs) = configured("https://github.com/acme/agent-config");
    let view = load(&dirs, false);
    assert_eq!(view.icon, Icon::UpToDate);
    assert_eq!(view.title, "Em dia");
    assert_eq!(
        view.repo.as_deref(),
        Some("https://github.com/acme/agent-config · main")
    );
    assert_eq!(ids(&view), [Action::Panel, Action::Quit]);
}

#[test]
fn changes_found_by_check_are_pending_and_open_the_review() {
    let (_tmp, dirs) = configured("https://github.com/acme/agent-config");
    three_changes(&dirs);
    let view = load(&dirs, false);
    assert_eq!(view.icon, Icon::Pending);
    assert_eq!(view.title, "3 mudanças pendentes (8b41d07)");
    assert_eq!(ids(&view), [Action::Review, Action::Panel, Action::Quit]);
    assert_eq!(view.items[0].label, "Revisar pendências…");
}

#[test]
fn one_change_is_singular() {
    let (_tmp, dirs) = configured("https://github.com/acme/agent-config");
    pending(
        &dirs,
        r#""kind":"changes","agents":{"claude":{"added":["mcp a"],"changed":[],"removed":[],"conflicts":[]}},"builds":[]"#,
    );
    assert_eq!(load(&dirs, false).title, "1 mudança pendente (8b41d07)");
}

#[test]
fn only_manual_installs_are_still_pending() {
    let (_tmp, dirs) = configured("https://github.com/acme/agent-config");
    pending(
        &dirs,
        r#""kind":"changes","agents":{"claude":{"added":[],"changed":[],"removed":[],"conflicts":["mcp github"]}},"builds":[]"#,
    );
    let view = load(&dirs, false);
    assert_eq!(view.icon, Icon::Pending);
    assert_eq!(view.title, "1 instalação manual com o mesmo nome (8b41d07)");
}

#[test]
fn news_without_item_changes_is_pending_to_review() {
    let (_tmp, dirs) = configured("https://github.com/acme/agent-config");
    pending(&dirs, r#""kind":"changes","agents":{},"builds":[]"#);
    let view = load(&dirs, false);
    assert_eq!(view.icon, Icon::Pending);
    assert_eq!(view.title, "Pendências para revisar (8b41d07)");
}

#[test]
fn an_invalid_agsync_yaml_is_a_problem_that_opens_health() {
    let (_tmp, dirs) = configured("https://github.com/acme/agent-config");
    pending(
        &dirs,
        r#""kind":"invalid","line":4,"reason":"mcp 'context7': url e command juntos""#,
    );
    let view = load(&dirs, false);
    assert_eq!(view.icon, Icon::Problem);
    assert_eq!(view.title, "agsync.yaml inválido no commit 8b41d07");
    assert_eq!(ids(&view), [Action::Health, Action::Panel, Action::Quit]);
}

#[test]
fn a_newer_release_offers_the_update_with_its_version() {
    let (_tmp, dirs) = configured("https://github.com/acme/agent-config");
    newer(&dirs);
    let view = load(&dirs, false);
    assert_eq!(view.icon, Icon::Update);
    assert_eq!(
        view.title,
        format!("agsync 999.0.0 disponível (atual {})", Version::current())
    );
    assert_eq!(view.newer.as_deref(), Some("999.0.0"));
    assert_eq!(view.current, Version::current().to_string());
    assert_eq!(ids(&view), [Action::Panel, Action::Update, Action::Quit]);
    assert_eq!(view.items[1].label, "Atualizar agsync para 999.0.0…");
}

#[test]
fn pending_changes_win_the_icon_but_the_update_stays_in_the_menu() {
    let (_tmp, dirs) = configured("https://github.com/acme/agent-config");
    three_changes(&dirs);
    newer(&dirs);
    let view = load(&dirs, true);
    assert_eq!(view.icon, Icon::Pending);
    assert!(view.scoop);
    assert_eq!(
        ids(&view),
        [Action::Review, Action::Panel, Action::Update, Action::Quit]
    );
}

#[test]
fn an_old_update_json_is_no_news() {
    let (_tmp, dirs) = configured("https://github.com/acme/agent-config");
    std::fs::write(dirs.update_file(), r#"{"version":"0.0.1","notified":true}"#).unwrap();
    let view = load(&dirs, false);
    assert_eq!(view.icon, Icon::UpToDate);
    assert_eq!(view.newer, None);
}

#[test]
fn a_machine_without_machine_toml_is_offered_the_setup() {
    let (_tmp, dirs) = machine();
    let view = load(&dirs, false);
    assert!(!view.configured);
    assert_eq!(view.icon, Icon::Pending);
    assert_eq!(view.title, "Máquina não configurada");
    assert_eq!(view.repo, None);
    assert_eq!(ids(&view), [Action::Setup, Action::Panel, Action::Quit]);
}

#[test]
fn a_broken_machine_toml_is_a_problem() {
    let (_tmp, dirs) = machine();
    std::fs::write(dirs.machine_file(), "repo = ").unwrap();
    let view = load(&dirs, false);
    assert_eq!(view.icon, Icon::Problem);
    assert_eq!(view.title, "Não consegui ler o machine.toml");
    assert_eq!(view.repo, None);
    assert_eq!(ids(&view), [Action::Health, Action::Panel, Action::Quit]);
}

#[test]
fn the_repo_in_the_header_never_shows_a_token() {
    let (_tmp, dirs) = configured("https://user:s3cr3t@github.com/acme/agent-config");
    let repo = load(&dirs, false).repo.unwrap();
    assert!(!repo.contains("s3cr3t"), "{repo}");
}

#[test]
fn each_screen_action_opens_its_screen() {
    assert_eq!(Action::Review.screen(), Some("revisao"));
    assert_eq!(Action::Panel.screen(), Some("painel"));
    assert_eq!(Action::Setup.screen(), Some("init"));
    assert_eq!(Action::Health.screen(), Some("saude"));
    assert_eq!(Action::Update.screen(), Some("bandeja/atualizar"));
    assert_eq!(Action::Quit.screen(), None);
}
