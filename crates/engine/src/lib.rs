//! The engine behind Oasis Kit. The desktop app and the command line both call
//! [`run`]. Errors are short codes that `oasis_catalog::text::error`
//! turns into English or Arabic.
pub mod components;
pub mod document;
pub mod files;
pub mod media;
pub mod online;
pub mod pdf;
pub mod phone;
pub mod picture;
pub mod process;
pub mod screen;
pub mod settings;
pub mod speed;
pub mod translate;
pub mod tune;
pub mod voice;

pub use oasis_catalog::{Component, Job, Kind, Lang, Tool, find};
use oasis_catalog::wire::Entry;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

pub type Result<T> = std::result::Result<T, String>;

/// Lets the caller stop a job and follow its progress from 0 to 1.
#[derive(Clone)]
pub struct Task {
    pub cancel: Arc<AtomicBool>,
    progress: Arc<dyn Fn(f32) + Send + Sync>,
}
impl Task {
    pub fn new(progress: impl Fn(f32) + Send + Sync + 'static) -> Self {
        Self { cancel: Arc::default(), progress: Arc::new(progress) }
    }
    pub fn check(&self) -> Result<()> {
        if self.cancel.load(Ordering::Relaxed) { Err("cancelled".into()) } else { Ok(()) }
    }
    pub fn progress(&self, done: f32) {
        (self.progress)(done.clamp(0., 1.));
    }
    /// A task whose progress fills one part of this one.
    fn part(&self, index: usize, count: usize) -> Self {
        let parent = self.progress.clone();
        Self {
            cancel: self.cancel.clone(),
            progress: Arc::new(move |p| parent((index as f32 + p) / count.max(1) as f32)),
        }
    }
}
impl Default for Task {
    fn default() -> Self {
        Self::new(|_| {})
    }
}

/// Options of a job with their types checked against the catalog.
pub(crate) struct Options<'a>(&'a Tool, &'a Job);
impl Options<'_> {
    pub fn text(&self, key: &str) -> Result<&str> {
        use oasis_catalog::Field;
        let field = self.0.fields.iter().find(|f| f.key() == key).ok_or("option")?;
        let given = self.1.options.get(key).map(String::as_str);
        match field {
            Field::Choice { options, default, .. } => {
                let v = given.unwrap_or(default);
                options.iter().find(|o| o.0 == v).map(|o| o.0).ok_or_else(|| "option".into())
            }
            Field::Number { .. } => given.ok_or_else(|| "option".into()),
        }
    }
    pub fn number(&self, key: &str) -> Result<f64> {
        use oasis_catalog::Field;
        let field = self.0.fields.iter().find(|f| f.key() == key).ok_or("option")?;
        let Field::Number { min, max, default, .. } = field else {
            return self.text(key)?.parse().map_err(|_| "option".into());
        };
        let v = match self.1.options.get(key) {
            Some(s) => s.parse::<f64>().map_err(|_| "number")?,
            None => *default,
        };
        if v.is_finite() && (*min..=*max).contains(&v) { Ok(v) } else { Err("number".into()) }
    }
}

/// Runs a file, link or QR job and returns the finished files. Originals are
/// never changed and existing files are never replaced.
pub fn run(job: &Job, output: &Path, task: &Task) -> Result<Vec<PathBuf>> {
    let tool = find(&job.tool).ok_or("tool")?;
    let inputs: Vec<&str> = job.inputs.iter().map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
    if inputs.is_empty() {
        return Err("empty".into());
    }
    for c in tool.needs {
        components::require(*c)?;
    }
    fs::create_dir_all(output).map_err(|_| "save")?;
    let options = Options(tool, job);
    let mut done = vec![];
    match tool.kind {
        Kind::Link | Kind::TextFile => {
            for (i, text) in inputs.iter().enumerate() {
                let tmp = scratch(output)?;
                let file = if tool.id == "qr" {
                    picture::qr(text, tmp.path())?
                } else {
                    online::download(tool.id, text, &options, tmp.path(), &task.part(i, inputs.len()))?
                };
                done.push(publish(&file, output)?);
            }
        }
        Kind::File(_) => {
            let paths: Vec<PathBuf> = inputs.iter().map(PathBuf::from).collect();
            for p in &paths {
                if !p.is_file() {
                    return Err("missing-file".into());
                }
                if !tool.accepts(&p.to_string_lossy()) {
                    return Err("type".into());
                }
            }
            if tool.joins() {
                let tmp = scratch(output)?;
                let file = match tool.id {
                    "video-merge" => media::merge(&paths, &options, tmp.path(), task)?,
                    _ => document::join(tool.id, &paths, &options, tmp.path(), task)?,
                };
                done.push(publish(&file, output)?);
            } else {
                for (i, path) in paths.iter().enumerate() {
                    task.check()?;
                    let tmp = scratch(output)?;
                    let part = task.part(i, paths.len());
                    let files = match tool.category {
                        oasis_catalog::Category::Image => vec![picture::edit(tool.id, path, &options, tmp.path())?],
                        oasis_catalog::Category::Document => document::edit(tool.id, path, &options, tmp.path(), &part)?,
                        _ => vec![media::edit(tool.id, path, &options, tmp.path(), &part)?],
                    };
                    for file in files {
                        done.push(publish(&file, output)?);
                    }
                    part.progress(1.);
                }
            }
        }
        _ => return Err("tool".into()),
    }
    if done.is_empty() { Err("convert".into()) } else { Ok(done) }
}

