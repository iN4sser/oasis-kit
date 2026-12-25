//! The free programs some tools need. Oasis Kit looks for its own copy first,
//! then for one already installed on the computer.
use crate::{Component, Result, Task, process, settings};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    time::Duration,
};

pub fn dir() -> PathBuf {
    settings::data_dir().join("components")
}
fn exe(name: &str) -> String {
    format!("{name}{}", std::env::consts::EXE_SUFFIX)
}

/// Finds a program by name.
pub fn program(name: &str) -> Option<PathBuf> {
    let file = exe(name);
    let own = dir().join(&file);
    if own.is_file() {
        return Some(own);
    }
    let path = std::env::var_os("PATH").unwrap_or_default();
    let mut places: Vec<PathBuf> = std::env::split_paths(&path).filter(|p| p.is_absolute()).collect();
    // Apps started from the Finder do not get the PATH of the terminal.
    #[cfg(target_os = "macos")]
    places.extend(
        ["/opt/homebrew/bin", "/usr/local/bin", "/opt/local/bin", "/Applications/LibreOffice.app/Contents/MacOS"]
            .map(PathBuf::from),
    );
    #[cfg(windows)]
    for root in ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"] {
        if let Some(root) = std::env::var_os(root).map(PathBuf::from) {
            places.push(root.join("Tesseract-OCR"));
            places.push(root.join("Programs/Tesseract-OCR"));
            places.push(root.join("LibreOffice/program"));
        }
    }
    places.iter_mut().map(|p| p.join(&file)).find(|p| p.is_file())
}
pub fn model() -> PathBuf {
    dir().join("u2netp.onnx")
}

pub fn ready(c: Component) -> bool {
    match c {
        Component::Ffmpeg => program("ffmpeg").is_some() && program("ffprobe").is_some(),
        Component::Ytdlp => program("yt-dlp").is_some(),
        Component::Cutout => model().is_file(),
        Component::Tesseract => program("tesseract").is_some(),
        Component::Libreoffice => program("soffice").is_some(),
    }
}
pub fn require(c: Component) -> Result<()> {
    if ready(c) {
        return Ok(());
    }
    Err(match c {
        Component::Ffmpeg => "need-ffmpeg",
        Component::Ytdlp => "need-ytdlp",
        Component::Cutout => "need-cutout",
        Component::Tesseract => "need-tesseract",
        Component::Libreoffice => "need-libreoffice",
    }
    .into())
}

pub fn agent() -> ureq::Agent {
    use ureq::tls::{RootCerts, TlsConfig};
    ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_recv_response(Some(Duration::from_secs(30)))
        .user_agent("OasisKit")
        .tls_config(TlsConfig::builder().root_certs(RootCerts::PlatformVerifier).build())
        .build()
        .into()
}

// FFmpeg builds are pinned. The hashes were computed from the published files.
const FFMPEG: &str = "https://github.com/eugeneware/ffmpeg-static/releases/download/b6.1.1/";
const FFMPEG_FILES: [(&str, &str, &str, &str); 5] = [
    ("linux", "x86_64", "linux-x64", "bfe8a8fc511530457b528c48d77b5737527b504a3797a9bc4866aeca69c2dffa 25d9b6ccb05e3d9de9e04e31e2506d8dd7f9f0418981965ac6df12e8d3afd067"),
    ("linux", "aarch64", "linux-arm64", "754a678672298bc68156adff58aa7385a592c2b30b1d0ae8750c45c915c4bac0 2ab6aba60ee84412dff9188720703376cb4e7aaf7e0b5e43aa8249f2acae5bf8"),
    ("macos", "aarch64", "darwin-arm64", "8923876afa8db5585022d7860ec7e589af192f441c56793971276d450ed3bbfa d986a8ec7b030899fe66a8a288ed809a3543338705a3ce178cfb85869c5d80be"),
    ("macos", "x86_64", "darwin-x64", "929b375c1182d956c51f7ac25e0b2b0411fb01f6f407aa15c9758efeb4242106 d4da574d6e2e197bd259b47d69cf262df9e312af24ad960444f6d806d3d4c186"),
    ("windows", "x86_64", "win32-x64", "8883a3dffbd0a16cf4ef95206ea05283f78908dbfb118f73c83f4951dcc06d77 f309e6223ad89d2fe54bccd420a7709b66fd27540674e92309578ed491a43c8d"),
];
const MODEL: (&str, &str) = (
    "https://github.com/danielgatis/rembg/releases/download/v0.0.0/u2netp.onnx",
    "309c8469258dda742793dce0ebea8e6dd393174f89934733ecc8b14c76f4ddd8",
);
const YTDLP: &str = "https://github.com/yt-dlp/yt-dlp/releases/latest/download/";
const DENO: &str = "https://github.com/denoland/deno/releases/latest/download/";

