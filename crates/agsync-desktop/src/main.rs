#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use agsync_core::apply::{self, Applied, Event, ReviewedBuild};
use agsync_core::lock::Lock;
use agsync_core::paths::Dirs;
use agsync_core::prompt::Yes;
use agsync_core::report::{self, Report, StatusView};
use tauri::ipc::Channel;

/// `agsync status` as data for the window. `adopt` plans as `--adopt` does: every manual
/// install of the same name is shown as adopted instead of left alone.
#[tauri::command]
async fn status(adopt: Option<bool>) -> Result<StatusView, String> {
    tauri::async_runtime::spawn_blocking(move || report::status_view_with(adopt.unwrap_or(false)))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| format!("{e:#}"))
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
    tauri::async_runtime::spawn_blocking(move || {
        apply_reviewed(adopt, &reviewed, &reviewed_builds, third_party, &on_event)
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| format!("{e:#}"))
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

/// Folder the "Abrir log" button opens.
///
/// TODO(PER-74): provisional. PER-74 defines the app log file this button must open; until
/// then it opens the folder where agsync keeps the build logs, which is where the output of
/// a failed build is written.
fn log_location() -> anyhow::Result<std::path::PathBuf> {
    let logs = Dirs::from_env()?.logs();
    std::fs::create_dir_all(&logs)?;
    Ok(logs)
}

/// Opens the log location in the file manager. The path is never taken from the window.
#[tauri::command]
async fn open_logs() -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(|| open_folder(&log_location()?))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e: anyhow::Error| format!("{e:#}"))
}

fn open_folder(path: &std::path::Path) -> anyhow::Result<()> {
    let opener = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    // Explorer exits with 1 even when it opened the folder, so only the start is checked.
    let mut child = std::process::Command::new(opener).arg(path).spawn()?;
    // Reaped in the background, so it does not stay a zombie until the app closes.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![status, apply, open_logs])
        .run(tauri::generate_context!())
        .expect("run the agsync desktop app");
}
