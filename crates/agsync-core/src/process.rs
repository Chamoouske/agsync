//! Child processes of agsync: the one place that builds a [`Command`].

use std::ffi::OsStr;
use std::process::Command;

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
    fn output_and_exit_code_are_kept() {
        let out = echo_and_exit().stdin(Stdio::null()).output().unwrap();
        assert_eq!(out.status.code(), Some(3));
        assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "out");
        assert_eq!(String::from_utf8_lossy(&out.stderr).trim(), "err");
    }
}
