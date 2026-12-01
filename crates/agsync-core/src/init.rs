//! `agsync init`: machine.toml, repo access, schedule, shell hook, first apply.
//!
//! Each step takes its options and returns what happened without reading stdin or
//! printing; [`run`] chains them and the CLI prints them. Each step
//! reports its own failure; later steps still run when they make sense.

use std::path::PathBuf;

use serde::Serialize;

use crate::apply::{InitPlan, settle_check};
use crate::git;
use crate::machine::Machine;
use crate::paths::Dirs;
use crate::prompt::Confirm;
use crate::schedule::Scheduled;
use crate::shell::Hooked;

/// The answers `init` needs, all given up front.
#[derive(Debug, Clone)]
pub struct Options {
    pub url: String,
    pub git_ref: Option<String>,
    pub profiles: Vec<String>,
    /// Applies without asking.
    pub yes: bool,
    /// `--silent-update`: applies without asking unless a build comes from an import.
    pub silent: bool,
}

/// Step 1: the machine.toml written.
#[derive(Serialize, Debug)]
pub struct Saved {
    pub file: PathBuf,
    pub machine: Machine,
}

/// Step 2: whether the config repo answers. Git never asks for a password here.
#[derive(Serialize, Debug, PartialEq, Eq)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Access {
    Reachable {
        commit: String,
    },
    Unreachable {
        reason: String,
        hint: Option<&'static str>,
    },
}

/// What `agsync.yaml` of the commit says, once the repo answers.
#[derive(Serialize, Debug, PartialEq, Eq)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Yaml {
    /// It validates: the profiles it declares, and whether it asks to apply without asking.
    Valid {
        profiles: Vec<String>,
        silent_update: bool,
    },
    /// It is there and does not validate, or is missing: `reason` is the error, redacted.
    Invalid { reason: String },
}

/// Step 2 as the app shows it: whether the repo answers and, when it does, what its
/// `agsync.yaml` is. Nothing is written but the snapshot cache.
#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct Probe {
    pub access: Access,
    /// `None` while the repo is unreachable.
    pub yaml: Option<Yaml>,
}

/// Step 3: the periodic check.
#[derive(Serialize, Debug)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Scheduling {
    Scheduled(Scheduled),
    Failed { reason: String },
}

/// Step 4: the shell hook.
#[derive(Serialize, Debug, PartialEq, Eq)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Hook {
    /// Nobody can answer the questions; nothing was installed.
    NoTty,
    Offered {
        shells: Vec<Hooked>,
    },
    Failed {
        reason: String,
    },
}

/// Step 5: the first apply.
#[derive(Serialize, Debug, PartialEq, Eq)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum FirstApply {
    Applied,
    /// Skipped because the repo is unreachable.
    Unreachable,
    /// Skipped because it would have to ask without a terminal.
    NoTty,
    Failed {
        reason: String,
    },
}

/// What every step did.
#[derive(Serialize, Debug)]
pub struct Outcome {
    pub saved: Saved,
    pub access: Access,
    pub schedule: Scheduling,
    pub hook: Hook,
    pub apply: FirstApply,
}

impl Outcome {
    /// False when the repo is unreachable, a hook failed or the apply failed.
    pub fn ok(&self) -> bool {
        let reachable = matches!(self.access, Access::Reachable { .. });
        reachable && self.hook.ok() && self.apply.ok()
    }
}

impl Hook {
    /// False when a profile could not get the hook.
    pub fn ok(&self) -> bool {
        match self {
            Hook::NoTty => true,
            Hook::Offered { shells } => !shells.iter().any(|h| matches!(h, Hooked::Failed { .. })),
            Hook::Failed { .. } => false,
        }
    }
}

impl FirstApply {
    /// False only when the apply ran and failed.
    pub fn ok(&self) -> bool {
        !matches!(self, FirstApply::Failed { .. })
    }
}

/// Runs every step with `options`, without reading stdin or printing. `confirm`
/// answers the shell hook and apply questions. Errs only when machine.toml cannot be
/// written.
pub fn run(options: &Options, confirm: &dyn Confirm) -> anyhow::Result<Outcome> {
    let saved = save(&Dirs::from_env()?, options)?;
    let access = check_access(&saved.machine);
    let schedule = schedule();
    let hook = hook(confirm);
    let apply = first_apply(&access, confirm, options.yes, options.silent);
    Ok(Outcome {
        saved,
        access,
        schedule,
        hook,
        apply,
    })
}

/// Step 1: writes machine.toml in `dirs` from `options`.
pub fn save(dirs: &Dirs, options: &Options) -> anyhow::Result<Saved> {
    let machine = Machine::new(
        options.url.clone(),
        options.git_ref.clone(),
        options.profiles.clone(),
    );
    let file = dirs.machine_file();
    machine.save(&file)?;
    Ok(Saved { file, machine })
}

/// Step 2: resolves the configured ref on the repo.
pub fn check_access(machine: &Machine) -> Access {
    match git::resolve(&machine.repo, &machine.git_ref) {
        Ok(commit) => Access::Reachable { commit },
        Err(e) => unreachable(&e),
    }
}

