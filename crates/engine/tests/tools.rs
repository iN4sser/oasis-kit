//! Runs every file tool on real files, in both directions where it matters.
use oasis_catalog::{Category, Field, Job, Kind, TOOLS};
use oasis_engine::{Component, Task, components, media, picture, run};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::OnceLock,
};

fn samples() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dir = std::env::temp_dir().join(format!("oasis-kit-samples-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        // Arabic letters and spaces in names must work everywhere.
        let img = image::RgbImage::from_fn(300, 200, |x, y| {
            if (x as i32 - 150).pow(2) + (y as i32 - 100).pow(2) < 3600 { image::Rgb([220, 60, 40]) } else { image::Rgb([(x / 2) as u8 / 4 + 190, 210, (y / 4) as u8 + 190]) }
        });
        img.save(dir.join("صورة 1.png")).unwrap();
        img.save(dir.join("photo.jpg")).unwrap();
        fs::write(dir.join("subs.srt"), "1\n00:00:00,000 --> 00:00:01,000\nمرحبا\n").unwrap();
        if let Some(ff) = components::program("ffmpeg") {
            let make = |args: &[&str], name: &str| {
                assert!(Command::new(&ff).args(["-v", "error", "-y"]).args(args).arg(dir.join(name)).status().unwrap().success());
            };
            make(&["-f", "lavfi", "-i", "testsrc2=s=640x360:r=24:d=3", "-f", "lavfi", "-i", "sine=440:d=3", "-pix_fmt", "yuv420p", "-c:a", "aac"], "فيديو 1.mp4");
            make(&["-f", "lavfi", "-i", "sine=330:d=3", "-ac", "2"], "voice.mp3");
            make(&["-f", "lavfi", "-i", "testsrc2=s=320x240:r=24:d=1", "-pix_fmt", "yuv420p"], "silent.mp4");
        }
        dir
    })
}
fn sample(name: &str) -> String {
    samples().join(name).to_string_lossy().into_owned()
}
fn job(tool: &str, inputs: &[&str], options: &[(&str, &str)]) -> Job {
    Job {
        tool: tool.into(),
        inputs: inputs.iter().map(|s| s.to_string()).collect(),
        options: options.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect(),
    }
}
fn go(tool: &str, inputs: &[&str], options: &[(&str, &str)]) -> (tempfile::TempDir, Result<Vec<PathBuf>, String>) {
    let out = tempfile::tempdir().unwrap();
    let r = run(&job(tool, inputs, options), out.path(), &Task::default());
    // Nothing half-finished stays behind.
    assert!(!fs::read_dir(out.path()).unwrap().flatten().any(|e| e.file_name().to_string_lossy().starts_with('.')));
    (out, r)
}
fn missing(c: Component) -> bool {
    let no = !components::ready(c);
    if no {
        eprintln!("skipped, {} is not installed", c.name());
        assert!(std::env::var_os("OASIS_KIT_TEST_ALL").is_none(), "{} is needed for the full test", c.name());
    }
    no
}

