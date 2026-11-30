//! Steps 3 and 4 of the first-use assistant, as the app calls them: the check is registered for
//! the CLI next to the app, and the hook goes only in the shells that were marked. Everything
//! runs in a temp HOME with the file scheduler and fake shells; no real task, profile or
//! schedule is touched.
//!
//! One test only: it moves this process into an isolated [`Env`].

mod common;

use std::process::Command;

use agsync_core::init::{self, Scheduling};
use agsync_core::shell::{self, Hooked};
use common::{Env, fake_bin};

/// Copies the environment [`Env::isolate`] gives a child into this process.
fn enter(env: &Env) {
    let mut cmd = Command::new("agsync");
    env.isolate(&mut cmd);
    for (key, value) in cmd.get_envs() {
        match value {
            Some(value) => unsafe { std::env::set_var(key, value) },
            None => unsafe { std::env::remove_var(key) },
        }
    }
}

#[test]
fn the_assistant_schedules_the_cli_and_hooks_only_the_marked_shells() {
    let mut env = Env::new();
    let bin = fake_bin(&env, &["bash", "zsh", "fish"]);
    env.path = Some(std::env::join_paths([bin]).unwrap());
    enter(&env);

    let cli = env
        .root
        .path()
        .join("app")
        .join(format!("agsync{}", std::env::consts::EXE_SUFFIX));

    // Step 3: the schedule is the one of the CLI given, not of the running binary.
    let Scheduling::Scheduled(scheduled) = init::schedule_exe(&cli) else {
        panic!("o agendamento deveria ter dado certo");
    };
    assert_eq!(scheduled.exe, cli);
    assert_eq!(scheduled.minutes, 15);
    let saved = std::fs::read_to_string(env.schedule_file()).unwrap();
    assert!(saved.starts_with(&cli.display().to_string()), "{saved}");

    // Step 4: the candidates say the profile and the backup folder, and none is hooked yet.
    let bashrc = env.home.join(".bashrc");
    std::fs::write(&bashrc, "export A=1\n").unwrap();
    let found = shell::candidates().unwrap();
    let names: Vec<&str> = found.iter().map(|c| c.shell.as_str()).collect();
    assert_eq!(names, ["bash", "zsh", "fish"]);
    assert!(found.iter().all(|c| !c.hooked));
    let bash = &found[0];
    assert_eq!(bash.profile, bashrc);
    assert_eq!(bash.backups, env.data.join("backups"));

    // Only bash was marked: zsh and fish are left alone, and bash is copied before it changes.
    let marked = ["bash".to_string(), "nope".to_string()];
    let done = shell::install_in(&cli, &marked).unwrap();
    assert!(
        matches!(&done[0], Hooked::Installed { shell, .. } if shell == "bash"),
        "{done:?}"
    );
    assert!(
        matches!(&done[1], Hooked::NoProfile { shell } if shell == "nope"),
        "{done:?}"
    );
    let text = std::fs::read_to_string(&bashrc).unwrap();
    assert!(
        text.starts_with("export A=1\n# >>> agsync hook >>>"),
        "{text}"
    );
    assert!(text.contains(&cli.display().to_string()), "{text}");
    assert!(!env.home.join(".zshrc").exists());
    assert_eq!(common::count(&env.data.join("backups")), 1);

    // It is already there: nothing changes and no second backup is taken.
    let again = shell::install_in(&cli, &["bash".to_string()]).unwrap();
    assert!(
        matches!(&again[0], Hooked::AlreadyThere { .. }),
        "{again:?}"
    );
    assert_eq!(common::count(&env.data.join("backups")), 1);
    let hooked: Vec<bool> = shell::candidates()
        .unwrap()
        .iter()
        .map(|c| c.hooked)
        .collect();
    assert_eq!(hooked, [true, false, false]);
}
