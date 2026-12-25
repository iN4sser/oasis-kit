//! A small web server for the phone. It has no app and no cloud: the phone
//! opens a page on this computer over the local network. The address holds a
//! random key, and every feature is off unless its tool is open.
use crate::{Result, place, screen};
use enigo::{Axis, Button, Coordinate, Direction, Enigo, Key, Keyboard, Mouse, Settings};
pub use oasis_catalog::wire::{Feature, Status};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{Cursor, Read},
    net::Ipv4Addr,
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering::Relaxed},
        mpsc,
    },
    time::{Duration, Instant},
};
use tiny_http::{Header, Method, Request, Response, Server};

struct State {
    key: String,
    feature: Feature,
    arabic: bool,
    output: PathBuf,
    display: usize,
    offered: Mutex<Vec<PathBuf>>,
    received: Mutex<Vec<PathBuf>>,
    texts: Mutex<Vec<(bool, String)>>,
    seen: Mutex<Option<Instant>>,
    input: Option<mpsc::Sender<Event>>,
    frame: Mutex<(Option<Instant>, Vec<u8>)>,
    revision: AtomicU64,
}
pub struct Hub {
    state: Arc<State>,
    server: Arc<Server>,
    stop: Arc<AtomicBool>,
    link: String,
}

#[derive(Deserialize, Debug)]
#[serde(tag = "t", rename_all = "lowercase")]
enum Event {
    Move { x: f64, y: f64 },
    Scroll { y: f64 },
    Click { b: String },
    Text { s: String },
    Key { k: String },
}

/// The address other devices on the network can reach.
fn address() -> Result<Ipv4Addr> {
    // Connecting a UDP socket sends nothing, it only asks which network card
    // the system would use.
    let route = || {
        let s = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
        s.connect("192.0.2.1:9").ok()?;
        match s.local_addr().ok()?.ip() {
            std::net::IpAddr::V4(v) if v.is_private() => Some(v),
            _ => None,
        }
    };
    // For computers with several networks, and for tests.
    let chosen = std::env::var("OASIS_KIT_ADDRESS").ok().and_then(|a| a.parse().ok());
    chosen
        .or_else(route)
        .or_else(|| {
            let list = if_addrs::get_if_addrs().ok()?;
            list.into_iter().find_map(|i| match i.ip() {
                std::net::IpAddr::V4(v) if v.is_private() => Some(v),
                _ => None,
            })
        })
        .ok_or_else(|| "lan".into())
}

impl Hub {
    pub fn start(feature: Feature, output: PathBuf, arabic: bool, display: usize) -> Result<Self> {
        let ip = address()?;
        // A fixed port first, so one firewall rule is enough.
        let server = Server::http((ip, 27850)).or_else(|_| Server::http((ip, 0))).map_err(|_| "lan")?;
        let port = server.server_addr().to_ip().ok_or("lan")?.port();
        let input = if feature == Feature::Touchpad { Some(controller()?) } else { None };
        let key = oasis_catalog::quick::uuid().replace('-', "");
        let state = Arc::new(State {
            key: key.clone(),
            feature,
            arabic,
            output,
            display,
            input,
            offered: Mutex::default(),
            received: Mutex::default(),
            texts: Mutex::default(),
            seen: Mutex::default(),
            frame: Mutex::default(),
            revision: AtomicU64::new(1),
        });
        let server = Arc::new(server);
        let stop = Arc::new(AtomicBool::new(false));
        for _ in 0..4 {
            let (server, state, stop) = (server.clone(), state.clone(), stop.clone());
            std::thread::spawn(move || {
                while !stop.load(Relaxed) {
                    if let Ok(Some(r)) = server.recv_timeout(Duration::from_millis(300)) {
                        answer(r, &state);
                    }
                }
            });
        }
        Ok(Self { link: format!("http://{ip}:{port}/{key}/"), state, server, stop })
    }
    pub fn status(&self) -> Status {
        let names = |m: &Mutex<Vec<PathBuf>>| {
            m.lock().unwrap().iter().map(|p| p.file_name().unwrap_or_default().to_string_lossy().into_owned()).collect()
        };
        Status {
            link: self.link.clone(),
            offered: names(&self.state.offered),
            received: names(&self.state.received),
            texts: self.state.texts.lock().unwrap().clone(),
            connected: self.state.seen.lock().unwrap().is_some_and(|t| t.elapsed() < Duration::from_secs(8)),
        }
    }
    pub fn offer(&self, files: Vec<PathBuf>) {
        let mut list = self.state.offered.lock().unwrap();
        for f in files {
            if f.is_file() && !list.contains(&f) {
                list.push(f);
            }
        }
        self.state.revision.fetch_add(1, Relaxed);
    }
    pub fn say(&self, text: String) {
        self.state.texts.lock().unwrap().push((false, text));
        self.state.revision.fetch_add(1, Relaxed);
    }
}
impl Drop for Hub {
    fn drop(&mut self) {
        self.stop.store(true, Relaxed);
        self.server.unblock();
    }
}

