//! Screenshots, screen recording, instant clips and the auto clicker.
use crate::{Result, components, media, process, publish};
pub use oasis_catalog::wire::{Clicks, Display};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU32, Ordering::Relaxed},
    },
    time::{Duration, Instant},
};

/// Local date and time for file names.
pub fn stamp() -> String {
    chrono::Local::now().format("%Y-%m-%d %H-%M-%S").to_string()
}

fn monitors() -> Vec<xcap::Monitor> {
    xcap::Monitor::all().unwrap_or_default()
}
pub fn displays() -> Vec<Display> {
    let list = monitors().into_iter().enumerate().map(|(index, m)| Display {
        index,
        name: m.friendly_name().or_else(|_| m.name()).unwrap_or_default(),
        x: m.x().unwrap_or_default(),
        y: m.y().unwrap_or_default(),
        width: m.width().unwrap_or_default(),
        height: m.height().unwrap_or_default(),
        primary: m.is_primary().unwrap_or_default(),
    });
    list.collect()
}
pub fn capture(index: usize) -> Result<image::DynamicImage> {
    let list = monitors();
    let m = list.get(index).or(list.first()).ok_or("screen")?;
    let img = m.capture_image().map_err(|_| "screen")?;
    // Rebuilt from raw pixels, so xcap may use another version of `image`.
    let (w, h) = (img.width(), img.height());
    Ok(image::RgbaImage::from_raw(w, h, img.into_raw()).ok_or("screen")?.into())
}
pub fn screenshot(index: usize, output: &Path) -> Result<PathBuf> {
    fs::create_dir_all(output).map_err(|_| "save")?;
    let dir = crate::scratch(output)?;
    let file = dir.path().join(format!("Screenshot {}.png", stamp()));
    capture(index)?.to_rgb8().save(&file).map_err(|_| "save")?;
    publish(&file, output)
}

/// FFmpeg reading one display. The caller adds the encoder and the output.
fn grab(index: usize, fps: u32) -> Result<Command> {
    let displays = displays();
    #[allow(unused_variables)]
    let d = displays.get(index).or(displays.first()).ok_or("screen")?;
    let mut c = process::command(components::program("ffmpeg").ok_or("need-ffmpeg")?);
    c.args(["-hide_banner", "-v", "error", "-y"]);
    let fps = fps.to_string();
    #[cfg(windows)]
    c.args(["-f", "gdigrab", "-framerate", &fps, "-offset_x", &d.x.to_string(), "-offset_y", &d.y.to_string()])
        .args(["-video_size", &format!("{}x{}", d.width, d.height), "-draw_mouse", "1", "-i", "desktop"]);
    #[cfg(target_os = "macos")]
    c.args(["-f", "avfoundation", "-capture_cursor", "1", "-framerate", &fps, "-i", &mac_screen(index)?]);
    #[cfg(target_os = "linux")]
    {
        let x = std::env::var("DISPLAY").map_err(|_| "wayland")?;
        // Under Wayland the X server only shows an empty picture.
        if std::env::var_os("WAYLAND_DISPLAY").is_some() {
            return Err("wayland".into());
        }
        let screen = if x.rsplit(':').next().unwrap_or_default().contains('.') { x } else { format!("{x}.0") };
        c.args(["-f", "x11grab", "-framerate", &fps, "-video_size", &format!("{}x{}", d.width, d.height)])
            .args(["-i", &format!("{screen}+{},{}", d.x, d.y)]);
    }
    c.args(["-vf", "pad=ceil(iw/2)*2:ceil(ih/2)*2", "-c:v", "libx264", "-preset", "ultrafast", "-crf", "21", "-pix_fmt", "yuv420p"]);
    c.stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null());
    Ok(c)
}
/// The number AVFoundation gives to "Capture screen N".
#[cfg(target_os = "macos")]
fn mac_screen(index: usize) -> Result<String> {
    let out = process::command(components::program("ffmpeg").ok_or("need-ffmpeg")?)
        .args(["-hide_banner", "-f", "avfoundation", "-list_devices", "true", "-i", ""])
        .output()
        .map_err(|_| "screen")?;
    let log = String::from_utf8_lossy(&out.stderr).into_owned();
    let find = |name: String| {
        log.lines().find(|l| l.ends_with(&name)).and_then(|l| {
            let l = &l[..l.len() - name.len()];
            Some(l.rsplit('[').next()?.trim().trim_end_matches(']').to_owned())
        })
    };
    let n = find(format!("Capture screen {index}")).or_else(|| find("Capture screen 0".into())).ok_or("screen")?;
    Ok(format!("{n}:none"))
}
/// Asks FFmpeg to finish the file. It is only killed when it does not answer.
fn finish(child: &mut Child) {
    if let Some(mut i) = child.stdin.take() {
        let _ = i.write_all(b"q");
    }
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(10) {
        if !matches!(child.try_wait(), Ok(None)) {
            return;
        }
        std::thread::sleep(Duration::from_millis(30));
    }
    let _ = child.kill();
    let _ = child.wait();
}
/// An encoder that stops in the first moments has no access to the screen.
fn started(child: &mut Child) -> Result<()> {
    std::thread::sleep(Duration::from_millis(700));
    if matches!(child.try_wait(), Ok(None)) { Ok(()) } else { Err("screen".into()) }
}

