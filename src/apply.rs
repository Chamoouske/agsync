//! `agsync apply` on the terminal: the plan, each step as it happens, then the closing
//! lines.

use agsync_core::apply::{Applied, Event, InitPlan, settle_check};
use agsync_core::lock::Lock;
use agsync_core::paths::Dirs;
use agsync_core::prompt::{Confirm, yes_or};
use agsync_core::report::Report;

use crate::prompt::Terminal;
use crate::report::print_report_plan;

/// `agsync apply`: plans the remote head and writes it.
pub fn apply(confirm: &dyn Confirm, adopt: bool) -> anyhow::Result<()> {
    let _lock = Lock::wait(&Dirs::from_env()?)?;
    let report = Report::build(adopt)?;
    write(report, confirm)
}

/// `agsync init`'s last step: [`apply`] without asking when `--yes`, `--silent-update`
/// or `silentUpdate` say so. Returns false when it would have to ask without a
/// terminal; nothing is written then.
pub fn init_apply(yes: bool, silent: bool) -> anyhow::Result<bool> {
    match agsync_core::apply::init_plan(yes, silent, &Terminal)? {
        InitPlan::Skipped { note } => {
            print_note(note);
            Ok(false)
        }
        InitPlan::Ready {
            lock: _lock,
            report,
            note,
            skip_prompt,
        } => {
            print_note(note);
            let confirm = yes_or(skip_prompt, &Terminal);
            write(*report, confirm)?;
            Ok(true)
        }
    }
}

fn print_note(note: Option<&str>) {
    if let Some(note) = note {
        println!("{note}");
    }
}

/// Shows the plan, asks, applies, then prints the closing lines. The caller holds the
/// lock.
fn write(report: Report, confirm: &dyn Confirm) -> anyhow::Result<()> {
    print_report_plan(&report);
    let applied = agsync_core::apply::run(
        report,
        confirm,
        "agsync apply",
        settle_check,
        &mut print_event,
    )?;
    finish(&applied)
}

/// One step of the apply, as it happens.
pub fn print_event(event: &Event) {
    match event {
        Event::BuildStarted { name, sha } => println!("build mcp {name} ({sha})..."),
        Event::BuildDone { name } => println!("build mcp {name}: ok"),
        Event::BuildFailed { name, error } => eprintln!("mcp {name}: {error}; item pulado"),
        Event::BackupFailed { agent, error } => {
            eprintln!("{agent}: backup falhou, agente pulado: {error}")
        }
        Event::Written {
            agent,
            kind,
            name,
            action,
        } => println!("{agent}: {kind} {name}: ok ({})", action.label()),
        Event::ItemFailed {
            agent,
            kind,
            name,
            error,
        } => eprintln!("{agent}: {kind} {name} falhou: {error}"),
        Event::StateSaveFailed { error } => eprintln!("gravar state.json falhou: {error}"),
        Event::Cleaned { count } => {
            println!("limpeza: {count} item(ns) sem uso ou antigo(s) removido(s)")
        }
        Event::CleanupFailed { error } => {
            eprintln!("aviso: limpeza do cache falhou: {error}")
        }
    }
}

/// Lines after the steps; an error names the failures, if any.
pub fn finish(applied: &Applied) -> anyhow::Result<()> {
    if !applied.confirmed {
        println!("cancelado");
        return Ok(());
    }
    if !applied.pending {
        println!("nada a aplicar");
    }
    if applied.mcp_written {
        println!("Mudancas de MCP so valem apos reiniciar o agente.");
    }
    for hint in &applied.hints {
        println!("{hint}");
    }
    applied.check()
}
