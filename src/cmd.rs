//! `secret` and `validate` commands.

use std::io::{BufRead, IsTerminal};
use std::path::Path;

use agsync_core::paths::Dirs;
use agsync_core::prompt::yes_or;
use agsync_core::secret;
use agsync_core::secret::reapply::{self, Outcome};

use crate::apply::print_event;
use crate::prompt::TerminalYesByDefault;

/// Reads a value (no echo on a terminal, else one stdin line), stores it in `secrets.env`,
/// then offers to reapply the MCPs that use it; `yes` reapplies without asking.
pub fn secret_set(name: &str, yes: bool) -> anyhow::Result<()> {
    if !secret::valid_name(name) {
        anyhow::bail!("nome '{name}' inválido (use letras, números e _)");
    }
    let dirs = Dirs::from_env()?;
    let value = if std::io::stdin().is_terminal() {
        rpassword::prompt_password(format!("valor de {name}: "))?
    } else {
        let mut line = String::new();
        std::io::stdin().lock().read_line(&mut line)?;
        line.trim_end_matches(['\r', '\n']).to_string()
    };
    if value.is_empty() {
        anyhow::bail!("valor vazio; nada gravado");
    }
    let file = secret::file_path(&dirs.config);
    secret::file::set(&file, name, &value)?;
    if matches!(secret::file::is_private(&file), Ok(false)) {
        let why = secret::file::chmod_fix(&file).map_or_else(
            || {
                ": o disco não deixa restringir a permissão (vfat ou CIFS); mude as opções da \
                 montagem ou o arquivo de disco"
                    .to_string()
            },
            |fix| format!("; {fix}"),
        );
        eprintln!(
            "aviso: {} pode ser lido por outros usuários{why}",
            file.display()
        );
    }
    println!("{name} gravado em {}", file.display());
    match reapply::plan(name) {
        Ok(planned) => reapply_users(name, planned, yes),
        Err(e) => {
            let e = secret::redact_with(&format!("{e:#}"), &[value]);
            eprintln!("aviso: não deu para ver quem usa {name}: {e}; rode `agsync apply`");
            Ok(())
        }
    }
}

/// Lists who uses `name`, asks and rewrites the outdated ones.
fn reapply_users(name: &str, planned: Option<reapply::Planned>, yes: bool) -> anyhow::Result<()> {
    let Some(planned) = planned else {
        println!("nenhum agente ou MCP aplicado usa {name}");
        return Ok(());
    };
    println!("{name} é usado por:");
    for item in &planned.users {
        println!("  {item}");
    }
    if !planned.left.is_empty() {
        let left = planned.left.join(", ");
        println!("com outras mudanças, ficam para `agsync apply`: {left}");
    }
    if planned.outdated.is_empty() {
        println!("nada a reaplicar");
        return planned.close();
    }
    println!("a reaplicar: {}", planned.outdated.join(", "));
    let confirm = yes_or(yes, &TerminalYesByDefault);
    match planned.apply(confirm, &mut print_event)? {
        Outcome::Declined { line } => {
            println!("não reaplicado; {line}");
            Ok(())
        }
        Outcome::Applied { applied, rewritten } => {
            for line in &applied.hints {
                println!("{line}");
            }
            if !rewritten.is_empty() {
                println!("atualizado: {}", rewritten.join(", "));
                println!(
                    "Reinicie ou reconecte o MCP nos agentes já abertos para usar o valor novo."
                );
            }
            applied.check()
        }
    }
}

/// Prints the names in `secrets.env`, one per line.
pub fn secret_list() -> anyhow::Result<()> {
    let dirs = Dirs::from_env()?;
    for entry in secret::file::list(&secret::file_path(&dirs.config))? {
        println!("{}", entry.name);
    }
    Ok(())
}

/// Checks the `agsync.yaml` at `path` and says it is valid; errors go back to `main`.
pub fn validate(path: &Path) -> anyhow::Result<()> {
    agsync_core::validate::validate(path)?;
    println!("{} válido", path.display());
    Ok(())
}
