//! After `agsync secret set VAR`: write again, at the applied commit, the MCPs that take
//! `VAR` from `secrets.env`, and nothing else.

use crate::apply::{Applied, Event};
use crate::git::Snapshot;
use crate::lock::Lock;
use crate::paths::Dirs;
use crate::pending::{Found, Pending};
use crate::plan::Action;
use crate::prompt::{Confirm, Yes};
use crate::report::{AgentPlan, Inputs, Report, read_manifest};
use crate::secret::key::Key;
use crate::secret::stale::stale;
use crate::state::{ImportedMcps, State};
use crate::watch::Watch;

/// The applied commit planned for one secret, lock held: who uses it and what to rewrite.
pub struct Planned {
    _lock: Lock,
    report: Report,
    /// Every applied item that takes the secret from `secrets.env` (`agent: mcp x`).
    pub users: Vec<String>,
    /// The ones to rewrite: untouched since agsync wrote them, only a secret value moved.
    pub outdated: Vec<String>,
    /// Users with other changes (definition, manual edit): left for `agsync apply`.
    pub left: Vec<String>,
}

/// What [`Planned::apply`] did.
pub enum Outcome {
    /// Not written: nobody could answer or the answer was no. `line` is the pending news
    /// left for the hook, with the command that applies it.
    Declined { line: String },
    /// `rewritten` lists what was written (`agent: mcp x`); failures are in `applied`.
    Applied {
        applied: Applied,
        rewritten: Vec<String>,
    },
}

/// Plans the applied commit and keeps only the MCPs that use `name` and whose only change
/// is a secret value, with no build. `None` when no applied item uses it, or nothing was
/// applied yet.
pub fn plan(name: &str) -> anyhow::Result<Option<Planned>> {
    let dirs = Dirs::from_env()?;
    let lock = Lock::wait(&dirs)?;
    let Some(commit) = State::load(&dirs.state_file())?.commit else {
        return Ok(None);
    };
    let inputs = Inputs::load()?;
    let snapshot = Snapshot::cached(
        &dirs.snapshot_cache(),
        &inputs.machine.repo,
        &commit,
        &commit,
    )?;
    let manifest = read_manifest(&snapshot)?;
    let mut report = Report::plan(inputs, commit, snapshot, manifest, false)?;
    let users = items(&report, name, |_| true);
    if users.is_empty() {
        report.snapshot.close()?;
        settle_pending(&dirs, &report.state, &[])?;
        return Ok(None);
    }
    let outdated = items(&report, name, |action| action == Action::SecretChanged);
    let left = items(&report, name, |action| {
        action.writes() && action != Action::SecretChanged
    });
    keep_only(&mut report, name);
    // Only some MCPs are rewritten: the others keep the import they were applied from.
    report.imported_mcps = ImportedMcps::load(&dirs.imported_mcps_file())?;
    Ok(Some(Planned {
        _lock: lock,
        report,
        users,
        outdated,
        left,
    }))
}

impl Planned {
    /// Asks `confirm` and rewrites [`Planned::outdated`]. Without an answer, or on no,
    /// records the changed secrets in `pending.json` instead.
    pub fn apply(
        self,
        confirm: &dyn Confirm,
        on: &mut dyn FnMut(&Event),
    ) -> anyhow::Result<Outcome> {
        let agreed = confirm.can_answer() && confirm.ask("Reaplicar agora?")?;
        if !agreed {
            self.report.snapshot.close()?;
            let line = record_pending(&self.report.dirs, &self.report.state)?;
            return Ok(Outcome::Declined { line });
        }
        let dirs = self.report.dirs.clone();
        let applied = crate::apply::run(self.report, &Yes, "agsync secret set", |_| Ok(()), on)?;
        let rewritten: Vec<String> = applied
            .events
            .iter()
            .filter_map(|event| match event {
                Event::Written {
                    agent, kind, name, ..
                } => Some(format!("{agent}: {kind} {name}")),
                _ => None,
            })
            .collect();
        settle_pending(&dirs, &State::load(&dirs.state_file())?, &rewritten)?;
        Ok(Outcome::Applied { applied, rewritten })
    }

