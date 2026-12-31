//! `agsync validate`: checks an `agsync.yaml` without machine config, agents or network.

use std::ffi::OsStr;
use std::path::Path;

use crate::manifest::{Manifest, Mcp};

/// Checks the file at `path` (or `path/agsync.yaml` for a folder) with the rules of
/// `apply`, then the shape of each `${NAME}` reference; skill folders are looked up next
/// to it. Imports are checked by their shape only, nothing is fetched. Errors in a file
/// not named `agsync.yaml` start with its path.
pub fn validate(path: &Path) -> anyhow::Result<()> {
    let file = if path.is_dir() {
        path.join("agsync.yaml")
    } else {
        path.to_path_buf()
    };
    let result = check(&file);
    if file.file_name() == Some(OsStr::new("agsync.yaml")) {
        return result;
    }
    result.map_err(|e| anyhow::anyhow!("{}: {e:#}", path.display()))
}

fn check(file: &Path) -> anyhow::Result<()> {
    // The repo's own file may be a link to a device; a path the user names is read as given.
    let read = if file.file_name() == Some(OsStr::new("agsync.yaml")) {
        crate::regular::read_to_string(file)
    } else {
        std::fs::read_to_string(file)
    };
    let text = read.map_err(|e| anyhow::anyhow!("ler {}: {e}", file.display()))?;
    let manifest = Manifest::load(&text, dir_of(file))?;
    for (name, mcp) in &manifest.mcps {
        if let Some((field, bad)) = bad_ref(&mcp.value) {
            anyhow::bail!(
                "agsync.yaml linha {}: mcp '{name}': {}: referência '{}' inválida (use ${{NOME}} com letras, números e _)",
                mcp.defined.line(),
                field.escape_debug(),
                bad.escape_debug()
            );
        }
    }
    Ok(())
}

fn dir_of(path: &Path) -> &Path {
    match path.parent() {
        Some(dir) if !dir.as_os_str().is_empty() => dir,
        _ => Path::new("."),
    }
}

/// First field of `mcp` with a `${` that is not a valid `${NAME}`, and that piece of text.
fn bad_ref(mcp: &Mcp) -> Option<(String, String)> {
    let mut fields: Vec<(String, &str)> = Vec::new();
    fields.extend(mcp.command.as_deref().map(|t| ("command".to_string(), t)));
    fields.extend(mcp.url.as_deref().map(|t| ("url".to_string(), t)));
    for (i, arg) in mcp.args.iter().flatten().enumerate() {
        fields.push((format!("args[{i}]"), arg));
    }
    for (key, value) in mcp.env.iter().flatten() {
        fields.push((format!("env.{key}"), value));
    }
    for (key, value) in mcp.headers.iter().flatten() {
        fields.push((format!("headers.{key}"), value));
    }
    fields
        .into_iter()
        .find_map(|(field, text)| malformed(text).map(|bad| (field, bad)))
}

/// The first `${...` in `text` that is not closed, is empty, or holds a name-like text
/// that is not a valid name, such as `${DB-TOKEN}`. Shell expansions like
/// `${HOME:-/tmp}` or `${1}` pass: `apply` keeps them as written.
fn malformed(text: &str) -> Option<String> {
    let mut rest = text;
    while let Some(start) = rest.find("${") {
        let after = &rest[start + 2..];
        let Some(end) = after.find('}') else {
            return Some(rest[start..].to_string());
        };
        let inner = &after[..end];
        if crate::secret::valid_name(inner) {
            rest = &after[end + 1..];
            continue;
        }
        if inner.is_empty() || looks_like_a_name(inner) {
            return Some(format!("${{{inner}}}"));
        }
        rest = after;
    }
    None
}

/// Letters, digits, `_`, `-` and `.` only, and not just digits (a shell positional).
fn looks_like_a_name(text: &str) -> bool {
    let name_chars = text
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'));
    let positional = text.chars().all(|c| c.is_ascii_digit());
    name_chars && !positional
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_closed_refs_with_valid_names_pass() {
        assert_eq!(malformed("plain"), None);
        assert_eq!(malformed("Bearer ${TOKEN} e ${_X1}"), None);
        assert_eq!(malformed("${DB-TOKEN}"), Some("${DB-TOKEN}".into()));
        assert_eq!(malformed("a ${OK} b ${1X}"), Some("${1X}".into()));
        assert_eq!(malformed("${}"), Some("${}".into()));
        assert_eq!(malformed("x ${TOKEN"), Some("${TOKEN".into()));
    }

    #[test]
    fn lone_dollar_and_braces_without_dollar_pass() {
        assert_eq!(malformed(""), None);
        assert_eq!(malformed("$5 {X}"), None);
        assert_eq!(malformed("$${A}"), None);
    }

    #[test]
    fn the_first_bad_ref_is_reported_and_an_unclosed_one_takes_the_rest() {
        assert_eq!(malformed("${A-B} ${C-D}"), Some("${A-B}".into()));
        assert_eq!(malformed("${OK} ${B x"), Some("${B x".into()));
    }

    #[test]
    fn shell_expansions_that_apply_keeps_as_written_pass() {
        assert_eq!(malformed("exec srv --home ${HOME:-/tmp}"), None);
        assert_eq!(malformed("echo ${1} ${var%%.x} ${#arr}"), None);
        assert_eq!(malformed("${A${B}"), None);
        assert_eq!(malformed("${A:-x} ${B-C}"), Some("${B-C}".into()));
    }
}