fn scratch(output: &Path) -> Result<tempfile::TempDir> {
    // Next to the results, so a finished file moves without another copy.
    tempfile::Builder::new().prefix(".oasis-kit-").tempdir_in(output).map_err(|_| "save".into())
}

pub(crate) fn extension(p: &Path) -> String {
    p.extension().unwrap_or_default().to_string_lossy().to_lowercase()
}
/// The name of a result: "holiday - blur.png".
pub(crate) fn named(dir: &Path, source: &Path, tag: &str, ext: &str) -> PathBuf {
    let stem: String = source.file_stem().unwrap_or_default().to_string_lossy().chars().take(80).collect();
    dir.join(format!("{} - {tag}.{ext}", stem.trim()))
}

pub const FOLDERS: [&str; 5] = ["Videos", "Audio", "Images", "Documents", "Phone"];
pub fn folder_for(ext: &str) -> &'static str {
    match ext {
        "mp4" | "mkv" | "mov" | "webm" | "avi" | "m4v" | "ts" | "flv" | "ogv" => "Videos",
        "mp3" | "wav" | "flac" | "m4a" | "aac" | "opus" | "ogg" | "aiff" | "wma" | "ac3" => "Audio",
        "png" | "jpg" | "jpeg" | "webp" | "bmp" | "tiff" | "ico" | "avif" | "tga" | "ppm" | "gif" => "Images",
        _ => "Documents",
    }
}

/// Moves a file into the output folder under a free name.
pub(crate) fn publish(file: &Path, output: &Path) -> Result<PathBuf> {
    if fs::metadata(file).map_err(|_| "convert")?.len() == 0 {
        return Err("convert".into());
    }
    let dir = output.join(folder_for(&extension(file)));
    fs::create_dir_all(&dir).map_err(|_| "save")?;
    let target = place(file, &dir).map_err(|_| "save")?;
    Ok(target)
}

/// Moves `file` into `dir` without ever replacing something.
pub(crate) fn place(file: &Path, dir: &Path) -> std::io::Result<PathBuf> {
    let stem = file.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    let ext = file.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    for n in 1..10_000 {
        let name = if n == 1 { format!("{stem}{ext}") } else { format!("{stem} ({n}){ext}") };
        let target = dir.join(name);
        // Creating the empty file first claims the name.
        match fs::OpenOptions::new().write(true).create_new(true).open(&target) {
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
        let moved = fs::rename(file, &target).or_else(|_| {
            fs::copy(file, &target)?;
            fs::remove_file(file)
        });
        if let Err(e) = moved {
            // Keep the original. Only the claimed copy goes away.
            if file.exists() {
                let _ = fs::remove_file(&target);
            }
            return Err(e);
        }
        return Ok(target);
    }
    Err(std::io::Error::other("no free name"))
}

/// Everything Oasis Kit has saved, newest first.
pub fn library(output: &Path) -> Vec<Entry> {
    let mut list = vec![];
    for folder in FOLDERS {
        for e in fs::read_dir(output.join(folder)).into_iter().flatten().flatten() {
            let Ok(meta) = e.metadata() else { continue };
            let name = e.file_name().to_string_lossy().into_owned();
            if !meta.is_file() || name.starts_with('.') {
                continue;
            }
            let modified = meta.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok());
            list.push(Entry {
                path: e.path().to_string_lossy().into_owned(),
                name,
                folder: folder.into(),
                size: meta.len(),
                modified: modified.map(|d| d.as_secs()).unwrap_or_default(),
            });
        }
    }
    list.sort_by_key(|e| std::cmp::Reverse(e.modified));
    list
}
/// Moves files that are in the library to the trash.
pub fn trash_results(output: &Path, paths: &[PathBuf]) -> Result<()> {
    for p in paths {
        let inside = FOLDERS.iter().any(|f| p.parent() == Some(output.join(f).as_path()));
        if !inside || !p.is_file() {
            return Err("missing-file".into());
        }
        trash::delete(p).map_err(|_| "save")?;
    }
    Ok(())
}
