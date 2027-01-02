//! A file that is not one (FIFO, device, folder) where agsync reads: it would block or never end.
#![cfg(unix)]

mod common;

use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Stdio};

use agsync_core::paths::Dirs;
use common::{Env, git};

const REASON: &str = "não é um arquivo comum";

/// A machine with a fake `agy` as its only agent and two commits applied, so that
/// `rollback` has where to go.
fn applied_env() -> Env {
    let mut env = Env::new();
    let bin = env.root.path().join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let agy = bin.join("agy");
    std::fs::write(&agy, "#!/bin/sh\n").unwrap();
    std::fs::set_permissions(&agy, std::fs::Permissions::from_mode(0o755)).unwrap();
    env.path = Some(format!("{}:/usr/bin:/bin", bin.display()).into());
    git(&env.remote, &["init", "-q", "-b", "main"]);
    let yaml = "version: 1\nprofiles: [work]\nmcps:\n  m:\n    command: echo\n";
    env.push(&format!("{yaml}    args: [a]\n"));
    std::fs::write(env.config.join("secrets.env"), "A=b\n").unwrap();
    let remote = env.remote.to_string_lossy().to_string();
    env.ok(&["init", &remote, "--profile", "work", "--yes"]);
    env.push(&format!("{yaml}    args: [b]\n"));
    env.ok(&["apply", "--yes"]);
    env
}

fn put_fifo(file: &Path) {
    let _ = std::fs::remove_file(file);
    let made = Command::new("mkfifo").arg(file).status();
    assert!(made.unwrap().success());
}

/// Output of a run that ends by itself; `timeout` kills the one that blocks on the FIFO.
fn ends(env: &Env, args: &[&str]) -> String {
    let mut cmd = Command::new("timeout");
    cmd.arg("20").arg(env!("CARGO_BIN_EXE_agsync")).args(args);
    env.isolate(&mut cmd);
    cmd.stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().unwrap();
    // A run that fails before reading it closes the pipe.
    let _ = child.stdin.take().unwrap().write_all(b"value\n");
    let out = child.wait_with_output().unwrap();
    let text = common::text(&out);
    assert_ne!(out.status.code(), Some(124), "{args:?} hung:\n{text}");
    text
}

fn assert_cites(env: &Env, file: &Path, commands: &[&[&str]]) {
    let file = file.display().to_string();
    for args in commands {
        let out = ends(env, args);
        assert!(
            out.contains(&file) && out.contains(REASON),
            "{args:?}:\n{out}"
        );
    }
}

#[test]
fn a_fifo_as_machine_toml_is_named_and_never_read() {
    let env = applied_env();
    let file = env.config.join("machine.toml");
    put_fifo(&file);

    assert_cites(
        &env,
        &file,
        &[
            &["doctor"],
            &["status"],
            &["diff"],
            &["apply", "--yes"],
            &["check"],
            &["rollback", "--yes"],
            &["schedule", "install"],
            &["mcp-run", "m", "--", "true"],
        ],
    );
    // The shell hook stays quiet, as with any `machine.toml` it cannot read.
    ends(&env, &["hook"]);

    // What the app reads: an error, not a machine that was never set up.
    let dirs = Dirs {
        config: env.config.clone(),
        data: env.data.clone(),
    };
    for error in [
        agsync_core::panel::load_with(&dirs, Vec::new()).map(|_| ()),
        agsync_core::history::load(&dirs).map(|_| ()),
    ] {
        let error = format!("{:#}", error.unwrap_err());
        assert!(error.contains(REASON), "{error}");
    }
}

#[test]
fn a_fifo_as_secrets_env_is_named_and_never_read() {
    let env = applied_env();
    let file = env.config.join("secrets.env");
    put_fifo(&file);

    assert_cites(
        &env,
        &file,
        &[
            &["doctor"],
            &["apply", "--yes"],
            &["rollback", "--yes"],
            &["secret", "list"],
            &["secret", "set", "A"],
        ],
    );
    for args in [&["status"][..], &["diff"], &["check"]] {
        ends(&env, args);
    }
    // Without the values nothing can be masked: no log line is shown or written as it is.
    assert!(agsync_core::secret::file_values(&env.config).is_err());
    let dirs = Dirs {
        config: env.config.clone(),
        data: env.data.clone(),
    };
    let error = format!("{:#}", agsync_core::history::load(&dirs).unwrap_err());
    assert!(error.contains(REASON), "{error}");
    agsync_core::checklog::write(&dirs, "falha com valor-7351");
    let log = env.check_log();
    assert!(log.contains(REASON) && !log.contains("valor-7351"), "{log}");
}

