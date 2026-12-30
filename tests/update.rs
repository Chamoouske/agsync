//! End to end for `agsync update`, and for `check` and `hook` saying nothing of new
//! versions: a local git repo with `vX.Y.Z` tags stands in for the release repo.

mod common;

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

use common::{Env, fake_bin, git, path_with};

const CURRENT: &str = env!("CARGO_PKG_VERSION");

fn setup() -> Env {
    let mut env = Env::new();
    let bin = fake_bin(&env, &["codex"]);
    env.path = Some(path_with(&["git", "sh", "curl"], &[bin]));
    let log = env.root.path().join("fake.log");
    env.vars = vec![(
        "FAKE_AGENT_LOG".to_string(),
        log.to_string_lossy().to_string(),
    )];
    git(&env.remote, &["init", "-q", "-b", "main"]);
    env.push("version: 1\nmcps:\n  echo:\n    command: node\n");
    let url = env.remote.to_string_lossy().to_string();
    env.ok(&["init", &url, "--profile", "work"]);
    env
}

/// A git repo under the env root with one commit and these tags.
fn releases(env: &Env, name: &str, tags: &[&str]) -> PathBuf {
    let dir = env.root.path().join(name);
    std::fs::create_dir_all(&dir).unwrap();
    git(&dir, &["init", "-q", "-b", "main"]);
    std::fs::write(dir.join("README"), "x").unwrap();
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-q", "-m", "x"]);
    for tag in tags {
        git(&dir, &["tag", tag]);
    }
    dir
}

fn use_releases(env: &mut Env, dir: &Path) {
    env.vars.retain(|(key, _)| key != "AGSYNC_RELEASES_URL");
    env.vars.push((
        "AGSYNC_RELEASES_URL".to_string(),
        dir.to_string_lossy().to_string(),
    ));
}

fn update_notices(env: &Env) -> Vec<String> {
    env.notifications()
        .into_iter()
        .filter(|n| n.contains("disponível"))
        .collect()
}

#[test]
fn check_neither_records_nor_notifies_a_new_version() {
    let mut env = setup();
    let repo = releases(&env, "releases", &["v0.0.1", "v99.0.0"]);
    use_releases(&mut env, &repo);

    env.ok(&["check"]);
    assert!(update_notices(&env).is_empty(), "{:?}", env.notifications());
    assert!(env.pending().is_some(), "config check did not run");
    let log = env.check_log();
    assert!(!log.contains("versão nova do agsync"), "{log}");
    assert!(!log.contains("disponível"), "{log}");
}

#[test]
fn a_leftover_update_json_is_ignored_by_hook_status_and_doctor() {
    let env = setup();
    for text in [
        "{\"version\": \"99.0.0\", \"notified\": true}",
        "{not json",
        "",
    ] {
        std::fs::write(env.data.join("update.json"), text).unwrap();
        let hook = env.ok(&["hook"]);
        assert!(!hook.contains("disponível"), "{text}: {hook}");
        let status = env.ok(&["status"]);
        assert!(!status.contains("disponível"), "{text}: {status}");
        let (_, doctor) = env.agsync(&["doctor"]);
        assert!(
            doctor.contains(&format!("info    agsync {CURRENT}")),
            "{doctor}"
        );
        assert!(!doctor.contains("disponível"), "{text}: {doctor}");
    }
}

#[cfg(windows)]
const ASSET: &str = "agsync-x86_64-pc-windows-msvc.exe";
#[cfg(not(windows))]
const ASSET: &str = "agsync-x86_64-unknown-linux-musl";

/// A copy of the agsync under test, so that an update never touches cargo's binary.
fn agsync_copy(env: &Env) -> PathBuf {
    agsync_copy_in(env, "bin")
}

