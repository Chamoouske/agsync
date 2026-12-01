//! `agsync rollback`: applies the commit applied before the current one, through the
//! normal plan and apply. Backups are never copied back over agent configs.

use serde::Serialize;

use crate::apply::{Applied, Event, ReviewedBuild};
use crate::git::Snapshot;
use crate::lock::Lock;
use crate::paths::Dirs;
use crate::prompt::{Confirm, Yes};
use crate::report::{Inputs, Report, StatusView, read_manifest};

/// The commit a rollback goes back to, found under the lock and not planned yet.
pub struct Target {
    lock: Lock,
    inputs: Inputs,
    /// Commit applied now.
    pub from: String,
    /// Commit applied before it, the one the rollback applies.
    pub to: String,
}

/// [`Target`] planned: what the rollback would change, before anything is asked.
pub struct Planned {
    _lock: Lock,
    pub from: String,
    pub to: String,
    pub report: Report,
}

/// Takes the lock and finds the previous commit; an error when there is none.
pub fn target() -> anyhow::Result<Target> {
    let lock = Lock::wait(&Dirs::from_env()?)?;
    let inputs = Inputs::load()?;
    let Some(to) = inputs.state.previous.clone() else {
        anyhow::bail!(
            "sem commit anterior em {}: o rollback precisa de dois applies de commits diferentes",
            inputs.dirs.state_file().display()
        );
    };
    let from = inputs.state.commit.clone().unwrap_or_default();
    Ok(Target {
        lock,
        inputs,
        from,
        to,
    })
}

impl Target {
    /// Fetches the previous commit and plans it like any apply.
    pub fn plan(self) -> anyhow::Result<Planned> {
        let repo = self.inputs.machine.repo.clone();
        let cache = self.inputs.dirs.snapshot_cache();
        let snapshot = Snapshot::cached(&cache, &repo, &self.to, &self.to)?;
        let manifest = read_manifest(&snapshot)?;
        let report = Report::plan(self.inputs, self.to.clone(), snapshot, manifest, false)?;
        Ok(Planned {
            _lock: self.lock,
            from: self.from,
            to: self.to,
            report,
        })
    }
}

/// The plan of the rollback as `agsync status` shows a plan: `applied` is the commit applied now
/// and `remote` the one the rollback goes back to. Nothing is written.
pub fn plan_view() -> anyhow::Result<StatusView> {
    let planned = target()?.plan()?;
    let view = StatusView::of(&planned.report);
    planned.report.snapshot.close()?;
    Ok(view)
}

/// What a front end that showed the plan of a rollback checks before applying it: the commit
/// applied now and the one before it are still the ones it showed. An apply or a rollback in the
/// meantime moves them, and the plan the user agreed to is no longer the one that would run.
pub fn ensure_reviewed(planned: (&str, &str), reviewed: (&str, &str)) -> anyhow::Result<()> {
    let short = |c: &str| c.get(..7).unwrap_or(c).to_string();
    if planned != reviewed {
        anyhow::bail!(
            "o historico mudou desde a revisao ({} -> {} virou {} -> {}): nada foi aplicado; revise de novo",
            short(reviewed.0),
            short(reviewed.1),
            short(planned.0),
            short(planned.1)
        );
    }
    Ok(())
}

/// What a rollback a front end reviewed did.
#[derive(Debug, Serialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum Reviewed {
    /// Nothing was written: the plan could not be read, or it is not the one reviewed.
    Refused { reason: String },
    /// Applied, maybe with failures.
    Applied { applied: Applied },
}

