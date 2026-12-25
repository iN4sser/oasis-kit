#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! The desktop app: connects the interface to the engine.
mod cli;
mod live;
mod update;

use oasis_catalog::{Component, Job, find, wire::*};
use oasis_engine::{Result, Task, components, files, online, pdf, picture, settings, speed, translate, tune};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, atomic::Ordering::Relaxed},
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

#[derive(Default)]
pub struct App {
    settings: Mutex<Settings>,
    tasks: Mutex<HashMap<String, Task>>,
    groups: Mutex<Vec<Group>>,
}
impl App {
    pub fn output(&self) -> PathBuf {
        PathBuf::from(&self.settings.lock().unwrap().output)
    }
}

/// Runs slow work away from the interface.
pub async fn blocking<T: Send + 'static>(f: impl FnOnce() -> Result<T> + Send + 'static) -> Result<T> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(|_| "unknown".to_owned())?
}

/// A task the interface can follow and cancel under this id.
fn begin(app: &AppHandle, id: &str) -> Result<Task> {
    let state = app.state::<App>();
    let mut tasks = state.tasks.lock().unwrap();
    if tasks.contains_key(id) {
        return Err("busy".into());
    }
    let (a, name) = (app.clone(), id.to_owned());
    let last = Mutex::new((Instant::now(), -1f32));
    let task = Task::new(move |p| {
        // FFmpeg and downloads report far more often than anyone can see.
        let mut l = last.lock().unwrap();
        if l.1 < 0. || p >= 1. || (l.0.elapsed() > Duration::from_millis(90) && (p - l.1).abs() > 0.002) {
            *l = (Instant::now(), p);
            let _ = a.emit("task", Update { id: name.clone(), progress: p, ..Default::default() });
        }
    });
    tasks.insert(id.to_owned(), task.clone());
    Ok(task)
}
fn end(app: &AppHandle, id: &str) {
    app.state::<App>().tasks.lock().unwrap().remove(id);
}
/// Runs a task to its end under an id.
async fn tracked<T: Send + 'static>(app: AppHandle, id: &str, f: impl FnOnce(&Task) -> Result<T> + Send + 'static) -> Result<T> {
    let task = begin(&app, id)?;
    let result = blocking(move || f(&task)).await;
    end(&app, id);
    result
}

#[tauri::command]
async fn start(app: AppHandle, state: State<'_, App>) -> Result<Start> {
    let settings = state.settings.lock().unwrap().clone();
    dress(&app, &settings.theme);
    let list = blocking(|| Ok(installed())).await?;
    Ok(Start {
        settings,
        version: app.package_info().version.to_string(),
        system: tune::system(),
        components: list,
    })
}
fn installed() -> Vec<Installed> {
    let one = |c: Component| Installed { component: c, ready: components::ready(c), version: components::version(c) };
    Component::ALL.into_iter().map(one).collect()
}
#[tauri::command]
fn save_settings(app: AppHandle, state: State<App>, settings: Settings) -> Result<()> {
    if !Path::new(&settings.output).is_absolute() {
        return Err("folder".into());
    }
    settings::save(&settings)?;
    dress(&app, &settings.theme);
    *state.settings.lock().unwrap() = settings;
    Ok(())
}
/// Gives the system's title bar the same look as the page.
fn dress(app: &AppHandle, theme: &str) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.set_theme(match theme {
            "light" => Some(tauri::Theme::Light),
            "auto" => None,
            _ => Some(tauri::Theme::Dark),
        });
    }
}

