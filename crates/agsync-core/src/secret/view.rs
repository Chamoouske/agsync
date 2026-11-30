//! What the Saúde screen shows of the secrets: each name, where its value comes from and who
//! uses it. Never a value: this module reads the names of `secrets.env` and the `${VAR}` of the
//! applied `agsync.yaml`, and the only value it touches is the one [`set`] writes.

use std::collections::BTreeMap;

use serde::Serialize;

use super::{file, file_path, valid_name};
use crate::machine::Machine;
use crate::manifest::{Manifest, selected};
use crate::mcp::McpSpec;
use crate::paths::Dirs;
use crate::state::State;

/// Where the value of a secret comes from, in the order agsync looks: the environment first.
#[derive(Serialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    /// `secrets.env`.
    File,
    /// The environment of the process: it wins over the file, and agsync only informs.
    Env,
    /// Asked for by `agsync.yaml`, defined nowhere.
    Missing,
}

/// One secret.
#[derive(Serialize, Debug)]
pub struct Row {
    pub name: String,
    pub source: Source,
    /// `secrets.env` has a value for it, whatever the environment says: writing it again
    /// overwrites that value, so the screen asks first.
    pub in_file: bool,
    /// What asks for it, as `mcp context7`. Empty when nothing known does.
    pub used_by: Vec<String>,
}

/// Every secret the screen lists, by name.
#[derive(Serialize, Debug)]
pub struct Table {
    /// Where `secrets.env` is (it may not exist yet).
    pub file: String,
    pub rows: Vec<Row>,
    /// The applied `agsync.yaml` was read from the local cache: without it `used_by` is empty
    /// and a secret that only the yaml asks for is not listed.
    pub references_read: bool,
}

/// The secrets of this machine, with no network: `secrets.env`, the environment and the
/// `agsync.yaml` of the applied commit in the snapshot cache.
pub fn table(dirs: &Dirs) -> anyhow::Result<Table> {
    let path = file_path(&dirs.config);
    let mut rows: BTreeMap<String, Row> = BTreeMap::new();
    for entry in file::list(&path)? {
        rows.insert(
            entry.name.clone(),
            Row {
                name: entry.name,
                source: Source::Missing,
                in_file: entry.defined,
                used_by: Vec::new(),
            },
        );
    }
    let references = references(dirs);
    for (name, used_by) in references.iter().flatten() {
        let row = rows.entry(name.clone()).or_insert_with(|| Row {
            name: name.clone(),
            source: Source::Missing,
            in_file: false,
            used_by: Vec::new(),
        });
        row.used_by.clone_from(used_by);
    }
    for row in rows.values_mut() {
        row.source = if std::env::var_os(&row.name).is_some() {
            Source::Env
        } else if row.in_file {
            Source::File
        } else {
            Source::Missing
        };
    }
    Ok(Table {
        file: path.display().to_string(),
        rows: rows.into_values().collect(),
        references_read: references.is_some(),
    })
}

/// The `${VAR}` of the mcps the applied `agsync.yaml` selects for this machine, by name, with who
/// asks for each. `None` when it cannot be read from the cache (nothing applied, entry pruned).
fn references(dirs: &Dirs) -> Option<BTreeMap<String, Vec<String>>> {
    let machine = Machine::load(&dirs.machine_file()).ok()?;
    let commit = State::load(&dirs.state_file()).ok()?.commit?;
    let tree = crate::snapshot_cache::find(&dirs.snapshot_cache(), &machine.repo, &commit)?;
    let text = std::fs::read_to_string(tree.join("agsync.yaml")).ok()?;
    let manifest = Manifest::parse(&text).ok()?;
    let mut found: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (name, mcp) in &manifest.mcps {
        if !selected(&mcp.value.profiles, &machine.profiles) {
            continue;
        }
        for var in McpSpec::from_manifest(&mcp.value).secret_refs() {
            found.entry(var).or_default().push(format!("mcp {name}"));
        }
    }
    Some(found)
}

