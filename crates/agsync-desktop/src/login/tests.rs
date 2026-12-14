use std::path::Path;

use agsync_core::tmp::TempDir;

use super::{desktop_entry_on, login_exe, stable_exe};

const WRITTEN: &str = "[Desktop Entry]\nType=Application\nVersion=1.0\nName=agsync\nComment=agsync startup script\nExec=/usr/bin/agsync-desktop --minimized\nStartupNotify=false\nTerminal=false";

#[test]
fn the_entry_the_app_writes_is_on() {
    assert!(desktop_entry_on(WRITTEN));
}

#[test]
fn kde_turns_it_off_with_hidden() {
    assert!(!desktop_entry_on(&format!("{WRITTEN}\nHidden=true")));
    assert!(desktop_entry_on(&format!("{WRITTEN}\nHidden=false")));
}

#[test]
fn gnome_turns_it_off_with_its_own_key() {
    assert!(!desktop_entry_on(&format!(
        "{WRITTEN}\nX-GNOME-Autostart-enabled=false"
    )));
    assert!(desktop_entry_on(&format!(
        "{WRITTEN}\nX-GNOME-Autostart-enabled=true"
    )));
}

#[test]
fn spaces_around_the_equal_sign_and_crlf_still_count() {
    assert!(!desktop_entry_on("[Desktop Entry]\r\nHidden = true\r\n"));
}

#[test]
fn a_scoop_app_starts_from_the_current_folder_not_its_version() {
    let exe = Path::new(r"C:\Users\u\scoop\apps\agsync\0.23.0\agsync-desktop.exe");
    assert_eq!(
        stable_exe(exe),
        Path::new(r"C:\Users\u\scoop\apps\agsync\current\agsync-desktop.exe")
    );
}

#[test]
fn a_scoop_app_already_under_current_keeps_its_path() {
    let exe = Path::new(r"C:\Users\u\Scoop\Apps\agsync\current\agsync-desktop.exe");
    assert_eq!(stable_exe(exe), exe);
}

#[test]
fn an_app_outside_scoop_keeps_its_path() {
    for path in [
        r"C:\Users\u\AppData\Local\Programs\agsync\agsync-desktop.exe",
        r"C:\Program Files\apps\agsync\0.23.0\agsync-desktop.exe",
        "/usr/bin/agsync-desktop",
    ] {
        assert_eq!(stable_exe(Path::new(path)), Path::new(path));
    }
}

#[test]
fn a_scoop_app_with_forward_slashes_is_rewritten_to_current_with_the_same_slashes() {
    let exe = Path::new("C:/Users/u/scoop/apps/agsync/0.23.0/agsync-desktop.exe");
    assert_eq!(
        stable_exe(exe),
        Path::new("C:/Users/u/scoop/apps/agsync/current/agsync-desktop.exe")
    );
}

#[test]
fn a_scoop_app_is_matched_ignoring_case_and_keeps_the_rest_of_the_path() {
    let exe = Path::new(r"C:\Users\u\Scoop\APPS\AgSync\1.2.3-rc.1\agsync-desktop.exe");
    assert_eq!(
        stable_exe(exe),
        Path::new(r"C:\Users\u\Scoop\APPS\AgSync\current\agsync-desktop.exe")
    );
}

#[test]
fn only_the_version_folder_is_replaced() {
    let exe = Path::new(r"C:\scoop\apps\agsync\apps\agsync\0.1.0\agsync-desktop.exe");
    assert_eq!(
        stable_exe(exe),
        Path::new(r"C:\scoop\apps\agsync\apps\agsync\current\agsync-desktop.exe")
    );
}

#[test]
fn another_scoop_app_or_a_too_short_path_keeps_its_path() {
    for path in [
        r"C:\Users\u\scoop\apps\other\0.23.0\agsync-desktop.exe",
        r"C:\Users\u\scoop\apps\agsync\agsync-desktop.exe",
        r"apps\agsync\0.23.0",
        r"agsync-desktop.exe",
        "",
    ] {
        assert_eq!(stable_exe(Path::new(path)), Path::new(path), "{path}");
    }
}

#[test]
fn a_scoop_app_deeper_than_the_version_folder_keeps_its_path() {
    let exe = Path::new(r"C:\Users\u\scoop\apps\agsync\0.23.0\bin\agsync-desktop.exe");
    assert_eq!(stable_exe(exe), exe);
}

fn scoop_app(with_current: bool) -> (TempDir, std::path::PathBuf) {
    let tmp = TempDir::new("login-exe").unwrap();
    let app = tmp.path().join("scoop").join("apps").join("agsync");
    let version = app.join("1.2.3");
    std::fs::create_dir_all(&version).unwrap();
    std::fs::write(version.join("agsync-desktop.exe"), "app").unwrap();
    if with_current {
        std::fs::create_dir_all(app.join("current")).unwrap();
        std::fs::write(app.join("current").join("agsync-desktop.exe"), "app").unwrap();
    }
    (tmp, version.join("agsync-desktop.exe"))
}

#[test]
fn the_login_entry_runs_the_scoop_current_folder_when_it_has_the_app() {
    let (_tmp, exe) = scoop_app(true);
    assert_eq!(login_exe(&exe), stable_exe(&exe));
    assert_ne!(login_exe(&exe), exe);
}

#[test]
fn without_a_current_folder_the_login_entry_keeps_the_running_app() {
    let (_tmp, exe) = scoop_app(false);
    assert_eq!(login_exe(&exe), exe);
}