/// Every option of every tool in a category.
fn every_option(category: Category, input: &str) {
    for t in TOOLS.iter().filter(|t| t.category == category && matches!(t.kind, Kind::File(_))) {
        if t.needs.iter().any(|c| missing(*c)) || matches!(t.id, "convert" | "cutout") {
            continue;
        }
        let mut sets: Vec<BTreeMap<String, String>> = vec![BTreeMap::new()];
        for f in t.fields {
            match f {
                Field::Choice { key, options, .. } => sets.extend(options.iter().map(|o| BTreeMap::from([(key.to_string(), o.0.to_string())]))),
                Field::Number { key, min, .. } if !matches!(*key, "end" | "mb") => sets.push(BTreeMap::from([(key.to_string(), min.to_string())])),
                _ => {}
            }
        }
        for options in sets {
            let out = tempfile::tempdir().unwrap();
            let j = Job { tool: t.id.into(), inputs: vec![input.into(); if t.joins() { 2 } else { 1 }], options };
            let files = run(&j, out.path(), &Task::default()).unwrap_or_else(|e| panic!("{} {:?}: {e}", t.id, j.options));
            assert!(!files.is_empty() && files.iter().all(|f| fs::metadata(f).unwrap().len() > 0), "{}", t.id);
        }
    }
}
#[test]
fn image_tools() {
    every_option(Category::Image, &sample("صورة 1.png"));
}
#[test]
fn audio_tools() {
    if !missing(Component::Ffmpeg) {
        every_option(Category::Audio, &sample("voice.mp3"));
    }
}
#[test]
fn video_tools() {
    if !missing(Component::Ffmpeg) {
        every_option(Category::Video, &sample("فيديو 1.mp4"));
    }
}
#[test]
fn different_videos_become_one() {
    if missing(Component::Ffmpeg) {
        return;
    }
    // Red, then a video of another size, speed and no sound, then a tall one saved on its side.
    let dir = tempfile::tempdir().unwrap();
    let make = |name: &str, args: &[&str]| {
        let p = dir.path().join(name).to_string_lossy().into_owned();
        assert!(Command::new(components::program("ffmpeg").unwrap()).args(["-v", "error", "-y"]).args(args).arg(&p).status().unwrap().success());
        p
    };
    let color = |c: &str, s: &str, r: u32| format!("color={c}:s={s}:r={r}:d=2");
    let red = make("أحمر 1.mp4", &["-f", "lavfi", "-i", &color("red", "641x361", 25), "-f", "lavfi", "-i", "sine=440:d=2:r=44100", "-vf", "format=yuv444p,scale=641:361", "-c:a", "aac"]);
    let green = make("green.webm", &["-f", "lavfi", "-i", &color("lime", "320x320", 30), "-c:v", "libvpx-vp9"]);
    let flat = make("flat.mp4", &["-f", "lavfi", "-i", &color("blue", "480x270", 24), "-f", "lavfi", "-i", "sine=880:d=2", "-pix_fmt", "yuv420p", "-c:a", "aac", "-ac", "1"]);
    let blue = make("blue.mp4", &["-display_rotation", "90", "-i", &flat, "-c", "copy"]);
    assert_eq!((media::probe(Path::new(&blue)).unwrap().width, media::probe(Path::new(&blue)).unwrap().height), (270, 480));

    let look = |v: &Path, at: &str, x: u32, y: u32| {
        let (_d, r) = go("frame", &[&v.to_string_lossy()], &[("time", at)]);
        image::open(&r.unwrap()[0]).unwrap().to_rgb8().get_pixel(x, y).0.map(|c| c > 100)
    };
    let (red_, green_, blue_, black) = ([true, false, false], [false, true, false], [false, false, true], [false; 3]);
    let (_d, r) = go("video-merge", &[&red, &green, &blue], &[]);
    let v = r.unwrap().remove(0);
    let i = media::probe(&v).unwrap();
    assert_eq!((i.width, i.height, i.audio), (642, 362, true));
    assert!((i.duration - 6.).abs() < 0.2 && (i.fps - 30.).abs() < 0.1, "{i:?}");
    assert_eq!([look(&v, "1", 321, 180), look(&v, "3", 321, 180), look(&v, "5", 321, 180)], [red_, green_, blue_]);
    assert_eq!([look(&v, "1", 4, 180), look(&v, "3", 4, 180), look(&v, "5", 4, 180)], [red_, black, black]);
    // The silent video in the middle doesn't pull the sound of the last one forward.
    let loud = |from: &str| {
        let o = Command::new(components::program("ffmpeg").unwrap()).args(["-ss", from, "-t", "1", "-i"]).arg(&v).args(["-af", "volumedetect", "-vn", "-f", "null", "-"]).output().unwrap();
        let text = String::from_utf8_lossy(&o.stderr).into_owned();
        text.split("mean_volume: ").nth(1).unwrap().split(' ').next().unwrap().parse::<f64>().unwrap() > -50.
    };
    assert_eq!([loud("0.5"), loud("2.5"), loud("4.5")], [true, false, true]);

    let (_d, r) = go("video-merge", &[&blue, &red], &[("size", "1080x1080"), ("fit", "fill")]);
    let v = r.unwrap().remove(0);
    let i = media::probe(&v).unwrap();
    assert_eq!((i.width, i.height), (1080, 1080));
    assert_eq!([look(&v, "1", 4, 4), look(&v, "3", 4, 4)], [blue_, red_]);
    let (_d, r) = go("video-merge", &[&green, &green], &[]);
    assert!(!media::probe(&r.unwrap()[0]).unwrap().audio);
    assert_eq!(go("video-merge", &[&red], &[]).1, Err("few".into()));
}

