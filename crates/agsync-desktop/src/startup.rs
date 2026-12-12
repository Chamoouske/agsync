//! How the app starts: by the user, with the window, or by the login, hidden in the tray.

/// The argument the login entry of "Iniciar com o sistema" starts the app with.
pub const MINIMIZED: &str = "--minimized";

/// The name of the login entry: the value in `HKCU\...\CurrentVersion\Run` on Windows and
/// `~/.config/autostart/<name>.desktop` on Linux. The NSIS uninstall and the deb `prerm` name it too.
pub const LOGIN_ENTRY: &str = "agsync";

/// The app was started by the login entry, which asks to stay in the tray.
pub fn minimized(args: &[String]) -> bool {
    args.iter().any(|arg| arg == MINIMIZED)
}

/// The window shows at start, except when the login started the app and the tray is up to hold it.
pub fn show_window_at_start(minimized: bool, in_tray: bool) -> bool {
    !(minimized && in_tray)
}

#[cfg(test)]
mod tests;
