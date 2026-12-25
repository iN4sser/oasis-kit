//! PDF tools in pure Rust, text recognition through Tesseract and Office
//! files through LibreOffice.
use crate::{Options, Result, Task, components, extension, named, picture, process};
use image::DynamicImage;
use lopdf::{Dictionary, Document, Object, Stream, dictionary};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

pub(crate) fn join(id: &str, files: &[PathBuf], o: &Options, dir: &Path, task: &Task) -> Result<PathBuf> {
    let out = named(dir, &files[0], if id == "pdf-merge" { "merged" } else { "images" }, "pdf");
    let mut doc = if id == "pdf-merge" {
        merge(files, task)?
    } else {
        let a4 = o.text("page")? == "a4";
        let mut pages = Pages::new();
        for (i, f) in files.iter().enumerate() {
            task.check()?;
            pages.add(&picture::open(f)?, 88, if a4 { Size::A4 } else { Size::Dpi(96.) })?;
            task.progress((i + 1) as f32 / files.len() as f32);
        }
        pages.finish()
    };
    doc.save(&out).map_err(|_| "save")?;
    Ok(out)
}

pub(crate) fn edit(id: &str, src: &Path, o: &Options, dir: &Path, task: &Task) -> Result<Vec<PathBuf>> {
    match id {
        "office-pdf" => office(src, dir, task).map(|f| vec![f]),
        "ocr" => ocr(src, o.text("lang")?, dir, task).map(|f| vec![f]),
        "pdf-pages" => {
            let (a, b) = (o.number("from")? as u32, o.number("to")? as u32);
            let mut doc = load(src)?;
            let count = doc.get_pages().len() as u32;
            if a > b || a > count {
                return Err("pages".into());
            }
            let drop: Vec<u32> = (1..=count).filter(|n| !(a..=b).contains(n)).collect();
            doc.delete_pages(&drop);
            doc.prune_objects();
            let out = named(dir, src, &format!("pages {a}-{}", b.min(count)), "pdf");
            doc.save(&out).map_err(|_| "save")?;
            Ok(vec![out])
        }
        "pdf-images" => {
            let dpi = o.number("dpi")?;
            let mut out = vec![];
            render(src, dpi as f32, task, |i, _, img| {
                let file = named(dir, src, &format!("page {i}"), "png");
                img.to_rgb8().save(&file).map_err(|_| "save")?;
                out.push(file);
                Ok(())
            })?;
            Ok(out)
        }
        "pdf-small" => {
            let (dpi, quality) = match o.text("quality")? {
                "small" => (96., 50),
                "high" => (200., 80),
                _ => (140., 65),
            };
            let mut pages = Pages::new();
            render(src, dpi, task, |_, size, img| pages.add(&img, quality, Size::Points(size.0, size.1)))?;
            let out = named(dir, src, "smaller", "pdf");
            pages.finish().save(&out).map_err(|_| "save")?;
            let len = |p: &Path| fs::metadata(p).map(|m| m.len()).unwrap_or_default();
            if len(&out) >= len(src) { Err("bigger".into()) } else { Ok(vec![out]) }
        }
        _ => Err("tool".into()),
    }
}

pub(crate) fn load(src: &Path) -> Result<Document> {
    let doc = Document::load(src).map_err(|_| "pdf")?;
    if doc.is_encrypted() || doc.get_pages().is_empty() { Err("pdf".into()) } else { Ok(doc) }
}

/// Draws every page. The callback gets the number, the size in points and the picture.
fn render(src: &Path, dpi: f32, task: &Task, mut each: impl FnMut(usize, (f32, f32), DynamicImage) -> Result<()>) -> Result<()> {
    use hayro::{PixmapSettings, RenderCache, RenderSettings, hayro_interpret::InterpreterSettings, hayro_syntax::Pdf};
    let pdf = Pdf::new(fs::read(src).map_err(|_| "missing-file")?).map_err(|_| "pdf")?;
    let (cache, interpreter) = (RenderCache::new(), InterpreterSettings::default());
    let count = pdf.pages().len();
    for (i, page) in pdf.pages().iter().enumerate() {
        task.check()?;
        let size = page.render_dimensions();
        // Very large drawings would not fit in memory.
        let scale = (dpi / 72.).min(8000. / size.0.max(size.1).max(1.));
        let settings = PixmapSettings { x_scale: scale, y_scale: scale, bg_color: hayro::vello_cpu::color::palette::css::WHITE };
        let map = hayro::render(page, &cache, &interpreter, &RenderSettings::default(), &settings);
        let (w, h) = (map.width() as u32, map.height() as u32);
        let img = image::RgbaImage::from_raw(w, h, map.data_as_u8_slice().to_vec()).ok_or("pdf")?;
        each(i + 1, size, img.into())?;
        task.progress((i + 1) as f32 / count as f32);
    }
    if count == 0 { Err("pdf".into()) } else { Ok(()) }
}