/// A copy of the agsync binary under `dir`, relative to the test root.
fn agsync_copy_in(env: &Env, dir: &str) -> PathBuf {
    let dir = env.root.path().join(dir);
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join(format!("agsync{}", std::env::consts::EXE_SUFFIX));
    std::fs::copy(env!("CARGO_BIN_EXE_agsync"), &exe).unwrap();
    exe
}

/// Release `version` with `asset` as the binary and `hash` in `SHA256SUMS`; the
/// `AGSYNC_INSTALL_BASE_URL` is a `file://` url for curl.
fn publish(env: &mut Env, version: &str, asset: &[u8], hash: &str) {
    let base = env.root.path().join("release-files");
    let dir = base.join("download").join(format!("v{version}"));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(ASSET), asset).unwrap();
    std::fs::write(dir.join("SHA256SUMS"), format!("{hash}  {ASSET}\n")).unwrap();
    let path = base.to_string_lossy().replace('\\', "/");
    let url = format!("file:///{}", path.trim_start_matches('/'));
    env.vars.push(("AGSYNC_INSTALL_BASE_URL".to_string(), url));
    let repo = releases(env, "releases", &[&format!("v{version}")]);
    use_releases(env, &repo);
}

/// File names in `dir`, sorted.
fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
        .collect();
    names.sort();
    names
}

fn run(env: &Env, exe: &Path, args: &[&str]) -> (bool, String) {
    let (code, text) = run_code(env, exe, args);
    (code == Some(0), text)
}

/// Runs `exe` with the env; `SCOOP` and `SCOOP_GLOBAL` come only from `env.vars`.
fn run_code(env: &Env, exe: &Path, args: &[&str]) -> (Option<i32>, String) {
    let mut cmd = std::process::Command::new(exe);
    cmd.args(args)
        .env_remove("SCOOP")
        .env_remove("SCOOP_GLOBAL");
    env.isolate(&mut cmd);
    let out = cmd.output().unwrap();
    let text = common::text(&out);
    eprintln!("$ {} {}\n{text}", exe.display(), args.join(" "));
    (out.status.code(), text)
}

/// A `scoop` first in `PATH` that exits with `FAKE_SCOOP_EXIT`.
fn fake_scoop(env: &mut Env) {
    let dir = env.root.path().join("scoop-bin");
    std::fs::create_dir_all(&dir).unwrap();
    if cfg!(windows) {
        std::fs::write(dir.join("scoop.cmd"), "@exit /b %FAKE_SCOOP_EXIT%\r\n").unwrap();
    } else {
        let script = dir.join("scoop");
        std::fs::write(&script, "#!/bin/sh\nexit \"$FAKE_SCOOP_EXIT\"\n").unwrap();
        make_executable(&script);
    }
    let old = env.path.clone().unwrap_or_default();
    let dirs = std::iter::once(dir).chain(std::env::split_paths(&old));
    env.path = Some(std::env::join_paths(dirs).unwrap());
}

