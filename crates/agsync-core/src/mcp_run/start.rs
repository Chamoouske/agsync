//! Starts the MCP child on the wrapper's own stdin, stdout and stderr.

use std::path::{Path, PathBuf};
use std::process::Command;

/// The program as the agent would find it: a bare name goes through `PATH` (and `PATHEXT`
/// on Windows, so `npx` finds `npx.cmd`); a path stays as given. A hit through a relative
/// `PATH` entry such as `.` is ignored, so the current folder never supplies the server.
pub fn program(name: &str) -> PathBuf {
    let bare = Path::new(name).components().count() == 1;
    let found = if bare { crate::which::find(name) } else { None };
    let absolute = found.filter(|exe| exe.is_absolute());
    absolute.unwrap_or_else(|| PathBuf::from(name))
}

/// Replaces this process with `cmd`; only returns when it could not start.
#[cfg(unix)]
pub fn start(mut cmd: Command) -> anyhow::Result<i32> {
    use std::os::unix::process::CommandExt;
    let program = cmd.get_program().to_string_lossy().to_string();
    let e = cmd.exec();
    Err(anyhow::anyhow!("iniciar {program}: {e}"))
}

/// Runs `cmd` in a job that dies with this process and returns its exit code. Ctrl+C and
/// Ctrl+Break reach the child, which shares the console, and it decides when to exit.
#[cfg(windows)]
pub fn start(mut cmd: Command) -> anyhow::Result<i32> {
    let program = cmd.get_program().to_string_lossy().to_string();
    if let Err(e) = super::job::tie_children_to_this_process() {
        crate::say::err!("aviso: {program} não vai morrer junto com o mcp-run (Job Object: {e})");
    }
    leave_console_events_to_the_child();
    let mut child = cmd
        .spawn()
        .map_err(|e| anyhow::anyhow!("iniciar {program}: {e}"))?;
    let status = child.wait()?;
    Ok(status.code().unwrap_or(1))
}

/// Keeps Ctrl+C and Ctrl+Break from ending this process; the handler is not inherited.
#[cfg(windows)]
fn leave_console_events_to_the_child() {
    use windows_sys::Win32::System::Console::SetConsoleCtrlHandler;
    /// # Safety
    /// Only the console calls this, with a console event code; the body touches no memory.
    unsafe extern "system" fn handled(_event: u32) -> windows_sys::core::BOOL {
        1
    }
    // SAFETY: `handled` has the signature the console expects and touches no memory.
    unsafe { SetConsoleCtrlHandler(Some(handled), 1) };
}
