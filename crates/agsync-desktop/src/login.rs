//! "Iniciar com o sistema": the login entry of this user that starts the app hidden in the tray.
//! On Windows it is the value [`LOGIN_ENTRY`] in `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`,
//! never the machine's `HKLM`, even when the app runs elevated; on Linux it is
//! `~/.config/autostart/agsync.desktop`.

use std::path::{Path, PathBuf};

use anyhow::Context;
use auto_launch::{AutoLaunch, AutoLaunchBuilder, WindowsEnableMode};

use crate::startup::{LOGIN_ENTRY, MINIMIZED};

fn entry(exe: &Path) -> anyhow::Result<AutoLaunch> {
    let path = exe
        .to_str()
        .with_context(|| format!("caminho do app não é UTF-8: {}", exe.display()))?;
    let entry = AutoLaunchBuilder::new()
        .set_app_name(LOGIN_ENTRY)
        .set_app_path(path)
        .set_args(&[MINIMIZED])
        .set_windows_enable_mode(WindowsEnableMode::CurrentUser)
        .build()?;
    Ok(entry)
}

/// The path the login entry runs. For an app Scoop installed in `apps\agsync\<version>`, the
/// same file under `apps\agsync\current`, which Scoop points at each new version: the entry
/// keeps working after `scoop update agsync` and the folder of the old version can go.
pub fn stable_exe(exe: &Path) -> PathBuf {
    let text = exe.to_string_lossy();
    let parts: Vec<&str> = text.split(['\\', '/']).collect();
    let n = parts.len();
    let in_scoop_apps = n >= 4
        && parts[n - 4].eq_ignore_ascii_case("apps")
        && parts[n - 3].eq_ignore_ascii_case("agsync");
    if !in_scoop_apps || !agsync_core::self_update::installed_by_scoop(exe) {
        return exe.to_path_buf();
    }
    let (version, file) = (parts[n - 2], parts[n - 1]);
    let start = text.len() - file.len() - 1 - version.len();
    let end = start + version.len();
    PathBuf::from(format!("{}current{}", &text[..start], &text[end..]))
}

/// The path the login entry runs for the app at `exe`: its [`stable_exe`] when that file
/// exists, else `exe` itself (Scoop with `no_junction` has no `current` folder).
pub fn login_exe(exe: &Path) -> PathBuf {
    let stable = stable_exe(exe);
    if stable.is_file() {
        return stable;
    }
    exe.to_path_buf()
}

/// The entry exists and neither Windows (Task Manager) nor the Linux desktop turned it off.
pub fn is_on(exe: &Path) -> anyhow::Result<bool> {
    Ok(entry(exe)?.is_enabled()? && !desktop_turned_off()?)
}

/// Writes the entry for `exe`, or removes it, and returns how it ended up.
pub fn set(exe: &Path, on: bool) -> anyhow::Result<bool> {
    let entry = entry(exe)?;
    if on {
        entry.enable()?;
    } else {
        entry.disable()?;
    }
    is_on(exe)
}

/// The desktop has not turned the entry off: KDE writes `Hidden=true`, GNOME
/// `X-GNOME-Autostart-enabled=false`.
#[cfg(any(target_os = "linux", test))]
pub fn desktop_entry_on(text: &str) -> bool {
    !text.lines().any(|line| {
        let Some((key, value)) = line.split_once('=') else {
            return false;
        };
        let (key, value) = (key.trim(), value.trim());
        (key == "Hidden" && value == "true")
            || (key == "X-GNOME-Autostart-enabled" && value == "false")
    })
}

#[cfg(target_os = "linux")]
fn desktop_turned_off() -> anyhow::Result<bool> {
    let file = agsync_core::paths::home()?
        .join(".config/autostart")
        .join(format!("{LOGIN_ENTRY}.desktop"));
    match std::fs::read_to_string(&file) {
        Ok(text) => Ok(!desktop_entry_on(&text)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e).with_context(|| format!("ler {}", file.display())),
    }
}

#[cfg(not(target_os = "linux"))]
fn desktop_turned_off() -> anyhow::Result<bool> {
    Ok(false)
}

#[cfg(test)]
mod tests;
