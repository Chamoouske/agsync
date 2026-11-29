//! The app log: `<data>/logs/app.log`, next to `check.log` and the build logs.
//!
//! One line per event, `<UTC time> <level> <text>`, in the format of `check.log`, renamed to
//! `app.log.1` past 1 MB (the same rotation, by the same code). Only what the app itself
//! decides goes in: it starts, a command fails, a build fails, the window throws.
//!
//! No line carries a secret. Every value of `secrets.env` (and the environment value of each
//! name it defines, which wins over the file) is replaced by `***` before anything is cut or
//! written, so a secret is never left half in a line that got truncated.

use std::path::PathBuf;

use agsync_core::checklog;
use agsync_core::paths::Dirs;
use agsync_core::secret;

/// Past this size the log is renamed to `app.log.1`, as `check.log` is.
const MAX_BYTES: u64 = 1024 * 1024;
/// A line longer than this is cut: a stack trace is not worth a megabyte.
const MAX_LINE: usize = 4096;
const MASK: &str = "***";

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
    let text = text.replace("\r\n", "\\n").replace(['\n', '\r'], "\\n");
    if text.chars().count() <= MAX_LINE {
        return text;
    }
    let mut cut: String = text.chars().take(MAX_LINE).collect();
    cut.push_str("…[cortado]");
    cut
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

#[cfg(test)]
mod tests;
