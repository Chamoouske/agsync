//! Shared end-to-end helpers: temp dirs for every config, local git repos as remotes.
//!
//! No real agent config is ever used: every `claude`, agent CLI and `agsync` run gets a
//! temp home and temp config dirs for Claude Code, Codex, OpenCode and Hermes;
//! Antigravity lives under the temp home.

// Each test binary uses only part of these helpers.
#![allow(dead_code)]

use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use agsync_core::tmp::TempDir;
use serde_json::Value;

pub struct Env {
    pub root: TempDir,
    pub remote: PathBuf,
    pub config: PathBuf,
    pub data: PathBuf,
    pub home: PathBuf,
    pub claude_dir: PathBuf,
    pub codex_dir: PathBuf,
    pub opencode_dir: PathBuf,
    pub hermes_dir: PathBuf,
    pub tmp: PathBuf,
    /// Text that must never show up in agsync output.
    pub forbidden: Vec<String>,
    /// Extra environment for agsync and claude runs.
    pub vars: Vec<(String, String)>,
    /// `PATH` for every run; the inherited one when `None`.
    pub path: Option<OsString>,
}

impl Env {
    pub fn new() -> Env {
        Env::named("agsync-e2e")
    }

    /// Every dir under a temp root whose name starts with `prefix`.
    pub fn named(prefix: &str) -> Env {
        let root = TempDir::new(prefix).unwrap();
        let dir = |name: &str| {
            let path = root.path().join(name);
            std::fs::create_dir_all(&path).unwrap();
            path
        };
        Env {
            remote: dir("remote"),
            config: dir("config"),
            data: dir("data"),
            home: dir("home"),
            claude_dir: dir("claude"),
            codex_dir: dir("codex"),
            opencode_dir: dir("opencode"),
            hermes_dir: dir("hermes"),
            tmp: dir("tmp"),
            root,
            forbidden: Vec::new(),
            vars: Vec::new(),
            path: None,
        }
    }

    pub fn isolate(&self, cmd: &mut Command) {
        assert!(self.root.path().starts_with(std::env::temp_dir()));
        cmd.env("CLAUDE_CONFIG_DIR", &self.claude_dir)
            .env("CODEX_HOME", &self.codex_dir)
            .env("AGSYNC_OPENCODE_CONFIG_DIR", &self.opencode_dir)
            .env_remove("OPENCODE_CONFIG_DIR")
            .env("HERMES_HOME", &self.hermes_dir)
            .env("HOME", &self.home)
            .env("USERPROFILE", &self.home)
            .env("XDG_CONFIG_HOME", self.home.join(".config"))
            .env("AGSYNC_CONFIG_DIR", &self.config)
            .env("AGSYNC_DATA_DIR", &self.data)
            .env("AGSYNC_RELEASES_URL", self.root.path().join("no-releases"))
            .env("AGSYNC_TEST_NOTIFY_LOG", self.notify_log())
            .env("AGSYNC_TEST_SCHEDULE_FILE", self.schedule_file())
            .env("AGSYNC_DOCUMENTS_DIR", self.home.join("Documents"))
            .env_remove("ZDOTDIR")
            .env("TEMP", &self.tmp)
            .env("TMP", &self.tmp)
            .env("TMPDIR", &self.tmp)
            .stdin(Stdio::null());
        if let Some(path) = &self.path {
            cmd.env("PATH", path);
        }
        for (key, value) in &self.vars {
            cmd.env(key, value);
        }
    }

    pub fn agsync(&self, args: &[&str]) -> (bool, String) {
        self.agsync_with_input(args, None)
    }

    /// Runs agsync; `input` is written to its stdin when given.
    pub fn agsync_with_input(&self, args: &[&str], input: Option<&str>) -> (bool, String) {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_agsync"));
        cmd.args(args);
        self.isolate(&mut cmd);
        cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
        if input.is_some() {
            cmd.stdin(Stdio::piped());
        }
        let mut child = cmd.spawn().unwrap();
        if let Some(input) = input {
            let mut stdin = child.stdin.take().unwrap();
            stdin.write_all(input.as_bytes()).unwrap();
        }
        let out = child.wait_with_output().unwrap();
        let text = text(&out);
        for secret in &self.forbidden {
            assert!(!text.contains(secret), "secret leaked in output:\n{text}");
        }
        eprintln!("$ agsync {}\n{text}", args.join(" "));
        (out.status.success(), text)
    }

    pub fn ok(&self, args: &[&str]) -> String {
        let (ok, text) = self.agsync(args);
        assert!(ok, "agsync {args:?} failed:\n{text}");
        text
    }

    pub fn claude(&self, args: &[&str]) -> String {
        let mut cmd = Command::new("claude");
        cmd.args(args);
        self.isolate(&mut cmd);
        let out = cmd.output().unwrap();
        assert!(out.status.success(), "claude {args:?}: {}", text(&out));
        text(&out)
    }

    pub fn push(&self, yaml: &str) {
        std::fs::write(self.remote.join("agsync.yaml"), yaml).unwrap();
        git(&self.remote, &["add", "-A"]);
        git(&self.remote, &["commit", "-q", "-m", "update"]);
    }

    pub fn servers(&self) -> serde_json::Map<String, Value> {
        let text = std::fs::read_to_string(self.claude_dir.join(".claude.json")).unwrap();
        let root: Value = serde_json::from_str(&text).unwrap();
        root["mcpServers"].as_object().cloned().unwrap_or_default()
    }

    pub fn args_of(&self, name: &str) -> Value {
        self.servers()[name]["args"].clone()
    }

    pub fn state(&self) -> String {
        std::fs::read_to_string(self.data.join("state.json")).unwrap()
    }

