//! The environment `agsync mcp-run` adds to the MCP child.

use std::collections::BTreeMap;

use crate::deliver::missing_hint;
use crate::mcp::McpSpec;
use crate::secret::Secrets;
use crate::wrapper;

/// The `env` entries of `spec`, the stdio MCP `name`, each `${VAR}` resolved by `secrets`
/// (process environment first, then `secrets.env`). Nothing else of `secrets.env` goes in.
/// Errors name the MCP or the missing variables, never a value.
pub fn child_env(
    spec: &McpSpec,
    name: &str,
    secrets: &Secrets,
) -> anyhow::Result<BTreeMap<String, String>> {
    let McpSpec::Stdio { env, .. } = spec else {
        anyhow::bail!("mcp {name} não é stdio; mcp-run só inicia servidores stdio");
    };
    let mut missing: Vec<String> = Vec::new();
    let mut resolved = BTreeMap::new();
    let lookup = |var: &str| secrets.lookup(var).map(|(_, value)| value);
    for (key, value) in env {
        for var in crate::secret::refs(value) {
            let absent = lookup(&var).is_none();
            if absent && !missing.contains(&var) {
                missing.push(var);
            }
        }
        resolved.insert(key.clone(), crate::secret::substitute(value, lookup));
    }
    if !missing.is_empty() {
        let hints: Vec<String> = missing.iter().map(|var| missing_hint(var)).collect();
        anyhow::bail!("mcp {name}: {}", hints.join("; "));
    }
    Ok(resolved)
}

/// One word of the command line with its `$agsync{VAR}` markers resolved. Only the
/// variables the `command` and `args` of `spec` declare are filled in.
pub fn argument(
    spec: &McpSpec,
    name: &str,
    secrets: &Secrets,
    text: &str,
) -> anyhow::Result<String> {
    let McpSpec::Stdio { command, args, .. } = spec else {
        anyhow::bail!("mcp {name} não é stdio; mcp-run só inicia servidores stdio");
    };
    let declared: Vec<String> = std::iter::once(command)
        .chain(args)
        .flat_map(|text| crate::secret::refs(text))
        .collect();
    let marked = crate::secret::refs(&wrapper::unmark(text));
    for var in marked.iter().filter(|var| declared.contains(var)) {
        if secrets.lookup(var).is_none() {
            anyhow::bail!("mcp {name}: {}", missing_hint(var));
        }
    }
    Ok(wrapper::resolve(text, |var| {
        let known = declared.iter().any(|d| d == var);
        secrets
            .lookup(var)
            .filter(|_| known)
            .map(|(_, value)| value)
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::Manifest;

    const YAML: &str = r#"version: 1
profiles: [work]
mcps:
  gh:
    command: node
    env: {TOKEN: "${MCPRUN_TOKEN}", URL: "https://${MCPRUN_HOST}/api", PLAIN: "x"}
  web:
    url: https://x.test/mcp
    headers: {Authorization: "Bearer ${MCPRUN_TOKEN}"}
"#;

    fn spec(name: &str) -> McpSpec {
        let manifest = Manifest::parse(YAML).unwrap();
        McpSpec::from_manifest(&manifest.mcps[name].value)
    }

    fn secrets(pairs: &[(&str, &str)]) -> Secrets {
        Secrets::from_file_values(
            pairs
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        )
    }

    #[test]
    fn declared_env_is_resolved_and_nothing_else_goes_in() {
        let secrets = secrets(&[
            ("MCPRUN_TOKEN", "tok-1"),
            ("MCPRUN_HOST", "h.test"),
            ("MCPRUN_OTHER", "not-declared"),
        ]);
        let env = child_env(&spec("gh"), "gh", &secrets).unwrap();
        let expected: BTreeMap<String, String> = [
            ("PLAIN", "x"),
            ("TOKEN", "tok-1"),
            ("URL", "https://h.test/api"),
        ]
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
        assert_eq!(env, expected);
    }

    #[test]
    fn process_environment_wins_over_the_file() {
        unsafe { std::env::set_var("MCPRUN_HOST_FROM_ENV", "env.test") };
        let yaml = "version: 1\nmcps:\n  a:\n    command: node\n    env: {H: \"${MCPRUN_HOST_FROM_ENV}\"}\n";
        let manifest = Manifest::parse(yaml).unwrap();
        let spec = McpSpec::from_manifest(&manifest.mcps["a"].value);
        let secrets = secrets(&[("MCPRUN_HOST_FROM_ENV", "file.test")]);
        let env = child_env(&spec, "a", &secrets).unwrap();
        assert_eq!(env["H"], "env.test");
    }

    #[test]
    fn missing_variables_are_named_without_values() {
        let secrets = secrets(&[("MCPRUN_TOKEN", "tok-secret-9")]);
        let err = format!("{:#}", child_env(&spec("gh"), "gh", &secrets).unwrap_err());
        assert!(err.contains("MCPRUN_HOST"), "{err}");
        assert!(err.contains("agsync secret set MCPRUN_HOST"), "{err}");
        assert!(!err.contains("MCPRUN_TOKEN"), "{err}");
        assert!(!err.contains("tok-secret-9"), "{err}");
    }

    #[test]
    fn http_mcp_is_an_error() {
        let secrets = secrets(&[("MCPRUN_TOKEN", "tok-1")]);
        let err = format!(
            "{:#}",
            child_env(&spec("web"), "web", &secrets).unwrap_err()
        );
        assert!(err.contains("web"), "{err}");
        assert!(err.contains("stdio"), "{err}");
        assert!(!err.contains("tok-1"), "{err}");
    }
}
