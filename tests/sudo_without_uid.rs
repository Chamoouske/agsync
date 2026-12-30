//! Root without `SUDO_UID` (`su`, a container) in a user's `HOME`: a build that runs git still
//! works, and what was root's before a command stays root's. Only root can set this up, so for
//! anyone else the test does nothing; CI is not root.
#![cfg(unix)]

mod common;

use std::os::unix::fs::{MetadataExt, lchown};
use std::path::Path;

use common::{Env, fake_bin, git, path_with};

const USER: u32 = 65534;

fn owner(path: &Path) -> (u32, u32) {
    let meta = std::fs::symlink_metadata(path).unwrap();
    (meta.uid(), meta.gid())
}

#[test]
fn a_build_uses_git_and_root_files_stay_root() {
    let mut env = Env::new();
    if std::fs::metadata(env.root.path()).unwrap().uid() != 0 {
        return;
    }
    // SAFETY: the only test of this binary.
    unsafe { std::env::remove_var("SUDO_UID") };
    let bin = fake_bin(&env, &["codex"]);
    env.path = Some(path_with(&["git", "sh"], &[bin]));
    env.vars = vec![(
        "FAKE_AGENT_LOG".to_string(),
        env.root.path().join("fake.log").display().to_string(),
    )];
    let source = env.root.path().join("source");
    std::fs::create_dir(&source).unwrap();
    git(&source, &["init", "-q", "-b", "main"]);
    std::fs::write(source.join("server.js"), "x").unwrap();
    git(&source, &["add", "-A"]);
    git(&source, &["commit", "-q", "-m", "x"]);
    git(&env.remote, &["init", "-q", "-b", "main"]);
    let manifest = |arg: &str| {
        format!(
            "version: 1\nmcps:\n  built:\n    command: node\n    args: [\"{{dir}}/server.js\", \"{arg}\"]\n    source: {{git: \"{}\", ref: main, build: [\"git rev-parse HEAD\"]}}\n",
            source.display()
        )
    };
    env.push(&manifest("one"));
    // The user's `HOME` and config folders; the repos stay root's, as root's git reads them.
    for folder in [&env.home, &env.config, &env.data, &env.codex_dir, &env.tmp] {
        lchown(folder, Some(USER), Some(USER)).unwrap();
    }

    let url = env.remote.to_string_lossy().to_string();
    env.ok(&["init", &url, "--profile", "work"]);
    env.agsync_with_input(&["secret", "set", "SUDO_TOKEN"], Some("valor-9137\n"));
    env.ok(&["apply", "--yes"]);
    env.agsync(&["check"]);

    let roots = [
        env.config.join("secrets.env"),
        env.config.join("secrets.env.lock"),
        env.data.join("state.json"),
        env.data.join("agsync.lock"),
        env.data.join("logs").join("check.log"),
        env.codex_dir.join("config.toml"),
    ];
    for file in &roots {
        lchown(file, Some(0), Some(0)).unwrap();
    }
    env.push(&manifest("two"));
    env.agsync_with_input(&["secret", "set", "SUDO_TOKEN"], Some("valor-2846\n"));
    env.agsync(&["check"]);
    env.ok(&["apply", "--yes"]);
    let given: Vec<_> = roots.iter().filter(|file| owner(file) != (0, 0)).collect();
    assert!(given.is_empty(), "deixaram de ser do root: {given:#?}");
}
