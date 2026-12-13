#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app_update;
mod applog;
mod login;
mod quit;
mod startup;
mod systray;
mod tray;

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use agsync_core::apply::{self, Applied, Event, ReviewedBuild};
use agsync_core::check::{self, Outcome};
use agsync_core::doctor::{self, Health, Reinstalled};
use agsync_core::history::{self, HistoryView};
use agsync_core::init::{self, Options, Probe};
use agsync_core::lock::Lock;
use agsync_core::machine::Machine;
use agsync_core::panel::{self, PanelView};
use agsync_core::paths::Dirs;
use agsync_core::prompt::Yes;
use agsync_core::report::{self, Report, StatusView};
use agsync_core::rollback;
use agsync_core::secret::{self, view::Table};
use agsync_core::update::Version;
use tauri::ipc::Channel;
use tauri::{AppHandle, Manager, WindowEvent};
use tauri_plugin_updater::UpdaterExt;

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

/// What the history screen shows, read from local files only: the commit applied, the one
/// before it, the backups and the recent lines of `check.log`. See `agsync_core::history`.
#[tauri::command]
async fn history() -> Result<HistoryView, String> {
    tauri::async_runtime::spawn_blocking(|| history::load(&Dirs::from_env()?))
        .await
        .map_err(|e| failed("history", e.to_string()))?
        .map_err(|e| failed("history", format!("{e:#}")))
}

/// Shows one backup in the system's file manager, selected when it can. The window sends only
/// the name of the backup; the folder is the app's own.
#[tauri::command]
async fn show_backup(name: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let path = history::backup_path(&Dirs::from_env()?, &name)?;
        reveal(&path)?;
        Ok(path.display().to_string())
    })
    .await
    .map_err(|e| failed("show_backup", e.to_string()))?
    .map_err(|e: anyhow::Error| failed("show_backup", format!("{e:#}")))
}

/// Opens the backups folder in the system's file manager and returns its path, to show.
#[tauri::command]
async fn open_backups() -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let dir = Dirs::from_env()?.backups();
        if !dir.is_dir() {
            anyhow::bail!(
                "a pasta de backups ainda não existe ({}): nenhum apply mudou um agente aqui",
                dir.display()
            );
        }
        open_path(&dir)?;
        Ok(dir.display().to_string())
    })
    .await
    .map_err(|e| failed("open_backups", e.to_string()))?
    .map_err(|e: anyhow::Error| failed("open_backups", format!("{e:#}")))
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

/// The CLI that sits next to the app (D-004: two executables in one folder). The schedule and
/// the shell hook must run this one: the app has no `check` nor `hook` to be called by them.
/// Inside an AppImage the CLI next to the app lives in a mount that is gone once the app quits,
/// so it is never handed out there: the schedule and the hook would point at a dead path.
fn cli_next_to(app: &std::path::Path, in_appimage: bool) -> anyhow::Result<std::path::PathBuf> {
    if in_appimage {
        anyhow::bail!(
            "o AppImage leva a CLI agsync só para dentro dele; instale o deb ou o binário avulso e rode agsync init no terminal"
        );
    }
    let name = if cfg!(windows) {
        "agsync.exe"
    } else {
        "agsync"
    };
    let cli = app.with_file_name(name);
    if cli.is_file() {
        return Ok(cli);
    }
    anyhow::bail!(
        "a CLI agsync não está ao lado do app ({}); rode agsync init no terminal",
        cli.display()
    )
}

fn cli() -> anyhow::Result<std::path::PathBuf> {
    let in_appimage = std::env::var_os("APPIMAGE").is_some();
    cli_next_to(&agsync_core::paths::current_exe()?, in_appimage)
}

/// The CLI next to the app as the tray sees it, asked once and again after an update: its
/// version (the app's own without the CLI), whether Scoop installed it (the app, without it) and
/// whether the app's installer shipped it.
static CLI: Mutex<Option<tray::Cli>> = Mutex::new(None);

fn cli_info() -> tray::Cli {
    let mut known = CLI
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    *known.get_or_insert_with(ask_cli)
}

