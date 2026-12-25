//! The system optimizer: frees space and changes settings of Windows and macOS.
//!
//! A setting is one or more values in the registry or in the preferences. The
//! old values are saved before the first change, and turning a setting off
//! puts them back.
use crate::{Result, Task, files, settings};
use oasis_catalog::{tune, wire::Swept};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Sort {
    /// A 32-bit number in the registry, a whole number on a Mac.
    Number,
    Text,
    Bool,
    Float,
}
/// One value: where it is, its name, what it becomes and what sort it is.
#[derive(Clone, Copy, Debug)]
struct Value(&'static str, &'static str, &'static str, Sort);
use Sort::*;

macro_rules! current {
    ($path:literal) => {
        concat!(r"Software\Microsoft\Windows\CurrentVersion\", $path)
    };
}
const REPORTS: &str = "/Library/Application Support/CrashReporter/DiagnosticMessagesHistory.plist";

#[rustfmt::skip]
fn values(id: &str) -> &'static [Value] {
    match id {
        "win-menus" => &[Value(r"Control Panel\Desktop", "MenuShowDelay", "100", Text)],
        "win-transparency" => &[Value(current!(r"Themes\Personalize"), "EnableTransparency", "0", Number)],
        "win-animation" => &[
            Value(r"Control Panel\Desktop\WindowMetrics", "MinAnimate", "0", Text),
            Value(current!(r"Explorer\Advanced"), "TaskbarAnimations", "0", Number),
        ],
        "win-recording" => &[
            Value(r"System\GameConfigStore", "GameDVR_Enabled", "0", Number),
            Value(current!("GameDVR"), "AppCaptureEnabled", "0", Number),
        ],
        "win-sharing" => &[Value(r"SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization", "DODownloadMode", "0", Number)],
        "win-diagnostics" => &[Value(r"SOFTWARE\Policies\Microsoft\Windows\DataCollection", "AllowTelemetry", "1", Number)],
        "win-ads" => &[Value(current!("AdvertisingInfo"), "Enabled", "0", Number)],
        "win-tailored" => &[Value(current!("Privacy"), "TailoredExperiencesWithDiagnosticDataEnabled", "0", Number)],
        "win-suggestions" => &[
            Value(current!("ContentDeliveryManager"), "SubscribedContent-310093Enabled", "0", Number),
            Value(current!("ContentDeliveryManager"), "SubscribedContent-338388Enabled", "0", Number),
            Value(current!("ContentDeliveryManager"), "SubscribedContent-338389Enabled", "0", Number),
            Value(current!("ContentDeliveryManager"), "SubscribedContent-338393Enabled", "0", Number),
            Value(current!("ContentDeliveryManager"), "SubscribedContent-353694Enabled", "0", Number),
            Value(current!("ContentDeliveryManager"), "SubscribedContent-353696Enabled", "0", Number),
            Value(current!("ContentDeliveryManager"), "SystemPaneSuggestionsEnabled", "0", Number),
            Value(current!("ContentDeliveryManager"), "SilentInstalledAppsEnabled", "0", Number),
            Value(current!("ContentDeliveryManager"), "SoftLandingEnabled", "0", Number),
            Value(current!(r"Explorer\Advanced"), "Start_IrisRecommendations", "0", Number),
            Value(current!(r"Explorer\Advanced"), "ShowSyncProviderNotifications", "0", Number),
            Value(current!("UserProfileEngagement"), "ScoobeSystemSettingEnabled", "0", Number),
        ],
        "win-activity" => &[
            Value(r"SOFTWARE\Policies\Microsoft\Windows\System", "PublishUserActivities", "0", Number),
            Value(r"SOFTWARE\Policies\Microsoft\Windows\System", "UploadUserActivities", "0", Number),
        ],
        "win-typing" => &[
            Value(r"Software\Microsoft\InputPersonalization", "RestrictImplicitInkCollection", "1", Number),
            Value(r"Software\Microsoft\InputPersonalization", "RestrictImplicitTextCollection", "1", Number),
            Value(r"Software\Microsoft\InputPersonalization\TrainedDataStore", "HarvestContacts", "0", Number),
            Value(r"Software\Microsoft\Personalization\Settings", "AcceptedPrivacyPolicy", "0", Number),
        ],
        "win-language" => &[Value(r"Control Panel\International\User Profile", "HttpAcceptLanguageOptOut", "1", Number)],
        "win-feedback" => &[Value(r"Software\Microsoft\Siuf\Rules", "NumberOfSIUFInPeriod", "0", Number)],
        "win-launches" => &[Value(current!(r"Explorer\Advanced"), "Start_TrackProgs", "0", Number)],
        "win-speech" => &[Value(r"Software\Microsoft\Speech_OneCore\Settings\OnlineSpeechPrivacy", "HasAccepted", "0", Number)],
        "win-recall" => &[Value(r"SOFTWARE\Policies\Microsoft\Windows\WindowsAI", "DisableAIDataAnalysis", "1", Number)],

        "mac-windows" => &[
            Value("NSGlobalDomain", "NSAutomaticWindowAnimationsEnabled", "0", Bool),
            Value("NSGlobalDomain", "NSWindowResizeTime", "0.001", Float),
        ],
        "mac-dock" => &[
            Value("com.apple.dock", "launchanim", "0", Bool),
            Value("com.apple.dock", "expose-animation-duration", "0.1", Float),
            Value("com.apple.dock", "autohide-time-modifier", "0.2", Float),
        ],
        "mac-finder" => &[Value("com.apple.finder", "DisableAllAnimations", "1", Bool)],
        "mac-network" => &[Value("com.apple.desktopservices", "DSDontWriteNetworkStores", "1", Bool)],
        "mac-diagnostics" => &[Value(REPORTS, "AutoSubmit", "0", Bool), Value(REPORTS, "ThirdPartyDataSubmit", "0", Bool)],
        "mac-siri" => &[Value("com.apple.assistant.support", "Siri Data Sharing Opt-In Status", "2", Number)],
        "mac-ads" => &[Value("com.apple.AdLib", "allowApplePersonalizedAdvertising", "0", Bool)],
        _ => &[],
    }
}

/// The system whose settings are shown. A debug build can rehearse another one.
pub fn system() -> String {
    std::env::var("OASIS_KIT_SYSTEM").ok().filter(|_| cfg!(debug_assertions)).unwrap_or(std::env::consts::OS.into())
}
fn same(v: &Value, now: Option<&str>) -> bool {
    match (now, v.3) {
        // A stricter value than ours, set by an organization, counts as on.
        (Some("0"), _) if v.1 == "AllowTelemetry" => true,
        (Some("99" | "100"), _) if v.1 == "DODownloadMode" => true,
        (Some(now), Float) => now.parse::<f64>().is_ok_and(|n| (n - v.2.parse::<f64>().unwrap()).abs() < 1e-4),
        (now, _) => now == Some(v.2),
    }
}
fn is_on(t: &tune::Tweak) -> bool {
    values(t.id).iter().all(|v| same(v, place::read(v, t.admin).as_deref()))
}
/// The settings that are on now, whoever turned them on.
pub fn state() -> Vec<String> {
    let system = system();
    tune::TWEAKS.iter().filter(|t| t.system == system && is_on(t)).map(|t| t.id.to_owned()).collect()
}

const BEFORE: &str = "optimizer-before.json";
type Before = BTreeMap<String, Vec<Option<String>>>;
fn before() -> Before {
    fs::read(settings::config_dir().join(BEFORE)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}
/// The settings this app turned on, for "Undo all changes".
pub fn changed() -> Vec<String> {
    let on = state();
    before().into_keys().filter(|id| on.contains(id)).collect()
}

/// Turns settings on or off. Values that belong to the whole computer go
/// first, because a person who says no there expects that nothing changes.
pub fn apply(changes: &[(String, bool)]) -> Result<Vec<String>> {
    let system = system();
    let mut old = before();
    let mut steps = vec![];
    for (id, on) in changes {
        let t = tune::find(id).filter(|t| t.system == system).ok_or("option")?;
        if is_on(t) == *on {
            continue;
        }
        let list = values(id);
        let new: Vec<Option<String>> = if *on {
            // A value that is ours already comes from an attempt that stopped
            // halfway, so what was saved then is still the right one.
            let saved = old.get(id).filter(|o| o.len() == list.len()).cloned();
            let now = list.iter().enumerate().map(|(i, v)| {
                let now = place::read(v, t.admin);
                saved.as_ref().filter(|_| same(v, now.as_deref())).map_or(now, |s| s[i].clone())
            });
            old.insert(id.clone(), now.collect());
            list.iter().map(|v| Some(v.2.to_owned())).collect()
        } else {
            // Without a saved value, the system goes back to its own default.
            old.get(id).filter(|o| o.len() == list.len()).cloned().unwrap_or(vec![None; list.len()])
        };
        steps.push((t, new, *on));
    }
    settings::write(BEFORE, &old)?;
    let (admin, own): (Vec<_>, Vec<_>) = steps.iter().partition(|s| s.0.admin);
    if !admin.is_empty() {
        place::write_as_admin(&admin.iter().map(|s| (s.0.id, s.1.clone())).collect::<Vec<_>>())?;
    }
    let mut failed = false;
    for (t, new, _) in &own {
        for (v, n) in values(t.id).iter().zip(new) {
            failed |= place::write(v, n.as_deref()).is_err();
        }
    }
    place::refresh(&steps.iter().map(|s| s.0.id).collect::<Vec<_>>());
    failed |= steps.iter().any(|(t, _, on)| *on && !is_on(t));
    if failed { Err("setting".into()) } else { Ok(state()) }
}

/// `id=1,-`: the values of one setting, where a dash removes a value.
/// Only made and read for settings of the whole computer.
#[cfg_attr(not(windows), allow(dead_code))]
fn pack(id: &str, new: &[Option<String>]) -> String {
    format!("{id}={}", new.iter().map(|n| n.as_deref().unwrap_or("-")).collect::<Vec<_>>().join(","))
}
fn unpack(s: &str) -> Option<(&'static tune::Tweak, Vec<Option<String>>)> {
    let (id, rest) = s.split_once('=')?;
    let t = tune::find(id).filter(|t| t.admin && t.system == "windows")?;
    let new = rest.split(',').map(|n| if n == "-" { Some(None) } else { n.parse::<u32>().ok().map(|n| Some(n.to_string())) });
    let new: Vec<_> = new.collect::<Option<_>>()?;
    (new.len() == values(id).len()).then_some((t, new))
}
/// The part that Windows runs after the person allowed it. It accepts only
/// known settings and plain numbers, and touches nothing else.
pub fn run_as_admin(args: &[String]) -> bool {
    let Some(list) = args.iter().map(|a| unpack(a)).collect::<Option<Vec<_>>>() else { return false };
    list.iter().all(|(t, new)| values(t.id).iter().zip(new).all(|(v, n)| place::write_shared(v, n.as_deref()).is_ok()))
}

#[cfg(windows)]
mod place {
    use super::*;
    use winreg::{RegKey, enums::*};

    pub fn read(v: &Value, admin: bool) -> Option<String> {
        let root = RegKey::predef(if admin { HKEY_LOCAL_MACHINE } else { HKEY_CURRENT_USER });
        let key = root.open_subkey(v.0).ok()?;
        match v.3 {
            Text => key.get_value(v.1).ok(),
            _ => key.get_value::<u32, _>(v.1).ok().map(|n| n.to_string()),
        }
    }
    fn set(root: RegKey, v: &Value, new: Option<&str>) -> Result<()> {
        let Some(new) = new else {
            // Nothing to remove is fine too.
            return match root.open_subkey_with_flags(v.0, KEY_SET_VALUE).and_then(|k| k.delete_value(v.1)) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err("setting".into()),
                _ => Ok(()),
            };
        };
        let key = root.create_subkey_with_flags(v.0, KEY_SET_VALUE).map_err(|_| "setting")?.0;
        match v.3 {
            Text => key.set_value(v.1, &new),
            _ => key.set_value(v.1, &new.parse::<u32>().map_err(|_| "setting")?),
        }
        .map_err(|_| "setting".into())
    }
    pub fn write(v: &Value, new: Option<&str>) -> Result<()> {
        set(RegKey::predef(HKEY_CURRENT_USER), v, new)
    }
    pub fn write_shared(v: &Value, new: Option<&str>) -> Result<()> {
        set(RegKey::predef(HKEY_LOCAL_MACHINE), v, new)
    }
    /// Starts this app once more with the rights of an administrator.
    pub fn write_as_admin(list: &[(&str, Vec<Option<String>>)]) -> Result<()> {
        let args: Vec<String> = list.iter().map(|(id, new)| pack(id, new)).collect();
        // Tests name the app here, because they are a program of their own.
        let app = std::env::var_os("OASIS_KIT_EXE").filter(|_| cfg!(debug_assertions)).map(PathBuf::from);
        // Someone who runs the app as administrator needs no second question.
        if app.is_none() && run_as_admin(&args) {
            return Ok(());
        }
        let quote = |s: &str| format!("'{}'", s.replace('\'', "''"));
        let exe = app.map_or_else(std::env::current_exe, Ok).map_err(|_| "admin")?;
        let args = args.iter().map(|a| quote(a)).collect::<Vec<_>>().join(",");
        let script = format!(
            "$ErrorActionPreference='Stop'; $p = Start-Process -FilePath {} -ArgumentList 'system-settings',{args} -Verb RunAs -WindowStyle Hidden -Wait -PassThru; exit $p.ExitCode",
            quote(&exe.to_string_lossy())
        );
        let root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
        let shell = Path::new(&root).join(r"System32\WindowsPowerShell\v1.0\powershell.exe");
        let done = crate::process::command(shell).args(["-NoProfile", "-NonInteractive", "-Command", &script]).output();
        if done.is_ok_and(|o| o.status.success()) { Ok(()) } else { Err("admin".into()) }
    }
    pub fn refresh(_: &[&str]) {}
}

#[cfg(target_os = "macos")]
mod place {
    use super::*;
    fn defaults(args: &[&str]) -> Option<String> {
        let o = crate::process::command("/usr/bin/defaults").args(args).output().ok()?;
        o.status.success().then(|| String::from_utf8_lossy(&o.stdout).trim().to_owned())
    }
    pub fn read(v: &Value, _: bool) -> Option<String> {
        defaults(&["read", v.0, v.1])
    }
    fn words<'a>(v: &Value, new: Option<&'a str>) -> Vec<&'a str> {
        match (new, v.3) {
            (None, _) => vec![],
            (Some(n), Bool) => vec!["-bool", if n == "1" { "true" } else { "false" }],
            (Some(n), Float) => vec!["-float", n],
            (Some(n), Number) => vec!["-int", n],
            (Some(n), Text) => vec!["-string", n],
        }
    }
    pub fn write(v: &Value, new: Option<&str>) -> Result<()> {
        if new.is_none() && read(v, false).is_none() {
            return Ok(());
        }
        let mut args = vec![if new.is_some() { "write" } else { "delete" }, v.0, v.1];
        args.extend(words(v, new));
        defaults(&args).map(|_| ()).ok_or("setting".into())
    }
    pub fn write_shared(_: &Value, _: Option<&str>) -> Result<()> {
        Err("setting".into())
    }
    pub fn write_as_admin(list: &[(&str, Vec<Option<String>>)]) -> Result<()> {
        let mut script = vec![];
        for (id, new) in list {
            for (v, n) in values(id).iter().zip(new) {
                // Only numbers go into a line that runs with full rights.
                if n.as_ref().is_some_and(|n| n.parse::<u32>().is_err()) {
                    return Err("setting".into());
                }
                let verb = if n.is_some() { "write" } else { "delete" };
                let end = if n.is_some() { "" } else { " || true" };
                script.push(format!("/usr/bin/defaults {verb} '{}' '{}' {}{end}", v.0, v.1, words(v, n.as_deref()).join(" ")));
            }
        }
        script.push(format!("/bin/chmod 644 '{REPORTS}'; /usr/bin/chgrp admin '{REPORTS}'"));
        let script = script.join("; ");
        // SAFETY: only asks who runs the app.
        let done = if unsafe { libc::geteuid() } == 0 {
            crate::process::command("/bin/sh").args(["-c", &script]).output()
        } else {
            let ask = "Oasis Kit needs your permission to change a setting of this Mac. يحتاج Oasis Kit إلى إذنك لتغيير إعداد في هذا الجهاز.";
            crate::process::command("/usr/bin/osascript")
                .args(["-e", &format!("do shell script \"{script}\" with prompt \"{ask}\" with administrator privileges")])
                .output()
        };
        if done.is_ok_and(|o| o.status.success()) { Ok(()) } else { Err("admin".into()) }
    }
    /// The Dock and Finder read their settings only when they start.
    pub fn refresh(ids: &[&str]) {
        for (id, app) in [("mac-dock", "Dock"), ("mac-finder", "Finder")] {
            if ids.contains(&id) {
                let _ = crate::process::command("/usr/bin/killall").arg(app).output();
            }
        }
    }
}