fn header(name: &str, value: &str) -> Header {
    Header::from_bytes(name, value).unwrap_or_else(|_| Header::from_bytes("X", "x").unwrap())
}
fn json(value: &impl Serialize) -> Response<Cursor<Vec<u8>>> {
    Response::from_data(serde_json::to_vec(value).unwrap_or_default()).with_header(header("Content-Type", "application/json"))
}
fn code(n: u16) -> Response<Cursor<Vec<u8>>> {
    Response::from_data(vec![]).with_status_code(n)
}
fn body(r: &mut Request, max: u64) -> Option<String> {
    let mut s = String::new();
    r.as_reader().take(max + 1).read_to_string(&mut s).ok()?;
    (s.len() as u64 <= max).then_some(s)
}
/// Only the last part of a name, without characters Windows refuses.
fn safe(name: &str) -> String {
    let last = name.rsplit(['/', '\\']).next().unwrap_or_default();
    let s: String = last.chars().map(|c| if c.is_control() || "<>:\"|?*".contains(c) { '_' } else { c }).take(120).collect();
    let s = s.trim_matches(['.', ' ']).to_owned();
    let stem = s.split('.').next().unwrap_or_default().to_uppercase();
    let device = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (stem.len() == 4 && (stem.starts_with("COM") || stem.starts_with("LPT")));
    if s.is_empty() || device { format!("file {s}").trim().to_owned() } else { s }
}

fn answer(mut r: Request, s: &State) {
    let url = r.url().to_owned();
    let (path, query) = url.split_once('?').unwrap_or((&url, ""));
    let mut parts = path.trim_start_matches('/').splitn(2, '/');
    // Without the key the server gives nothing away.
    if parts.next() != Some(s.key.as_str()) {
        let _ = r.respond(code(404));
        return;
    }
    let path = parts.next().unwrap_or_default().to_owned();
    *s.seen.lock().unwrap() = Some(Instant::now());
    let get = *r.method() == Method::Get;
    let response = match (path.as_str(), s.feature) {
        ("", _) if get => {
            let page = include_str!("phone.html")
                .replace("{{feature}}", &serde_json::to_string(&s.feature).unwrap())
                .replace("{{lang}}", if s.arabic { "ar" } else { "en" })
                .replace("{{dir}}", if s.arabic { "rtl" } else { "ltr" });
            Response::from_data(page.into_bytes())
                .with_header(header("Content-Type", "text/html; charset=utf-8"))
                .with_header(header("Referrer-Policy", "no-referrer"))
                .with_header(header("Content-Security-Policy", "default-src 'self' 'unsafe-inline'; img-src 'self' blob: data:; frame-ancestors 'none'"))
        }
        ("state", _) if get => {
            let files: Vec<(String, u64)> = s
                .offered
                .lock()
                .unwrap()
                .iter()
                .map(|p| (p.file_name().unwrap_or_default().to_string_lossy().into_owned(), fs::metadata(p).map(|m| m.len()).unwrap_or(0)))
                .collect();
            json(&serde_json::json!({ "rev": s.revision.load(Relaxed), "files": files, "texts": *s.texts.lock().unwrap() }))
        }
        ("upload", Feature::Files) if !get => {
            let name = query.strip_prefix("name=").unwrap_or_default();
            let name = percent_encoding::percent_decode_str(name).decode_utf8_lossy().into_owned();
            let size = r.body_length();
            match receive(&mut r, &safe(&name), size, s) {
                Some(p) => {
                    s.received.lock().unwrap().push(p);
                    code(204)
                }
                None => code(500),
            }
        }
        ("text", Feature::Clipboard) if !get => match body(&mut r, 200_000) {
            Some(t) if !t.trim().is_empty() => {
                s.texts.lock().unwrap().push((true, t));
                s.revision.fetch_add(1, Relaxed);
                code(204)
            }
            _ => code(400),
        },
        ("input", Feature::Touchpad) if !get => {
            let events = body(&mut r, 60_000).and_then(|b| serde_json::from_str::<Vec<Event>>(&b).ok());
            match (events, &s.input) {
                (Some(list), Some(tx)) => {
                    for e in list {
                        let _ = tx.send(e);
                    }
                    code(204)
                }
                _ => code(400),
            }
        }
        ("screen", Feature::Screen) if get => match frame(s) {
            Some(jpg) => Response::from_data(jpg)
                .with_header(header("Content-Type", "image/jpeg"))
                .with_header(header("Cache-Control", "no-store")),
            None => code(503),
        },
        (p, Feature::Files) if get && p.starts_with("file/") => {
            let file = p[5..].parse::<usize>().ok().and_then(|i| s.offered.lock().unwrap().get(i).cloned());
            if let Some((p, f)) = file.and_then(|p| fs::File::open(&p).ok().map(|f| (p, f))) {
                let name = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
                let name = percent_encoding::utf8_percent_encode(&name, percent_encoding::NON_ALPHANUMERIC).to_string();
                let reply = Response::from_file(f)
                    .with_header(header("Content-Type", "application/octet-stream"))
                    .with_header(header("Content-Disposition", &format!("attachment; filename*=UTF-8''{name}")));
                let _ = r.respond(reply);
                return;
            }
            code(404)
        }
        _ => code(404),
    };
    let _ = r.respond(response);
}
fn receive(r: &mut Request, name: &str, size: Option<usize>, s: &State) -> Option<PathBuf> {
    let dir = s.output.join("Phone");
    fs::create_dir_all(&dir).ok()?;
    let tmp = tempfile::Builder::new().prefix(".oasis-kit-").tempdir_in(&dir).ok()?;
    let part = tmp.path().join(name);
    let mut f = fs::File::create(&part).ok()?;
    let n = std::io::copy(r.as_reader(), &mut f).ok()?;
    drop(f);
    // A shorter body means the phone lost the connection.
    if size.is_some_and(|s| s as u64 != n) {
        return None;
    }
    place(&part, &dir).ok()
}
/// All viewers share one picture, taken at most every 80 ms.
fn frame(s: &State) -> Option<Vec<u8>> {
    let mut f = s.frame.lock().unwrap();
    if f.0.is_none_or(|t| t.elapsed() > Duration::from_millis(80)) {
        let img = screen::capture(s.display).ok()?;
        let img = if img.width() > 1600 { img.resize(1600, 1600, image::imageops::FilterType::Triangle) } else { img };
        let mut jpg = vec![];
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpg, 65).encode_image(&img.to_rgb8()).ok()?;
        *f = (Some(Instant::now()), jpg);
    }
    Some(f.1.clone())
}