#[cfg(unix)]
fn make_executable(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

#[cfg(not(unix))]
fn make_executable(_path: &Path) {}

fn set_var(env: &mut Env, key: &str, value: &str) {
    env.vars.retain(|(k, _)| k != key);
    env.vars.push((key.to_string(), value.to_string()));
}

#[test]
fn update_from_scoop_prints_the_scoop_command() {
    let mut env = setup();
    let exe = agsync_copy(&env);
    let repo = releases(&env, "releases", &["v99.0.0"]);
    use_releases(&mut env, &repo);
    fake_scoop(&mut env);
    set_var(&mut env, "FAKE_SCOOP_EXIT", "3");
    let scoop_root = exe.parent().unwrap().to_string_lossy().to_string();
    set_var(&mut env, "SCOOP", &scoop_root);
    let before = std::fs::read(&exe).unwrap();

    let (code, out) = run_code(&env, &exe, &["update", "--yes"]);
    assert_eq!(code, Some(0), "scoop was run: {out}");
    assert!(out.contains("scoop update agsync"), "{out}");
    assert_eq!(
        std::fs::read(&exe).unwrap(),
        before,
        "scoop install was replaced"
    );
}

#[test]
fn update_next_to_the_desktop_app_points_to_the_app_and_changes_nothing() {
    let mut env = setup();
    let exe = agsync_copy(&env);
    let app = exe.with_file_name(format!("agsync-desktop{}", std::env::consts::EXE_SUFFIX));
    std::fs::write(&app, "app").unwrap();
    publish(
        &mut env,
        "99.0.0",
        b"x",
        &agsync_core::hash::hash_bytes(b"x"),
    );
    let before = std::fs::read(&exe).unwrap();

    let (code, out) = run_code(&env, &exe, &["update", "--yes"]);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("instalado com o app agsync-desktop"), "{out}");
    assert!(out.contains("Atualizar agsync na bandeja"), "{out}");
    assert!(out.contains("deb novo da release"), "{out}");
    assert_eq!(
        out.contains("winget upgrade Chamoouske.agsync"),
        cfg!(windows),
        "{out}"
    );
    assert_eq!(
        std::fs::read(&exe).unwrap(),
        before,
        "the app's CLI was replaced"
    );
    assert_eq!(common::count(exe.parent().unwrap()), 2);
}

#[cfg(windows)]
#[test]
fn update_from_winget_prints_the_winget_command_and_changes_nothing() {
    let mut env = setup();
    let exe = agsync_copy_in(&env, "WinGet/Packages/Chamoouske.agsync");
    publish(
        &mut env,
        "99.0.0",
        b"x",
        &agsync_core::hash::hash_bytes(b"x"),
    );
    let before = std::fs::read(&exe).unwrap();

    let (code, out) = run_code(&env, &exe, &["update", "--yes"]);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("instalado pelo WinGet"), "{out}");
    assert!(out.contains("winget upgrade Chamoouske.agsync"), "{out}");
    assert!(out.contains("winget uninstall Chamoouske.agsync"), "{out}");
    assert_eq!(
        std::fs::read(&exe).unwrap(),
        before,
        "the WinGet install was replaced"
    );
    assert_eq!(common::count(exe.parent().unwrap()), 1);
}

#[cfg(windows)]
#[test]
fn update_from_the_winget_links_folder_prints_the_winget_command() {
    let mut env = setup();
    let exe = agsync_copy_in(&env, "Microsoft/WinGet/Links");
    publish(
        &mut env,
        "99.0.0",
        b"x",
        &agsync_core::hash::hash_bytes(b"x"),
    );
    let before = std::fs::read(&exe).unwrap();

    let (code, out) = run_code(&env, &exe, &["update", "--yes"]);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("winget upgrade Chamoouske.agsync"), "{out}");
    assert_eq!(std::fs::read(&exe).unwrap(), before);
}

#[cfg(windows)]
#[test]
fn winget_beats_the_desktop_app_when_both_match() {
    let mut env = setup();
    let exe = agsync_copy_in(&env, "WinGet/Packages/Chamoouske.agsync");
    let app = exe.with_file_name(format!("agsync-desktop{}", std::env::consts::EXE_SUFFIX));
    std::fs::write(&app, "app").unwrap();
    publish(
        &mut env,
        "99.0.0",
        b"x",
        &agsync_core::hash::hash_bytes(b"x"),
    );

    let (code, out) = run_code(&env, &exe, &["update", "--yes"]);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("instalado pelo WinGet"), "{out}");
    assert!(!out.contains("instalado com o app agsync-desktop"), "{out}");
}