/// Asks the CLI again on the next [`cli_info`]: `agsync update` just replaced it.
fn forget_cli() {
    *CLI.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
}

fn ask_cli() -> tray::Cli {
    let by_scoop = |exe: &std::path::Path| agsync_core::self_update::installed_by_scoop(exe);
    let app_by_scoop = agsync_core::paths::current_exe().is_ok_and(|exe| by_scoop(&exe));
    let exe = cli().or_else(|_| agsync_core::paths::current_exe());
    let scoop = app_by_scoop || exe.as_ref().is_ok_and(|exe| by_scoop(exe));
    let installer = cli().is_ok_and(|exe| agsync_core::self_update::installed_with_app(&exe));
    let version = cli().ok().and_then(|exe| cli_version(&exe));
    tray::Cli {
        version: version.unwrap_or_else(Version::current),
        scoop,
        installer,
        app_update: tray::installs_updates(tauri::utils::platform::bundle_type(), app_by_scoop),
    }
}

fn cli_version(exe: &std::path::Path) -> Option<Version> {
    let mut command = agsync_core::process::command(exe);
    command.arg("--version").stdin(std::process::Stdio::null());
    let out = command.output().ok()?;
    version_printed(&String::from_utf8_lossy(&out.stdout))
}

/// The version in `agsync --version`, which prints `agsync X.Y.Z`.
fn version_printed(output: &str) -> Option<Version> {
    Version::parse(output.trim().strip_prefix("agsync ")?)
}

/// First use, step 3: registers the periodic check of the CLI. A failure is data (a warning
/// that lets the assistant go on), not an error.
#[tauri::command]
async fn init_schedule() -> Result<init::Scheduling, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let scheduling = match cli() {
            Ok(exe) => init::schedule_exe(&exe),
            Err(e) => init::Scheduling::Failed {
                reason: format!("{e:#}"),
            },
        };
        match &scheduling {
            init::Scheduling::Scheduled(_) => applog::info("primeiro uso: check agendado"),
            init::Scheduling::Failed { reason } => applog::info(&format!(
                "primeiro uso: agendamento falhou (aviso): {reason}"
            )),
        }
        scheduling
    })
    .await
    .map_err(|e| failed("init_schedule", e.to_string()))
}

/// First use, step 4: the shells with a profile to change, to show before asking.
#[tauri::command]
async fn init_shells() -> Result<Vec<agsync_core::shell::Candidate>, String> {
    tauri::async_runtime::spawn_blocking(agsync_core::shell::candidates)
        .await
        .map_err(|e| failed("init_shells", e.to_string()))?
        .map_err(|e| failed("init_shells", format!("{e:#}")))
}

/// First use, step 4: installs the hook in the shells the user marked, with a backup of each
/// profile. One answer per shell; a shell that failed does not stop the others.
#[tauri::command]
async fn init_hook(shells: Vec<String>) -> Result<Vec<agsync_core::shell::Hooked>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let done = agsync_core::shell::install_in(&cli()?, &shells)?;
        applog::info(&format!(
            "primeiro uso: hook de shell em {} perfil(is)",
            done.len()
        ));
        Ok(done)
    })
    .await
    .map_err(|e| failed("init_hook", e.to_string()))?
    .map_err(|e: anyhow::Error| failed("init_hook", format!("{e:#}")))
}

/// `agsync doctor` as data for the Saúde screen. The schedule is judged against the CLI next to
/// the app, the one it registers. It reads the remote, so it uses the network.
#[tauri::command]
async fn health() -> Result<Health, String> {
    tauri::async_runtime::spawn_blocking(|| {
        // Without the CLI next to the app the doctor still runs, but leaves the schedule
        // unchecked: the task is the CLI's, and the app is not what it should run.
        let exe = cli().ok();
        Ok(doctor::health_for(exe.as_deref()))
    })
    .await
    .map_err(|e| failed("health", e.to_string()))?
    .map_err(|e: anyhow::Error| failed("health", format!("{e:#}")))
}

