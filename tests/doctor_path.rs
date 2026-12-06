//! `agsync doctor` with one and with two `agsync` in `PATH`: only more than one is a
//! warning, which names the active one and the command to remove the other.

mod common;

use std::path::{Path, PathBuf};

use common::{Env, path_with};

/// A folder under the env root holding a file named `agsync` that `PATH` lookup takes.
fn agsync_in(env: &Env, folder: &str) -> PathBuf {
    let dir = env.root.path().join(folder);
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join(format!("agsync{}", std::env::consts::EXE_SUFFIX));
    std::fs::write(&exe, "agsync").unwrap();
    make_executable(&exe);
    dir
}

#[cfg(unix)]
fn make_executable(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

#[cfg(not(unix))]
fn make_executable(_path: &Path) {}

fn doctor(env: &Env) -> String {
    let (_, out) = env.agsync(&["doctor"]);
    out
}

fn agsync_lines(out: &str) -> Vec<&str> {
    out.lines()
        .filter(|line| line.contains("agsync no PATH"))
        .collect()
}

#[test]
fn one_agsync_in_path_adds_nothing() {
    let mut env = Env::new();
    let only = agsync_in(&env, "only");
    env.path = Some(path_with(&["git"], &[only]));

    let out = doctor(&env);
    assert!(agsync_lines(&out).is_empty(), "{out}");
}

#[test]
fn two_agsync_in_path_warn_with_the_active_one_and_how_to_remove_the_other() {
    let mut env = Env::new();
    let first = agsync_in(&env, "app");
    let second = agsync_in(&env, "scoop").join("shims");
    std::fs::create_dir_all(&second).unwrap();
    let shim = second.join(format!("agsync{}", std::env::consts::EXE_SUFFIX));
    std::fs::write(&shim, "agsync").unwrap();
    make_executable(&shim);
    env.path = Some(path_with(
        &["git"],
        &[first.clone(), second.clone(), first.clone()],
    ));

    let out = doctor(&env);
    let lines = agsync_lines(&out);
    assert_eq!(lines.len(), 1, "{out}");
    let line = lines[0];
    assert!(line.starts_with("AVISO   2 agsync no PATH"), "{out}");
    let active = first.join(format!("agsync{}", std::env::consts::EXE_SUFFIX));
    let active = format!("o ativo e {}", active.display());
    assert!(line.contains(&active), "{out}");
    assert!(line.contains(&shim.display().to_string()), "{out}");
    let scoop = line.contains("`scoop uninstall agsync`");
    assert_eq!(scoop, cfg!(windows), "{out}");
    assert!(!line.contains("winget"), "{out}");
    assert!(shim.exists() && first.exists(), "doctor removed an agsync");
}

#[cfg(windows)]
#[test]
fn two_agsync_of_unknown_origin_show_both_removal_commands() {
    let mut env = Env::new();
    let first = agsync_in(&env, "one");
    let second = agsync_in(&env, "two");
    env.path = Some(path_with(&["git"], &[first, second]));

    let out = doctor(&env);
    let lines = agsync_lines(&out);
    assert_eq!(lines.len(), 1, "{out}");
    assert!(lines[0].contains("`scoop uninstall agsync`"), "{out}");
    assert!(
        lines[0].contains("`winget uninstall Chamoouske.agsync`"),
        "{out}"
    );
}

#[test]
fn three_agsync_in_path_are_one_warning_naming_the_active_and_both_others() {
    let mut env = Env::new();
    let dirs = [
        agsync_in(&env, "one"),
        agsync_in(&env, "two"),
        agsync_in(&env, "three"),
    ];
    env.path = Some(path_with(&["git"], &dirs));

    let out = doctor(&env);
    let lines = agsync_lines(&out);
    assert_eq!(lines.len(), 1, "{out}");
    let exe = |dir: &PathBuf| dir.join(format!("agsync{}", std::env::consts::EXE_SUFFIX));
    let line = lines[0];
    assert!(line.starts_with("AVISO   3 agsync no PATH"), "{out}");
    assert!(
        line.contains(&format!("o ativo e {}", exe(&dirs[0]).display())),
        "{out}"
    );
    assert!(line.contains(&exe(&dirs[1]).display().to_string()), "{out}");
    assert!(line.contains(&exe(&dirs[2]).display().to_string()), "{out}");
    assert!(line.contains("nada foi removido"), "{out}");
    assert!(dirs.iter().all(|dir| exe(dir).exists()));
}

#[test]
fn one_folder_listed_twice_is_still_one_agsync() {
    let mut env = Env::new();
    let only = agsync_in(&env, "only");
    env.path = Some(path_with(&["git"], &[only.clone(), only]));

    let out = doctor(&env);
    assert!(agsync_lines(&out).is_empty(), "{out}");
}

/// The same folder reached by another spelling: another case on Windows, a symlink elsewhere.
#[cfg(windows)]
fn same_folder(env: &Env, dir: &Path) -> PathBuf {
    let _ = env;
    PathBuf::from(dir.to_string_lossy().to_uppercase())
}

#[cfg(unix)]
fn same_folder(env: &Env, dir: &Path) -> PathBuf {
    let link = env.root.path().join("link");
    std::os::unix::fs::symlink(dir, &link).unwrap();
    link
}

#[test]
fn one_folder_reached_by_two_paths_is_still_one_agsync() {
    let mut env = Env::new();
    let only = agsync_in(&env, "only");
    let other = same_folder(&env, &only);
    env.path = Some(path_with(&["git"], &[only, other]));

    let out = doctor(&env);
    assert!(agsync_lines(&out).is_empty(), "{out}");
}

#[cfg(windows)]
#[test]
fn a_wrapper_next_to_agsync_in_the_same_folder_is_not_another_install() {
    let mut env = Env::new();
    let only = agsync_in(&env, "only");
    std::fs::write(only.join("agsync.cmd"), "@echo off\r\n").unwrap();
    env.path = Some(path_with(&["git"], &[only]));

    let out = doctor(&env);
    assert!(agsync_lines(&out).is_empty(), "{out}");
}

#[cfg(not(windows))]
#[test]
fn two_agsync_off_windows_name_no_windows_package_manager() {
    let mut env = Env::new();
    let first = agsync_in(&env, "one");
    let second = agsync_in(&env, "two");
    env.path = Some(path_with(&["git"], &[first, second]));

    let out = doctor(&env);
    let lines = agsync_lines(&out);
    assert_eq!(lines.len(), 1, "{out}");
    assert!(!lines[0].contains("scoop"), "{out}");
    assert!(!lines[0].contains("winget"), "{out}");
    assert!(lines[0].contains("apague"), "{out}");
}