#[tauri::command]
async fn run_job(app: AppHandle, id: String, job: Job) -> Result<Vec<String>> {
    let out = app.state::<App>().output();
    let result = tracked(app.clone(), &id, move |t| oasis_engine::run(&job, &out, t)).await;
    result.map(strings)
}
fn strings(v: Vec<PathBuf>) -> Vec<String> {
    v.iter().map(|p| p.to_string_lossy().into_owned()).collect()
}
#[tauri::command]
fn cancel(state: State<App>, id: String) {
    if let Some(t) = state.tasks.lock().unwrap().get(&id) {
        t.cancel.store(true, Relaxed);
    }
}
#[tauri::command]
async fn install_component(app: AppHandle, component: Component) -> Result<Vec<Installed>> {
    tracked(app, component.name(), move |t| components::install(component, t)).await?;
    blocking(|| Ok(installed())).await
}
#[tauri::command]
async fn remove_component(component: Component) -> Result<Vec<Installed>> {
    blocking(move || {
        components::remove(component)?;
        Ok(installed())
    })
    .await
}

/// Opens the file dialog. An empty tool allows every file.
/// In a debug build, the paths listed in the file OASIS_KIT_PICK stand in for the system dialogs.
fn rehearsed() -> Option<Vec<String>> {
    let file = std::env::var_os("OASIS_KIT_PICK").filter(|_| cfg!(debug_assertions))?;
    Some(std::fs::read_to_string(file).ok()?.lines().map(str::to_owned).collect())
}
#[tauri::command]
async fn pick_files(app: AppHandle, tool: String, many: bool) -> Result<Vec<String>> {
    if let Some(list) = rehearsed() {
        return Ok(list);
    }
    let mut dialog = app.dialog().file();
    if let Some(t) = find(&tool).filter(|t| !t.extensions().is_empty()) {
        dialog = dialog.add_filter(t.name.0, &t.extensions());
    } else if tool == "picture" {
        dialog = dialog.add_filter("Images", &find("photo-colors").unwrap().extensions());
    }
    let list = blocking(move || {
        Ok(if many { dialog.blocking_pick_files().unwrap_or_default() } else { dialog.blocking_pick_file().into_iter().collect() })
    })
    .await?;
    Ok(list.into_iter().filter_map(|f| f.into_path().ok()).map(|p| p.to_string_lossy().into_owned()).collect())
}
#[tauri::command]
async fn pick_folder(app: AppHandle) -> Result<Option<String>> {
    if let Some(list) = rehearsed() {
        return Ok(list.into_iter().next());
    }
    let dialog = app.dialog().file();
    let folder = blocking(move || Ok(dialog.blocking_pick_folder())).await?;
    Ok(folder.and_then(|f| f.into_path().ok()).map(|p| p.to_string_lossy().into_owned()))
}
/// Opens a finished file or a folder, never a program.
#[tauri::command]
fn open(app: AppHandle, path: String) -> Result<()> {
    let p = Path::new(&path);
    let result = p.starts_with(app.state::<App>().output());
    if !p.exists() {
        return Err("missing-file".into());
    }
    if !p.is_dir() && !result {
        return Err("protected".into());
    }
    app.opener().open_path(path, None::<&str>).map_err(|_| "unknown".into())
}
#[tauri::command]
fn reveal(app: AppHandle, path: String) -> Result<()> {
    if !Path::new(&path).exists() {
        return Err("missing-file".into());
    }
    app.opener().reveal_item_in_dir(path).map_err(|_| "unknown".into())
}
#[tauri::command]
fn open_output(app: AppHandle) -> Result<()> {
    let out = app.state::<App>().output();
    std::fs::create_dir_all(&out).map_err(|_| "save")?;
    app.opener().open_path(out.to_string_lossy(), None::<&str>).map_err(|_| "unknown".into())
}
/// The interface can only open web pages from this list.
#[tauri::command]
fn open_site(app: AppHandle, url: String) -> Result<()> {
    let repo = env!("CARGO_PKG_REPOSITORY");
    if !url.starts_with(repo) && !Component::ALL.iter().any(|c| c.website() == url) {
        return Err("protected".into());
    }
    app.opener().open_url(url, None::<&str>).map_err(|_| "unknown".into())
}
#[tauri::command]
fn copy(app: AppHandle, text: String) -> Result<()> {
    app.clipboard().write_text(text).map_err(|_| "unknown".into())
}