/// "Reinstalar agendamento": registers the check of the CLI next to the app again and runs the
/// doctor, so the screen shows what is left.
#[tauri::command]
async fn reinstall_schedule() -> Result<Reinstalled, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let done = doctor::reinstall_schedule(&cli()?);
        match &done.scheduling {
            init::Scheduling::Failed { reason } => {
                applog::error(&format!("saúde: agendamento não reinstalado: {reason}"))
            }
            init::Scheduling::Scheduled(_) => applog::info("saúde: agendamento reinstalado"),
        }
        Ok(done)
    })
    .await
    .map_err(|e| failed("reinstall_schedule", e.to_string()))?
    .map_err(|e: anyhow::Error| failed("reinstall_schedule", format!("{e:#}")))
}

/// The secrets of this machine: names, where each comes from and who uses it. Local files and
/// environment only, and never a value.
#[tauri::command]
async fn secrets() -> Result<Table, String> {
    tauri::async_runtime::spawn_blocking(|| secret::view::table(&Dirs::from_env()?))
        .await
        .map_err(|e| failed("secrets", e.to_string()))?
        .map_err(|e| failed("secrets", format!("{e:#}")))
}

/// `agsync secret set`: writes the value to `secrets.env`, replacing the one it had (the window
/// asked the user first). The value comes in here and goes nowhere else: the answer has none, the
/// log gets only the name, and an error is masked with the value before it leaves.
#[tauri::command]
async fn secret_set(name: String, value: String) -> Result<(), String> {
    let shown = name.clone();
    let written = tauri::async_runtime::spawn_blocking(move || {
        let done = secret::view::set(&Dirs::from_env()?, &name, &value);
        Ok::<_, anyhow::Error>(done.map_err(|e| secret::redact_with(&format!("{e:#}"), &[value])))
    })
    .await
    .map_err(|e| failed("secret_set", e.to_string()))?
    .map_err(|e| failed("secret_set", format!("{e:#}")))?;
    match written {
        Ok(()) => {
            applog::info(&format!("segredos: {shown} gravado"));
            Ok(())
        }
        Err(message) => Err(failed("secret_set", message)),
    }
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
    app: AppHandle,
) -> Result<Applied, String> {
    applog::info(&format!("apply: iniciado (adopt={adopt})"));
    let running = quit::APPLYING.start();
    let applied = tauri::async_runtime::spawn_blocking(move || {
        apply_reviewed(adopt, &reviewed, &reviewed_builds, third_party, &on_event)
    })
    .await
    .map_err(|e| failed("apply", e.to_string()))
    .and_then(|done| done.map_err(|e| failed("apply", format!("{e:#}"))));
    if let Ok(applied) = &applied {
        applog::record_applied(applied);
    }
    exit_if_quit_due(&app, running);
    applied
}

/// Ends an apply or rollback. A "Sair" the user confirmed during it is due now that its last
/// write is done: the app exits.
fn exit_if_quit_due(app: &AppHandle, running: quit::Running<'_>) {
    if running.finish() {
        applog::info("Sair: a aplicação terminou, o app fecha");
        app.exit(0);
    }
}

