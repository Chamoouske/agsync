//! The app log: `<data>/logs/app.log`, next to `check.log` and the build logs.
//!
//! One line per event, `<UTC time> <level> <text>`, in the format of `check.log`, renamed to
//! `app.log.1` past 1 MB (the same rotation, by the same code). Only what the app itself
//! decides goes in: it starts, a command fails, a build fails, the window throws.
//!
//! No line carries a secret. Three things are replaced by `***` before anything is cut or
//! written, so a secret is never left half in a line that got truncated: every value of
//! `secrets.env` (and the environment value of each name it defines, which wins over the file);
//! every value the core resolved a `${NAME}` to in this process, whether it came from the
//! environment or the file (`secret::used_values`); and the user and password of a URL
//! (`https://user:token@host` becomes `https://***@host`), which `machine.toml` may carry and
//! a failed `git` quotes back.

use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use agsync_core::apply::{Applied, Event};
use agsync_core::checklog;
use agsync_core::paths::Dirs;
use agsync_core::secret;

/// Past this size the log is renamed to `app.log.1`, as `check.log` is.
const MAX_BYTES: u64 = 1024 * 1024;
/// A line longer than this is cut: a stack trace is not worth a megabyte.
const MAX_LINE: usize = 4096;
const MASK: &str = "***";
/// A value the core resolved a `${NAME}` to is masked only from this length: a one- or
/// two-character value (a flag, a level) is no secret and would shred every line it is in.
const MIN_USED_LEN: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Info,
    Error,
}

impl Level {
    fn label(self) -> &'static str {
        match self {
            Level::Info => "INFO",
            Level::Error => "ERRO",
        }
    }
}

/// Where the log lives for `dirs`.
pub fn path(dirs: &Dirs) -> PathBuf {
    dirs.logs().join("app.log")
}

/// The log of this machine, when its folders can be found.
pub fn location() -> anyhow::Result<PathBuf> {
    Ok(path(&Dirs::from_env()?))
}

/// Appends one line. A log that cannot be written never fails what the app was doing.
pub fn write(dirs: &Dirs, level: Level, text: &str) {
    let text = clean(text, &secret_values(dirs));
    let line = format!("{} {} {text}\n", checklog::utc_now(), level.label());
    if let Err(e) = checklog::append(&path(dirs), &line, MAX_BYTES) {
        eprintln!("aviso: gravar app.log falhou: {e}");
    }
}

/// [`write`] for this machine's folders; stderr only when they cannot be found.
pub fn record(level: Level, text: &str) {
    match Dirs::from_env() {
        Ok(dirs) => write(&dirs, level, text),
        Err(e) => eprintln!("aviso: app.log sem pasta de dados ({e:#}): {text}"),
    }
}

pub fn info(text: &str) {
    record(Level::Info, text);
}

pub fn error(text: &str) {
    record(Level::Error, text);
}

/// Every secret value this machine knows: those of `secrets.env`, and the environment value of
/// each name it defines, because the environment wins over the file when agsync resolves one.
fn secret_values(dirs: &Dirs) -> Vec<String> {
    let text = std::fs::read_to_string(secret::file_path(&dirs.config)).unwrap_or_default();
    let mut values = Vec::new();
    for (name, value) in secret::parse(&text) {
        values.push(value);
        if let Some(env) = std::env::var_os(&name) {
            values.push(env.to_string_lossy().to_string());
        }
    }
    values.extend(
        secret::used_values()
            .into_iter()
            .filter(|v| v.chars().count() >= MIN_USED_LEN),
    );
    values
}

/// One safe line: secrets masked first (longest value first, so one that contains another is
/// not left in pieces), then line breaks escaped, then the length capped.
pub fn clean(text: &str, secrets: &[String]) -> String {
    let mut values: Vec<&str> = secrets
        .iter()
        .map(String::as_str)
        .filter(|v| !v.is_empty())
        .collect();
    values.sort_by_key(|v| std::cmp::Reverse(v.len()));
    let mut text = text.to_string();
    for value in values {
        text = text.replace(value, MASK);
    }
    let text = mask_userinfo(&text);
    let text = text.replace("\r\n", "\\n").replace(['\n', '\r'], "\\n");
    if text.chars().count() <= MAX_LINE {
        return text;
    }
    let mut cut: String = text.chars().take(MAX_LINE).collect();
    cut.push_str("…[cortado]");
    cut
}

