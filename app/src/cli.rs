//! `oasis-kit run <tool> <file or link>... [key=value]` for scripts.
use oasis_catalog::{Component, Field, Job, Kind, Lang, TOOLS, find, quick, text};
use oasis_engine::{Task, components, settings};
use std::path::PathBuf;

const HELP: &str = "\
Oasis Kit

  oasis-kit                                   open the app
  oasis-kit list                              all tools and their options
  oasis-kit run <tool> <input>... [key=value] run a tool
  oasis-kit add <ffmpeg|ytdlp|cutout>         download a component
  oasis-kit --version

Options for run:
  output=<folder>   where results go (default: the folder in Settings)

Examples:
  oasis-kit run img-resize photo.jpg edge=800
  oasis-kit run dl-audio https://youtu.be/... quality=320
  oasis-kit run case \"hello there\" mode=upper";

/// None opens the window.
pub fn run() -> Option<i32> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    #[cfg(windows)]
    if !args.is_empty() {
        // A window program has no console until it asks for the parent's.
        unsafe extern "system" {
            fn AttachConsole(id: u32) -> i32;
        }
        unsafe { AttachConsole(u32::MAX) };
    }
    if !args.is_empty() {
        oasis_engine::process::IN_TERMINAL.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    match args.first().map(String::as_str)? {
        "run" => Some(tool(&args[1..])),
        "list" => {
            for t in TOOLS.iter().filter(|t| t.kind != Kind::Panel) {
                println!("{:<14} {}. {}", t.id, t.name.0, t.about.0);
                for f in t.fields {
                    match f {
                        Field::Choice { key, options, default, .. } => {
                            println!("{:<16}{key}={}  (default {default})", "", options.iter().map(|o| o.0).collect::<Vec<_>>().join("|"))
                        }
                        Field::Number { key, min, max, default, unit, .. } => {
                            println!("{:<16}{key}={min} to {max} {unit}  (default {default})", "")
                        }
                    }
                }
            }
            Some(0)
        }
        "add" => {
            let c = match args.get(1).map(String::as_str) {
                Some("ffmpeg") => Component::Ffmpeg,
                Some("ytdlp") => Component::Ytdlp,
                Some("cutout") => Component::Cutout,
                _ => return Some(fail("option")),
            };
            Some(match components::install(c, &Task::default()) {
                Ok(()) => {
                    println!("{} {}", c.name(), components::version(c).unwrap_or_default());
                    0
                }
                Err(e) => fail(&e),
            })
        }
        // Windows starts this after the person allowed it, see the optimizer.
        "system-settings" => Some(!oasis_engine::tune::run_as_admin(&args[1..]) as i32),
        "--version" | "-V" => {
            println!("Oasis Kit {}", env!("CARGO_PKG_VERSION"));
            Some(0)
        }
        "--help" | "-h" | "help" => {
            println!("{HELP}");
            Some(0)
        }
        // The system can add arguments of its own when it opens the app.
        _ => None,
    }
}
fn fail(code: &str) -> i32 {
    eprintln!("{}", text::error(code, Lang::En));
    1
}
fn tool(args: &[String]) -> i32 {
    let Some(t) = args.first().and_then(|id| find(id)) else { return fail("tool") };
    let mut job = Job { tool: t.id.into(), inputs: vec![], options: t.defaults() };
    let mut output = PathBuf::from(settings::load().output);
    for a in &args[1..] {
        match a.split_once('=') {
            Some(("output", v)) => output = PathBuf::from(v),
            Some((k, v)) if job.options.contains_key(k) => {
                job.options.insert(k.into(), v.into());
            }
            _ => job.inputs.push(a.clone()),
        }
    }
    if let Kind::Quick(_) = t.kind {
        return match quick::run(t.id, &job.inputs.join("\n"), &job.options, Lang::En) {
            Ok(s) => {
                println!("{s}");
                0
            }
            Err(e) => fail(e),
        };
    }
    if matches!(t.kind, Kind::File(_)) {
        for i in &mut job.inputs {
            if let Ok(p) = std::path::absolute(&*i) {
                *i = p.to_string_lossy().into_owned();
            }
        }
    }
    let output = std::path::absolute(&output).unwrap_or(output);
    match oasis_engine::run(&job, &output, &Task::default()) {
        Ok(files) => {
            for f in files {
                println!("{}", f.display());
            }
            0
        }
        Err(e) => fail(&e),
    }
}