#[test]
fn every_format_converts() {
    if missing(Component::Ffmpeg) {
        return;
    }
    let Field::Choice { options, .. } = &oasis_catalog::find("convert").unwrap().fields[0] else { panic!() };
    for (format, _) in options.iter() {
        let from = if matches!(*format, "srt" | "vtt" | "ass") { sample("subs.srt") } else { sample("فيديو 1.mp4") };
        let (_d, r) = go("convert", &[&from], &[("format", format)]);
        assert!(r.as_ref().is_ok_and(|f| f[0].extension().unwrap() == *format), "{format}: {r:?}");
        if *format == "ts" {
            let (_d, back) = go("convert", &[r.unwrap()[0].to_str().unwrap()], &[("format", "mp4")]);
            assert!(back.is_ok(), "from ts: {back:?}");
        }
    }
    assert_eq!(go("convert", &[&sample("silent.mp4")], &[("format", "mp3")]).1, Err("track".into()));
    assert_eq!(go("convert", &[&sample("voice.mp3")], &[("format", "mp4")]).1, Err("track".into()));
}
#[test]
fn results_are_right() {
    let png = sample("صورة 1.png");
    let (_d, r) = go("img-crop", &[&png], &[("ratio", "9:16")]);
    let img = picture::open(&r.unwrap()[0]).unwrap();
    assert_eq!((img.width(), img.height()), (112, 200));
    let (_d, r) = go("img-resize", &[&png], &[("edge", "150")]);
    let img = picture::open(&r.unwrap()[0]).unwrap();
    assert_eq!((img.width(), img.height()), (150, 100));
    let (_d, r) = go("avatar", &[&png], &[]);
    assert_eq!(picture::open(&r.unwrap()[0]).unwrap().to_rgba8().get_pixel(0, 0)[3], 0);
    let p = picture::inspect(Path::new(&png)).unwrap();
    assert!(p.width == 300 && p.palette.iter().any(|(c, _)| c[0] > 200 && c[1] < 90), "{:?}", p.palette);
    if missing(Component::Ffmpeg) {
        return;
    }
    let mp4 = sample("فيديو 1.mp4");
    let info = |tool: &str, o: &[(&str, &str)]| {
        let (d, r) = go(tool, &[&mp4], o);
        let f = r.unwrap_or_else(|e| panic!("{tool}: {e}")).remove(0);
        (media::probe(&f).unwrap(), fs::metadata(&f).unwrap().len(), d)
    };
    assert!((info("trim", &[("start", "1"), ("end", "2")]).0.duration - 1.).abs() < 0.15);
    assert!((info("speed", &[("rate", "2")]).0.duration - 1.5).abs() < 0.15);
    assert!((info("loop", &[("times", "3")]).0.duration - 9.).abs() < 0.3);
    assert!(!info("mute", &[]).0.audio);
    assert_eq!(info("vrotate", &[]).0.height, 640);
    let r = info("reframe", &[]).0;
    assert_eq!((r.width, r.height), (1080, 1920));
    assert!(info("fit", &[("mb", "1")]).1 <= 1_000_000);
    assert_eq!(go("fit", &[&mp4], &[("mb", "0.001")]).1, Err("number".into()));
    assert_eq!(go("frame", &[&mp4], &[("time", "99")]).1, Err("time".into()));
    assert_eq!(go("extract", &[&sample("silent.mp4")], &[]).1, Err("track".into()));
    assert_eq!(go("mute", &[&sample("voice.mp3")], &[]).1, Err("type".into()));
}
#[test]
fn documents() {
    let (a, b) = (sample("صورة 1.png"), sample("photo.jpg"));
    let (_d1, pdf) = go("images-pdf", &[&a, &b, &a], &[]);
    let pdf = pdf.unwrap()[0].to_string_lossy().into_owned();
    let count = |p: &str| lopdf::Document::load(p).unwrap().get_pages().len();
    assert_eq!(count(&pdf), 3);
    let (_d2, two) = go("pdf-pages", &[&pdf], &[("from", "2"), ("to", "9")]);
    let two = two.unwrap()[0].to_string_lossy().into_owned();
    assert_eq!(count(&two), 2);
    let (_d3, all) = go("pdf-merge", &[&pdf, &two], &[]);
    let all = all.unwrap()[0].to_string_lossy().into_owned();
    assert_eq!(count(&all), 5);
    let (_d4, pics) = go("pdf-images", &[&all], &[("dpi", "100")]);
    let pics = pics.unwrap();
    assert_eq!(pics.len(), 5);
    // Every page must show its picture and not stay white.
    for p in &pics {
        let img = picture::open(p).unwrap().to_rgb8();
        let c = img.get_pixel(img.width() / 2, img.height() / 2);
        assert!(c[0] > 180 && c[1] < 100, "{p:?} {c:?}");
    }
    assert_eq!(go("pdf-pages", &[&pdf], &[("from", "9"), ("to", "9")]).1, Err("pages".into()));
    let bad = samples().join("bad.pdf");
    fs::write(&bad, "not a pdf").unwrap();
    for t in ["pdf-merge", "pdf-images", "pdf-pages", "pdf-small"] {
        assert_eq!(go(t, &[bad.to_str().unwrap()], &[]).1, Err("pdf".into()), "{t}");
    }
}
#[test]
fn qr_codes() {
    let (_d, r) = go("qr", &["https://example.com/مرحبا"], &[]);
    assert!(picture::open(&r.unwrap()[0]).unwrap().width() > 900);
    assert_eq!(go("qr", &[&"x".repeat(9000)], &[]).1, Err("qr-long".into()));
    assert_eq!(go("qr", &["  "], &[]).1, Err("empty".into()));
}
#[test]
fn originals_and_old_results_stay() {
    let png = sample("صورة 1.png");
    let before = fs::read(&png).unwrap();
    let out = tempfile::tempdir().unwrap();
    let j = job("blur", &[&png], &[]);
    let a = run(&j, out.path(), &Task::default()).unwrap();
    let b = run(&j, out.path(), &Task::default()).unwrap();
    assert_ne!(a, b);
    assert!(a[0].is_file() && b[0].is_file());
    assert_eq!(fs::read(&png).unwrap(), before);
    assert_eq!(oasis_engine::library(out.path()).len(), 2);
    let task = Task::default();
    task.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
    assert_eq!(run(&j, out.path(), &task), Err("cancelled".into()));
    assert_eq!(go("blur", &["/no/such/file.png"], &[]).1, Err("missing-file".into()));
    assert_eq!(go("blur", &[&png], &[("amount", "9999")]).1, Err("number".into()));
}
/// Text to PDF to picture and back to text, in both languages.
#[test]
fn office_and_reading() {
    if missing(Component::Libreoffice) || missing(Component::Tesseract) {
        return;
    }
    let file = samples().join("letter.txt");
    fs::write(&file, "\u{feff}Invoice 4821\n\nالفاتورة جاهزة\n").unwrap();
    let (_d1, pdf) = go("office-pdf", &[file.to_str().unwrap()], &[]);
    let pdf = pdf.unwrap()[0].to_string_lossy().into_owned();
    let (_d2, pic) = go("pdf-images", &[&pdf], &[("dpi", "150")]);
    let pic = pic.unwrap()[0].to_string_lossy().into_owned();
    for source in [&pdf, &pic] {
        let (_d3, text) = go("ocr", &[source], &[]);
        let text = fs::read_to_string(&text.unwrap()[0]).unwrap();
        assert!(text.contains("Invoice 4821") && text.contains("الفاتورة"), "{text}");
    }
    assert_eq!(go("ocr", &[&sample("photo.jpg")], &[]).1, Err("no-text".into()));
}