/// Linux doesn't offer this tool. A file stands in for the settings, so the
/// rest can be tested there.
#[cfg(not(any(windows, target_os = "macos")))]
mod place {
    use super::*;
    const FILE: &str = "optimizer-rehearsal.json";
    fn all() -> BTreeMap<String, String> {
        fs::read(settings::config_dir().join(FILE)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }
    pub fn read(v: &Value, _: bool) -> Option<String> {
        all().remove(&format!("{}|{}", v.0, v.1))
    }
    pub fn write(v: &Value, new: Option<&str>) -> Result<()> {
        let mut map = all();
        let key = format!("{}|{}", v.0, v.1);
        match new {
            Some(n) => map.insert(key, n.into()),
            None => map.remove(&key),
        };
        settings::write(FILE, &map)
    }
    pub fn write_shared(v: &Value, new: Option<&str>) -> Result<()> {
        write(v, new)
    }
    pub fn write_as_admin(list: &[(&str, Vec<Option<String>>)]) -> Result<()> {
        let args: Vec<String> = list.iter().map(|(id, new)| pack(id, new)).collect();
        if args.iter().any(|a| a.starts_with("mac-")) {
            return list.iter().try_for_each(|(id, new)| values(id).iter().zip(new).try_for_each(|(v, n)| write(v, n.as_deref())));
        }
        if run_as_admin(&args) { Ok(()) } else { Err("admin".into()) }
    }
    pub fn refresh(_: &[&str]) {}
}

/// Where apps keep what they can make again.
pub struct Base {
    pub system: String,
    /// `AppData\Local` or `Library`.
    pub data: PathBuf,
    pub temp: PathBuf,
}
impl Base {
    pub fn here() -> Result<Self> {
        let system = system();
        let data = if cfg!(target_os = "macos") { dirs::home_dir().map(|h| h.join("Library")) } else { dirs::data_local_dir() };
        let test = std::env::var_os("OASIS_KIT_SWEEP").filter(|_| cfg!(debug_assertions)).map(PathBuf::from);
        let temp = test.as_ref().map(|t| t.join("Temp")).unwrap_or_else(std::env::temp_dir);
        Ok(Self { system, data: test.or(data).ok_or("folder")?, temp })
    }
}
/// A folder to empty. `day`: leave what was touched in the last 24 hours.
struct Spot {
    dir: PathBuf,
    day: bool,
}
/// Browser, its folder on Windows, its folder on a Mac, its programs.
const BROWSERS: [(&str, &str, &str, [&str; 2]); 4] = [
    ("Chrome", "Google/Chrome/User Data", "Caches/Google/Chrome", ["chrome.exe", "Google Chrome"]),
    ("Edge", "Microsoft/Edge/User Data", "Caches/Microsoft Edge", ["msedge.exe", "Microsoft Edge"]),
    ("Brave", "BraveSoftware/Brave-Browser/User Data", "Caches/BraveSoftware/Brave-Browser", ["brave.exe", "Brave Browser"]),
    ("Firefox", "Mozilla/Firefox/Profiles", "Caches/Firefox/Profiles", ["firefox.exe", "firefox"]),
];
fn inside(dir: &Path) -> Vec<PathBuf> {
    fs::read_dir(dir).into_iter().flatten().flatten().filter(|e| !files::skip(e)).map(|e| e.path()).filter(|p| p.is_dir()).collect()
}
fn spots(id: &str, base: &Base, open: &[&str]) -> Vec<Spot> {
    let mac = base.system == "macos";
    let at = |list: &[&str], day: bool| list.iter().map(|p| Spot { dir: base.data.join(p), day }).collect();
    match (id, mac) {
        ("temp", false) => vec![Spot { dir: base.temp.clone(), day: true }],
        ("reports", false) => at(&["CrashDumps", "Microsoft/Windows/WER/ReportArchive", "Microsoft/Windows/WER/ReportQueue"], true),
        ("shaders", false) => at(&["D3DSCache", "NVIDIA/DXCache", "NVIDIA/GLCache", "AMD/DxCache", "AMD/DxcCache"], false),
        ("reports", true) => at(&["Logs"], true),
        ("xcode", true) => at(&["Developer/Xcode/DerivedData"], false),
        ("apps", true) => {
            // The system looks after its own caches, and browsers have their own line.
            let own = |n: &str| n.starts_with("com.apple.") || n.starts_with("io.github.in4sser") || ["Google", "Microsoft Edge", "BraveSoftware", "Firefox", "Mozilla", "CloudKit", "GeoServices", "PassKit", "FamilyCircle"].contains(&n);
            let list = inside(&base.data.join("Caches")).into_iter();
            list.filter(|p| !own(&p.file_name().unwrap_or_default().to_string_lossy())).map(|dir| Spot { dir, day: true }).collect()
        }
        ("browsers", _) => {
            let mut list = vec![];
            for (name, win, mac_dir, _) in BROWSERS.iter().filter(|b| !open.contains(&b.0)) {
                for profile in inside(&base.data.join(if mac { mac_dir } else { win })) {
                    let parts: &[&str] = if *name == "Firefox" { &["cache2", "startupCache"] } else { &["Cache", "Code Cache", "GPUCache"] };
                    list.extend(parts.iter().map(|p| Spot { dir: profile.join(p), day: false }).filter(|s| s.dir.is_dir()));
                }
            }
            list
        }
        _ => vec![],
    }
}
/// Browsers that run now. Their caches are in use, so they have to be closed first.
fn open_browsers(base: &Base) -> Vec<&'static str> {
    #[cfg(windows)]
    let list = {
        let root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
        crate::process::command(Path::new(&root).join(r"System32\tasklist.exe")).args(["/fo", "csv", "/nh"]).output()
    };
    #[cfg(not(windows))]
    let list = crate::process::command("ps").args(["-axco", "comm"]).output();
    let list = list.map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
    let running: Vec<&str> = list.lines().map(|l| l.split("\",\"").next().unwrap_or(l).trim().trim_matches('"')).collect();
    let mac = (base.system == "macos") as usize;
    BROWSERS.iter().filter(|b| running.iter().any(|r| r.eq_ignore_ascii_case(b.3[mac]))).map(|b| b.0).collect()
}

