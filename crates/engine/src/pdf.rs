//! The pages behind "Edit PDF" and "Sign PDF": showing a page, finding its
//! text, and writing the changes into a new file.
use crate::{Result, Task, document, named, picture, publish, scratch};
use base64::{Engine, engine::general_purpose::STANDARD};
use hayro::{
    PixmapSettings, RenderCache, RenderSettings,
    hayro_interpret::{
        BlendMode, ClipPath, TransformExt, Context, Device, DrawMode, DrawProps, Image, ImageDrawProps, InterpreterCache, InterpreterSettings,
        Paint, SoftMask,
        font::{Glyph, GlyphRun},
        hayro_cmap::BfString,
        interpret_page,
        kurbo::{Affine, BezPath, Point, Rect, Shape},
    },
    hayro_syntax::{Pdf, page::Page},
};
use image::{DynamicImage, RgbImage};
use lopdf::{Dictionary, Document, Object, ObjectId, Stream, dictionary};
use oasis_catalog::wire::{PdfChange, PdfFill, PdfLine, PdfMark, PdfView};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};
use unicode_normalization::UnicodeNormalization;

fn open(path: &Path) -> Result<Pdf> {
    let pdf = Pdf::new(fs::read(path).map_err(|_| "missing-file")?).map_err(|_| "pdf")?;
    if pdf.pages().is_empty() { Err("pdf".into()) } else { Ok(pdf) }
}
/// The number of pages. Also makes sure that the file can be changed later.
pub fn count(path: &Path) -> Result<usize> {
    let pages = open(path)?.pages().len();
    if document::load(path)?.get_pages().len() != pages {
        return Err("pdf".into());
    }
    Ok(pages)
}

fn draw(page: &Page, scale: f32) -> Result<RgbImage> {
    let size = page.render_dimensions();
    let scale = scale.min(8000. / size.0.max(size.1).max(1.));
    let settings = PixmapSettings { x_scale: scale, y_scale: scale, bg_color: hayro::vello_cpu::color::palette::css::WHITE };
    let map = hayro::render(page, &RenderCache::new(), &InterpreterSettings::default(), &RenderSettings::default(), &settings);
    let img = image::RgbaImage::from_raw(map.width() as u32, map.height() as u32, map.data_as_u8_slice().to_vec()).ok_or("pdf")?;
    Ok(DynamicImage::from(img).into_rgb8())
}
/// Moves a point of a page to its place after a turn to the right.
fn turned(turn: u16, (w, h): (f32, f32)) -> (Affine, (f32, f32)) {
    let (x, y) = (w as f64, h as f64);
    match turn % 360 {
        90 => (Affine::new([0., 1., -1., 0., y, 0.]), (h, w)),
        180 => (Affine::new([-1., 0., 0., -1., x, y]), (w, h)),
        270 => (Affine::new([0., -1., 1., 0., 0., x]), (h, w)),
        _ => (Affine::IDENTITY, (w, h)),
    }
}

