//! The MCP entry last applied on this machine, read from the local cache and state only.

use std::path::Path;

use anyhow::Context;

use crate::machine::Machine;
use crate::manifest::{Manifest, selected};
use crate::mcp::McpSpec;
use crate::mcp_commits::McpCommits;
use crate::paths::Dirs;
use crate::snapshot_cache;
use crate::state::State;

/// The entry of the MCP `name` in the applied `agsync.yaml`, as `apply` delivers it: only when
/// the machine's profiles select it, and with `{dir}` pointing at its applied source checkout.
/// Never touches the network; fails with what to run when nothing was applied or the cache
/// entry is gone.
pub fn spec(dirs: &Dirs, name: &str) -> anyhow::Result<McpSpec> {
    let machine = Machine::load(&dirs.machine_file())?;
    let state = State::load(&dirs.state_file())?;
    let commits = McpCommits::load(&dirs.mcp_commits_file(), state.commit.as_deref());
    let commit = commits.get(name).or(state.commit.as_deref());
    let mut manifest = manifest(dirs, &machine, commit)?;
    super::imported::add(&mut manifest, &machine.profiles, dirs, name)?;
    spec_in(&manifest, &machine.profiles, &state, &dirs.sources(), name)
}

/// The applied `agsync.yaml`, from the snapshot cache of `commit`, the one the entry came from.
fn manifest(dirs: &Dirs, machine: &Machine, commit: Option<&str>) -> anyhow::Result<Manifest> {
    let Some(commit) = commit else {
        anyhow::bail!("nada aplicado nesta máquina; rode `agsync apply`");
    };
    let Some(tree) = snapshot_cache::find(&dirs.snapshot_cache(), &machine.repo, commit) else {
        anyhow::bail!("commit aplicado {commit} fora do cache local; rode `agsync apply`");
    };
    let file = tree.join("agsync.yaml");
    let text =
        crate::regular::read_to_string(&file).with_context(|| format!("ler {}", file.display()))?;
    Manifest::parse(&text).with_context(|| format!("{} inválido", file.display()))
}

/// [`spec`] over already loaded files; `sources` is the root of the source checkouts.
fn spec_in(
    manifest: &Manifest,
    profiles: &[String],
    state: &State,
    sources: &Path,
    name: &str,
) -> anyhow::Result<McpSpec> {
    let Some(mcp) = manifest.mcps.get(name) else {
        anyhow::bail!("mcp {name} não está no agsync.yaml aplicado");
    };
    if !selected(&mcp.value.profiles, profiles) {
        let active = profiles.join(", ");
        anyhow::bail!("mcp {name} não é dos perfis desta máquina ({active})");
    }
    let spec = McpSpec::from_manifest(&mcp.value);
    if !mcp.value.has_git_source() {
        return Ok(spec);
    }
    let applied_sha = state
        .agents
        .values()
        .find_map(|agent| agent.mcps.get(name)?.sha.clone());
    let Some(sha) = applied_sha else {
        anyhow::bail!("mcp {name} vem de uma fonte git ainda não aplicada; rode `agsync apply`");
    };
    Ok(spec.with_dir(&crate::source::checkout_dir(sources, name, &sha)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{AgentState, Tracked};
    use crate::tmp::TempDir;

    const YAML: &str = r#"version: 1
profiles: [work, home]
mcps:
  plain:
    command: node
    env: {A: "${A}"}
  home-only:
    profiles: [home]
    command: node
  built:
    command: node
    env: {CONFIG: "{dir}/config.json"}
    source:
      git: https://example.com/repo.git
      ref: v1.0.0
"#;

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

    fn work() -> Vec<String> {
        vec!["work".to_string()]
    }

    fn applied_from_source(name: &str, sha: &str) -> State {
        let mut agent = AgentState::default();
        let tracked = Tracked {
            hash: "h".into(),
            sha: Some(sha.into()),
            ..Tracked::default()
        };
        agent.mcps.insert(name.into(), tracked);
        let mut state = State::default();
        state.agents.insert("claude".into(), agent);
        state
    }

    fn err(result: anyhow::Result<McpSpec>) -> String {
        format!("{:#}", result.unwrap_err())
    }

    #[test]
    fn without_machine_toml_asks_for_init() {
        let tmp = TempDir::new("mcp-run-applied").unwrap();
        let err = err(spec(&dirs(&tmp), "plain"));
        assert!(err.contains("agsync init"), "{err}");
    }

    #[test]
    fn nothing_applied_asks_for_apply() {
        let tmp = TempDir::new("mcp-run-applied").unwrap();
        let err = err(spec(&with_machine(&tmp), "plain"));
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
        let err = err(spec(&dirs, "plain"));
        assert!(err.contains("cache"), "{err}");
        assert!(err.contains("agsync apply"), "{err}");
    }

    #[test]
    fn plain_entry_is_returned_as_written() {
        let manifest = Manifest::parse(YAML).unwrap();
        let got = spec_in(
            &manifest,
            &work(),
            &State::default(),
            Path::new("src"),
            "plain",
        );
        let expected = McpSpec::from_manifest(&manifest.mcps["plain"].value);
        assert_eq!(got.unwrap(), expected);
    }

    #[test]
    fn unknown_mcp_is_an_error() {
        let manifest = Manifest::parse(YAML).unwrap();
        let got = spec_in(
            &manifest,
            &work(),
            &State::default(),
            Path::new("src"),
            "nope",
        );
        let err = err(got);
        assert!(err.contains("nope"), "{err}");
        assert!(err.contains("agsync.yaml"), "{err}");
    }

    #[test]
    fn mcp_of_another_profile_is_refused() {
        let manifest = Manifest::parse(YAML).unwrap();
        let got = spec_in(
            &manifest,
            &work(),
            &State::default(),
            Path::new("src"),
            "home-only",
        );
        let err = err(got);
        assert!(err.contains("home-only"), "{err}");
        assert!(err.contains("perfis"), "{err}");
    }

    #[test]
    fn source_dir_points_at_the_applied_checkout() {
        let manifest = Manifest::parse(YAML).unwrap();
        let state = applied_from_source("built", "abc123");
        let sources = Path::new("root").join("sources");
        let got = spec_in(&manifest, &work(), &state, &sources, "built").unwrap();
        let McpSpec::Stdio { env, .. } = got else {
            panic!("not stdio");
        };
        let dir = sources.join("built").join("abc123").display().to_string();
        assert_eq!(env["CONFIG"], format!("{dir}/config.json"));
    }

    #[test]
    fn source_never_applied_asks_for_apply() {
        let manifest = Manifest::parse(YAML).unwrap();
        let got = spec_in(
            &manifest,
            &work(),
            &State::default(),
            Path::new("src"),
            "built",
        );
        let err = err(got);
        assert!(err.contains("built"), "{err}");
        assert!(err.contains("agsync apply"), "{err}");
    }
}
