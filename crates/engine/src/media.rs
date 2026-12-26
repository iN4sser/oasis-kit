//! Video and audio work through FFmpeg.
use crate::{Options, Result, Task, components, extension, named, process};
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Debug, Default, Clone, Copy)]
pub struct Info {
    pub duration: f64,
    pub width: u32,
    pub height: u32,
    pub video: bool,
    pub audio: bool,
    /// Pictures per second, zero when unknown.
    pub fps: f64,
}
pub fn probe(src: &Path) -> Result<Info> {
    let out = process::command(components::program("ffprobe").ok_or("need-ffmpeg")?)
        .args(["-v", "error", "-protocol_whitelist", "file,pipe", "-show_entries"])
        .args(["format=duration:stream=codec_type,width,height,duration,avg_frame_rate:stream_disposition=attached_pic:stream_side_data=rotation", "-of", "json"])
        .arg(src)
        .output()
        .map_err(|_| "convert")?;
    let data: serde_json::Value = serde_json::from_slice(&out.stdout).map_err(|_| "type")?;
    let mut info = Info::default();
    let secs = |v: &serde_json::Value| v.as_str().and_then(|s| s.parse::<f64>().ok()).filter(|d| d.is_finite());
    info.duration = secs(&data["format"]["duration"]).unwrap_or_default();
    for s in data["streams"].as_array().into_iter().flatten() {
        // Cover art counts as a video stream, but it is only a picture.
        let cover = s["disposition"]["attached_pic"].as_i64() == Some(1);
        match s["codec_type"].as_str() {
            Some("video") if !cover && !info.video => {
                info.video = true;
                info.width = s["width"].as_u64().unwrap_or_default() as u32;
                info.height = s["height"].as_u64().unwrap_or_default() as u32;
                // Phones save a tall video lying on its side, with a note to turn it.
                let turns = s["side_data_list"].as_array().into_iter().flatten().find_map(|d| d["rotation"].as_f64()).unwrap_or_default();
                if (turns / 90.).round() as i64 % 2 != 0 {
                    std::mem::swap(&mut info.width, &mut info.height);
                }
                let rate = s["avg_frame_rate"].as_str().and_then(|r| r.split_once('/')).and_then(|(a, b)| Some(a.parse::<f64>().ok()? / b.parse::<f64>().ok()?));
                info.fps = rate.filter(|r| r.is_finite()).unwrap_or_default();
            }
            Some("audio") => info.audio = true,
            _ => {}
        }
        info.duration = info.duration.max(secs(&s["duration"]).unwrap_or_default());
    }
    Ok(info)
}

fn ffmpeg() -> Result<Command> {
    let mut c = process::command(components::program("ffmpeg").ok_or("need-ffmpeg")?);
    c.args(["-hide_banner", "-nostdin", "-v", "error", "-y", "-progress", "pipe:1", "-protocol_whitelist", "file,pipe"]);
    Ok(c)
}
/// Runs FFmpeg. `length` is the duration of the result in seconds.
fn go(c: Command, dir: &Path, length: f64, task: &Task) -> Result<()> {
    process::run(c, dir, task, |l| {
        if let Some(us) = l.strip_prefix("out_time_us=").and_then(|v| v.parse::<f64>().ok()) {
            task.progress((us / 1e6 / length.max(0.1)) as f32);
        }
    })
    .map_err(|e| {
        if e == "cancelled" {
            return e;
        }
        if e.contains("matches no streams") || e.contains("does not contain any stream") {
            return "track".into();
        }
        let last = e.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or_default();
        format!("convert:{}", last.chars().take(200).collect::<String>())
    })
}

const H264: [&str; 12] = [
    "-c:v", "libx264", "-preset", "veryfast", "-crf", "20", "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "192k",
];
const EVEN: &str = "pad=ceil(iw/2)*2:ceil(ih/2)*2";

