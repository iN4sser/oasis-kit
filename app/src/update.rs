//! Updates from GitHub Releases. Every download is checked against the
//! public key in tauri.conf.json before it is installed.
use oasis_catalog::wire::{Release, Update};
use oasis_engine::Result;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_updater::UpdaterExt;

#[derive(Default)]
pub struct Pending(Mutex<Option<tauri_plugin_updater::Update>>);

/// A .deb belongs to the package manager. Everything else replaces itself.
fn automatic() -> bool {
    !cfg!(target_os = "linux") || std::env::var_os("APPIMAGE").is_some()
}

#[tauri::command]
pub async fn check_update(app: AppHandle, pending: State<'_, Pending>) -> Result<Option<Release>> {
    #[cfg_attr(not(debug_assertions), allow(unused_mut))]
    let mut builder = app.updater_builder().timeout(std::time::Duration::from_secs(20));
    // Debug builds can use a local server to rehearse an update.
    #[cfg(debug_assertions)]
    if let Ok(url) = std::env::var("OASIS_KIT_UPDATE_URL") {
        builder = builder.endpoints(vec![url.parse().map_err(|_| "update")?]).map_err(|_| "update")?;
    }
    let found = builder.build().map_err(|_| "update")?.check().await.map_err(|e| {
        eprintln!("update: {e}");
        use tauri_plugin_updater::Error::{ReleaseNotFound, Reqwest};
        match e {
            // GitHub answered, but no version is public.
            ReleaseNotFound => "unpublished",
            Reqwest(e) if e.is_connect() || e.is_timeout() => "network",
            _ => "update",
        }
    })?;
    let release = found.as_ref().map(|u| Release {
        version: u.version.clone(),
        notes: u.body.clone().unwrap_or_default(),
        automatic: automatic(),
    });
    *pending.0.lock().unwrap() = found;
    Ok(release)
}

#[tauri::command]
pub async fn install_update(app: AppHandle, pending: State<'_, Pending>) -> Result<()> {
    if !app.state::<crate::App>().tasks.lock().unwrap().is_empty() {
        return Err("busy".into());
    }
    let update = pending.0.lock().unwrap().clone().ok_or("update")?;
    let mut done = 0;
    let news = app.clone();
    update
        .download_and_install(
            move |n, total| {
                done += n;
                let progress = done as f32 / total.unwrap_or(0).max(1) as f32;
                let _ = news.emit("task", Update { id: "update".into(), progress: progress.min(1.), ..Default::default() });
            },
            || {},
        )
        .await
        .map_err(|e| {
            eprintln!("update: {e}");
            "checksum"
        })?;
    app.restart()
}
