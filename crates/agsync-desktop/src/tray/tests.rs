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
    let view = load(&dirs, &cli(false));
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
    let view = load(&dirs, &cli(false));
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
    assert_eq!(
        load(&dirs, &cli(false)).title,
        "1 mudança pendente (8b41d07)"
    );
}

#[test]
fn only_manual_installs_are_still_pending() {
    let (_tmp, dirs) = configured("https://github.com/acme/agent-config");
    pending(
        &dirs,
        r#""kind":"changes","agents":{"claude":{"added":[],"changed":[],"removed":[],"conflicts":["mcp github"]}},"builds":[]"#,
    );
    let view = load(&dirs, &cli(false));
    assert_eq!(view.icon, Icon::Pending);
    assert_eq!(view.title, "1 instalação manual com o mesmo nome (8b41d07)");
}

#[test]
fn news_without_item_changes_is_pending_to_review() {
    let (_tmp, dirs) = configured("https://github.com/acme/agent-config");
    pending(&dirs, r#""kind":"changes","agents":{},"builds":[]"#);
    let view = load(&dirs, &cli(false));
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
    let view = load(&dirs, &cli(false));
    assert_eq!(view.icon, Icon::Problem);
    assert_eq!(view.title, "agsync.yaml inválido no commit 8b41d07");
    assert_eq!(ids(&view), [Action::Health, Action::Panel, Action::Quit]);
}

#[test]
fn a_newer_release_offers_the_update_with_its_version() {
    let (_tmp, dirs) = configured("https://github.com/acme/agent-config");
    newer(&dirs);
    let view = load(&dirs, &cli(false));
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
    let view = load(&dirs, &cli(true));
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
    let view = load(&dirs, &cli(false));
    assert_eq!(view.icon, Icon::UpToDate);
    assert_eq!(view.newer, None);
}

#[test]
fn a_machine_without_machine_toml_is_offered_the_setup() {
    let (_tmp, dirs) = machine();
    let view = load(&dirs, &cli(false));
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
    let view = load(&dirs, &cli(false));
    assert_eq!(view.icon, Icon::Problem);
    assert_eq!(view.title, "Não consegui ler o machine.toml");
    assert_eq!(view.repo, None);
    assert_eq!(ids(&view), [Action::Health, Action::Panel, Action::Quit]);
}

#[test]
fn the_repo_in_the_header_never_shows_a_token() {
    let (_tmp, dirs) = configured("https://user:s3cr3t@github.com/acme/agent-config");
    let repo = load(&dirs, &cli(false)).repo.unwrap();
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

fn invalid(dirs: &Dirs) {
    pending(dirs, r#""kind":"invalid","line":1,"reason":"x""#);
}

#[test]
fn action_ids_round_trip_and_unknown_ids_are_none() {
    let all = [
        Action::Review,
        Action::Setup,
        Action::Health,
        Action::Panel,
        Action::Update,
        Action::Quit,
    ];
    for action in all {
        assert_eq!(Action::from_id(action.id()), Some(action));
    }
    let mut ids: Vec<&str> = all.iter().map(|a| a.id()).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), all.len());
    assert_eq!(Action::from_id(""), None);
    assert_eq!(Action::from_id("Quit"), None);
    assert_eq!(Action::from_id("nope"), None);
}

#[test]
fn an_invalid_agsync_yaml_wins_the_icon_over_a_newer_release() {
    let (_tmp, dirs) = configured("https://github.com/acme/agent-config");
    invalid(&dirs);
    newer(&dirs);
    let view = load(&dirs, &cli(false));
    assert_eq!(view.icon, Icon::Problem);
    assert_eq!(view.title, "agsync.yaml inválido no commit 8b41d07");
    assert_eq!(
        ids(&view),
        [Action::Health, Action::Panel, Action::Update, Action::Quit]
    );
    assert_eq!(view.newer.as_deref(), Some("999.0.0"));
}

#[test]
fn a_problem_with_machine_toml_wins_over_a_newer_release() {
    let (_tmp, dirs) = machine();
    std::fs::write(dirs.machine_file(), "repo = ").unwrap();
    newer(&dirs);
    let view = load(&dirs, &cli(false));
    assert_eq!(view.icon, Icon::Problem);
    assert_eq!(
        ids(&view),
        [Action::Health, Action::Panel, Action::Update, Action::Quit]
    );
}

#[test]
fn an_unconfigured_machine_keeps_the_setup_icon_with_a_newer_release() {
    let (_tmp, dirs) = machine();
    newer(&dirs);
    let view = load(&dirs, &cli(false));
    assert!(!view.configured);
    assert_eq!(view.icon, Icon::Pending);
    assert_eq!(
        ids(&view),
        [Action::Setup, Action::Panel, Action::Update, Action::Quit]
    );
}

#[test]
fn two_manual_installs_are_plural() {
    let (_tmp, dirs) = configured("https://github.com/acme/agent-config");
    pending(
        &dirs,
        r#""kind":"changes","agents":{"claude":{"added":[],"changed":[],"removed":[],"conflicts":["mcp a","mcp b"]}},"builds":[]"#,
    );
    let view = load(&dirs, &cli(false));
    assert_eq!(view.icon, Icon::Pending);
    assert_eq!(
        view.title,
        "2 instalações manuais com o mesmo nome (8b41d07)"
    );
}

#[test]
fn manual_installs_across_agents_are_summed() {
    let (_tmp, dirs) = configured("https://github.com/acme/agent-config");
    pending(
        &dirs,
        r#""kind":"changes","agents":{"claude":{"added":[],"changed":[],"removed":[],"conflicts":["mcp a"]},"codex":{"added":[],"changed":[],"removed":[],"conflicts":["mcp b"]}},"builds":[]"#,
    );
    assert_eq!(
        load(&dirs, &cli(false)).title,
        "2 instalações manuais com o mesmo nome (8b41d07)"
    );
}

#[test]
fn changes_with_manual_installs_count_only_the_changes() {
    let (_tmp, dirs) = configured("https://github.com/acme/agent-config");
    pending(
        &dirs,
        r#""kind":"changes","agents":{"claude":{"added":["a"],"changed":[],"removed":[],"conflicts":["mcp x","mcp y"]}},"builds":[]"#,
    );
    assert_eq!(
        load(&dirs, &cli(false)).title,
        "1 mudança pendente (8b41d07)"
    );
}

#[test]
fn removed_items_count_as_changes() {
    let (_tmp, dirs) = configured("https://github.com/acme/agent-config");
    pending(
        &dirs,
        r#""kind":"changes","agents":{"claude":{"added":[],"changed":[],"removed":["a","b"],"conflicts":[]}},"builds":[]"#,
    );
    assert_eq!(
        load(&dirs, &cli(false)).title,
        "2 mudanças pendentes (8b41d07)"
    );
}

#[test]
fn builds_alone_are_counted_as_changes() {
    let (_tmp, dirs) = configured("https://github.com/acme/agent-config");
    pending(
        &dirs,
        r#""kind":"changes","agents":{},"builds":[{"name":"a","repo":"r","sha":"s"},{"name":"b","repo":"r","sha":"s"}]"#,
    );
    assert_eq!(
        load(&dirs, &cli(false)).title,
        "2 mudanças pendentes (8b41d07)"
    );
}

#[test]
fn a_corrupt_pending_json_is_ignored() {
    let (_tmp, dirs) = configured("https://github.com/acme/agent-config");
    std::fs::write(dirs.pending_file(), "{not json").unwrap();
    let view = load(&dirs, &cli(false));
    assert_eq!(view.icon, Icon::UpToDate);
    assert_eq!(view.title, "Em dia");
    assert_eq!(ids(&view), [Action::Panel, Action::Quit]);
}

#[test]
fn an_empty_pending_json_is_ignored() {
    let (_tmp, dirs) = configured("https://github.com/acme/agent-config");
    std::fs::write(dirs.pending_file(), "").unwrap();
    assert_eq!(load(&dirs, &cli(false)).icon, Icon::UpToDate);
}

#[test]
fn a_corrupt_update_json_is_no_news() {
    let (_tmp, dirs) = configured("https://github.com/acme/agent-config");
    std::fs::write(dirs.update_file(), "garbage").unwrap();
    let view = load(&dirs, &cli(false));
    assert_eq!(view.icon, Icon::UpToDate);
    assert_eq!(view.newer, None);
    assert_eq!(ids(&view), [Action::Panel, Action::Quit]);
}

#[test]
fn an_update_json_with_an_unparsable_version_is_no_news() {
    let (_tmp, dirs) = configured("https://github.com/acme/agent-config");
    std::fs::write(
        dirs.update_file(),
        r#"{"version":"banana","notified":true}"#,
    )
    .unwrap();
    let view = load(&dirs, &cli(false));
    assert_eq!(view.icon, Icon::UpToDate);
    assert_eq!(view.newer, None);
}

#[test]
fn the_current_version_is_not_news() {
    let (_tmp, dirs) = configured("https://github.com/acme/agent-config");
    std::fs::write(
        dirs.update_file(),
        format!(r#"{{"version":"{}","notified":true}}"#, Version::current()),
    )
    .unwrap();
    let view = load(&dirs, &cli(false));
    assert_eq!(view.icon, Icon::UpToDate);
    assert_eq!(view.newer, None);
}

#[test]
fn a_corrupt_update_json_does_not_hide_pending_changes() {
    let (_tmp, dirs) = configured("https://github.com/acme/agent-config");
    three_changes(&dirs);
    std::fs::write(dirs.update_file(), "garbage").unwrap();
    let view = load(&dirs, &cli(false));
    assert_eq!(view.icon, Icon::Pending);
    assert_eq!(ids(&view), [Action::Review, Action::Panel, Action::Quit]);
}

#[test]
fn the_menu_always_ends_with_quit_and_has_one_update_item_at_most() {
    let (_tmp, dirs) = configured("https://github.com/acme/agent-config");
    three_changes(&dirs);
    newer(&dirs);
    let view = load(&dirs, &cli(false));
    assert_eq!(view.items.last().unwrap().id, Action::Quit);
    assert_eq!(view.items.last().unwrap().label, "Sair");
    assert_eq!(
        view.items.iter().filter(|i| i.id == Action::Update).count(),
        1
    );
    assert_eq!(view.items[1].label, "Abrir painel");
}

#[test]
fn the_scoop_flag_is_passed_through() {
    let (_tmp, dirs) = configured("https://github.com/acme/agent-config");
    assert!(load(&dirs, &cli(true)).scoop);
    assert!(!load(&dirs, &cli(false)).scoop);
}

#[test]
fn the_installer_flag_is_passed_through() {
    let (_tmp, dirs) = configured("https://github.com/acme/agent-config");
    let shipped = Cli {
        installer: true,
        ..cli(false)
    };
    assert!(load(&dirs, &shipped).installer);
    assert!(!load(&dirs, &cli(false)).installer);
}

#[test]
fn the_app_update_flag_is_passed_through() {
    let (_tmp, dirs) = configured("https://github.com/acme/agent-config");
    let updater = Cli {
        app_update: true,
        ..cli(false)
    };
    assert!(load(&dirs, &updater).app_update);
    assert!(!load(&dirs, &cli(false)).app_update);
}

#[test]
fn the_app_updates_itself_on_the_windows_installers_and_the_appimage_only() {
    assert!(
        updates_itself(true, true, false),
        "NSIS or MSI with the CLI"
    );
    assert!(updates_itself(false, false, true), "AppImage");
    assert!(!updates_itself(false, true, false), "deb");
    assert!(
        !updates_itself(true, false, false),
        "Windows without the app's CLI"
    );
    assert!(!updates_itself(false, false, false), "Linux built by hand");
}

#[test]
fn the_header_repo_without_credentials_keeps_host_path_and_ref() {
    let (_tmp, dirs) = configured("https://user:s3cr3t@github.com/acme/agent-config");
    let repo = load(&dirs, &cli(false)).repo.unwrap();
    assert!(repo.contains("github.com/acme/agent-config"), "{repo}");
    assert!(!repo.contains("user:"), "{repo}");
    assert!(repo.ends_with(" · main"), "{repo}");
}

#[test]
fn a_short_commit_is_shown_whole() {
    let (_tmp, dirs) = configured("https://github.com/acme/agent-config");
    std::fs::write(
        dirs.pending_file(),
        r#"{"commit":"abc","checked_at":"2026-12-01T10:00:00Z","kind":"changes","agents":{},"builds":[]}"#,
    )
    .unwrap();
    assert_eq!(
        load(&dirs, &cli(false)).title,
        "Pendências para revisar (abc)"
    );
}

fn cli(scoop: bool) -> Cli {
    Cli {
        version: Version::current(),
        scoop,
        installer: false,
        app_update: false,
    }
}

#[test]
fn the_update_is_judged_against_the_cli_next_to_the_app() {
    let (_tmp, dirs) = configured("https://github.com/acme/agent-config");
    newer(&dirs);
    let updated = Cli {
        version: Version(999, 0, 0),
        scoop: false,
        installer: false,
        app_update: false,
    };
    let view = load(&dirs, &updated);
    assert_eq!(view.current, "999.0.0");
    assert_eq!(view.newer, None);
    assert_eq!(view.icon, Icon::UpToDate);

    let older = Cli {
        version: Version(998, 1, 0),
        scoop: false,
        installer: false,
        app_update: false,
    };
    let view = load(&dirs, &older);
    assert_eq!(view.title, "agsync 999.0.0 disponível (atual 998.1.0)");
}

#[test]
fn news_from_a_commit_never_recorded_has_no_empty_parentheses() {
    let (_tmp, dirs) = configured("https://github.com/acme/agent-config");
    std::fs::write(
        dirs.pending_file(),
        r#"{"commit":"","checked_at":"2026-12-01T10:00:00Z","kind":"changes","agents":{},"builds":[]}"#,
    )
    .unwrap();
    assert_eq!(load(&dirs, &cli(false)).title, "Pendências para revisar");
}

#[test]
fn the_app_update_decision_covers_every_combination() {
    for windows in [false, true] {
        for installer in [false, true] {
            for appimage in [false, true] {
                let want = (windows && installer) || appimage;
                assert_eq!(
                    updates_itself(windows, installer, appimage),
                    want,
                    "windows={windows} installer={installer} appimage={appimage}"
                );
            }
        }
    }
}

#[test]
fn a_deb_install_never_updates_itself_and_keeps_the_installer_flag() {
    assert!(!updates_itself(false, true, false));
    let (_tmp, dirs) = configured("https://github.com/acme/agent-config");
    let deb = Cli {
        installer: true,
        app_update: updates_itself(false, true, false),
        ..cli(false)
    };
    let view = load(&dirs, &deb);
    assert!(view.installer);
    assert!(!view.app_update);
}