#[tauri::command]
async fn library(state: State<'_, App>) -> Result<Vec<Entry>> {
    let out = state.output();
    blocking(move || Ok(oasis_engine::library(&out))).await
}
#[tauri::command]
async fn trash_results(state: State<'_, App>, paths: Vec<String>) -> Result<()> {
    let out = state.output();
    blocking(move || oasis_engine::trash_results(&out, &paths.iter().map(PathBuf::from).collect::<Vec<_>>())).await
}
/// A small picture for the library.
#[tauri::command]
async fn thumbnail(state: State<'_, App>, path: String) -> Result<String> {
    let out = state.output();
    blocking(move || {
        let p = Path::new(&path);
        if !p.starts_with(&out) {
            return Err("protected".into());
        }
        picture::data_link(&picture::open(p)?.thumbnail(240, 240))
    })
    .await
}

#[tauri::command]
async fn inspect(path: String) -> Result<Photo> {
    blocking(move || picture::inspect(Path::new(&path))).await
}
#[tauri::command]
async fn pdf_open(path: String) -> Result<usize> {
    blocking(move || pdf::count(Path::new(&path))).await
}
#[tauri::command]
async fn pdf_view(path: String, index: usize, turn: u16, text: bool) -> Result<PdfView> {
    blocking(move || pdf::view(Path::new(&path), index, turn, text)).await
}
#[tauri::command]
async fn pdf_picture(path: String, clear: bool) -> Result<String> {
    blocking(move || pdf::picture(Path::new(&path), clear)).await
}
#[tauri::command]
async fn pdf_save(app: AppHandle, state: State<'_, App>, change: PdfChange) -> Result<String> {
    let out = state.output();
    let file = tracked(app, "pdf", move |t| pdf::save(&change, &out, t)).await?;
    Ok(file.to_string_lossy().into_owned())
}
#[tauri::command]
async fn pixel(path: String, x: f64, y: f64) -> Result<[u8; 4]> {
    blocking(move || picture::pixel(Path::new(&path), x, y)).await
}
#[tauri::command]
fn qr(text: String) -> Result<String> {
    picture::qr_link(&text)
}
#[tauri::command]
fn check_link(link: String) -> Result<String> {
    online::check_link(&link)
}
#[tauri::command]
async fn translate_text(text: String, from: String, to: String) -> Result<String> {
    blocking(move || translate::translate(&text, &from, &to)).await
}
#[tauri::command]
async fn speed_test(app: AppHandle) -> Result<Speed> {
    let a = app.clone();
    tracked(app, "speedtest", move |t| {
        speed::test(t, |s| {
            let _ = a.emit("speed", s);
        })
    })
    .await
}

#[tauri::command]
async fn find_duplicates(app: AppHandle, folder: String, similar: bool) -> Result<Vec<Group>> {
    let list = tracked(app.clone(), "duplicates", move |t| files::duplicates(Path::new(&folder), similar, t)).await?;
    *app.state::<App>().groups.lock().unwrap() = list.clone();
    Ok(list)
}
#[tauri::command]
async fn trash_copies(state: State<'_, App>, chosen: Vec<String>) -> Result<usize> {
    // Checked against the last scan, not against what the interface sends.
    let groups = state.groups.lock().unwrap().clone();
    blocking(move || files::trash_copies(&groups, &chosen)).await
}
#[tauri::command]
async fn disk(app: AppHandle, folder: String) -> Result<Vec<Item>> {
    tracked(app, "disk", move |t| files::disk(Path::new(&folder), t)).await
}
#[tauri::command]
async fn sort_plan(folder: String, arabic: bool) -> Result<Vec<Move>> {
    blocking(move || files::plan(Path::new(&folder), arabic)).await
}
#[tauri::command]
async fn sort_run(folder: String, moves: Vec<Move>) -> Result<usize> {
    blocking(move || files::sort(Path::new(&folder), &moves)).await
}
#[tauri::command]
fn sort_can_undo() -> bool {
    files::can_undo()
}
#[tauri::command]
async fn sort_undo() -> Result<usize> {
    blocking(files::undo).await
}