#[test]
fn scoop_beats_winget_when_both_match() {
    let mut env = setup();
    let exe = agsync_copy_in(&env, "WinGet/Packages/Chamoouske.agsync");
    let repo = releases(&env, "releases", &["v99.0.0"]);
    use_releases(&mut env, &repo);
    fake_scoop(&mut env);
    set_var(&mut env, "FAKE_SCOOP_EXIT", "3");
    let scoop_root = env.root.path().join("WinGet").to_string_lossy().to_string();
    set_var(&mut env, "SCOOP", &scoop_root);
    let before = std::fs::read(&exe).unwrap();

    let (code, out) = run_code(&env, &exe, &["update", "--yes"]);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("scoop update agsync"), "{out}");
    assert!(!out.contains("winget upgrade"), "{out}");
    assert_eq!(std::fs::read(&exe).unwrap(), before);
}

#[test]
fn winget_at_the_latest_version_says_nothing_about_winget() {
    let mut env = setup();
    let exe = agsync_copy_in(&env, "WinGet/Packages/Chamoouske.agsync");
    let repo = releases(&env, "releases", &["v0.0.1"]);
    use_releases(&mut env, &repo);

    let (code, out) = run_code(&env, &exe, &["update", "--yes"]);
    assert_eq!(code, Some(0), "{out}");
    assert!(
        out.contains(&format!("agsync {CURRENT} já é a última versão")),
        "{out}"
    );
    assert!(!out.to_lowercase().contains("winget"), "{out}");
}

#[test]
fn update_refuses_a_wrong_hash_and_changes_nothing() {
    let mut env = setup();
    let exe = agsync_copy(&env);
    let before = std::fs::read(&exe).unwrap();
    let wrong = "0".repeat(64);
    publish(&mut env, "99.0.0", b"not agsync", &wrong);

    let (ok, out) = run(&env, &exe, &["update", "--yes"]);
    assert!(!ok, "{out}");
    assert!(out.contains("não confere"), "{out}");
    assert!(out.contains("nada foi trocado"), "{out}");
    assert_eq!(std::fs::read(&exe).unwrap(), before);
    assert_eq!(common::count(exe.parent().unwrap()), 1);
}

#[test]
fn update_without_terminal_needs_yes() {
    let mut env = setup();
    let exe = agsync_copy(&env);
    publish(
        &mut env,
        "99.0.0",
        b"x",
        &agsync_core::hash::hash_bytes(b"x"),
    );
    let (ok, out) = run(&env, &exe, &["update"]);
    assert!(!ok, "{out}");
    assert!(out.contains("rode `agsync update --yes`"), "{out}");
}

#[test]
fn update_at_the_latest_version_does_nothing() {
    let mut env = setup();
    let repo = releases(&env, "releases", &["v0.0.1"]);
    use_releases(&mut env, &repo);
    let out = env.ok(&["update", "--yes"]);
    assert!(
        out.contains(&format!("agsync {CURRENT} já é a última versão")),
        "{out}"
    );
}

#[test]
fn update_from_a_release_repo_without_version_tags_says_so() {
    let mut env = setup();
    let repo = releases(&env, "releases", &["nightly", "v1.2", "release-9.9.9"]);
    use_releases(&mut env, &repo);
    let (ok, out) = env.agsync(&["update", "--yes"]);
    assert!(!ok, "{out}");
    assert!(out.contains("nenhuma tag vX.Y.Z"), "{out}");
}

#[test]
fn sha256sums_without_the_asset_changes_nothing() {
    let mut env = setup();
    let exe = agsync_copy(&env);
    let before = std::fs::read(&exe).unwrap();
    publish(
        &mut env,
        "99.0.0",
        b"x",
        &agsync_core::hash::hash_bytes(b"x"),
    );
    let sums = env
        .root
        .path()
        .join("release-files/download/v99.0.0/SHA256SUMS");
    let other = format!("{}  agsync.json\n", "a".repeat(64));
    std::fs::write(sums, other).unwrap();

    let (ok, out) = run(&env, &exe, &["update", "--yes"]);
    assert!(!ok, "{out}");
    assert!(
        out.contains(&format!("SHA256SUMS não tem {ASSET}")),
        "{out}"
    );
    assert_eq!(std::fs::read(&exe).unwrap(), before);
    assert_eq!(names(exe.parent().unwrap()).len(), 1);
}

