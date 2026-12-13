//! The tray icon of the app, in the Windows notification area and the Linux tray. It shows
//! [`crate::tray::TrayView`]: reads local files again every few seconds and redraws when they
//! or the version found by the app's updater changed. It never notifies (the `agsync check`
//! does), never uses the network itself and never applies: its items open a screen of the
//! window, and only "Sair" closes the app, asking first while an apply writes.

use std::sync::Mutex;
use std::time::Duration;

use agsync_core::paths::Dirs;
use tauri::image::Image;
use tauri::menu::{IsMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

use crate::applog;
use crate::quit::{APPLYING, Quit};
use crate::tray::{self, Action, Icon, TrayView};

const TRAY_ID: &str = "agsync";
const EVERY: Duration = Duration::from_secs(15);

/// What the tray shows now, to redraw only when it changes.
static SHOWN: Mutex<Option<TrayView>> = Mutex::new(None);

/// Puts the icon in the tray and starts reading the files again in the background.
pub fn install(app: &AppHandle) -> anyhow::Result<()> {
    let view = read()?;
    TrayIconBuilder::with_id(TRAY_ID)
        .icon(image(view.icon)?)
        .tooltip(tooltip(&view))
        .menu(&menu(app, &view)?)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| on_item(app, event.id().as_ref()))
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                open(tray.app_handle(), "painel");
            }
        })
        .build(app)?;
    *shown() = Some(view);
    let app = app.clone();
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(EVERY);
            refresh(&app);
        }
    });
    Ok(())
}

/// Reads the files again and redraws the tray when what it shows changed. The background
/// thread, the updater's watch and `update_cli` call it; the lock is held from the read to the redraw, so an
/// older read never draws over a newer one.
pub fn refresh(app: &AppHandle) {
    let mut last = shown();
    let view = match read() {
        Ok(view) => view,
        Err(e) => {
            applog::error(&format!("bandeja: {e:#}"));
            return;
        }
    };
    if last.as_ref() == Some(&view) {
        return;
    }
    if let Err(e) = redraw(app, &view) {
        applog::error(&format!("bandeja: {e:#}"));
        return;
    }
    *last = Some(view);
}

/// The view the tray draws, for the Bandeja screen.
pub fn read() -> anyhow::Result<TrayView> {
    Ok(tray::load(
        &Dirs::from_env()?,
        &crate::cli_info(),
        crate::app_update::found(),
    ))
}

fn shown() -> std::sync::MutexGuard<'static, Option<TrayView>> {
    SHOWN
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn redraw(app: &AppHandle, view: &TrayView) -> anyhow::Result<()> {
    let Some(icon) = app.tray_by_id(TRAY_ID) else {
        anyhow::bail!("ícone da bandeja não encontrado");
    };
    icon.set_icon(Some(image(view.icon)?))?;
    icon.set_tooltip(Some(tooltip(view)))?;
    icon.set_menu(Some(menu(app, view)?))?;
    Ok(())
}

fn tooltip(view: &TrayView) -> String {
    format!("agsync: {}", view.title)
}

fn image(icon: Icon) -> tauri::Result<Image<'static>> {
    let bytes: &[u8] = match icon {
        Icon::UpToDate => include_bytes!("../icons/tray-em-dia.png"),
        Icon::Pending => include_bytes!("../icons/tray-pendencia.png"),
        Icon::Update => include_bytes!("../icons/tray-versao-nova.png"),
        Icon::Problem => include_bytes!("../icons/tray-problema.png"),
    };
    Image::from_bytes(bytes)
}

/// The header (state and `repo · ref`, not clickable), then the items, "Sair" last.
fn menu(app: &AppHandle, view: &TrayView) -> tauri::Result<Menu<Wry>> {
    let mut entries: Vec<Box<dyn IsMenuItem<Wry>>> = Vec::new();
    entries.push(Box::new(MenuItem::with_id(
        app,
        "title",
        &view.title,
        false,
        None::<&str>,
    )?));
    if let Some(repo) = &view.repo {
        entries.push(Box::new(MenuItem::with_id(
            app,
            "repo",
            repo,
            false,
            None::<&str>,
        )?));
    }
    entries.push(Box::new(PredefinedMenuItem::separator(app)?));
    for item in &view.items {
        if matches!(item.id, Action::Update | Action::Quit) {
            entries.push(Box::new(PredefinedMenuItem::separator(app)?));
        }
        entries.push(Box::new(MenuItem::with_id(
            app,
            item.id.id(),
            &item.label,
            true,
            None::<&str>,
        )?));
    }
    let refs: Vec<&dyn IsMenuItem<Wry>> = entries.iter().map(|e| e.as_ref()).collect();
    Menu::with_items(app, &refs)
}

fn on_item(app: &AppHandle, id: &str) {
    match Action::from_id(id) {
        Some(Action::Quit) => quit(app),
        Some(action) => {
            if let Some(screen) = action.screen() {
                open(app, screen);
            }
        }
        None => {}
    }
}

/// "Sair": the app exits, unless an apply is writing; then the window asks first.
fn quit(app: &AppHandle) {
    if APPLYING.on_quit() == Quit::Now {
        applog::info("bandeja: Sair");
        app.exit(0);
    } else {
        ask_quit(app);
    }
}

/// Shows the window asking whether to quit during an apply (`sair.js`), waiting being the default.
/// Without a window to ask in, "Sair" still works: the app exits when the apply ends.
pub fn ask_quit(app: &AppHandle) {
    applog::info("Sair: aplicação em andamento, perguntando");
    let asked = show(
        app,
        "window.dispatchEvent(new CustomEvent('agsync:sair'))",
        "perguntar ao sair",
    );
    if asked {
        return;
    }
    if APPLYING.confirm_quit() == Quit::Now {
        app.exit(0);
    } else {
        applog::info("Sair: sem janela para perguntar, o app fecha quando a aplicação terminar");
    }
}

/// Shows the window on `screen` (a location hash without `#`). The page stays loaded while the
/// window is hidden, so it only changes its hash; the same hash is read again, as a fresh visit.
pub fn open(app: &AppHandle, screen: &str) {
    let hash = format!("#{screen}");
    let script = format!(
        "if (location.hash === {hash:?}) {{ window.dispatchEvent(new HashChangeEvent('hashchange')); }} else {{ location.hash = {hash:?}; }}"
    );
    show(app, &script, &format!("abrir {screen}"));
}

/// Runs `script` in the page and brings the window up; `what` names it in the log. False when
/// the script could not run.
fn show(app: &AppHandle, script: &str, what: &str) -> bool {
    let Some(window) = app.get_webview_window("main") else {
        applog::error("bandeja: janela principal não encontrada");
        return false;
    };
    if let Err(e) = window.eval(script) {
        applog::error(&format!("bandeja: {what}: {e}"));
        return false;
    }
    let shown = window
        .unminimize()
        .and_then(|()| window.show())
        .and_then(|()| window.set_focus());
    if let Err(e) = shown {
        applog::error(&format!("bandeja: {what}: {e}"));
    }
    true
}
