//! `agsync check`: reads the remote only, records news in `pending.json` and notifies
//! once per news. Never prompts and never applies anything.

use std::path::Path;
use std::time::SystemTime;

use crate::checklog;
use crate::git::Snapshot;
use crate::lock::Lock;
use crate::notify;
use crate::paths::Dirs;
use crate::pending::Pending;
use crate::report::{Inputs, Report, read_manifest};
use crate::resolved::Watched;
use crate::secret::Secrets;
use crate::secret::key::Key;
use crate::secret::stale::stale;
use crate::state::State;
use crate::watch::Watch;

/// What one check did, for a front end that wants to say it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(tag = "outcome", content = "text", rename_all = "snake_case")]
pub enum Outcome {
    /// Another agsync (a check or an apply) holds the lock; nothing was done.
    Busy,
    /// The check ran; the line it wrote to `check.log`.
    Done(String),
}

/// Runs one check of the config repo. A busy lock exits at once, in silence; an
/// unreachable remote is logged and is not an error.
pub fn check() -> anyhow::Result<()> {
    check_outcome().map(|_| ())
}

/// [`check`], saying whether it ran and what it found.
pub fn check_outcome() -> anyhow::Result<Outcome> {
    check_in(&Dirs::from_env()?)
}

fn check_in(dirs: &Dirs) -> anyhow::Result<Outcome> {
    let Some(_lock) = Lock::try_take(dirs)? else {
        return Ok(Outcome::Busy);
    };
    match run(dirs) {
        Ok(text) => {
            let text = crate::secret::redact(&text);
            checklog::write(dirs, &text);
            Ok(Outcome::Done(text))
        }
        Err(e) => {
            checklog::write(dirs, &format!("erro: {e:#}"));
            Err(e)
        }
    }
}

/// When the last check reached the remote.
pub fn last_success(dirs: &Dirs) -> Option<SystemTime> {
    std::fs::metadata(dirs.last_check_file())
        .and_then(|m| m.modified())
        .ok()
}

fn run(dirs: &Dirs) -> anyhow::Result<String> {
    let inputs = Inputs::load()?;
    let repo = inputs.machine.repo.clone();
    let git_ref = inputs.machine.git_ref.clone();
    let remote = match inputs.resolver.resolve(&repo, &git_ref) {
        Ok(sha) => sha,
        Err(e) => return Ok(format!("remoto inacessível, nada mudou: {e:#}")),
    };
    mark_success(dirs);
    // The key is read once. Unreadable: no secret is judged, here or after the plan.
    let key = match Key::read(&dirs.config) {
        Ok(key) => Some(key),
        Err(e) => {
            checklog::write(dirs, &format!("aviso: {e:#}; segredos não conferidos"));
            None
        }
    };
    let stale_in = |state: &State, secrets: &Secrets| match &key {
        Some(key) => stale(state, secrets, key.as_ref()),
        None => Vec::new(),
    };
    // Before the plan: enough to decide the early exit.
    let raw = stale_in(&inputs.state, &inputs.secrets);
    let file = dirs.pending_file();
    let told = Pending::load(&file);
    let told_secrets = told.as_ref().is_some_and(|p| !p.secrets.is_empty());
    let unreadable = told.is_none() && file.exists();
    let watch = Watch::load(&dirs.watch_file());
    let quiet = raw.is_empty() && !told_secrets && !unreadable;
    if quiet && watch.is_some_and(|w| w.unchanged(&remote, &inputs.resolver)) {
        return Ok(format!("sem novidade em {remote}"));
    }
    let snapshot = match Snapshot::cached(&dirs.snapshot_cache(), &repo, &git_ref, &remote) {
        Ok(snapshot) => snapshot,
        Err(e) => return Ok(format!("snapshot de {remote} falhou, nada mudou: {e:#}")),
    };
    let now = checklog::utc_now();
    let found = match read_manifest(&snapshot) {
        Ok(manifest) => {
            let secrets = inputs.secrets.clone();
            let report = Report::plan(inputs, remote.clone(), snapshot, manifest, false)?;
            // The plan dropped the prints of entries that hold no value: recount with it.
            let recount = stale_in(&report.state, &secrets);
            let found = Pending::changes(&report, recount, now);
            save_watch(dirs, &remote, &report.watched)?;
            report.snapshot.close()?;
            found
        }
        Err(e) => {
            snapshot.close()?;
            save_watch(dirs, &remote, &[])?;
            Some(Pending::invalid(&remote, &format!("{e:#}"), now))
        }
    };
    publish(dirs, &remote, found)
}

fn save_watch(dirs: &Dirs, remote: &str, sources: &[Watched]) -> anyhow::Result<()> {
    let watch = Watch {
        commit: remote.to_string(),
        sources: sources.to_vec(),
    };
    watch.save(&dirs.watch_file())
}

/// Writes or clears `pending.json`; notifies when the news is new.
fn publish(dirs: &Dirs, remote: &str, found: Option<Pending>) -> anyhow::Result<String> {
    let file = dirs.pending_file();
    let Some(pending) = found else {
        Pending::clear(&file)?;
        return Ok(format!("nada aplicável em {remote}"));
    };
    let known = Pending::load(&file).is_some_and(|old| old.same_news(&pending));
    pending.save(&file)?;
    let summary = pending.line();
    if known {
        return Ok(format!("{summary} (já avisado)"));
    }
    match notify::for_this_machine().notify("agsync", &pending.message()) {
        Ok(()) => Ok(format!("{summary} (notificado)")),
        Err(e) => Ok(format!("{summary} (notificação não mostrada: {e:#})")),
    }
}

fn mark_success(dirs: &Dirs) {
    let stamp = dirs.last_check_file();
    if let Err(e) = touch(&stamp) {
        let text = format!("aviso: gravar {} falhou: {e:#}", stamp.display());
        checklog::write(dirs, &text);
    }
}

fn touch(path: &Path) -> anyhow::Result<()> {
    crate::atomic::write_atomic(path, checklog::utc_now().as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tmp::TempDir;

    #[test]
    fn a_busy_lock_is_reported_not_run() {
        let tmp = TempDir::new("agsync-check").unwrap();
        let dirs = Dirs {
            config: tmp.path().join("config"),
            data: tmp.path().join("data"),
        };
        let _held = Lock::try_take(&dirs).unwrap().unwrap();
        assert_eq!(check_in(&dirs).unwrap(), Outcome::Busy);
        assert!(
            !checklog::path(&dirs).exists(),
            "um check que não rodou não escreve no log"
        );
    }
}
