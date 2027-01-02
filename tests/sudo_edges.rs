//! Edges of who owns what after `sudo -E`: a run that dies mid build, a CLI that saves its
//! config while agsync plans, and a link to a file of root or of a third user. Only root can set this up, so for
//! anyone else the tests do nothing; CI is not root.
#![cfg(unix)]

mod common;

use std::os::unix::fs::{MetadataExt, PermissionsExt, lchown, symlink};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use common::{Env, fake_bin, git, path_with};

const USER: u32 = 65534;
/// Neither root nor the user.
const THIRD: u32 = 65533;

fn owner(path: &Path) -> u32 {
    std::fs::symlink_metadata(path).unwrap().uid()
}

fn give_away(path: &Path) {
    lchown(path, Some(USER), Some(USER)).unwrap();
    if std::fs::symlink_metadata(path).unwrap().is_dir() {
        for entry in std::fs::read_dir(path).unwrap() {
            give_away(&entry.unwrap().path());
        }
    }
}

/// An environment of user `USER` where agsync runs as root; `None` when the test is not root.
fn sudo_env() -> Option<Env> {
    let mut env = Env::new();
    if owner(env.root.path()) != 0 {
        return None;
    }
    let bin = fake_bin(&env, &["codex"]);
    env.path = Some(path_with(&["git", "sh"], &[bin]));
    let log = env.root.path().join("fake.log").display().to_string();
    env.vars = vec![
        ("FAKE_AGENT_LOG".into(), log),
        ("SUDO_UID".into(), USER.to_string()),
    ];
    git(&env.remote, &["init", "-q", "-b", "main"]);
    Some(env)
}

fn init(env: &Env, yaml: &str) {
    env.push(yaml);
    // As a normal run had left the folders: empty, and the user's. The repos stay root's.
    for folder in [
        env.root.path(),
        &env.home,
        &env.config,
        &env.data,
        &env.codex_dir,
        &env.tmp,
    ] {
        lchown(folder, Some(USER), Some(USER)).unwrap();
    }
    let url = env.remote.to_string_lossy().to_string();
    env.ok(&["init", &url, "--profile", "work"]);
}

/// `name` in every folder under `dir` that has it.
fn find(dir: &Path, name: &str) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if entry.file_name() == name {
            found.push(path.clone());
        }
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            found.extend(find(&path, name));
        }
    }
    found
}

#[test]
fn a_folder_that_is_a_link_to_anothers_is_left_alone() {
    let Some(env) = sudo_env() else { return };
    let yaml =
        |arg: &str| format!("version: 1\nmcps:\n  m:\n    command: echo\n    args: [{arg}]\n");
    init(&env, &yaml("a0"));
    env.ok(&["apply", "--yes"]);
    let target = env.root.path().join("target");
    // Old enough for `retention` to delete, were it to go there.
    let old: Vec<String> = (1..=12).map(|n| format!("claude.json.{n}")).collect();
    let mut round = 0;
    let mut next = || {
        round += 1;
        env.push(&yaml(&format!("b{round}")));
    };
    for name in ["backups", "logs", "snapshots"] {
        let dir = env.data.join(name);
        let kept = env.root.path().join("kept");
        if dir.exists() {
            std::fs::rename(&dir, &kept).unwrap();
        }
        for other in [0, THIRD] {
            std::fs::create_dir(&target).unwrap();
            for file in &old {
                std::fs::write(target.join(file), "x").unwrap();
            }
            std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o755)).unwrap();
            lchown(&target, Some(other), Some(other)).unwrap();
            symlink(&target, &dir).unwrap();
            next();
            // Even a file made and removed at once would change the time of the folder.
            let unused = std::time::SystemTime::UNIX_EPOCH;
            let folder = std::fs::File::open(&target).unwrap();
            folder.set_modified(unused).unwrap();
            let (_, check) = env.agsync(&["check"]);
            let (_, apply) = env.agsync(&["apply", "--yes"]);
            let (_, doctor) = env.agsync(&["doctor"]);
            assert_eq!(folder.metadata().unwrap().modified().unwrap(), unused);
            if name == "backups" {
                let cited = format!("{} é um link", dir.display());
                assert!(doctor.contains(&cited), "{doctor}");
            }

            let out = check + &apply;
            assert!(out.contains(&dir.display().to_string()), "{name}: {out}");
            let count = std::fs::read_dir(&target).unwrap().count();
            assert_eq!(count, old.len(), "{name}: {out}");
            let found = std::fs::metadata(&target).unwrap();
            let kept_as = (found.uid(), found.mode() & 0o777);
            assert_eq!(kept_as, (other, 0o755), "{name}");
            std::fs::remove_dir_all(&target).unwrap();
            std::fs::remove_file(&dir).unwrap();
        }
        // Leading nowhere: nothing is made behind it.
        symlink(&target, &dir).unwrap();
        next();
        env.agsync(&["check"]);
        env.agsync(&["apply", "--yes"]);
        assert!(!target.exists(), "{name}");
        std::fs::remove_file(&dir).unwrap();

        // To a folder of the user, it is their choice.
        std::fs::create_dir(&target).unwrap();
        lchown(&target, Some(USER), Some(USER)).unwrap();
        symlink(&target, &dir).unwrap();
        next();
        env.ok(&["check"]);
        env.ok(&["apply", "--yes"]);
        assert!(std::fs::read_dir(&target).unwrap().count() > 0, "{name}");
        std::fs::remove_file(&dir).unwrap();
        std::fs::remove_dir_all(&target).unwrap();
        if kept.exists() {
            std::fs::rename(&kept, &dir).unwrap();
        }
    }
}

