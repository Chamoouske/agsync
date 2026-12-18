//! An imported MCP, read offline from the import cache where the last apply found it.

use crate::import_cache;
use crate::manifest::Manifest;
use crate::paths::Dirs;
use crate::state::State;

/// Adds the MCP `name` to `manifest.mcps` when the last apply took it from an import, as
/// `compose` does: for the profiles of that import. Does nothing for any other name.
pub fn add(manifest: &mut Manifest, state: &State, dirs: &Dirs, name: &str) -> anyhow::Result<()> {
    if manifest.mcps.contains_key(name) {
        return Ok(());
    }
    let Some(from) = state.imported_mcps.get(name) else {
        return Ok(());
    };
    let import = manifest
        .imports
        .mcps
        .iter()
        .find(|entry| entry.value.git == from.git)
        .map(|entry| &entry.value)
        .ok_or_else(|| {
            anyhow::anyhow!(
                "mcp {name}: o import {} saiu do agsync.yaml aplicado",
                from.git
            )
        })?;
    let profiles = import.profiles.clone();
    let Some(remote) = import_cache::load(&dirs.import_cache(), &from.git, &from.sha) else {
        anyhow::bail!(
            "mcp {name}: import {} fora do cache local; rode `agsync apply`",
            from.git
        );
    };
    let Some(mut mcp) = remote.mcps.get(name).cloned() else {
        anyhow::bail!("mcp {name} não está no import {} aplicado", from.git);
    };
    mcp.value.profiles = profiles;
    manifest.mcps.insert(name.to_string(), mcp);
    Ok(())
}
