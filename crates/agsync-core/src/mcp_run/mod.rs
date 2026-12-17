//! `agsync mcp-run`: starts a stdio MCP server with the secrets it declares in its environment.

use std::process::Stdio;

use crate::paths::Dirs;
use crate::secret::{self, Secrets};

pub mod applied;
pub mod env;
#[cfg(windows)]
pub mod job;
pub mod start;

/// Starts `command` (program and args) with the `env` the MCP `name` declares in the applied
/// `agsync.yaml`, its `${VAR}` resolved from the process environment, then `secrets.env`. The
/// child talks over this process's stdin, stdout and stderr. Returns the child's exit code;
/// fails before starting it when the MCP is unknown or a variable is missing.
pub fn run(name: &str, command: &[String]) -> anyhow::Result<i32> {
    let Some((program, args)) = command.split_first() else {
        anyhow::bail!("falta o comando do MCP: agsync mcp-run {name} -- <comando> [args...]");
    };
    let dirs = Dirs::from_env()?;
    let manifest = applied::manifest(&dirs)?;
    let secrets = Secrets::load(&secret::file_path(&dirs.config))?;
    let vars = env::child_env(&manifest, name, &secrets)?;
    let mut cmd = crate::process::command(start::program(program));
    cmd.args(args)
        .envs(&vars)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit());
    start::start(cmd)
}