#[test]
fn a_cache_folder_that_is_a_link_to_anothers_stops_the_command() {
    let Some(env) = sudo_env() else { return };
    let source = env.root.path().join("source");
    std::fs::create_dir_all(source.join("hello")).unwrap();
    git(&source, &["init", "-q", "-b", "main"]);
    std::fs::write(source.join("hello").join("SKILL.md"), "x").unwrap();
    git(&source, &["add", "-A"]);
    git(&source, &["commit", "-q", "-m", "x"]);
    let yaml = format!(
        "version: 1\nskills:\n  - git: \"{}\"\n    ref: main\n    path: hello\n",
        source.display()
    );
    init(&env, "version: 1\n");
    env.push(&yaml);
    let target = env.root.path().join("target");
    for name in ["skills", "sources"] {
        let dir = env.data.join(name);
        let cited = dir.display().to_string();
        for other in [0, THIRD] {
            // What a cleanup of the cache would take for a stale entry.
            let entry = target.join("name").join("id");
            std::fs::create_dir_all(&entry).unwrap();
            std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o755)).unwrap();
            lchown(&target, Some(other), Some(other)).unwrap();
            let _ = std::fs::remove_dir_all(&dir);
            symlink(&target, &dir).unwrap();

            for args in [&["status"][..], &["apply", "--yes"]] {
                let (ok, out) = env.agsync(args);
                assert!(entry.is_dir(), "{name} {args:?}: {out}");
                assert_eq!(std::fs::read_dir(&target).unwrap().count(), 1, "{out}");
                assert!(!ok && out.contains(&cited), "{name} {args:?}: {out}");
            }
            let found = std::fs::metadata(&target).unwrap();
            assert_eq!((found.uid(), found.mode() & 0o777), (other, 0o755));
            std::fs::remove_dir_all(&target).unwrap();
            std::fs::remove_file(&dir).unwrap();
        }
        // Leading nowhere: nothing is made behind it.
        symlink(&target, &dir).unwrap();
        let (ok, out) = env.agsync(&["apply", "--yes"]);
        assert!(!ok && out.contains(&cited), "{name}: {out}");
        assert!(!target.exists(), "{name}: {out}");
        std::fs::remove_file(&dir).unwrap();

        // To a folder of the user, it is their choice.
        std::fs::create_dir(&target).unwrap();
        lchown(&target, Some(USER), Some(USER)).unwrap();
        symlink(&target, &dir).unwrap();
        env.ok(&["apply", "--yes"]);
        assert!(std::fs::read_dir(&target).unwrap().count() > 0, "{name}");
        std::fs::remove_file(&dir).unwrap();
        std::fs::remove_dir_all(&target).unwrap();
    }
}

