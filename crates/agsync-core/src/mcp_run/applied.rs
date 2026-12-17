//! The `agsync.yaml` last applied on this machine, read from the local cache only.

use anyhow::Context;

use crate::machine::Machine;
use crate::manifest::Manifest;
use crate::paths::Dirs;
use crate::snapshot_cache;
use crate::state::State;

/// The applied `agsync.yaml`, from the snapshot cache of the applied commit. Never touches the
/// network; fails with what to run when nothing was applied or the cache entry is gone.
pub fn manifest(dirs: &Dirs) -> anyhow::Result<Manifest> {
    let machine = Machine::load(&dirs.machine_file())?;
    let state = State::load(&dirs.state_file())?;
    let Some(commit) = state.commit else {
        anyhow::bail!("nada aplicado nesta máquina; rode `agsync apply`");
    };
    let Some(tree) = snapshot_cache::find(&dirs.snapshot_cache(), &machine.repo, &commit) else {
        anyhow::bail!("commit aplicado {commit} fora do cache local; rode `agsync apply`");
    };
    let file = tree.join("agsync.yaml");
    let text = std::fs::read_to_string(&file).with_context(|| format!("ler {}", file.display()))?;
    Manifest::parse(&text).with_context(|| format!("{} inválido", file.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tmp::TempDir;

    fn dirs(tmp: &TempDir) -> Dirs {
        Dirs {
            config: tmp.path().join("config"),
            data: tmp.path().join("data"),
        }
    }

    fn with_machine(tmp: &TempDir) -> Dirs {
        let dirs = dirs(tmp);
        std::fs::create_dir_all(&dirs.config).unwrap();
        std::fs::create_dir_all(&dirs.data).unwrap();
        std::fs::write(
            dirs.machine_file(),
            "repo = \"https://x.test/cfg.git\"\nprofiles = []\n",
        )
        .unwrap();
        dirs
    }

    #[test]
    fn without_machine_toml_asks_for_init() {
        let tmp = TempDir::new("mcp-run-applied").unwrap();
        let err = format!("{:#}", manifest(&dirs(&tmp)).unwrap_err());
        assert!(err.contains("agsync init"), "{err}");
    }

    #[test]
    fn nothing_applied_asks_for_apply() {
        let tmp = TempDir::new("mcp-run-applied").unwrap();
        let err = format!("{:#}", manifest(&with_machine(&tmp)).unwrap_err());
        assert!(err.contains("agsync apply"), "{err}");
    }

    #[test]
    fn pruned_cache_entry_asks_for_apply() {
        let tmp = TempDir::new("mcp-run-applied").unwrap();
        let dirs = with_machine(&tmp);
        std::fs::write(
            dirs.state_file(),
            r#"{"commit":"0123456789abcdef0123456789abcdef01234567"}"#,
        )
        .unwrap();
        let err = format!("{:#}", manifest(&dirs).unwrap_err());
        assert!(err.contains("cache"), "{err}");
        assert!(err.contains("agsync apply"), "{err}");
    }
}
