//! `secret::reapply` in this process, answered by a fake [`Confirm`]: a no leaves the
//! agent as it was and the news pending, a yes rewrites the MCP and settles the news.
//!
//! One test only: it moves this process into an isolated [`Env`].

mod common;

use std::cell::RefCell;
use std::process::Command;

use agsync_core::paths::Dirs;
use agsync_core::prompt::Confirm;
use agsync_core::secret::{self, reapply};
use common::{Env, fake_bin, git, path_with};

const OLD: &str = "senha-antiga-reapply-3391";
const NEW: &str = "senha-nova-reapply-7702";

const YAML: &str = "version: 1\nmcps:\n  echo:\n    command: node\n    env: {DATABASES: \"${AGSYNC_RE_DB}\"}\n  other:\n    command: node\n    args: [\"v1.js\"]\n";

struct Answer {
    yes: bool,
    asked: RefCell<Vec<String>>,
}

impl Confirm for Answer {
    fn can_answer(&self) -> bool {
        true
    }

    fn ask(&self, question: &str) -> anyhow::Result<bool> {
        self.asked.borrow_mut().push(question.to_string());
        Ok(self.yes)
    }
}

fn answer(yes: bool) -> Answer {
    Answer {
        yes,
        asked: RefCell::new(Vec::new()),
    }
}

fn enter(env: &Env) {
    let mut cmd = Command::new("agsync");
    env.isolate(&mut cmd);
    for (key, value) in cmd.get_envs() {
        unsafe {
            match value {
                Some(value) => std::env::set_var(key, value),
                None => std::env::remove_var(key),
            }
        }
    }
}

fn codex_config(env: &Env) -> String {
    std::fs::read_to_string(env.codex_dir.join("config.toml")).unwrap()
}

#[test]
fn a_no_keeps_the_old_value_pending_and_a_yes_rewrites_only_the_users() {
    let mut env = Env::new();
    let bin = fake_bin(&env, &["codex"]);
    env.path = Some(path_with(&["git", "sh"], &[bin]));
    env.vars.push((
        "FAKE_AGENT_LOG".into(),
        env.root
            .path()
            .join("fake.log")
            .to_string_lossy()
            .to_string(),
    ));
    git(&env.remote, &["init", "-q", "-b", "main"]);
    env.push(YAML);
    let url = env.remote.to_string_lossy().to_string();
    env.ok(&["init", &url, "--profile", "work"]);
    std::fs::write(
        env.config.join("secrets.env"),
        format!("AGSYNC_RE_DB={OLD}\n"),
    )
    .unwrap();
    env.ok(&["apply", "--yes"]);
    enter(&env);
    let dirs = Dirs::from_env().unwrap();
    secret::file::set(&secret::file_path(&dirs.config), "AGSYNC_RE_DB", NEW).unwrap();

    let planned = reapply::plan("AGSYNC_RE_DB")
        .unwrap()
        .expect("echo uses it");
    assert_eq!(planned.users, ["codex: mcp echo"]);
    assert_eq!(planned.outdated, ["codex: mcp echo"]);
    let no = answer(false);
    let mut events = Vec::new();
    let outcome = planned.apply(&no, &mut |e| events.push(e.clone())).unwrap();
    assert_eq!(*no.asked.borrow(), ["Reaplicar agora?"]);
    let reapply::Outcome::Declined { line } = outcome else {
        panic!("a no must not apply");
    };
    assert!(
        line.contains("secret AGSYNC_RE_DB alterado (codex: mcp echo)"),
        "{line}"
    );
    assert!(events.is_empty(), "{events:?}");
    assert!(codex_config(&env).contains(OLD));
    assert_eq!(env.pending().unwrap()["secrets"][0]["name"], "AGSYNC_RE_DB");
    agsync_core::check::check().unwrap();
    let pending = env.pending().unwrap();
    assert_eq!(
        pending["agents"]["codex"]["changed"][0], "mcp echo",
        "{pending}"
    );

    let planned = reapply::plan("AGSYNC_RE_DB").unwrap().unwrap();
    let yes = answer(true);
    let mut events = Vec::new();
    let outcome = planned
        .apply(&yes, &mut |e| events.push(e.clone()))
        .unwrap();
    let reapply::Outcome::Applied { applied, rewritten } = outcome else {
        panic!("a yes must apply");
    };
    assert_eq!(rewritten, ["codex: mcp echo"]);
    applied.check().unwrap();
    let written: Vec<String> = events
        .iter()
        .filter_map(|e| match e {
            agsync_core::apply::Event::Written {
                agent, kind, name, ..
            } => Some(format!("{agent}: {kind} {name}")),
            _ => None,
        })
        .collect();
    assert_eq!(written, ["codex: mcp echo"]);
    let config = codex_config(&env);
    assert!(config.contains(NEW) && !config.contains(OLD), "{config}");
    assert!(env.pending().is_none(), "{:?}", env.pending());

    let planned = reapply::plan("AGSYNC_RE_DB").unwrap().unwrap();
    assert!(planned.outdated.is_empty());
    planned.close().unwrap();
    assert!(reapply::plan("AGSYNC_RE_UNUSED").unwrap().is_none());
}
