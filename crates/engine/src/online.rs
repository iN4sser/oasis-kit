//! Downloads through yt-dlp. Only known sites and single public videos.
use crate::{Options, Result, Task, components, extension, media, process};
use std::path::{Path, PathBuf};

const SITES: [&str; 11] = [
    "youtube.com", "youtu.be", "tiktok.com", "instagram.com", "twitter.com", "x.com", "twitch.tv", "kick.com",
    "streamable.com", "dailymotion.com", "dai.ly",
];

/// Accepts https links to the supported sites and nothing else.
pub fn check_link(text: &str) -> Result<String> {
    let s = text.trim();
    let rest = s.strip_prefix("https://").or_else(|| s.strip_prefix("http://")).unwrap_or(s);
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (host, path) = rest.split_at(end);
    let host = host.to_ascii_lowercase();
    let known = SITES.iter().any(|d| host == *d || host.strip_suffix(d).is_some_and(|h| h.ends_with('.')));
    let clean = rest.is_ascii() && !rest.contains(|c: char| c.is_whitespace() || c.is_control());
    // A bare site or a profile has nothing to download.
    if !known || !clean || path.trim_matches('/').is_empty() || path.contains("/playlist") {
        return Err("link".into());
    }
    Ok(format!("https://{host}{path}"))
}

pub(crate) fn download(tool: &str, link: &str, o: &Options, dir: &Path, task: &Task) -> Result<PathBuf> {
    let link = check_link(link)?;
    let quality = o.text("quality")?;
    let video = tool == "dl-video";
    let mut last = String::new();
    // Some sites have no separate streams, so a combined file is the fallback.
    let formats: [String; 2] = if video {
        [
            format!("bv*[height<={quality}]+ba/b[height<={quality}]/bv*+ba/b"),
            format!("b[height<={quality}]/b"),
        ]
    } else {
        ["ba/b".into(), "b".into()]
    };
    for format in formats {
        let mut c = process::command(components::program("yt-dlp").ok_or("need-ytdlp")?);
        c.args([
            "--ignore-config", "--no-playlist", "--playlist-items", "1", "--no-colors", "--newline", "--progress",
            "--progress-template", "download:OASIS %(progress._percent_str)s", "--socket-timeout", "20", "--retries", "3",
            "--match-filter", "!is_live", "--windows-filenames", "-o", "%(title).80s [%(id)s].%(ext)s", "-f", &format,
        ]);
        if let Some(f) = components::program("ffmpeg") {
            c.arg("--ffmpeg-location").arg(f);
        }
        if let Some(d) = components::program("deno") {
            c.arg("--js-runtimes").arg(format!("deno:{}", d.display()));
        } else if components::program("node").is_some() {
            c.args(["--js-runtimes", "node"]);
        }
        if video {
            c.args(["-S", "vcodec:h264,acodec:aac", "--merge-output-format", "mp4", "--remux-video", "mp4"]);
        } else {
            c.args(["-x", "--audio-format", "mp3", "--audio-quality", &format!("{quality}K")]);
        }
        c.arg("--").arg(&link);
        let result = process::run(c, dir, task, |l| {
            if let Some(p) = l.strip_prefix("OASIS ").and_then(|p| p.trim().trim_end_matches('%').parse::<f32>().ok()) {
                task.progress(p / 100. * 0.95);
            }
        });
        match result {
            Ok(()) => {
                let want = if video { "mp4" } else { "mp3" };
                let file = std::fs::read_dir(dir)
                    .map_err(|_| "save")?
                    .flatten()
                    .map(|e| e.path())
                    .find(|p| extension(p) == want)
                    .ok_or("download")?;
                return if video { media::cap_height(file, quality, dir, task) } else { Ok(file) };
            }
            Err(e) if e == "cancelled" => return Err(e),
            Err(e) => {
                last = explain(&e);
                if last != "download" {
                    break;
                }
            }
        }
    }
    Err(last)
}
fn explain(log: &str) -> String {
    let l = log.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| l.contains(w));
    if has(&["not a bot", "captcha", "429"]) {
        "video-robot"
    } else if has(&["sign in", "log in", "login", "private", "cookies"]) {
        "video-private"
    } else if has(&["unavailable", "not available", "removed", "404", "no video"]) {
        "video-gone"
    } else if has(&["resolve", "timed out", "connection", "network", "proxy"]) {
        "network"
    } else {
        "download"
    }
    .into()
}

#[test]
fn robot_checks_are_not_private_videos() {
    assert_eq!(explain("ERROR: [youtube] x: Sign in to confirm you\u{2019}re not a bot. Use --cookies"), "video-robot");
    assert_eq!(explain("ERROR: [youtube] x: Private video. Sign in if you've been granted access"), "video-private");
}
#[test]
fn links() {
    for ok in [
        "https://www.youtube.com/watch?v=abcdefghijk", "youtu.be/abc", "https://vm.tiktok.com/ZM1/", "x.com/a/status/1",
        "https://clips.twitch.tv/Good", "http://m.youtube.com/shorts/abc?si=x",
    ] {
        assert!(check_link(ok).unwrap().starts_with("https://"), "{ok}");
    }
    for bad in [
        "", "https://youtube.com", "https://youtube.com.evil.test/watch", "https://evilyoutube.com/a", "file:///etc/passwd",
        "https://user@evil.test/youtube.com", "https://youtube.com/playlist?list=x", "https://x.com/a b", "--exec",
        "https://youtube.com@evil.test/watch",
    ] {
        assert!(check_link(bad).is_err(), "{bad}");
    }
}