/// A page as a picture, with its text when that is wanted.
pub fn view(path: &Path, index: usize, turn: u16, text: bool) -> Result<PdfView> {
    let pdf = open(path)?;
    let page = pdf.pages().get(index).ok_or("pages")?;
    let size = page.render_dimensions();
    let (turn_by, (width, height)) = turned(turn, size);
    let scale = (1600. / size.0.max(size.1).max(1.)).clamp(0.2, 4.);
    let img = draw(page, scale)?;
    let img = match turn % 360 {
        90 => image::imageops::rotate90(&img),
        180 => image::imageops::rotate180(&img),
        270 => image::imageops::rotate270(&img),
        _ => img,
    };
    let mut lines = vec![];
    if text {
        let mut found = Letters(vec![]);
        let place = turn_by * page.initial_transform(true).to_kurbo();
        let area = Rect::new(0., 0., width as f64, height as f64);
        let cache = InterpreterCache::new();
        let mut context = Context::new(place, area, &cache, page.xref(), InterpreterSettings::default());
        interpret_page(page, &mut context, &mut found);
        lines = join(found.0);
        lines.retain(|l| l.x + l.w > 0. && l.y + l.h > 0. && l.x < width && l.y < height);
        for l in &mut lines {
            l.paper = paper(&img, l, scale);
        }
    }
    let jpeg = STANDARD.encode(picture::jpeg(&img.into(), 90)?);
    Ok(PdfView { picture: format!("data:image/jpeg;base64,{jpeg}"), width, height, lines })
}
/// The most common color along the edge of a line of text.
fn paper(img: &RgbImage, l: &PdfLine, scale: f32) -> [u8; 3] {
    let edge = |v: f32, max: u32| ((v * scale) as i64).clamp(0, max as i64 - 1) as u32;
    let (x0, x1) = (edge(l.x - 2., img.width()), edge(l.x + l.w + 2., img.width()));
    let (y0, y1) = (edge(l.y - 1.5, img.height()), edge(l.y + l.h + 1.5, img.height()));
    let mut colors = BTreeMap::<[u8; 3], usize>::new();
    for x in x0..=x1 {
        for y in [y0, y1] {
            *colors.entry(img.get_pixel(x, y).0).or_default() += 1;
        }
    }
    colors.into_iter().max_by_key(|c| c.1).map_or([255; 3], |c| c.0)
}