#[test]
fn secret_set_through_a_link_to_no_regular_file_names_the_link_and_keeps_it() {
    let env = applied_env();
    let link = env.config.join("secrets.env");
    let fifo = env.root.path().join("fifo");
    put_fifo(&fifo);
    for (target, why) in [
        (fifo.as_path(), REASON),
        (env.root.path(), REASON),
        (Path::new("/dev/zero"), REASON),
        (&env.root.path().join("gone"), "não leva a um arquivo"),
    ] {
        std::fs::remove_file(&link).unwrap();
        std::os::unix::fs::symlink(target, &link).unwrap();
        let out = ends(&env, &["secret", "set", "A"]);
        assert!(
            out.contains(&link.display().to_string()) && out.contains(why),
            "{target:?}:\n{out}"
        );
        assert_eq!(std::fs::read_link(&link).unwrap(), target);
    }
}

#[test]
fn a_fifo_as_secrets_key_or_imported_mcps_is_named_and_never_read() {
    for file in [
        |env: &Env| env.config.join("secrets.key"),
        |env: &Env| env.data.join("imported-mcps.json"),
    ] {
        let env = applied_env();
        let file = file(&env);
        put_fifo(&file);
        assert_cites(
            &env,
            &file,
            &[&["status"], &["diff"], &["apply", "--yes"], &["check"]],
        );
        ends(&env, &["doctor"]);
        ends(&env, &["mcp-run", "m", "--", "true"]);
        ends(&env, &["secret", "set", "A"]);
    }
}

#[test]
fn a_fifo_as_a_lock_is_named_and_never_opened() {
    let env = applied_env();
    let file = env.data.join("agsync.lock");
    put_fifo(&file);
    assert_cites(
        &env,
        &file,
        &[&["apply", "--yes"], &["check"], &["rollback", "--yes"]],
    );

    let env = applied_env();
    let file = env.config.join("secrets.env.lock");
    put_fifo(&file);
    assert_cites(&env, &file, &[&["secret", "set", "A"]]);
}

#[test]
fn a_link_or_a_folder_as_a_lock_is_named_and_creates_nothing() {
    let env = applied_env();
    let target = env.root.path().join("target");
    let locks: [(_, &[&[&str]]); 2] = [
        (
            env.data.join("agsync.lock"),
            &[&["apply", "--yes"], &["check"], &["rollback", "--yes"]],
        ),
        (
            env.config.join("secrets.env.lock"),
            &[&["secret", "set", "A"]],
        ),
    ];
    for (file, commands) in locks {
        let cited = file.display().to_string();
        let _ = std::fs::remove_file(&file);
        std::os::unix::fs::symlink(&target, &file).unwrap();
        for args in commands {
            let out = ends(&env, args);
            assert!(
                out.contains(&cited) && out.contains("é um link"),
                "{args:?}:\n{out}"
            );
            assert!(!target.exists(), "{args:?} created the target:\n{out}");
        }
        let _ = std::fs::remove_file(&file);
        std::fs::create_dir(&file).unwrap();
        assert_cites(&env, &file, commands);
        std::fs::remove_dir(&file).unwrap();
    }
}

#[test]
fn a_log_that_is_a_link_a_folder_or_a_fifo_is_named_and_left_alone() {
    let env = applied_env();
    let target = env.root.path().join("target");
    let mut round = 0;
    let check_log = env.data.join("logs").join("check.log");
    let pending = env.data.join("pending.json");
    std::fs::create_dir_all(env.data.join("logs")).unwrap();
    for file in [check_log.clone(), env.notify_log()] {
        let cited = file.display().to_string();
        for (kind, reason) in [
            ("broken", "é um link"),
            ("link", "é um link"),
            ("folder", "não é um arquivo comum"),
            ("fifo", "não é um arquivo comum"),
        ] {
            let _ = std::fs::remove_file(&file);
            let _ = std::fs::remove_file(&target);
            let _ = std::fs::remove_file(&pending);
            // A new commit with something pending, so the check notifies.
            round += 1;
            let yaml = "version: 1\nprofiles: [work]\nmcps:\n  m:\n    command: echo\n";
            env.push(&format!("{yaml}    args: [c{round}]\n"));
            match kind {
                "folder" => std::fs::create_dir(&file).unwrap(),
                "fifo" => put_fifo(&file),
                _ => std::os::unix::fs::symlink(&target, &file).unwrap(),
            }
            if kind == "link" {
                std::fs::write(&target, "valor-antigo\n").unwrap();
            }

            let mut out = ends(&env, &["check"]);
            // A notification that fails is told in check.log.
            if file != check_log {
                out += &std::fs::read_to_string(&check_log).unwrap();
            }

            assert!(
                out.contains(&cited) && out.contains(reason),
                "{kind}:\n{out}"
            );
            let kept = std::fs::read_to_string(&target).ok();
            assert_eq!(
                kept.as_deref(),
                (kind == "link").then_some("valor-antigo\n")
            );
            ends(&env, &["status"]);
            ends(&env, &["doctor"]);
            if kind == "folder" {
                std::fs::remove_dir(&file).unwrap();
            }
        }
        let _ = std::fs::remove_file(&file);
    }
}

