//! "Edit PDF" and "Sign PDF". Both show one page at a time and let the person
//! place things on it. Positions are in points from the top left of the page.
use crate::{api::*, args, parts::*};
use leptos::{html, prelude::*};
use leptos::prelude::Update;
use oasis_catalog::{quick, wire::*};
use wasm_bindgen::{JsCast, JsValue};

const INK: [&str; 4] = ["#101418", "#1B3FAE", "#C62828", "#1E7D3C"];
const MARKER: [&str; 4] = ["#FFF06A", "#A8F0B4", "#FFC2DD", "#B9DEFF"];
const PAPER: [&str; 2] = ["#FFFFFF", "#000000"];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Hand {
    Move,
    Change,
    Text,
    Date,
    Cover,
    Highlight,
    Draw,
    /// A signature or a picture that waits for its place.
    Stamp,
}
#[derive(Clone, PartialEq, Debug)]
struct Words {
    text: String,
    size: f32,
    color: String,
    bold: bool,
    font: &'static str,
}
type Strokes = Vec<Vec<(f32, f32)>>;
#[derive(Clone, PartialEq, Debug)]
enum What {
    Words(Words),
    Fill(PdfFill, String),
    /// Points from 0 to 1 inside the box, the color and the width of the pen.
    Ink(Strokes, String, f32),
    Picture,
}
#[derive(Clone, PartialEq, Debug)]
struct Mark {
    id: u32,
    page: usize,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    what: What,
    picture: Option<String>,
    /// How far a text was turned with its page.
    turn: u16,
}
#[derive(Clone, PartialEq, Default)]
struct Work {
    pages: Vec<PdfSheet>,
    marks: Vec<Mark>,
}
#[derive(Clone, PartialEq)]
enum Drag {
    Move(Mark, f32, f32),
    Resize(Mark, f32, f32),
    Fill(u32, f32, f32),
    Ink,
}

// Pictures of text and ink. The browser shapes Arabic and joins its letters.

fn canvas(w: f32, h: f32, scale: f32) -> Option<(web_sys::HtmlCanvasElement, web_sys::CanvasRenderingContext2d)> {
    let c: web_sys::HtmlCanvasElement = document().create_element("canvas").ok()?.dyn_into().ok()?;
    c.set_width((w * scale).ceil().max(1.) as u32);
    c.set_height((h * scale).ceil().max(1.) as u32);
    let x: web_sys::CanvasRenderingContext2d = c.get_context("2d").ok()??.dyn_into().ok()?;
    x.scale(scale as f64, scale as f64).ok()?;
    Some((c, x))
}
fn right_to_left(text: &str) -> bool {
    text.chars().find(|c| c.is_alphabetic()).is_some_and(|c| matches!(c, '\u{590}'..='\u{8FF}' | '\u{FB1D}'..='\u{FDFF}' | '\u{FE70}'..='\u{FEFC}'))
}
fn font(w: &Words, size: f32) -> String {
    let family = match w.font {
        "serif" => "'Times New Roman',Times,Plex,serif",
        "sign" => "Sign,Plex,cursive",
        _ => "Plex,sans-serif",
    };
    format!("{} {size}px {family}", if w.bold { 700 } else { 400 })
}
/// Fonts load only when something uses them, and a canvas does not wait.
async fn font_ready(w: &Words) {
    let fonts = js_sys::Reflect::get(&document(), &"fonts".into()).unwrap_or_default();
    let Ok(load) = js_sys::Reflect::get(&fonts, &"load".into()).and_then(|f| f.dyn_into::<js_sys::Function>()) else { return };
    if let Ok(p) = load.call2(&fonts, &font(w, 20.).into(), &w.text.as_str().into()) {
        let _ = wasm_bindgen_futures::JsFuture::from(js_sys::Promise::resolve(&p)).await;
    }
}
/// The picture and its size. The first line stands `size` points below the top.
fn draw_words(w: &Words) -> Option<(String, f32, f32)> {
    if w.text.trim().is_empty() {
        return None;
    }
    let (_, probe) = canvas(1., 1., 1.)?;
    probe.set_font(&font(w, w.size));
    let lines: Vec<&str> = w.text.lines().collect();
    // Handwriting reaches further out than print does.
    let pad = if w.font == "sign" { w.size * 0.35 } else { 1. };
    let wide = lines.iter().filter_map(|l| probe.measure_text(l).ok()).map(|m| m.width() as f32).fold(1., f32::max) + pad * 2.;
    let tall = w.size * (1.4 + 1.3 * (lines.len() - 1) as f32);
    let scale = (4000. / wide.max(tall)).min(if w.size < 60. { 5. } else { 3. });
    let (c, x) = canvas(wide, tall, scale)?;
    let rtl = right_to_left(&w.text);
    let _ = js_sys::Reflect::set(&x, &"direction".into(), &JsValue::from(if rtl { "rtl" } else { "ltr" }));
    x.set_font(&font(w, w.size));
    x.set_text_align(if rtl { "right" } else { "left" });
    x.set_fill_style_str(&w.color);
    for (i, l) in lines.iter().enumerate() {
        let _ = x.fill_text(l, if rtl { wide - pad } else { pad } as f64, (w.size * (1. + 1.3 * i as f32)) as f64);
    }
    Some((c.to_data_url().ok()?, wide, tall))
}
/// A smooth line through the points, as an SVG path.
fn path(points: &[(f32, f32)], w: f32, h: f32) -> String {
    let p: Vec<_> = points.iter().map(|(x, y)| (x * w, y * h)).collect();
    let Some(first) = p.first() else { return String::new() };
    let mut d = format!("M{:.2} {:.2}", first.0, first.1);
    for v in p.windows(2) {
        d += &format!("Q{:.2} {:.2} {:.2} {:.2}", v[0].0, v[0].1, (v[0].0 + v[1].0) / 2., (v[0].1 + v[1].1) / 2.);
    }
    let last = p.last().unwrap();
    // A dot needs some length to be seen.
    d + &format!("L{:.2} {:.2}", last.0 + 0.01, last.1)
}
fn draw_ink(strokes: &Strokes, color: &str, pen: f32, w: f32, h: f32) -> Option<String> {
    let (c, x) = canvas(w, h, (3000. / w.max(h)).min(5.))?;
    x.set_stroke_style_str(color);
    x.set_line_width(pen as f64);
    x.set_line_cap("round");
    x.set_line_join("round");
    for s in strokes {
        let p: Vec<_> = s.iter().map(|(a, b)| ((a * w) as f64, (b * h) as f64)).collect();
        let (first, last) = (p.first()?, p.last()?);
        x.begin_path();
        x.move_to(first.0, first.1);
        for v in p.windows(2) {
            x.quadratic_curve_to(v[0].0, v[0].1, (v[0].0 + v[1].0) / 2., (v[0].1 + v[1].1) / 2.);
        }
        x.line_to(last.0 + 0.01, last.1);
        x.stroke();
    }
    c.to_data_url().ok()
}
/// Fits a box around strokes. Gives the box and the points inside it.
fn fit(strokes: &Strokes, pen: f32) -> Option<([f32; 4], Strokes)> {
    let all = || strokes.iter().flatten();
    let (x0, y0) = all().fold((f32::MAX, f32::MAX), |a, p| (a.0.min(p.0), a.1.min(p.1)));
    let (x1, y1) = all().fold((f32::MIN, f32::MIN), |a, p| (a.0.max(p.0), a.1.max(p.1)));
    all().next()?;
    let (x, y, w, h) = (x0 - pen, y0 - pen, x1 - x0 + pen * 2., y1 - y0 + pen * 2.);
    Some(([x, y, w, h], strokes.iter().map(|s| s.iter().map(|p| ((p.0 - x) / w, (p.1 - y) / h)).collect()).collect()))
}
/// Where the pointer is inside an element, from 0 to 1.
fn inside(e: &web_sys::Element, p: &web_sys::PointerEvent) -> (f32, f32) {
    let r = e.get_bounding_client_rect();
    let at = |v: f64, from: f64, len: f64| ((v - from) / len.max(1.)).clamp(0., 1.) as f32;
    (at(p.client_x() as f64, r.left(), r.width()), at(p.client_y() as f64, r.top(), r.height()))
}
/// Loads a picture. Gives it with its size.
async fn open_picture(link: &str) -> Option<(web_sys::HtmlImageElement, f32, f32)> {
    let img = document().create_element("img").ok()?;
    let _ = img.set_attribute("src", link);
    let size = |k: &str| js_sys::Reflect::get(&img, &k.into()).ok().and_then(|v| v.as_f64()).unwrap_or(0.) as f32;
    for _ in 0..100 {
        if size("naturalWidth") > 0. {
            break;
        }
        wait(20).await;
    }
    let (w, h) = (size("naturalWidth"), size("naturalHeight"));
    (w > 0. && h > 0.).then_some((img.dyn_into().ok()?, w, h))
}
/// The same picture turned to the right.
async fn turn_picture(link: String, turn: u16) -> Option<String> {
    if turn == 0 {
        return Some(link);
    }
    let (img, w, h) = open_picture(&link).await?;
    let (cw, ch) = if turn == 180 { (w, h) } else { (h, w) };
    let (c, x) = canvas(cw, ch, 1.)?;
    x.translate(cw as f64 / 2., ch as f64 / 2.).ok()?;
    x.rotate((turn as f64).to_radians()).ok()?;
    x.draw_image_with_html_image_element(&img, w as f64 / -2., h as f64 / -2.).ok()?;
    c.to_data_url().ok()
}

