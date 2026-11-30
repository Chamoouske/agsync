#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod applog;

use std::sync::Mutex;

use agsync_core::apply::{self, Applied, Event, ReviewedBuild};
use agsync_core::check::{self, Outcome};
use agsync_core::init::{self, Options, Probe};
use agsync_core::lock::Lock;
use agsync_core::machine::Machine;
use agsync_core::panel::{self, PanelView};
use agsync_core::paths::Dirs;
use agsync_core::prompt::Yes;
use agsync_core::report::{self, Report, StatusView};
use tauri::ipc::Channel;

/// Logs a command that failed and hands the message to the window: the window shows the real
/// output, with the secrets it may quote redacted by the core, as the log has them.
fn failed(command: &str, message: String) -> String {
    let message = agsync_core::secret::redact(&message);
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

/// The last error of `panel` that went to the log. The panel is read again on every focus and
/// every minute, so an error that stays (a broken `machine.toml`) is logged when it appears and
/// when it changes, not once a minute.
static PANEL_ERROR: Mutex<Option<String>> = Mutex::new(None);

/// What the status panel shows, read from local files only: no network, no agent CLI. See
/// `agsync_core::panel`.
#[tauri::command]
async fn panel() -> Result<PanelView, String> {
    let read = tauri::async_runtime::spawn_blocking(|| panel::load(&Dirs::from_env()?))
        .await
        .map_err(|e| failed("panel", e.to_string()))?;
    let mut last = PANEL_ERROR
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    match read {
        Ok(view) => {
            *last = None;
            Ok(view)
        }
        Err(e) => {
            let message = agsync_core::secret::redact(&format!("{e:#}"));
            if last.as_deref() != Some(message.as_str()) {
                applog::error(&format!("panel: {message}"));
                *last = Some(message.clone());
            }
            Err(message)
        }
    }
}

/// The ref the user typed: nothing (or only blanks) means the default one.
fn wanted_ref(git_ref: Option<String>) -> Option<String> {
    git_ref
        .map(|r| r.trim().to_string())
        .filter(|r| !r.is_empty())
}

/// First use, step 2: does the repo answer, and what is its `agsync.yaml`? Uses the network and
/// writes nothing of the machine's configuration (see `agsync_core::init::probe`).
#[tauri::command]
async fn init_test(
    url: String,
    git_ref: Option<String>,
    profiles: Vec<String>,
) -> Result<Probe, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let url = url.trim().to_string();
        if url.is_empty() {
            anyhow::bail!("informe a URL do repo");
        }
        let machine = Machine::new(url, wanted_ref(git_ref), profiles);
        Ok(init::probe(&Dirs::from_env()?, &machine))
    })
    .await
    .map_err(|e| failed("init_test", e.to_string()))?
    .map_err(|e: anyhow::Error| failed("init_test", format!("{e:#}")))
}

/// First use, step 1 done: writes `machine.toml` of a machine that has none.
#[tauri::command]
async fn init_save(
    url: String,
    git_ref: Option<String>,
    profiles: Vec<String>,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let options = Options {
            url: url.trim().to_string(),
            git_ref: wanted_ref(git_ref),
            profiles,
            yes: false,
            silent: false,
        };
        init::save_new(&Dirs::from_env()?, &options)?;
        applog::info("primeiro uso: machine.toml gravado");
        Ok(())
    })
    .await
    .map_err(|e| failed("init_save", e.to_string()))?
    .map_err(|e: anyhow::Error| failed("init_save", format!("{e:#}")))
}

/// `agsync check` now: reads the remote, records what it found and says whether it ran. It
/// uses the network; another agsync holding the lock is answered, not waited for.
#[tauri::command]
async fn check_now() -> Result<Outcome, String> {
    applog::info("check: iniciado pelo usuário");
    let outcome = tauri::async_runtime::spawn_blocking(check::check_outcome)
        .await
        .map_err(|e| failed("check_now", e.to_string()))?
        .map_err(|e| failed("check_now", format!("{e:#}")))?;
    match &outcome {
        Outcome::Busy => applog::info("check: outro agsync tem o lock, nada foi feito"),
        Outcome::Done(text) => applog::info(&format!("check: {text}")),
    }
    Ok(outcome)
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
    applog::record_applied(&applied);
    Ok(applied)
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
    applog::record_window_failure(&line);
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
            panel,
            init_test,
            init_save,
            check_now,
            apply,
            open_logs,
            log_ui_error
        ])
        .run(tauri::generate_context!())
        .expect("run the agsync desktop app");
}
