//! What the Saúde screen does with secrets, in a temp HOME and config dir (never the user's):
//! the table of names and origins, who asks for each, what the doctor offers for a missing one,
//! and writing a value, new or over an old one. In none of it does a value show up in what the
//! window gets: the table, the doctor's report or an error.
//!
//! One test only: it moves this process into an isolated [`Env`].

mod common;

use std::process::Command;

use agsync_core::doctor::{self, Fix};
use agsync_core::paths::Dirs;
use agsync_core::secret::{self, view};
use common::{Env, fake_bin, git, path_with};

const VALUE: &str = "valor-secreto-saude-7421";
const NEXT: &str = "outro-valor-saude-9035";
const FROM_ENV: &str = "valor-do-ambiente-saude-5512";

const YAML: &str = r#"version: 1
profiles: [work]
mcps:
  with-env:
    command: node
    env: {TOKEN: "${SAUDE_FROM_ENV}"}
  with-file:
    command: node
    env: {TOKEN: "${SAUDE_IN_FILE}"}
  with-none:
    url: https://x.test/mcp
    headers: {Authorization: "Bearer ${SAUDE_NOWHERE}"}
"#;

/// Copies the isolated environment agsync runs get into this process.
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

fn row<'a>(table: &'a view::Table, name: &str) -> &'a view::Row {
    table.rows.iter().find(|r| r.name == name).unwrap()
}

fn fixes(report: &doctor::Report) -> Vec<Fix> {
    report.checks.iter().filter_map(|c| c.fix.clone()).collect()
}

#[test]
fn secrets_are_listed_and_set_and_no_value_reaches_the_window() {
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
    env.vars.push(("SAUDE_FROM_ENV".into(), FROM_ENV.into()));
    git(&env.remote, &["init", "-q", "-b", "main"]);
    env.push(YAML);
    let remote = env.remote.to_string_lossy().to_string();
    env.ok(&["init", &remote, "--profile", "work"]);
    // The first apply is the one that puts the commit in the snapshot cache.
    env.ok(&["apply", "--yes"]);
    enter(&env);
    let dirs = Dirs::from_env().unwrap();
    let cli = env.root.path().join("app").join("agsync");

    // Where the file is, and who asks for what; nothing is defined yet but the environment.
    let table = view::table(&dirs).unwrap();
    assert!(table.references_read);
    assert_eq!(
        table.file,
        env.config.join("secrets.env").display().to_string()
    );
    let from_env = row(&table, "SAUDE_FROM_ENV");
    assert_eq!(from_env.source, view::Source::Env);
    assert_eq!(from_env.used_by, ["mcp with-env"]);
    let in_file = row(&table, "SAUDE_IN_FILE");
    assert_eq!(in_file.source, view::Source::Missing);
    assert_eq!(in_file.used_by, ["mcp with-file"]);
    assert_eq!(row(&table, "SAUDE_NOWHERE").used_by, ["mcp with-none"]);

    // The doctor offers to set what is missing, by name, and not what the environment has.
    let before = doctor::report_for(Some(&cli));
    assert_eq!(
        fixes(&before)
            .into_iter()
            .filter(|f| matches!(f, Fix::Secret(_)))
            .collect::<Vec<_>>(),
        [
            Fix::Secret("SAUDE_IN_FILE".into()),
            Fix::Secret("SAUDE_NOWHERE".into())
        ],
        "{before:?}"
    );

    // Set: the row moves to secrets.env and the doctor stops offering it.
    view::set(&dirs, "SAUDE_IN_FILE", VALUE).unwrap();
    let table = view::table(&dirs).unwrap();
    let in_file = row(&table, "SAUDE_IN_FILE");
    assert_eq!(in_file.source, view::Source::File);
    assert!(in_file.in_file);
    let after = doctor::report_for(Some(&cli));
    assert!(!fixes(&after).contains(&Fix::Secret("SAUDE_IN_FILE".into())));

    // The file: where the core puts it, private, one line per name, the new value replacing the old.
    let file = secret::file_path(&dirs.config);
    assert_eq!(file, env.config.join("secrets.env"));
    view::set(&dirs, "SAUDE_IN_FILE", NEXT).unwrap();
    let text = std::fs::read_to_string(&file).unwrap();
    assert_eq!(text.lines().count(), 1, "{text}");
    assert!(text.contains(NEXT) && !text.contains(VALUE));
    assert!(secret::file::is_private(&file).unwrap());

    // Refused writes say why without the value.
    let bad = view::set(&dirs, "dois nomes", VALUE).unwrap_err();
    let empty = view::set(&dirs, "SAUDE_NOWHERE", "").unwrap_err();
    let multiline = view::set(&dirs, "SAUDE_NOWHERE", &format!("{VALUE}\n{NEXT}")).unwrap_err();

    // What the window gets, as JSON, after all of that: no value, from the file or the environment.
    let shown = [
        serde_json::to_string(&view::table(&dirs).unwrap()).unwrap(),
        serde_json::to_string(&doctor::health_for(Some(&cli))).unwrap(),
        serde_json::to_string(&doctor::health_for(None)).unwrap(),
        format!("{bad:#} {empty:#} {multiline:#}"),
    ]
    .join("\n");
    for value in [VALUE, NEXT, FROM_ENV] {
        assert!(!shown.contains(value), "{value} in {shown}");
    }
}
