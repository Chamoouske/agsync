//! `agsync init` on the terminal: asks what is missing, then prints each step as it runs.

use agsync_core::init::{Access, FirstApply, Options, Saved, Scheduling};
use agsync_core::machine::Machine;
use agsync_core::paths::Dirs;

/// Runs every step. Returns false when a step failed. A missing `url` or empty
/// `profiles` is asked on the terminal; given values are kept as they are.
pub fn init(
    url: Option<String>,
    git_ref: Option<String>,
    profiles: Vec<String>,
    yes: bool,
    silent: bool,
) -> anyhow::Result<bool> {
    let dirs = Dirs::from_env()?;
    let url = match url {
        Some(url) => url,
        None => crate::prompt::ask("URL do repo de config")?,
    };
    let profiles = if profiles.is_empty() {
        split_profiles(&crate::prompt::ask(
            "Perfis desta maquina (separados por virgula)",
        )?)
    } else {
        profiles
    };
    let options = Options {
        url,
        git_ref,
        profiles,
        yes,
        silent,
    };

    println!("[1/5] machine.toml");
    let saved = agsync_core::init::save(&dirs, &options)?;
    print_saved(&saved);

    println!("[2/5] acesso ao repo");
    let access = agsync_core::init::check_access(&saved.machine);
    print_access(&saved.machine, &access);

    println!("[3/5] agendamento do check");
    print_schedule(&agsync_core::init::schedule());

    println!("[4/5] hook de shell");
    let hooked = agsync_core::shell::install(crate::prompt::from_flag(yes)).unwrap_or_else(|e| {
        eprintln!(
            "hook de shell falhou: {}",
            agsync_core::secret::redact(&format!("{e:#}"))
        );
        false
    });

    println!("[5/5] primeiro apply");
    let apply = first_apply(&access, yes, silent);
    print_apply(&apply);

    let reachable = matches!(access, Access::Reachable { .. });
    Ok(reachable && hooked && apply.ok())
}

fn split_profiles(answer: &str) -> Vec<String> {
    answer
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|p| !p.is_empty())
        .map(str::to_string)
        .collect()
}

fn print_saved(saved: &Saved) {
    println!("gravado {}", saved.file.display());
    println!("perfis ativos: {}", saved.machine.profiles.join(", "));
}

fn print_access(machine: &Machine, access: &Access) {
    match access {
        Access::Reachable { commit } => {
            println!(
                "repo ok: {} ({} em {commit})",
                machine.repo, machine.git_ref
            );
        }
        Access::Unreachable { reason, hint } => {
            let hint = hint.map(|h| format!("; {h}")).unwrap_or_default();
            eprintln!(
                "repo inacessivel: {}",
                agsync_core::secret::redact(&format!("{reason}{hint}"))
            );
        }
    }
}

fn print_schedule(schedule: &Scheduling) {
    match schedule {
        Scheduling::Scheduled(scheduled) => scheduled.print(),
        Scheduling::Failed { reason } => {
            eprintln!(
                "aviso: agendamento nao registrado: {}",
                agsync_core::secret::redact(reason)
            );
            eprintln!("o `agsync hook` dispara o check quando o shell abre");
        }
    }
}

/// Step 5 printing the plan and each step: skipped when the repo is unreachable.
fn first_apply(access: &Access, yes: bool, silent: bool) -> FirstApply {
    if !matches!(access, Access::Reachable { .. }) {
        return FirstApply::Unreachable;
    }
    match crate::apply::init_apply(yes, silent) {
        Ok(true) => FirstApply::Applied,
        Ok(false) => FirstApply::NoTty,
        Err(e) => FirstApply::Failed {
            reason: agsync_core::secret::redact(&format!("{e:#}")),
        },
    }
}

fn print_apply(apply: &FirstApply) {
    match apply {
        FirstApply::Applied => {}
        FirstApply::Unreachable => {
            println!("pulado: repo inacessivel; corrija e rode `agsync apply`");
        }
        FirstApply::NoTty => println!("pulado (sem TTY): rode `agsync apply --yes`"),
        FirstApply::Failed { reason } => eprintln!("apply falhou: {reason}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_profiles_accepts_commas_and_spaces() {
        assert_eq!(
            split_profiles(" work, personal  ci,,"),
            ["work", "personal", "ci"]
        );
    }
}
