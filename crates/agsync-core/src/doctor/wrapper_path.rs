//! The `agsync` path a wrapped MCP holds: when the binary moves or goes away, every MCP
//! with a secret breaks at once. Doctor only reads the file; it never runs it (the path
//! comes from a config other tools can edit), and says nothing of the entry but its path.

use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use super::Report;
use crate::agent::{self, Adapter};
use crate::mcp::McpSpec;
use crate::paths::Dirs;
use crate::state::ImportedMcps;
use crate::wrapper;

pub(super) fn check(checks: &mut Report, dirs: &Dirs) {
    let imported = ImportedMcps::load(&dirs.imported_mcps_file()).unwrap_or_else(|e| {
        checks.warn(&format!("{e:#}; os MCPs importados não foram conferidos"));
        ImportedMcps::default()
    });
    for (name, detect) in agent::AGENTS {
        if let Ok(adapter) = detect() {
            check_agent(checks, name, adapter.as_ref(), &imported);
        }
    }
}

fn check_agent(checks: &mut Report, agent: &str, adapter: &dyn Adapter, imported: &ImportedMcps) {
    // One file at a time: a bad one must not hide the entries of the others.
    let mut entries = BTreeMap::new();
    for file in adapter.config_files() {
        match read_config(adapter, &file) {
            Ok(found) => entries.extend(found),
            Err(why) => checks.warn(&format!("{agent}: {why}; o arquivo não foi verificado")),
        }
    }
    // An imported MCP needs an `agsync` that also finds imported MCPs: grouped apart.
    let mut by_path: BTreeMap<(PathBuf, bool), Vec<&str>> = BTreeMap::new();
    for (name, spec) in &entries {
        let spec = spec.as_ref();
        if let Some(path) = spec.and_then(|spec| wrapper::wrapped_exe(name, spec)) {
            let is_imported = imported.0.contains_key(name);
            by_path.entry((path, is_imported)).or_default().push(name);
        }
    }
    for ((path, is_imported), names) in by_path {
        let who = format!("{agent}: mcp {}", names.join(", "));
        let verb = if names.len() == 1 { "chama" } else { "chamam" };
        match wrapper::works(&path, is_imported) {
            Ok(true) => checks.ok(&format!("{who} {verb} {path:?} mcp-run")),
            Ok(false) => checks.problem(&format!(
                "{who}: {path:?} não existe ou não é um agsync com mcp-run; rode `agsync apply` para gravar o caminho atual"
            )),
            Err(e) => checks.problem(&format!("{who}: {e:#}")),
        }
    }
}

/// The MCP entries of `file`, none when it is missing; or why it cannot be used.
fn read_config(
    adapter: &dyn Adapter,
    file: &Path,
) -> Result<BTreeMap<String, Option<McpSpec>>, String> {
    let path = file.display();
    // Before the adapter opens it: a FIFO blocks until someone writes to it.
    match crate::regular::read_to_string(file) {
        Ok(_) => {}
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(e) => return Err(format!("ler {path}: {e}")),
    }
    // The parser's message quotes the line, which may hold a secret: not shown.
    adapter
        .file_mcps(file)
        .map_err(|_| format!("{path} é inválido"))
}
