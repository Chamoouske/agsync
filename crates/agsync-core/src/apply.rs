//! `agsync apply`: write planned changes, one item at a time.

use std::collections::BTreeSet;

use serde::Deserialize;

use crate::agent::link;
use crate::cleanup;
use crate::lock::Lock;
use crate::mcp_commits::McpCommits;
use crate::paths::Dirs;
use crate::pending::Pending;
use crate::plan::{Action, Change};
use crate::prompt::Confirm;
use crate::report::{AgentPlan, DiffView, Report};
use crate::retention;
use crate::secret::key::Key;
use crate::state::{ImportedMcps, State};
use crate::watch::Watch;

mod outcome;

pub use outcome::{Applied, Event};

/// What a clean write does last: `apply` settles the check, `rollback` does not.
pub type AfterClean = fn(&Report) -> anyhow::Result<()>;

/// `agsync init`'s first apply, planned and not written yet.
pub enum InitPlan {
    /// It would have to ask and `confirm` cannot answer; nothing is written. `note` as
    /// in [`InitPlan::Ready`], none when the plan itself failed.
    Skipped { note: Option<&'static str> },
    /// Ready for [`run`]; `lock` must be held until it ends.
    Ready {
        lock: Lock,
        report: Box<Report>,
        /// What to tell before the plan, when it applies without asking or cannot.
        note: Option<&'static str>,
        /// Apply without asking: `--yes`, `--silent-update` or `silentUpdate`.
        skip_prompt: bool,
    },
}

/// Plans `agsync init`'s last step without printing: does not ask when `silent` is set
/// or agsync.yaml has `silentUpdate: true`, unless a build comes from an import.
/// [`InitPlan::Skipped`] when it would have to ask and `confirm` cannot answer.
pub fn init_plan(yes: bool, silent: bool, confirm: &dyn Confirm) -> anyhow::Result<InitPlan> {
    let lock = Lock::wait(&Dirs::from_env()?)?;
    let no_tty = !confirm.can_answer();
    let skip_without_asking = !yes && !silent && no_tty;
    let report = match Report::build(false) {
        Err(_) if skip_without_asking => return Ok(InitPlan::Skipped { note: None }),
        built => built?,
    };
    let (skip_prompt, note) = init_confirm(
        yes,
        silent,
        report.silent_update,
        report.has_imported_build(),
    );
    if !skip_prompt && no_tty {
        report.snapshot.close()?;
        return Ok(InitPlan::Skipped { note });
    }
    Ok(InitPlan::Ready {
        lock,
        report: Box::new(report),
        note,
        skip_prompt,
    })
}

/// Whether `init` applies without asking, and what to tell about it. `--yes` always
/// skips the prompt; `--silent-update` and `silentUpdate` do not when a build comes
/// from an imported repo, since that runs third-party code on this machine.
fn init_confirm(
    yes: bool,
    silent: bool,
    silent_update: bool,
    imported_build: bool,
) -> (bool, Option<&'static str>) {
    if yes {
        return (true, None);
    }
    if (silent || silent_update) && imported_build {
        let note = "build de mcp importado: a atualização silenciosa não vale, confirme o apply";
        return (false, Some(note));
    }
    if silent {
        return (
            true,
            Some("atualização silenciosa: aplicando sem perguntar"),
        );
    }
    if silent_update {
        return (
            true,
            Some("silentUpdate no agsync.yaml: aplicando sem perguntar"),
        );
    }
    (false, None)
}

/// Asks when something is pending, then builds, writes each agent, updates state and
/// deletes the snapshot; nothing is printed. Nothing is built or written on a no.
/// The commit is recorded as applied only when nothing failed: after a partial apply the
/// state keeps the last clean commit, which also becomes `previous`, the `rollback` target.
/// Each step goes to `on` as it happens. The caller holds the lock.
pub fn run(
    report: Report,
    confirm: &dyn Confirm,
    command: &str,
    after_clean: AfterClean,
    on: &mut dyn FnMut(&Event),
) -> anyhow::Result<Applied> {
    let pending = report.has_pending();
    let mut applied = Applied {
        plan: DiffView::of(&report),
        skipped: report.skipped.clone(),
        imported_build: report.has_imported_build(),
        pending,
        confirmed: true,
        events: Vec::new(),
        failures: 0,
        mcp_written: false,
        hints: Vec::new(),
    };
    let question = "Aplicar estas mudanças?";
    if pending && !crate::prompt::answer(confirm, question, command)? {
        report.snapshot.close()?;
        applied.confirmed = false;
        return Ok(applied);
    }
    if pending {
        crate::secret::file::private_dir(&report.dirs.backups())?;
    }

    let mut events = Vec::new();
    let mut emit = |event: Event| {
        let event = event.redacted();
        on(&event);
        events.push(event);
    };
    let mut state = report.state.clone();
    let mut saver = Saver {
        saved: state.clone(),
    };
    let key = secret_key(&report).unwrap_or_else(|e| {
        let line = format!("{e:#}; impressões de segredo não gravadas neste apply");
        applied.skipped.push(line);
        None
    });
    let mut record = Record::new(
        &report.dirs,
        &report.imported_mcps,
        &report.snapshot.commit,
        report.state.commit.as_deref(),
    );
    let failed_builds = run_builds(&report, &mut emit);
    applied.failures = failed_builds.len();
    for plan in &report.agents {
        let target = Target {
            dirs: &report.dirs,
            key: key.as_ref(),
            failed_builds: &failed_builds,
        };
        let outcome = apply_agent(
            plan,
            &target,
            &mut state,
            &mut saver,
            &mut record,
            &mut emit,
        );
        applied.failures += outcome.failures;
        applied.mcp_written |= outcome.mcp_written;
        if outcome.wrote {
            applied
                .hints
                .extend(plan.adapter.reload_hint().map(String::from));
        }
    }
    let clean = applied.failures == 0;
    if clean {
        state.applied(&report.snapshot.commit);
    } else {
        state.partly_applied(&report.snapshot.commit);
    }
    // After a partial apply the file keeps what each written item saved: the MCPs that
    // failed still run from the import they had.
    if clean {
        report
            .imported_mcps
            .save(&report.dirs.imported_mcps_file())?;
    }
    state.save(&report.dirs.state_file())?;
    if clean {
        clean_caches(&report.dirs, &state, &mut emit);
        after_clean(&report)?;
    }
    report.snapshot.close()?;
    applied.events = events;
    Ok(applied)
}

/// A build as the plan showed it to the user: its name, the commit it resolved to and the
/// digest of the commands it runs, as the status view gave it (the view masks secrets in
/// the commands, so the digest of the raw ones stands for what the user agreed to run).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ReviewedBuild {
    pub name: String,
    pub sha: String,
    pub commands_digest: String,
}

