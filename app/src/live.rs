//! Tools that keep running: recordings, instant clips, clicks and the phone.
use crate::{App, blocking};
use oasis_catalog::{Lang, wire::*};
use oasis_engine::{Result, phone::Hub, screen, voice};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex, atomic::Ordering::Relaxed},
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter, Manager, State, plugin::TauriPlugin};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

/// Saves an instant clip while a game is in front.
const CLIP_KEYS: &str = "CommandOrControl+Alt+F10";

#[derive(Default)]
pub struct Active {
    voice: Mutex<Option<(voice::Recorder, Instant)>>,
    screen: Mutex<Option<screen::Recording>>,
    replay: Mutex<Option<screen::Replay>>,
    clicker: Mutex<Option<screen::Clicker>>,
    phone: Mutex<Option<Hub>>,
}
impl Active {
    /// Before the app leaves. A recording that is still going is saved first.
    pub fn close(&self, output: &Path) {
        if let Some((v, _)) = self.voice.lock().unwrap().take() {
            let _ = v.finish(output);
        }
        if let Some(s) = self.screen.lock().unwrap().take() {
            let _ = s.finish(output);
        }
        self.replay.lock().unwrap().take();
        self.clicker.lock().unwrap().take();
        self.phone.lock().unwrap().take();
    }
}
type Live_<'a> = State<'a, Arc<Active>>;

pub fn shortcuts() -> TauriPlugin<tauri::Wry> {
    tauri_plugin_global_shortcut::Builder::new()
        .with_handler(|app, _, event| {
            if event.state == ShortcutState::Pressed {
                let app = app.clone();
                tauri::async_runtime::spawn(async move {
                    let saved = replay_save(app.clone()).await;
                    let _ = app.emit("clip", saved.unwrap_or_default());
                });
            }
        })
        .build()
}

#[tauri::command]
pub fn live(active: Live_) -> Live {
    let mut replay = active.replay.lock().unwrap();
    if replay.as_mut().is_some_and(|r| !r.alive()) {
        *replay = None;
    }
    let voice = active.voice.lock().unwrap();
    Live {
        voice: voice.as_ref().map(|v| v.1.elapsed().as_secs()),
        level: voice.as_ref().map(|v| v.0.level()).unwrap_or_default(),
        screen: active.screen.lock().unwrap().as_ref().map(|s| s.since.elapsed().as_secs()),
        replay: replay.as_ref().map(|r| r.seconds),
        clicks: active.clicker.lock().unwrap().as_ref().filter(|c| c.running.load(Relaxed)).map(|c| c.done.load(Relaxed)),
    }
}

#[tauri::command]
pub async fn voice_devices() -> Result<Vec<String>> {
    blocking(|| Ok(voice::devices())).await
}
#[tauri::command]
pub async fn voice_start(app: AppHandle, device: String) -> Result<()> {
    let (active, out) = (app.state::<Arc<Active>>().inner().clone(), app.state::<App>().output());
    blocking(move || {
        let mut v = active.voice.lock().unwrap();
        if v.is_some() {
            return Err("busy".into());
        }
        *v = Some((voice::Recorder::start(&device, &out)?, Instant::now()));
        Ok(())
    })
    .await
}
#[tauri::command]
pub async fn voice_stop(app: AppHandle) -> Result<String> {
    let v = app.state::<Arc<Active>>().voice.lock().unwrap().take().ok_or("empty")?;
    let out = app.state::<App>().output();
    blocking(move || v.0.finish(&out).map(text)).await
}
fn text(p: PathBuf) -> String {
    p.to_string_lossy().into_owned()
}