/// Everything the page and its bar share.
#[derive(Clone, Copy)]
struct Desk {
    work: RwSignal<Work>,
    past: RwSignal<Vec<Work>>,
    /// The text that the newest step in `past` belongs to, so typing is one step.
    typing: RwSignal<Option<u32>>,
    at: RwSignal<usize>,
    hand: RwSignal<Hand>,
    chosen: RwSignal<Option<u32>>,
    next: RwSignal<u32>,
    ink: RwSignal<String>,
    marker: RwSignal<String>,
    cover: RwSignal<String>,
    pen: RwSignal<f32>,
    stamp: RwSignal<Option<(String, f32)>>,
}
impl Desk {
    fn remember(self) {
        self.past.update(|p| {
            p.push(self.work.get_untracked());
            if p.len() > 60 {
                p.remove(0);
            }
        });
        self.typing.set(None);
    }
    fn undo(self) {
        if let Some(w) = self.past.try_update(|p| p.pop()).flatten() {
            self.chosen.set(None);
            self.typing.set(None);
            self.at.update(|a| *a = (*a).min(w.pages.len() - 1));
            self.work.set(w);
        }
    }
    fn sheet(self) -> Option<PdfSheet> {
        self.work.with(|w| w.pages.get(self.at.get()).copied())
    }
    fn add(self, what: What, [x, y, w, h]: [f32; 4], picture: Option<String>) -> u32 {
        let id = self.next.get_untracked();
        self.next.set(id + 1);
        let page = untrack(|| self.sheet()).map_or(0, |s| s.index);
        self.work.update(|v| v.marks.push(Mark { id, page, x, y, w, h, what, picture, turn: 0 }));
        id
    }
    fn edit(self, id: u32, f: impl FnOnce(&mut Mark)) {
        self.work.update(|w| if let Some(m) = w.marks.iter_mut().find(|m| m.id == id) { f(m) });
    }
    fn get(self, id: u32) -> Option<Mark> {
        self.work.with(|w| w.marks.iter().find(|m| m.id == id).cloned())
    }
    fn remove(self) {
        if let Some(id) = self.chosen.get_untracked() {
            self.remember();
            self.chosen.set(None);
            self.work.update(|w| w.marks.retain(|m| m.id != id));
        }
    }
    /// Draws a text again after it changed. Arabic grows to the left.
    fn paint(self, id: u32) {
        spawn(async move {
            let words = move || self.work.with_untracked(|w| w.marks.iter().find(|m| m.id == id).and_then(|m| match &m.what { What::Words(w) => Some(w.clone()), _ => None }));
            let Some(w) = words() else { return };
            // Fast typing is drawn once, when it pauses for a moment.
            if self.typing.get_untracked() == Some(id) { wait(70).await }
            font_ready(&w).await;
            // Newer letters have their own turn.
            if words().as_ref() != Some(&w) { return }
            let turn = self.work.with_untracked(|w| w.marks.iter().find(|m| m.id == id).map_or(0, |m| m.turn));
            let (picture, wide, tall) = match draw_words(&w) {
                Some((link, wide, tall)) => (turn_picture(link, turn).await, wide, tall),
                None => (None, w.size * 2., w.size * 1.4),
            };
            self.edit(id, |m| if m.turn == turn {
                let (wide, tall) = if turn % 180 == 0 { (wide, tall) } else { (tall, wide) };
                // The first letter stays where it is.
                let rtl = right_to_left(&w.text);
                if turn == 180 && !rtl || turn == 0 && rtl || turn == 90 { m.x += m.w - wide }
                if turn == 270 && !rtl || turn == 90 && rtl || turn == 180 { m.y += m.h - tall }
                (m.w, m.h) = (wide, tall);
                m.picture = picture;
            });
        });
    }
    fn write(self, w: Words, x: f32, base: f32, right: Option<f32>) {
        let rtl = right_to_left(&w.text);
        let place = [right.filter(|_| rtl).unwrap_or(x), base - w.size, 0., w.size * 1.4];
        let id = self.add(What::Words(w), place, None);
        self.chosen.set(Some(id));
        self.hand.set(Hand::Move);
        self.paint(id);
    }
    /// Turns the open page a quarter and moves what is on it along.
    fn turn(self, right: bool, width: f32, height: f32) {
        self.remember();
        let i = self.at.get_untracked();
        let by = if right { 90 } else { 270 };
        let mut later = vec![];
        self.work.update(|w| {
            let Some(s) = w.pages.get_mut(i) else { return };
            s.turn = (s.turn + by) % 360;
            for m in w.marks.iter_mut().filter(|m| m.page == s.index) {
                let (x, y) = if right { (height - m.y - m.h, m.x) } else { (m.y, width - m.x - m.w) };
                (m.x, m.y, m.w, m.h) = (x, y, m.h, m.w);
                match &mut m.what {
                    What::Fill(..) => continue,
                    What::Ink(strokes, ..) => strokes.iter_mut().flatten().for_each(|p| *p = if right { (1. - p.1, p.0) } else { (p.1, 1. - p.0) }),
                    _ => m.turn = (m.turn + by) % 360,
                }
                later.extend(m.picture.take().map(|p| (m.id, m.turn, p)));
            }
        });
        for (id, turn, picture) in later {
            spawn(async move {
                let picture = turn_picture(picture, by).await;
                self.edit(id, |m| if m.turn == turn && m.picture.is_none() { m.picture = picture });
            });
        }
    }
}

