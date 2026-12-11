use super::desktop_entry_on;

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