fn turn(v: &str) -> &'static str {
    match v {
        "left" => "transpose=cclock",
        "half" => "hflip,vflip",
        "mirror" => "hflip",
        "flip" => "vflip",
        _ => "transpose=clock",
    }
}

pub(crate) fn edit(id: &str, src: &Path, o: &Options, dir: &Path, task: &Task) -> Result<PathBuf> {
    let info = probe(src)?;
    let audio_only = matches!(
        id,
        "extract" | "volume" | "normalize" | "denoise" | "mono" | "tempo" | "bass" | "fade" | "silence"
    );
    if (audio_only && !info.audio) || (!audio_only && !info.video && !matches!(id, "convert" | "trim")) {
        return Err("track".into());
    }
    let mut c = ffmpeg()?;
    let mut length = info.duration;
    match id {
        "convert" => return convert(src, o, info, dir, task),
        "fit" => return fit(src, o.number("mb")?, info, dir, task),
        "reframe" => return reframe(src, o.text("mode")? == "auto", info, dir, task),
        "trim" => {
            let (start, end) = (o.number("start")?, o.number("end")?);
            if end <= start || (info.duration > 0. && start >= info.duration) {
                return Err("time".into());
            }
            length = end - start;
            c.args(["-ss", &format!("{start:.3}"), "-t", &format!("{length:.3}"), "-i"]).arg(src);
            let ext = if info.video { "mp4" } else { "mp3" };
            let out = named(dir, src, "trim", ext);
            if info.video {
                c.args(["-map", "0:V:0", "-map", "0:a:0?", "-vf", EVEN]).args(H264).args(["-movflags", "+faststart"]);
            } else {
                c.args(["-map", "0:a:0", "-vn", "-c:a", "libmp3lame", "-q:a", "2"]);
            }
            c.arg(&out);
            go(c, dir, length, task)?;
            return Ok(out);
        }
        "frame" => {
            let at = o.number("time")?;
            let out = named(dir, src, "frame", "png");
            c.args(["-ss", &format!("{at:.3}"), "-i"]).arg(src);
            c.args(["-map", "0:V:0", "-frames:v", "1", "-update", "1"]).arg(&out);
            go(c, dir, 1., task)?;
            return if out.is_file() { Ok(out) } else { Err("time".into()) };
        }
        "gif" => {
            let (start, len) = (o.number("start")?, o.number("length")?);
            if info.duration > 0. && start >= info.duration {
                return Err("time".into());
            }
            let out = named(dir, src, "animation", "gif");
            let w = o.text("width")?;
            c.args(["-ss", &format!("{start:.3}"), "-t", &format!("{len:.3}"), "-i"]).arg(src);
            c.args(["-map", "0:V:0", "-an", "-loop", "0", "-vf"]);
            c.arg(format!("fps=15,scale='min({w},iw)':-1:flags=lanczos,split[a][b];[a]palettegen[p];[b][p]paletteuse"));
            c.arg(&out);
            go(c, dir, len, task)?;
            return Ok(out);
        }
        _ => {}
    }
    if id == "loop" {
        let n = o.number("times")?;
        length *= n;
        c.args(["-stream_loop", &format!("{}", n as u32 - 1)]);
    }
    c.arg("-i").arg(src);
    if audio_only {
        let mut ext = "mp3";
        let filter = match id {
            "volume" => format!("volume={:.3},alimiter=limit=0.97:level=false", o.number("percent")? / 100.),
            "normalize" => format!("loudnorm=I=-{}:TP=-1.5:LRA=11", o.text("level")?),
            "denoise" => format!("afftdn=nr={}:nf=-35:tn=1", o.text("level")?),
            "mono" => match o.text("channel")? {
                "left" => "pan=mono|c0=c0".into(),
                "right" => "pan=mono|c0=c1".into(),
                _ => "aformat=channel_layouts=mono".into(),
            },
            "tempo" => {
                let r = o.number("rate")?;
                length /= r;
                format!("atempo={r}")
            }
            "bass" => format!("bass=g={}:f=100,alimiter=limit=0.96:level=false", o.number("db")?),
            "fade" => {
                let (a, b) = (o.number("in")?, o.number("out")?);
                let from = (info.duration - b).max(0.);
                format!("afade=t=in:st=0:d={a},afade=t=out:st={from:.3}:d={b}")
            }
            "silence" => {
                let db = o.text("level")?;
                format!("silenceremove=start_periods=1:start_duration=0.05:start_threshold=-{db}dB:stop_periods=-1:stop_duration=0.7:stop_threshold=-{db}dB:stop_silence=0.2")
            }
            _ => {
                ext = o.text("format")?;
                "anull".into()
            }
        };
        let ext = ext.to_owned();
        let out = named(dir, src, if id == "extract" { "audio" } else { id }, &ext);
        c.args(["-map", "0:a:0", "-vn", "-af", &filter]);
        match ext.as_str() {
            "wav" => c.args(["-c:a", "pcm_s16le"]),
            "flac" => c.args(["-c:a", "flac"]),
            "m4a" => c.args(["-c:a", "aac", "-b:a", "192k"]),
            _ => c.args(["-ar", "48000", "-c:a", "libmp3lame", "-q:a", "2"]),
        };
        c.arg(&out);
        go(c, dir, length, task)?;
        return Ok(out);
    }
    let mut keep_audio = true;
    let filter = match id {
        "mute" => {
            keep_audio = false;
            "null".to_owned()
        }
        "compress" | "loop" => "null".into(),
        "speed" => {
            let r = o.number("rate")?;
            length /= r;
            if info.audio {
                c.args(["-af", &format!("atempo={r}")]);
            }
            format!("setpts=(PTS-STARTPTS)/{r}")
        }
        "fps" => format!("fps={}", o.text("fps")?),
        "vsize" => format!("scale=-2:{}", o.text("height")?),
        "vrotate" => turn(o.text("turn")?).into(),
        "vcrop" => {
            let (a, b) = o.text("ratio")?.split_once(':').ok_or("option")?;
            format!("crop='min(iw,ih*{a}/{b})':'min(ih,iw*{b}/{a})'")
        }
        _ => return Err("tool".into()),
    };
    let out = named(dir, src, id, "mp4");
    c.args(["-map", "0:V:0", "-vf", &format!("{filter},{EVEN}")]);
    if keep_audio {
        c.args(["-map", "0:a:0?"]);
    }
    c.args(H264);
    if id == "compress" {
        // A later value replaces the default quality.
        c.args(["-crf", o.text("level")?, "-b:a", "128k"]);
    }
    c.args(["-movflags", "+faststart"]).arg(&out);
    go(c, dir, length, task)?;
    Ok(out)
}

