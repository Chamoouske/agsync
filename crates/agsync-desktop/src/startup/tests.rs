use super::{LOGIN_ENTRY, MINIMIZED, minimized, show_window_at_start};

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|a| a.to_string()).collect()
}

#[test]
fn the_login_start_asks_for_the_tray_with_its_flag() {
    assert_eq!(MINIMIZED, "--minimized");
    assert!(minimized(&args(&["agsync-desktop", "--minimized"])));
}

#[test]
fn a_start_by_the_user_has_no_flag() {
    assert!(!minimized(&args(&["agsync-desktop"])));
    assert!(!minimized(&args(&[])));
    assert!(!minimized(&args(&["agsync-desktop", "--minimizedx"])));
}

#[test]
fn the_window_shows_at_start_unless_the_login_started_it_with_a_tray() {
    assert!(show_window_at_start(false, true));
    assert!(show_window_at_start(false, false));
    assert!(!show_window_at_start(true, true));
}

#[test]
fn without_a_tray_the_login_start_still_shows_the_window() {
    assert!(show_window_at_start(true, false));
}

#[test]
fn the_flag_counts_wherever_it_comes_among_the_arguments() {
    assert!(minimized(&args(&["--minimized", "agsync-desktop"])));
    assert!(minimized(&args(&[
        "agsync-desktop",
        "--other",
        "--minimized",
        "x"
    ])));
}

#[test]
fn the_flag_must_match_exactly() {
    assert!(!minimized(&args(&["agsync-desktop", "--Minimized"])));
    assert!(!minimized(&args(&["agsync-desktop", "-minimized"])));
    assert!(!minimized(&args(&["agsync-desktop", "--minimized=true"])));
    assert!(!minimized(&args(&["agsync-desktop", " --minimized"])));
    assert!(!minimized(&args(&["agsync-desktop", ""])));
}

#[test]
fn only_the_login_start_with_a_tray_hides_the_window() {
    for (minimized, in_tray, shows) in [
        (false, false, true),
        (false, true, true),
        (true, false, true),
        (true, true, false),
    ] {
        assert_eq!(
            show_window_at_start(minimized, in_tray),
            shows,
            "minimized={minimized} in_tray={in_tray}"
        );
    }
}

#[test]
fn a_second_launch_by_the_login_flag_is_ignored_and_one_by_the_user_is_not() {
    assert!(minimized(&args(&["agsync-desktop", MINIMIZED])));
    assert!(!minimized(&args(&["agsync-desktop"])));
}

#[test]
fn the_main_window_is_declared_hidden_so_the_login_start_never_flashes_it() {
    let conf = include_str!("../../tauri.conf.json");
    let window = conf
        .lines()
        .find(|line| line.contains(r#""label": "main""#))
        .expect("the main window is declared");
    assert!(window.contains(r#""visible": false"#));
}

#[test]
fn the_windows_uninstaller_removes_the_login_value_the_plugin_writes() {
    let hooks = include_str!("../../windows/installer-hooks.nsh");
    assert!(hooks.contains(&format!(
        r#"DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "{LOGIN_ENTRY}""#
    )));
}

#[test]
fn the_linux_package_tells_where_the_login_entry_stays() {
    let prerm = include_str!("../../linux/prerm.sh");
    assert!(prerm.contains(&format!("~/.config/autostart/{LOGIN_ENTRY}.desktop")));
}