pub struct Recording {
    child: Child,
    dir: tempfile::TempDir,
    file: PathBuf,
    pub since: Instant,
}
impl Recording {
    pub fn start(index: usize, fps: u32, output: &Path) -> Result<Self> {
        fs::create_dir_all(output).map_err(|_| "save")?;
        let dir = crate::scratch(output)?;
        let file = dir.path().join(format!("Recording {}.mp4", stamp()));
        let mut c = grab(index, fps.clamp(10, 60))?;
        c.args(["-movflags", "+faststart"]).arg(&file);
        let mut child = c.spawn().map_err(|_| "need-ffmpeg")?;
        started(&mut child)?;
        Ok(Self { child, dir, file, since: Instant::now() })
    }
    pub fn finish(mut self, output: &Path) -> Result<PathBuf> {
        finish(&mut self.child);
        let result = if self.file.is_file() { publish(&self.file, output) } else { Err("screen".into()) };
        // Dropping the recorder also removes its folder.
        let _ = &self.dir;
        result
    }
}
impl Drop for Recording {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

const PIECE: u64 = 2;
/// Records in pieces of two seconds and keeps only the newest ones.
pub struct Replay {
    child: Child,
    dir: tempfile::TempDir,
    pub seconds: u64,
    stop: Arc<AtomicBool>,
    saving: Arc<AtomicBool>,
}
impl Replay {
    pub fn start(index: usize, fps: u32, seconds: u64) -> Result<Self> {
        let seconds = seconds.clamp(10, 300);
        let dir = tempfile::Builder::new().prefix("oasis-kit-clips-").tempdir().map_err(|_| "save")?;
        let mut c = grab(index, fps.clamp(10, 60))?;
        c.args(["-force_key_frames", &format!("expr:gte(t,n_forced*{PIECE})"), "-f", "segment", "-segment_format", "mpegts"]);
        c.args(["-segment_time", &PIECE.to_string()]).arg(dir.path().join("%09d.ts"));
        let mut child = c.spawn().map_err(|_| "need-ffmpeg")?;
        started(&mut child)?;
        let (stop, saving) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false)));
        let (s, busy, path) = (stop.clone(), saving.clone(), dir.path().to_owned());
        std::thread::spawn(move || {
            while !s.load(Relaxed) {
                std::thread::sleep(Duration::from_millis(500));
                if busy.load(Relaxed) {
                    continue;
                }
                let list = pieces(&path);
                let keep = (seconds / PIECE) as usize + 3;
                for old in &list[..list.len().saturating_sub(keep)] {
                    let _ = fs::remove_file(old);
                }
            }
        });
        Ok(Self { child, dir, seconds, stop, saving })
    }
    pub fn alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }
    /// Joins the newest pieces into a clip. Recording goes on meanwhile.
    pub fn save(&self, output: &Path) -> Result<PathBuf> {
        self.saving.store(true, Relaxed);
        let result = self.join(output);
        self.saving.store(false, Relaxed);
        result
    }
    fn join(&self, output: &Path) -> Result<PathBuf> {
        fs::create_dir_all(output).map_err(|_| "save")?;
        // The newest piece is still being written. Wait until it is complete.
        let open = pieces(self.dir.path()).last().cloned().ok_or("empty")?;
        let start = Instant::now();
        while pieces(self.dir.path()).last() == Some(&open) && start.elapsed() < Duration::from_secs(PIECE + 3) {
            std::thread::sleep(Duration::from_millis(100));
        }
        let mut list = pieces(self.dir.path());
        list.retain(|p| p <= &open);
        let from = list.len().saturating_sub((self.seconds / PIECE) as usize);
        let text: String = list[from..].iter().map(|p| format!("file '{}'\n", p.file_name().unwrap().to_string_lossy())).collect();
        let index = self.dir.path().join("list.txt");
        fs::write(&index, text).map_err(|_| "save")?;
        let tmp = crate::scratch(output)?;
        let file = tmp.path().join(format!("Clip {}.mp4", stamp()));
        let mut c = process::command(components::program("ffmpeg").ok_or("need-ffmpeg")?);
        c.args(["-hide_banner", "-nostdin", "-v", "error", "-y", "-f", "concat", "-safe", "0", "-i"]).arg(&index);
        c.args(["-c", "copy", "-movflags", "+faststart"]).arg(&file);
        process::run(c, self.dir.path(), &crate::Task::default(), |_| {}).map_err(|_| "convert")?;
        publish(&file, output)
    }
}
impl Drop for Replay {
    fn drop(&mut self) {
        self.stop.store(true, Relaxed);
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
fn pieces(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<_> =
        fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| crate::extension(p) == "ts").collect();
    v.sort();
    v
}

pub struct Clicker {
    pub stop: Arc<AtomicBool>,
    pub done: Arc<AtomicU32>,
    pub running: Arc<AtomicBool>,
}
impl Clicker {
    /// Clicks where the pointer rests. Moving it away stops the clicks.
    pub fn start(c: Clicks) -> Result<Self> {
        use enigo::{Button, Direction, Enigo, Mouse, Settings};
        let s = Self { stop: Arc::default(), done: Arc::default(), running: Arc::new(AtomicBool::new(true)) };
        let (stop, done, running) = (s.stop.clone(), s.done.clone(), s.running.clone());
        let (ready, started) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut e = match Enigo::new(&Settings::default()) {
                Ok(e) => {
                    let _ = ready.send(true);
                    e
                }
                Err(_) => {
                    let _ = ready.send(false);
                    return;
                }
            };
            let pause = |ms: u64| {
                let end = Instant::now() + Duration::from_millis(ms);
                while Instant::now() < end && !stop.load(Relaxed) {
                    std::thread::sleep(Duration::from_millis(5).min(end.saturating_duration_since(Instant::now())));
                }
            };
            pause(3000);
            let home = e.location().unwrap_or_default();
            let button = if c.right { Button::Right } else { Button::Left };
            while !stop.load(Relaxed) && (c.count == 0 || done.load(Relaxed) < c.count) {
                let (x, y) = e.location().unwrap_or(home);
                if (x - home.0).abs() + (y - home.1).abs() > 40 {
                    break;
                }
                for _ in 0..if c.double { 2 } else { 1 } {
                    if e.button(button, Direction::Click).is_err() {
                        stop.store(true, Relaxed);
                    }
                }
                done.fetch_add(1, Relaxed);
                pause(c.every.clamp(10, 3_600_000));
            }
            running.store(false, Relaxed);
        });
        if started.recv().unwrap_or(false) { Ok(s) } else { Err("input".into()) }
    }
}
impl Drop for Clicker {
    fn drop(&mut self) {
        self.stop.store(true, Relaxed);
    }
}

/// Used by tests to check what was recorded.
pub fn seconds(file: &Path) -> f64 {
    media::probe(file).map(|i| i.duration).unwrap_or_default()
}