#[component]
pub fn Desk(signing: bool) -> impl IntoView {
    let c = ctx();
    let path = RwSignal::new(String::new());
    let view = RwSignal::<Option<PdfView>>::new(None);
    let shape = RwSignal::new((595f32, 842f32));
    let results = RwSignal::<Vec<String>>::default();
    let signature = RwSignal::new(false);
    let erase = RwSignal::new(false);
    let drag = RwSignal::<Option<Drag>>::new(None);
    let live = RwSignal::<Vec<(f32, f32)>>::default();
    let sheet_ref = NodeRef::<html::Div>::new();
    let d = Desk {
        work: RwSignal::default(), past: RwSignal::default(), typing: RwSignal::new(None), at: RwSignal::new(0), hand: RwSignal::new(Hand::Move), chosen: RwSignal::new(None),
        next: RwSignal::new(0), ink: RwSignal::new(INK[0].into()), marker: RwSignal::new(MARKER[0].into()), cover: RwSignal::new(PAPER[0].into()), pen: RwSignal::new(2.), stamp: RwSignal::new(None),
    };
    let load = move |p: String| spawn(async move {
        if let Some(n) = c.check(call::<usize>("pdf_open", args! { path: p.clone() }).await) {
            d.at.set(0);
            d.chosen.set(None);
            d.past.set(vec![]);
            d.hand.set(Hand::Move);
            erase.set(false);
            results.set(vec![]);
            view.set(None);
            d.work.set(Work { pages: (0..n).map(|index| PdfSheet { index, turn: 0 }).collect(), marks: vec![] });
            path.set(p);
        }
    });
    Effect::new(move || if let Some(f) = c.dropped.get().first().cloned() {
        c.dropped.set(vec![]);
        if f.to_lowercase().ends_with(".pdf") { load(f) } else { c.fail("type") }
    });
    let pick = move |_| spawn(async move {
        let tool = if signing { "pdf-sign" } else { "pdf-edit" };
        if let Some(f) = c.check(call::<Vec<String>>("pick_files", args! { tool: tool, many: false }).await).and_then(|f| f.into_iter().next()) { load(f) }
    });
    let open = Memo::new(move |_| (path.get(), d.sheet()));
    Effect::new(move || {
        let now = open.get();
        let (p, Some(s)) = now.clone() else { return };
        view.set(None);
        d.chosen.set(None);
        spawn(async move {
            let got = call::<PdfView>("pdf_view", args! { path: p, index: s.index, turn: s.turn, text: !signing }).await;
            // The person may have gone on to another page.
            if open.try_get_untracked() != Some(now) { return }
            if let Some(v) = c.check(got) { shape.set((v.width, v.height)); view.set(Some(v)) }
        });
    });

    // Working on the page.
    let point = move |e: &web_sys::PointerEvent| {
        let (w, h) = shape.get_untracked();
        sheet_ref.get_untracked().map(|s| inside(&s, e)).map(|(x, y)| (x * w, y * h)).unwrap_or_default()
    };
    let hold = move |e: &web_sys::PointerEvent| if let Some(s) = sheet_ref.get_untracked() {
        e.prevent_default();
        // The page must stay where it is under the pointer.
        let calm = web_sys::FocusOptions::new();
        calm.set_prevent_scroll(true);
        let _ = s.focus_with_options(&calm);
        let _ = s.set_pointer_capture(e.pointer_id());
    };
    let down = move |e: web_sys::PointerEvent| {
        if e.button() != 0 || view.with_untracked(|v| v.is_none()) || drag.with_untracked(|d| d.is_some()) { return }
        hold(&e);
        let (x, y) = point(&e);
        let words = |text: String| Words { text, size: 14., color: d.ink.get_untracked(), bold: false, font: "sans" };
        match d.hand.get_untracked() {
            Hand::Move | Hand::Change => d.chosen.set(None),
            Hand::Text => { d.remember(); d.write(words(String::new()), x, y + 5., None) }
            Hand::Date => {
                d.remember();
                let now = js_sys::Date::new_0();
                d.write(words(format!("{:02}/{:02}/{}", now.get_date(), now.get_month() + 1, now.get_full_year())), x, y + 5., None);
            }
            Hand::Cover | Hand::Highlight => {
                let (kind, color) = if d.hand.get_untracked() == Hand::Cover { (PdfFill::Cover, d.cover) } else { (PdfFill::Highlight, d.marker) };
                d.remember();
                let id = d.add(What::Fill(kind, color.get_untracked()), [x, y, 0., 0.], None);
                drag.set(Some(Drag::Fill(id, x, y)));
            }
            Hand::Draw => { live.set(vec![(x, y)]); drag.set(Some(Drag::Ink)) }
            Hand::Stamp => if let Some((link, shape)) = d.stamp.get_untracked() {
                d.remember();
                let (w, _) = untrack(|| view.with(|v| v.as_ref().map(|v| (v.width, v.height)))).unwrap_or((595., 842.));
                // A wide signature is wider than a round stamp.
                let wide = (w * 0.28).min(w * 0.13 * shape.max(0.4)).max(30.);
                let id = d.add(What::Picture, [x - wide / 2., y - wide / shape / 2., wide, wide / shape], Some(link));
                d.chosen.set(Some(id));
                d.hand.set(Hand::Move);
            },
        }
    };
    let motion = move |e: web_sys::PointerEvent| {
        let Some(g) = drag.get_untracked() else { return };
        let (x, y) = point(&e);
        let (pw, ph) = shape.get_untracked();
        match g {
            Drag::Move(m, sx, sy) => d.edit(m.id, |n| {
                // A part always stays on the page, so nothing gets lost.
                n.x = (m.x + x - sx).clamp(8. - m.w, pw - 8.);
                n.y = (m.y + y - sy).clamp(8. - m.h, ph - 8.);
            }),
            Drag::Resize(m, sx, sy) => {
                let free = matches!(m.what, What::Fill(..));
                let by = ((m.w + x - sx) / m.w).max((m.h + y - sy) / m.h).max(10. / m.w.max(m.h)).min(20.);
                d.edit(m.id, |n| if free {
                    (n.w, n.h) = ((m.w + x - sx).max(3.), (m.h + y - sy).max(3.));
                } else {
                    (n.w, n.h) = (m.w * by, m.h * by);
                    match (&mut n.what, &m.what) {
                        (What::Words(a), What::Words(b)) => a.size = (b.size * by).clamp(4., 300.),
                        (What::Ink(_, _, a), What::Ink(_, _, b)) => *a = b * by,
                        _ => {}
                    }
                });
            }
            Drag::Fill(id, sx, sy) => d.edit(id, |n| (n.x, n.y, n.w, n.h) = (x.min(sx), y.min(sy), (x - sx).abs(), (y - sy).abs())),
            Drag::Ink => live.update(|l| if l.last().is_none_or(|p| (p.0 - x).hypot(p.1 - y) > 0.6) { l.push((x, y)) }),
        }
    };
    let up = move |_: web_sys::PointerEvent| {
        let Some(g) = drag.get_untracked() else { return };
        drag.set(None);
        match g {
            Drag::Resize(m, ..) => match m.what {
                What::Words(_) => d.paint(m.id),
                What::Ink(..) => d.edit(m.id, |n| if let What::Ink(s, color, pen) = &n.what { n.picture = draw_ink(s, color, *pen, n.w, n.h) }),
                _ => {}
            },
            Drag::Fill(id, ..) => {
                // A click without a drag is not a box.
                if untrack(|| d.get(id)).is_some_and(|m| m.w < 3. || m.h < 3.) { d.undo() } else { d.chosen.set(Some(id)) }
            }
            Drag::Ink => {
                let (color, pen) = (d.ink.get_untracked(), d.pen.get_untracked());
                if let Some((place, strokes)) = fit(&vec![live.get_untracked()], pen) {
                    d.remember();
                    let picture = draw_ink(&strokes, &color, pen, place[2], place[3]);
                    d.add(What::Ink(strokes, color, pen), place, picture);
                }
                live.set(vec![]);
            }
            Drag::Move(m, ..) => {
                // A click that moved nothing is not a step to undo.
                if untrack(|| d.get(m.id)).as_ref() == Some(&m) { d.past.update(|p| { p.pop(); }) }
            }
        }
    };
    let keys = move |e: web_sys::KeyboardEvent| {
        if e.key().eq_ignore_ascii_case("z") && (e.ctrl_key() || e.meta_key()) { e.prevent_default(); return d.undo() }
        let Some(id) = d.chosen.get_untracked() else { return };
        let step = if e.shift_key() { 10. } else { 1. };
        let (x, y) = match e.key().as_str() {
            "Delete" | "Backspace" => { e.prevent_default(); return d.remove() }
            "Escape" => return d.chosen.set(None),
            "ArrowLeft" => (-step, 0.), "ArrowRight" => (step, 0.), "ArrowUp" => (0., -step), "ArrowDown" => (0., step),
            _ => return,
        };
        e.prevent_default();
        d.remember();
        d.edit(id, |m| { m.x += x; m.y += y });
    };
    let grab = move |id: u32, resize: bool| move |e: web_sys::PointerEvent| {
        if d.hand.get_untracked() != Hand::Move || e.button() != 0 { return }
        e.stop_propagation();
        hold(&e);
        let Some(m) = untrack(|| d.get(id)) else { return };
        let (x, y) = point(&e);
        d.remember();
        d.chosen.set(Some(id));
        drag.set(Some(if resize { Drag::Resize(m, x, y) } else { Drag::Move(m, x, y) }));
    };
    let change_line = move |l: PdfLine| {
        d.remember();
        let color = quick::hex(l.paper);
        d.add(What::Fill(PdfFill::Cover, color), [l.x - 1., l.y - 1., l.w + 2., l.h + 2.], None);
        let w = Words { text: l.text, size: (l.size * 10.).round() / 10., color: quick::hex(l.color), bold: l.bold, font: if l.serif { "serif" } else { "sans" } };
        d.write(w, l.x - 1., l.base, Some(l.x + l.w + 1.));
    };
    let index = Memo::new(move |_| d.sheet().map(|s| s.index));
    let here = move || d.work.with(|w| w.marks.iter().filter(|m| Some(m.page) == index.get()).map(|m| m.id).collect::<Vec<_>>());
    let lines = move || {
        if d.hand.get() != Hand::Change { return vec![] }
        let covered = d.work.with(|w| w.marks.iter().filter(|m| Some(m.page) == index.get() && matches!(m.what, What::Fill(PdfFill::Cover, _))).map(|m| (m.x, m.y, m.w, m.h)).collect::<Vec<_>>());
        view.get().map(|v| v.lines).unwrap_or_default().into_iter().filter(|l| {
            let (x, y) = (l.x + l.w / 2., l.y + l.h / 2.);
            !covered.iter().any(|m| (m.0..m.0 + m.2).contains(&x) && (m.1..m.1 + m.3).contains(&y))
        }).collect()
    };
    let covers = Memo::new(move |_| d.work.with(|w| w.marks.iter().any(|m| matches!(m.what, What::Fill(PdfFill::Cover, _)))));
    let changed = Memo::new(move |_| d.work.with(|w| !w.marks.is_empty() || w.pages.iter().any(|p| p.turn != 0)) || !d.past.with(|p| p.is_empty()));
    let save = move |_| {
        let w = d.work.get_untracked();
        let marks = w.marks.into_iter().filter(|m| m.w > 0. && m.h > 0.).map(|m| PdfMark {
            page: m.page, x: m.x, y: m.y, w: m.w, h: m.h, picture: m.picture,
            fill: match m.what { What::Fill(kind, color) => Some((kind, quick::parse_color(&color).unwrap_or([255; 3]))), _ => None },
        }).collect();
        let change = PdfChange { path: path.get_untracked(), signed: signing, pages: w.pages, marks, erase: erase.get_untracked() };
        spawn(async move {
            if let Some(f) = c.track::<String>("pdf", "pdf_save", args! { change: change }).await {
                if results.try_update(|r| r.insert(0, f)).is_some() { c.say(c.t("Saved as a new file", "تم الحفظ في ملف جديد")) }
            }
        });
    };
    let use_stamp = Callback::new(move |link: String| {
        signature.set(false);
        spawn(async move {
            let (w, h) = open_picture(&link).await.map_or((1., 1.), |p| (p.1, p.2));
            d.stamp.set(Some((link, w / h)));
            d.chosen.set(None);
            d.hand.set(Hand::Stamp);
        });
    });
    let add_picture = move |_| spawn(async move {
        let Some(f) = c.check(call::<Vec<String>>("pick_files", args! { tool: "picture", many: false }).await).and_then(|f| f.into_iter().next()) else { return };
        if let Some(link) = c.check(call::<String>("pdf_picture", args! { path: f, clear: false }).await) { use_stamp.run(link) }
    });
    let tool = move |hand: Hand, icon: &'static str, en: &'static str, ar: &'static str| view! {
        <button class:on=move || d.hand.get() == hand aria-pressed=move || (d.hand.get() == hand).to_string()
            on:click=move |_| { d.chosen.set(None); d.hand.update(|h| *h = if *h == hand { Hand::Move } else { hand }) }><Icon name=icon/>{move || c.t(en, ar)}</button>
    };
    let hint = move || match d.hand.get() {
        Hand::Move if d.chosen.get().is_some() => "",
        Hand::Move if signing => c.t("Add your signature, then place it on the page.", "أضف توقيعك ثم ضعه على الصفحة."),
        Hand::Move => c.t("Pick a tool, or click something you added.", "اختر أداة، أو اضغط على شيء أضفته."),
        Hand::Change if view.get().is_some_and(|v| v.lines.is_empty()) => c.t("No text was found on this page. It may be a scan. Cover it and add new text instead.", "لا يوجد نص في هذه الصفحة، وقد تكون صورة ممسوحة. غطِّ النص القديم وأضف نصًا جديدًا."),
        Hand::Change => c.t("Click the line you want to change.", "اضغط على السطر الذي تريد تغييره."),
        Hand::Text | Hand::Date => c.t("Click where the text goes.", "اضغط على مكان النص."),
        Hand::Cover => c.t("Drag a box over what you want to hide.", "ارسم مربعًا فوق ما تريد إخفاءه."),
        Hand::Highlight => c.t("Drag over what you want to highlight.", "اسحب فوق ما تريد تظليله."),
        Hand::Draw => c.t("Draw on the page.", "ارسم على الصفحة."),
        Hand::Stamp => c.t("Click the page to place it.", "اضغط على الصفحة لوضعه."),
    };
    let last = move || d.work.with(|w| w.pages.len());
    let at_end = move || d.at.get() + 1 >= last();
    let shift = move |to: isize| {
        let (i, j) = (d.at.get_untracked(), d.at.get_untracked().wrapping_add_signed(to));
        d.remember();
        d.work.update(|w| w.pages.swap(i, j));
        d.at.set(j);
    };
    let delete_page = move |_| {
        d.remember();
        let i = d.at.get_untracked();
        d.work.update(|w| { let gone = w.pages.remove(i).index; w.marks.retain(|m| m.page != gone) });
        d.at.set(i.min(d.work.with_untracked(|w| w.pages.len() - 1)));
    };
    let spin = move |right: bool| { let (w, h) = shape.get_untracked(); d.turn(right, w, h) };
    let wide_page = move || { let (w, h) = shape.get(); w > h };
    let busy = move || view.with(|v| v.is_none());
    view! {
        <Show when=move || !path.get().is_empty() fallback=move || view! {
            <button class="dropzone small" on:click=pick><span class="water"></span><b>{move || c.t("Open a PDF", "فتح ملف PDF")}</b><span class="hint">{move || c.t("or drop it here", "أو أفلته هنا")}</span></button>
        }>
            <div class="kit"><Icon name="file"/><span class="name" dir="auto">{move || file_name(&path.get())}</span><button on:click=pick>{move || c.t("Another PDF", "ملف آخر")}</button></div>
            <div class="pdf-bar">
                <div class="kit" role="toolbar">
                    {signing.then(|| view! { <button class:primary=move || d.hand.get() != Hand::Stamp class:on=move || d.hand.get() == Hand::Stamp on:click=move |_| signature.set(true)><Icon name="p-sign"/>{move || c.t("Signature", "التوقيع")}</button> })}
                    {(!signing).then(|| tool(Hand::Move, "p-move", "Move", "تحريك"))}
                    {(!signing).then(|| tool(Hand::Change, "p-change", "Change text", "تغيير النص"))}
                    {tool(Hand::Text, "p-text", "Add text", "إضافة نص")}
                    {signing.then(|| tool(Hand::Date, "p-date", "Date", "التاريخ"))}
                    {(!signing).then(|| view! {
                        {tool(Hand::Cover, "p-cover", "Cover", "تغطية")}
                        {tool(Hand::Highlight, "p-highlight", "Highlight", "تظليل")}
                        {tool(Hand::Draw, "p-draw", "Draw", "رسم")}
                        <button on:click=add_picture><Icon name="_image"/>{move || c.t("Picture", "صورة")}</button>
                    })}
                    <button disabled=move || d.past.with(|p| p.is_empty()) on:click=move |_| d.undo()><Icon name="undo"/>{move || c.t("Undo", "تراجع")}</button>
                </div>
                <Bar d hint=Signal::derive(hint)/>
            </div>
            <div class="desk" dir="ltr">
                <div class="sheet" node_ref=sheet_ref tabindex="0" role="group" aria-label=move || c.t("Page", "الصفحة")
                    class:wide-page=wide_page class:aim=move || d.hand.get() != Hand::Move
                    style=move || format!("aspect-ratio:{}/{}", shape.get().0, shape.get().1)
                    on:pointerdown=down on:pointermove=motion on:pointerup=up on:pointercancel=up on:keydown=keys>
                    <Show when=move || !busy() fallback=move || view! { <span class="wait">{c.t("Opening the page", "جارٍ فتح الصفحة")}</span> }>
                        <img src=move || view.get().map(|v| v.picture) alt="" draggable="false"/>
                        <For each=here key=|id| *id let:id><Placed d id shape grab=Callback::new(move |(e, resize)| grab(id, resize)(e))/></For>
                        <For each=lines key=|l| format!("{} {} {}", l.x, l.y, l.text) let:l>{
                            let (style, name, l2) = (place(l.x - 1., l.y - 1., l.w + 2., l.h + 2., shape.get_untracked()), l.text.clone(), l.clone());
                            view! { <button class="found" style=style aria-label=name on:pointerdown=|e| e.stop_propagation() on:click=move |_| change_line(l2.clone())></button> }
                        }</For>
                        <svg class="live-ink" viewBox=move || format!("0 0 {} {}", shape.get().0, shape.get().1)>
                            <path fill="none" stroke-linecap="round" stroke-linejoin="round" stroke=d.ink stroke-width=d.pen d=move || path_of(&live.get())/></svg>
                    </Show>
                </div>
            </div>
            <Show when=move || covers.get()>
                <label class="check"><input type="checkbox" prop:checked=erase on:change=move |e| erase.set(event_target_checked(&e))/>
                    <span>{move || c.t("Remove covered text from the file for good", "حذف النص المغطى من الملف نهائيًا")}
                    <small style="display:block">{move || c.t("Without this, covered text is hidden but can still be found and copied. With it, those pages become pictures.", "بدون هذا الخيار يختفي النص المغطى لكن يمكن البحث عنه ونسخه. ومعه تتحول تلك الصفحات إلى صور.")}</small></span></label>
            </Show>
            <div class="kit pager">
                <button class="round" disabled=move || d.at.get() == 0 aria-label=move || c.t("Previous page", "الصفحة السابقة") on:click=move |_| d.at.update(|a| *a -= 1)><Icon name="back"/></button>
                <span class="page-count">{move || format!("{} {} {} {}", c.t("Page", "صفحة"), d.at.get() + 1, c.t("of", "من"), last())}</span>
                <button class="round" disabled=at_end aria-label=move || c.t("Next page", "الصفحة التالية") on:click=move |_| d.at.update(|a| *a += 1)><Icon name="next"/></button>
                <span class="gap"></span>
                {(!signing).then(|| view! {
                    <button class="round" disabled=busy title=move || c.t("Turn left", "تدوير لليسار") aria-label=move || c.t("Turn left", "تدوير لليسار") on:click=move |_| spin(false)><Icon name="turn-left"/></button>
                    <button class="round" disabled=busy title=move || c.t("Turn right", "تدوير لليمين") aria-label=move || c.t("Turn right", "تدوير لليمين") on:click=move |_| spin(true)><Icon name="turn-right"/></button>
                    <button class="round" disabled=move || d.at.get() == 0 title=move || c.t("Move page earlier", "تقديم الصفحة") aria-label=move || c.t("Move page earlier", "تقديم الصفحة") on:click=move |_| shift(-1)><Icon name="up"/></button>
                    <button class="round" disabled=at_end title=move || c.t("Move page later", "تأخير الصفحة") aria-label=move || c.t("Move page later", "تأخير الصفحة") on:click=move |_| shift(1)><Icon name="down"/></button>
                    <button disabled=move || last() < 2 on:click=delete_page><Icon name="trash"/>{move || c.t("Delete page", "حذف الصفحة")}</button>
                })}
                <Show when=move || c.progress("pdf").is_none() fallback=|| view! { <crate::parts::Bar id="pdf".to_owned()/> }>
                    <button class="primary" disabled=move || !changed.get() on:click=save>{move || c.t("Save a copy", "حفظ نسخة")}</button>
                </Show>
            </div>
            <Results files=results/>
        </Show>
        <Show when=move || signature.get()><Signature done=use_stamp close=Callback::new(move |_| signature.set(false))/></Show>
    }
}
fn path_of(p: &[(f32, f32)]) -> String {
    path(p, 1., 1.)
}
fn place(x: f32, y: f32, w: f32, h: f32, page: (f32, f32)) -> String {
    let (a, b) = (100. / page.0, 100. / page.1);
    format!("left:{:.3}%;top:{:.3}%;width:{:.3}%;height:{:.3}%", x * a, y * b, w * a, h * b)
}

