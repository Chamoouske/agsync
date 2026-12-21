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
    // SAFETY: GetConsoleWindow takes no arguments and has no preconditions.
    let window = unsafe { windows_sys::Win32::System::Console::GetConsoleWindow() };
    !window.is_null()
}

/// A plain [`Command::new`]: only Windows needs a flag to keep the console hidden.
#[cfg(not(windows))]
pub fn command(program: impl AsRef<OsStr>) -> Command {
    Command::new(program)
}

/// Waits for `child` for at most `limit`. `None` means time ran out: the process, and the
/// processes it started, were killed and reaped.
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

/// SIGKILL to `child` and every process it started, all in one `kill` so none is left to
/// start more. The child stays in the terminal's process group (Ctrl+C still reaches it), so
/// the tree is listed with `ps` rather than killed as a group. Without `ps`: only `child`.
#[cfg(not(windows))]
fn kill_tree(child: &mut Child) {
    use std::process::Stdio;
    let mut pids = vec![child.id()];
    let mut ps = command("ps");
    ps.args(["-A", "-o", "pid=,ppid="])
        .stdin(Stdio::null())
        .stderr(Stdio::null());
    if let Ok(out) = ps.output() {
        pids = tree_of(&String::from_utf8_lossy(&out.stdout), child.id());
    }
    let mut kill = command("kill");
    kill.args(["-KILL", "--"])
        .args(pids.iter().map(u32::to_string));
    let _ = kill
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    let _ = child.kill();
}

/// `root` and all its descendants, from the `pid ppid` lines of `ps -A -o pid=,ppid=`.
#[cfg(not(windows))]
fn tree_of(ps: &str, root: u32) -> Vec<u32> {
    let pairs: Vec<(u32, u32)> = ps
        .lines()
        .filter_map(|line| {
            let mut cols = line.split_whitespace().map(|c| c.parse::<u32>());
            Some((cols.next()?.ok()?, cols.next()?.ok()?))
        })
        .collect();
    let mut tree = vec![root];
    let mut next = 0;
    while next < tree.len() {
        let parent = tree[next];
        next += 1;
        for &(pid, ppid) in &pairs {
            if ppid == parent && !tree.contains(&pid) {
                tree.push(pid);
            }
        }
    }
    tree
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

    #[cfg(not(windows))]
    #[test]
    fn tree_of_takes_the_root_and_every_descendant_and_nothing_else() {
        let ps = "  1     0\n 10     1\n 11    10\n 12    11\n 13    10\n 20     1\n x y\n 30\n";
        let mut tree = tree_of(ps, 10);
        tree.sort_unstable();
        assert_eq!(tree, [10, 11, 12, 13]);
        assert_eq!(tree_of(ps, 99), [99], "an unlisted root is still killed");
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
