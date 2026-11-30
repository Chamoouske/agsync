//! The two steps of the assistant of the app that come before anything is installed: the test of the
//! repo (`init::probe`) and the write of `machine.toml` (`init::save_new`). In process, against a
//! local repo, with the folders of a temp setup: nothing of the user is read or written.

mod common;

use agsync_core::init::{Access, Options, Yaml, probe, save_new};
use agsync_core::machine::Machine;
use agsync_core::paths::Dirs;
use common::{Env, git};

fn dirs(env: &Env) -> Dirs {
    Dirs {
        config: env.config.clone(),
        data: env.data.clone(),
    }
}

fn machine(url: &str) -> Machine {
    Machine::new(url.to_string(), None, vec!["work".to_string()])
}

fn repo(env: &Env, yaml: &str) -> String {
    git(&env.remote, &["init", "-q", "-b", "main"]);
    env.push(yaml);
    env.remote.to_string_lossy().to_string()
}

#[test]
fn a_reachable_repo_with_a_valid_yaml_says_its_commit_and_profiles() {
    let env = Env::new();
    let url = repo(
        &env,
        "version: 1\nprofiles: [work, home]\nsilentUpdate: true\nmcps:\n  echo:\n    command: node\n",
    );
    let head = git(&env.remote, &["rev-parse", "HEAD"]);
    let result = probe(&dirs(&env), &machine(&url));
    assert_eq!(
        result.access,
        Access::Reachable {
            commit: head.clone()
        }
    );
    assert_eq!(
        result.yaml,
        Some(Yaml::Valid {
            profiles: vec!["work".into(), "home".into()],
            silent_update: true,
        })
    );
    assert!(
        !env.config.join("machine.toml").exists(),
        "testar o acesso nao grava a configuracao"
    );
}

#[test]
fn a_yaml_that_does_not_validate_is_said_with_its_error() {
    let env = Env::new();
    let url = repo(
        &env,
        "version: 1\nmcps:\n  echo:\n    command: node\n    bogus: 1\n",
    );
    let result = probe(&dirs(&env), &machine(&url));
    assert!(matches!(result.access, Access::Reachable { .. }));
    let Some(Yaml::Invalid { reason }) = result.yaml else {
        panic!("{:?}", result.yaml);
    };
    assert!(reason.contains("bogus"), "{reason}");
}

#[test]
fn a_repo_without_yaml_is_invalid_not_unreachable() {
    let env = Env::new();
    git(&env.remote, &["init", "-q", "-b", "main"]);
    std::fs::write(env.remote.join("README.md"), "x").unwrap();
    git(&env.remote, &["add", "."]);
    git(&env.remote, &["commit", "-q", "-m", "x"]);
    let url = env.remote.to_string_lossy().to_string();
    let result = probe(&dirs(&env), &machine(&url));
    let Some(Yaml::Invalid { reason }) = result.yaml else {
        panic!("{:?}", result.yaml);
    };
    assert!(reason.contains("agsync.yaml"), "{reason}");
}

#[test]
fn an_unreachable_repo_gives_the_git_output_without_the_token() {
    let env = Env::new();
    let token = "ghp_sondagem0001";
    let gone = env.root.path().join(format!("sem-{token}"));
    let result = probe(&dirs(&env), &machine(&gone.to_string_lossy()));
    let Access::Unreachable { reason, .. } = result.access else {
        panic!("{:?}", result.access);
    };
    assert!(result.yaml.is_none());
    assert!(!reason.is_empty());

    let url = "https://dono:ghp_sondagem0002@127.0.0.1:9/x.git";
    let result = probe(&dirs(&env), &machine(url));
    let Access::Unreachable { reason, .. } = result.access else {
        panic!("{:?}", result.access);
    };
    assert!(!reason.contains("ghp_sondagem0002"), "{reason}");
}

#[test]
fn saving_writes_a_new_machine_and_never_overwrites_one() {
    let env = Env::new();
    let options = Options {
        url: "git@github.com:exemplo/config.git".into(),
        git_ref: None,
        profiles: vec!["work".into(), "home".into()],
        yes: false,
        silent: false,
    };
    let saved = save_new(&dirs(&env), &options).unwrap();
    assert_eq!(saved.machine.git_ref, "main");
    let text = std::fs::read_to_string(env.config.join("machine.toml")).unwrap();
    assert!(text.contains("git@github.com:exemplo/config.git"), "{text}");

    let again = save_new(&dirs(&env), &options).unwrap_err().to_string();
    assert!(again.contains("ja tem machine.toml"), "{again}");
    assert_eq!(
        std::fs::read_to_string(env.config.join("machine.toml")).unwrap(),
        text
    );
}

#[test]
fn saving_needs_a_url_and_valid_profiles() {
    let env = Env::new();
    let base = Options {
        url: "u".into(),
        git_ref: Some("v1".into()),
        profiles: vec!["work".into()],
        yes: false,
        silent: false,
    };
    for (what, options, says) in [
        (
            "sem url",
            Options {
                url: "  ".into(),
                ..base.clone()
            },
            "URL",
        ),
        (
            "sem perfil",
            Options {
                profiles: vec![],
                ..base.clone()
            },
            "perfil",
        ),
        (
            "perfil com espaco",
            Options {
                profiles: vec!["a b".into()],
                ..base.clone()
            },
            "invalido",
        ),
        (
            "perfil com virgula",
            Options {
                profiles: vec!["a,b".into()],
                ..base.clone()
            },
            "invalido",
        ),
    ] {
        let error = save_new(&dirs(&env), &options).unwrap_err().to_string();
        assert!(error.contains(says), "{what}: {error}");
        assert!(!env.config.join("machine.toml").exists(), "{what}");
    }
    assert!(save_new(&dirs(&env), &base).is_ok());
}