/// What is on now, and what this app turned on.
#[tauri::command]
async fn tune_state() -> Result<(Vec<String>, Vec<String>)> {
    blocking(|| Ok((tune::state(), tune::changed()))).await
}
#[tauri::command]
async fn tune_apply(app: AppHandle, changes: Vec<(String, bool)>) -> Result<Vec<String>> {
    tracked(app, "tune", move |_| tune::apply(&changes)).await
}
#[tauri::command]
async fn sweep_scan(app: AppHandle) -> Result<Vec<Swept>> {
    tracked(app, "sweep", |t| tune::scan(&tune::Base::here()?, t)).await
}
#[tauri::command]
async fn sweep_clean(app: AppHandle, ids: Vec<String>) -> Result<u64> {
    tracked(app, "sweep", move |t| tune::clean(&ids, &tune::Base::here()?, t)).await
}
/// Pages of the system's own settings that finish the job.
#[tauri::command]
fn system_page(app: AppHandle, page: String) -> Result<()> {
    let url = match (page.as_str(), cfg!(windows)) {
        ("startup", true) => "ms-settings:startupapps",
        ("storage", true) => "ms-settings:storagesense",
        ("privacy", true) => "ms-settings:privacy",
        ("startup", _) => "x-apple.systempreferences:com.apple.LoginItems-Settings.extension",
        ("storage", _) => "x-apple.systempreferences:com.apple.settings.Storage",
        ("privacy", _) => "x-apple.systempreferences:com.apple.settings.PrivacySecurity.extension",
        _ => return Err("protected".into()),
    };
    app.opener().open_url(url, None::<&str>).map_err(|_| "unknown".into())
}

fn main() {
    if let Some(code) = cli::run() {
        std::process::exit(code);
    }
    let state = App { settings: Mutex::new(settings::load()), ..Default::default() };
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.unminimize();
                let _ = w.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(live::shortcuts())
        .manage(state)
        .manage(Arc::<live::Active>::default())
        .manage(update::Pending::default())
        .invoke_handler(tauri::generate_handler![
            start, save_settings, run_job, cancel, install_component, remove_component, pick_files, pick_folder, open,
            reveal, open_output, open_site, copy, library, trash_results, thumbnail, inspect, pixel, pdf_open, pdf_view, pdf_picture, pdf_save, qr, check_link,
            translate_text, speed_test, find_duplicates, trash_copies, disk, sort_plan, sort_run, sort_can_undo, sort_undo,
            tune_state, tune_apply, sweep_scan, sweep_clean, system_page,
            live::live, live::voice_devices, live::voice_start, live::voice_stop, live::displays, live::screenshot,
            live::screen_start, live::screen_stop, live::replay_start, live::replay_save, live::replay_stop,
            live::clicker_start, live::clicker_stop, live::phone_start, live::phone_stop, live::phone_status,
            live::phone_offer, live::phone_say, update::check_update, update::install_update
        ])
        .build(tauri::generate_context!())
        .expect("the window could not be opened")
        .run(|app, event| {
            // Nothing may keep recording or sharing after the window is gone.
            if let tauri::RunEvent::Exit = event {
                let state = app.state::<App>();
                let running: Vec<_> = state.tasks.lock().unwrap().values().cloned().collect();
                if !running.is_empty() {
                    running.iter().for_each(|t| t.cancel.store(true, Relaxed));
                    // Time for the helper programs to be stopped.
                    let start = Instant::now();
                    while !state.tasks.lock().unwrap().is_empty() && start.elapsed() < Duration::from_secs(3) {
                        std::thread::sleep(Duration::from_millis(50));
                    }
                }
                app.state::<Arc<live::Active>>().close(&state.output());
            }
        });
}