/// Downloads a component, or its newest version, and checks its SHA-256.
pub fn install(c: Component, task: &Task) -> Result<()> {
    let folder = dir();
    fs::create_dir_all(&folder).map_err(|_| "save")?;
    let (os, arch) = (std::env::consts::OS, std::env::consts::ARCH);
    match c {
        Component::Ffmpeg => {
            let (_, _, name, hashes) =
                FFMPEG_FILES.iter().find(|f| f.0 == os && f.1 == arch).ok_or("need-ffmpeg")?;
            for (i, (tool, hash)) in ["ffmpeg", "ffprobe"].iter().zip(hashes.split(' ')).enumerate() {
                let raw = fetch(&format!("{FFMPEG}{tool}-{name}.gz"), hash, &task.part(i, 2))?;
                let file = fs::File::open(raw.path()).map_err(|_| "save")?;
                put(flate2::read::GzDecoder::new(file), &exe(tool))?;
            }
        }
        Component::Ytdlp => {
            let name = match (os, arch) {
                ("windows", _) => "yt-dlp.exe",
                ("macos", _) => "yt-dlp_macos",
                (_, "aarch64") => "yt-dlp_linux_aarch64",
                _ => "yt-dlp_linux",
            };
            let sums = text(&format!("{YTDLP}SHA2-256SUMS"))?;
            let hash = sums
                .lines()
                .filter_map(|l| l.split_once("  "))
                .find(|(_, n)| *n == name)
                .ok_or("checksum")?
                .0;
            let raw = fetch(&format!("{YTDLP}{name}"), hash, &task.part(0, 2))?;
            put(fs::File::open(raw.path()).map_err(|_| "save")?, &exe("yt-dlp"))?;
            // YouTube needs a JavaScript runtime. The others work without it.
            let target = match (os, arch) {
                ("windows", _) => "x86_64-pc-windows-msvc",
                ("macos", "aarch64") => "aarch64-apple-darwin",
                ("macos", _) => "x86_64-apple-darwin",
                (_, "aarch64") => "aarch64-unknown-linux-gnu",
                _ => "x86_64-unknown-linux-gnu",
            };
            let url = format!("{DENO}deno-{target}.zip");
            let sum = text(&format!("{url}.sha256sum"))?;
            // Windows lists the hash in a different layout, so look for its shape.
            let hash = sum
                .split_whitespace()
                .find(|w| w.len() == 64 && w.bytes().all(|b| b.is_ascii_hexdigit()))
                .ok_or("checksum")?
                .to_lowercase();
            let raw = fetch(&url, &hash, &task.part(1, 2))?;
            let mut zip = zip::ZipArchive::new(fs::File::open(raw.path()).map_err(|_| "save")?).map_err(|_| "checksum")?;
            put(zip.by_name(&exe("deno")).map_err(|_| "checksum")?, &exe("deno"))?;
        }
        Component::Cutout => {
            let raw = fetch(MODEL.0, MODEL.1, task)?;
            put(fs::File::open(raw.path()).map_err(|_| "save")?, "u2netp.onnx")?;
        }
        _ => return Err("tool".into()),
    }
    Ok(())
}
fn text(url: &str) -> Result<String> {
    agent().get(url).call().map_err(|_| "network")?.body_mut().read_to_string().map_err(|_| "network".into())
}
fn fetch(url: &str, sha: &str, task: &Task) -> Result<tempfile::NamedTempFile> {
    let mut r = agent().get(url).call().map_err(|_| "network")?;
    let total = r.body().content_length().unwrap_or(0).max(1) as f32;
    let mut body = r.body_mut().as_reader();
    let mut file = tempfile::NamedTempFile::new_in(dir()).map_err(|_| "save")?;
    let (mut hash, mut done, mut buf) = (Sha256::new(), 0usize, vec![0; 1 << 17]);
    loop {
        task.check()?;
        let n = body.read(&mut buf).map_err(|_| "network")?;
        if n == 0 {
            break;
        }
        hash.update(&buf[..n]);
        file.write_all(&buf[..n]).map_err(|_| "save")?;
        done += n;
        task.progress(done as f32 / total);
    }
    let got: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if got == sha { Ok(file) } else { Err("checksum".into()) }
}
fn put(mut from: impl Read, name: &str) -> Result<()> {
    let mut tmp = tempfile::NamedTempFile::new_in(dir()).map_err(|_| "save")?;
    std::io::copy(&mut from, &mut tmp).map_err(|_| "checksum")?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = if name.ends_with(".onnx") { 0o644 } else { 0o755 };
        tmp.as_file().set_permissions(fs::Permissions::from_mode(mode)).map_err(|_| "save")?;
    }
    tmp.persist(dir().join(name)).map_err(|_| "save")?;
    Ok(())
}
/// The installed version, for the settings page.
pub fn version(c: Component) -> Option<String> {
    let (name, flag) = match c {
        Component::Ffmpeg => ("ffmpeg", "-version"),
        Component::Ytdlp => ("yt-dlp", "--version"),
        Component::Tesseract => ("tesseract", "--version"),
        // LibreOffice can take long to answer.
        _ => return None,
    };
    let out = process::command(program(name)?).arg(flag).output().ok()?;
    let text = String::from_utf8_lossy(if out.stdout.is_empty() { &out.stderr } else { &out.stdout }).into_owned();
    let word = text.split_whitespace().find(|w| w.trim_start_matches('v').starts_with(|c: char| c.is_ascii_digit()))?;
    Some(word.split('-').next()?.trim_start_matches('v').chars().take(16).collect())
}
pub fn remove(c: Component) -> Result<()> {
    let names: &[&str] = match c {
        Component::Ffmpeg => &["ffmpeg", "ffprobe"],
        Component::Ytdlp => &["yt-dlp", "deno"],
        Component::Cutout => return fs::remove_file(model()).map_err(|_| "save".into()),
        _ => return Err("tool".into()),
    };
    for n in names {
        let p: &Path = &dir().join(exe(n));
        if p.is_file() {
            fs::remove_file(p).map_err(|_| "save")?;
        }
    }
    Ok(())
}
