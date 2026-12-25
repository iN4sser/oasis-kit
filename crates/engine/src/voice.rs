//! Records the microphone to a WAV file.
use crate::{Result, publish};
use cpal::{
    SampleFormat,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicU32, Ordering::Relaxed},
        mpsc,
    },
};

fn name(d: &cpal::Device) -> String {
    d.description().map(|d| d.name().to_owned()).unwrap_or_default()
}
/// Names of the microphones. The first one is the system default.
pub fn devices() -> Vec<String> {
    let host = cpal::default_host();
    let mut list: Vec<String> = host.default_input_device().iter().map(name).collect();
    for n in host.input_devices().into_iter().flatten().map(|d| name(&d)) {
        if !n.is_empty() && !list.contains(&n) {
            list.push(n);
        }
    }
    list
}

pub struct Recorder {
    stop: mpsc::Sender<()>,
    thread: std::thread::JoinHandle<Result<()>>,
    level: Arc<AtomicU32>,
    dir: tempfile::TempDir,
    file: PathBuf,
}
type Writer = Arc<Mutex<Option<hound::WavWriter<std::io::BufWriter<std::fs::File>>>>>;
impl Recorder {
    pub fn start(device: &str, output: &Path) -> Result<Self> {
        std::fs::create_dir_all(output).map_err(|_| "save")?;
        let dir = crate::scratch(output)?;
        let file = dir.path().join(format!("Voice {}.wav", crate::screen::stamp()));
        let level = Arc::new(AtomicU32::new(0));
        let (stop, stopped) = mpsc::channel();
        let (ready, started) = mpsc::channel();
        let (path, meter, wanted) = (file.clone(), level.clone(), device.to_owned());
        // The audio stream has to stay on the thread that made it.
        let thread = std::thread::spawn(move || {
            let opened = open(&wanted, &path, meter);
            let (stream, writer) = match opened {
                Ok(x) => {
                    let _ = ready.send(Ok(()));
                    x
                }
                Err(e) => {
                    let _ = ready.send(Err(e.clone()));
                    return Err(e);
                }
            };
            let _ = stopped.recv();
            drop(stream);
            let w = writer.lock().unwrap().take().ok_or("microphone")?;
            w.finalize().map_err(|_| "save".into())
        });
        started.recv().map_err(|_| "microphone")??;
        Ok(Self { stop, thread, level, dir, file })
    }
    /// Loudness since the last call, from 0 to 1.
    pub fn level(&self) -> f32 {
        f32::from_bits(self.level.swap(0, Relaxed))
    }
    pub fn finish(self, output: &Path) -> Result<PathBuf> {
        let _ = self.stop.send(());
        self.thread.join().map_err(|_| "microphone")??;
        let result = publish(&self.file, output);
        drop(self.dir);
        result
    }
}
fn open(wanted: &str, path: &Path, level: Arc<AtomicU32>) -> Result<(cpal::Stream, Writer)> {
    let host = cpal::default_host();
    let device = host
        .input_devices()
        .map_err(|_| "microphone")?
        .find(|d| name(d) == wanted)
        .or_else(|| host.default_input_device())
        .ok_or("microphone")?;
    let config = device.default_input_config().map_err(|_| "microphone")?;
    let spec = hound::WavSpec {
        channels: config.channels(),
        sample_rate: config.sample_rate(),
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let writer: Writer = Arc::new(Mutex::new(Some(hound::WavWriter::create(path, spec).map_err(|_| "save")?)));
    let out = writer.clone();
    let push = move |samples: &mut dyn Iterator<Item = f32>| {
        let mut peak = f32::from_bits(level.load(Relaxed));
        if let Some(w) = out.lock().unwrap().as_mut() {
            for s in samples {
                peak = peak.max(s.abs());
                let _ = w.write_sample((s.clamp(-1., 1.) * 32767.) as i16);
            }
        }
        level.store(peak.min(1.).to_bits(), Relaxed);
    };
    let fail = |_| {};
    let c = config.config();
    let stream = match config.sample_format() {
        SampleFormat::F32 => device.build_input_stream(c, move |d: &[f32], _: &_| push(&mut d.iter().copied()), fail, None),
        SampleFormat::I16 => device.build_input_stream(c, move |d: &[i16], _: &_| push(&mut d.iter().map(|s| *s as f32 / 32768.)), fail, None),
        SampleFormat::I32 => device.build_input_stream(c, move |d: &[i32], _: &_| push(&mut d.iter().map(|s| *s as f32 / 2147483648.)), fail, None),
        SampleFormat::U8 => device.build_input_stream(c, move |d: &[u8], _: &_| push(&mut d.iter().map(|s| (*s as f32 - 128.) / 128.)), fail, None),
        _ => return Err("microphone".into()),
    }
    .map_err(|_| "microphone")?;
    stream.play().map_err(|_| "microphone")?;
    Ok((stream, writer))
}
