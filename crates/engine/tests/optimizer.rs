//! Turns the settings of the optimizer on and back.
use oasis_catalog::tune::TWEAKS;
use oasis_engine::tune;

fn home() -> std::path::PathBuf {
    let home = std::env::temp_dir().join(format!("oasis-kit-tune-{}", std::process::id()));
    // SAFETY: on every system only one test of this program runs.
    unsafe { std::env::set_var("OASIS_KIT_HOME", &home) };
    home
}
fn there_and_back(list: &[String]) {
    let all = |on: bool| list.iter().map(|t| (t.clone(), on)).collect::<Vec<_>>();
    let first = tune::state();
    let now = tune::apply(&all(true)).unwrap();
    println!("on before: {first:?}\non now: {now:?}");
    assert!(!list.is_empty() && list.iter().all(|t| now.contains(t)));
    assert_eq!(tune::changed().len(), list.len());
    assert_eq!(tune::apply(&all(false)).unwrap(), first);
    assert!(tune::changed().is_empty());
}

/// Changes the settings of this computer, so it runs only when asked:
/// cargo test --test optimizer -- --ignored
#[cfg(any(windows, target_os = "macos"))]
#[test]
#[ignore]
fn real_settings() {
    home();
    // Without full rights a Mac would show a window and wait for a person.
    #[cfg(unix)]
    let mine = |admin: bool| admin == (unsafe { libc::geteuid() } == 0);
    #[cfg(windows)]
    let mine = |_: bool| true;
    let first = tune::state();
    let list: Vec<_> = TWEAKS.iter().filter(|t| t.system == std::env::consts::OS && mine(t.admin)).map(|t| t.id.to_owned()).filter(|t| !first.contains(t)).collect();
    there_and_back(&list);
}

/// On Linux a file stands in for the settings of Windows.
#[cfg(target_os = "linux")]
#[test]
fn rehearsal() {
    let home = home();
    // SAFETY: this is the only test of this program.
    unsafe { std::env::set_var("OASIS_KIT_SYSTEM", "windows") };
    std::fs::create_dir_all(&home).unwrap();
    let file = home.join("optimizer-rehearsal.json");
    let keys = [r"Control Panel\Desktop\WindowMetrics|MinAnimate", r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced|TaskbarAnimations"];
    let write = |a: &str, b: &str| std::fs::write(&file, serde_json::json!({ keys[0]: a, keys[1]: b }).to_string()).unwrap();
    write("1", "1");
    let list: Vec<_> = TWEAKS.iter().filter(|t| t.system == "windows").map(|t| t.id.to_owned()).collect();
    there_and_back(&list);

    // Half of a setting was written, then the person tried again. Undo still
    // knows what was there before the first attempt.
    write("0", "1");
    let one = |on| [("win-animation".to_owned(), on)];
    tune::apply(&one(true)).unwrap();
    tune::apply(&one(false)).unwrap();
    let now: serde_json::Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    assert_eq!((&now[keys[0]], &now[keys[1]]), (&"1".into(), &"1".into()));
    assert_eq!(tune::apply(&[("mac-dock".into(), true)]), Err("option".into()));
    std::fs::remove_dir_all(home).unwrap();
}
