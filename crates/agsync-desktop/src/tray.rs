//! What the tray icon shows: `machine.toml` for the header, `pending.json` for the state and
//! the newer release the app's updater found, if any. No network and nothing applied here:
//! the periodic `agsync check` finds the news and notifies; the tray only changes its icon.

use agsync_core::machine::Machine;
use agsync_core::paths::Dirs;
use agsync_core::pending::{Found, Pending};
use agsync_core::update::Version;
use serde::Serialize;
use tauri::utils::config::BundleType;

/// The four icons of the tray.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Icon {
    UpToDate,
    Pending,
    Update,
    Problem,
}

/// What a menu item does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    Review,
    Setup,
    Health,
    Panel,
    Update,
    Quit,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Item {
    pub id: Action,
    pub label: String,
}

/// The icon, the menu header and the menu items.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TrayView {
    pub configured: bool,
    pub icon: Icon,
    pub title: String,
    /// `repo · ref` of this machine, with no user nor password in the URL.
    pub repo: Option<String>,
    pub items: Vec<Item>,
    /// Version of agsync now.
    pub current: String,
    /// Newer release found by the app's updater.
    pub newer: Option<String>,
    /// Scoop installed the CLI: the update is `scoop update agsync`, run by the user.
    pub scoop: bool,
    /// The app's installer shipped the CLI: the update is the app's new installer.
    pub installer: bool,
    /// The app updates itself, with the CLI inside: "Atualizar" downloads, installs and reopens it.
    pub app_update: bool,
}

impl Action {
    /// The screen of the window this item opens, as its location hash without `#`.
    pub fn screen(self) -> Option<&'static str> {
        match self {
            Action::Review => Some("revisao"),
            Action::Setup => Some("init"),
            Action::Health => Some("saude"),
            Action::Panel => Some("painel"),
            Action::Update => Some("bandeja/atualizar"),
            Action::Quit => None,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Action::Review => "review",
            Action::Setup => "setup",
            Action::Health => "health",
            Action::Panel => "panel",
            Action::Update => "update",
            Action::Quit => "quit",
        }
    }

    pub fn from_id(id: &str) -> Option<Action> {
        [
            Action::Review,
            Action::Setup,
            Action::Health,
            Action::Panel,
            Action::Update,
            Action::Quit,
        ]
        .into_iter()
        .find(|a| a.id() == id)
    }
}

/// The CLI next to the app: `agsync update` replaces it, so its version, not the app's, is the
/// one a newer release is judged against.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cli {
    pub version: Version,
    /// Scoop installed it: the update is `scoop update agsync`, run by the user.
    pub scoop: bool,
    /// The app's installer shipped it next to the app: the update is the app's new installer,
    /// which keeps the app and the CLI on the same version.
    pub installer: bool,
    /// The app updates itself from the release's `latest.json`, see [`updates_itself`].
    pub app_update: bool,
}

/// Whether the app can update itself, and the CLI with it, by the bundle that installed it (the
/// one the updater itself goes by): the Windows installers (NSIS and MSI) and the AppImage. The
/// deb is left out, as the release has no update for it: its update is the new package, by the
/// user. An app built by hand has no bundle.
pub fn updates_itself(bundle: Option<BundleType>) -> bool {
    matches!(
        bundle,
        Some(BundleType::Nsis | BundleType::Msi | BundleType::AppImage)
    )
}

/// Whether the app's updater installs the new release: only for an app [`updates_itself`]
/// that Scoop did not install. Scoop extracts the MSI, so its app still carries the MSI bundle,
/// but Scoop owns that folder: an installer run there would make a second install.
pub fn installs_updates(bundle: Option<BundleType>, by_scoop: bool) -> bool {
    !by_scoop && updates_itself(bundle)
}

/// The state of this machine for the tray. `found` is the release the app's updater last
/// found; it is news only while newer than the CLI next to the app.
pub fn load(dirs: &Dirs, cli: &Cli, found: Option<Version>) -> TrayView {
    let newer = found.filter(|v| *v > cli.version);
    let (icon, title, first, repo, configured) = situation(dirs);
    let shown_icon = match (icon, newer) {
        (Icon::UpToDate, Some(_)) => Icon::Update,
        _ => icon,
    };
    let shown_title = match (shown_icon, newer) {
        (Icon::Update, Some(v)) => format!("agsync {v} disponível (atual {})", cli.version),
        _ => title,
    };
    let mut items: Vec<Item> = first.into_iter().map(|a| item(a, newer)).collect();
    items.push(item(Action::Panel, newer));
    if newer.is_some() {
        items.push(item(Action::Update, newer));
    }
    items.push(item(Action::Quit, newer));
    TrayView {
        configured,
        icon: shown_icon,
        title: shown_title,
        repo,
        items,
        current: cli.version.to_string(),
        newer: newer.map(|v| v.to_string()),
        scoop: cli.scoop,
        installer: cli.installer,
        app_update: cli.app_update,
    }
}

type Situation = (Icon, String, Option<Action>, Option<String>, bool);

/// The icon, the header and the first item, from `machine.toml` and `pending.json`.
fn situation(dirs: &Dirs) -> Situation {
    if !dirs.machine_file().is_file() {
        let title = "Máquina não configurada".to_string();
        return (Icon::Pending, title, Some(Action::Setup), None, false);
    }
    let Ok(machine) = Machine::load(&dirs.machine_file()) else {
        let title = "Não consegui ler o machine.toml".to_string();
        return (Icon::Problem, title, Some(Action::Health), None, true);
    };
    let repo = format!(
        "{} · {}",
        agsync_core::secret::mask_userinfo(&machine.repo),
        machine.git_ref
    );
    let Some(pending) = Pending::load(&dirs.pending_file()) else {
        return (Icon::UpToDate, "Em dia".to_string(), None, Some(repo), true);
    };
    let short = pending.commit.get(..7).unwrap_or(&pending.commit);
    if let Found::Invalid { .. } = pending.found {
        let title = match short {
            "" => "agsync.yaml inválido".to_string(),
            _ => format!("agsync.yaml inválido no commit {short}"),
        };
        return (Icon::Problem, title, Some(Action::Health), Some(repo), true);
    }
    let title = match short {
        "" => pending_text(&pending),
        _ => format!("{} ({short})", pending_text(&pending)),
    };
    (Icon::Pending, title, Some(Action::Review), Some(repo), true)
}

fn pending_text(pending: &Pending) -> String {
    match (pending.count(), pending.manual()) {
        (1, _) => "1 mudança pendente".to_string(),
        (0, 0) => "Pendências para revisar".to_string(),
        (0, 1) => "1 instalação manual com o mesmo nome".to_string(),
        (0, n) => format!("{n} instalações manuais com o mesmo nome"),
        (n, _) => format!("{n} mudanças pendentes"),
    }
}

fn item(id: Action, newer: Option<Version>) -> Item {
    let label = match id {
        Action::Review => "Revisar pendências…".to_string(),
        Action::Setup => "Configurar esta máquina…".to_string(),
        Action::Health => "Abrir saúde…".to_string(),
        Action::Panel => "Abrir painel".to_string(),
        Action::Update => match newer {
            Some(v) => format!("Atualizar agsync para {v}…"),
            None => "Atualizar agsync…".to_string(),
        },
        Action::Quit => "Sair".to_string(),
    };
    Item { id, label }
}

#[cfg(test)]
mod tests;
