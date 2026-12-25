//! Starts helper programs without a console window and stops them on cancel.
use crate::{Result, Task};
use std::{
    io::{BufRead, BufReader, Read},
    path::Path,
    process::{Child, Command, Stdio},
    sync::atomic::{AtomicBool, Ordering::Relaxed},
    time::Duration,
};

/// Set by the command line, where Ctrl+C must reach the helper programs too.
pub static IN_TERMINAL: AtomicBool = AtomicBool::new(false);

pub fn command(program: impl AsRef<std::ffi::OsStr>) -> Command {
    #[allow(unused_mut)]
    let mut c = Command::new(&program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    // An AppImage points these at its own files, which breaks system programs.
    #[cfg(target_os = "linux")]
    if std::env::var_os("APPIMAGE").is_some() {
        for v in ["LD_LIBRARY_PATH", "LD_PRELOAD", "PYTHONHOME", "PYTHONPATH", "GDK_PIXBUF_MODULE_FILE", "GTK_PATH"] {
            c.env_remove(v);
        }
    }
    // The static FFmpeg crashes on every .ts file when it loads the encoding
    // tables of the system. yt-dlp hands this on to the FFmpeg that it starts.
    #[cfg(target_os = "linux")]
    if Path::new(&program).file_stem().is_some_and(|n| ["ffmpeg", "ffprobe", "yt-dlp"].iter().any(|t| n.to_string_lossy().starts_with(t))) {
        c.env("GCONV_PATH", "/nonexistent");
    }
    c.stdin(Stdio::null());
    c
}

/// Ends a program and everything it started. yt-dlp for Windows and Linux is a
/// small program that starts the real one, and that one starts FFmpeg.
fn stop(child: &mut Child) {
    #[cfg(windows)]
    {
        let root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
        let _ = command(Path::new(&root).join("System32").join("taskkill.exe"))
            .args(["/T", "/F", "/PID", &child.id().to_string()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    #[cfg(unix)]
    if !IN_TERMINAL.load(Relaxed) {
        // SAFETY: only sends a signal. The child leads its own group and has
        // not been waited for, so the number still belongs to it.
        unsafe { libc::kill(-(child.id() as i32), libc::SIGKILL) };
    }
    let _ = child.kill();
    let _ = child.wait();
}

/// Runs a program to its end. `line` sees every line it prints. On failure the
/// error is the end of what it wrote to stderr.
pub fn run(mut c: Command, dir: &Path, task: &Task, line: impl FnMut(&str) + Send) -> Result<()> {
    task.check()?;
    #[cfg(unix)]
    if !IN_TERMINAL.load(Relaxed) {
        std::os::unix::process::CommandExt::process_group(&mut c, 0);
    }
    let mut child = c
        .current_dir(dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("convert:{e}"))?;
    let (out, mut err) = (child.stdout.take().unwrap(), child.stderr.take().unwrap());
    std::thread::scope(|s| {
        let mut line = line;
        s.spawn(move || {
            for l in BufReader::new(out).split(b'\n').map_while(|l| l.ok()) {
                line(String::from_utf8_lossy(&l).trim());
            }
        });
        let log = s.spawn(move || {
            let mut tail: Vec<u8> = vec![];
            let mut buf = [0; 4096];
            while let Ok(n @ 1..) = err.read(&mut buf) {
                tail.extend(&buf[..n]);
                let extra = tail.len().saturating_sub(8000);
                tail.drain(..extra);
            }
            String::from_utf8_lossy(&tail).into_owned()
        });
        let status = loop {
            if task.check().is_err() {
                stop(&mut child);
                break None;
            }
            match child.try_wait() {
                Ok(Some(s)) => break Some(s),
                Ok(None) => std::thread::sleep(Duration::from_millis(40)),
                Err(_) => break None,
            }
        };
        let log = log.join().unwrap_or_default();
        task.check()?;
        if status.is_some_and(|s| s.success()) { Ok(()) } else { Err(log) }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;
    fn cancelled_after(c: Command, wait: Duration) -> Duration {
        let task = Task::default();
        let flag = task.cancel.clone();
        let stop = std::thread::spawn(move || {
            std::thread::sleep(wait);
            flag.store(true, std::sync::atomic::Ordering::Relaxed);
            Instant::now()
        });
        assert_eq!(run(c, Path::new("."), &task, |_| {}).unwrap_err(), "cancelled");
        stop.join().unwrap().elapsed()
    }
    #[cfg(unix)]
    fn sh(s: &str) -> Command {
        let mut c = command("sh");
        c.args(["-c", s]);
        c
    }
    #[cfg(unix)]
    #[test]
    fn output_and_errors() {
        let mut seen = vec![];
        run(sh("echo one; echo two"), Path::new("."), &Task::default(), |l| seen.push(l.to_owned())).unwrap();
        assert_eq!(seen, ["one", "two"]);
        assert_eq!(run(sh("echo bad >&2; exit 3"), Path::new("."), &Task::default(), |_| {}).unwrap_err().trim(), "bad");
    }
    /// yt-dlp is a program that starts a second one, which does the work.
    #[test]
    fn stop_ends_the_programs_a_program_started() {
        #[cfg(unix)]
        let c = sh("sleep 20; echo end");
        #[cfg(windows)]
        let c = {
            let mut c = command("cmd");
            c.args(["/c", "ping -n 20 127.0.0.1 & echo end"]);
            c
        };
        let took = cancelled_after(c, Duration::from_millis(700));
        assert!(took < Duration::from_secs(5), "{took:?}");
    }
}
