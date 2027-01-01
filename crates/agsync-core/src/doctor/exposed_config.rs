//! Agent configs that hold a secret and that other users of the machine can read, like the ones
//! created before new files were born `0600`. Doctor only warns, and names the file, never the
//! secret.

use std::path::Path;

use super::Report;
use crate::agent;
use crate::manifest::Manifest;
use crate::mcp::McpSpec;
use crate::paths::Dirs;
use crate::secret::{self, MIN_USED_LEN, Secrets};

pub(super) fn check(checks: &mut Report, dirs: &Dirs, manifest: Option<&Manifest>) {
    // On Windows the permissions are the folder's ACL, which agsync does not set on these files.
    if cfg!(windows) {
        return;
    }
    if let Err(e) = Secrets::load(&secret::file_path(&dirs.config)) {
        partial(checks, &format!("{e:#}"));
    }
    if manifest.is_none() {
        partial(
            checks,
            "sem o agsync.yaml, segredos que só existem no ambiente não foram procurados",
        );
    }
    let values = values(&dirs.config, manifest);
    for (name, detect) in agent::AGENTS {
        let Ok(adapter) = detect() else { continue };
        for file in adapter.config_files() {
            check_file(checks, name, &file, &values);
        }
    }
}

fn partial(checks: &mut Report, why: &str) {
    checks.info(&format!(
        "checagem parcial de segredo em config legível por outros: {why}"
    ));
}

/// The secrets agsync can tell apart: what `secrets.env` defines, and the environment value of
/// each name the manifest asks for.
fn values(config_dir: &Path, manifest: Option<&Manifest>) -> Vec<String> {
    // Said already, by the `Secrets::load` of [`check`].
    let mut values = secret::file_values(config_dir).unwrap_or_default();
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
    // A folder or file of the machine, like a `${PROJETOS}` of the manifest, is no secret.
    let is_path = |value: &str| Path::new(value).is_absolute() && Path::new(value).exists();
    values.retain(|value| value.len() >= MIN_USED_LEN && !is_path(value));
    values
}

fn check_file(checks: &mut Report, agent: &str, file: &Path, values: &[String]) {
    // Before reading: a closed file needs no look, and a FIFO would block the read.
    if !file.is_file() || !matches!(secret::file::is_private(file), Ok(false)) {
        return;
    }
    let bytes = match std::fs::read(file) {
        Ok(bytes) => bytes,
        Err(e) => return partial(checks, &format!("ler {}: {e}", file.display())),
    };
    let text = String::from_utf8_lossy(&bytes);
    let path = file.display().to_string();
    let home = crate::paths::home().map(|home| home.display().to_string());
    let home = home.unwrap_or_default();
    let holds = |value: &String| {
        // A `${HOME}` or `${USER}` of the manifest is part of any path of the user: no secret.
        if path.contains(value.as_str()) || home.contains(value.as_str()) {
            return false;
        }
        // JSON, TOML and double-quoted YAML escape with `\`; single-quoted YAML doubles `'`.
        let escaped = serde_json::Value::from(value.as_str()).to_string();
        text.contains(value.as_str())
            || text.contains(&escaped[1..escaped.len() - 1])
            || text.contains(&value.replace('\'', "''"))
    };
    if values.iter().any(holds) {
        // A link is closed where it leads.
        let target = std::fs::canonicalize(file).ok();
        let fix = super::open_disk(target.as_deref().and_then(Path::parent))
            .map(str::to_string)
            .unwrap_or_else(|| format!("rode `chmod 600 {}`", shell_word(&path, &home)));
        checks.warn(&format!(
            "{agent}: {path} tem segredo em texto e pode ser lido por outros usuários; {fix}"
        ));
    }
}

/// `path` as a word to paste in a shell. When the output masks a part of it (a `${HOME}` that
/// was resolved), it starts at `"$HOME"`, so the command still runs.
pub(crate) fn shell_word(path: &str, home: &str) -> String {
    let quote = |text: &str| format!("'{}'", text.replace('\'', r"'\''"));
    let inside = path.strip_prefix(home).and_then(|p| p.strip_prefix('/'));
    match inside {
        Some(rest) if !home.is_empty() && secret::redact(path) != path => {
            format!(r#""$HOME"/{}"#, quote(rest))
        }
        _ => quote(path),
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

    #[cfg(unix)]
    #[test]
    fn a_secret_with_an_apostrophe_is_found_in_single_quoted_yaml() {
        use std::os::unix::fs::PermissionsExt;
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let file = tmp.path().join("config.yaml");
        std::fs::write(&file, "T: 'it''s-secret'\n").unwrap();
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
        let mut report = Report::default();
        check_file(&mut report, "hermes", &file, &["it's-secret".to_string()]);
        assert_eq!(report.checks.len(), 1);
    }

    #[cfg(unix)]
    #[test]
    fn the_home_path_is_no_secret_even_for_a_config_outside_it() {
        use std::os::unix::fs::PermissionsExt;
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let file = tmp.path().join("config.toml");
        let home = crate::paths::home().unwrap().display().to_string();
        std::fs::write(&file, format!("args = [\"{home}/srv.js\"]\n")).unwrap();
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
        let mut report = Report::default();
        check_file(&mut report, "codex", &file, &[home]);
        assert!(report.checks.is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn a_disk_that_refuses_chmod_gets_no_chmod_advice() {
        use std::os::unix::fs::PermissionsExt;
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let file = tmp.path().join("config.toml");
        std::fs::write(&file, "T = \"valor-9137\"\n").unwrap();
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
        let said = |open: bool| {
            crate::atomic::tests::OPEN_DISK.set(open);
            let mut report = Report::default();
            check_file(&mut report, "codex", &file, &["valor-9137".to_string()]);
            crate::atomic::tests::OPEN_DISK.set(false);
            format!("{:?}", serde_json::to_string(&report).unwrap())
        };
        assert!(said(false).contains("chmod 600"));
        assert!(!said(true).contains("chmod"));
        assert!(said(true).contains("não pode ser restringida"));
        // The probe leaves nothing.
        assert_eq!(std::fs::read_dir(tmp.path()).unwrap().count(), 1);
    }
}