#[test]
fn migrate_legacy_writes_only_into_a_backup_folder_of_its_own() {
    let Some(mut env) = sudo_env() else { return };
    let runtime = env.tmp.display().to_string();
    env.vars.extend([
        ("AGSYNC_TEST_LEGACY_NAME".into(), "agsync-test-sudo".into()),
        (
            "AGSYNC_TEST_LEGACY_VAR".into(),
            "AGSYNC_TEST_SUDO_VAR".into(),
        ),
        ("XDG_RUNTIME_DIR".into(), runtime),
    ]);
    init(&env, "version: 1\n");
    let apm = env.home.join(".apm");
    std::fs::create_dir(&apm).unwrap();
    std::fs::write(apm.join("apm.yml"), "x").unwrap();
    let profile = env.home.join(".bashrc");
    std::fs::write(&profile, "export AGSYNC_TEST_SUDO_VAR=1\n").unwrap();
    give_away(&apm);
    give_away(&profile);
    let backups = env.data.join("backups");
    std::fs::create_dir_all(&backups).unwrap();
    give_away(&backups);
    // The name has the second of the run: take those of the next two minutes.
    let names: Vec<PathBuf> = (0..120)
        .map(|secs| {
            let time = std::time::SystemTime::now() + std::time::Duration::from_secs(secs);
            let stamp = agsync_core::checklog::utc_of(time).replace(':', "-");
            backups.join(format!("legacy-{stamp}"))
        })
        .collect();
    let target = env.root.path().join("target");
    for other in [0, THIRD] {
        std::fs::create_dir(&target).unwrap();
        lchown(&target, Some(other), Some(other)).unwrap();
        names
            .iter()
            .for_each(|name| symlink(&target, name).unwrap());

        let (ok, out) = env.agsync(&["migrate-legacy", "--yes"]);
        assert_eq!(std::fs::read_dir(&target).unwrap().count(), 0, "{out}");
        assert_eq!(owner(&target), other);
        assert!(apm.is_dir(), "{out}");
        assert!(
            !ok && out.contains(&backups.join("legacy-").display().to_string()),
            "{out}"
        );
        names
            .iter()
            .for_each(|name| std::fs::remove_file(name).unwrap());
        std::fs::remove_dir(&target).unwrap();
    }

    env.ok(&["migrate-legacy", "--yes"]);
    assert!(!apm.exists());
    // The backup and what root wrote in it are the user's.
    let made = std::fs::read_dir(&backups)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    assert_eq!(owner(&made), USER);
    let entries: Vec<PathBuf> = std::fs::read_dir(&made)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    assert_eq!(entries.len(), 2, "{entries:?}");
    assert!(entries.iter().all(|entry| owner(entry) == USER));
}