/// Mouse and keyboard live on a thread of their own.
fn controller() -> Result<mpsc::Sender<Event>> {
    let (tx, rx) = mpsc::channel::<Event>();
    let (ready, started) = mpsc::channel();
    std::thread::spawn(move || {
        let mut e = match Enigo::new(&Settings::default()) {
            Ok(e) => e,
            Err(_) => {
                let _ = ready.send(false);
                return;
            }
        };
        let _ = ready.send(true);
        // Parts of a pixel add up, otherwise slow movements would be lost.
        let (mut x, mut y, mut wheel) = (0., 0., 0.);
        let whole = |v: &mut f64| {
            let n = v.trunc();
            *v -= n;
            n.clamp(-4000., 4000.) as i32
        };
        while let Ok(event) = rx.recv() {
            let _ = match event {
                Event::Move { x: a, y: b } if a.is_finite() && b.is_finite() => {
                    x += a;
                    y += b;
                    e.move_mouse(whole(&mut x), whole(&mut y), Coordinate::Rel)
                }
                Event::Scroll { y: a } if a.is_finite() => {
                    wheel += a;
                    match whole(&mut wheel).clamp(-30, 30) {
                        0 => Ok(()),
                        n => e.scroll(n, Axis::Vertical),
                    }
                }
                Event::Click { b } => e.button(if b == "right" { Button::Right } else { Button::Left }, Direction::Click),
                Event::Text { s } if s.chars().count() <= 2000 => e.text(&s),
                Event::Key { k } => match key(&k) {
                    Some(k) => e.key(k, Direction::Click),
                    None => Ok(()),
                },
                _ => Ok(()),
            };
        }
    });
    if started.recv().unwrap_or(false) { Ok(tx) } else { Err("input".into()) }
}
fn key(k: &str) -> Option<Key> {
    Some(match k {
        "enter" => Key::Return,
        "back" => Key::Backspace,
        "esc" => Key::Escape,
        "tab" => Key::Tab,
        "left" => Key::LeftArrow,
        "right" => Key::RightArrow,
        "up" => Key::UpArrow,
        "down" => Key::DownArrow,
        "louder" => Key::VolumeUp,
        "quieter" => Key::VolumeDown,
        "mute" => Key::VolumeMute,
        "play" => Key::MediaPlayPause,
        "next" => Key::MediaNextTrack,
        "previous" => Key::MediaPrevTrack,
        _ => return None,
    })
}

#[test]
fn names_from_the_phone_are_safe() {
    assert_eq!(safe("../../etc/passwd"), "passwd");
    assert_eq!(safe("C:\\a\\صورة?.jpg"), "صورة_.jpg");
    assert_eq!(safe(".."), "file");
    assert_eq!(safe("con.txt"), "file con.txt");
}
