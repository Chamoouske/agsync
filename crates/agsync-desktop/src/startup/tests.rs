use super::{MINIMIZED, minimized, show_window_at_start};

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