#[test]
fn an_import_cache_that_is_a_link_to_anothers_stops_the_command() {
    let Some(env) = sudo_env() else { return };
    let team = env.root.path().join("team");
    std::fs::create_dir(&team).unwrap();
    git(&team, &["init", "-q", "-b", "main"]);
    std::fs::write(
        team.join("agsync.yaml"),
        "version: 1\nmcps:\n  a:\n    command: node\n",
    )
    .unwrap();
    git(&team, &["add", "-A"]);
    git(&team, &["commit", "-q", "-m", "x"]);
    let yaml = format!(
        "version: 1\nimports:\n  mcps:\n    - git: \"{}\"\n      ref: main\n",
        team.display()
    );
    init(&env, "version: 1\n");
    env.push(&yaml);
    env.ok(&["apply", "--yes"]);

    let dir = env.data.join("imports");
    let cited = dir.display().to_string();
    let cached = std::fs::read_dir(&dir).unwrap().next().unwrap().unwrap();
    let text = std::fs::read(cached.path()).unwrap();
    let target = env.root.path().join("target");
    let aged = std::time::SystemTime::now() - std::time::Duration::from_secs(60 * 86400);
    let age = |path: &Path| {
        std::fs::write(path, &text).unwrap();
        let file = std::fs::File::options().write(true).open(path).unwrap();
        file.set_modified(aged).unwrap();
    };
    let run_mcp = ["mcp-run", "a", "--", "sh", "-c", "exit 0"];
    for other in [0, THIRD] {
        std::fs::remove_dir_all(&dir).ok();
        // A file of that folder, and the entry `mcp-run` would mark as used.
        std::fs::create_dir(&target).unwrap();
        let kept = [target.join("passwd"), target.join(cached.file_name())];
        kept.iter().for_each(|path| age(path));
        lchown(&target, Some(other), Some(other)).unwrap();
        symlink(&target, &dir).unwrap();
        // A new commit, or `check` would stop before reading any import.
        env.push(&format!("{yaml}# {other}\n"));

        for args in [&["status"][..], &["check"], &["apply", "--yes"], &run_mcp] {
            let (ok, mut out) = env.agsync(args);
            // `check` runs from the schedule: it says what failed in its log.
            for log in find(&env.data, "check.log") {
                out.push_str(&std::fs::read_to_string(log).unwrap());
            }
            assert!(!ok && out.contains(&cited), "{args:?}: {out}");
            assert_eq!(std::fs::read_dir(&target).unwrap().count(), 2, "{out}");
            for path in &kept {
                let modified = std::fs::metadata(path).unwrap().modified().unwrap();
                assert_eq!(modified, aged, "{args:?}: {out}");
            }
        }
        // An entry not there yet: nothing is saved or evicted.
        std::fs::remove_file(&kept[1]).unwrap();
        let (ok, out) = env.agsync(&["status"]);
        assert!(!ok && out.contains(&cited), "{out}");
        assert!(kept[0].is_file(), "{out}");
        assert_eq!(std::fs::read_dir(&target).unwrap().count(), 1, "{out}");
        std::fs::remove_dir_all(&target).unwrap();
        std::fs::remove_file(&dir).unwrap();
    }
    // Leading nowhere: nothing is made behind it.
    symlink(&target, &dir).unwrap();
    let (ok, out) = env.agsync(&["status"]);
    assert!(!ok && out.contains(&cited), "{out}");
    assert!(!target.exists(), "{out}");
    std::fs::remove_file(&dir).unwrap();

    // To a folder of the user, it is their choice; their other files stay.
    std::fs::create_dir(&target).unwrap();
    age(&target.join("notes.txt"));
    give_away(&target);
    symlink(&target, &dir).unwrap();
    env.ok(&["apply", "--yes"]);
    env.ok(&run_mcp);
    assert!(target.join(cached.file_name()).is_file());
    assert!(target.join("notes.txt").is_file());
}

#[test]
fn a_data_folder_that_is_a_link_to_anothers_stops_every_command() {
    let Some(mut env) = sudo_env() else { return };
    init(&env, "version: 1\n");
    // The user's data, moved elsewhere: the link to it stays theirs to choose.
    let real = env.root.path().join("real");
    std::fs::rename(&env.data, &real).unwrap();
    let cited = env.data.display().to_string();
    let target = env.root.path().join("target");
    for other in [0, THIRD] {
        std::fs::create_dir(&target).unwrap();
        std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o755)).unwrap();
        lchown(&target, Some(other), Some(other)).unwrap();
        symlink(&target, &env.data).unwrap();

        for args in [
            &["status"][..],
            &["check"],
            &["apply", "--yes"],
            &["rollback", "--yes"],
            &["doctor"],
            &["hook"],
            &["migrate-legacy", "--yes"],
            &["uninstall", "--yes", "--purge"],
        ] {
            let (ok, out) = env.agsync(args);
            assert!(!ok && out.contains(&cited), "{args:?}: {out}");
            assert_eq!(std::fs::read_dir(&target).unwrap().count(), 0, "{out}");
            let found = std::fs::metadata(&target).unwrap();
            assert_eq!((found.uid(), found.mode() & 0o777), (other, 0o755));
        }
        std::fs::remove_dir(&target).unwrap();
        std::fs::remove_file(&env.data).unwrap();
    }
    // Leading nowhere, also when the name given ends in `/`.
    symlink(&target, &env.data).unwrap();
    for name in [cited.clone(), format!("{cited}/")] {
        env.vars.push(("AGSYNC_DATA_DIR".into(), name));
        let (ok, out) = env.agsync(&["apply", "--yes"]);
        assert!(!ok && out.contains(&cited), "{out}");
        assert!(!target.exists(), "{out}");
        env.vars.pop();
    }
    std::fs::remove_file(&env.data).unwrap();

    symlink(&real, &env.data).unwrap();
    env.ok(&["status"]);
    env.ok(&["apply", "--yes"]);
}

