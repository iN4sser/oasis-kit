//! Everything the interface needs to know about the tools. This crate has no
//! platform code, so the desktop engine and the WebAssembly interface share it.
pub mod quick;
pub mod symbols;
pub mod text;
mod tools;
pub mod tune;
pub mod wire;
pub use tools::{TOOLS, find};

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    #[default]
    En,
    Ar,
}

/// One text in both languages: English, then Arabic.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Tx(pub &'static str, pub &'static str);
impl Tx {
    pub const fn get(self, lang: Lang) -> &'static str {
        match lang {
            Lang::En => self.0,
            Lang::Ar => self.1,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Category {
    Download,
    Video,
    Audio,
    Image,
    Color,
    Document,
    Text,
    Everyday,
    Files,
    Phone,
    Screen,
}
impl Category {
    pub const ALL: [Category; 11] = [
        Self::Download,
        Self::Video,
        Self::Audio,
        Self::Image,
        Self::Color,
        Self::Document,
        Self::Text,
        Self::Everyday,
        Self::Files,
        Self::Phone,
        Self::Screen,
    ];
    pub const fn name(self) -> Tx {
        match self {
            Self::Download => Tx("Downloads", "التنزيل"),
            Self::Video => Tx("Video", "الفيديو"),
            Self::Audio => Tx("Audio", "الصوت"),
            Self::Image => Tx("Images", "الصور"),
            Self::Color => Tx("Colors", "الألوان"),
            Self::Document => Tx("Documents", "المستندات"),
            Self::Text => Tx("Text", "النصوص"),
            Self::Everyday => Tx("Everyday", "أدوات يومية"),
            Self::Files => Tx("Files & network", "الملفات والشبكة"),
            Self::Phone => Tx("Phone", "الجوال"),
            Self::Screen => Tx("Screen", "الشاشة"),
        }
    }
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Download => "download",
            Self::Video => "video",
            Self::Audio => "audio",
            Self::Image => "image",
            Self::Color => "color",
            Self::Document => "document",
            Self::Text => "text",
            Self::Everyday => "everyday",
            Self::Files => "files",
            Self::Phone => "phone",
            Self::Screen => "screen",
        }
    }
}

/// How a tool is shown and run.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// Takes files, makes files.
    File(&'static [&'static [&'static str]]),
    /// Takes a link, makes a file.
    Link,
    /// Text in, text out, right in the interface.
    Quick(Input),
    /// Text in, file out.
    TextFile,
    /// Has its own screen.
    Panel,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Input {
    None,
    Line,
    Area,
}

#[derive(Clone, Copy, Debug)]
pub enum Field {
    Choice {
        key: &'static str,
        label: Tx,
        options: &'static [(&'static str, Tx)],
        default: &'static str,
    },
    Number {
        key: &'static str,
        label: Tx,
        min: f64,
        max: f64,
        step: f64,
        default: f64,
        unit: &'static str,
    },
}
impl Field {
    pub const fn key(&self) -> &'static str {
        match self {
            Self::Choice { key, .. } | Self::Number { key, .. } => key,
        }
    }
    pub fn default(&self) -> String {
        match self {
            Self::Choice { default, .. } => (*default).into(),
            Self::Number { default, .. } => default.to_string(),
        }
    }
}