/// Puts videos one after the other. They may differ in size, speed and sound.
pub(crate) fn merge(files: &[PathBuf], o: &Options, dir: &Path, task: &Task) -> Result<PathBuf> {
    if files.len() < 2 {
        return Err("few".into());
    }
    let infos = files.iter().map(|f| probe(f)).collect::<Result<Vec<_>>>()?;
    if infos.iter().any(|i| !i.video || i.width == 0 || i.height == 0) {
        return Err("track".into());
    }
    let (w, h) = match o.text("size")? {
        "first" => (infos[0].width.next_multiple_of(2), infos[0].height.next_multiple_of(2)),
        size => size.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))).ok_or("option")?,
    };
    let fps = infos.iter().map(|i| i.fps).fold(0., f64::max);
    let fps = if fps > 0. { fps.clamp(10., 60.) } else { 30. };
    let sound = infos.iter().any(|i| i.audio);
    let fit = match o.text("fit")? {
        "fill" => format!("scale={w}:{h}:force_original_aspect_ratio=increase,crop={w}:{h}"),
        _ => format!("scale={w}:{h}:force_original_aspect_ratio=decrease,pad={w}:{h}:(ow-iw)/2:(oh-ih)/2"),
    };
    let mut c = ffmpeg()?;
    let (mut graph, mut parts) = (String::new(), String::new());
    for (i, (f, info)) in files.iter().zip(&infos).enumerate() {
        c.args(["-protocol_whitelist", "file,pipe", "-i"]).arg(f);
        graph += &format!("[{i}:V:0]scale=iw*sar:ih,setsar=1,{fit},setsar=1,fps={fps:.3}:start_time=0,format=yuv420p[v{i}];");
        parts += &format!("[v{i}]");
        if sound {
            // A video without sound gets silence, which lasts as long as its picture.
            graph += &match info.audio {
                true => format!("[{i}:a:0]aresample=48000:async=1:first_pts=0,aformat=sample_fmts=fltp:channel_layouts=stereo[a{i}];"),
                false => format!("anullsrc=r=48000:cl=stereo,atrim=duration=0.1,aformat=sample_fmts=fltp[a{i}];"),
            };
            parts += &format!("[a{i}]");
        }
    }
    graph += &format!("{parts}concat=n={}:v=1:a={}[v]{}", files.len(), sound as u8, if sound { "[a]" } else { "" });
    c.args(["-filter_complex", &graph, "-map", "[v]"]);
    if sound {
        c.args(["-map", "[a]"]);
    }
    let out = named(dir, &files[0], "merged", "mp4");
    c.args(H264).args(["-map_metadata", "-1", "-movflags", "+faststart"]).arg(&out);
    go(c, dir, infos.iter().map(|i| i.duration).sum(), task)?;
    Ok(out)
}

