//! Ssh with a passphrase key outside the ssh-agent: every command fails fast with the
//! ssh-agent hint, never asking for the passphrase. A fake ssh stands in.

mod common;

use common::{Env, path_with};

#[test]
fn ssh_key_outside_agent_fails_fast_with_hint() {
    let mut env = Env::new();
    env.path = Some(path_with(&["git", "sh"], &[]));
    let mark = env.root.path().join("prompted");
    let mark_text = mark.to_string_lossy().replace('\\', "/");
    let fake = env.root.path().join("fake-ssh");
    let script = format!(
        "case \"$*\" in *BatchMode=yes*) echo 'git@h: Permission denied (publickey).' >&2; exit 255;; esac\ntouch '{mark_text}'\nexit 1\n"
    );
    std::fs::write(&fake, script).unwrap();
    let fake_text = fake.to_string_lossy().replace('\\', "/");
    env.vars = vec![("GIT_SSH_COMMAND".to_string(), format!("sh '{fake_text}'"))];

    let url = "ssh://git@agsync.invalid/config.git";
    for args in [
        vec!["init", url, "--profile", "work"],
        vec!["check"],
        vec!["apply", "--yes"],
        vec!["doctor"],
    ] {
        let (_, out) = env.agsync(&args);
        let text = match args[0] {
            "check" => env.check_log(),
            _ => out,
        };
        assert_eq!(
            text.matches("ssh-add").count(),
            1,
            "agsync {args:?}:\n{text}"
        );
        assert_eq!(
            text.matches("cadastrada no servidor").count(),
            1,
            "agsync {args:?}:\n{text}"
        );
    }
    assert!(!mark.exists(), "ssh was run without BatchMode");
}

#[test]
fn ssh_timeout_in_check_is_logged_with_the_timeout_hint() {
    let mut env = Env::new();
    env.path = Some(path_with(&["git", "sh"], &[]));
    let fake = env.root.path().join("fake-ssh");
    std::fs::write(
        &fake,
        "echo 'ssh: connect to host h port 22: Connection timed out' >&2\nexit 255\n",
    )
    .unwrap();
    let fake_text = fake.to_string_lossy().replace('\\', "/");
    env.vars = vec![("GIT_SSH_COMMAND".to_string(), format!("sh '{fake_text}'"))];

    let url = "ssh://git@agsync.invalid/config.git";
    let text = format!("repo = '{url}'\nref = 'main'\nprofiles = ['work']\n");
    std::fs::create_dir_all(&env.config).unwrap();
    std::fs::write(env.config.join("machine.toml"), text).unwrap();

    env.ok(&["check"]);
    let log = env.check_log();
    assert!(log.contains("remoto inacessivel"), "{log}");
    assert!(log.contains("Connection timed out"), "{log}");
    assert_eq!(log.matches("tempo esgotado").count(), 1, "{log}");
}