/// One thing on the page.
#[component]
fn Placed(d: Desk, id: u32, shape: RwSignal<(f32, f32)>, grab: Callback<(web_sys::PointerEvent, bool)>) -> impl IntoView {
    let mark = Memo::new(move |_| d.get(id));
    let on = Memo::new(move |_| d.chosen.get() == Some(id));
    let picture = Memo::new(move |_| mark.with(|m| m.as_ref().and_then(|m| m.picture.clone())));
    let style = move || mark.with(|m| m.as_ref().map(|m| {
        let fill = if let What::Fill(_, color) = &m.what { format!(";background:{color}") } else { String::new() };
        place(m.x, m.y, m.w, m.h, shape.get()) + &fill
    }));
    let highlight = move || mark.with(|m| matches!(m, Some(Mark { what: What::Fill(PdfFill::Highlight, _), .. })));
    view! {
        <div class="mark" class:on=on class:highlight=highlight style=style on:pointerdown=move |e| grab.run((e, false))>
            <Show when=move || picture.get().is_some()><img src=picture alt="" draggable="false"/></Show>
            <Show when=move || on.get()><span class="grip" on:pointerdown=move |e| grab.run((e, true))></span></Show>
        </div>
    }
}

#[component]
fn Dots(list: &'static [&'static str], value: Signal<String>, set: Callback<String>) -> impl IntoView {
    let c = ctx();
    view! {
        {list.iter().map(|h| view! { <button class="dot" class:on=move || value.get().eq_ignore_ascii_case(h) style=format!("background:{h}") aria-label=*h on:click=move |_| set.run((*h).into())></button> }).collect_view()}
        <input type="color" aria-label=move || c.t("Another color", "لون آخر") prop:value=move || value.get().to_lowercase() on:input=move |e| set.run(event_target_value(&e).to_uppercase())/>
    }
}
/// What can be changed about the chosen thing, or about the tool in hand.
#[component]
fn Bar(d: Desk, hint: Signal<&'static str>) -> impl IntoView {
    let c = ctx();
    #[derive(Clone, Copy, PartialEq)]
    enum Shown { Hint, Words(u32), Marker, Cover, Pen, Chosen(u32, u8) }
    let shown = Memo::new(move |_| match (d.chosen.get().and_then(|id| d.get(id)), d.hand.get()) {
        (Some(m), _) => match m.what { What::Words(_) => Shown::Words(m.id), What::Fill(PdfFill::Cover, _) => Shown::Chosen(m.id, 0), What::Fill(..) => Shown::Chosen(m.id, 1), What::Ink(..) => Shown::Chosen(m.id, 2), What::Picture => Shown::Chosen(m.id, 3) },
        (_, Hand::Highlight) => Shown::Marker,
        (_, Hand::Cover) => Shown::Cover,
        (_, Hand::Draw) => Shown::Pen,
        _ => Shown::Hint,
    });
    let remove = move || view! { <button on:click=move |_| d.remove()><Icon name="trash"/>{move || c.t("Remove", "إزالة")}</button> };
    let own = |s: RwSignal<String>| Callback::new(move |v| s.set(v));
    let words = move |id: u32| {
        let now = Memo::new(move |_| d.get(id).and_then(|m| match m.what { What::Words(w) => Some(w), _ => None }).unwrap_or(Words { text: String::new(), size: 14., color: INK[0].into(), bold: false, font: "sans" }));
        let change = move |f: &dyn Fn(&mut Words)| {
            // Typing a text is one step back, not one for every letter.
            if d.typing.get_untracked() != Some(id) { d.remember(); d.typing.set(Some(id)) }
            d.edit(id, |m| if let What::Words(w) = &mut m.what { f(w) });
            d.paint(id);
        };
        let area = NodeRef::<html::Textarea>::new();
        Effect::new(move || if let Some(a) = area.get() {
            request_animation_frame(move || { let _ = a.focus(); a.select() });
        });
        view! {
            <textarea node_ref=area dir="auto" rows="2" aria-label=move || c.t("Your text", "النص") placeholder=move || c.t("Type the text here", "اكتب النص هنا")
                prop:value=move || now.get().text on:input=move |e| { let v = event_target_value(&e); change(&|w| w.text = v.clone()) }></textarea>
            <span class="box"><input type="number" min="4" max="300" aria-label=move || c.t("Size", "الحجم") prop:value=move || (now.get().size * 10.).round() / 10.
                on:change=move |e| { if let Ok(v) = event_target_value(&e).parse::<f32>() { change(&|w| w.size = v.clamp(4., 300.)) } }/><span class="unit">pt</span></span>
            <select aria-label=move || c.t("Font", "الخط") on:change=move |e| { let v = event_target_value(&e); change(&|w| w.font = match v.as_str() { "serif" => "serif", "sign" => "sign", _ => "sans" }) }>
                {[("sans", "Plain", "عادي"), ("serif", "Book", "كتابي"), ("sign", "Handwriting", "خط يد")].into_iter().map(|(v, en, ar)| view! { <option value=v selected=move || now.get().font == v>{move || c.t(en, ar)}</option> }).collect_view()}
            </select>
            <button class:on=move || now.get().bold aria-pressed=move || now.get().bold.to_string() on:click=move |_| change(&|w| w.bold = !w.bold)><b>{move || c.t("Bold", "عريض")}</b></button>
            <Dots list=&INK value=Signal::derive(move || now.get().color) set=Callback::new(move |v: String| { d.ink.set(v.clone()); change(&|w| w.color = v.clone()) })/>
            {remove()}
        }
    };
    let chosen = move |id: u32, kind: u8| {
        let color = Signal::derive(move || d.get(id).and_then(|m| match m.what { What::Fill(_, c) | What::Ink(_, c, _) => Some(c), _ => None }).unwrap_or_default());
        let set = Callback::new(move |v: String| {
            if d.typing.get_untracked() != Some(id) { d.remember(); d.typing.set(Some(id)) }
            match kind { 0 => d.cover, 1 => d.marker, _ => d.ink }.set(v.clone());
            d.edit(id, |m| match &mut m.what {
                What::Fill(_, c) => *c = v,
                What::Ink(s, c, pen) => { *c = v; m.picture = draw_ink(s, c, *pen, m.w, m.h) }
                _ => {}
            });
        });
        let list: &'static [&'static str] = match kind { 0 => &PAPER, 1 => &MARKER, _ => &INK };
        view! { {(kind < 3).then(|| view! { <Dots list value=color set/> })}{remove()} }
    };
    view! {
        <div class="kit">{move || match shown.get() {
            Shown::Words(id) => words(id).into_any(),
            Shown::Chosen(id, kind) => chosen(id, kind).into_any(),
            Shown::Marker => view! { <Dots list=&MARKER value=d.marker.into() set=own(d.marker)/><span class="soft">{hint}</span> }.into_any(),
            Shown::Cover => view! { <Dots list=&PAPER value=d.cover.into() set=own(d.cover)/><span class="soft">{hint}</span> }.into_any(),
            Shown::Pen => view! {
                <Dots list=&INK value=d.ink.into() set=own(d.ink)/>
                {[(1f32, "Thin", "رفيع"), (2., "Medium", "متوسط"), (5., "Thick", "سميك")].into_iter().map(|(n, en, ar)| view! { <button class:on=move || d.pen.get() == n on:click=move |_| d.pen.set(n)>{move || c.t(en, ar)}</button> }).collect_view()}
                <span class="soft">{hint}</span> }.into_any(),
            Shown::Hint => view! { <span class="soft">{hint}</span> }.into_any(),
        }}</div>
    }
}

