//! "Iniciar com o sistema": the login entry of this user that starts the app hidden in the tray.
//! On Windows it is the value [`LOGIN_ENTRY`] in `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`,
//! never the machine's `HKLM`, even when the app runs elevated; on Linux it is
//! `~/.config/autostart/agsync.desktop`.

use std::path::Path;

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