#[test]
fn update_swaps_in_the_checked_binary() {
    let mut env = setup();
    let exe = agsync_copy(&env);
    let new = std::fs::read(env!("CARGO_BIN_EXE_agsync")).unwrap();
    let hash = agsync_core::hash::hash_bytes(&new);
    publish(&mut env, "99.0.0", &new, &hash.to_uppercase());

    let (ok, out) = run(&env, &exe, &["update", "--yes"]);
    assert!(ok, "{out}");
    assert!(out.contains("agsync atualizado para 99.0.0"), "{out}");
    assert_eq!(
        agsync_core::hash::hash_bytes(&std::fs::read(&exe).unwrap()),
        hash
    );
    let expected: &[&str] = if cfg!(windows) {
        &["agsync.exe", "agsync.exe.old"]
    } else {
        &["agsync"]
    };
    assert_eq!(names(exe.parent().unwrap()), expected);
    assert!(run(&env, &exe, &["--version"]).0);
    let (ok, hook) = run(&env, &exe, &["hook"]);
    assert!(ok, "{hook}");
    assert!(!hook.contains("disponível"), "{hook}");
}

#[test]
fn update_of_a_tag_without_binaries_says_so_and_changes_nothing() {
    let mut env = setup();
    let exe = agsync_copy(&env);
    let before = std::fs::read(&exe).unwrap();
    publish(
        &mut env,
        "99.0.0",
        b"x",
        &agsync_core::hash::hash_bytes(b"x"),
    );
    let repo = releases(&env, "newer-releases", &["v99.0.0", "v99.0.1"]);
    use_releases(&mut env, &repo);

    let (ok, out) = run(&env, &exe, &["update", "--yes"]);
    assert!(!ok, "{out}");
    assert!(out.contains("release v99.0.1 ainda sem binários"), "{out}");
    assert_eq!(std::fs::read(&exe).unwrap(), before);
    assert_eq!(common::count(exe.parent().unwrap()), 1);
}

#[test]
fn update_to_a_binary_that_does_not_run_restores_the_old_one() {
    let mut env = setup();
    let exe = agsync_copy(&env);
    let before = std::fs::read(&exe).unwrap();
    publish(
        &mut env,
        "99.0.0",
        b"x",
        &agsync_core::hash::hash_bytes(b"x"),
    );

    let (ok, out) = run(&env, &exe, &["update", "--yes"]);
    assert!(!ok, "{out}");
    assert!(out.contains("não executa depois da troca"), "{out}");
    assert!(out.contains("a versão anterior foi restaurada"), "{out}");
    assert_eq!(std::fs::read(&exe).unwrap(), before);
    assert_eq!(names(exe.parent().unwrap()).len(), 1);
    assert!(run(&env, &exe, &["--version"]).0);
}

#[test]
fn update_next_to_the_desktop_app_at_the_latest_version_says_so() {
    let mut env = setup();
    let exe = agsync_copy(&env);
    let app = exe.with_file_name(format!("agsync-desktop{}", std::env::consts::EXE_SUFFIX));
    std::fs::write(&app, "app").unwrap();
    let repo = releases(&env, "releases", &["v0.0.1"]);
    use_releases(&mut env, &repo);
    let before = std::fs::read(&exe).unwrap();

    let (code, out) = run_code(&env, &exe, &["update", "--yes"]);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("já é a última versão"), "{out}");
    assert!(!out.contains("instalador"), "{out}");
    assert_eq!(std::fs::read(&exe).unwrap(), before);
}

#[test]
fn update_with_a_folder_named_like_the_app_is_not_left_to_the_installer() {
    let mut env = setup();
    let exe = agsync_copy(&env);
    let app = exe.with_file_name(format!("agsync-desktop{}", std::env::consts::EXE_SUFFIX));
    std::fs::create_dir(&app).unwrap();
    publish(
        &mut env,
        "99.0.0",
        b"x",
        &agsync_core::hash::hash_bytes(b"x"),
    );

    let (_, out) = run_code(&env, &exe, &["update", "--yes"]);
    assert!(!out.contains("instalado com o app"), "{out}");
}