#[test]
fn a_refused_data_folder_does_not_hide_the_cron_line() {
    let Some(mut env) = sudo_env() else { return };
    init(&env, "version: 1\n");
    // A fake crontab, and no systemd: neither of the machine's is touched.
    let bin = env.root.path().join("cronbin");
    std::fs::create_dir(&bin).unwrap();
    let table = env.root.path().join("crontab.txt");
    let file = table.display();
    for (name, script) in [
        (
            "crontab",
            format!("if [ \"$1\" = -l ]; then cat '{file}'; else cat > '{file}'; fi"),
        ),
        ("systemctl", "exit 1".to_string()),
    ] {
        std::fs::write(bin.join(name), format!("#!/bin/sh\n{script}\n")).unwrap();
        std::fs::set_permissions(bin.join(name), std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    std::fs::write(&table, "").unwrap();
    env.path = Some(path_with(&["git", "sh"], &[bin]));
    env.vars.push((
        "AGSYNC_TEST_SCHEDULE_NAME".into(),
        "agsync-test-sudo".into(),
    ));
    let schedule = |args: &str| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_agsync"));
        cmd.args(["schedule", args]);
        env.isolate(&mut cmd);
        let out = cmd
            .env_remove("AGSYNC_TEST_SCHEDULE_FILE")
            .output()
            .unwrap();
        let text = [out.stdout, out.stderr].concat();
        (
            out.status.success(),
            String::from_utf8_lossy(&text).into_owned(),
        )
    };
    let (ok, out) = schedule("install");
    let line = std::fs::read_to_string(&table).unwrap();
    assert!(ok && line.contains("agsync-test-sudo"), "{out}{line}");

    let real = env.root.path().join("real");
    std::fs::rename(&env.data, &real).unwrap();
    let target = env.root.path().join("target");
    std::fs::create_dir(&target).unwrap();
    symlink(&target, &env.data).unwrap();
    for args in ["status", "remove"] {
        let (ok, out) = schedule(args);
        assert!(
            !ok && out.contains(&env.data.display().to_string()),
            "{args}: {out}"
        );
        assert_eq!(std::fs::read_to_string(&table).unwrap(), line, "{out}");
        assert_eq!(std::fs::read_dir(&target).unwrap().count(), 0, "{out}");
    }

    std::fs::remove_file(&env.data).unwrap();
    symlink(&real, &env.data).unwrap();
    let (ok, out) = schedule("remove");
    assert!(ok, "{out}");
    assert!(
        !std::fs::read_to_string(&table)
            .unwrap()
            .contains("agsync-test-sudo")
    );
}

#[test]
fn a_run_killed_mid_build_does_not_lock_the_user_out() {
    let Some(env) = sudo_env() else { return };
    // A source the user can read with their own git.
    let source = env.root.path().join("source");
    std::fs::create_dir(&source).unwrap();
    git(&source, &["init", "-q", "-b", "main"]);
    std::fs::write(source.join("server.js"), "x").unwrap();
    git(&source, &["add", "-A"]);
    git(&source, &["commit", "-q", "-m", "x"]);
    // The first build waits to be killed; the next ones pass.
    let mark = env.tmp.join("mark");
    let build = format!(
        "mkdir out && echo x > out/a && if [ ! -e {0} ]; then touch {0}; sleep 20; fi",
        mark.display()
    );
    init(
        &env,
        &format!(
            "version: 1\nmcps:\n  built:\n    command: node\n    args: [\"{{dir}}/server.js\"]\n    source: {{git: \"{}\", ref: main, build: [\"{build}\"]}}\n",
            source.display()
        ),
    );
    give_away(&source);
    give_away(&env.remote);
    let run = |user: bool| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_agsync"));
        cmd.args(["apply", "--yes"]);
        env.isolate(&mut cmd);
        if user {
            cmd.env_remove("SUDO_UID").uid(USER).gid(USER);
        }
        cmd
    };

    let mut root = run(false).process_group(0).spawn().unwrap();
    for _ in 0..600 {
        if mark.exists() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    assert!(mark.exists(), "o build não começou");
    let group = format!("-{}", root.id());
    let killed = Command::new("kill").args(["-9", "--", &group]).status();
    assert!(killed.unwrap().success());
    root.wait().unwrap();

    let out = run(true).output().unwrap();
    let text = common::text(&out);
    assert!(out.status.success(), "{text}");
    let built = find(&env.data, "server.js");
    assert!(built.iter().any(|file| owner(file) == USER), "{text}");
    // What was left stays where it is, without another word.
    let out = run(true).output().unwrap();
    let text = common::text(&out);
    assert!(out.status.success(), "{text}");
    assert!(!text.contains("sobra"), "{text}");
}

#[test]
fn a_config_the_cli_saves_while_planning_stays_the_users() {
    let Some(mut env) = sudo_env() else { return };
    let market = env.root.path().join("market");
    let plugin = market.join("plugins/p1/.claude-plugin");
    std::fs::create_dir_all(&plugin).unwrap();
    std::fs::write(
        plugin.join("plugin.json"),
        r#"{"name":"p1","version":"1.0.0"}"#,
    )
    .unwrap();
    std::fs::create_dir_all(market.join(".claude-plugin")).unwrap();
    std::fs::write(
        market.join(".claude-plugin/marketplace.json"),
        r#"{"name":"test-market","owner":{"name":"t"},"plugins":[{"name":"p1","source":"./plugins/p1","version":"1.0.0"}]}"#,
    )
    .unwrap();
    git(&market, &["init", "-q", "-b", "main"]);
    git(&market, &["add", "-A"]);
    git(&market, &["commit", "-q", "-m", "x"]);
    init(
        &env,
        &format!(
            "version: 1\nmcps: {{}}\nplugins:\n  - name: p1\n    marketplace: {{git: '{}', ref: main}}\n",
            market.display()
        ),
    );
    env.ok(&["apply", "--yes"]);
    let config = env.codex_dir.join("config.toml");
    assert_eq!(owner(&config), USER);

    env.vars.push(("FAKE_LIST_REWRITES".into(), "1".into()));
    for command in [&["status"][..], &["check"], &["apply", "--yes"]] {
        env.agsync(command);
        assert_eq!(owner(&config), USER, "{command:?}");
    }
}

#[test]
fn what_a_link_to_a_file_of_root_holds_stays_roots() {
    let Some(env) = sudo_env() else { return };
    init(&env, "version: 1\nmcps:\n  x:\n    command: node\n");
    // Files only root reads, behind links the user made.
    let private = env.root.path().join("rootonly");
    std::fs::create_dir(&private).unwrap();
    std::fs::set_permissions(&private, std::fs::Permissions::from_mode(0o755)).unwrap();
    let links = [
        (env.config.join("secrets.env"), "ROOT_ONLY=valor-7351\n"),
        (env.codex_dir.join("config.toml"), "note = \"valor-7351\"\n"),
    ];
    for (link, text) in &links {
        let target = private.join(link.file_name().unwrap());
        std::fs::write(&target, text).unwrap();
        std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o600)).unwrap();
        let _ = std::fs::remove_file(link);
        symlink(&target, link).unwrap();
        lchown(link, Some(USER), Some(USER)).unwrap();
    }

    env.agsync_with_input(&["secret", "set", "OTHER"], Some("v4lue\n"));
    env.ok(&["apply", "--yes"]);

    // The link stays, and the file behind it stays root's.
    let mut copies = vec![private.join("secrets.env")];
    let backups = std::fs::read_dir(env.data.join("backups")).unwrap();
    copies.extend(backups.map(|entry| entry.unwrap().path()));
    assert!(copies.len() > 1, "sem backup: {copies:?}");
    for copy in &copies {
        if std::fs::read_to_string(copy)
            .unwrap()
            .contains("valor-7351")
        {
            assert_eq!(owner(copy), 0, "{}", copy.display());
        }
    }
}