/// Writes `name=value` to `secrets.env`, replacing the value it had. The caller asked the user
/// before replacing one. Nothing here echoes the value, not even in an error.
pub fn set(dirs: &Dirs, name: &str, value: &str) -> anyhow::Result<()> {
    if !valid_name(name) {
        anyhow::bail!("nome invalido (use letras, numeros e _)");
    }
    if value.is_empty() {
        anyhow::bail!("valor vazio; nada gravado");
    }
    file::set(&file_path(&dirs.config), name, value)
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

    /// Applies `yaml` as the commit `abc` of the repo `git@h:r.git`, in the local files only.
    fn applied(dirs: &Dirs, yaml: &str) {
        std::fs::create_dir_all(&dirs.config).unwrap();
        std::fs::write(
            dirs.machine_file(),
            "repo = \"git@h:r.git\"\nprofiles = [\"work\"]\n",
        )
        .unwrap();
        let mut state = State::default();
        state.applied("abc");
        std::fs::create_dir_all(&dirs.data).unwrap();
        state.save(&dirs.state_file()).unwrap();
        let entry = crate::snapshot_cache::entry(&dirs.snapshot_cache(), "git@h:r.git", "abc");
        std::fs::create_dir_all(entry.join("tree")).unwrap();
        std::fs::write(entry.join("tree").join("agsync.yaml"), yaml).unwrap();
        std::fs::write(entry.join("used"), "").unwrap();
    }

    #[test]
    fn nothing_set_and_nothing_applied_is_an_empty_table() {
        let tmp = TempDir::new("agsync-test").unwrap();
        let table = table(&dirs(&tmp)).unwrap();
        assert!(table.rows.is_empty());
        assert!(!table.references_read);
    }

    #[test]
    fn rows_join_the_file_and_the_yaml_and_say_who_asks() {
        let tmp = TempDir::new("agsync-test").unwrap();
        let dirs = dirs(&tmp);
        applied(
            &dirs,
            "version: 1\nprofiles: [work, home]\nmcps:\n  context7:\n    url: https://x.test/mcp\n    headers:\n      Authorization: Bearer ${AGSYNC_VIEW_TEST_KEY}\n  other:\n    command: tool\n    env:\n      TOKEN: ${AGSYNC_VIEW_TEST_TOKEN}\n  homeonly:\n    profiles: [home]\n    command: tool\n    env:\n      TOKEN: ${AGSYNC_VIEW_TEST_HOME}\n",
        );
        set(&dirs, "AGSYNC_VIEW_TEST_TOKEN", "valor-um").unwrap();
        set(&dirs, "AGSYNC_VIEW_TEST_LOOSE", "valor-dois").unwrap();

        let table = table(&dirs).unwrap();
        assert!(table.references_read);
        let by_name = |name: &str| table.rows.iter().find(|r| r.name == name).unwrap();
        let key = by_name("AGSYNC_VIEW_TEST_KEY");
        assert_eq!((key.source, key.in_file), (Source::Missing, false));
        assert_eq!(key.used_by, ["mcp context7"]);
        let token = by_name("AGSYNC_VIEW_TEST_TOKEN");
        assert_eq!((token.source, token.in_file), (Source::File, true));
        assert_eq!(token.used_by, ["mcp other"]);
        let loose = by_name("AGSYNC_VIEW_TEST_LOOSE");
        assert!(loose.used_by.is_empty());
        // The mcp of another profile asks for nothing on this machine.
        assert!(table.rows.iter().all(|r| r.name != "AGSYNC_VIEW_TEST_HOME"));
        // Sorted by name, and no value anywhere.
        let names: Vec<_> = table.rows.iter().map(|r| r.name.as_str()).collect();
        let mut sorted = names.clone();
        sorted.sort_unstable();
        assert_eq!(names, sorted);
        let json = serde_json::to_string(&table).unwrap();
        assert!(
            !json.contains("valor-um") && !json.contains("valor-dois"),
            "{json}"
        );
    }

    #[test]
    fn set_refuses_a_bad_name_or_an_empty_value_without_echoing_the_value() {
        let tmp = TempDir::new("agsync-test").unwrap();
        let dirs = dirs(&tmp);
        let bad = set(&dirs, "dois nomes", "valor-secreto-xyz").unwrap_err();
        assert!(!format!("{bad:#}").contains("valor-secreto-xyz"));
        assert!(set(&dirs, "OK_NAME", "").is_err());
        let multiline = set(&dirs, "OK_NAME", "valor-secreto-xyz\noutro").unwrap_err();
        assert!(!format!("{multiline:#}").contains("valor-secreto-xyz"));
        assert!(!file_path(&dirs.config).exists());
    }
}