#[test]
fn check_with_a_leftover_update_json_leaves_it_alone_and_stays_quiet() {
    let mut env = setup();
    let repo = releases(&env, "releases", &["v0.0.1", "v99.0.0"]);
    use_releases(&mut env, &repo);
    let leftover = env.data.join("update.json");
    let text = "{\"version\": \"99.0.0\", \"notified\": false}";
    std::fs::write(&leftover, text).unwrap();

    env.ok(&["check"]);
    assert!(update_notices(&env).is_empty(), "{:?}", env.notifications());
    assert_eq!(std::fs::read_to_string(&leftover).unwrap(), text);
}

#[test]
fn update_with_a_leftover_update_json_swaps_and_leaves_it_alone() {
    let mut env = setup();
    let exe = agsync_copy(&env);
    let new = std::fs::read(env!("CARGO_BIN_EXE_agsync")).unwrap();
    let hash = agsync_core::hash::hash_bytes(&new);
    publish(&mut env, "99.0.0", &new, &hash);
    let leftover = env.data.join("update.json");
    let text = "{not json";
    std::fs::write(&leftover, text).unwrap();

    let (ok, out) = run(&env, &exe, &["update", "--yes"]);
    assert!(ok, "{out}");
    assert!(out.contains("agsync atualizado para 99.0.0"), "{out}");
    assert_eq!(std::fs::read_to_string(&leftover).unwrap(), text);
}

#[test]
fn update_at_the_latest_version_with_a_leftover_update_json_does_nothing() {
    let mut env = setup();
    let exe = agsync_copy(&env);
    let repo = releases(&env, "releases", &[&format!("v{CURRENT}")]);
    use_releases(&mut env, &repo);
    std::fs::write(env.data.join("update.json"), "").unwrap();
    let before = std::fs::read(&exe).unwrap();

    let (ok, out) = run(&env, &exe, &["update", "--yes"]);
    assert!(ok, "{out}");
    assert_eq!(std::fs::read(&exe).unwrap(), before);
    assert_eq!(names(exe.parent().unwrap()).len(), 1);
}

/// Accepts connections and never answers them; they stay open while the test runs.
fn silent_server() -> u16 {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        let _held: Vec<_> = listener.incoming().collect();
    });
    port
}

#[test]
fn update_gives_up_on_a_server_that_never_answers_and_changes_nothing() {
    let mut env = setup();
    let exe = agsync_copy(&env);
    let repo = releases(&env, "releases", &["v99.0.0"]);
    use_releases(&mut env, &repo);
    let base = format!("https://127.0.0.1:{}", silent_server());
    set_var(&mut env, "AGSYNC_INSTALL_BASE_URL", &base);
    let before = std::fs::read(&exe).unwrap();

    let mut cmd = std::process::Command::new(&exe);
    cmd.args(["update", "--yes"])
        .env_remove("SCOOP")
        .env_remove("SCOOP_GLOBAL");
    env.isolate(&mut cmd);
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = cmd.spawn().unwrap();
    let deadline = Instant::now() + Duration::from_secs(120);
    while child.try_wait().unwrap().is_none() {
        if Instant::now() > deadline {
            child.kill().unwrap();
            panic!("update ainda esperava o servidor depois de 120 s");
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    let out = child.wait_with_output().unwrap();
    let text = common::text(&out);

    assert!(!out.status.success(), "{text}");
    assert!(text.contains("não respondeu a tempo"), "{text}");
    assert!(text.contains("Nada foi trocado"), "{text}");
    assert_eq!(std::fs::read(&exe).unwrap(), before);
    assert_eq!(names(exe.parent().unwrap()).len(), 1);
}
