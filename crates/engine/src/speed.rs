//! Internet speed test against Cloudflare's public endpoint.
use crate::{Result, Task, components};
use oasis_catalog::wire::Speed;
use std::{
    io::Read,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering::Relaxed},
    },
    time::{Duration, Instant},
};

const HOST: &str = "https://speed.cloudflare.com";
const TIME: Duration = Duration::from_secs(7);

pub fn test(task: &Task, step: impl FnMut(Speed)) -> Result<Speed> {
    test_at(HOST, TIME, task, step)
}
fn test_at(host: &str, time: Duration, task: &Task, mut step: impl FnMut(Speed)) -> Result<Speed> {
    let agent = components::agent();
    let mut s = Speed { ping: f64::MAX, ..Default::default() };
    // The first request also opens the connection, so it does not count.
    for i in 0..6 {
        task.check()?;
        let t = Instant::now();
        agent.get(format!("{host}/__down?bytes=0")).call().map_err(|_| "network")?.body_mut().read_to_vec().map_err(|_| "network")?;
        if i > 0 {
            s.ping = s.ping.min(t.elapsed().as_secs_f64() * 1000.);
        }
    }
    step(s);
    s.down = measure(&agent, host, time, false, task, |v| step(Speed { down: v, ..s }))?;
    s.up = measure(&agent, host, time, true, task, |v| step(Speed { up: v, ..s }))?;
    step(s);
    Ok(s)
}

/// Endless zeros that count themselves, for the upload.
struct Zeros(u64, Arc<AtomicU64>, Instant);
impl Read for Zeros {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if Instant::now() > self.2 {
            return Err(std::io::Error::other("time"));
        }
        let n = (buf.len() as u64).min(self.0) as usize;
        buf[..n].fill(0);
        self.0 -= n as u64;
        self.1.fetch_add(n as u64, Relaxed);
        Ok(n)
    }
}
/// Four connections at once. The first second is left out, speed still climbs.
fn measure(agent: &ureq::Agent, host: &str, time: Duration, up: bool, task: &Task, mut step: impl FnMut(f64)) -> Result<f64> {
    let bytes = Arc::new(AtomicU64::new(0));
    let failed = Arc::new(AtomicU64::new(0));
    let end = Instant::now() + time;
    let budget: u64 = if up { 10_000_000 } else { 25_000_000 };
    for _ in 0..4 {
        let (agent, host, bytes, failed, task) = (agent.clone(), host.to_owned(), bytes.clone(), failed.clone(), task.clone());
        std::thread::spawn(move || {
            let mut errors = 0;
            let mut left = if up { 3 } else { 5 };
            while Instant::now() < end && task.check().is_ok() && errors < 3 && left > 0 {
                left -= 1;
                let result = if up {
                    let body = ureq::SendBody::from_owned_reader(Zeros(budget, bytes.clone(), end));
                    agent.post(format!("{host}/__up")).header("content-length", budget.to_string()).send(body).map(|_| ())
                } else {
                    agent.get(format!("{host}/__down?bytes={budget}")).call().map(|mut r| {
                        let mut body = r.body_mut().as_reader();
                        let mut buf = vec![0; 1 << 16];
                        while let Ok(n @ 1..) = body.read(&mut buf) {
                            bytes.fetch_add(n as u64, Relaxed);
                            if Instant::now() > end {
                                break;
                            }
                        }
                    })
                };
                if result.is_err() && Instant::now() < end {
                    errors += 1;
                }
            }
            if errors >= 3 {
                failed.fetch_add(1, Relaxed);
            }
        });
    }
    let warm = time / 7;
    std::thread::sleep(warm);
    let (mut start, mut base) = (Instant::now(), bytes.load(Relaxed));
    if base == 0 {
        start -= warm;
    }
    let (mut speed, mut last, mut changed) = (0., base, Instant::now());
    while Instant::now() < end && failed.load(Relaxed) < 4 {
        task.check()?;
        std::thread::sleep(Duration::from_millis(100).min(time / 10));
        let now = bytes.load(Relaxed);
        if now != last {
            (last, changed) = (now, Instant::now());
            speed = (now - base) as f64 * 8. / 1e6 / start.elapsed().as_secs_f64();
            step(speed);
        } else if now > 0 && changed.elapsed() > time / 5 {
            // A fast line used its data allowance before the time was up.
            break;
        }
    }
    let now = bytes.load(Relaxed);
    if now == 0 {
        return Err("network".into());
    }
    if speed == 0. {
        base = 0;
        speed = (now - base) as f64 * 8. / 1e6 / (start.elapsed() + warm).as_secs_f64();
    }
    Ok(speed)
}
