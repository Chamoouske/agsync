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

/// The entry exists and Windows has not turned it off in the Task Manager.
pub fn is_on(exe: &Path) -> anyhow::Result<bool> {
    Ok(entry(exe)?.is_enabled()?)
}

/// Writes the entry for `exe`, or removes it, and returns how it ended up.
pub fn set(exe: &Path, on: bool) -> anyhow::Result<bool> {
    let entry = entry(exe)?;
    if on {
        entry.enable()?;
    } else {
        entry.disable()?;
    }
    Ok(entry.is_enabled()?)
}

/// An entry that is on is written again for `exe`, so it follows the app to a new folder.
pub fn follow(exe: &Path) -> anyhow::Result<()> {
    let entry = entry(exe)?;
    if entry.is_enabled()? {
        entry.enable()?;
    }
    Ok(())
}
