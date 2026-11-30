//! Terminal text of `status`, `diff` and the plan apply shows before asking.

use agsync_core::plan::Action;
use agsync_core::report::view::ChangeView;
use agsync_core::report::{DiffView, Report, StatusView};

/// `agsync status`.
pub fn status() -> anyhow::Result<()> {
    print_status(&agsync_core::report::status_view()?);
    Ok(())
}

/// `agsync diff`.
pub fn diff() -> anyhow::Result<()> {
    print_plan(&agsync_core::report::diff_view()?, None);
    Ok(())
}

/// Prints the plan apply shows before asking: like `status`, without the header.
pub fn print_report_plan(report: &Report) {
    print_plan(&DiffView::of(report), Some(&report.skipped));
}

fn print_status(view: &StatusView) {
    let applied = view.applied.as_deref().unwrap_or("nenhum");
    println!("repo: {} ({})", view.repo, view.git_ref);
    println!("perfis ativos: {}", view.profiles.join(", "));
    println!("commit aplicado: {applied}");
    println!("commit remoto:   {}", view.remote);
    print_plan(&view.diff, Some(&view.skipped));
}

/// Changes, manual installs, builds, then `skipped` when given, then warnings.
fn print_plan(view: &DiffView, skipped: Option<&[String]>) {
    print_changes(view);
    print_manual(view);
    print_builds(view);
    if let Some(skipped) = skipped {
        print_skipped(skipped);
    }
    for line in &view.warnings {
        println!("aviso: {line}");
    }
}

fn print_changes(view: &DiffView) {
    for agent in &view.agents {
        println!("{}:", agent.agent);
        for change in &agent.changes {
            println!(
                "  {} {}: {}{}{}",
                change.kind,
                change.name,
                change.action.label(),
                detail_note(change),
                origin_note(change.origin.as_deref())
            );
        }
        if agent.changes.is_empty() {
            println!("  nada a mudar");
        }
    }
}

/// Lists manual installs that match a declared item by name, kind and agent: the
/// ones apply replaces (`--adopt`) or the ones it leaves alone.
fn print_manual(view: &DiffView) {
    let replaced = manual(view, Action::Adopt);
    if !replaced.is_empty() {
        println!();
        println!("!!! INSTALACOES MANUAIS que serao substituidas pela definicao do agsync.yaml:");
        replaced.iter().for_each(|line| println!("{line}"));
    }
    let kept = manual(view, Action::Conflict);
    if !kept.is_empty() {
        println!();
        println!(
            "instalacoes manuais com o mesmo nome no agsync.yaml (`agsync apply --adopt` substitui):"
        );
        kept.iter().for_each(|line| println!("{line}"));
    }
}

fn manual(view: &DiffView, action: Action) -> Vec<String> {
    let mut lines = Vec::new();
    for agent in &view.agents {
        for change in agent.changes.iter().filter(|c| c.action == action) {
            lines.push(format!(
                "  {}: {} {}{}",
                agent.agent,
                change.kind,
                change.name,
                detail_note(change)
            ));
        }
    }
    lines
}

fn print_builds(view: &DiffView) {
    if view.builds.is_empty() {
        return;
    }
    println!();
    println!("!!! BUILDS: estes comandos executam codigo de terceiros nesta maquina !!!");
    for job in &view.builds {
        println!(
            "  mcp {}: {} @ {} ({}){}",
            job.name,
            job.repo,
            job.sha,
            job.git_ref,
            origin_note(job.origin.as_deref())
        );
        if job.commands.is_empty() {
            println!("    (so checkout, nenhum comando)");
        }
        for command in &job.commands {
            println!("    $ {command}");
        }
    }
    println!();
}

fn print_skipped(skipped: &[String]) {
    if skipped.is_empty() {
        return;
    }
    println!("pulados:");
    for line in skipped {
        println!("  {line}");
    }
}

fn detail_note(change: &ChangeView) -> String {
    change
        .detail
        .as_ref()
        .map(|detail| format!(" [{detail}]"))
        .unwrap_or_default()
}

/// ` (de imports.<kind> <git>@<ref>)` for an imported item, empty for the main repo's.
fn origin_note(origin: Option<&str>) -> String {
    origin
        .map(|origin| format!(" (de {origin})"))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use agsync_core::compose::Origins;
    use agsync_core::report::view;

    use super::*;

    #[test]
    fn imported_items_name_their_origin() {
        let mut origins = Origins::new();
        let from = "imports.mcps https://x/team.git@main".to_string();
        origins.insert(("mcp", "team".to_string()), from);
        let note = |kind, name| origin_note(view::origin(&origins, kind, name).as_deref());
        assert_eq!(
            note("mcp", "team"),
            " (de imports.mcps https://x/team.git@main)"
        );
        assert_eq!(note("skill", "team"), "");
        assert_eq!(note("mcp", "local"), "");
    }
}
