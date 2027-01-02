//! Removes source checkouts and cached skill folders no state entry uses anymore.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use anyhow::Context;

use crate::source::SKILLS_DIR;
use crate::state::State;

/// `(name, id)` pairs of a two-level cache: `<root>/<name>/<id>/`.
pub type Used = BTreeSet<(String, String)>;

/// MCP source checkouts in use: `(mcp name, sha)` of every tracked MCP with a sha.
pub fn used_sources(state: &State) -> Used {
    state
        .agents
        .values()
        .flat_map(|a| &a.mcps)
        .filter_map(|(name, t)| t.sha.clone().map(|sha| (name.clone(), sha)))
        .collect()
}

/// Commits whose skill checkouts are in use: the sha of every tracked skill that has one. The
/// state keeps no url, so a checkout is kept by its commit alone; two repos with the same
/// commit have the same files.
pub fn used_skill_shas(state: &State) -> BTreeSet<String> {
    state
        .agents
        .values()
        .flat_map(|a| &a.skills)
        .filter_map(|(_, t)| t.sha.clone())
        .collect()
}

/// Skill cache folders in use: `(skill name, content hash)` of every tracked skill.
pub fn used_skill_cache(state: &State) -> Used {
    state
        .agents
        .values()
        .flat_map(|a| &a.skills)
        .map(|(name, t)| (name.clone(), t.hash.clone()))
        .collect()
}

/// Entries of `found` that `used` does not mention.
pub fn stale(found: &[(String, String)], used: &Used) -> Vec<(String, String)> {
    found
        .iter()
        .filter(|pair| !used.contains(*pair))
        .cloned()
        .collect()
}

/// Deletes stale `<root>/<name>/<id>` entries, then empty `<name>` folders.
pub fn clean(root: &Path, used: &Used) -> anyhow::Result<Vec<PathBuf>> {
    clean_with(root, None, |pair| used.contains(pair))
}

/// Cleans `sources/`: the MCP checkouts by `(name, sha)` and, in `_skills`, the checkouts of
/// a commit no tracked skill has. The folders the old layout kept per skill name
/// (`sources/<skill>/<sha>`) are in no used pair anymore, so the first apply removes them.
pub fn clean_sources(root: &Path, state: &State) -> anyhow::Result<Vec<PathBuf>> {
    let mut removed = clean_with(root, Some(SKILLS_DIR), |pair| {
        used_sources(state).contains(pair)
    })?;
    let shas = used_skill_shas(state);
    let skills = root.join(SKILLS_DIR);
    // A link there leads to a folder that is not agsync's to clean.
    if std::fs::symlink_metadata(&skills).is_ok_and(|m| m.is_dir()) {
        removed.extend(clean_with(&skills, None, |(_, sha)| shas.contains(sha))?);
        if std::fs::read_dir(&skills).is_ok_and(|mut d| d.next().is_none()) {
            std::fs::remove_dir(&skills)
                .with_context(|| format!("remover {}", skills.display()))?;
        }
    }
    Ok(removed)
}

/// [`clean`] for any rule of what stays, leaving alone the folder named `skip`.
fn clean_with(
    root: &Path,
    skip: Option<&str>,
    keep: impl Fn(&(String, String)) -> bool,
) -> anyhow::Result<Vec<PathBuf>> {
    crate::own::check_folder(root)?;
    let found: Vec<_> = list(root)?
        .into_iter()
        .filter(|(name, _)| Some(name.as_str()) != skip)
        .collect();
    let mut removed = Vec::new();
    for (name, id) in found.iter().filter(|pair| !keep(pair)) {
        let path = root.join(name).join(id);
        remove(&path)?;
        removed.push(path);
    }
    for (name, _) in &found {
        let dir = root.join(name);
        let empty = std::fs::read_dir(&dir).is_ok_and(|mut d| d.next().is_none());
        if empty {
            std::fs::remove_dir(&dir).with_context(|| format!("remover {}", dir.display()))?;
        }
    }
    Ok(removed)
}