/// A free program or model a tool relies on.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Component {
    Ffmpeg,
    Ytdlp,
    Cutout,
    Tesseract,
    Libreoffice,
}
impl Component {
    pub const ALL: [Component; 5] =
        [Self::Ffmpeg, Self::Ytdlp, Self::Cutout, Self::Tesseract, Self::Libreoffice];
    pub const fn name(self) -> &'static str {
        match self {
            Self::Ffmpeg => "FFmpeg",
            Self::Ytdlp => "yt-dlp + Deno",
            Self::Cutout => "U²-Net",
            Self::Tesseract => "Tesseract OCR",
            Self::Libreoffice => "LibreOffice",
        }
    }
    pub const fn about(self) -> Tx {
        match self {
            Self::Ffmpeg => Tx("Video and audio tools, about 60 MB", "أدوات الفيديو والصوت، حوالي 60 م.ب"),
            Self::Ytdlp => Tx("Downloads from video sites, about 80 MB", "التنزيل من مواقع الفيديو، حوالي 80 م.ب"),
            Self::Cutout => Tx("Removes photo backgrounds on your computer, 5 MB", "إزالة خلفية الصور على جهازك، 5 م.ب"),
            Self::Tesseract => Tx("Reads text in pictures", "قراءة النص من الصور"),
            Self::Libreoffice => Tx("Turns Word, Excel and PowerPoint files into PDF", "تحويل ملفات Word وExcel وPowerPoint إلى PDF"),
        }
    }
    /// Oasis Kit can fetch these itself. The others need their own installer.
    pub const fn automatic(self) -> bool {
        matches!(self, Self::Ffmpeg | Self::Ytdlp | Self::Cutout)
    }
    pub const fn website(self) -> &'static str {
        match self {
            Self::Ffmpeg => "https://ffmpeg.org",
            Self::Ytdlp => "https://github.com/yt-dlp/yt-dlp",
            Self::Cutout => "https://github.com/danielgatis/rembg",
            Self::Tesseract => "https://tesseract-ocr.github.io/tessdoc/Installation.html",
            Self::Libreoffice => "https://www.libreoffice.org/download/download-libreoffice/",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Tool {
    pub id: &'static str,
    pub name: Tx,
    pub about: Tx,
    pub category: Category,
    pub kind: Kind,
    pub fields: &'static [Field],
    pub needs: &'static [Component],
    /// Extra words the search understands.
    pub words: &'static str,
    /// Short instructions shown next to the tool.
    pub steps: &'static [Tx],
}
impl Tool {
    pub fn defaults(&self) -> BTreeMap<String, String> {
        self.fields.iter().map(|f| (f.key().to_owned(), f.default())).collect()
    }
    /// Extensions the tool accepts. Empty when it does not take files.
    pub fn extensions(&self) -> Vec<&'static str> {
        match self.kind {
            Kind::File(groups) => groups.iter().flat_map(|g| g.iter().copied()).collect(),
            // Panels that open one file.
            _ => match self.id {
                "photo-colors" => tools::IMAGE.to_vec(),
                "pdf-edit" | "pdf-sign" => tools::PDF.to_vec(),
                _ => vec![],
            },
        }
    }
    /// Tools that turn all files into one result, in the order given.
    pub fn joins(&self) -> bool {
        matches!(self.id, "images-pdf" | "pdf-merge" | "video-merge")
    }
    /// Some tools exist only on some systems: "windows", "macos" or "linux".
    pub fn fits(&self, system: &str) -> bool {
        self.id != "optimizer" || matches!(system, "windows" | "macos")
    }
    pub fn accepts(&self, path: &str) -> bool {
        let ext = path.rsplit('.').next().unwrap_or_default().to_lowercase();
        self.extensions().contains(&ext.as_str())
    }
    pub fn matches(&self, query: &str) -> bool {
        let q = text::fold(query);
        let hay = text::fold(&format!(
            "{} {} {} {} {} {}",
            self.name.0, self.name.1, self.about.0, self.about.1, self.words, self.id
        ));
        q.split_whitespace().all(|w| hay.contains(w))
    }
    /// Lower is better: the name itself, then a word that begins this way, then the rest.
    fn rank(&self, query: &str) -> u8 {
        let q = text::fold(query);
        let q = q.trim();
        let begins = |s: &str| text::fold(s).split_whitespace().any(|w| w.starts_with(q));
        let names = [self.name.0, self.name.1];
        if names.iter().any(|n| text::fold(n).starts_with(q)) {
            0
        } else if names.iter().any(|n| begins(n)) {
            1
        } else if begins(self.about.0) || begins(self.about.1) {
            2
        } else if begins(self.words) {
            3
        } else {
            4
        }
    }
}
/// Tools for a search, the closest ones first.
pub fn search(query: &str) -> Vec<&'static Tool> {
    if query.trim().is_empty() {
        return vec![];
    }
    let mut list: Vec<_> = TOOLS.iter().filter(|t| t.matches(query)).collect();
    list.sort_by_key(|t| t.rank(query));
    list
}

/// What the interface asks the engine to do.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Job {
    pub tool: String,
    pub inputs: Vec<String>,
    pub options: BTreeMap<String, String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn search_puts_the_closest_first() {
        for (q, id) in [("VAT", "vat"), ("json", "json"), ("قص", "trim"), ("ضريبة", "vat"), ("mp3", "dl-audio"), ("screenshot", "screenshot")] {
            assert_eq!(search(q).first().map(|t| t.id), Some(id), "{q}");
        }
        assert!(search(" ").is_empty());
    }
    #[test]
    fn catalog_is_complete() {
        let mut ids = std::collections::HashSet::new();
        for t in TOOLS {
            assert!(ids.insert(t.id), "duplicate {}", t.id);
            let arabic = |s: &str| s.chars().any(|c| ('\u{0600}'..='\u{06FF}').contains(&c));
            assert!(arabic(t.name.1) && arabic(t.about.1), "{} is not translated", t.id);
            assert!(!t.steps.is_empty(), "{} has no instructions", t.id);
            assert!(t.steps.iter().all(|s| arabic(s.1) && !s.0.is_empty()), "{}", t.id);
            for f in t.fields {
                if let Field::Choice { options, default, .. } = f {
                    assert!(options.iter().any(|o| o.0 == *default), "{} {}", t.id, f.key());
                }
            }
        }
        for c in Category::ALL {
            assert!(TOOLS.iter().any(|t| t.category == c));
        }
    }
    #[test]
    fn search_works_in_both_languages() {
        let hits = |q: &str| TOOLS.iter().filter(|t| t.matches(q)).map(|t| t.id).collect::<Vec<_>>();
        assert!(hits("background").contains(&"cutout"));
        assert!(hits("خلفيه").contains(&"cutout"));
        assert!(hits("كلمة سر").contains(&"password"));
        assert!(hits("youtube").contains(&"dl-video"));
        assert!(hits("zzzz").is_empty());
    }
}
