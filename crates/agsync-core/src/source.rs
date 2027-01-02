//! Git sources: shallow checkouts cached by commit, and the build commands that run in them.
//! An MCP with a source has `<data>/sources/<name>/<sha>/`; the skills of one repo share
//! `<data>/sources/_skills/<key of the url>/<sha>/`, whatever their names.

use std::fs::File;
use std::io::{BufRead, BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::Context;

use crate::git;
use crate::secret::Redactor;

/// Written in the checkout root only after every build command succeeded.
/// Holds a hash of the commands, so changed commands mean a new build.
pub const BUILT_MARK: &str = ".agsync-built";

/// Where the checkout of the MCP `name` at `sha` lives.
pub fn checkout_dir(sources_root: &Path, name: &str, sha: &str) -> PathBuf {
    sources_root.join(name).join(sha)
}

/// The folder of `sources/` that holds the skill checkouts. It is no name an MCP may have: see
/// `manifest::validate_mcp`.
pub const SKILLS_DIR: &str = "_skills";

/// Where the checkout of the repo `url` at `sha` lives for its skills: one for all the skills
/// of that repo and commit, each one a sub-folder of it.
pub fn skills_checkout_dir(sources_root: &Path, url: &str, sha: &str) -> PathBuf {
    let key = &crate::hash::hash_bytes(url.as_bytes())[..16];
    sources_root.join(SKILLS_DIR).join(key).join(sha)
}

/// True if `commands` already ran in `dir` with success.
pub fn is_built(dir: &Path, commands: &[String]) -> bool {
    let mark = dir.join(BUILT_MARK);
    // The repo may ship the name: a link is no mark of ours, and reading it may never end.
    mark.symlink_metadata().is_ok_and(|found| found.is_file())
        && std::fs::read_to_string(&mark).is_ok_and(|text| text == build_id(commands))
}

fn build_id(commands: &[String]) -> String {
    let joined = commands.join("\n");
    format!("{}\n", crate::hash::hash_bytes(joined.as_bytes()))
}

/// Checks out `sha` into `dir` unless it is already there. Uses a `.tmp` sibling and a
/// rename, so a half-done checkout is never taken for a complete one.
pub fn ensure_checkout(url: &str, git_ref: &str, sha: &str, dir: &Path) -> anyhow::Result<()> {
    if !dir.is_dir() {
        checkout(url, git_ref, sha, dir)?;
        crate::own::give_tree(dir);
    }
    Ok(())
}

/// [`ensure_checkout`] without giving the tree away: a build runs `git` in it, which refuses, as
/// root, a folder that is not root's.
fn checkout(url: &str, git_ref: &str, sha: &str, dir: &Path) -> anyhow::Result<()> {
    if dir.is_dir() {
        return Ok(());
    }
    let tmp = dir.with_extension("tmp");
    if tmp.exists() {
        crate::own::discard(&tmp).with_context(|| format!("limpar {}", tmp.display()))?;
    }
    if let Some(parent) = tmp.parent() {
        crate::own::create_dir_all(parent)?;
    }
    git::checkout(url, git_ref, sha, &tmp)?;
    std::fs::rename(&tmp, dir).with_context(|| format!("renomear para {}", dir.display()))
}

/// Names in `requires` not found in `PATH`; one found only in Windows (WSL interop)
/// says so.
pub fn missing_requires(requires: &[String]) -> Vec<String> {
    requires
        .iter()
        .filter(|name| crate::which::find(name).is_none())
        .map(|name| match crate::which::foreign(name) {
            Some(_) => format!("{name} (achado só no Windows, interop, ignorado)"),
            None => name.clone(),
        })
        .collect()
}

/// One MCP build to run before apply writes the entry.
#[derive(Debug, Clone)]
pub struct BuildJob {
    pub name: String,
    pub repo: String,
    pub git_ref: String,
    pub sha: String,
    pub commands: Vec<String>,
    pub dir: PathBuf,
}

impl BuildJob {
    /// Fresh checkout (an unbuilt leftover is deleted first), then every command in order.
    /// Output goes to a new log in `logs`; on failure the error names that log.
    pub fn run(&self, logs: &Path) -> anyhow::Result<()> {
        // `<sources>/<name>/<sha>`: the leftover below is deleted.
        if let Some(sources) = self.dir.ancestors().nth(2) {
            crate::own::check_folder(sources)?;
        }
        if self.dir.is_dir() && !is_built(&self.dir, &self.commands) {
            crate::own::discard(&self.dir)
                .with_context(|| format!("limpar checkout {}", self.dir.display()))?;
        }
        checkout(&self.repo, &self.git_ref, &self.sha, &self.dir)?;
        let log = log_path(logs, &self.name, &self.sha);
        let built = build(&self.dir, &self.commands, &log);
        // What the commands wrote, whether they passed or not.
        crate::own::give_tree(&self.dir);
        built
    }
}

/// Runs `commands` in `dir` with the user's environment, then writes [`BUILT_MARK`].
///
/// What a command prints goes to `log` line by line, through [`redact`]: a build may print the
/// secrets of the environment it runs in, and the log stays on disk. A secret that a command
/// splits over two lines is not recognised.
pub fn build(dir: &Path, commands: &[String], log: &Path) -> anyhow::Result<()> {
    build_within(dir, commands, log, BUILD_LIMIT)
}

/// How long each build command may run before it is killed.
const BUILD_LIMIT: Duration = Duration::from_secs(10 * 60);

fn build_within(
    dir: &Path,
    commands: &[String],
    log: &Path,
    limit: Duration,
) -> anyhow::Result<()> {
    if let Some(parent) = log.parent() {
        crate::own::check_folder(parent)?;
        crate::own::create_dir_all(parent)?;
    }
    // The name is new on every build: what is already there, a link included, is not written.
    let file = File::create_new(log).with_context(|| format!("criar log {}", log.display()))?;
    crate::own::give(log);
    let out = Arc::new(BuildLog {
        file: Mutex::new(BufWriter::new(file)),
        redactor: Redactor::new(&[]),
    });
    for command in commands {
        // The log is flushed after every command, whether it passed, failed or timed out.
        let result = run_command(dir, command, log, limit, &out);
        out.flush()
            .with_context(|| format!("gravar log {}", log.display()))?;
        result?;
    }
    // Renamed into place: a link the repo ships is replaced, its target never written.
    crate::atomic::write_atomic(&dir.join(BUILT_MARK), build_id(commands).as_bytes())
        .with_context(|| format!("marcar build em {}", dir.display()))
}

fn run_command(
    dir: &Path,
    command: &str,
    log: &Path,
    limit: Duration,
    out: &Arc<BuildLog>,
) -> anyhow::Result<()> {
    {
        write_line(out, &format!("$ {command}"))?;
        let mut child = shell(command)
            .current_dir(dir)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .with_context(|| format!("executar '{command}'"))?;
        let copies = [
            copy_redacted(child.stdout.take(), out),
            copy_redacted(child.stderr.take(), out),
        ];
        let status = crate::process::wait_within(&mut child, limit)
            .with_context(|| format!("executar '{command}'"))?;
        for done in copies {
            // A process the command left running keeps the pipe open: do not wait for it.
            let _ = done.recv_timeout(PIPE_GRACE);
        }
        let Some(status) = status else {
            write_line(out, "tempo esgotado")?;
            anyhow::bail!(
                "build passou de {} s em '{command}' e foi encerrado; log: {}",
                limit.as_secs(),
                log.display()
            );
        };
        if !status.success() {
            let code = status.code().unwrap_or(-1);
            write_line(out, &format!("exit {code}"))?;
            anyhow::bail!(
                "build falhou em '{command}' (exit {code}); log: {}",
                log.display()
            );
        }
    }
    Ok(())
}

/// How long after a command ends its output is still collected.
const PIPE_GRACE: Duration = Duration::from_secs(5);

/// The build log: buffered, and masked with a list of secrets worked out once per build.
struct BuildLog {
    file: Mutex<BufWriter<File>>,
    redactor: Redactor,
}

impl BuildLog {
    fn flush(&self) -> std::io::Result<()> {
        self.file
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .flush()
    }
}

type Log = Arc<BuildLog>;

/// One redacted line of the build log, not yet flushed.
fn write_line(log: &Log, line: &str) -> std::io::Result<()> {
    let line = log.redactor.redact(line);
    let mut file = log.file.lock().unwrap_or_else(PoisonError::into_inner);
    writeln!(file, "{line}")
}

/// Copies `pipe` to the log, a redacted line at a time, on a thread of its own; the receiver
/// gets a message when the pipe is at its end.
fn copy_redacted(pipe: Option<impl Read + Send + 'static>, log: &Log) -> mpsc::Receiver<()> {
    let (done, wait) = mpsc::channel();
    let log = Arc::clone(log);
    std::thread::spawn(move || {
        if let Some(pipe) = pipe {
            let mut lines = BufReader::new(pipe);
            let mut raw = Vec::new();
            while matches!(lines.read_until(b'\n', &mut raw), Ok(n) if n > 0) {
                let text = String::from_utf8_lossy(&raw);
                let line = text.trim_end_matches(['\n', '\r']);
                if write_line(&log, line).is_err() {
                    break;
                }
                raw.clear();
            }
        }
        let _ = done.send(());
    });
    wait
}

#[cfg(windows)]
fn shell(command: &str) -> Command {
    use std::os::windows::process::CommandExt;
    let mut cmd = crate::process::command("cmd");
    cmd.args(["/D", "/S", "/C"])
        .raw_arg(format!("\"{command}\""));
    cmd
}

#[cfg(not(windows))]
fn shell(command: &str) -> Command {
    let mut cmd = crate::process::command("sh");
    cmd.arg("-c").arg(command);
    cmd
}

fn log_path(logs: &Path, name: &str, sha: &str) -> PathBuf {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let short = &sha[..sha.len().min(12)];
    logs.join(format!("build-{name}-{short}-{millis}.log"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tmp::TempDir;

    fn repo(root: &Path) -> (String, String) {
        let r = root.join("remote");
        std::fs::create_dir_all(&r).unwrap();
        let run = |args: &[&str]| {
            let mut all = vec!["-c", "user.name=t", "-c", "user.email=t@t"];
            all.extend_from_slice(args);
            git::git(&all, Some(&r)).unwrap()
        };
        run(&["init", "-q", "-b", "main"]);
        std::fs::write(r.join("server.txt"), "v1").unwrap();
        run(&["add", "."]);
        run(&["commit", "-q", "-m", "one"]);
        let sha = run(&["rev-parse", "HEAD"]).trim().to_string();
        (r.to_string_lossy().to_string(), sha)
    }

    fn job(root: &Path, url: &str, sha: &str, commands: &[&str]) -> BuildJob {
        BuildJob {
            name: "srv".into(),
            repo: url.into(),
            git_ref: "main".into(),
            sha: sha.into(),
            commands: commands.iter().map(|c| c.to_string()).collect(),
            dir: checkout_dir(&root.join("sources"), "srv", sha),
        }
    }

    #[test]
    fn skills_of_one_repo_and_commit_share_a_folder_and_another_repo_does_not() {
        let root = Path::new("sources");
        let one = skills_checkout_dir(root, "https://x/a.git", "abc");
        assert_eq!(one, skills_checkout_dir(root, "https://x/a.git", "abc"));
        assert_ne!(one, skills_checkout_dir(root, "https://x/b.git", "abc"));
        assert_ne!(one, skills_checkout_dir(root, "https://x/a.git", "def"));
        assert!(one.starts_with(root.join(SKILLS_DIR)));
        assert!(one.ends_with("abc"));
        // No MCP checkout can be in it: `_skills` is no MCP name.
        assert!(!checkout_dir(root, "srv", "abc").starts_with(root.join(SKILLS_DIR)));
    }

    #[test]
    fn build_ok_marks_and_logs() {
        let tmp = TempDir::new("agsync-test").unwrap();
        let (url, sha) = repo(tmp.path());
        let logs = tmp.path().join("logs");
        let ok = job(
            tmp.path(),
            &url,
            &sha,
            &["echo built> out.txt", "echo second"],
        );
        ok.run(&logs).unwrap();
        assert!(is_built(&ok.dir, &ok.commands));
        let changed = vec!["echo other".to_string()];
        assert!(!is_built(&ok.dir, &changed));
        assert!(ok.dir.join("server.txt").is_file());
        let out = std::fs::read_to_string(ok.dir.join("out.txt")).unwrap();
        assert!(out.starts_with("built"), "{out}");
        let log = std::fs::read_dir(&logs).unwrap().next().unwrap().unwrap();
        let text = std::fs::read_to_string(log.path()).unwrap();
        assert!(text.contains("$ echo built> out.txt"), "{text}");
        assert!(text.contains("$ echo second"), "{text}");
    }

    /// `echo` of an environment variable, as each shell spells it.
    fn echo_var(name: &str) -> String {
        if cfg!(windows) {
            format!("echo %{name}%")
        } else {
            format!("echo \"${name}\"")
        }
    }

    #[test]
    fn the_build_log_never_holds_a_secret_the_build_prints() {
        use crate::secret::Secrets;
        use std::collections::BTreeMap;

        let tmp = TempDir::new("agsync-test").unwrap();
        let (url, sha) = repo(tmp.path());
        let logs = tmp.path().join("logs");
        let name = "AGSYNC_TEST_BUILD_LOG_ENV";
        let value = "so-do-ambiente-bl1";
        // The environment the build runs in, and a value agsync resolved from it.
        unsafe { std::env::set_var(name, value) };
        let _ = Secrets::from_file_values(BTreeMap::new()).lookup(name);
        let job = job(
            tmp.path(),
            &url,
            &sha,
            &[
                &echo_var(name),
                &format!("{} 1>&2", echo_var(name)),
                "echo clone https://dono:ghp_bl2tok@h.io/r.git",
                "echo linha sem segredo",
            ],
        );
        let result = job.run(&logs);
        unsafe { std::env::remove_var(name) };
        result.unwrap();
        let log = std::fs::read_dir(&logs).unwrap().next().unwrap().unwrap();
        let text = std::fs::read_to_string(log.path()).unwrap();
        assert!(!text.contains(value), "{text}");
        assert!(!text.contains("ghp_bl2tok"), "{text}");
        assert!(text.contains("clone https://***@h.io/r.git"), "{text}");
        assert!(text.contains("linha sem segredo"), "{text}");
        assert_eq!(
            text.lines().filter(|l| l.trim() == "***").count(),
            2,
            "stdout e stderr, um valor mascarado em cada: {text}"
        );
    }

    #[test]
    fn a_failing_build_keeps_its_exit_line_and_the_error_names_the_log() {
        let tmp = TempDir::new("agsync-test").unwrap();
        let (url, sha) = repo(tmp.path());
        let logs = tmp.path().join("logs");
        let bad = job(tmp.path(), &url, &sha, &["echo antes", "exit 4"]);
        let err = bad.run(&logs).unwrap_err().to_string();
        assert!(err.contains("exit 4") && err.contains("log:"), "{err}");
        let log = std::fs::read_dir(&logs).unwrap().next().unwrap().unwrap();
        let text = std::fs::read_to_string(log.path()).unwrap();
        assert!(text.contains("antes") && text.contains("exit 4"), "{text}");
    }

    #[test]
    fn a_build_log_that_is_a_link_stops_the_build_and_leaves_the_target() {
        let tmp = TempDir::new("agsync-test").unwrap();
        let (log, target) = (tmp.path().join("build.log"), tmp.path().join("target"));
        #[cfg(unix)]
        let linked = std::os::unix::fs::symlink(&target, &log);
        #[cfg(windows)]
        let linked = std::os::windows::fs::symlink_file(&target, &log);
        // Windows without developer mode cannot make links.
        if linked.is_err() {
            return;
        }
        let commands = vec!["echo saida".to_string()];
        for old in [None, Some("valor-antigo\n")] {
            if let Some(old) = old {
                std::fs::write(&target, old).unwrap();
            }
            let error = build_within(tmp.path(), &commands, &log, Duration::from_secs(20))
                .unwrap_err()
                .to_string();
            assert!(error.contains("build.log"), "{error}");
            assert_eq!(std::fs::read_to_string(&target).ok().as_deref(), old);
            assert!(!is_built(tmp.path(), &commands));
        }
    }

    #[test]
    fn a_build_that_does_not_end_is_killed_and_the_error_names_the_command() {
        let tmp = TempDir::new("agsync-test").unwrap();
        let log = tmp.path().join("build.log");
        let slow = if cfg!(windows) {
            "ping -n 30 127.0.0.1 >nul"
        } else {
            "sleep 30"
        };
        let commands = vec![slow.to_string()];
        let started = std::time::Instant::now();
        let err = build_within(tmp.path(), &commands, &log, Duration::from_millis(300))
            .unwrap_err()
            .to_string();
        assert!(started.elapsed() < Duration::from_secs(20), "{err}");
        assert!(err.contains(slow) && err.contains("encerrado"), "{err}");
        assert!(!is_built(tmp.path(), &commands));
        assert!(
            std::fs::read_to_string(&log)
                .unwrap()
                .contains("tempo esgotado")
        );
    }

    /// A step of `a && b && c` that hangs is a grandchild of the agsync process: the time limit
    /// must end it too, not only the `sh -c`.
    #[cfg(unix)]
    #[test]
    fn a_build_that_hangs_in_an_and_chain_leaves_no_process_alive() {
        let tmp = TempDir::new("agsync-test").unwrap();
        let log = tmp.path().join("build.log");
        let hang = "echo start && sh -c 'echo $$ > hung.pid; exec sleep 31' && echo done";
        let commands = vec![hang.to_string()];
        build_within(tmp.path(), &commands, &log, Duration::from_secs(2)).unwrap_err();
        let pid = std::fs::read_to_string(tmp.path().join("hung.pid")).unwrap();
        let alive = |pid: &str| {
            // A killed process may stay a zombie until its parent is reaped: that is dead.
            let out = crate::process::command("ps")
                .args(["-o", "stat=", "-p", pid.trim()])
                .output()
                .unwrap();
            let stat = String::from_utf8_lossy(&out.stdout);
            !stat.trim().is_empty() && !stat.trim().starts_with('Z')
        };
        for _ in 0..50 {
            if !alive(&pid) {
                return;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        panic!("process {} still alive after the limit", pid.trim());
    }

    #[test]
    fn build_failure_leaves_checkout_unbuilt_and_names_log() {
        let tmp = TempDir::new("agsync-test").unwrap();
        let (url, sha) = repo(tmp.path());
        let logs = tmp.path().join("logs");
        let bad = job(
            tmp.path(),
            &url,
            &sha,
            &["echo before", "exit 3", "echo never> never.txt"],
        );
        let err = bad.run(&logs).unwrap_err().to_string();
        assert!(err.contains("exit 3"), "{err}");
        assert!(err.contains("log:"), "{err}");
        assert!(!is_built(&bad.dir, &bad.commands));
        assert!(!bad.dir.join("never.txt").exists());

        std::fs::write(bad.dir.join("leftover"), "x").unwrap();
        let fixed = job(tmp.path(), &url, &sha, &["echo ok"]);
        fixed.run(&logs).unwrap();
        assert!(is_built(&fixed.dir, &fixed.commands));
        assert!(!fixed.dir.join("leftover").exists());
    }

    #[test]
    fn requires_lookup() {
        let wanted = vec!["git".to_string(), "agsync-missing-tool-xyz".to_string()];
        assert_eq!(missing_requires(&wanted), ["agsync-missing-tool-xyz"]);
    }
}