/// Makes a signature: drawn, typed, or from a picture.
#[component]
fn Signature(done: Callback<String>, close: Callback<()>) -> impl IntoView {
    let c = ctx();
    let way = RwSignal::new("draw");
    let color = RwSignal::new(INK[1].to_owned());
    let strokes = RwSignal::<Strokes>::default();
    let drawing = RwSignal::new(false);
    let size = RwSignal::new((460f32, 210f32));
    let name = RwSignal::new(String::new());
    let typed = RwSignal::<Option<String>>::new(None);
    let clear = RwSignal::new(true);
    let pad = NodeRef::<html::Div>::new();
    let at = move |e: &web_sys::PointerEvent| {
        let p = pad.get_untracked()?;
        let r = p.get_bounding_client_rect();
        size.set((r.width() as f32, r.height() as f32));
        let (x, y) = inside(&p, e);
        Some((x * r.width() as f32, y * r.height() as f32))
    };
    Effect::new(move || {
        let w = Words { text: name.get(), size: 60., color: color.get(), bold: false, font: "sign" };
        spawn(async move {
            font_ready(&w).await;
            if name.try_get_untracked().as_ref() == Some(&w.text) && color.try_get_untracked().as_ref() == Some(&w.color) { typed.set(draw_words(&w).map(|p| p.0)) }
        });
    });
    let drawn = move || strokes.get().iter().map(|s| path_of(s)).collect::<String>();
    let ready = move || match way.get() { "draw" => !strokes.get().is_empty(), _ => typed.get().is_some() };
    let finish = move |_| {
        let link = if way.get_untracked() == "draw" {
            // Three times wider than on the page keeps the pen thin and sharp.
            fit(&strokes.get_untracked(), 3.).and_then(|(b, s)| draw_ink(&s, &color.get_untracked(), 3., b[2], b[3]))
        } else { typed.get_untracked() };
        if let Some(l) = link { done.run(l) }
    };
    let from_file = move |_| spawn(async move {
        let Some(f) = c.check(call::<Vec<String>>("pick_files", args! { tool: "picture", many: false }).await).and_then(|f| f.into_iter().next()) else { return };
        if let Some(l) = c.check(call::<String>("pdf_picture", args! { path: f, clear: clear.get_untracked() }).await) { done.run(l) }
    });
    let begin = move |e: web_sys::PointerEvent| if let (0, Some(p)) = (e.button(), at(&e)) {
        if let Some(pad) = pad.get_untracked() { let _ = pad.set_pointer_capture(e.pointer_id()); }
        drawing.set(true);
        strokes.update(|s| s.push(vec![p]));
    };
    let follow = move |e: web_sys::PointerEvent| if let (true, Some(p)) = (drawing.get_untracked(), at(&e)) {
        strokes.update(|s| if let Some(l) = s.last_mut() && l.last().is_none_or(|q| (q.0 - p.0).hypot(q.1 - p.1) > 1.5) { l.push(p) });
    };
    let tab = move |id: &'static str, en: &'static str, ar: &'static str| view! { <button class:on=move || way.get() == id on:click=move |_| way.set(id)>{move || c.t(en, ar)}</button> };
    view! {
        <div class="cover" on:keydown=move |e| { if e.key() == "Escape" { close.run(()) } }>
            <div class="dialog" role="dialog" aria-modal="true" aria-label=move || c.t("Your signature", "توقيعك")>
                <h1>{move || c.t("Your signature", "توقيعك")}</h1>
                <div class="kit">{tab("draw", "Draw", "رسم")}{tab("type", "Type", "كتابة")}{tab("picture", "Picture", "صورة")}</div>
                {move || match way.get() {
                    "draw" => view! {
                        <div class="pad" node_ref=pad
                            on:pointerdown=begin on:pointermove=follow
                            on:pointerup=move |_| drawing.set(false) on:pointercancel=move |_| drawing.set(false)>
                            <svg viewBox=move || format!("0 0 {} {}", size.get().0, size.get().1)><path fill="none" stroke=color stroke-width="3" stroke-linecap="round" stroke-linejoin="round" d=drawn/></svg>
                        </div>
                        <div class="kit"><Dots list=&INK value=color.into() set=Callback::new(move |v| color.set(v))/><span class="gap"></span>
                            <button disabled=move || strokes.get().is_empty() on:click=move |_| strokes.set(vec![])>{move || c.t("Clear", "مسح")}</button></div> }.into_any(),
                    "type" => view! {
                        <input class="line" type="text" dir="auto" maxlength="60" placeholder=move || c.t("Your name", "اسمك") aria-label=move || c.t("Your name", "اسمك") prop:value=name on:input=move |e| name.set(event_target_value(&e))/>
                        <div class="typed">{move || typed.get().map(|l| view! { <img src=l alt=""/> })}</div>
                        <div class="kit"><Dots list=&INK value=color.into() set=Callback::new(move |v| color.set(v))/></div> }.into_any(),
                    _ => view! {
                        <p class="soft">{move || c.t("Sign on white paper, take a photo, and open it here.", "وقّع على ورقة بيضاء وصوّرها ثم افتح الصورة هنا.")}</p>
                        <label class="check"><input type="checkbox" prop:checked=clear on:change=move |e| clear.set(event_target_checked(&e))/>{move || c.t("Remove the paper behind the ink", "إزالة الورق خلف الحبر")}</label> }.into_any(),
                }}
                <div class="actions end">
                    <button on:click=move |_| close.run(())>{move || c.t("Cancel", "إلغاء")}</button>
                    {move || if way.get() == "picture" { view! { <button class="primary" on:click=from_file>{move || c.t("Open picture", "فتح صورة")}</button> }.into_any() }
                        else { view! { <button class="primary" disabled=move || !ready() on:click=finish>{move || c.t("Use this signature", "استخدام هذا التوقيع")}</button> }.into_any() }}
                </div>
            </div>
        </div>
    }
}