impl ReviewedBuild {
    /// The builds apply would run for `report`.
    pub fn of(report: &Report) -> Vec<ReviewedBuild> {
        let job = |j: &crate::source::BuildJob| ReviewedBuild {
            name: j.name.clone(),
            sha: j.sha.clone(),
            commands_digest: crate::hash::hash_list(&j.commands),
        };
        report.builds.iter().map(job).collect()
    }
}

/// What a front end that reviewed the plan before applying checks under the lock, before
/// anything is built or written: the plan it showed is still the remote head, every build
/// is the one it showed (a branch or tag source, or an import, may have moved since: the
/// user agreed to run one commit and its commands, not others), and the user agreed to run the builds
/// (third-party code), if there are any. `builds` are the ones apply would run now.
pub fn ensure_reviewed(
    remote: &str,
    reviewed: &str,
    builds: &[ReviewedBuild],
    reviewed_builds: &[ReviewedBuild],
    third_party_ok: bool,
) -> anyhow::Result<()> {
    if remote != reviewed {
        anyhow::bail!(
            "o repo mudou desde a revisão ({} -> {}): nada foi aplicado; revise de novo",
            short(reviewed),
            short(remote)
        );
    }
    for build in builds {
        match reviewed_builds.iter().find(|r| r.name == build.name) {
            None => anyhow::bail!(
                "o build {} não estava na revisão: nada foi aplicado; revise de novo",
                build.name
            ),
            Some(seen) if seen.sha != build.sha => anyhow::bail!(
                "o build {} mudou desde a revisão ({} -> {}): nada foi aplicado; revise de novo",
                build.name,
                short(&seen.sha),
                short(&build.sha)
            ),
            Some(seen) if seen.commands_digest != build.commands_digest => anyhow::bail!(
                "os comandos do build {} mudaram desde a revisão: nada foi aplicado; revise de novo",
                build.name
            ),
            Some(_) => {}
        }
    }
    if !builds.is_empty() && !third_party_ok {
        let what = match builds.len() {
            1 => "1 build executa código".to_string(),
            n => format!("{n} builds executam código"),
        };
        anyhow::bail!("{what} de terceiros e não foi confirmado: nada foi aplicado");
    }
    Ok(())
}