/// Parts of font names, for files that do not say it.
const SERIF: [&str; 7] = ["serif", "times", "roman", "georgia", "garamond", "cambria", "naskh"];
struct Letter {
    text: String,
    /// Where the letter starts and ends on its line.
    from: f64,
    to: f64,
    base: f64,
    size: f64,
    ink: Option<Rect>,
    color: [u8; 3],
    bold: bool,
    serif: bool,
}
/// Collects the letters of a page instead of drawing them.
struct Letters(Vec<Letter>);
impl<'a> Device<'a> for Letters {
    fn draw_glyph_run(&mut self, run: &GlyphRun<'_, 'a>, props: DrawProps<'a>, _: &DrawMode) {
        let color = match &props.paint {
            Paint::Color(c) => {
                let c = c.to_rgba().to_rgba8();
                [c[0], c[1], c[2]]
            }
            Paint::Pattern(_) => [0; 3],
        };
        for g in run.glyphs() {
            let Some(text) = g.as_unicode() else { continue };
            let text = match text {
                BfString::Char(c) => c.to_string(),
                BfString::String(s) => s,
            };
            let place = props.transform * g.transform();
            let at = |x: f64, y: f64| place * Point::new(x, y);
            let (start, up) = (at(0., 0.), at(0., 1000.));
            let size = start.distance(up);
            // Only upright text can be changed on its line.
            if (up.x - start.x).abs() > size * 0.35 || up.y >= start.y || !(1. ..400.).contains(&size) {
                continue;
            }
            let (wide, ink, font) = match &**g {
                Glyph::Outline(o) => {
                    let path = o.outline();
                    let ink = (!path.is_empty()).then(|| (place * path).bounding_box());
                    (o.advance_width(), ink, o.font_data())
                }
                Glyph::Type3(t) => (t.advance_width(), None, None),
            };
            let end = at(wide.unwrap_or(500.) as f64, 0.);
            let name = font.as_ref().and_then(|f| f.postscript_name.clone()).unwrap_or_default().to_lowercase();
            self.0.push(Letter {
                text,
                from: start.x.min(end.x),
                to: start.x.max(end.x),
                base: start.y,
                size,
                ink,
                color,
                bold: name.contains("bold") || font.as_ref().is_some_and(|f| f.weight.is_some_and(|w| w >= 600)),
                serif: font.is_some_and(|f| f.is_serif) || SERIF.iter().any(|s| name.contains(s)) && !name.contains("sans"),
            });
        }
    }
    fn draw_path(&mut self, _: &BezPath, _: DrawProps<'a>, _: &DrawMode) {}
    fn push_clip_path(&mut self, _: &ClipPath) {}
    fn push_transparency_group(&mut self, _: f32, _: Option<SoftMask<'a>>, _: BlendMode, _: bool, _: bool) {}
    fn draw_image(&mut self, _: Image<'a, '_>, _: ImageDrawProps<'a>) {}
    fn pop_clip(&mut self) {}
    fn pop_transparency_group(&mut self) {}
}

fn right_to_left(c: char) -> bool {
    matches!(c, '\u{590}'..='\u{8FF}' | '\u{FB1D}'..='\u{FDFF}' | '\u{FE70}'..='\u{FEFC}') && !c.is_numeric()
}
/// Puts letters that stand next to each other together.
fn join(mut all: Vec<Letter>) -> Vec<PdfLine> {
    all.sort_by(|a, b| a.base.total_cmp(&b.base));
    let mut rows: Vec<Vec<Letter>> = vec![];
    for l in all {
        match rows.last_mut() {
            Some(r) if (l.base - r[0].base).abs() < l.size.min(r[0].size) * 0.3 => r.push(l),
            _ => rows.push(vec![l]),
        }
    }
    let mut lines = vec![];
    for mut row in rows {
        row.sort_by(|a, b| a.from.total_cmp(&b.from));
        let mut part: Vec<Letter> = vec![];
        for l in row {
            // A wide gap is another column.
            if part.last().is_some_and(|p| l.from - p.to > l.size.max(p.size) * 1.2) {
                lines.extend(line(std::mem::take(&mut part)));
            }
            part.push(l);
        }
        lines.extend(line(part));
    }
    lines
}
fn line(mut part: Vec<Letter>) -> Option<PdfLine> {
    let blank = |l: &Letter| l.text.trim().is_empty();
    while part.last().is_some_and(blank) {
        part.pop();
    }
    let skip = part.iter().take_while(|l| blank(l)).count();
    part.drain(..skip);
    let first = part.first()?;
    let area = part.iter().filter_map(|l| l.ink).reduce(|a, b| a.union(b)).unwrap_or(Rect::new(
        first.from,
        first.base - first.size * 0.75,
        part.last()?.to,
        first.base + first.size * 0.22,
    ));
    let (size, base, color, bold, serif) = (first.size, first.base, first.color, first.bold, first.serif);
    // Letters as they appear from left to right, with the spaces that were only gaps.
    let mut words: Vec<String> = vec![];
    let mut end = first.from;
    for l in part {
        if l.from - end > l.size * 0.16 && !blank(&l) && words.last().is_some_and(|w| !w.trim().is_empty()) {
            words.push(" ".into());
        }
        end = l.to;
        words.push(l.text.nfkc().collect());
    }
    Some(PdfLine {
        text: reading_order(words),
        x: area.x0 as f32,
        y: area.y0 as f32,
        w: area.width() as f32,
        h: area.height() as f32,
        base: base as f32,
        size: size as f32,
        bold,
        serif,
        color,
        paper: [255; 3],
    })
}
/// Arabic is read from the right, but numbers and Latin words inside it are not.
fn reading_order(mut letters: Vec<String>) -> String {
    let rtl = letters.iter().filter(|s| s.chars().any(right_to_left)).count();
    let ltr = letters.iter().filter(|s| s.chars().any(|c| c.is_alphabetic() && !right_to_left(c))).count();
    let backwards = |s: &String| s.chars().any(right_to_left);
    let forwards = |s: &String| s.chars().any(|c| c.is_alphanumeric() && !right_to_left(c));
    if rtl == 0 {
        return letters.concat();
    }
    let whole = rtl >= ltr;
    if whole {
        letters.reverse();
    }
    // Turn the runs that go against the line, with the spaces and signs inside them.
    let against = |s: &String| if whole { forwards(s) } else { backwards(s) };
    let along = |s: &String| if whole { backwards(s) } else { forwards(s) };
    let mut i = 0;
    while i < letters.len() {
        if !against(&letters[i]) {
            i += 1;
            continue;
        }
        let stop = (i..letters.len()).find(|&j| along(&letters[j])).unwrap_or(letters.len());
        let last = (i..stop).rev().find(|&j| against(&letters[j])).unwrap_or(i);
        letters[i..=last].reverse();
        i = last + 1;
    }
    letters.concat()
}

/// Writes the changed pages into a new file.
pub fn save(change: &PdfChange, output: &Path, task: &Task) -> Result<PathBuf> {
    let src = Path::new(&change.path);
    let pdf = open(src)?;
    let mut doc = document::load(src)?;
    let ids: Vec<ObjectId> = doc.get_pages().into_values().collect();
    if ids.len() != pdf.pages().len() || change.pages.is_empty() {
        return Err("pages".into());
    }
    let mut kept = BTreeSet::new();
    if !change.pages.iter().all(|s| s.index < ids.len() && s.turn % 90 == 0 && kept.insert(s.index)) {
        return Err("pages".into());
    }
    fs::create_dir_all(output).map_err(|_| "save")?;
    let root = doc.new_object_id();
    for (n, sheet) in change.pages.iter().enumerate() {
        task.check()?;
        let id = ids[sheet.index];
        let mut page = whole_page(&doc, id)?;
        let old = page.get(b"Rotate").ok().and_then(|r| doc.dereference(r).ok()).and_then(|r| r.1.as_i64().ok()).unwrap_or(0);
        let marks: Vec<&PdfMark> = change.marks.iter().filter(|m| m.page == sheet.index).collect();
        if !marks.is_empty() {
            let seen = &pdf.pages()[sheet.index];
            let (turn_by, _) = turned(sheet.turn, seen.render_dimensions());
            // From the page as it is seen back to the way the file counts.
            let back = (turn_by * seen.initial_transform(true).to_kurbo()).inverse();
            add_marks(&mut doc, &mut page, &marks, back)?;
        }
        page.set("Rotate", (old + sheet.turn as i64).rem_euclid(360));
        page.set("Parent", root);
        doc.objects.insert(id, page.into());
        task.progress((n + 1) as f32 / change.pages.len() as f32 * 0.7);
    }
    for (i, id) in ids.iter().enumerate() {
        if !kept.contains(&i) {
            doc.objects.remove(id);
        }
    }
    let kids: Vec<Object> = change.pages.iter().map(|s| ids[s.index].into()).collect();
    let total = kids.len() as i64;
    doc.objects.insert(root, dictionary! { "Type" => "Pages", "Kids" => kids, "Count" => total }.into());
    let erase = change.erase && change.marks.iter().any(|m| matches!(m.fill, Some((PdfFill::Cover, _))));
    let catalog = doc.catalog_mut().map_err(|_| "pdf")?;
    catalog.set("Pages", root);
    if erase {
        // It can repeat the words of the page for screen readers.
        catalog.remove(b"StructTreeRoot");
    }
    doc.prune_objects();
    if erase {
        flatten_covered(&mut doc, change, &ids, task)?;
    }
    doc.compress();
    let dir = scratch(output)?;
    let out = named(dir.path(), src, if change.signed { "signed" } else { "edited" }, "pdf");
    doc.save(&out).map_err(|_| "save")?;
    task.progress(1.);
    publish(&out, output)
}

/// A page with everything it takes from the page tree above it.
fn whole_page(doc: &Document, id: ObjectId) -> Result<Dictionary> {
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
    Ok(page)
}
/// A copy of a dictionary inside another one, also when it is only a reference.
fn inner(doc: &Document, d: &Dictionary, key: &[u8]) -> Dictionary {
    d.get(key).ok().and_then(|o| doc.dereference(o).ok()).and_then(|o| o.1.as_dict().ok()).cloned().unwrap_or_default()
}

fn add_marks(doc: &mut Document, page: &mut Dictionary, marks: &[&PdfMark], back: Affine) -> Result<()> {
    let mut resources = inner(doc, page, b"Resources");
    let mut pictures = inner(doc, &resources, b"XObject");
    let mut states = inner(doc, &resources, b"ExtGState");
    states.set("OasisCover", dictionary! { "Type" => "ExtGState", "ca" => 1, "BM" => "Normal", "SMask" => "None" });
    states.set("OasisMarker", dictionary! { "Type" => "ExtGState", "ca" => 1, "BM" => "Multiply", "SMask" => "None" });
    // The old drawing is closed off, so it cannot move or color the new one.
    let mut draw = String::from("\nQ\n");
    for (i, m) in marks.iter().enumerate() {
        if ![m.x, m.y, m.w, m.h].iter().all(|v| v.is_finite()) || m.w <= 0. || m.h <= 0. {
            continue;
        }
        let (x, y, w, h) = (m.x as f64, m.y as f64, m.w as f64, m.h as f64);
        // A unit square with its foot at the lower left becomes the box.
        let place = (back * Affine::new([w, 0., 0., -h, x, y + h])).as_coeffs().map(|v| format!("{v:.4}")).join(" ");
        if let Some((kind, c)) = m.fill {
            let state = if kind == PdfFill::Cover { "OasisCover" } else { "OasisMarker" };
            let [r, g, b] = c.map(|v| v as f32 / 255.);
            draw += &format!("q /{state} gs {place} cm {r:.4} {g:.4} {b:.4} rg 0 0 1 1 re f Q\n");
        }
        if let Some(link) = &m.picture {
            let mut name = format!("Oasis{i}");
            while pictures.has(name.as_bytes()) {
                name.push('x');
            }
            pictures.set(name.as_str(), add_picture(doc, link)?);
            draw += &format!("q /OasisCover gs {place} cm /{name} Do Q\n");
        }
    }
    resources.set("XObject", pictures);
    resources.set("ExtGState", states);
    page.set("Resources", resources);
    let mut contents: Vec<Object> = vec![doc.add_object(Stream::new(Dictionary::new(), b"q\n".to_vec())).into()];
    match page.get(b"Contents").cloned() {
        Ok(Object::Array(a)) => contents.extend(a),
        Ok(Object::Reference(id)) => match doc.get_object(id) {
            Ok(Object::Array(a)) => contents.extend(a.clone()),
            _ => contents.push(id.into()),
        },
        _ => {}
    }
    contents.push(doc.add_object(Stream::new(Dictionary::new(), draw.into_bytes())).into());
    page.set("Contents", contents);
    Ok(())
}
fn add_picture(doc: &mut Document, link: &str) -> Result<ObjectId> {
    let data = link.split_once(";base64,").ok_or("image")?.1;
    let img = image::load_from_memory(&STANDARD.decode(data).map_err(|_| "image")?).map_err(|_| "image")?;
    let (w, h) = (img.width() as i64, img.height() as i64);
    let base = dictionary! { "Type" => "XObject", "Subtype" => "Image", "Width" => w, "Height" => h, "BitsPerComponent" => 8 };
    let mut color = base.clone();
    color.set("ColorSpace", "DeviceRGB");
    if !img.color().has_alpha() {
        color.set("Filter", "DCTDecode");
        return Ok(doc.add_object(Stream::new(color, picture::jpeg(&img, 90)?)));
    }
    let img = img.into_rgba8();
    let mut mask = base;
    mask.set("ColorSpace", "DeviceGray");
    let mut mask = Stream::new(mask, img.pixels().map(|p| p[3]).collect());
    let _ = mask.compress();
    color.set("SMask", doc.add_object(mask));
    let mut color = Stream::new(color, img.pixels().flat_map(|p| [p[0], p[1], p[2]]).collect());
    let _ = color.compress();
    Ok(doc.add_object(color))
}

/// A picture ready to be placed. `clear` takes away the paper behind ink.
pub fn picture(path: &Path, clear: bool) -> Result<String> {
    let mut img = picture::open(path)?;
    if img.width().max(img.height()) > 1600 {
        img = img.resize(1600, 1600, image::imageops::FilterType::Triangle);
    }
    let mut img = img.into_rgba8();
    if !clear {
        return picture::data_link(&img.into());
    }
    if img.pixels().all(|p| p[3] == 255) {
        let light = |p: &image::Rgba<u8>| (p[0] as u32 * 3 + p[1] as u32 * 6 + p[2] as u32) / 10;
        let mut all: Vec<u32> = img.pixels().map(light).collect();
        all.sort_unstable();
        // Most of the photo is paper, also where it is a little gray.
        let paper = all[all.len() * 7 / 10] as f32;
        for p in img.pixels_mut() {
            p[3] = ((paper * 0.86 - light(p) as f32) / (paper * 0.3).max(1.) * 255.).clamp(0., 255.) as u8;
        }
    }
    // Cut away the empty space around the ink.
    let inked: Vec<(u32, u32)> = img.enumerate_pixels().filter(|p| p.2[3] > 40).map(|p| (p.0, p.1)).collect();
    let range = |v: &mut dyn Iterator<Item = u32>| v.fold((u32::MAX, 0), |(a, b), n| (a.min(n), b.max(n)));
    let (x0, x1) = range(&mut inked.iter().map(|p| p.0));
    let (y0, y1) = range(&mut inked.iter().map(|p| p.1));
    if inked.is_empty() {
        return Err("no-ink".into());
    }
    picture::data_link(&image::imageops::crop_imm(&img, x0, y0, x1 - x0 + 1, y1 - y0 + 1).to_image().into())
}

/// Replaces every page that has a cover with a picture of itself.
fn flatten_covered(doc: &mut Document, change: &PdfChange, ids: &[ObjectId], task: &Task) -> Result<()> {
    let mut bytes = vec![];
    doc.clone().save_to(&mut bytes).map_err(|_| "save")?;
    let pdf = Pdf::new(bytes).map_err(|_| "pdf")?;
    for (n, sheet) in change.pages.iter().enumerate() {
        task.check()?;
        if !change.marks.iter().any(|m| m.page == sheet.index && matches!(m.fill, Some((PdfFill::Cover, _)))) {
            continue;
        }
        let page = pdf.pages().get(n).ok_or("pdf")?;
        let (w, h) = page.render_dimensions();
        let img: DynamicImage = draw(page, 200. / 72.)?.into();
        let picture = doc.add_object(Stream::new(
            dictionary! {
                "Type" => "XObject", "Subtype" => "Image", "Width" => img.width() as i64, "Height" => img.height() as i64,
                "ColorSpace" => "DeviceRGB", "BitsPerComponent" => 8, "Filter" => "DCTDecode",
            },
            picture::jpeg(&img, 88)?,
        ));
        let content = doc.add_object(Stream::new(Dictionary::new(), format!("q {w:.3} 0 0 {h:.3} 0 0 cm /I Do Q").into_bytes()));
        let parent = doc.get_dictionary(ids[sheet.index]).and_then(|d| d.get(b"Parent")).map_err(|_| "pdf")?.clone();
        let flat = dictionary! {
            "Type" => "Page", "Parent" => parent, "Contents" => content,
            "MediaBox" => vec![0.into(), 0.into(), Object::Real(w.into()), Object::Real(h.into())],
            "Resources" => dictionary! { "XObject" => dictionary! { "I" => picture } },
        };
        doc.objects.insert(ids[sheet.index], flat.into());
        task.progress(0.7 + (n + 1) as f32 / change.pages.len() as f32 * 0.25);
    }
    doc.prune_objects();
    Ok(())
}

#[test]
fn arabic_is_read_from_the_right() {
    let seen = |s: &str| reading_order(s.chars().map(String::from).collect());
    assert_eq!(seen("hello 12"), "hello 12");
    assert_eq!(seen("ابحرم"), "مرحبا");
    // On the page: 2026 stands to the left of the word.
    assert_eq!(seen("2026 ماع"), "عام 2026");
    assert_eq!(seen("The word is ابحرم 5"), "The word is مرحبا 5");
}
