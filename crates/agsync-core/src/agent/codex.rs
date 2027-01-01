//! Codex CLI adapter.
//!
//! MCP servers live in `$CODEX_HOME/config.toml` (default `~/.codex`), table
//! `[mcp_servers.<name>]`. Every `codex` call gets `CODEX_HOME` explicitly.
//!
//! `codex mcp add/remove` is used whenever it can express the entry. It has no flag for
//! `env_vars`, `http_headers` or `env_http_headers`, so an entry that needs one of them
//! is written by editing the TOML in place (`toml_edit`, comments and layout kept).
//! Skills are folders under `~/.agents/skills`, the user skills root Codex reads.
//! Plugins go through `codex plugin marketplace` and `codex plugin add/remove`; see
//! [`plugins`].

mod plugins;

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::Context;
use toml_edit::{Array, DocumentMut, InlineTable, Item, Table};

use super::{Adapter, backup, cli};
use crate::hash::hash_bytes;
use crate::mcp::{McpSpec, RefSpot};
use crate::plugin::PluginSpec;
use crate::secret::whole_ref;

/// Codex user config.
#[derive(Debug)]
pub struct Codex {
    exe: PathBuf,
    home: PathBuf,
    skills_dir: PathBuf,
    plugins: RefCell<Option<Vec<plugins::Installed>>>,
    servers: super::Memo<toml::Table>,
}

impl Codex {
    /// Finds `codex` in PATH and resolves `CODEX_HOME` and the skills root.
    pub fn detect() -> Result<Codex, String> {
        let exe = crate::which::require("codex")?;
        let user_home = crate::paths::home().map_err(|e| e.to_string())?;
        let home = match std::env::var_os("CODEX_HOME") {
            Some(dir) => PathBuf::from(dir),
            None => user_home.join(".codex"),
        };
        Ok(Codex::at(
            exe,
            home,
            user_home.join(".agents").join("skills"),
        ))
    }

    /// Adapter for explicit locations.
    pub fn at(exe: PathBuf, home: PathBuf, skills_dir: PathBuf) -> Codex {
        Codex {
            exe,
            home,
            skills_dir,
            plugins: RefCell::default(),
            servers: Default::default(),
        }
    }

    fn config_file(&self) -> PathBuf {
        self.home.join("config.toml")
    }

    fn read_text(&self) -> anyhow::Result<String> {
        let file = self.config_file();
        match crate::regular::read_to_string(&file) {
            Ok(text) => Ok(text),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
            Err(e) => Err(e).with_context(|| format!("ler {}", file.display())),
        }
    }

    fn table(&self) -> anyhow::Result<toml::Table> {
        let text = self.read_text()?;
        toml::from_str(&text).map_err(|e| {
            crate::toml_error::invalid(&self.config_file(), &text, e.span(), "valor inválido")
        })
    }

    fn servers(&self) -> anyhow::Result<std::rc::Rc<toml::Table>> {
        self.servers.get(|| {
            let table = self.table()?;
            let servers = table.get("mcp_servers").and_then(|v| v.as_table());
            Ok(servers.cloned().unwrap_or_default())
        })
    }

    fn written_hash(&self, name: &str) -> anyhow::Result<Option<String>> {
        Ok(self.servers()?.get(name).map(entry_hash))
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut cmd = crate::process::command(&self.exe);
        cmd.env("CODEX_HOME", &self.home).args(args);
        cmd
    }

    fn run(&self, args: &[String], show_output: bool) -> anyhow::Result<()> {
        self.plugins.take();
        self.servers.clear();
        let mut cmd = crate::process::command(&self.exe);
        cmd.env("CODEX_HOME", &self.home).args(args);
        let what = format!("codex {}", args.get(..2).unwrap_or(args).join(" "));
        cli::run(cmd, &what, show_output)
    }