/// Some sites only have a higher resolution than the one asked for.
pub(crate) fn cap_height(file: PathBuf, quality: &str, dir: &Path, task: &Task) -> Result<PathBuf> {
    let limit: u32 = quality.parse().map_err(|_| "option")?;
    let info = probe(&file)?;
    // The quality of a vertical video is its width.
    if info.width.min(info.height) <= limit || info.width == 0 {
        return Ok(file);
    }
    let sub = dir.join("scaled");
    fs::create_dir_all(&sub).map_err(|_| "save")?;
    let out = sub.join(file.file_name().unwrap_or_default());
    let mut c = ffmpeg()?;
    let scale = if info.width > info.height { format!("scale=-2:{limit}") } else { format!("scale={limit}:-2") };
    c.arg("-i").arg(&file).args(["-map", "0:V:0", "-map", "0:a:0?", "-vf", &scale]).args(H264).arg(&out);
    go(c, dir, info.duration, task)?;
    Ok(out)
}

fn convert(src: &Path, o: &Options, info: Info, dir: &Path, task: &Task) -> Result<PathBuf> {
    let ext = o.text("format")?.to_owned();
    let q = match o.text("quality")? {
        "small" => 0,
        "high" => 2,
        _ => 1,
    };
    let out = named(dir, src, "converted", &ext);
    let subtitle = matches!(extension(src).as_str(), "srt" | "vtt" | "ass" | "ssa");
    let mut c = ffmpeg()?;
    c.arg("-i").arg(src).args(["-map_metadata", "-1"]);
    let rate = ["96k", "192k", "256k"][q];
    match ext.as_str() {
        "srt" | "vtt" | "ass" => {
            let codec = [("srt", "srt"), ("vtt", "webvtt"), ("ass", "ass")].iter().find(|x| x.0 == ext).unwrap().1;
            c.args(["-map", "0:s:0", "-c:s", codec]);
        }
        _ if subtitle => return Err("type".into()),
        "mp3" | "wav" | "flac" | "m4a" | "aac" | "opus" | "ogg" | "aiff" | "wma" | "ac3" => {
            if !info.audio {
                return Err("track".into());
            }
            let codec = match ext.as_str() {
                "mp3" => "libmp3lame",
                "wav" => "pcm_s16le",
                "flac" => "flac",
                "opus" => "libopus",
                "ogg" => "libvorbis",
                "aiff" => "pcm_s16be",
                "wma" => "wmav2",
                "ac3" => "ac3",
                _ => "aac",
            };
            c.args(["-map", "0:a:0", "-vn", "-c:a", codec]);
            match ext.as_str() {
                "wav" | "flac" | "aiff" => {}
                "ogg" => {
                    c.args(["-ac", "2", "-ar", "48000", "-q:a", ["2", "5", "8"][q]]);
                }
                _ => {
                    c.args(["-ac", "2", "-ar", "48000", "-b:a", rate]);
                }
            }
        }
        "png" | "jpg" | "webp" | "bmp" | "tiff" | "ico" | "avif" | "tga" | "ppm" => {
            if !info.video {
                return Err("track".into());
            }
            c.args(["-map", "0:V:0", "-an", "-frames:v", "1"]);
            match ext.as_str() {
                "ico" => c.args(["-vf", "scale=256:256:force_original_aspect_ratio=decrease"]),
                "jpg" => c.args(["-q:v", ["9", "4", "2"][q], "-pix_fmt", "yuvj444p", "-update", "1"]),
                "webp" => c.args(["-c:v", "libwebp", "-quality", ["60", "82", "95"][q]]),
                "avif" => c.args(["-c:v", "libaom-av1", "-still-picture", "1", "-cpu-used", "6", "-crf", ["38", "26", "15"][q]]),
                _ => c.args(["-update", "1"]),
            };
        }
        "gif" => {
            c.args(["-map", "0:V:0", "-an", "-loop", "0", "-vf"]).arg(format!(
                "fps={},scale='min({},iw)':-1:flags=lanczos,split[a][b];[a]palettegen[p];[b][p]paletteuse",
                [10, 15, 24][q], [320, 640, 960][q]
            ));
        }
        _ => {
            if !info.video {
                return Err("track".into());
            }
            c.args(["-map", "0:V:0", "-map", "0:a:0?", "-vf", EVEN, "-pix_fmt", "yuv420p"]);
            match ext.as_str() {
                "webm" => c.args(["-c:v", "libvpx-vp9", "-b:v", "0", "-crf", ["40", "32", "24"][q], "-deadline", "realtime", "-cpu-used", "5", "-row-mt", "1", "-c:a", "libopus", "-b:a", rate]),
                "ogv" => c.args(["-c:v", "libtheora", "-q:v", ["4", "7", "9"][q], "-c:a", "libvorbis"]),
                "avi" => c.args(["-c:v", "mpeg4", "-q:v", ["9", "5", "2"][q], "-c:a", "libmp3lame", "-b:a", rate]),
                _ => c.args(["-c:v", "libx264", "-preset", "veryfast", "-crf", ["29", "22", "17"][q], "-c:a", "aac", "-ar", "44100", "-b:a", rate]),
            };
            if matches!(ext.as_str(), "mp4" | "mov" | "m4v") {
                c.args(["-movflags", "+faststart"]);
            }
        }
    }
    c.arg(&out);
    go(c, dir, info.duration, task)?;
    Ok(out)
}