/// Walks one folder. With `remove`, deletes what it counts. Links are never followed.
fn walk(spot: &Spot, remove: bool, task: &Task) -> Result<u64> {
    let limit = SystemTime::now() - Duration::from_secs(24 * 3600);
    let old = |m: &fs::Metadata| !spot.day || m.modified().is_ok_and(|t| t < limit);
    let mut sum = 0;
    let mut todo = vec![spot.dir.clone()];
    let mut dirs = vec![];
    while let Some(d) = todo.pop() {
        task.check()?;
        for e in fs::read_dir(d).into_iter().flatten().flatten() {
            if files::skip(&e) {
                continue;
            }
            let Ok(m) = e.metadata() else { continue };
            if m.is_dir() {
                todo.push(e.path());
                if old(&m) {
                    dirs.push(e.path());
                }
            } else if m.is_file() && old(&m) && (!remove || fs::remove_file(e.path()).is_ok()) {
                sum += files::used(&m);
            }
        }
    }
    if remove {
        // The deepest first. A folder that still holds something stays.
        for d in dirs.iter().rev() {
            let _ = fs::remove_dir(d);
        }
    }
    Ok(sum)
}

pub fn scan(base: &Base, task: &Task) -> Result<Vec<Swept>> {
    let open = open_browsers(base);
    let list: Vec<_> = tune::SWEEPS.iter().filter(|s| s.system == base.system).collect();
    let mut out = vec![];
    for (i, s) in list.iter().enumerate() {
        let mut size = if s.id == "trash" { bin::size() } else { 0 };
        for spot in spots(s.id, base, &open) {
            size += walk(&spot, false, task)?;
        }
        let open = if s.id == "browsers" { open.iter().map(|b| b.to_string()).collect() } else { vec![] };
        out.push(Swept { id: s.id.into(), size, open });
        task.progress((i + 1) as f32 / list.len() as f32);
    }
    Ok(out)
}
/// Deletes for good and returns how much space that freed.
pub fn clean(ids: &[String], base: &Base, task: &Task) -> Result<u64> {
    let open = open_browsers(base);
    let mut sum = 0;
    for (i, id) in ids.iter().enumerate() {
        if !tune::SWEEPS.iter().any(|s| s.id == id && s.system == base.system) {
            return Err("option".into());
        }
        if id == "trash" {
            sum += bin::empty()?;
        }
        for spot in spots(id, base, &open) {
            sum += walk(&spot, true, task)?;
        }
        task.progress((i + 1) as f32 / ids.len() as f32);
    }
    Ok(sum)
}