    /// Sets `[mcp_servers.<name>]` to `entry`, keeping the rest of the file.
    fn set_entry(&self, name: &str, entry: Table) -> anyhow::Result<()> {
        let file = self.config_file();
        let text = self.read_text()?;
        let mut doc: DocumentMut = text.parse().map_err(|e: toml_edit::TomlError| {
            crate::toml_error::invalid(&file, &text, e.span(), e.message())
        })?;
        if !doc.contains_key("mcp_servers") {
            let mut servers = Table::new();
            servers.set_implicit(true);
            doc.insert("mcp_servers", Item::Table(servers));
        }
        let servers = doc
            .get_mut("mcp_servers")
            .and_then(Item::as_table_mut)
            .with_context(|| format!("mcp_servers em {} não é uma tabela", file.display()))?;
        servers.insert(name, Item::Table(entry));
        self.servers.clear();
        crate::atomic::write_user_file(&file, doc.to_string().as_bytes())
    }
}

impl Adapter for Codex {
    fn wraps_stdio(&self) -> bool {
        false
    }

    fn keeps_ref(&self, spot: RefSpot<'_>) -> bool {
        keeps_ref(spot)
    }

    fn mcps(&self) -> anyhow::Result<BTreeMap<String, String>> {
        let servers = self.servers()?;
        Ok(servers
            .iter()
            .map(|(name, value)| (name.clone(), entry_hash(value)))
            .collect())
    }

    fn mcp_spec(&self, name: &str) -> anyhow::Result<Option<McpSpec>> {
        Ok(self.servers()?.get(name).and_then(to_spec))
    }

    fn skills_dir(&self) -> PathBuf {
        self.skills_dir.clone()
    }

    fn config_files(&self) -> Vec<PathBuf> {
        vec![self.config_file()]
    }

    fn backup(&self, dir: &Path) -> anyhow::Result<()> {
        backup::copy(&self.config_file(), dir, "codex-config.toml")
    }

    fn write_mcp(&self, name: &str, spec: &McpSpec) -> anyhow::Result<()> {
        // The plan read this before the prompt; the file may have changed since.
        self.servers.clear();
        match cli_args(name, spec) {
            Some(args) => {
                if self.written_hash(name)?.is_some() {
                    self.run(&["mcp".into(), "remove".into(), name.into()], true)?;
                }
                self.run(&args, false)?;
            }
            None => self.set_entry(name, native(spec))?,
        }
        if self.written_hash(name)?.as_deref() != Some(spec.hash().as_str()) {
            anyhow::bail!("codex não gravou o mcp '{name}' como esperado");
        }
        Ok(())
    }

    fn remove_mcp(&self, name: &str) -> anyhow::Result<()> {
        // The plan read this before the prompt; the file may have changed since.
        self.servers.clear();
        if self.written_hash(name)?.is_none() {
            return Ok(());
        }
        self.run(&["mcp".into(), "remove".into(), name.into()], true)?;
        if self.written_hash(name)?.is_some() {
            anyhow::bail!("mcp '{name}' continua em {}", self.config_file().display());
        }
        Ok(())
    }

    fn plugin_support(&self) -> Result<(), String> {
        self.installed_plugins()
            .map(|_| ())
            .map_err(|e| format!("`codex plugin list` falhou: {e:#}"))
    }

    fn plugin_installed(&self, spec: &PluginSpec) -> anyhow::Result<Option<String>> {
        self.plugin_from_marketplace(spec)
    }

    fn plugin_named(&self, name: &str) -> anyhow::Result<Option<String>> {
        self.only_plugin_named(name)
    }

    fn plugin_present(&self, id: &str) -> anyhow::Result<bool> {
        self.has_plugin(id)
    }

    fn install_plugin(
        &self,
        spec: &PluginSpec,
        managed: &BTreeSet<String>,
    ) -> anyhow::Result<String> {
        self.add_plugin(spec, managed)
    }

    fn uninstall_plugin(&self, id: &str) -> anyhow::Result<()> {
        self.remove_plugin(id)
    }
}