/// `agsync rollback` for the plan a front end showed: from the commit `from` back to `to`, with
/// the builds `reviewed_builds`. The review and its dialog were the question, so nothing is
/// asked. [`Reviewed::Refused`], with nothing written, when a commit is missing, the previous
/// commit cannot be read (gone from the remote), the history or a build moved since the review,
/// or a build runs without `third_party`. An error only once applying started.
pub fn run_reviewed(
    from: &str,
    to: &str,
    reviewed_builds: &[ReviewedBuild],
    third_party: bool,
    on: &mut dyn FnMut(&Event),
) -> anyhow::Result<Reviewed> {
    let refused = |e: anyhow::Error| Reviewed::Refused {
        reason: crate::secret::redact(&format!("{e:#}")),
    };
    if from.trim().is_empty() || to.trim().is_empty() {
        return Ok(refused(anyhow::anyhow!(
            "a revisao nao mandou os commits do rollback: nada foi aplicado; revise de novo"
        )));
    }
    let planned = match target().and_then(Target::plan) {
        Ok(planned) => planned,
        Err(e) => return Ok(refused(e)),
    };
    let builds = ReviewedBuild::of(&planned.report);
    let checked = ensure_reviewed((&planned.from, &planned.to), (from, to)).and_then(|()| {
        crate::apply::ensure_reviewed(&planned.to, to, &builds, reviewed_builds, third_party)
    });
    if let Err(e) = checked {
        let e = match planned.report.snapshot.close() {
            Ok(()) => e,
            Err(close) => e.context(format!("e o snapshot nao foi fechado: {close:#}")),
        };
        return Ok(refused(e));
    }
    let applied = run(planned, &Yes, on)?;
    Ok(Reviewed::Applied { applied })
}

/// Asks and applies the planned commit, like [`crate::apply::run`]. `watch.json` is
/// deleted right after a yes, before anything is written, so a run that fails later
/// still leaves it gone; on no nothing changes.
pub fn run(
    planned: Planned,
    confirm: &dyn Confirm,
    on: &mut dyn FnMut(&Event),
) -> anyhow::Result<Applied> {
    let dirs = planned.report.dirs.clone();
    let forget = ForgetOnYes {
        confirm,
        dirs: &dirs,
    };
    let applied = crate::apply::run(planned.report, &forget, "agsync rollback", |_| Ok(()), on)?;
    if applied.confirmed {
        forget_watch(&dirs)?;
    }
    Ok(applied)
}

/// [`Confirm`] that deletes `watch.json` as soon as the answer is yes.
struct ForgetOnYes<'a> {
    confirm: &'a dyn Confirm,
    dirs: &'a Dirs,
}

impl Confirm for ForgetOnYes<'_> {
    fn can_answer(&self) -> bool {
        self.confirm.can_answer()
    }

    fn ask(&self, question: &str) -> anyhow::Result<bool> {
        let yes = self.confirm.ask(question)?;
        if yes {
            forget_watch(self.dirs)?;
        }
        Ok(yes)
    }
}

/// Without `watch.json` the next check plans again and reports the remote as pending.
fn forget_watch(dirs: &Dirs) -> anyhow::Result<()> {
    match std::fs::remove_file(dirs.watch_file()) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            Err(anyhow::Error::new(e).context("apagar watch.json"))
        }
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::ensure_reviewed;

    #[test]
    fn a_rollback_without_its_commits_is_refused_before_reading_anything() {
        for (from, to) in [("", "aaaa"), ("bbbb", " ")] {
            let done = super::run_reviewed(from, to, &[], false, &mut |_| {}).unwrap();
            let super::Reviewed::Refused { reason } = done else {
                panic!("aplicou sem os commits");
            };
            assert!(reason.contains("nada foi aplicado"), "{reason}");
        }
    }

    #[test]
    fn a_rollback_runs_only_between_the_commits_the_user_reviewed() {
        assert!(ensure_reviewed(("bbbbbbbbb", "aaaaaaaaa"), ("bbbbbbbbb", "aaaaaaaaa")).is_ok());
        let moved = ensure_reviewed(("ccccccccc", "bbbbbbbbb"), ("bbbbbbbbb", "aaaaaaaaa"))
            .unwrap_err()
            .to_string();
        assert!(moved.contains("nada foi aplicado"), "{moved}");
        assert!(
            moved.contains("bbbbbbb -> aaaaaaa virou ccccccc -> bbbbbbb"),
            "{moved}"
        );
        assert!(ensure_reviewed(("bbbb", "cccc"), ("bbbb", "aaaa")).is_err());
    }
}