/// The user confirmed "Sair" in the window during an apply: the app exits when the apply ends,
/// or now when it already did.
#[tauri::command]
fn quit_confirmed(app: AppHandle) {
    match quit::APPLYING.confirm_quit() {
        quit::Quit::AfterApply => {
            applog::info("Sair: confirmado, o app fecha quando a aplicação terminar");
        }
        _ => {
            applog::info("Sair: confirmado");
            app.exit(0);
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

/// The plan of `agsync rollback`: the commit applied before the current one, planned like any
/// apply. `applied` is the commit applied now and `remote` the one it goes back to. Writes
/// nothing; the snapshot of the previous commit is fetched when it is not cached.
#[tauri::command]
async fn rollback_plan() -> Result<StatusView, String> {
    tauri::async_runtime::spawn_blocking(rollback::plan_view)
        .await
        .map_err(|e| failed("rollback_plan", e.to_string()))?
        .map_err(|e| failed("rollback_plan", format!("{e:#}")))
}

/// `agsync rollback` for the plan the user reviewed: from the commit `from` back to `to`, with
/// the builds `reviewed_builds` it showed. A refusal, with nothing written, is an answer and
/// not an error, so the window can say nothing changed. See `rollback::run_reviewed`.
#[tauri::command]
async fn rollback(
    from: String,
    to: String,
    reviewed_builds: Vec<ReviewedBuild>,
    third_party: bool,
    on_event: Channel<Event>,
    app: AppHandle,
) -> Result<rollback::Reviewed, String> {
    applog::info("rollback: iniciado");
    let running = quit::APPLYING.start();
    let done = tauri::async_runtime::spawn_blocking(move || {
        rollback::run_reviewed(&from, &to, &reviewed_builds, third_party, &mut |event| {
            let _ = on_event.send(event.clone());
        })
    })
    .await
    .map_err(|e| failed("rollback", e.to_string()))
    .and_then(|done| done.map_err(|e| failed("rollback", format!("{e:#}"))));
    match &done {
        Ok(rollback::Reviewed::Refused { reason }) => {
            applog::error(&format!("rollback: recusado, nada mudou: {reason}"));
        }
        Ok(rollback::Reviewed::Applied { applied }) => applog::record_applied(applied),
        Err(_) => {}
    }
    exit_if_quit_due(&app, running);
    done
}

/// What the tray icon and its menu show now: `machine.toml`, `pending.json` and the version the
/// app's updater found last, no network. See `tray::load`.
#[tauri::command]
async fn tray() -> Result<tray::TrayView, String> {
    tauri::async_runtime::spawn_blocking(systray::read)
        .await
        .map_err(|e| failed("tray", e.to_string()))?
        .map_err(|e| failed("tray", format!("{e:#}")))
}

/// "Atualizar agsync": `agsync update --yes` of the CLI next to the app, after the window asked
/// the user. Installed by Scoop or shipped by the app's installer it runs nothing, as
/// `agsync update` would only tell to run `scoop update agsync` or the new installer. Returns what the CLI printed; the tray asks the CLI's version again.
#[tauri::command]
async fn update_cli(app: AppHandle) -> Result<String, String> {
    if UPDATING.swap(true, Ordering::SeqCst) {
        return Err("uma atualização já está rodando; espere ela terminar".to_string());
    }
    applog::info("atualizar agsync: iniciado pelo usuário");
    let done = tauri::async_runtime::spawn_blocking(run_update).await;
    UPDATING.store(false, Ordering::SeqCst);
    forget_cli();
    let _ = tauri::async_runtime::spawn_blocking(move || systray::refresh(&app)).await;
    let output = done
        .map_err(|e| failed("update_cli", e.to_string()))?
        .map_err(|e| failed("update_cli", format!("{e:#}")))?;
    applog::info(&format!("atualizar agsync: {output}"));
    Ok(output)
}

/// An `agsync update` or the app's update runs: a second one would swap the same binaries at
/// the same time.
static UPDATING: AtomicBool = AtomicBool::new(false);

/// "Atualizar agsync" in an app that updates itself (Windows installers, AppImage): downloads
/// the new app named by the release's `latest.json`, checks its signature, installs it and
/// reopens the app, with the CLI inside on the same version. The steps go out on `on_event`.
/// Any failure before the install leaves the app as it is. On Windows the installer quits the
/// app and reopens it; elsewhere the app restarts itself once installed.
#[tauri::command]
async fn update_app(
    app: AppHandle,
    on_event: Channel<app_update::UpdateStep>,
) -> Result<String, String> {
    let info = tauri::async_runtime::spawn_blocking(cli_info)
        .await
        .map_err(|e| failed("update_app", e.to_string()))?;
    if !info.app_update {
        return Err(failed(
            "update_app",
            "este app não se atualiza sozinho; use o instalador ou o pacote novo da página de releases".to_string(),
        ));
    }
    if UPDATING.swap(true, Ordering::SeqCst) {
        return Err("uma atualização já está rodando; espere ela terminar".to_string());
    }
    applog::info("atualizar app: iniciado pelo usuário");
    let installed = install_app(&app, &on_event).await;
    UPDATING.store(false, Ordering::SeqCst);
    let version = installed.map_err(|e| failed("update_app", format!("{e:#}")))?;
    applog::info(&format!("atualizar app: {version} instalado, reabrindo"));
    app.restart()
}

async fn install_app(
    app: &AppHandle,
    on_event: &Channel<app_update::UpdateStep>,
) -> anyhow::Result<String> {
    let updater = app.updater()?;
    let new = app_update::download(&updater, |step| {
        let _ = on_event.send(step);
    })
    .await?;
    let _ = on_event.send(app_update::UpdateStep::Installing);
    new.update
        .install(&new.bytes)
        .map_err(|e| anyhow::anyhow!("a instalação do app {} falhou: {e}", new.version))?;
    Ok(new.version)
}

/// What the CLI printed goes out masked with the values of `secrets.env` too: the CLI resolved
/// them in its own process, which this one never saw.
fn run_update() -> anyhow::Result<String> {
    let exe = cli()?;
    if agsync_core::self_update::installed_by_scoop(&exe) {
        anyhow::bail!(
            "o agsync foi instalado pelo Scoop, que não atualiza um agsync em execução: rode `scoop update agsync` no terminal"
        );
    }
    if agsync_core::self_update::installed_with_app(&exe) {
        anyhow::bail!(
            "a CLI agsync veio com o app: atualize pelo app, que atualiza os dois juntos (no deb, pelo pacote novo da página de releases)"
        );
    }
    let mut command = agsync_core::process::command(&exe);
    command
        .args(["update", "--yes"])
        .stdin(std::process::Stdio::null());
    let out = command.output()?;
    let printed = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let known = secret::file_values(&Dirs::from_env()?.config);
    let text = secret::redact_with(printed.trim(), &known);
    if !out.status.success() {
        anyhow::bail!("agsync update saiu com {}: {text}", out.status);
    }
    Ok(text)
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

/// Opens the folder of `path` with `path` selected (Windows, macOS); elsewhere opens the folder.
fn reveal(path: &std::path::Path) -> anyhow::Result<()> {
    let mut child = reveal_command(path).spawn()?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

/// Explorer reads `/select,` only unquoted, with the path quoted after the comma, so the argument
/// goes as written: a Windows path cannot hold `"`.
#[cfg(windows)]
fn reveal_command(path: &std::path::Path) -> std::process::Command {
    use std::os::windows::process::CommandExt;
    let mut command = std::process::Command::new("explorer");
    command.raw_arg(format!("/select,\"{}\"", path.display()));
    command
}

#[cfg(target_os = "macos")]
fn reveal_command(path: &std::path::Path) -> std::process::Command {
    let mut command = std::process::Command::new("open");
    command.arg("-R").arg(path);
    command
}

#[cfg(not(any(windows, target_os = "macos")))]
fn reveal_command(path: &std::path::Path) -> std::process::Command {
    let mut command = std::process::Command::new("xdg-open");
    command.arg(path.parent().unwrap_or(path));
    command
}

/// "Iniciar com o sistema" is on: the login entry exists and Windows has not turned it off in
/// the Task Manager.
#[tauri::command]
fn autostart(app: AppHandle) -> Result<bool, String> {
    app_exe(&app)
        .and_then(|exe| login::is_on(&exe))
        .map_err(|e| failed("autostart", format!("{e:#}")))
}

/// Turns "Iniciar com o sistema" on or off and returns how it ended up. Off removes the login
/// entry, so nothing is left to start the app.
#[tauri::command]
fn autostart_set(app: AppHandle, enabled: bool) -> Result<bool, String> {
    let on = app_exe(&app)
        .and_then(|exe| login::set(&exe, enabled))
        .map_err(|e| failed("autostart_set", format!("{e:#}")))?;
    let state = if on { "ligado" } else { "desligado" };
    applog::info(&format!("iniciar com o sistema: {state}"));
    Ok(on)
}

/// What the login entry starts: the `.AppImage` itself when the app runs from one (its
/// `current_exe` is a temporary mount), else this executable, under Scoop's `current` folder
/// when Scoop installed it.
fn app_exe(app: &AppHandle) -> anyhow::Result<std::path::PathBuf> {
    #[cfg(target_os = "linux")]
    if let Some(image) = app.env().appimage {
        return Ok(image.into());
    }
    #[cfg(not(target_os = "linux"))]
    let _ = app;
    Ok(login::login_exe(&std::env::current_exe()?))
}

/// The window starts hidden (`tauri.conf.json`) and shows here, unless the login started the app
/// and the tray holds it.
fn show_at_start(app: &AppHandle) {
    let args: Vec<String> = std::env::args_os()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    let minimized = startup::minimized(&args);
    if !startup::show_window_at_start(minimized, IN_TRAY.load(Ordering::SeqCst)) {
        applog::info("iniciado pelo login: só na bandeja");
        return;
    }
    let Some(window) = app.get_webview_window("main") else {
        applog::error("janela principal não encontrada");
        return;
    };
    if let Err(e) = window.show() {
        applog::error(&format!("mostrar a janela: {e}"));
    }
}

/// The tray icon is up: closing the window hides it, and only "Sair" in the tray menu closes the
/// app. Without a tray (a Linux desktop with none), closing the window closes the app, asking
/// first during an apply as "Sair" does.
static IN_TRAY: AtomicBool = AtomicBool::new(false);

fn main() {
    agsync_core::say::set_sink(applog::core_line);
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
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            if startup::minimized(&args) {
                return;
            }
            systray::open(app, "painel");
        }))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let handle = app.handle().clone();
            let installed =
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| systray::install(&handle)));
            match installed {
                Ok(Ok(())) => IN_TRAY.store(true, Ordering::SeqCst),
                Ok(Err(e)) => applog::error(&format!(
                    "bandeja indisponível, fechar a janela fecha o app: {e:#}"
                )),
                Err(_) => applog::error(
                    "bandeja indisponível (sem libayatana-appindicator3?), fechar a janela fecha o app",
                ),
            }
            let in_tray = IN_TRAY.load(Ordering::SeqCst);
            if in_tray && tray::updates_itself(tauri::utils::platform::bundle_type()) {
                app_update::watch(handle.clone());
            }
            show_at_start(&handle);
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                if IN_TRAY.load(Ordering::SeqCst) {
                    api.prevent_close();
                    let _ = window.hide();
                } else if quit::APPLYING.on_quit() == quit::Quit::Ask {
                    api.prevent_close();
                    systray::ask_quit(window.app_handle());
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            status,
            panel,
            history,
            show_backup,
            open_backups,
            init_test,
            init_save,
            init_schedule,
            init_shells,
            init_hook,
            health,
            reinstall_schedule,
            secrets,
            secret_set,
            check_now,
            apply,
            quit_confirmed,
            rollback_plan,
            rollback,
            open_logs,
            log_ui_error,
            tray,
            update_cli,
            update_app,
            autostart,
            autostart_set
        ])
        .run(tauri::generate_context!())
        .expect("run the agsync desktop app");
}

#[cfg(test)]
mod tests {
    use super::{cli_next_to, version_printed};
    use agsync_core::update::Version;

    #[test]
    fn the_version_of_the_cli_is_read_from_its_version_line() {
        assert_eq!(
            version_printed(
                "agsync 0.20.1
"
            ),
            Some(Version(0, 20, 1))
        );
        assert_eq!(
            version_printed(
                "agsync
"
            ),
            None
        );
        assert_eq!(version_printed("error: unexpected argument"), None);
    }

    #[test]
    fn the_cli_is_the_executable_next_to_the_app() {
        let dir = std::env::temp_dir().join(format!("agsync-cli-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let app = dir.join("agsync-desktop");
        let missing = cli_next_to(&app, false).unwrap_err().to_string();
        assert!(missing.contains("não está ao lado do app"), "{missing}");

        let name = if cfg!(windows) {
            "agsync.exe"
        } else {
            "agsync"
        };
        std::fs::write(dir.join(name), "").unwrap();
        assert_eq!(cli_next_to(&app, false).unwrap(), dir.join(name));

        let appimage = cli_next_to(&app, true).unwrap_err().to_string();
        assert!(appimage.contains("AppImage"), "{appimage}");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
