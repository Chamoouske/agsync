//! Agent configs that hold a secret and that other users of the machine can read, like the ones
//! created before new files were born `0600`. Doctor only warns, and names the file, never the
//! secret.

use std::path::Path;

use super::Report;
use crate::agent;
use crate::manifest::Manifest;
use crate::mcp::McpSpec;
use crate::paths::Dirs;
use crate::secret::{self, MIN_USED_LEN};

pub(super) fn check(checks: &mut Report, dirs: &Dirs, manifest: Option<&Manifest>) {
    // On Windows the permissions are the folder's ACL, which agsync does not set on these files.
    if cfg!(windows) {
        return;
    }
    let values = values(&dirs.config, manifest);
    for (name, detect) in agent::AGENTS {
        let Ok(adapter) = detect() else { continue };
        for file in adapter.config_files() {
            check_file(checks, name, &file, &values);
        }
    }
}

/// The secrets agsync can tell apart: what `secrets.env` defines, and the environment value of
/// each name the manifest asks for.
fn values(config_dir: &Path, manifest: Option<&Manifest>) -> Vec<String> {
    let mut values = secret::file_values(config_dir);
    if let Some(manifest) = manifest {
        let own = manifest.mcps.values();
        let own = own.flat_map(|mcp| McpSpec::from_manifest(&mcp.value).secret_refs());
        let imports = manifest.imports.mcps.iter();
        let imports = imports.flat_map(|import| import.value.secrets.clone().unwrap_or_default());
        values.extend(
            own.chain(imports)
                .filter_map(|name| std::env::var(name).ok()),
        );
    }
    values.retain(|value| value.len() >= MIN_USED_LEN);
    values
}

fn check_file(checks: &mut Report, agent: &str, file: &Path, values: &[String]) {
    let Ok(bytes) = std::fs::read(file) else {
        return;
    };
    let text = String::from_utf8_lossy(&bytes);
    let holds = |value: &String| {
        // JSON, TOML and YAML strings escape quotes and backslashes.
        let escaped = serde_json::Value::from(value.as_str()).to_string();
        text.contains(value.as_str()) || text.contains(&escaped[1..escaped.len() - 1])
    };
    if values.iter().any(holds) && matches!(secret::file::is_private(file), Ok(false)) {
        // Quoted for the shell, so the command can be pasted as it is.
        let quoted = file.display().to_string().replace('\'', r"'\''");
        checks.warn(&format!(
            "{agent}: {} tem segredo em texto e pode ser lido por outros usuários; rode `chmod 600 '{quoted}'`",
            file.display()
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_come_from_the_secrets_file_and_from_the_names_the_manifest_asks_for() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        std::fs::write(tmp.path().join("secrets.env"), "A=from-file\nSHORT=x\n").unwrap();
        // PATH stands for a secret that only the environment has.
        let yaml = "version: 1\nmcps:\n  x:\n    command: c\n    env:\n      T: ${PATH}\n";
        let manifest = Manifest::parse(yaml).unwrap();
        let path = std::env::var("PATH").unwrap();
        assert_eq!(values(tmp.path(), None), ["from-file"]);
        assert_eq!(values(tmp.path(), Some(&manifest)), ["from-file", &path]);
    }
}