enum Size {
    A4,
    Dpi(f32),
    Points(f32, f32),
}
/// Builds a PDF with one JPEG on each page.
struct Pages {
    doc: Document,
    root: lopdf::ObjectId,
    kids: Vec<Object>,
}
impl Pages {
    fn new() -> Self {
        let mut doc = Document::with_version("1.5");
        let root = doc.new_object_id();
        Self { doc, root, kids: vec![] }
    }
    fn add(&mut self, img: &DynamicImage, quality: u8, size: Size) -> Result<()> {
        let (w, h) = (img.width() as f32, img.height() as f32);
        let (pw, ph, m) = match size {
            Size::A4 if w > h => (842., 595., 24.),
            Size::A4 => (595., 842., 24.),
            Size::Dpi(d) => (w * 72. / d, h * 72. / d, 0.),
            Size::Points(a, b) => (a, b, 0.),
        };
        let k = ((pw - 2. * m) / w).min((ph - 2. * m) / h);
        let (iw, ih) = (w * k, h * k);
        let image = self.doc.add_object(Stream::new(
            dictionary! {
                "Type" => "XObject", "Subtype" => "Image", "Width" => img.width() as i64, "Height" => img.height() as i64,
                "ColorSpace" => "DeviceRGB", "BitsPerComponent" => 8, "Filter" => "DCTDecode",
            },
            picture::jpeg(img, quality)?,
        ));
        let draw = format!("q {iw:.3} 0 0 {ih:.3} {:.3} {:.3} cm /I Do Q", (pw - iw) / 2., (ph - ih) / 2.);
        let content = self.doc.add_object(Stream::new(Dictionary::new(), draw.into_bytes()));
        let page = self.doc.add_object(dictionary! {
            "Type" => "Page", "Parent" => self.root, "Contents" => content,
            "MediaBox" => vec![0.into(), 0.into(), Object::Real(pw.into()), Object::Real(ph.into())],
            "Resources" => dictionary! { "XObject" => dictionary! { "I" => image } },
        });
        self.kids.push(page.into());
        Ok(())
    }
    fn finish(mut self) -> Document {
        let count = self.kids.len() as i64;
        self.doc.objects.insert(self.root, dictionary! { "Type" => "Pages", "Kids" => self.kids, "Count" => count }.into());
        let catalog = self.doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => self.root });
        self.doc.trailer.set("Root", catalog);
        self.doc
    }
}

fn merge(files: &[PathBuf], task: &Task) -> Result<Document> {
    let mut out = Document::with_version("1.7");
    let root = out.new_object_id();
    let mut kids = vec![];
    let mut objects = BTreeMap::new();
    let mut next = root.0 + 1;
    for (i, f) in files.iter().enumerate() {
        task.check()?;
        let mut doc = load(f)?;
        doc.renumber_objects_with(next);
        next = doc.max_id + 1;
        for (_, id) in doc.get_pages() {
            // A page can inherit these from a parent that is left behind.
            let mut page = doc.get_dictionary(id).map_err(|_| "pdf")?.clone();
            let mut parent = page.get(b"Parent").and_then(Object::as_reference).ok();
            for _ in 0..32 {
                let Some(d) = parent.and_then(|p| doc.get_dictionary(p).ok()) else { break };
                for key in [&b"Resources"[..], b"MediaBox", b"CropBox", b"Rotate"] {
                    if !page.has(key) && let Ok(v) = d.get(key) {
                        page.set(key, v.clone());
                    }
                }
                parent = d.get(b"Parent").and_then(Object::as_reference).ok();
            }
            page.set("Parent", root);
            doc.objects.insert(id, page.into());
            kids.push(id.into());
        }
        objects.extend(doc.objects);
        task.progress((i + 1) as f32 / files.len() as f32);
    }
    out.objects.extend(objects);
    out.max_id = next;
    let count = kids.len() as i64;
    out.objects.insert(root, dictionary! { "Type" => "Pages", "Kids" => kids, "Count" => count }.into());
    let catalog = out.add_object(dictionary! { "Type" => "Catalog", "Pages" => root });
    out.trailer.set("Root", catalog);
    // Drops the old catalogs and page trees.
    out.prune_objects();
    Ok(out)
}

