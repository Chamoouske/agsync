//! Child processes of agsync: the one place that builds a [`Command`].

use std::ffi::OsStr;
use std::process::{Child, Command, ExitStatus};
use std::time::{Duration, Instant};

/// A [`Command`] for `program`. On Windows, when agsync has no console window (the
/// GUI desktop app, or a hidden background run), it carries `CREATE_NO_WINDOW`, so a
/// console child (git, agent CLIs, build shells) never opens a window; its own
/// children share that hidden console. Run from a terminal, the child shares the
/// terminal's console as before, so Ctrl+C still reaches it.
#[cfg(windows)]
pub fn command(program: impl AsRef<OsStr>) -> Command {
    use std::os::windows::process::CommandExt;
    use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;
    let mut cmd = Command::new(program);
    if !has_console_window() {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

/// Whether this process shows a console window its children can share.
#[cfg(windows)]
fn has_console_window() -> bool {
    let window = unsafe { windows_sys::Win32::System::Console::GetConsoleWindow() };
    !window.is_null()
}

/// A plain [`Command::new`]: only Windows needs a flag to keep the console hidden.
#[cfg(not(windows))]
pub fn command(program: impl AsRef<OsStr>) -> Command {
    Command::new(program)
}

/// Makes `cmd` the leader of a new process group (Unix), so [`wait_within`] can kill what it
/// started too, not only the shell. Without a group of its own the command would also stop
/// getting the Ctrl+C of the terminal: use it for commands that run under a time limit.
/// Windows needs nothing: `taskkill /T` walks the tree.
pub fn own_group(cmd: &mut Command) -> &mut Command {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    cmd
}

/// Waits for `child` for at most `limit`. `None` means time ran out: the process, and the
/// processes it started (on Unix when it was spawned through [`own_group`]), were killed and
/// reaped.
pub fn wait_within(child: &mut Child, limit: Duration) -> std::io::Result<Option<ExitStatus>> {
    let end = Instant::now() + limit;
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(Some(status));
        }
        if Instant::now() >= end {
            kill_tree(child);
            let _ = child.wait();
            return Ok(None);
        }
        std::thread::sleep(Duration::from_millis(25));
    }
}

/// Windows `kill` ends only the shim (`cmd`, `.cmd` files); `taskkill /T` ends what it ran.
#[cfg(windows)]
fn kill_tree(child: &mut Child) {
    let mut cmd = command("taskkill");
    cmd.args(["/PID", &child.id().to_string(), "/T", "/F"]);
    let _ = cmd
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
    let _ = child.kill();
}

/// SIGKILL to the whole group of `child` (`-pid`), which it leads when spawned through
/// [`own_group`]; for any other child that group does not exist and `kill` below does the job.
#[cfg(not(windows))]
fn kill_tree(child: &mut Child) {
    let mut cmd = command("kill");
    cmd.args(["-KILL", "--", &format!("-{}", child.id())]);
    let _ = cmd
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
    let _ = child.kill();
}

#[cfg(test)]
/// A command that runs for 30 s.
pub fn sleeper() -> Command {
    #[cfg(windows)]
    {
        let mut cmd = command("ping");
        cmd.args(["-n", "30", "127.0.0.1"]);
        cmd
    }
    #[cfg(not(windows))]
    {
        let mut cmd = command("sleep");
        cmd.arg("30");
        cmd
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use std::process::Stdio;

    fn sources(dir: &Path, found: &mut Vec<std::path::PathBuf>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                sources(&path, found);
            } else if path.extension().is_some_and(|e| e == "rs") {
                found.push(path);
            }
        }
    }

    #[test]
    fn every_spawn_in_core_goes_through_command() {
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files = Vec::new();
        sources(&src, &mut files);
        let needle = ["Command", "::new("].concat();
        let offenders: Vec<String> = files
            .iter()
            .filter(|f| !f.ends_with("process.rs"))
            .filter(|f| std::fs::read_to_string(f).unwrap().contains(&needle))
            .map(|f| f.strip_prefix(&src).unwrap().display().to_string())
            .collect();
        assert!(
            offenders.is_empty(),
            "spawn sem process::command: {offenders:?}"
        );
    }

    #[cfg(windows)]
    fn echo_and_exit() -> Command {
        let mut cmd = command("cmd");
        cmd.args(["/D", "/C", "echo out& echo err 1>&2& exit 3"]);
        cmd
    }

    #[cfg(not(windows))]
    fn echo_and_exit() -> Command {
        let mut cmd = command("sh");
        cmd.args(["-c", "echo out; echo err 1>&2; exit 3"]);
        cmd
    }

    #[test]
    fn wait_within_kills_a_process_that_outlives_the_limit() {
        let start = Instant::now();
        let mut child = sleeper().stdin(Stdio::null()).spawn().unwrap();
        let done = wait_within(&mut child, Duration::from_millis(300)).unwrap();
        assert!(done.is_none());
        assert!(start.elapsed() < Duration::from_secs(10));
        assert!(child.try_wait().unwrap().is_some(), "not reaped");
    }

    #[test]
    fn wait_within_returns_the_status_of_a_process_that_ends_in_time() {
        let mut child = echo_and_exit().stdin(Stdio::null()).spawn().unwrap();
        let done = wait_within(&mut child, Duration::from_secs(20)).unwrap();
        assert_eq!(done.and_then(|s| s.code()), Some(3));
    }

    #[test]
    fn output_and_exit_code_are_kept() {
        let out = echo_and_exit().stdin(Stdio::null()).output().unwrap();
        assert_eq!(out.status.code(), Some(3));
        assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "out");
        assert_eq!(String::from_utf8_lossy(&out.stderr).trim(), "err");
    }
}
