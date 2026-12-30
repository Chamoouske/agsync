//! `sudo -E`: root runs agsync in the user's folders, and what it creates there is the user's.
//! Only root can set this up, so for anyone else the test does nothing; CI is not root.
#![cfg(unix)]

mod common;

use std::os::unix::fs::{MetadataExt, chown, lchown};
use std::path::{Path, PathBuf};

use common::{Env, fake_bin, git, path_with};

const USER: u32 = 65534;

fn give_away(path: &Path) {
    lchown(path, Some(USER), Some(USER)).unwrap();
    if std::fs::symlink_metadata(path).unwrap().is_dir() {
        for entry in std::fs::read_dir(path).unwrap() {
            give_away(&entry.unwrap().path());
        }
    }
}

/// Everything under `path` that is still root's.
fn of_root(path: &Path, found: &mut Vec<PathBuf>) {
    let meta = std::fs::symlink_metadata(path).unwrap();
    if meta.uid() == 0 || meta.gid() == 0 {
        found.push(path.to_path_buf());
    }
    if meta.is_dir() {
        for entry in std::fs::read_dir(path).unwrap() {
            of_root(&entry.unwrap().path(), found);
        }
    }
}

#[test]
fn everything_root_creates_for_the_user_is_the_users() {
    let mut env = Env::new();
    if std::fs::metadata(env.root.path()).unwrap().uid() != 0 {
        return;
    }
    // For the test's own `git` on folders it has given away.
    // SAFETY: the only test of this binary.
    unsafe { std::env::set_var("SUDO_UID", USER.to_string()) };
    let bin = fake_bin(&env, &["codex"]);
    env.path = Some(path_with(&["git", "sh"], &[bin]));
    let log = env.root.path().join("fake.log");
    env.vars = vec![(
        "FAKE_AGENT_LOG".to_string(),
        log.to_string_lossy().to_string(),
    )];
    let source = env.root.path().join("source");
    std::fs::create_dir(&source).unwrap();
    git(&source, &["init", "-q", "-b", "main"]);
    std::fs::write(source.join("server.js"), "x").unwrap();
    git(&source, &["add", "-A"]);
    git(&source, &["commit", "-q", "-m", "x"]);
    git(&env.remote, &["init", "-q", "-b", "main"]);
    let skill = env.remote.join("skills/hello");
    std::fs::create_dir_all(&skill).unwrap();
    std::fs::write(skill.join("SKILL.md"), "---\nname: hello\n---\n").unwrap();
    env.push(&format!(
        "version: 1\nmcps:\n  built:\n    command: node\n    args: [\"{{dir}}/server.js\"]\n    source: {{git: \"{}\", ref: main, build: [\"mkdir out && echo x > out/a\"]}}\nskills:\n  - path: skills/hello\n",
        source.display()
    ));
    // As if a normal run had left the folders: empty, and the user's.
    give_away(env.root.path());

    let url = env.remote.to_string_lossy().to_string();
    env.ok(&["init", &url, "--profile", "work"]);
    env.agsync_with_input(&["secret", "set", "SUDO_TOKEN"], Some("valor-9137\n"));
    env.ok(&["apply", "--yes"]);
    env.agsync(&["check"]);
    // A second round, over what the first one left.
    std::fs::write(skill.join("SKILL.md"), "---\nname: hello\n---\nv2\n").unwrap();
    git(&env.remote, &["add", "-A"]);
    git(&env.remote, &["commit", "-q", "-m", "v2"]);
    env.ok(&["apply", "--yes"]);
    env.agsync(&["rollback", "--yes"]);
    env.agsync(&["hook", "install", "--yes"]);

    for made in [
        env.config.join("secrets.env"),
        env.data.join("state.json"),
        env.codex_dir.join("config.toml"),
    ] {
        assert!(made.exists(), "{}", made.display());
    }
    let mut left = Vec::new();
    of_root(env.root.path(), &mut left);
    // What the test itself writes as root: the second commit and the fake agent's log.
    left.retain(|path| *path != log && !path.starts_with(&env.remote));
    assert!(left.is_empty(), "ficaram do root: {left:#?}");
}