fn short(commit: &str) -> &str {
    commit.get(..7).unwrap_or(commit)
}

/// After a clean apply nothing is pending, and `check` may stop early at this commit.
pub fn settle_check(report: &Report) -> anyhow::Result<()> {
    Pending::clear(&report.dirs.pending_file())?;
    let watch = Watch {
        commit: report.remote.clone(),
        sources: report.watched.clone(),
    };
    watch.save(&report.dirs.watch_file())
}

/// This machine's print key, created on first use, when some MCP gets a `secrets.env` value.
fn secret_key(report: &Report) -> anyhow::Result<Option<Key>> {
    let uses_file = report
        .agents
        .iter()
        .flat_map(|plan| plan.desired.mcps.values())
        .any(|want| !want.from_file.is_empty());
    if !uses_file {
        return Ok(None);
    }
    Key::load_or_create(&report.dirs.config).map(Some)
}

/// Deletes source checkouts and cached skills that no state entry uses, and the backups
/// and build logs past the newest of their label (`retention`).
fn clean_caches(dirs: &Dirs, state: &State, emit: &mut dyn FnMut(Event)) {
    let sources = cleanup::clean_sources(&dirs.sources(), state);
    let skills = cleanup::clean(&dirs.skill_cache(), &cleanup::used_skill_cache(state));
    let pruned = retention::prune(dirs);
    match (sources, skills, pruned) {
        (Ok(a), Ok(b), Ok(c)) if a.len() + b.len() + c > 0 => emit(Event::Cleaned {
            count: a.len() + b.len() + c,
        }),
        (Err(e), _, _) | (_, Err(e), _) | (_, _, Err(e)) => emit(Event::CleanupFailed {
            error: format!("{e:#}"),
        }),
        _ => {}
    }
}

/// Runs each build; returns the names of the MCPs whose build failed (they are skipped).
fn run_builds(report: &Report, emit: &mut dyn FnMut(Event)) -> BTreeSet<String> {
    let mut failed = BTreeSet::new();
    for job in &report.builds {
        let name = job.name.clone();
        emit(Event::BuildStarted {
            name: name.clone(),
            sha: job.sha.clone(),
        });
        match job.run(&report.dirs.logs()) {
            Ok(()) => emit(Event::BuildDone { name }),
            Err(e) => {
                failed.insert(name.clone());
                emit(Event::BuildFailed {
                    name,
                    error: format!("{e:#}"),
                });
            }
        }
    }
    failed
}

#[derive(Default)]
struct Outcome {
    failures: usize,
    mcp_written: bool,
    /// Some MCP or skill of this agent was written.
    wrote: bool,
}

/// Where one agent's changes go and what they need.
struct Target<'a> {
    dirs: &'a Dirs,
    key: Option<&'a Key>,
    failed_builds: &'a BTreeSet<String>,
}