#[test]
fn secret_set_through_a_link_keeps_owner_and_mode_of_the_file() {
    let Some(env) = sudo_env() else { return };
    init(&env, "version: 1\nmcps:\n  x:\n    command: node\n");
    let folder = env.root.path().join("shared");
    std::fs::create_dir(&folder).unwrap();
    let target = folder.join("secrets.env");
    std::fs::write(&target, "SHARED=v4lue\n").unwrap();
    let link = env.config.join("secrets.env");
    let mode = |path: &Path, bits| {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(bits)).unwrap()
    };
    mode(&target, 0o644);
    mode(&folder, 0o755);
    let _ = std::fs::remove_file(&link);
    symlink(&target, &link).unwrap();
    lchown(&link, Some(USER), Some(USER)).unwrap();
    // A file of root, then of the user: the link stays and the file keeps owner and mode.
    for kept_by in [0, USER] {
        lchown(&target, Some(kept_by), Some(kept_by)).unwrap();
        env.agsync_with_input(&["secret", "set", "OTHER"], Some("v4lue\n"));
        assert_eq!(std::fs::read_link(&link).unwrap(), target);
        let found = std::fs::metadata(&target).unwrap();
        assert_eq!((found.uid(), found.mode() & 0o777), (kept_by, 0o644));
        let text = std::fs::read_to_string(&target).unwrap();
        assert!(text.contains("OTHER=v4lue"), "{text}");
    }
}

