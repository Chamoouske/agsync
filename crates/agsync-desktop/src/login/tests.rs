use std::path::Path;

use super::{desktop_entry_on, stable_exe};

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