fn apply_agent(
    plan: &AgentPlan,
    target: &Target,
    state: &mut State,
    saver: &mut Saver,
    record: &mut Record,
    emit: &mut dyn FnMut(Event),
) -> Outcome {
    let dirs = target.dirs;
    let mut outcome = Outcome::default();
    let mcps: Vec<&Change> = plan
        .mcps
        .iter()
        .filter(|c| !target.failed_builds.contains(&c.name))
        .collect();
    let writes = mcps
        .iter()
        .copied()
        .chain(&plan.skills)
        .chain(&plan.plugins)
        .any(|c| c.action.writes());
    let configs = crate::own::configs_not_of_root(plan.adapter.as_ref());
    if writes && let Err(e) = plan.adapter.backup(&dirs.backups()) {
        emit(Event::BackupFailed {
            agent: plan.agent,
            error: format!("{e:#}"),
        });
        outcome.failures += 1;
        return outcome;
    }
    for change in mcps {
        let applied = apply_mcp(plan, change, target.key, state, emit);
        match applied.and_then(|()| record.save(plan, change)) {
            Ok(()) => {
                outcome.mcp_written |= change.action.writes();
                outcome.wrote |= change.action.writes();
            }
            Err(e) => {
                emit(failed(plan, "mcp", change, &e));
                outcome.failures += 1;
            }
        }
        saver.save(state, dirs, emit);
    }
    for change in &plan.skills {
        match apply_skill(plan, change, dirs, state, emit) {
            Ok(()) => outcome.wrote |= change.action.writes(),
            Err(e) => {
                emit(failed(plan, "skill", change, &e));
                outcome.failures += 1;
            }
        }
        saver.save(state, dirs, emit);
    }
    for change in &plan.plugins {
        let managed = managed_plugins(plan, state);
        match apply_plugin(plan, change, state, &managed, emit) {
            Ok(()) => outcome.wrote |= change.action.writes(),
            Err(e) => {
                emit(failed(plan, "plugin", change, &e));
                outcome.failures += 1;
            }
        }
        saver.save(state, dirs, emit);
    }
    configs.iter().for_each(|path| crate::own::give(path));
    outcome
}

fn apply_mcp(
    plan: &AgentPlan,
    change: &Change,
    key: Option<&Key>,
    state: &mut State,
    emit: &mut dyn FnMut(Event),
) -> anyhow::Result<()> {
    let name = &change.name;
    let desired = plan.desired.mcps.get(name);
    let entries = state.agent_mut(plan.agent);
    match (change.action, desired) {
        (
            Action::Add
            | Action::Update
            | Action::Overwrite
            | Action::SecretChanged
            | Action::Adopt,
            Some(want),
        ) => {
            plan.adapter.write_mcp(name, &want.write)?;
            entries.mcps.insert(name.clone(), want.tracked(key));
            emit(written(plan, "mcp", change));
        }
        (Action::Remove, _) => {
            plan.adapter.remove_mcp(name)?;
            entries.mcps.remove(name);
            emit(written(plan, "mcp", change));
        }
        (Action::Forget, _) => {
            entries.mcps.remove(name);
        }
        (Action::Keep, Some(want)) => {
            entries.mcps.insert(name.clone(), want.tracked(key));
        }
        _ => {}
    }
    Ok(())
}

fn apply_skill(
    plan: &AgentPlan,
    change: &Change,
    dirs: &Dirs,
    state: &mut State,
    emit: &mut dyn FnMut(Event),
) -> anyhow::Result<()> {
    let name = &change.name;
    let backups = dirs.backups();
    let desired = plan.desired.skills.get(name);
    let entries = state.agent_mut(plan.agent);
    match (change.action, desired) {
        (Action::Add | Action::Update | Action::Overwrite | Action::Adopt, Some(src)) => {
            let cached =
                link::ensure_cache(&src.dir, &dirs.skill_cache(), name, &src.hash, &backups)?;
            let mode = plan.adapter.write_skill(name, &cached, &backups)?;
            entries.skills.insert(name.clone(), src.tracked(Some(mode)));
            emit(written(plan, "skill", change));
        }
        (Action::Remove, _) => {
            plan.adapter.remove_skill(name, &backups)?;
            entries.skills.remove(name);
            emit(written(plan, "skill", change));
        }
        (Action::Forget, _) => {
            entries.skills.remove(name);
        }
        (Action::Keep, Some(src)) => {
            let mode = entries.skills.get(name).and_then(|t| t.mode);
            entries.skills.insert(name.clone(), src.tracked(mode));
        }
        _ => {}
    }
    Ok(())
}

/// Plugin ids agsync tracks for this agent right now, including ones added earlier in
/// the same apply.
fn managed_plugins(plan: &AgentPlan, state: &State) -> BTreeSet<String> {
    state
        .agent(plan.agent)
        .plugins
        .values()
        .filter_map(|t| t.plugin.clone())
        .collect()
}