/// Codex expands a variable only in its own fields: an env value that is exactly
/// `${KEY}` for its own key (`env_vars`), a header value that is exactly `${VAR}`
/// (`env_http_headers`) and `Authorization: Bearer ${VAR}` (`bearer_token_env_var`).
pub fn keeps_ref(spot: RefSpot<'_>) -> bool {
    match spot {
        RefSpot::Env { key, value } => whole_ref(value) == Some(key),
        RefSpot::Header { key, value } => {
            let bearer = value.strip_prefix("Bearer ").and_then(whole_ref);
            whole_ref(value).is_some() || (key == "Authorization" && bearer.is_some())
        }
        _ => false,
    }
}

/// Env keys whose value is exactly `${KEY}`: passed through from Codex's environment.
fn passed_through(env: &BTreeMap<String, String>) -> Vec<&str> {
    env.iter()
        .filter(|(key, value)| whole_ref(value) == Some(key.as_str()))
        .map(|(key, _)| key.as_str())
        .collect()
}

/// Where Codex keeps each header of a remote entry.
#[derive(Default)]
struct Headers<'a> {
    /// `bearer_token_env_var`, from `Authorization: Bearer ${VAR}`.
    bearer: Option<&'a str>,
    /// `env_http_headers`: header to variable, from values that are exactly `${VAR}`.
    from_env: Vec<(&'a str, &'a str)>,
    /// `http_headers`: fixed values.
    fixed: Vec<(&'a str, &'a str)>,
}

fn split_headers(headers: &BTreeMap<String, String>) -> Headers<'_> {
    let mut out = Headers::default();
    for (key, value) in headers {
        let bearer = value.strip_prefix("Bearer ").and_then(whole_ref);
        match (whole_ref(value), bearer) {
            (Some(var), _) => out.from_env.push((key, var)),
            (None, Some(var)) if key == "Authorization" => out.bearer = Some(var),
            _ => out.fixed.push((key, value)),
        }
    }
    out
}

/// `codex mcp add` arguments, or `None` when the CLI has no flag for some field.
fn cli_args(name: &str, spec: &McpSpec) -> Option<Vec<String>> {
    let mut out: Vec<String> = vec!["mcp".into(), "add".into(), name.into()];
    match spec {
        McpSpec::Stdio { command, args, env } => {
            if !passed_through(env).is_empty() {
                return None;
            }
            for (key, value) in env {
                out.push("--env".into());
                out.push(format!("{key}={value}"));
            }
            out.push("--".into());
            out.push(command.clone());
            out.extend(args.iter().cloned());
        }
        McpSpec::Http { url, headers } => {
            let headers = split_headers(headers);
            if !headers.from_env.is_empty() || !headers.fixed.is_empty() {
                return None;
            }
            out.push("--url".into());
            out.push(url.clone());
            if let Some(var) = headers.bearer {
                out.push("--bearer-token-env-var".into());
                out.push(var.into());
            }
        }
    }
    Some(out)
}

/// The Codex table for an entry.
fn native(spec: &McpSpec) -> Table {
    let mut table = Table::new();
    match spec {
        McpSpec::Stdio { command, args, env } => {
            table.insert("command", toml_edit::value(command.as_str()));
            if !args.is_empty() {
                table.insert("args", toml_edit::value(Array::from_iter(args)));
            }
            let names = passed_through(env);
            let fixed = env
                .iter()
                .filter(|(key, _)| !names.contains(&key.as_str()))
                .map(|(key, value)| (key.as_str(), value.as_str()));
            insert_map(&mut table, "env", fixed.collect());
            if !names.is_empty() {
                table.insert("env_vars", toml_edit::value(Array::from_iter(names)));
            }
        }
        McpSpec::Http { url, headers } => {
            table.insert("url", toml_edit::value(url.as_str()));
            let headers = split_headers(headers);
            if let Some(var) = headers.bearer {
                table.insert("bearer_token_env_var", toml_edit::value(var));
            }
            insert_map(&mut table, "http_headers", headers.fixed);
            insert_map(&mut table, "env_http_headers", headers.from_env);
        }
    }
    table
}

/// Inserts `key = { .. }` unless `pairs` is empty.
fn insert_map(table: &mut Table, key: &str, pairs: Vec<(&str, &str)>) {
    if pairs.is_empty() {
        return;
    }
    let map: InlineTable = pairs
        .into_iter()
        .map(|(k, v)| (k, toml_edit::Value::from(v)))
        .collect();
    table.insert(key, toml_edit::value(map));
}

