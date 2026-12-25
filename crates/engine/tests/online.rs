//! Needs the internet and services that can change, so it never blocks a change.
//! cargo test -p oasis-engine --test online -- --ignored
use oasis_catalog::{Job, find};
use oasis_engine::{Task, run, speed, translate};
use std::{
    sync::atomic::Ordering,
    time::{Duration, Instant},
};

#[test]
#[ignore]
fn translation() {
    let t = translate::translate("Good morning", "en", "ar").unwrap();
    assert!(t.contains("صباح"), "{t}");
}
#[test]
#[ignore]
fn internet_speed() {
    let s = speed::test(&Task::default(), |_| {}).unwrap();
    println!("{s:?}");
    assert!(s.down > 1. && s.up > 1. && s.ping > 0.);
}
#[test]
#[ignore]
fn downloads() {
    let out = tempfile::tempdir().unwrap();
    let mut failed = vec![];
    for (tool, link) in [
        ("dl-audio", "https://www.youtube.com/watch?v=jNQXAC9IVRw"),
        ("dl-video", "https://www.dailymotion.com/video/x5kesuj"),
        ("dl-video", "https://streamable.com/dnd1"),
    ] {
        let job = Job { tool: tool.into(), inputs: vec![link.into()], options: find(tool).unwrap().defaults() };
        match run(&job, out.path(), &Task::default()) {
            Ok(f) => println!("{link}: {} bytes", std::fs::metadata(&f[0]).unwrap().len()),
            // Data centers, where the automatic tests run, often get this answer.
            Err(e) if e == "video-robot" => println!("{link}: refused by the site's robot check"),
            Err(e) => failed.push(format!("{link}: {e}")),
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}
#[test]
#[ignore]
fn stop_a_download() {
    let out = tempfile::tempdir().unwrap();
    let task = Task::default();
    let flag = task.cancel.clone();
    let stop = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(4));
        flag.store(true, Ordering::Relaxed);
        Instant::now()
    });
    let link = "https://www.dailymotion.com/video/x5kesuj".into();
    let job = Job { tool: "dl-video".into(), inputs: vec![link], options: find("dl-video").unwrap().defaults() };
    let result = run(&job, out.path(), &task);
    let took = stop.join().unwrap().elapsed();
    println!("{result:?}, {took:?} after Stop");
    assert!(result.unwrap_err() == "cancelled" && took < Duration::from_secs(5));
    assert!(std::fs::read_dir(out.path()).unwrap().next().is_none(), "something stayed behind");
}