fn list(root: &Path) -> anyhow::Result<Vec<(String, String)>> {
    let mut found = Vec::new();
    let Ok(names) = std::fs::read_dir(root) else {
        return Ok(found);
    };
    for name in names {
        let name = name?;
        // `file_type` does not follow a link: what is behind one is not agsync's to delete.
        if set_aside(&name.file_name()) || !name.file_type()?.is_dir() {
            continue;
        }
        let ids = std::fs::read_dir(name.path())
            .with_context(|| format!("ler {}", name.path().display()))?;
        for id in ids {
            let id = id?.file_name();
            if !set_aside(&id) {
                let name = name.file_name().to_string_lossy().to_string();
                found.push((name, id.to_string_lossy().to_string()));
            }
        }
    }
    Ok(found)
}

/// A folder [`crate::own::discard`] could only move: trying it again would only move it again.
fn set_aside(name: &std::ffi::OsStr) -> bool {
    name.to_string_lossy().starts_with(".sobra-")
}

fn remove(path: &Path) -> anyhow::Result<()> {
    let meta = std::fs::symlink_metadata(path)?;
    let result = if meta.is_dir() {
        crate::own::discard(path)
    } else {
        // A folder link on Windows is removed as a folder, which drops the link only.
        std::fs::remove_file(path).or_else(|e| std::fs::remove_dir(path).map_err(|_| e))
    };
    result.with_context(|| format!("remover {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::Tracked;
    use crate::tmp::TempDir;

    fn pair(a: &str, b: &str) -> (String, String) {
        (a.to_string(), b.to_string())
    }

    fn tracked(hash: &str, sha: Option<&str>) -> Tracked {
        Tracked {
            hash: hash.into(),
            mode: None,
            sha: sha.map(String::from),
            plugin: None,
            ..Tracked::default()
        }
    }

    #[test]
    fn rule_keeps_only_pairs_in_state() {
        let mut state = State::default();
        let claude = state.agent_mut("claude");
        claude.mcps.insert("srv".into(), tracked("h1", Some("s1")));
        claude.mcps.insert("plain".into(), tracked("h2", None));
        claude.skills.insert("sk".into(), tracked("h3", Some("s2")));
        claude.skills.insert("local".into(), tracked("h4", None));

        let sources = used_sources(&state);
        assert_eq!(sources, Used::from([pair("srv", "s1")]), "only the MCPs");
        assert_eq!(used_skill_shas(&state), BTreeSet::from(["s2".to_string()]));
        let cache = used_skill_cache(&state);
        assert_eq!(cache, Used::from([pair("sk", "h3"), pair("local", "h4")]));

        let found = [pair("srv", "s1"), pair("srv", "old"), pair("gone", "s9")];
        assert_eq!(
            stale(&found, &sources),
            [pair("srv", "old"), pair("gone", "s9")]
        );
    }

    #[test]
    fn clean_removes_stale_dirs_and_empty_names() {
        let tmp = TempDir::new("agsync-test").unwrap();
        let root = tmp.path();
        for dir in ["srv/s1", "srv/old", "srv/s1.tmp", "gone/s9"] {
            std::fs::create_dir_all(root.join(dir)).unwrap();
            std::fs::write(root.join(dir).join("f"), "x").unwrap();
        }
        let removed = clean(root, &Used::from([pair("srv", "s1")])).unwrap();
        assert_eq!(removed.len(), 3);
        assert!(root.join("srv/s1/f").is_file());
        assert!(!root.join("srv/old").exists());
        assert!(!root.join("srv/s1.tmp").exists());
        assert!(!root.join("gone").exists());
        assert!(
            clean(&root.join("missing"), &Used::new())
                .unwrap()
                .is_empty()
        );
    }

    fn put(root: &Path, dir: &str) {
        std::fs::create_dir_all(root.join(dir)).unwrap();
        std::fs::write(root.join(dir).join("f"), "x").unwrap();
    }

    #[test]
    fn clean_sources_keeps_mcps_and_the_skill_commits_in_use() {
        let tmp = TempDir::new("agsync-test").unwrap();
        let root = tmp.path();
        let mut state = State::default();
        let claude = state.agent_mut("claude");
        claude.mcps.insert("srv".into(), tracked("h1", Some("m1")));
        claude.skills.insert("a".into(), tracked("h2", Some("k1")));
        claude.skills.insert("b".into(), tracked("h3", Some("k1")));
        for dir in [
            "srv/m1",
            "srv/old",
            "_skills/repo1/k1",
            "_skills/repo1/k0",
            "_skills/repo2/k1",
            "_skills/repo3/k9.tmp",
        ] {
            put(root, dir);
        }
        let removed = clean_sources(root, &state).unwrap();
        assert_eq!(removed.len(), 3, "{removed:?}");
        assert!(root.join("srv/m1/f").is_file());
        assert!(!root.join("srv/old").exists());
        assert!(root.join("_skills/repo1/k1/f").is_file());
        assert!(!root.join("_skills/repo1/k0").exists());
        assert!(
            root.join("_skills/repo2/k1/f").is_file(),
            "same commit stays"
        );
        assert!(
            !root.join("_skills/repo3").exists(),
            "empty repo folder goes"
        );
    }

    /// A folder link: a junction on Windows, which needs no privilege.
    fn link_dir(original: &Path, link: &Path) {
        #[cfg(unix)]
        std::os::unix::fs::symlink(original, link).unwrap();
        #[cfg(windows)]
        {
            let mut cmd = crate::process::command("cmd");
            cmd.args(["/C", "mklink", "/J"]).arg(link).arg(original);
            assert!(cmd.output().unwrap().status.success());
        }
    }

    #[test]
    fn a_link_never_takes_the_files_it_leads_to() {
        let tmp = TempDir::new("agsync-test").unwrap();
        let root = tmp.path().join("sources");
        let theirs = tmp.path().join("theirs");
        put(&theirs, "docs/sub");
        put(&theirs, "docs");
        std::fs::create_dir_all(root.join("srv")).unwrap();
        // A link as a name, as a commit, and as the whole skills folder.
        link_dir(&theirs, &root.join("x"));
        link_dir(&theirs, &root.join("srv").join("old"));
        link_dir(&theirs, &root.join("_skills"));
        let kept = || theirs.join("docs").join("sub").join("f").is_file();

        let removed = clean_sources(&root, &State::default()).unwrap();
        assert!(kept(), "{removed:?}");
        // Only the link that stands where a checkout would goes.
        assert_eq!(removed, [root.join("srv").join("old")]);
        assert!(!root.join("srv").exists());
        for link in ["x", "_skills"] {
            assert!(std::fs::symlink_metadata(root.join(link)).is_ok(), "{link}");
        }
        // The skill cache is cleaned by the same rule.
        assert!(clean(&root, &Used::new()).unwrap().is_empty());
        assert!(kept());
    }

    #[test]
    fn the_skills_folder_goes_when_no_skill_uses_it() {
        let tmp = TempDir::new("agsync-test").unwrap();
        let root = tmp.path();
        put(root, "_skills/repo1/k1");
        put(root, "srv/m1");
        let mut state = State::default();
        state
            .agent_mut("claude")
            .mcps
            .insert("srv".into(), tracked("h1", Some("m1")));
        clean_sources(root, &state).unwrap();
        assert!(!root.join("_skills").exists());
        assert!(root.join("srv/m1/f").is_file());
    }

    /// The migration: the first apply after the upgrade leaves the old per-skill folders
    /// (`sources/<skill>/<sha>`) out of every used pair, so they are removed, and what the
    /// new layout holds stays. A second run changes nothing.
    #[test]
    fn old_per_skill_checkouts_are_removed_and_the_new_layout_is_kept() {
        let tmp = TempDir::new("agsync-test").unwrap();
        let root = tmp.path();
        let mut state = State::default();
        let claude = state.agent_mut("claude");
        claude.mcps.insert("srv".into(), tracked("h1", Some("m1")));
        claude
            .skills
            .insert("tool".into(), tracked("h2", Some("k1")));
        put(root, "srv/m1");
        put(root, "tool/k1"); // old layout: one folder per skill name
        put(root, "other/k5"); // old layout, skill no longer tracked
        put(root, "_skills/repo1/k1"); // new layout
        let removed = clean_sources(root, &state).unwrap();
        assert_eq!(removed.len(), 2, "{removed:?}");
        assert!(!root.join("tool").exists());
        assert!(!root.join("other").exists());
        assert!(root.join("_skills/repo1/k1/f").is_file());
        assert!(root.join("srv/m1/f").is_file());
        assert!(
            clean_sources(root, &state).unwrap().is_empty(),
            "idempotent"
        );
    }
}