    /// Where notifications land instead of the desktop.
    pub fn notify_log(&self) -> PathBuf {
        self.root.path().join("notify.log")
    }

    /// Where `schedule install` writes instead of the OS scheduler.
    pub fn schedule_file(&self) -> PathBuf {
        self.root.path().join("schedule.txt")
    }

    /// Notifications sent so far, one per line.
    pub fn notifications(&self) -> Vec<String> {
        let text = std::fs::read_to_string(self.notify_log()).unwrap_or_default();
        text.lines().map(str::to_string).collect()
    }

    pub fn pending(&self) -> Option<Value> {
        let text = std::fs::read_to_string(self.data.join("pending.json")).ok()?;
        Some(serde_json::from_str(&text).unwrap())
    }

    pub fn check_log(&self) -> String {
        std::fs::read_to_string(self.data.join("logs").join("check.log")).unwrap_or_default()
    }

    pub fn skill(&self, name: &str) -> PathBuf {
        self.claude_dir.join("skills").join(name)
    }
}

/// `cmd.output()` for a program a test just copied. On Linux, `exec` of a file that some
/// process still holds open for writing fails with ETXTBSY ("Text file busy"): tests run in
/// parallel threads, and a `fork` of another test's command can carry the copy's write
/// descriptor until its own `exec` closes it. That ends in milliseconds, so wait and retry.
pub fn output_retrying(cmd: &mut Command) -> std::io::Result<Output> {
    const ETXTBSY: i32 = 26;
    let mut tries = 0;
    loop {
        match cmd.output() {
            Err(e) if cfg!(unix) && e.raw_os_error() == Some(ETXTBSY) && tries < 200 => {
                tries += 1;
                std::thread::sleep(std::time::Duration::from_millis(25));
            }
            other => return other,
        }
    }
}

/// Builds the fake agent example and copies it as each name into a fresh bin dir.
pub fn fake_bin(env: &Env, names: &[&str]) -> PathBuf {
    let built = Command::new(env!("CARGO"))
        .args(["build", "--quiet", "--example", "fake_agent"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .status()
        .unwrap();
    assert!(built.success(), "cargo build --example fake_agent falhou");
    let exe = Path::new(env!("CARGO_BIN_EXE_agsync"))
        .parent()
        .unwrap()
        .join("examples")
        .join(format!("fake_agent{}", std::env::consts::EXE_SUFFIX));
    let bin = env.root.path().join("fakebin");
    std::fs::create_dir_all(&bin).unwrap();
    for name in names {
        let dest = bin.join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
        std::fs::copy(&exe, dest).unwrap();
    }
    bin
}

/// `PATH` with `first`, then the folders holding the tools found among `tools`.
/// Keeps every other agent CLI out of reach of the run.
pub fn path_with(tools: &[&str], first: &[PathBuf]) -> OsString {
    let mut dirs: Vec<PathBuf> = first.to_vec();
    for tool in tools {
        if let Some(exe) = agsync_core::which::find(tool) {
            dirs.push(exe.parent().unwrap().to_path_buf());
        }
    }
    std::env::join_paths(dirs).unwrap()
}

/// Hash and modification time of files that tests must never change.
#[derive(Debug, PartialEq)]
pub struct Untouched(Vec<(PathBuf, Option<(String, std::time::SystemTime)>)>);

impl Untouched {
    pub fn snapshot(files: &[PathBuf]) -> Untouched {
        let seen = files
            .iter()
            .map(|file| {
                let state = std::fs::read(file).ok().map(|bytes| {
                    let mtime = std::fs::metadata(file).unwrap().modified().unwrap();
                    (agsync_core::hash::hash_bytes(&bytes), mtime)
                });
                (file.clone(), state)
            })
            .collect();
        Untouched(seen)
    }

    pub fn assert_same(&self) {
        let files: Vec<PathBuf> = self.0.iter().map(|(f, _)| f.clone()).collect();
        assert_eq!(&Untouched::snapshot(&files), self, "real config changed");
    }
}

pub fn claude_missing(test: &str) -> bool {
    if agsync_core::which::find("claude").is_some() {
        return false;
    }
    eprintln!("SKIP {test}: `claude` não está no PATH");
    true
}

pub fn text(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

/// Runs git in a fixture repo, away from the user's git config. A failure the OS
/// causes (a file held by an antivirus, no memory left) gets one more try, logged.
pub fn git(dir: &Path, args: &[&str]) -> String {
    let mut out = fixture_git(dir, args);
    if !out.status.success() && transient(&text(&out)) {
        eprintln!(
            "git {args:?} falhou por erro transitório do SÓ; nova tentativa:\n{}",
            text(&out)
        );
        out = fixture_git(dir, args);
    }
    assert!(out.status.success(), "git {args:?}: {}", text(&out));
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn fixture_git(dir: &Path, args: &[&str]) -> Output {
    let no_config = if cfg!(windows) { "NUL" } else { "/dev/null" };
    Command::new("git")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", no_config)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "tag.gpgsign=false",
            "-c",
            "core.autocrlf=false",
            "-c",
            "core.fsmonitor=false",
            "-c",
            "gc.auto=0",
            "-c",
            "maintenance.auto=false",
        ])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap()
}

/// Git errors that come from the OS, not from the repo: a file another process
/// holds, memory or temp files the system could not give. A stale `index.lock`
/// is not one: each fixture repo has a single writer, so it would be a test bug.
pub fn transient(output: &str) -> bool {
    let signs = [
        "Permission denied",
        "unable to create temporary file",
        "Out of memory",
        "mmap failed",
    ];
    signs.iter().any(|sign| output.contains(sign))
}

pub fn count(dir: &Path) -> usize {
    std::fs::read_dir(dir).map(|d| d.count()).unwrap_or(0)
}
