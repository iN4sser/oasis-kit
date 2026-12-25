//! Data that travels between the engine and the interface.
use crate::{Component, Lang};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub lang: Option<Lang>,
    /// "dark", "light" or "auto".
    pub theme: String,
    pub output: String,
    pub favorites: Vec<String>,
    pub check_updates: bool,
    pub welcomed: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Entry {
    pub path: String,
    pub name: String,
    pub folder: String,
    pub size: u64,
    /// Seconds since 1970.
    pub modified: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Photo {
    pub preview: String,
    pub width: u32,
    pub height: u32,
    pub size: u64,
    pub format: String,
    pub transparent: bool,
    /// Main colours and their share of the picture.
    pub palette: Vec<([u8; 3], f32)>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Group {
    /// False for pictures that only look alike.
    pub exact: bool,
    pub size: u64,
    pub files: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Item {
    pub path: String,
    pub name: String,
    pub size: u64,
    pub dir: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Move {
    pub from: String,
    pub name: String,
    pub folder: String,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default)]
pub struct Speed {
    /// Milliseconds.
    pub ping: f64,
    /// Megabits per second.
    pub down: f64,
    pub up: f64,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Display {
    pub index: usize,
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub primary: bool,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug)]
pub struct Clicks {
    /// Milliseconds between clicks.
    pub every: u64,
    /// 0 clicks until stopped.
    pub count: u32,
    pub right: bool,
    pub double: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Feature {
    Files,
    Clipboard,
    Touchpad,
    Screen,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Status {
    pub link: String,
    /// Names of the files offered to the phone.
    pub offered: Vec<String>,
    /// Files the phone sent.
    pub received: Vec<String>,
    /// Texts, newest last. True when the phone wrote it.
    pub texts: Vec<(bool, String)>,
    pub connected: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            lang: None,
            theme: "dark".into(),
            output: String::new(),
            favorites: vec![],
            check_updates: true,
            welcomed: false,
        }
    }
}

/// What the interface needs when it opens.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Start {
    pub settings: Settings,
    pub version: String,
    /// "windows", "macos" or "linux".
    pub system: String,
    pub components: Vec<Installed>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Installed {
    pub component: Component,
    pub ready: bool,
    pub version: Option<String>,
}
/// News about a running job, download or scan.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Update {
    pub id: String,
    pub progress: f32,
    pub done: bool,
    pub files: Vec<String>,
    pub error: Option<String>,
}
/// One kind of file that the optimizer can clear.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Swept {
    pub id: String,
    pub size: u64,
    /// Browsers that must be closed first.
    pub open: Vec<String>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Release {
    pub version: String,
    pub notes: String,
    /// False when the app came from a package manager and cannot replace itself.
    pub automatic: bool,
}
/// What is running in the background.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Live {
    /// Seconds of the voice recording.
    pub voice: Option<u64>,
    pub level: f32,
    pub screen: Option<u64>,
    /// Seconds an instant clip keeps.
    pub replay: Option<u64>,
    /// Clicks so far.
    pub clicks: Option<u32>,
}

/// A page of a PDF as the editor shows it. All sizes are in points, measured
/// from the top left corner of the page the way it is seen.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct PdfView {
    pub picture: String,
    pub width: f32,
    pub height: f32,
    pub lines: Vec<PdfLine>,
}
/// A piece of text found on a page.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct PdfLine {
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    /// Where the letters stand.
    pub base: f32,
    pub size: f32,
    pub bold: bool,
    pub serif: bool,
    pub color: [u8; 3],
    /// The color behind the text.
    pub paper: [u8; 3],
}
/// One page of the result.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct PdfSheet {
    /// Place in the original file, from 0.
    pub index: usize,
    /// Extra turn to the right in degrees.
    pub turn: u16,
}
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum PdfFill {
    /// Hides what is under it.
    Cover,
    /// Colors what is under it like a marker pen.
    Highlight,
}
/// Something placed on a page: a filled box, or a picture as a data link.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct PdfMark {
    /// Index of the page in the original file.
    pub page: usize,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub fill: Option<(PdfFill, [u8; 3])>,
    pub picture: Option<String>,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct PdfChange {
    pub path: String,
    pub signed: bool,
    pub pages: Vec<PdfSheet>,
    /// Drawn in this order.
    pub marks: Vec<PdfMark>,
    /// Turns pages with covers into pictures, so nothing stays under a cover.
    pub erase: bool,
}
