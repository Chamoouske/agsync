//! An imported MCP, read offline from the import cache where the last apply found it.

use crate::compose::unlisted_secret;
use crate::import_cache;
use crate::manifest::Manifest;
use crate::paths::Dirs;
use crate::state::ImportedMcps;

/// Adds the MCP `name` to `manifest.mcps` when the last apply took it from an import, as
/// `compose` does: for the profiles of that import. Does nothing for any other name.
pub fn add(manifest: &mut Manifest, dirs: &Dirs, name: &str) -> anyhow::Result<()> {
    if manifest.mcps.contains_key(name) {
        return Ok(());
    }
    let imported = ImportedMcps::load(&dirs.imported_mcps_file())?;
    let Some(from) = imported.0.get(name) else {
        return Ok(());
    };
    let import = manifest
        .imports
        .mcps
        .iter()
        .find(|entry| entry.value.git == from.git && entry.value.git_ref() == from.git_ref)
        .map(|entry| &entry.value)
        .ok_or_else(|| {
            anyhow::anyhow!(
                "mcp {name}: o import {}@{} saiu do agsync.yaml aplicado",
                from.git,
                from.git_ref
            )
        })?;
    let profiles = import.profiles.clone();
    let allowed = import.secrets.clone().unwrap_or_default();
    let Some(remote) = import_cache::load(&dirs.import_cache(), &from.git, &from.sha) else {
        anyhow::bail!(
            "mcp {name}: import {} fora do cache local; rode `agsync apply`",
            from.git
        );
    };
    let Some(mut mcp) = remote.mcps.get(name).cloned() else {
        anyhow::bail!("mcp {name} não está no import {} aplicado", from.git);
    };
    if let Some(var) = unlisted_secret(&mcp.value, &allowed) {
        anyhow::bail!(
            "mcp {name}: ${{{var}}} fora de imports.mcps[].secrets no agsync.yaml aplicado"
        );
    }
    mcp.value.profiles = profiles;
    manifest.mcps.insert(name.to_string(), mcp);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::ImportedMcp;
    use crate::tmp::TempDir;

    fn dirs(tmp: &TempDir) -> Dirs {
        Dirs {
            config: tmp.path().join("config"),
            data: tmp.path().join("data"),
        }
    }

    fn record(dirs: &Dirs, git_ref: &str) {
        std::fs::create_dir_all(&dirs.data).unwrap();
        let from = ImportedMcp {
            git: "https://x.test/team.git".into(),
            git_ref: git_ref.into(),
            sha: "abc".into(),
        };
        ImportedMcps([("tool".to_string(), from)].into())
            .save(&dirs.imported_mcps_file())
            .unwrap();
    }

    #[test]
    fn the_import_is_matched_by_repo_and_ref() {
        let tmp = TempDir::new("mcp-run-imported").unwrap();
        let dirs = dirs(&tmp);
        record(&dirs, "dev");
        let mut manifest = Manifest::parse(
            "version: 1\nimports:\n  mcps:\n    - git: https://x.test/team.git\n      ref: main\n",
        )
        .unwrap();
        let err = format!("{:#}", add(&mut manifest, &dirs, "tool").unwrap_err());
        assert!(err.contains("saiu do agsync.yaml"), "{err}");
        assert!(err.contains("@dev"), "{err}");
    }

    #[test]
    fn without_the_file_nothing_is_added() {
        let tmp = TempDir::new("mcp-run-imported").unwrap();
        let mut manifest = Manifest::parse("version: 1\n").unwrap();
        add(&mut manifest, &dirs(&tmp), "tool").unwrap();
        assert!(manifest.mcps.is_empty());
    }

    #[test]
    fn a_file_with_no_imports_is_removed() {
        let tmp = TempDir::new("mcp-run-imported").unwrap();
        let dirs = dirs(&tmp);
        record(&dirs, "main");
        assert!(dirs.imported_mcps_file().is_file());
        ImportedMcps::default()
            .save(&dirs.imported_mcps_file())
            .unwrap();
        assert!(!dirs.imported_mcps_file().exists());
    }
}
