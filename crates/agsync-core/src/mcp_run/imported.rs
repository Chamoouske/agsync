//! An imported MCP, read offline from the import cache where the last apply found it.

use crate::compose::unlisted_secret;
use crate::import_cache;
use crate::manifest::{Manifest, selected};
use crate::paths::Dirs;
use crate::state::ImportedMcps;

/// Adds the MCP `name` to `manifest.mcps` when the last apply took it from an import, as
/// `compose` does: for the profiles of that import, over a main MCP of the same name that
/// is not of the `active` profiles. Does nothing for any other name, nor when the main
/// `agsync.yaml` has one for this machine (it won, and the import was ignored).
pub fn add(
    manifest: &mut Manifest,
    active: &[String],
    dirs: &Dirs,
    name: &str,
) -> anyhow::Result<()> {
    if manifest
        .mcps
        .get(name)
        .is_some_and(|mcp| selected(&mcp.value.profiles, active))
    {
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
    if !selected(&import.profiles, active) || import.excludes.contains(&name.to_string()) {
        anyhow::bail!(
            "mcp {name}: o import {}@{} não vale mais nos perfis desta máquina no agsync.yaml aplicado",
            from.git,
            from.git_ref
        );
    }
    let profiles = import.profiles.clone();
    let allowed = import.secrets.clone().unwrap_or_default();
    // A hit marks the entry as used, which changes it.
    crate::own::check_folder(&dirs.import_cache())?;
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
        let err = format!("{:#}", add(&mut manifest, &[], &dirs, "tool").unwrap_err());
        assert!(err.contains("saiu do agsync.yaml"), "{err}");
        assert!(err.contains("@dev"), "{err}");
    }

    #[test]
    fn a_main_mcp_of_this_machine_wins_and_one_of_other_profiles_does_not() {
        let tmp = TempDir::new("mcp-run-imported").unwrap();
        let dirs = dirs(&tmp);
        record(&dirs, "main");
        let yaml = |profile: &str| {
            format!(
                "version: 1\nprofiles: [work, other]\nmcps:\n  tool:\n    command: main\n    profiles: [{profile}]\nimports:\n  mcps:\n    - git: https://x.test/team.git\n      ref: main\n"
            )
        };
        let active = ["work".to_string()];
        // The main one is of this machine: nothing is looked up, so the cache is not needed.
        let mut mine = Manifest::parse(&yaml("work")).unwrap();
        add(&mut mine, &active, &dirs, "tool").unwrap();
        assert_eq!(mine.mcps["tool"].value.command.as_deref(), Some("main"));
        // Not of this machine: the import is looked up (and its cache is missing here).
        let mut other = Manifest::parse(&yaml("other")).unwrap();
        let err = format!("{:#}", add(&mut other, &active, &dirs, "tool").unwrap_err());
        assert!(err.contains("fora do cache local"), "{err}");
    }

    /// The applied yaml with one import entry for the recorded repo and ref, and its cache.
    fn with_entry(entry: &str) -> (TempDir, Dirs, Manifest) {
        let tmp = TempDir::new("mcp-run-imported").unwrap();
        let dirs = dirs(&tmp);
        record(&dirs, "main");
        std::fs::create_dir_all(dirs.import_cache()).unwrap();
        let remote = "version: 1\nmcps:\n  tool:\n    command: sh\n    env: {T: \"${T}\"}\n";
        let git = "https://x.test/team.git";
        import_cache::save(&dirs.import_cache(), git, "abc", remote).unwrap();
        let yaml = format!(
            "version: 1\nprofiles: [work, other]\nimports:\n  mcps:\n    - git: {git}\n{entry}"
        );
        (tmp, dirs, Manifest::parse(&yaml).unwrap())
    }

    fn added(entry: &str) -> anyhow::Result<Manifest> {
        let (_tmp, dirs, mut manifest) = with_entry(entry);
        add(&mut manifest, &["work".to_string()], &dirs, "tool")?;
        Ok(manifest)
    }

    #[test]
    fn the_entry_that_adds_the_mcp_is_one_of_this_machine_that_does_not_exclude_it() {
        let ok = added("      profiles: [work]\n      secrets: [T]\n").unwrap();
        assert_eq!(
            ok.mcps["tool"].value.profiles,
            Some(vec!["work".to_string()])
        );

        let other = format!(
            "{:#}",
            added("      profiles: [other]\n      secrets: [T]\n").unwrap_err()
        );
        assert!(
            other.contains("não vale mais nos perfis desta máquina"),
            "{other}"
        );
        let excluded = format!(
            "{:#}",
            added("      excludes: [tool]\n      secrets: [T]\n").unwrap_err()
        );
        assert!(
            excluded.contains("não vale mais nos perfis desta máquina"),
            "{excluded}"
        );
    }

    #[test]
    fn the_secrets_the_entry_lists_are_checked_again() {
        let err = format!("{:#}", added("      secrets: [OTHER]\n").unwrap_err());
        assert!(err.contains("fora de imports.mcps[].secrets"), "{err}");
        assert!(added("      secrets: [T]\n").is_ok());
    }

    #[test]
    fn without_the_file_nothing_is_added() {
        let tmp = TempDir::new("mcp-run-imported").unwrap();
        let mut manifest = Manifest::parse("version: 1\n").unwrap();
        add(&mut manifest, &[], &dirs(&tmp), "tool").unwrap();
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