#[test]
fn what_a_link_to_a_file_of_another_user_holds_is_not_handed_over() {
    let Some(env) = sudo_env() else { return };
    init(&env, "version: 1\nmcps:\n  x:\n    command: node\n");
    let private = env.root.path().join("theirs");
    std::fs::create_dir(&private).unwrap();
    let link_to = |link: &Path, text: &str| {
        let target = private.join(link.file_name().unwrap());
        std::fs::write(&target, text).unwrap();
        std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o600)).unwrap();
        lchown(&target, Some(THIRD), Some(THIRD)).unwrap();
        let _ = std::fs::remove_file(link);
        symlink(&target, link).unwrap();
        lchown(link, Some(USER), Some(USER)).unwrap();
        target
    };
    let local = env.config.join("secrets.env");
    let target = link_to(&local, "THEIRS=valor-7351\n");

    let (ok, out) = env.agsync_with_input(&["secret", "set", "OTHER"], Some("v4lue\n"));
    assert!(!ok && out.contains(&local.display().to_string()), "{out}");
    assert!(out.contains("outro usuário"), "{out}");
    assert_eq!(std::fs::read_link(&local).unwrap(), target);
    assert_eq!(
        std::fs::read_to_string(&target).unwrap(),
        "THEIRS=valor-7351\n"
    );
    // Nothing left behind with the value in it.
    for entry in std::fs::read_dir(&env.config).unwrap() {
        let name = entry.unwrap().file_name().to_string_lossy().into_owned();
        assert!(!name.contains(".tmp-"), "{name}");
    }

    // The backup of a config behind such a link does not become the user's either.
    std::fs::remove_file(&local).unwrap();
    link_to(
        &env.codex_dir.join("config.toml"),
        "note = \"valor-7351\"\n",
    );
    env.ok(&["apply", "--yes"]);
    let backups: Vec<_> = find(&env.data.join("backups"), "config.toml");
    let all = std::fs::read_dir(env.data.join("backups")).unwrap();
    let held: Vec<_> = all
        .map(|entry| entry.unwrap().path())
        .chain(backups)
        .filter(|copy| std::fs::read_to_string(copy).is_ok_and(|text| text.contains("valor-7351")))
        .collect();
    assert!(!held.is_empty(), "sem backup");
    for copy in held {
        assert_eq!(owner(&copy), 0, "{}", copy.display());
    }
}

