//! The `agsync` path a wrapped MCP holds: when the binary moves or goes away, every MCP
//! with a secret breaks at once. Doctor only reads the file; it never runs it (the path
//! comes from a config other tools can edit), and says nothing of the entry but its path.

use std::collections::BTreeMap;
use std::path::PathBuf;

use super::Report;
use crate::agent::{self, Adapter};
use crate::paths::Dirs;
use crate::state::ImportedMcps;
use crate::wrapper;

pub(super) fn check(checks: &mut Report, dirs: &Dirs) {
    let imported = ImportedMcps::load(&dirs.imported_mcps_file()).unwrap_or_default();
    for (name, detect) in agent::AGENTS {
        if let Ok(adapter) = detect() {
            check_agent(checks, name, adapter.as_ref(), &imported);
        }
    }
}

fn check_agent(checks: &mut Report, agent: &str, adapter: &dyn Adapter, imported: &ImportedMcps) {
    // Before `mcps` reads them: opening a FIFO blocks until someone writes to it.
    let files = adapter.config_files();
    if let Some(file) = files.iter().find(|f| f.exists() && !f.is_file()) {
        checks.info(&format!(
            "{agent}: {} não é um arquivo comum; checagem parcial, os MCPs e segredos dele não foram verificados",
            file.display()
        ));
        return;
    }
    let Ok(entries) = adapter.mcps() else { return };
    // An imported MCP needs an `agsync` that also finds imported MCPs: grouped apart.
    let mut by_path: BTreeMap<(PathBuf, bool), Vec<&str>> = BTreeMap::new();
    for name in entries.keys() {
        let spec = adapter.mcp_spec(name).ok().flatten();
        if let Some(path) = spec.and_then(|spec| wrapper::wrapped_exe(name, &spec)) {
            let is_imported = imported.0.contains_key(name);
            by_path.entry((path, is_imported)).or_default().push(name);
        }
    }
    for ((path, is_imported), names) in by_path {
        let who = format!("{agent}: mcp {}", names.join(", "));
        let verb = if names.len() == 1 { "chama" } else { "chamam" };
        if wrapper::works(&path, is_imported) {
            checks.ok(&format!("{who} {verb} {path:?} mcp-run"));
        } else {
            checks.problem(&format!(
                "{who}: {path:?} não existe ou não é um agsync com mcp-run; rode `agsync apply` para gravar o caminho atual"
            ));
        }
    }
}