fn apply_plugin(
    plan: &AgentPlan,
    change: &Change,
    state: &mut State,
    managed: &BTreeSet<String>,
    emit: &mut dyn FnMut(Event),
) -> anyhow::Result<()> {
    let name = &change.name;
    let desired = plan.desired.plugins.get(name);
    let entries = state.agent_mut(plan.agent);
    match (change.action, desired) {
        (Action::Add | Action::Update | Action::Overwrite | Action::Adopt, Some(spec)) => {
            let previous = match entries.plugins.get(name) {
                Some(tracked) => tracked.plugin.clone(),
                None => plan.plugin_ids.get(name).cloned(),
            };
            let id = plan.adapter.install_plugin(spec, managed)?;
            if let Some(old) = previous.filter(|old| old != &id) {
                plan.adapter.uninstall_plugin(&old)?;
            }
            entries.plugins.insert(name.clone(), spec.tracked(id));
            emit(written(plan, "plugin", change));
        }
        (Action::Remove, _) => {
            if let Some(id) = entries.plugins.get(name).and_then(|t| t.plugin.clone()) {
                plan.adapter.uninstall_plugin(&id)?;
            }
            entries.plugins.remove(name);
            emit(written(plan, "plugin", change));
        }
        (Action::Forget, _) => {
            entries.plugins.remove(name);
        }
        (Action::Keep, Some(spec)) => {
            let id = match entries.plugins.get(name).and_then(|t| t.plugin.clone()) {
                Some(id) => Some(id),
                None => plan
                    .plugin_ids
                    .get(name)
                    .cloned()
                    .or(plan.adapter.plugin_installed(spec)?),
            };
            if let Some(id) = id {
                entries.plugins.insert(name.clone(), spec.tracked(id));
            }
        }
        _ => {}
    }
    Ok(())
}

fn written(plan: &AgentPlan, kind: &'static str, change: &Change) -> Event {
    Event::Written {
        agent: plan.agent,
        kind,
        name: change.name.clone(),
        action: change.action,
    }
}

fn failed(plan: &AgentPlan, kind: &'static str, change: &Change, e: &anyhow::Error) -> Event {
    Event::ItemFailed {
        agent: plan.agent,
        kind,
        name: change.name.clone(),
        error: format!("{e:#}"),
    }
}

/// Where each MCP written or kept came from, saved along with the item, so that an apply
/// that fails or is interrupted leaves `mcp-run` reading what the agents have.
struct Record<'a> {
    dirs: &'a Dirs,
    /// The imported MCPs of the plan being applied, and its commit.
    imported: &'a ImportedMcps,
    commit: &'a str,
    commits: McpCommits,
}

impl<'a> Record<'a> {
    fn new(
        dirs: &'a Dirs,
        imported: &'a ImportedMcps,
        commit: &'a str,
        clean_commit: Option<&str>,
    ) -> Record<'a> {
        Record {
            dirs,
            imported,
            commit,
            commits: McpCommits::load(&dirs.mcp_commits_file(), clean_commit),
        }
    }

    fn save(&mut self, plan: &AgentPlan, change: &Change) -> anyhow::Result<()> {
        let name = &change.name;
        let on_agent = change.action.writes() || change.action == Action::Keep;
        if !on_agent || !plan.desired.mcps.contains_key(name) {
            return Ok(());
        }
        if let Some(from) = self.imported.0.get(name) {
            let file = self.dirs.imported_mcps_file();
            // An invalid file is replaced, as the clean apply does: it must not fail the item.
            let mut imported = ImportedMcps::load(&file).unwrap_or_default();
            imported.0.insert(name.clone(), from.clone());
            imported.save(&file)?;
        }
        let file = self.dirs.mcp_commits_file();
        self.commits.record(&file, name, self.commit)
    }
}

/// Writes `state.json` after an item only when the state differs from what is on disk.
struct Saver {
    saved: State,
}

impl Saver {
    fn save(&mut self, state: &State, dirs: &Dirs, emit: &mut dyn FnMut(Event)) {
        if *state == self.saved {
            return;
        }
        match state.save(&dirs.state_file()) {
            Ok(()) => self.saved = state.clone(),
            Err(e) => emit(Event::StateSaveFailed {
                error: format!("{e:#}"),
            }),
        }
    }
}

#[cfg(test)]
mod tests;