/// `scheme://user:token@host` becomes `scheme://***@host`: whatever sits between `://` and an
/// `@` that comes before the next `/`, `?`, `#` or space. The bare user `git` of `ssh://git@host`
/// stays, as it is no secret and says which kind of URL it was.
fn mask_userinfo(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find("://") {
        let (head, tail) = rest.split_at(at + 3);
        out.push_str(head);
        let end = tail
            .find(|c: char| matches!(c, '/' | '?' | '#') || c.is_whitespace())
            .unwrap_or(tail.len());
        match tail[..end].rfind('@') {
            Some(i) if &tail[..i] != "git" => {
                out.push_str(MASK);
                rest = &tail[i..];
            }
            _ => rest = tail,
        }
    }
    out.push_str(rest);
    out
}

/// What the window reports about an unexpected failure of its own, as one line.
pub fn window_failure(source: &str, message: &str, stack: Option<&str>) -> String {
    let source: String = source
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(24)
        .collect();
    let source = if source.is_empty() {
        "janela".to_string()
    } else {
        source
    };
    match stack.filter(|s| !s.trim().is_empty()) {
        Some(stack) => format!("janela ({source}): {message} | {stack}"),
        None => format!("janela ({source}): {message}"),
    }
}

/// At most `max` failures of the window are logged in each `window`; the rest is counted and
/// reported in one line when the next window opens. A loop of errors, even one whose messages
/// never repeat, then cannot push the real history out of the 1 MB the log keeps.
pub struct Limiter {
    window: Duration,
    max: usize,
    started: Option<Instant>,
    taken: usize,
    dropped: usize,
}

/// What [`Limiter::admit`] decided.
#[derive(Debug, PartialEq, Eq)]
pub enum Admit {
    /// Log it; `dropped` failures were left out since the last one that was logged.
    Log { dropped: usize },
    /// Leave it out.
    Drop,
}

impl Limiter {
    pub const fn new(window: Duration, max: usize) -> Limiter {
        Limiter {
            window,
            max,
            started: None,
            taken: 0,
            dropped: 0,
        }
    }

    pub fn admit(&mut self, now: Instant) -> Admit {
        let fresh = self
            .started
            .is_none_or(|start| now.duration_since(start) >= self.window);
        if fresh {
            self.started = Some(now);
            self.taken = 0;
        }
        if self.taken >= self.max {
            self.dropped += 1;
            return Admit::Drop;
        }
        self.taken += 1;
        Admit::Log {
            dropped: std::mem::take(&mut self.dropped),
        }
    }
}

/// The window's failures: 20 lines a minute.
static WINDOW_FAILURES: Mutex<Limiter> = Mutex::new(Limiter::new(Duration::from_secs(60), 20));

/// Logs a failure the window reported, within the limit of [`Limiter`].
pub fn record_window_failure(line: &str) {
    let admit = WINDOW_FAILURES
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .admit(Instant::now());
    match admit {
        Admit::Drop => {}
        Admit::Log { dropped } => {
            if dropped > 0 {
                error(&format!(
                    "janela: {dropped} falhas descartadas (limite de 20 por minuto)"
                ));
            }
            error(line);
        }
    }
}

/// What an apply did, as log lines: the totals, then the output of each thing that failed.
pub fn apply_lines(applied: &Applied) -> Vec<(Level, String)> {
    let written = applied
        .events
        .iter()
        .filter(|e| matches!(e, Event::Written { .. }))
        .count();
    let level = if applied.failures > 0 {
        Level::Error
    } else {
        Level::Info
    };
    let mut lines = vec![(
        level,
        format!(
            "apply: terminou ({written} aplicados, {} pulados, {} falhas)",
            applied.skipped.len(),
            applied.failures
        ),
    )];
    for event in &applied.events {
        let text = match event {
            Event::BuildFailed { name, error } => {
                format!("apply: build do mcp {name} falhou: {error}")
            }
            Event::BackupFailed { agent, error } => {
                format!("apply: backup de {agent} falhou: {error}")
            }
            Event::ItemFailed {
                agent,
                kind,
                name,
                error,
            } => format!("apply: {agent} {kind} {name} falhou: {error}"),
            Event::StateSaveFailed { error } => {
                format!("apply: gravar state.json falhou: {error}")
            }
            _ => continue,
        };
        lines.push((Level::Error, text));
    }
    lines
}

/// [`apply_lines`] of `applied`, written to the log of this machine.
pub fn record_applied(applied: &Applied) {
    for (level, line) in apply_lines(applied) {
        record(level, &line);
    }
}

#[cfg(test)]
mod tests;