/// Two passes at a bit rate worked out from the length, lowered until it fits.
fn fit(src: &Path, mb: f64, info: Info, dir: &Path, task: &Task) -> Result<PathBuf> {
    if info.duration <= 0. {
        return Err("track".into());
    }
    let limit = mb * 1e6;
    let out = named(dir, src, "fit", "mp4");
    let total = limit * 8. * 0.965 / info.duration;
    let sound = if info.audio { (total * 0.15).clamp(32e3, 160e3) } else { 0. };
    let mut rate = (total - sound).min(60e6);
    for _ in 0..3 {
        if rate < 45e3 {
            break;
        }
        let edge = match rate as u64 {
            0..250_000 => 426,
            250_000..650_000 => 854,
            650_000..1_600_000 => 1280,
            1_600_000..4_500_000 => 1920,
            _ => 3840,
        };
        let vf = format!(
            "scale=w='min(iw,{edge})':h='min(ih,{edge})':force_original_aspect_ratio=decrease:force_divisible_by=2"
        );
        for pass in [1, 2] {
            let mut c = ffmpeg()?;
            c.arg("-i").arg(src).args(["-map", "0:V:0", "-vf", &vf, "-c:v", "libx264", "-preset", "veryfast"]);
            c.args(["-pix_fmt", "yuv420p", "-b:v", &format!("{rate:.0}"), "-passlogfile", "fit", "-pass", &pass.to_string()]);
            if pass == 1 {
                c.args(["-an", "-f", "null", "-"]);
            } else {
                if info.audio {
                    c.args(["-map", "0:a:0", "-c:a", "aac", "-ac", "2", "-b:a", &format!("{sound:.0}")]);
                }
                c.args(["-movflags", "+faststart"]).arg(&out);
            }
            go(c, dir, info.duration, &task.part(pass - 1, 2))?;
        }
        let actual = fs::metadata(&out).map_err(|_| "convert")?.len() as f64;
        if actual <= limit {
            return Ok(out);
        }
        rate *= 0.95 * limit / actual;
    }
    Err("fit".into())
}

