//! What `apply` did, as plain data the CLI prints and the app draws.

use serde::Serialize;

use crate::plan::Action;
use crate::report::DiffView;

/// One step of an apply, sent as it happens and kept in [`Applied::events`].
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum Event {
    BuildStarted {
        name: String,
        sha: String,
    },
    BuildDone {
        name: String,
    },
    /// The MCP of this build is skipped.
    BuildFailed {
        name: String,
        error: String,
    },
    /// Nothing of this agent is written.
    BackupFailed {
        agent: &'static str,
        error: String,
    },
    Written {
        agent: &'static str,
        kind: &'static str,
        name: String,
        action: Action,
    },
    ItemFailed {
        agent: &'static str,
        kind: &'static str,
        name: String,
        error: String,
    },
    StateSaveFailed {
        error: String,
    },
    Cleaned {
        count: usize,
    },
    CleanupFailed {
        error: String,
    },
}

impl Event {
    /// The same event with every text that may quote a failure redacted ([`crate::secret::redact`]):
    /// an error of a build, an agent or the git binary can carry a secret value or a URL with a token.
    pub fn redacted(self) -> Event {
        use crate::secret::redact;
        match self {
            Event::BuildFailed { name, error } => Event::BuildFailed {
                name,
                error: redact(&error),
            },
            Event::BackupFailed { agent, error } => Event::BackupFailed {
                agent,
                error: redact(&error),
            },
            Event::ItemFailed {
                agent,
                kind,
                name,
                error,
            } => Event::ItemFailed {
                agent,
                kind,
                name,
                error: redact(&error),
            },
            Event::StateSaveFailed { error } => Event::StateSaveFailed {
                error: redact(&error),
            },
            Event::CleanupFailed { error } => Event::CleanupFailed {
                error: redact(&error),
            },
            other => other,
        }
    }
}

/// Result of one apply: the plan it was asked about and what happened after.
#[derive(Debug, Serialize)]
pub struct Applied {
    /// Changes, conflicts and adoptions, builds with the import they come from.
    pub plan: DiffView,
    pub skipped: Vec<String>,
    /// Some build comes from an imported MCP: third-party code from another repo.
    pub imported_build: bool,
    /// False when there was nothing to apply; nothing was asked then.
    pub pending: bool,
    /// False when the answer was no; nothing was built or written then.
    pub confirmed: bool,
    pub events: Vec<Event>,
    /// Builds, backups and items that failed; the rest was applied.
    pub failures: usize,
    pub mcp_written: bool,
    /// What to do in each agent that had something written for the change to take effect.
    pub hints: Vec<String>,
}

impl Applied {
    /// An error naming how many items failed, if any; the rest was applied.
    pub fn check(&self) -> anyhow::Result<()> {
        if self.failures > 0 {
            anyhow::bail!(
                "{} item(ns) falharam; os demais foram aplicados",
                self.failures
            );
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOKEN: &str = "ghp_evento0001";

    #[test]
    fn a_failure_in_an_event_never_quotes_a_token() {
        let quote = format!("fatal: 'https://dono:{TOKEN}@h.io/r.git/' falhou");
        let events = [
            Event::BuildFailed {
                name: "srv".into(),
                error: quote.clone(),
            },
            Event::BackupFailed {
                agent: "codex",
                error: quote.clone(),
            },
            Event::ItemFailed {
                agent: "codex",
                kind: "mcp",
                name: "srv".into(),
                error: quote.clone(),
            },
            Event::StateSaveFailed {
                error: quote.clone(),
            },
            Event::CleanupFailed {
                error: quote.clone(),
            },
        ];
        for event in events {
            let json = serde_json::to_string(&event.redacted()).unwrap();
            assert!(!json.contains(TOKEN), "{json}");
            assert!(json.contains("https://***@h.io/r.git/"), "{json}");
        }
    }

    #[test]
    fn an_event_without_a_failure_is_left_as_it_is() {
        let done = Event::BuildDone { name: "srv".into() };
        assert_eq!(done.clone().redacted(), done);
        let written = Event::Written {
            agent: "codex",
            kind: "mcp",
            name: "srv".into(),
            action: Action::Add,
        };
        assert_eq!(written.clone().redacted(), written);
    }
}