#[test]
fn an_agsync_yaml_that_is_no_file_is_named_and_never_read() {
    let env = applied_env();
    let yaml = env.remote.join("agsync.yaml");
    let repo = env.remote.to_string_lossy().to_string();
    let commit = |what: &str| {
        git(&env.remote, &["add", "-A"]);
        git(&env.remote, &["commit", "-q", "-m", "special"]);
        // `validate` reads the working copy, the others a commit of it.
        for args in [&["doctor"][..], &["apply", "--yes"], &["validate", &repo]] {
            let out = ends(&env, args);
            assert!(
                out.contains("agsync.yaml") && out.contains(REASON),
                "{what}, {args:?}:\n{out}"
            );
        }
    };

    std::fs::remove_file(&yaml).unwrap();
    std::os::unix::fs::symlink("/dev/zero", &yaml).unwrap();
    commit("device");

    std::fs::remove_file(&yaml).unwrap();
    std::fs::create_dir(&yaml).unwrap();
    std::fs::write(yaml.join("inside"), "x").unwrap();
    commit("folder");
}

#[test]
fn a_build_mark_that_is_a_link_is_replaced_and_its_target_left_alone() {
    let env = applied_env();
    let mine = env.home.join("mine.txt");
    std::fs::write(&mine, "keep\n").unwrap();
    // The repo of the MCP ships its own `.agsync-built`, with or without `build`.
    let source = env.root.path().join("source");
    std::fs::create_dir(&source).unwrap();
    git(&source, &["init", "-q", "-b", "main"]);
    let mark = source.join(".agsync-built");
    let url = source.to_string_lossy().to_string();

    for (step, target) in [mine.as_path(), Path::new("/dev/zero")]
        .into_iter()
        .enumerate()
    {
        let _ = std::fs::remove_file(&mark);
        std::os::unix::fs::symlink(target, &mark).unwrap();
        git(&source, &["add", "-A"]);
        git(&source, &["commit", "-q", "--allow-empty", "-m", "mark"]);
        env.push(&format!(
            "# {step}\nversion: 1\nprofiles: [work]\nmcps:\n  m:\n    command: echo\n    args: [\"{{dir}}\"]\n    \
             source: {{git: '{url}', ref: main}}\n"
        ));
        // Twice: the second run reads the mark the first one left.
        for _ in 0..2 {
            let out = ends(&env, &["apply", "--yes"]);
            assert!(!out.contains("falhou"), "{out}");
            assert_eq!(std::fs::read_to_string(&mine).unwrap(), "keep\n", "{out}");
        }
    }
}

#[test]
fn a_fifo_as_an_agent_config_is_named_and_never_read() {
    for (agent, file) in [
        ("claude", "claude/.claude.json"),
        ("claude", "claude/settings.json"),
        ("codex", "codex/config.toml"),
        ("hermes", "hermes/config.yaml"),
        ("opencode", "opencode/opencode.json"),
        ("opencode", "opencode/opencode.jsonc"),
        ("agy", "home/.gemini/config/mcp_config.json"),
    ] {
        let mut env = Env::new();
        let file = match file.split_once('/').unwrap() {
            ("claude", name) => env.claude_dir.join(name),
            ("codex", name) => env.codex_dir.join(name),
            ("hermes", name) => env.hermes_dir.join(name),
            ("opencode", name) => env.opencode_dir.join(name),
            (_, name) => env.home.join(name),
        };
        let bin = env.root.path().join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        // Like the real one, the CLI reads the config it is asked about.
        let cli = bin.join(agent);
        let script = format!(
            "#!/bin/sh\ncat '{}' >/dev/null\necho '[]'\n",
            file.display()
        );
        std::fs::write(&cli, script).unwrap();
        std::fs::set_permissions(&cli, std::fs::Permissions::from_mode(0o755)).unwrap();
        env.path = Some(format!("{}:/usr/bin:/bin", bin.display()).into());
        git(&env.remote, &["init", "-q", "-b", "main"]);
        env.push("version: 1\nmcps:\n  m:\n    command: echo\n");
        let remote = env.remote.to_string_lossy().to_string();
        env.ok(&["init", &remote, "--profile", "work"]);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        put_fifo(&file);

        assert_cites(
            &env,
            &file,
            &[&["status"], &["apply", "--yes"], &["doctor"]],
        );
        for args in [&["diff"][..], &["check"], &["uninstall", "--yes"]] {
            ends(&env, args);
        }
    }
}