/// The failure of a git call as step 2 reports it: the output redacted (it may quote the URL
/// with its token) and the hint for the credential.
fn unreachable(error: &anyhow::Error) -> Access {
    let reason = format!("{error:#}");
    let hint = crate::doctor::hint(&reason);
    Access::Unreachable {
        reason: crate::secret::redact(&reason),
        hint,
    }
}

/// Step 2 for the app: [`check_access`], then the files of that commit (kept in the snapshot
/// cache of `dirs`, which the first apply uses) and their `agsync.yaml`. A repo that answers
/// `ls-remote` but cannot be checked out is unreachable too.
pub fn probe(dirs: &Dirs, machine: &Machine) -> Probe {
    let commit = match check_access(machine) {
        Access::Reachable { commit } => commit,
        access => return Probe { access, yaml: None },
    };
    let snapshot = crate::git::Snapshot::cached(
        &dirs.snapshot_cache(),
        &machine.repo,
        &machine.git_ref,
        &commit,
    );
    let snapshot = match snapshot {
        Ok(snapshot) => snapshot,
        Err(e) => {
            return Probe {
                access: unreachable(&e),
                yaml: None,
            };
        }
    };
    let read = crate::report::read_manifest(&snapshot);
    let _ = snapshot.close();
    let yaml = match read {
        Ok(manifest) => Yaml::Valid {
            profiles: manifest.profiles,
            silent_update: manifest.silent_update,
        },
        Err(e) => Yaml::Invalid {
            reason: crate::secret::redact(&format!("{e:#}")),
        },
    };
    Probe {
        access: Access::Reachable { commit },
        yaml: Some(yaml),
    }
}

/// Step 1 for the app: [`save`] on a machine that has no `machine.toml` yet. The CLI may run
/// `init` again over an old one; the app only sets up a new machine, so it does not overwrite a
/// configuration it did not read. The url and at least one profile are required.
pub fn save_new(dirs: &Dirs, options: &Options) -> anyhow::Result<Saved> {
    if dirs.machine_file().is_file() {
        anyhow::bail!(
            "esta maquina ja tem machine.toml; para configurar de novo, rode `agsync init` no terminal"
        );
    }
    if options.url.trim().is_empty() {
        anyhow::bail!("informe a URL do repo");
    }
    if options.profiles.is_empty() {
        anyhow::bail!("informe ao menos um perfil");
    }
    if let Some(bad) = options
        .profiles
        .iter()
        .find(|p| p.is_empty() || p.contains(|c: char| c.is_whitespace() || c == ','))
    {
        anyhow::bail!("perfil '{bad}' invalido: sem espacos nem virgulas");
    }
    save(dirs, options)
}

/// Step 3: registers the periodic check.
pub fn schedule() -> Scheduling {
    scheduling(crate::schedule::register())
}

/// Step 3 for the check of `exe`, the CLI next to the app.
pub fn schedule_exe(exe: &std::path::Path) -> Scheduling {
    scheduling(crate::schedule::register_exe(exe))
}

fn scheduling(result: anyhow::Result<Scheduled>) -> Scheduling {
    match result {
        Ok(scheduled) => Scheduling::Scheduled(scheduled),
        Err(e) => Scheduling::Failed {
            reason: format!("{e:#}"),
        },
    }
}

/// Step 4: offers the hook to each shell, asking `confirm`.
pub fn hook(confirm: &dyn Confirm) -> Hook {
    if !confirm.can_answer() {
        return Hook::NoTty;
    }
    let mut shells = Vec::new();
    match crate::shell::offer(confirm, &mut |hooked| shells.push(hooked)) {
        Ok(()) => Hook::Offered { shells },
        Err(e) => Hook::Failed {
            reason: format!("{e:#}"),
        },
    }
}

/// Step 5: the first apply, skipped when the repo is unreachable. `asker` answers
/// the apply question unless it is skipped; nothing is printed.
pub fn first_apply(access: &Access, asker: &dyn Confirm, yes: bool, silent: bool) -> FirstApply {
    if !matches!(access, Access::Reachable { .. }) {
        return FirstApply::Unreachable;
    }
    match write_first(yes, silent, asker) {
        Ok(true) => FirstApply::Applied,
        Ok(false) => FirstApply::NoTty,
        Err(e) => FirstApply::Failed {
            reason: format!("{e:#}"),
        },
    }
}

/// [`crate::apply::init_plan`] then [`crate::apply::run`]; false when skipped.
fn write_first(yes: bool, silent: bool, confirm: &dyn Confirm) -> anyhow::Result<bool> {
    let InitPlan::Ready {
        lock: _lock,
        report,
        skip_prompt,
        ..
    } = crate::apply::init_plan(yes, silent, confirm)?
    else {
        return Ok(false);
    };
    let confirm = crate::prompt::yes_or(skip_prompt, confirm);
    let applied = crate::apply::run(*report, confirm, "agsync apply", settle_check, &mut |_| {})?;
    applied.check()?;
    Ok(true)
}
