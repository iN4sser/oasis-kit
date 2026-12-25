//! Files, the phone server and the screen.
use oasis_engine::{Task, files, phone, picture, screen};
use std::{fs, io::Read, path::Path};

fn home() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let dir = std::env::temp_dir().join(format!("oasis-kit-home-{}", std::process::id()));
        // Tests must never touch the real settings.
        unsafe {
            std::env::set_var("OASIS_KIT_HOME", dir);
            std::env::set_var("OASIS_KIT_ADDRESS", "127.0.0.1");
        };
    });
}
fn text(p: &Path) -> String {
    fs::read_to_string(p).unwrap()
}

#[test]
fn sorting_can_be_undone() {
    home();
    let d = tempfile::tempdir().unwrap();
    let p = d.path();
    for (n, t) in [("a.png", "1"), ("تقرير.pdf", "2"), ("x.unknown", "3"), (".hidden.png", "4"), ("half.zip.part", "5")] {
        fs::write(p.join(n), t).unwrap();
    }
    fs::create_dir(p.join("صور")).unwrap();
    fs::write(p.join("صور/a.png"), "old").unwrap();
    let plan = files::plan(p, true).unwrap();
    assert_eq!(plan.len(), 2);
    assert!(p.join("a.png").exists(), "a plan must not move anything");
    assert_eq!(files::sort(p, &plan).unwrap(), 2);
    assert_eq!(text(&p.join("صور/a.png")), "old");
    assert_eq!(text(&p.join("صور/a (2).png")), "1");
    assert_eq!(files::undo().unwrap(), 2);
    assert_eq!(text(&p.join("a.png")), "1");
    assert_eq!(text(&p.join("تقرير.pdf")), "2");
    assert!(!p.join("مستندات").exists() && p.join("صور/a.png").exists());
    assert!(!files::can_undo());
    // A made-up plan cannot reach outside the folder.
    let evil = files::Move { from: p.join("a.png").to_string_lossy().into(), name: "a.png".into(), folder: "../x".into() };
    assert_eq!(files::sort(p, &[evil]).unwrap(), 0);
    assert_eq!(files::plan(&dirs::home_dir().unwrap(), false), Err("protected".into()));
}

#[test]
fn duplicates_and_disk() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path();
    fs::create_dir(p.join("sub")).unwrap();
    fs::write(p.join("one"), "same").unwrap();
    fs::write(p.join("sub/two"), "same").unwrap();
    fs::write(p.join("three"), "diff").unwrap();
    for w in [100, 300] {
        image::RgbImage::from_fn(w, w, |x, y| image::Rgb([(x * 7 / (w / 20) % 256) as u8, (y * 255 / w) as u8, 9])).save(p.join(format!("{w}.png"))).unwrap();
    }
    let g = files::duplicates(p, true, &Task::default()).unwrap();
    assert_eq!(g.iter().filter(|g| g.exact).count(), 1);
    assert_eq!(g.iter().filter(|g| !g.exact).count(), 1);
    let exact = g.iter().find(|g| g.exact).unwrap();
    assert_eq!(files::trash_copies(&g, &exact.files), Err("protected".into()), "one copy must always stay");
    fs::write(p.join("sub/big"), vec![1; 100_000]).unwrap();
    let list = files::disk(p, &Task::default()).unwrap();
    assert!(list[0].name == "sub" && list[0].dir && list[0].size >= 100_000);
}

#[test]
fn phone_pages() {
    home();
    let out = tempfile::tempdir().unwrap();
    let hub = phone::Hub::start(phone::Feature::Files, out.path().into(), true, 0).unwrap();
    let link = hub.status().link;
    let agent: ureq::Agent = ureq::Agent::config_builder().proxy(None).http_status_as_error(false).build().into();
    let get = |u: &str| {
        let mut r = agent.get(u).call().unwrap();
        let mut b = vec![];
        r.body_mut().as_reader().read_to_end(&mut b).unwrap();
        (r.status().as_u16(), b)
    };
    let (status, page) = get(&link);
    assert!(status == 200 && String::from_utf8(page).unwrap().contains("dir=\"rtl\""));
    // Without the key there is nothing to see.
    let root = link.split('/').take(3).collect::<Vec<_>>().join("/");
    for bad in ["/", "/state", "/0/state", "/../"] {
        assert_eq!(get(&format!("{root}{bad}")).0, 404);
    }
    let post = |path: &str, body: &[u8]| agent.post(format!("{link}{path}")).send(body).unwrap().status().as_u16();
    assert_eq!(post("upload?name=..%2F..%2F%D8%B5.txt", b"hello"), 204);
    assert_eq!(text(&out.path().join("Phone/ص.txt")), "hello");
    // Features of other tools stay closed.
    assert_eq!(post("text", b"x"), 404);
    assert_eq!(post("input", b"[]"), 404);
    assert_eq!(get(&format!("{link}screen")).0, 404);
    let secret = out.path().join("offer.txt");
    fs::write(&secret, "data").unwrap();
    hub.offer(vec![secret]);
    assert_eq!(get(&format!("{link}file/0")), (200, b"data".to_vec()));
    assert_eq!(get(&format!("{link}file/1")).0, 404);
    let s = hub.status();
    assert!(s.connected && s.received == ["ص.txt"] && s.offered == ["offer.txt"]);
}

/// Needs a desktop: `xvfb-run cargo test -- --ignored`.
#[test]
#[ignore]
fn screen_tools() {
    home();
    let out = tempfile::tempdir().unwrap();
    let list = screen::displays();
    assert!(!list.is_empty() && list[0].width > 0);
    let shot = screen::screenshot(0, out.path()).unwrap();
    assert_eq!(picture::open(&shot).unwrap().width(), list[0].width);
    let r = screen::Recording::start(0, 30, out.path()).unwrap();
    std::thread::sleep(std::time::Duration::from_secs(2));
    let video = r.finish(out.path()).unwrap();
    let s = screen::seconds(&video);
    assert!(s > 1.5 && s < 5., "{s}");
    let mut replay = screen::Replay::start(0, 30, 10).unwrap();
    std::thread::sleep(std::time::Duration::from_secs(14));
    assert!(replay.alive());
    let clip = replay.save(out.path()).unwrap();
    let s = screen::seconds(&clip);
    assert!((8.0..13.).contains(&s), "{s}");
    let c = screen::Clicker::start(screen::Clicks { every: 20, count: 5, right: false, double: false }).unwrap();
    std::thread::sleep(std::time::Duration::from_secs(4));
    assert_eq!(c.done.load(std::sync::atomic::Ordering::Relaxed), 5);
    let hub = phone::Hub::start(phone::Feature::Touchpad, out.path().into(), false, 0).unwrap();
    let agent: ureq::Agent = ureq::Agent::config_builder().proxy(None).build().into();
    let events = r#"[{"t":"move","x":30,"y":20},{"t":"click","b":"left"},{"t":"scroll","y":-2},{"t":"text","s":"hi"},{"t":"key","k":"enter"}]"#;
    assert_eq!(agent.post(format!("{}input", hub.status().link)).send(events).unwrap().status(), 204);
}
