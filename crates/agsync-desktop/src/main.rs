#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod applog;

use agsync_core::apply::{self, Applied, Event, ReviewedBuild};
use agsync_core::lock::Lock;
use agsync_core::paths::Dirs;
use agsync_core::prompt::Yes;
use agsync_core::report::{self, Report, StatusView};
use tauri::ipc::Channel;

/// Logs a command that failed and hands the message to the window as it is: the window shows
/// the real output, the log keeps it.
fn failed(command: &str, message: String) -> String {
    applog::error(&format!("{command}: {message}"));
    message
}

/// `agsync status` as data for the window. `adopt` plans as `--adopt` does: every manual
/// install of the same name is shown as adopted instead of left alone.
#[tauri::command]
async fn status(adopt: Option<bool>) -> Result<StatusView, String> {
    tauri::async_runtime::spawn_blocking(move || report::status_view_with(adopt.unwrap_or(false)))
        .await
        .map_err(|e| failed("status", e.to_string()))?
        .map_err(|e| failed("status", format!("{e:#}")))
}

/// `agsync apply` for the plan the user reviewed: the repo at commit `reviewed` and the
/// builds `reviewed_builds` it showed. Refused, with nothing written, when the repo or a
/// build moved since, or when a build runs without `third_party`. Each step goes to
/// `on_event` as it happens; the result lists them all.
#[tauri::command]
async fn apply(
    adopt: bool,
    reviewed: String,
    reviewed_builds: Vec<ReviewedBuild>,
    third_party: bool,
    on_event: Channel<Event>,
) -> Result<Applied, String> {
    applog::info(&format!("apply: iniciado (adopt={adopt})"));
    let applied = tauri::async_runtime::spawn_blocking(move || {
        apply_reviewed(adopt, &reviewed, &reviewed_builds, third_party, &on_event)
    })
    .await
    .map_err(|e| failed("apply", e.to_string()))?
    .map_err(|e| failed("apply", format!("{e:#}")))?;
    log_applied(&applied);
    Ok(applied)
}

/// What an apply did, for the log: the totals, and the output of each thing that failed.
fn log_applied(applied: &Applied) {
    let written = applied
        .events
        .iter()
        .filter(|e| matches!(e, Event::Written { .. }))
        .count();
    let level = if applied.failures > 0 {
        applog::Level::Error
    } else {
        applog::Level::Info
    };
    applog::record(
        level,
        &format!(
            "apply: terminou ({written} aplicados, {} pulados, {} falhas)",
            applied.skipped.len(),
            applied.failures
        ),
    );
    for event in &applied.events {
        match event {
            Event::BuildFailed { name, error } => {
                applog::error(&format!("apply: build do mcp {name} falhou: {error}"))
            }
            Event::BackupFailed { agent, error } => {
                applog::error(&format!("apply: backup de {agent} falhou: {error}"))
            }
            Event::ItemFailed {
                agent,
                kind,
                name,
                error,
            } => applog::error(&format!("apply: {agent} {kind} {name} falhou: {error}")),
            Event::StateSaveFailed { error } => {
                applog::error(&format!("apply: gravar state.json falhou: {error}"))
            }
            _ => {}
        }
    }
}

fn apply_reviewed(
    adopt: bool,
    reviewed: &str,
    reviewed_builds: &[ReviewedBuild],
    third_party: bool,
    on_event: &Channel<Event>,
) -> anyhow::Result<Applied> {
    let _lock = Lock::wait(&Dirs::from_env()?)?;
    let report = Report::build(adopt)?;
    let builds = ReviewedBuild::of(&report);
    if let Err(e) = apply::ensure_reviewed(
        &report.remote,
        reviewed,
        &builds,
        reviewed_builds,
        third_party,
    ) {
        report.snapshot.close()?;
        return Err(e);
    }
    // The review and the dialog were the question; the answer is already yes.
    apply::run(
        report,
        &Yes,
        "agsync apply",
        apply::settle_check,
        &mut |event| {
            // The window may be gone; the apply goes on and the result still comes back.
            let _ = on_event.send(event.clone());
        },
    )
}

/// Opens the app log with the system's program for it and returns its path, to show. The path
/// is never taken from the window. The log is the file "Abrir log" opens (PER-48, PER-74).
#[tauri::command]
async fn open_logs() -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let log = applog::location()?;
        // A first run may have written nothing yet; the file must exist to be opened.
        applog::info("log aberto pelo usuário");
        open_path(&log)?;
        Ok(log.display().to_string())
    })
    .await
    .map_err(|e| failed("open_logs", e.to_string()))?
    .map_err(|e: anyhow::Error| failed("open_logs", format!("{e:#}")))
}

/// What the window reports when something unexpected happens in it (an exception, a rejected
/// promise, a command that does not answer): it goes to the log, with secrets masked.
#[tauri::command]
fn log_ui_error(source: String, message: String, stack: Option<String>) {
    let cap = |text: String| text.chars().take(16 * 1024).collect::<String>();
    let line = applog::window_failure(&source, &cap(message), stack.map(cap).as_deref());
    applog::error(&line);
}

fn open_path(path: &std::path::Path) -> anyhow::Result<()> {
    let opener = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    // Explorer exits with 1 even when it opened the file, so only the start is checked.
    let mut child = std::process::Command::new(opener).arg(path).spawn()?;
    // Reaped in the background, so it does not stay a zombie until the app closes.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

fn main() {
    applog::info(&format!(
        "agsync-desktop {} iniciado",
        env!("CARGO_PKG_VERSION")
    ));
    // A panic in a command is a failure the user may never see: the log keeps it.
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        applog::error(&format!("panic: {info}"));
        default_hook(info);
    }));
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            status,
            apply,
            open_logs,
            log_ui_error
        ])
        .run(tauri::generate_context!())
        .expect("run the agsync desktop app");
}