#[tauri::command]
pub async fn displays() -> Result<Vec<Display>> {
    blocking(|| Ok(screen::displays())).await
}
#[tauri::command]
pub async fn screenshot(app: AppHandle, display: usize, delay: u64) -> Result<String> {
    let window = app.get_webview_window("main");
    let out = app.state::<App>().output();
    if let Some(w) = &window {
        let _ = w.hide();
    }
    let result = blocking(move || {
        // Windows fade out, so wait a moment even without a delay.
        std::thread::sleep(Duration::from_millis(400 + delay.min(30) * 1000));
        screen::screenshot(display, &out).map(text)
    })
    .await;
    if let Some(w) = &window {
        let _ = w.show();
        let _ = w.set_focus();
    }
    result
}
#[tauri::command]
pub async fn screen_start(app: AppHandle, display: usize, fps: u32) -> Result<()> {
    let (active, out) = (app.state::<Arc<Active>>().inner().clone(), app.state::<App>().output());
    blocking(move || {
        let mut s = active.screen.lock().unwrap();
        if s.is_some() {
            return Err("busy".into());
        }
        *s = Some(screen::Recording::start(display, fps, &out)?);
        Ok(())
    })
    .await
}
#[tauri::command]
pub async fn screen_stop(app: AppHandle) -> Result<String> {
    let s = app.state::<Arc<Active>>().screen.lock().unwrap().take().ok_or("empty")?;
    let out = app.state::<App>().output();
    blocking(move || s.finish(&out).map(text)).await
}
#[tauri::command]
pub async fn replay_start(app: AppHandle, display: usize, fps: u32, seconds: u64) -> Result<()> {
    let active = app.state::<Arc<Active>>().inner().clone();
    blocking(move || {
        let mut r = active.replay.lock().unwrap();
        if r.is_some() {
            return Err("busy".into());
        }
        *r = Some(screen::Replay::start(display, fps, seconds)?);
        Ok(())
    })
    .await?;
    // Another program may own the keys. The button in the window still works.
    let _ = app.global_shortcut().register(CLIP_KEYS);
    Ok(())
}
#[tauri::command]
pub async fn replay_save(app: AppHandle) -> Result<String> {
    let (active, out) = (app.state::<Arc<Active>>().inner().clone(), app.state::<App>().output());
    blocking(move || active.replay.lock().unwrap().as_ref().ok_or("empty")?.save(&out).map(text)).await
}
#[tauri::command]
pub async fn replay_stop(app: AppHandle) {
    let _ = app.global_shortcut().unregister(CLIP_KEYS);
    app.state::<Arc<Active>>().replay.lock().unwrap().take();
}
#[tauri::command]
pub fn clicker_start(active: Live_, clicks: Clicks) -> Result<()> {
    let mut c = active.clicker.lock().unwrap();
    if c.as_ref().is_some_and(|c| c.running.load(Relaxed)) {
        return Err("busy".into());
    }
    *c = Some(screen::Clicker::start(clicks)?);
    Ok(())
}
#[tauri::command]
pub fn clicker_stop(active: Live_) {
    active.clicker.lock().unwrap().take();
}

/// Starts the page for one feature. The answer holds its QR code.
#[tauri::command]
pub async fn phone_start(app: AppHandle, feature: Feature, display: usize) -> Result<(Status, String)> {
    let active = app.state::<Arc<Active>>().inner().clone();
    let (out, arabic) = {
        let s = app.state::<App>();
        let lang = s.settings.lock().unwrap().lang;
        (s.output(), lang == Some(Lang::Ar))
    };
    blocking(move || {
        let mut p = active.phone.lock().unwrap();
        // The old page closes first, so the port is free again.
        p.take();
        let hub = Hub::start(feature, out, arabic, display)?;
        let status = hub.status();
        let code = oasis_engine::picture::qr_link(&status.link)?;
        *p = Some(hub);
        Ok((status, code))
    })
    .await
}
#[tauri::command]
pub fn phone_stop(active: Live_) {
    active.phone.lock().unwrap().take();
}
#[tauri::command]
pub fn phone_status(active: Live_) -> Option<Status> {
    active.phone.lock().unwrap().as_ref().map(Hub::status)
}
#[tauri::command]
pub fn phone_offer(active: Live_, paths: Vec<String>) {
    if let Some(h) = active.phone.lock().unwrap().as_ref() {
        h.offer(paths.into_iter().map(PathBuf::from).collect());
    }
}
#[tauri::command]
pub fn phone_say(active: Live_, text: String) {
    if let Some(h) = active.phone.lock().unwrap().as_ref() {
        h.say(text);
    }
}
