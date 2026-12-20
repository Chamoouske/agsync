//! Running an agent CLI: one blocking call at a time, stdin closed, a limit on the time.

use std::io::Read;
use std::process::{Command, ExitStatus, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use anyhow::Context;

/// Time for one MCP call or other quick call of an agent CLI.
const QUICK_LIMIT: Duration = Duration::from_secs(2 * 60);

/// Time for a plugin call that downloads (install, update, marketplace add).
const PLUGIN_LIMIT: Duration = Duration::from_secs(10 * 60);

/// How long after the CLI ends its output is still collected.
const PIPE_GRACE: Duration = Duration::from_secs(5);

struct Captured {
    status: ExitStatus,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
}

/// The limit for `cmd`: long for a `plugin` call that is not a listing.
fn limit_for(cmd: &Command) -> Duration {
    let args: Vec<_> = cmd.get_args().map(|a| a.to_string_lossy()).collect();
    let has = |word: &str| args.iter().any(|a| a == word);
    if has("plugin") && !has("list") && !has("--help") {
        PLUGIN_LIMIT
    } else {
        QUICK_LIMIT
    }
}

/// Runs `cmd` to the end or to `limit`. A CLI that does not end is killed, and the error
/// names `what` (never the arguments, which may hold secrets) and how long it waited.
fn capture(mut cmd: Command, what: &str, limit: Duration) -> anyhow::Result<Captured> {
    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .with_context(|| format!("executar {what}"))?;
    let out = collect(child.stdout.take());
    let err = collect(child.stderr.take());
    let status = crate::process::wait_within(&mut child, limit)
        .with_context(|| format!("executar {what}"))?;
    let Some(status) = status else {
        anyhow::bail!(
            "{what} não terminou em {} e foi encerrado; rode o comando no terminal para ver \
             onde ele espera (login, rede ou atualização)",
            minutes(limit)
        );
    };
    Ok(Captured {
        status,
        stdout: out.recv_timeout(PIPE_GRACE).unwrap_or_default(),
        stderr: err.recv_timeout(PIPE_GRACE).unwrap_or_default(),
    })
}

fn minutes(limit: Duration) -> String {
    match limit.as_secs() {
        s if s >= 60 && s % 60 == 0 => format!("{} min", s / 60),
        s => format!("{s} s"),
    }
}

/// Reads `pipe` to its end on a thread of its own.
fn collect(pipe: Option<impl Read + Send + 'static>) -> mpsc::Receiver<Vec<u8>> {
    let (done, wait) = mpsc::channel();
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        if let Some(mut pipe) = pipe {
            let _ = pipe.read_to_end(&mut bytes);
        }
        let _ = done.send(bytes);
    });
    wait
}

/// Runs `cmd` and waits for it. On failure the error names `what` and the exit code;
/// the CLI output is only included when `show_output` is set, because arguments and
/// echoes may hold secret values.
pub fn run(cmd: Command, what: &str, show_output: bool) -> anyhow::Result<()> {
    let limit = limit_for(&cmd);
    run_within(cmd, what, show_output, limit)
}

fn run_within(cmd: Command, what: &str, show_output: bool, limit: Duration) -> anyhow::Result<()> {
    let out = capture(cmd, what, limit)?;
    if out.status.success() {
        return Ok(());
    }
    let code = out.status.code().unwrap_or(-1);
    if !show_output {
        anyhow::bail!("{what} falhou (exit {code})");
    }
    let text = format!(
        "{} {}",
        String::from_utf8_lossy(&out.stdout).trim(),
        String::from_utf8_lossy(&out.stderr).trim()
    );
    anyhow::bail!("{what} falhou (exit {code}): {}", text.trim());
}

/// Runs `cmd` and returns its stdout. Errors carry the exit code and stderr.
pub fn output(cmd: Command, what: &str) -> anyhow::Result<String> {
    let limit = limit_for(&cmd);
    let out = capture(cmd, what, limit)?;
    if out.status.success() {
        return Ok(String::from_utf8_lossy(&out.stdout).into_owned());
    }
    let code = out.status.code().unwrap_or(-1);
    let text = format!(
        "{} {}",
        String::from_utf8_lossy(&out.stdout).trim(),
        String::from_utf8_lossy(&out.stderr).trim()
    );
    anyhow::bail!("{what} falhou (exit {code}): {}", text.trim());
}

/// Runs `cmd` and parses its whole stdout as JSON.
pub fn json<T: serde::de::DeserializeOwned>(cmd: Command, what: &str) -> anyhow::Result<T> {
    let text = output(cmd, what)?;
    serde_json::from_str(text.trim()).with_context(|| format!("{what}: JSON inválido"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::process::command;

    #[test]
    fn plugin_calls_that_download_get_the_long_limit() {
        let with = |args: &[&str]| {
            let mut cmd = command("x");
            cmd.args(args);
            limit_for(&cmd)
        };
        assert_eq!(with(&["plugin", "install", "p@m"]), PLUGIN_LIMIT);
        assert_eq!(with(&["plugin", "marketplace", "add", "u"]), PLUGIN_LIMIT);
        assert_eq!(with(&["plugin", "list", "--json"]), QUICK_LIMIT);
        assert_eq!(with(&["mcp", "add-json", "n", "{}"]), QUICK_LIMIT);
    }

    #[test]
    fn a_cli_that_does_not_end_is_killed_and_the_error_names_it() {
        let start = std::time::Instant::now();
        let e = run_within(
            crate::process::sleeper(),
            "claude mcp add-json",
            false,
            Duration::from_millis(300),
        )
        .unwrap_err();
        let text = format!("{e:#}");
        assert!(
            text.contains("claude mcp add-json não terminou em"),
            "{text}"
        );
        assert!(text.contains("encerrado"), "{text}");
        assert!(start.elapsed() < Duration::from_secs(10));
    }

    #[test]
    fn a_cli_that_ends_in_time_keeps_its_exit_and_output() {
        let mut cmd = command(if cfg!(windows) { "cmd" } else { "sh" });
        cmd.args(if cfg!(windows) {
            ["/D", "/C", "echo oops& exit 4"]
        } else {
            ["-c", "echo oops; exit 4", ""]
        });
        let e = run_within(cmd, "x", true, Duration::from_secs(20)).unwrap_err();
        assert!(format!("{e:#}").contains("exit 4): oops"), "{e:#}");
    }
}
