//! Starts the MCP child on the wrapper's own stdin, stdout and stderr.

use std::path::{Path, PathBuf};
use std::process::Command;

/// The program as the agent would find it: a bare name goes through `PATH` (and `PATHEXT`
/// on Windows, so `npx` finds `npx.cmd`); a path stays as given.
pub fn program(name: &str) -> PathBuf {
    let bare = Path::new(name).components().count() == 1;
    let found = if bare { crate::which::find(name) } else { None };
    found.unwrap_or_else(|| PathBuf::from(name))
}

/// Replaces this process with `cmd`; only returns when it could not start.
#[cfg(unix)]
pub fn start(mut cmd: Command) -> anyhow::Result<i32> {
    use std::os::unix::process::CommandExt;
    let program = cmd.get_program().to_string_lossy().to_string();
    let e = cmd.exec();
    Err(anyhow::anyhow!("iniciar {program}: {e}"))
}

/// Runs `cmd` in a job that dies with this process and returns its exit code.
#[cfg(windows)]
pub fn start(mut cmd: Command) -> anyhow::Result<i32> {
    let program = cmd.get_program().to_string_lossy().to_string();
    let mut child = cmd
        .spawn()
        .map_err(|e| anyhow::anyhow!("iniciar {program}: {e}"))?;
    let job = super::job::kill_on_close(&child);
    if let Err(e) = &job {
        crate::say::err!("aviso: {program} não vai morrer junto com o mcp-run (Job Object: {e})");
    }
    let status = child.wait()?;
    drop(job);
    Ok(status.code().unwrap_or(1))
}
