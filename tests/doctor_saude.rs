//! What the Saúde screen needs of `doctor`: the check of the schedule says it can be fixed,
//! it is judged against the CLI the app registers (not the running binary), and the texts a
//! window shows are redacted. Runs in a temp HOME with the file scheduler: no real task.
//!
//! One test only: it moves this process into an isolated [`Env`].

mod common;

use std::process::Command;

use agsync_core::doctor::{self, Check, Fix, Level, Report};
use agsync_core::init::{self, Scheduling};
use common::Env;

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

fn fixable(report: &Report) -> Vec<&Check> {
    report.checks.iter().filter(|c| c.fix.is_some()).collect()
}

#[test]
fn the_schedule_check_offers_the_fix_until_the_cli_is_registered() {
    let env = Env::new();
    enter(&env);
    let cli = env.root.path().join("app").join("agsync");
    let other = env.root.path().join("elsewhere").join("agsync");

    // Nothing registered: a warning that can be fixed.
    let report = doctor::report_for(Some(&cli));
    let found = fixable(&report);
    assert_eq!(found.len(), 1, "{report:?}");
    assert_eq!(found[0].fix, Some(Fix::Schedule));
    assert_eq!(found[0].level, Level::Warn);

    // Registered for the CLI: the check is ok and nothing is offered.
    assert!(matches!(init::schedule_exe(&cli), Scheduling::Scheduled(_)));
    let report = doctor::report_for(Some(&cli));
    assert!(fixable(&report).is_empty(), "{report:?}");

    // Registered for another agsync: a problem that can be fixed, and reinstalling fixes it.
    let wrong = doctor::report_for(Some(&other));
    assert_eq!(fixable(&wrong).len(), 1, "{wrong:?}");
    let again = doctor::reinstall_schedule(&other);
    assert!(matches!(again.scheduling, Scheduling::Scheduled(_)));
    assert!(
        fixable(&again.health.report).is_empty(),
        "{:?}",
        again.health
    );
    assert_eq!(again.health.ran_at.len(), 20);
    assert!(matches!(init::schedule_exe(&cli), Scheduling::Scheduled(_)));

    // Registered for another agsync: a problem that can be fixed.
    let report = doctor::report_for(Some(&other));
    let found = fixable(&report);
    assert_eq!(found.len(), 1, "{report:?}");
    assert_eq!(found[0].level, Level::Problem);

    // No CLI next to the app: the schedule is not judged against the app, so nothing is wrong
    // with it and nothing is offered, whatever is registered.
    let unjudged = doctor::report_for(None);
    assert!(fixable(&unjudged).is_empty(), "{unjudged:?}");
    let schedule: Vec<_> = unjudged
        .checks
        .iter()
        .filter(|c| c.text.contains("agendamento"))
        .collect();
    assert_eq!(schedule.len(), 1, "{unjudged:?}");
    assert_eq!(schedule[0].level, Level::Info);
    assert!(
        !schedule[0].text.contains("agsync doctor"),
        "{}",
        schedule[0].text
    );
    assert!(
        schedule[0].text.contains("`agsync init`"),
        "{}",
        schedule[0].text
    );
    assert_eq!(
        doctor::health_for(None).report.problems(),
        unjudged.problems()
    );

    // The JSON of a check carries `fix` only when there is one.
    let json = serde_json::to_value(&report).unwrap();
    let with: Vec<_> = json["checks"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c.get("fix").is_some())
        .collect();
    assert_eq!(with.len(), 1);
    assert_eq!(with[0]["fix"], "schedule");

    // What a window shows has the secrets of the texts masked.
    let leaky = Report {
        checks: vec![Check {
            level: Level::Problem,
            text: "repo de config: https://alguem:segredo-longo@host/x.git inacessivel".into(),
            fix: None,
        }],
        complete: true,
        error: Some("git ls-remote https://alguem:segredo-longo@host/x.git".into()),
    }
    .redacted();
    let shown = format!("{leaky:?}");
    assert!(
        !shown.contains("segredo-longo") && !shown.contains("alguem"),
        "{shown}"
    );
    assert!(shown.contains("***@host"), "{shown}");
}