#[cfg(windows)]
mod bin {
    use std::ptr::{null, null_mut};
    // Windows packs this structure on 32-bit systems only.
    #[repr(C)]
    #[cfg_attr(target_pointer_width = "32", repr(packed(1)))]
    struct Info {
        length: u32,
        size: i64,
        items: i64,
    }
    #[link(name = "shell32")]
    unsafe extern "system" {
        fn SHQueryRecycleBinW(root: *const u16, info: *mut Info) -> i32;
        fn SHEmptyRecycleBinW(window: *mut core::ffi::c_void, root: *const u16, flags: u32) -> i32;
    }
    pub fn size() -> u64 {
        let mut i = Info { length: size_of::<Info>() as u32, size: 0, items: 0 };
        // SAFETY: the structure has the size that it states. No root means every drive.
        if unsafe { SHQueryRecycleBinW(null(), &mut i) } == 0 { i.size.max(0) as u64 } else { 0 }
    }
    pub fn empty() -> crate::Result<u64> {
        let before = size();
        // SAFETY: no window and no root are allowed. 7: no question, no window, no sound.
        unsafe { SHEmptyRecycleBinW(null_mut(), null(), 7) };
        Ok(before.saturating_sub(size()))
    }
}
#[cfg(not(windows))]
mod bin {
    pub fn size() -> u64 {
        0
    }
    pub fn empty() -> crate::Result<u64> {
        Ok(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_setting_has_values() {
        for t in tune::TWEAKS {
            assert!(!values(t.id).is_empty(), "{}", t.id);
            // Only plain numbers may cross to the part with full rights.
            assert!(!t.admin || values(t.id).iter().all(|v| v.2.parse::<u32>().is_ok()), "{}", t.id);
        }
    }
    #[test]
    fn full_rights_accept_only_known_settings() {
        let (t, new) = unpack("win-activity=0,-").unwrap();
        assert_eq!((t.id, new), ("win-activity", vec![Some("0".into()), None]));
        for bad in ["win-activity=0", "win-activity=0,0,0", "win-activity=0,x", "win-ads=0", "win-activity", "../x=1", "win-recall=1;calc", "mac-diagnostics=0,0"] {
            assert!(unpack(bad).is_none(), "{bad}");
        }
        assert_eq!(pack("win-activity", &[Some("0".into()), None]), "win-activity=0,-");
    }
    fn put(p: &Path, days: u64) {
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, [7; 5000]).unwrap();
        let time = SystemTime::now() - Duration::from_secs(days * 86400 + 60);
        fs::File::options().write(true).open(p).unwrap().set_modified(time).unwrap();
    }
    #[test]
    fn cleaning_leaves_everything_else_alone() {
        let d = tempfile::tempdir().unwrap();
        let data = d.path().join("data");
        let gone = [
            "Temp/old/setup.tmp", "CrashDumps/app.dmp", "Google/Chrome/User Data/Default/Cache/Cache_Data/f_01",
            "Google/Chrome/User Data/Profile 1/Code Cache/js/x", "Mozilla/Firefox/Profiles/a.default/cache2/entries/x",
        ];
        let stay = [
            "Google/Chrome/User Data/Default/Cookies", "Google/Chrome/User Data/Default/Login Data",
            "Google/Chrome/User Data/Default/History", "D3DSCache/x/y", "Programs/app.exe",
        ];
        gone.iter().chain(&stay).for_each(|p| put(&data.join(p), 3));
        put(&data.join("Temp/new.tmp"), 0);
        put(&d.path().join("outside/photo.jpg"), 9);
        #[cfg(unix)]
        std::os::unix::fs::symlink(d.path().join("outside"), data.join("Temp/link")).unwrap();
        let base = Base { system: "windows".into(), data: data.clone(), temp: data.join("Temp") };
        let ids: Vec<String> = ["temp", "browsers", "reports"].map(String::from).to_vec();
        let found = scan(&base, &Task::default()).unwrap();
        let open = &found.iter().find(|s| s.id == "browsers").unwrap().open;
        assert!(found.iter().filter(|s| s.id != "trash").map(|s| s.size).sum::<u64>() > 0);
        assert!(gone.iter().all(|p| data.join(p).exists()), "looking must not delete");
        let freed = clean(&ids, &base, &Task::default()).unwrap();
        assert!(freed > 0);
        for p in gone.iter().filter(|p| !(open.iter().any(|o| p.contains(o.as_str())))) {
            assert!(!data.join(p).exists(), "{p}");
        }
        assert!(stay.iter().all(|p| data.join(p).exists()));
        assert!(data.join("Temp/new.tmp").exists() && data.join("Temp").exists());
        assert!(d.path().join("outside/photo.jpg").exists());
        assert_eq!(clean(&["home".into()], &base, &Task::default()), Err("option".into()));
    }
    #[test]
    fn cleaning_a_mac() {
        let d = tempfile::tempdir().unwrap();
        let data = d.path().to_owned();
        for p in ["Caches/com.spotify.client/a", "Logs/x.log", "Caches/com.apple.Safari/a", "Caches/Google/Chrome/Default/Cache/a", "Preferences/x.plist", "Application Support/x/db"] {
            put(&data.join(p), 2);
        }
        let base = Base { system: "macos".into(), data: data.clone(), temp: data.join("none") };
        clean(&["apps".into(), "reports".into()], &base, &Task::default()).unwrap();
        assert!(!data.join("Caches/com.spotify.client/a").exists() && !data.join("Logs/x.log").exists());
        for p in ["Caches/com.apple.Safari/a", "Caches/Google/Chrome/Default/Cache/a", "Preferences/x.plist", "Application Support/x/db"] {
            assert!(data.join(p).exists(), "{p}");
        }
    }
}