/// Where the action is in one small grey frame, from 0 (left) to 1 (right).
fn focus(frame: &[u8], before: &[u8], last: f64) -> f64 {
    let (mut sum, mut total) = (0., 0.);
    for y in 4..50 {
        for x in 3..93 {
            let i = y * 96 + x;
            let motion = frame[i].abs_diff(before[i]).saturating_sub(12) as f64;
            let edge = frame[i].abs_diff(frame[i - 1]) as f64;
            let w = motion.min(100.).powi(2) + edge * 2.;
            sum += w * x as f64 / 95.;
            total += w;
        }
    }
    let target = if total > 1. { sum / total } else { 0.5 };
    // Small changes and jumps would make the picture shake.
    if (target - last).abs() < 0.04 { last } else { last + ((target - last) * 0.55).clamp(-0.15, 0.15) }
}
fn reframe(src: &Path, follow: bool, info: Info, dir: &Path, task: &Task) -> Result<PathBuf> {
    let mut pan = false;
    if follow {
        let mut c = ffmpeg()?;
        c.arg("-i").arg(src).args(["-map", "0:V:0", "-an", "-vf", "fps=2,scale=96:54,format=gray", "-f", "rawvideo", "motion.gray"]);
        go(c, dir, info.duration, &task.part(0, 4))?;
        let mut raw = fs::File::open(dir.join("motion.gray")).map_err(|_| "convert")?;
        let mut before = [0; 96 * 54];
        let mut frame = before;
        if raw.read_exact(&mut before).is_ok() {
            let mut script = std::io::BufWriter::new(fs::File::create(dir.join("pan.txt")).map_err(|_| "save")?);
            let (mut last, mut step) = (0.5, 0);
            while raw.read_exact(&mut frame).is_ok() {
                task.check()?;
                let next = focus(&frame, &before, last);
                for i in 1..=12 {
                    let x = last + (next - last) * i as f64 / 12.;
                    writeln!(script, "{:.5} crop@follow x 'clip(iw*{x:.5}-ow/2,0,iw-ow)';", step as f64 / 24.).map_err(|_| "save")?;
                    step += 1;
                }
                last = next;
                before = frame;
            }
            script.flush().map_err(|_| "save")?;
            pan = step > 0;
        }
    }
    let out = named(dir, src, "vertical", "mp4");
    let mut c = ffmpeg()?;
    let filter = format!(
        "{}crop@follow=w='trunc(min(iw,ih*9/16)/2)*2':h='trunc(min(ih,iw*16/9)/2)*2',scale=1080:1920:flags=bicubic,setsar=1",
        if pan { "sendcmd=f=pan.txt," } else { "" }
    );
    c.arg("-i").arg(src).args(["-map", "0:V:0", "-map", "0:a:0?", "-vf", &filter]);
    c.args(H264).args(["-movflags", "+faststart"]).arg(&out);
    go(c, dir, info.duration, task)?;
    Ok(out)
}
