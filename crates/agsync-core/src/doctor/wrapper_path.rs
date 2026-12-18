//! The `agsync` path a wrapped MCP holds: when the binary moves or goes away, every MCP
//! with a secret breaks at once. Doctor only reads the file; it never runs it (the path
//! comes from a config other tools can edit), and says nothing of the entry but its path.

use std::collections::BTreeMap;
use std::path::PathBuf;

use super::Report;
use crate::agent::{self, Adapter};
use crate::wrapper;

pub(super) fn check(checks: &mut Report) {
    for (name, detect) in agent::AGENTS {
        if let Ok(adapter) = detect() {
            check_agent(checks, name, adapter.as_ref());
        }
    }
}

fn check_agent(checks: &mut Report, agent: &str, adapter: &dyn Adapter) {
    let Ok(entries) = adapter.mcps() else { return };
    let mut by_path: BTreeMap<PathBuf, Vec<&str>> = BTreeMap::new();
    for name in entries.keys() {
        let spec = adapter.mcp_spec(name).ok().flatten();
        if let Some(path) = spec.and_then(|spec| wrapper::wrapped_exe(name, &spec)) {
            by_path.entry(path).or_default().push(name);
        }
    }
    for (path, names) in by_path {
        let who = format!("{agent}: mcp {}", names.join(", "));
        if wrapper::runs_mcp_run(&path) {
            checks.ok(&format!("{who} chamam {} mcp-run", path.display()));
        } else {
            checks.problem(&format!(
                "{who}: {} não existe ou não é um agsync com mcp-run; rode `agsync apply` para gravar o caminho atual",
                path.display()
            ));
        }
    }
}