fn office(src: &Path, dir: &Path, task: &Task) -> Result<PathBuf> {
    // A profile of its own works even while LibreOffice is open.
    let profile = tempfile::tempdir().map_err(|_| "save")?;
    let path = profile.path().to_string_lossy().replace('\\', "/");
    let mut c = process::command(components::program("soffice").ok_or("need-libreoffice")?);
    c.arg(format!("-env:UserInstallation=file://{}{path}", if path.starts_with('/') { "" } else { "/" }));
    c.args(["--headless", "--norestore", "--convert-to", "pdf", "--outdir"]).arg(dir).arg(src);
    process::run(c, dir, task, |_| {}).map_err(|e| if e == "cancelled" { e } else { "convert".into() })?;
    fs::read_dir(dir)
        .map_err(|_| "convert")?
        .flatten()
        .map(|e| e.path())
        .find(|p| extension(p) == "pdf")
        .ok_or_else(|| "convert".into())
}

fn ocr(src: &Path, lang: &str, dir: &Path, task: &Task) -> Result<PathBuf> {
    let mut text = String::new();
    if extension(src) == "pdf" {
        render(src, 300., task, |_, _, img| {
            let file = dir.join("page.png");
            img.to_luma8().save(&file).map_err(|_| "save")?;
            text += &read(&file, lang, dir, task)?.0;
            text.push('\n');
            Ok(())
        })?;
    } else {
        let file = dir.join("page.png");
        let img = picture::open(src)?;
        let mut best = i64::MIN;
        // Small letters read better enlarged and large ones do not, so try both and keep the surer one.
        for scale in if img.width().max(img.height()) < 2000 { &[1, 2][..] } else { &[1] } {
            let sized = if *scale > 1 {
                img.resize(img.width() * scale, img.height() * scale, image::imageops::FilterType::CatmullRom)
            } else {
                img.clone()
            };
            DynamicImage::from(picture::flatten(&sized)).to_luma8().save(&file).map_err(|_| "save")?;
            let (found, sure) = read(&file, lang, dir, task)?;
            if sure > best {
                (text, best) = (found, sure);
            }
        }
    }
    if text.trim().is_empty() {
        return Err("no-text".into());
    }
    let out = named(dir, src, "text", "txt");
    fs::write(&out, text.trim()).map_err(|_| "save")?;
    Ok(out)
}
/// The text, and how sure Tesseract is of all its letters together.
fn read(file: &Path, lang: &str, dir: &Path, task: &Task) -> Result<(String, i64)> {
    let mut c = process::command(components::program("tesseract").ok_or("need-tesseract")?);
    c.arg(file).args(["result", "-l", lang, "txt", "tsv"]);
    process::run(c, dir, task, |_| {}).map_err(|e| {
        if e == "cancelled" {
            e
        } else if e.contains("loading language") || e.contains("languages") {
            "ocr-language".into()
        } else {
            "convert".to_owned()
        }
    })?;
    let text = fs::read_to_string(dir.join("result.txt")).map_err(|_| "no-text")?;
    let table = fs::read_to_string(dir.join("result.tsv")).unwrap_or_default();
    let sure = table
        .lines()
        .skip(1)
        .filter_map(|l| {
            let mut cells = l.split('\t').skip(10);
            let sure: f64 = cells.next()?.parse().ok()?;
            Some((sure as i64 - 50) * cells.next()?.trim().chars().count() as i64)
        })
        .sum();
    Ok((text, sure))
}