fn entry_hash(value: &toml::Value) -> String {
    match to_spec(value) {
        Some(spec) => spec.hash(),
        None => hash_bytes(serde_json::to_string(value).unwrap_or_default().as_bytes()),
    }
}

/// The neutral form of a Codex entry: `env_vars` names read back as `NAME: ${NAME}`,
/// `bearer_token_env_var` as `Authorization: Bearer ${VAR}` and `env_http_headers` as
/// `${VAR}` header values.
fn to_spec(value: &toml::Value) -> Option<McpSpec> {
    let table = value.as_table()?;
    if let Some(url) = table.get("url") {
        let mut headers = string_map(table.get("http_headers"))?;
        for (key, var) in string_map(table.get("env_http_headers"))? {
            headers.insert(key, format!("${{{var}}}"));
        }
        if let Some(var) = table.get("bearer_token_env_var") {
            let bearer = format!("Bearer ${{{}}}", var.as_str()?);
            headers.insert("Authorization".to_string(), bearer);
        }
        let url = url.as_str()?.to_string();
        return Some(McpSpec::Http { url, headers });
    }
    let command = table.get("command")?.as_str()?.to_string();
    let args = match table.get("args") {
        Some(args) => strings(args)?,
        None => Vec::new(),
    };
    let mut env = string_map(table.get("env"))?;
    if let Some(names) = table.get("env_vars") {
        for name in strings(names)? {
            env.insert(name.clone(), format!("${{{name}}}"));
        }
    }
    Some(McpSpec::Stdio { command, args, env })
}

/// String map of an optional TOML table; `None` if any value is not a string.
fn string_map(value: Option<&toml::Value>) -> Option<BTreeMap<String, String>> {
    let Some(value) = value else {
        return Some(BTreeMap::new());
    };
    value
        .as_table()?
        .iter()
        .map(|(k, v)| v.as_str().map(|v| (k.clone(), v.to_string())))
        .collect()
}