#[test]
fn what_a_file_of_another_user_holds_does_not_reach_the_users_config() {
    let Some(env) = sudo_env() else { return };
    let yaml = "version: 1\nmcps:\n  x:\n    url: https://example.com/mcp\n    headers: {X-Key: \"${THEIRS}\"}\n";
    init(&env, yaml);
    let private = env.root.path().join("theirs");
    std::fs::create_dir(&private).unwrap();
    let target = private.join("secrets.env");
    std::fs::write(&target, "THEIRS=valor-7351\n").unwrap();
    std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o600)).unwrap();
    lchown(&target, Some(THIRD), Some(THIRD)).unwrap();
    let local = env.config.join("secrets.env");

    // A link to it, and the file itself in the user's folder.
    for linked in [true, false] {
        let _ = std::fs::remove_file(&local);
        if linked {
            symlink(&target, &local).unwrap();
        } else {
            std::fs::copy(&target, &local).unwrap();
        }
        lchown(&local, Some(if linked { USER } else { THIRD }), None).unwrap();
        for command in [&["apply", "--yes"][..], &["status"], &["doctor"]] {
            let (ok, out) = env.agsync(command);
            assert!(!ok && out.contains(&local.display().to_string()), "{out}");
            assert!(out.contains("outro usuário"), "{out}");
            assert!(!out.contains("valor-7351"), "{out}");
        }
        let config = std::fs::read_to_string(env.codex_dir.join("config.toml"));
        assert!(!config.is_ok_and(|text| text.contains("valor-7351")));
    }

    // Plain `sudo` over folders of the user: `HOME` is root's, `SUDO_UID` says whose they are.
    lchown(&env.home, Some(0), Some(0)).unwrap();
    let (ok, out) = env.agsync(&["apply", "--yes"]);
    assert!(!ok && out.contains("outro usuário"), "{out}");
    let config = std::fs::read_to_string(env.codex_dir.join("config.toml"));
    assert!(!config.is_ok_and(|text| text.contains("valor-7351")));
    lchown(&env.home, Some(USER), Some(USER)).unwrap();

    // The config folder is a link to theirs: `secret set` does not take their file from them.
    let kept = env.root.path().join("kept");
    std::fs::rename(&env.config, &kept).unwrap();
    symlink(&private, &env.config).unwrap();
    for file in ["machine.toml", "secrets.env"] {
        let _ = std::fs::remove_file(private.join(file));
        std::fs::copy(kept.join(file), private.join(file)).unwrap();
        lchown(private.join(file), Some(THIRD), Some(THIRD)).unwrap();
    }
    lchown(&private, Some(THIRD), Some(THIRD)).unwrap();
    let (ok, out) = env.agsync_with_input(&["secret", "set", "OTHER"], Some("v4lue\n"));
    assert!(!ok && out.contains("outro usuário"), "{out}");
    assert_eq!(owner(&private.join("secrets.env")), THIRD);
    std::fs::remove_file(&env.config).unwrap();
    std::fs::rename(&kept, &env.config).unwrap();

    // A lock that is a link: root creates nothing behind it, and takes no file through it.
    let lock = env.config.join("secrets.env.lock");
    let (missing, theirs) = (private.join("missing"), private.join("theirs"));
    std::fs::write(&theirs, "").unwrap();
    lchown(&theirs, Some(THIRD), Some(THIRD)).unwrap();
    for target in [&missing, &theirs] {
        let _ = std::fs::remove_file(&lock);
        symlink(target, &lock).unwrap();
        let (ok, out) = env.agsync_with_input(&["secret", "set", "OTHER"], Some("v4lue\n"));
        assert!(!ok && out.contains("secrets.env.lock é um link"), "{out}");
    }
    assert!(!missing.exists());
    assert_eq!(owner(&theirs), THIRD);
    std::fs::remove_file(&lock).unwrap();

    // A log that is a link: `check` writes neither what is behind it nor what is not there.
    let log = env.data.join("logs").join("check.log");
    std::fs::write(&theirs, "deles\n").unwrap();
    std::fs::create_dir_all(log.parent().unwrap()).unwrap();
    for target in [&missing, &theirs] {
        let _ = std::fs::remove_file(&log);
        symlink(target, &log).unwrap();
        let (_, out) = env.agsync(&["check"]);
        assert!(out.contains("check.log é um link"), "{out}");
    }
    assert!(!missing.exists());
    assert_eq!(std::fs::read_to_string(&theirs).unwrap(), "deles\n");
    assert_eq!(owner(&theirs), THIRD);
    std::fs::remove_file(&log).unwrap();

    // Their own file still goes in.
    lchown(&local, Some(USER), Some(USER)).unwrap();
    env.ok(&["apply", "--yes"]);
    let config = std::fs::read_to_string(env.codex_dir.join("config.toml")).unwrap();
    assert!(config.contains("valor-7351"), "{config}");
}
