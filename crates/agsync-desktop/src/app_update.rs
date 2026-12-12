//! "Atualizar" for the app itself: the new app from the release's `latest.json`, signed with the
//! key whose public half is in `tauri.conf.json`, with the CLI inside it. The same `latest.json`
//! tells the tray of a newer version, asked at start and every [`LOOK_EVERY`].

use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use agsync_core::update::Version;
use serde::Serialize;
use tauri::AppHandle;
use tauri_plugin_updater::{Error, Update, Updater, UpdaterExt};

use crate::applog;

/// How often the app asks `latest.json` for a newer version.
pub const LOOK_EVERY: Duration = Duration::from_secs(6 * 60 * 60);

/// The newer version the updater found last; `None` before the first answer or with none.
static FOUND: Mutex<Option<Version>> = Mutex::new(None);

/// The newer version the updater found last, for the tray.
pub fn found() -> Option<Version> {
    *FOUND.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Asks `latest.json` for a newer app now and every [`LOOK_EVERY`], in the background, and
/// redraws the tray with the answer. A failed ask is logged and keeps the last answer.
pub fn watch(app: AppHandle) {
    std::thread::spawn(move || {
        loop {
            look(&app);
            std::thread::sleep(LOOK_EVERY);
        }
    });
}

fn look(app: &AppHandle) {
    match ask(app) {
        Ok(version) => {
            if let Some(v) = version {
                applog::info(&format!("versão nova do app: {v} no latest.json"));
            }
            *FOUND.lock().unwrap_or_else(PoisonError::into_inner) = version;
        }
        Err(e) => applog::error(&format!("versão nova do app: consulta falhou: {e:#}")),
    }
    crate::systray::refresh(app);
}

fn ask(app: &AppHandle) -> anyhow::Result<Option<Version>> {
    let updater = app.updater()?;
    let checked = tauri::async_runtime::block_on(updater.check())?;
    Ok(checked.and_then(|update| Version::parse(&update.version)))
}

/// A step of the app's update, sent to the window as it happens.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum UpdateStep {
    /// Bytes of the new app downloaded so far, of `total` when the server says it.
    Downloading { downloaded: u64, total: Option<u64> },
    /// The new app is being installed: the app quits and reopens on it.
    Installing,
}

/// The new app, downloaded and checked against its signature, ready to install.
pub struct Downloaded {
    pub update: Update,
    pub version: String,
    pub bytes: Vec<u8>,
}

/// Reads `latest.json` and downloads the newer app it names, checked against its signature.
/// Every failure leaves this app as it is, and says so.
pub async fn download(
    updater: &Updater,
    on_step: impl Fn(UpdateStep),
) -> anyhow::Result<Downloaded> {
    let checked = updater.check().await.map_err(|e| {
        anyhow::anyhow!("não deu para ler o latest.json da release ({e}). Nada foi trocado")
    })?;
    let Some(update) = checked else {
        anyhow::bail!(
            "o latest.json da release não tem versão mais nova que esta. Nada foi trocado"
        );
    };
    let mut downloaded = 0u64;
    let on_chunk = |chunk: usize, total: Option<u64>| {
        downloaded += chunk as u64;
        on_step(UpdateStep::Downloading { downloaded, total });
    };
    let bytes = update.download(on_chunk, || {}).await.map_err(|e| {
        if signature_refused(&e) {
            anyhow::anyhow!(
                "o app baixado não confere com a assinatura da chave do app ({e}). Nada foi trocado"
            )
        } else {
            anyhow::anyhow!("o download do app novo falhou ({e}). Nada foi trocado")
        }
    })?;
    let version = update.version.clone();
    Ok(Downloaded {
        update,
        version,
        bytes,
    })
}

/// The updater refused the app for its signature: not this key's, unreadable, or signed for
/// another version than `latest.json` announces.
fn signature_refused(error: &Error) -> bool {
    matches!(
        error,
        Error::Minisign(_)
            | Error::Base64(_)
            | Error::SignatureUtf8(_)
            | Error::SignedVersionMismatch { .. }
            | Error::MissingSignedVersion
    )
}

#[cfg(test)]
mod tests;