fn strings(value: &toml::Value) -> Option<Vec<String>> {
    value
        .as_array()?
        .iter()
        .map(|v| v.as_str().map(str::to_string))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tmp::TempDir;

    const CONFIG: &str = r#"# user comment
model = "o3"

[profiles.fast]
model = "o4-mini" # trailing

[mcp_servers.manual]
command = "tool"
args = ["a"]
env_vars = ["TOKEN"]
env = { MODE = "x" }
"#;

    fn stdio(env: &[(&str, &str)]) -> McpSpec {
        McpSpec::Stdio {
            command: "node".into(),
            args: vec!["srv.js".into()],
            env: env
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        }
    }

    #[test]
    fn reads_env_vars_as_references() {
        let tmp = TempDir::new("agsync-test").unwrap();
        let codex = Codex::at(
            "codex-not-called".into(),
            tmp.path().into(),
            tmp.path().into(),
        );
        assert!(codex.mcps().unwrap().is_empty());
        std::fs::write(tmp.path().join("config.toml"), CONFIG).unwrap();
        codex.servers.clear();
        let expected = McpSpec::Stdio {
            command: "tool".into(),
            args: vec!["a".into()],
            env: BTreeMap::from([
                ("MODE".to_string(), "x".to_string()),
                ("TOKEN".to_string(), "${TOKEN}".to_string()),
            ]),
        };
        assert_eq!(codex.mcps().unwrap()["manual"], expected.hash());
    }

    #[test]
    fn cli_only_when_no_env_var_is_passed_through() {
        let plain = stdio(&[("MODE", "x"), ("TOKEN", "Bearer value")]);
        let args = cli_args("srv", &plain).unwrap();
        assert_eq!(
            args,
            [
                "mcp",
                "add",
                "srv",
                "--env",
                "MODE=x",
                "--env",
                "TOKEN=Bearer value",
                "--",
                "node",
                "srv.js"
            ]
        );
        let passed = stdio(&[("TOKEN", "${TOKEN}")]);
        assert_eq!(cli_args("srv", &passed), None);
    }

    #[test]
    fn file_edit_keeps_the_rest_and_round_trips() {
        let tmp = TempDir::new("agsync-test").unwrap();
        std::fs::write(tmp.path().join("config.toml"), CONFIG).unwrap();
        let codex = Codex::at(
            "codex-not-called".into(),
            tmp.path().into(),
            tmp.path().into(),
        );
        let spec = stdio(&[("MODE", "x"), ("TOKEN", "${TOKEN}")]);
        codex.set_entry("srv", native(&spec)).unwrap();
        let text = std::fs::read_to_string(tmp.path().join("config.toml")).unwrap();
        assert!(text.starts_with(CONFIG), "{text}");
        assert!(text.contains("env_vars = [\"TOKEN\"]"), "{text}");
        assert_eq!(codex.mcps().unwrap()["srv"], spec.hash());

        let empty = TempDir::new("agsync-test").unwrap();
        let codex = Codex::at(
            "codex-not-called".into(),
            empty.path().into(),
            empty.path().into(),
        );
        codex.set_entry("srv", native(&spec)).unwrap();
        let text = std::fs::read_to_string(empty.path().join("config.toml")).unwrap();
        assert!(text.starts_with("[mcp_servers.srv]"), "{text}");
    }

    #[test]
    fn remote_headers_map_to_codex_fields_and_back() {
        let headers = |pairs: &[(&str, &str)]| {
            pairs
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect::<BTreeMap<_, _>>()
        };
        let url = "https://x/mcp".to_string();
        let bearer = McpSpec::Http {
            url: url.clone(),
            headers: headers(&[("Authorization", "Bearer ${TOK}")]),
        };
        let args = cli_args("r", &bearer).unwrap();
        assert_eq!(
            args,
            [
                "mcp",
                "add",
                "r",
                "--url",
                "https://x/mcp",
                "--bearer-token-env-var",
                "TOK"
            ]
        );
        let mixed = McpSpec::Http {
            url,
            headers: headers(&[
                ("Authorization", "Bearer ${TOK}"),
                ("X-Env", "${KEY}"),
                ("X-Team", "t1"),
            ]),
        };
        assert_eq!(cli_args("r", &mixed), None);
        let text = native(&mixed).to_string();
        assert!(text.contains("bearer_token_env_var = \"TOK\""), "{text}");
        assert!(
            text.contains("env_http_headers = { X-Env = \"KEY\" }"),
            "{text}"
        );
        assert!(
            text.contains("http_headers = { X-Team = \"t1\" }"),
            "{text}"
        );
        let value: toml::Value = toml::from_str(&text).unwrap();
        assert_eq!(to_spec(&value), Some(mixed));
    }

    #[test]
    fn reads_one_entry_with_an_empty_env_table() {
        let tmp = TempDir::new("agsync-test").unwrap();
        let codex = Codex::at(
            "codex-not-called".into(),
            tmp.path().into(),
            tmp.path().into(),
        );
        let file = "[mcp_servers.1mcp]
command = \"1mcp\"
args = [\"proxy\"]

[mcp_servers.1mcp.env]
";
        std::fs::write(tmp.path().join("config.toml"), file).unwrap();
        codex.servers.clear();
        let legacy = McpSpec::Stdio {
            command: "1mcp".into(),
            args: vec!["proxy".into()],
            env: BTreeMap::new(),
        };
        assert_eq!(codex.mcp_spec("1mcp").unwrap(), Some(legacy));
    }

    #[cfg(unix)]
    #[test]
    fn set_entry_keeps_the_link_and_the_mode() {
        let tmp = TempDir::new("agsync-test").unwrap();
        let (link, file) = crate::tmp::linked(tmp.path(), "config.toml", CONFIG);
        let home = link.parent().unwrap();
        let codex = Codex::at("codex-not-called".into(), home.into(), home.into());
        codex.set_entry("srv", native(&stdio(&[]))).unwrap();
        assert!(crate::tmp::still_linked(&link, &file).contains("[mcp_servers.srv]"));
    }
}