    /// Lets go of the snapshot and the lock without writing; the changed secrets in
    /// `pending.json` are recounted.
    pub fn close(self) -> anyhow::Result<()> {
        self.report.snapshot.close()?;
        settle_pending(&self.report.dirs, &self.report.state, &[])
    }
}

/// `agent: mcp x` for each applied MCP taking `name` from `secrets.env` whose planned
/// action passes `keep`.
fn items(report: &Report, name: &str, keep: impl Fn(Action) -> bool) -> Vec<String> {
    let mut found = Vec::new();
    for plan in &report.agents {
        let tracked = report.state.agent(plan.agent);
        for change in &plan.mcps {
            let applied = tracked.mcps.contains_key(&change.name);
            if applied && uses(plan, &change.name, name) && keep(change.action) {
                found.push(format!("{}: mcp {}", plan.agent, change.name));
            }
        }
    }
    found
}

fn uses(plan: &AgentPlan, mcp: &str, secret: &str) -> bool {
    plan.desired
        .mcps
        .get(mcp)
        .is_some_and(|want| want.from_file.contains_key(secret))
}

/// Drops every change but the MCPs that use `name` and only need the new secret value,
/// and every build: a secret alone never needs one.
fn keep_only(report: &mut Report, name: &str) {
    for plan in &mut report.agents {
        let mcps = std::mem::take(&mut plan.mcps);
        plan.mcps = mcps
            .into_iter()
            .filter(|c| c.action == Action::SecretChanged && uses(plan, &c.name, name))
            .collect();
        plan.skills.clear();
        plan.plugins.clear();
    }
    report.builds.clear();
}

/// Writes the secrets changed since the last apply into `pending.json`, created at the
/// applied commit when missing; returns the line the hook shows.
fn record_pending(dirs: &Dirs, state: &State) -> anyhow::Result<String> {
    let file = dirs.pending_file();
    let mut pending = Pending::load(&file).unwrap_or_else(|| Pending {
        commit: state.commit.clone().unwrap_or_default(),
        checked_at: crate::checklog::utc_now(),
        sources: Watch::load(&dirs.watch_file())
            .map(|w| w.sources)
            .unwrap_or_default(),
        secrets: Vec::new(),
        found: Found::Changes {
            agents: Default::default(),
            builds: Vec::new(),
        },
    });
    pending.secrets = changed_secrets(dirs, state)?;
    pending.save(&file)?;
    Ok(pending.line())
}

/// After a rewrite: the changed secrets are recounted and, at the applied commit, the
/// rewritten items are no longer pending. A file left with no news is deleted.
fn settle_pending(dirs: &Dirs, state: &State, rewritten: &[String]) -> anyhow::Result<()> {
    let file = dirs.pending_file();
    let Some(mut pending) = Pending::load(&file) else {
        return Ok(());
    };
    pending.secrets = changed_secrets(dirs, state)?;
    let same_commit = state.commit.as_deref() == Some(pending.commit.as_str());
    if let Found::Changes { agents, .. } = &mut pending.found
        && same_commit
    {
        for (agent, summary) in agents.iter_mut() {
            summary
                .changed
                .retain(|item| !rewritten.contains(&format!("{agent}: {item}")));
        }
        agents.retain(|_, summary| *summary != Default::default());
    }
    let empty = matches!(&pending.found, Found::Changes { agents, builds } if agents.is_empty() && builds.is_empty());
    if empty && pending.secrets.is_empty() {
        return Pending::clear(&file);
    }
    pending.save(&file)
}

fn changed_secrets(dirs: &Dirs, state: &State) -> anyhow::Result<Vec<crate::secret::stale::Stale>> {
    let secrets = crate::secret::Secrets::load(&crate::secret::file_path(&dirs.config))?;
    let key = Key::read(&dirs.config).ok().flatten();
    Ok(stale(state, &secrets, key.as_ref()))
}