/// Two pages with text. The page tree above them holds the font and the size.
fn letter(turn: i64) -> (tempfile::TempDir, String) {
    use lopdf::{Document, Object, Stream, dictionary};
    let mut d = Document::with_version("1.5");
    let root = d.new_object_id();
    let font = d.add_object(dictionary! { "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica-Bold", "Encoding" => "WinAnsiEncoding" });
    let page = |d: &mut Document, words: &str| {
        // It leaves the drawing scaled and red, which must not change what is added.
        let draw = format!("0.9 1 0.9 rg 0 0 400 600 re f 0.2 0 0.4 rg BT /F1 20 Tf 60 500 Td ({words}) Tj 200 0 Td (Right) Tj ET 2 0 0 2 9 9 cm 1 0 0 rg");
        let c = d.add_object(Stream::new(dictionary! {}, draw.into_bytes()));
        Object::from(d.add_object(dictionary! { "Type" => "Page", "Parent" => root, "Contents" => c }))
    };
    let kids = vec![page(&mut d, "Total 4821"), page(&mut d, "Second page")];
    d.objects.insert(root, dictionary! {
        "Type" => "Pages", "Kids" => kids, "Count" => 2, "Rotate" => turn, "MediaBox" => vec![0.into(), 0.into(), 400.into(), 600.into()],
        "Resources" => dictionary! { "Font" => dictionary! { "F1" => font } },
    }.into());
    let catalog = d.add_object(dictionary! { "Type" => "Catalog", "Pages" => root });
    d.trailer.set("Root", catalog);
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("عقد contract.pdf");
    d.save(&file).unwrap();
    (dir, file.to_string_lossy().into_owned())
}
fn pixels(link: &str) -> image::RgbImage {
    use base64::Engine;
    let data = base64::engine::general_purpose::STANDARD.decode(link.split_once(',').unwrap().1).unwrap();
    image::load_from_memory(&data).unwrap().to_rgb8()
}
#[test]
fn pdf_changes_land_where_they_were_placed() {
    use oasis_catalog::wire::*;
    use oasis_engine::pdf;
    let out = tempfile::tempdir().unwrap();
    let blue = image::RgbaImage::from_pixel(40, 20, image::Rgba([0, 0, 255, 255]));
    let picture = picture::data_link(&blue.into()).unwrap();
    let (picture, out) = (&picture, &out);
    let check = |old: i64| {
        let (_d, path) = letter(old);
        for turn in [0, 90, 180, 270] {
            let seen = pdf::view(Path::new(&path), 1, turn, false).unwrap();
            let sideways = (old as u16 + turn) % 180 == 90;
            assert_eq!((seen.width, seen.height), if sideways { (600., 400.) } else { (400., 600.) });
            let mark = |x, fill, picture| PdfMark { page: 1, x, y: 40., w: 80., h: 20., fill, picture };
            let change = PdfChange {
                path: path.clone(), signed: true, erase: false,
                pages: vec![PdfSheet { index: 1, turn }, PdfSheet { index: 0, turn: 0 }],
                marks: vec![mark(30., None, Some(picture.clone())), mark(150., Some((PdfFill::Cover, [255, 200, 0])), None)],
            };
            let file = pdf::save(&change, out.path(), &Task::default()).unwrap();
            assert!(file.file_stem().unwrap().to_string_lossy().starts_with("عقد contract - signed"));
            assert_eq!(pdf::count(&file).unwrap(), 2);
            let after = pdf::view(&file, 0, 0, false).unwrap();
            assert_eq!((after.width, after.height), (seen.width, seen.height));
            let (img, k) = (pixels(&after.picture), 1600. / 600.);
            let at = |x: f32, y: f32| img.get_pixel((x * k) as u32, (y * k) as u32).0;
            let near = |a: [u8; 3], b: [u8; 3]| a.iter().zip(b).all(|(a, b)| a.abs_diff(b) < 25);
            for (x, y) in [(33., 43.), (107., 57.), (70., 50.)] {
                assert!(near(at(x, y), [0, 0, 255]), "{old} {turn} {:?}", at(x, y));
                assert!(near(at(x + 120., y), [255, 200, 0]), "{old} {turn} {:?}", at(x + 120., y));
            }
            for (x, y) in [(27., 50.), (113., 50.), (70., 37.), (70., 63.)] {
                assert!(near(at(x, y), [230, 255, 230]), "{old} {turn} {:?}", at(x, y));
            }
        }
    };
    std::thread::scope(|s| {
        for old in [0, 90, 180, 270] {
            s.spawn(move || check(old));
        }
    });
}
#[test]
fn pdf_text_is_found_and_erased() {
    use oasis_catalog::wire::*;
    use oasis_engine::pdf;
    let (_d, path) = letter(0);
    let out = tempfile::tempdir().unwrap();
    let lines = |p: &Path, i| pdf::view(p, i, 0, true).unwrap().lines;
    let found = lines(Path::new(&path), 0);
    assert_eq!(found.iter().map(|l| l.text.as_str()).collect::<Vec<_>>(), ["Total 4821", "Right"]);
    let l = &found[0];
    assert!((l.x - 60.).abs() < 3. && (l.base - 100.).abs() < 1. && (l.size - 20.).abs() < 0.5, "{l:?}");
    assert!(l.color == [51, 0, 102] && l.paper.iter().zip([230, 255, 230]).all(|(a, b)| a.abs_diff(b) < 6), "{l:?}");
    let sheet = |index| PdfSheet { index, turn: 0 };
    let mut change = PdfChange {
        path: path.clone(), signed: false, erase: false, pages: vec![sheet(0), sheet(1)],
        marks: vec![PdfMark { page: 0, x: l.x - 1., y: l.y - 1., w: l.w + 2., h: l.h + 2., fill: Some((PdfFill::Cover, l.paper)), picture: None }],
    };
    let raw = |p: &Path| lopdf::Document::load(p).unwrap().extract_text(&[1]).unwrap_or_default();
    let covered = pdf::save(&change, out.path(), &Task::default()).unwrap();
    assert!(raw(&covered).contains("4821"));
    change.erase = true;
    let erased = pdf::save(&change, out.path(), &Task::default()).unwrap();
    assert!(!raw(&erased).contains("4821") && lines(&erased, 0).is_empty());
    assert_eq!(lines(&erased, 1)[0].text, "Second page");
    // A removed page is really gone.
    change.pages = vec![sheet(1)];
    let one = pdf::save(&change, out.path(), &Task::default()).unwrap();
    assert_eq!(pdf::count(&one).unwrap(), 1);
    let doc = lopdf::Document::load(&one).unwrap();
    assert!(doc.objects.values().filter_map(|o| o.as_stream().ok()).all(|s| {
        !String::from_utf8_lossy(&s.decompressed_content().unwrap_or(s.content.clone())).contains("4821")
    }));
    change.pages = vec![sheet(1), sheet(1)];
    assert_eq!(pdf::save(&change, out.path(), &Task::default()), Err("pages".into()));
    assert_eq!(pdf::count(Path::new("/no/such.pdf")), Err("missing-file".into()));
}
#[test]
fn signature_loses_its_paper() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("photo.png");
    let ink = |x: u32, y: u32| (100..200).contains(&x) && (50..60).contains(&y);
    image::RgbImage::from_fn(400, 200, |x, y| if ink(x, y) { image::Rgb([20, 30, 120]) } else { image::Rgb([200 + (x / 20) as u8; 3]) }).save(&file).unwrap();
    use base64::Engine;
    let link = oasis_engine::pdf::picture(&file, true).unwrap();
    let data = base64::engine::general_purpose::STANDARD.decode(link.split_once(',').unwrap().1).unwrap();
    let img = image::load_from_memory(&data).unwrap().to_rgba8();
    assert_eq!((img.dimensions(), img.get_pixel(50, 5).0), ((100, 10), [20, 30, 120, 255]));
    image::RgbImage::from_pixel(50, 50, image::Rgb([240; 3])).save(&file).unwrap();
    assert_eq!(oasis_engine::pdf::picture(&file, true), Err("no-ink".into()));
}
