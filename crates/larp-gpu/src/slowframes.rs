//! VI-M: what the slow frames had more of than the others
//! (`LARP_SLOW_FRAMES=<ms>`, off by default).
//!
//! The 1 % slowest frames sit about 14 ms above the median while the
//! median itself moves little: the frames that make them are not "a bit
//! slower everywhere" but some frames with more work somewhere. At every
//! present this reads each thread's cycles since the present before
//! (`QueryThreadCycleTime`, exact), and sorts the frame as slow (its time
//! between presents at or over the given milliseconds) or not. Every 30 s
//! one line says, per thread, the milliseconds of processor it used in an
//! average slow frame against an average other one, the threads that grew
//! most first, and the frames' draws; and the first slow frames of the
//! 30 s each get a line of their own with their heaviest threads.
//!
//! Cost (only when on): one system call per thread of the process at every
//! present and a list of the threads once a second
//! (`crate::hitchcpu::Reader`), all on a thread of its own
//! ("larp-slowframes"): the presenting thread only sends the frame's time
//! and draws. (Read on the presenting thread, the list of the threads made
//! a slow frame of its own every second.)

use std::collections::HashMap;
use std::sync::Mutex;

/// The slow frames' threshold in microseconds, if on.
fn threshold_us() -> Option<u32> {
    static AT: std::sync::OnceLock<Option<u32>> = std::sync::OnceLock::new();
    *AT.get_or_init(|| {
        let ms = parse_ms(std::env::var("LARP_SLOW_FRAMES").ok().as_deref());
        if let Some(ms) = ms {
            tracing::info!(ms, "slow frames: what frames at or over this many ms had more of (LARP_SLOW_FRAMES)");
        }
        ms.map(|ms| ms * 1000)
    })
}

fn parse_ms(raw: Option<&str>) -> Option<u32> {
    raw.and_then(|v| v.trim().parse::<u32>().ok()).filter(|&ms| ms > 0 && ms < 10_000)
}

/// Cycles per millisecond of the counter `QueryThreadCycleTime` counts in
/// (the time-stamp counter), measured once over 50 ms.
fn cycles_per_ms() -> f64 {
    static PER: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *PER.get_or_init(|| {
        #[cfg(target_arch = "x86_64")]
        {
            // SAFETY: reads the time-stamp counter.
            let (c0, t0) = (unsafe { core::arch::x86_64::_rdtsc() }, std::time::Instant::now());
            std::thread::sleep(std::time::Duration::from_millis(50));
            // SAFETY: as above.
            let (c1, t1) = (unsafe { core::arch::x86_64::_rdtsc() }, std::time::Instant::now());
            (c1 - c0) as f64 / (t1 - t0).as_secs_f64() / 1e3
        }
        #[cfg(not(target_arch = "x86_64"))]
        {
            3.0e6
        }
    })
}

/// Sums over the frames since the last summary line.
#[derive(Default)]
struct Sums {
    /// Frames slow and other.
    frames: [u64; 2],
    /// Their time between presents, ms.
    wall: [f64; 2],
    /// Their draws.
    draws: [u64; 2],
    /// By thread: processor ms in slow frames, in the others.
    threads: HashMap<u32, [f64; 2]>,
    /// Lines said for single slow frames.
    said: u32,
}

struct Watch {
    reader: crate::hitchcpu::Reader,
    last: Option<HashMap<u32, u64>>,
    last_draws: u64,
    names: HashMap<u32, String>,
    sums: Sums,
    since: std::time::Instant,
}

// SAFETY: the reader's thread handles work from any thread, and the watch
// is used under its lock alone.
unsafe impl Send for Watch {}

static WATCH: Mutex<Option<Watch>> = Mutex::new(None);

/// The single slow frames said a summary at most.
const SAID_MOST: u32 = 12;

/// A frame was presented `interval_us` after the one before: sent to the
/// watching thread, started at the first.
pub(crate) fn frame(interval_us: u32) {
    if threshold_us().is_none() {
        return;
    }
    static SEND: std::sync::OnceLock<Option<Mutex<std::sync::mpsc::Sender<(u32, u64)>>>> = std::sync::OnceLock::new();
    let send = SEND.get_or_init(|| {
        let (tx, rx) = std::sync::mpsc::channel::<(u32, u64)>();
        let started = std::thread::Builder::new().name("larp-slowframes".into()).spawn(move || {
            while let Ok((interval, draws)) = rx.recv() {
                watch(interval, draws);
            }
        });
        started.is_ok().then(|| Mutex::new(tx))
    });
    if let Some(tx) = send {
        let _ = tx.lock().unwrap_or_else(|e| e.into_inner()).send((interval_us, crate::draw::drawn()));
    }
}

/// [`frame`], on the watching thread: the frame's time and the draws
/// counted when it was presented.
fn watch(interval_us: u32, draws: u64) {
    let Some(threshold) = threshold_us() else {
        return;
    };
    let per_ms = cycles_per_ms();
    let mut guard = WATCH.lock().unwrap_or_else(|e| e.into_inner());
    let w = guard.get_or_insert_with(|| Watch {
        reader: crate::hitchcpu::Reader::new(),
        last: None,
        last_draws: crate::draw::drawn(),
        names: HashMap::new(),
        sums: Sums::default(),
        since: std::time::Instant::now(),
    });
    let now = w.reader.cycles();
    if let Some(before) = w.last.take() {
        let slow = usize::from(interval_us < threshold);
        let frame_draws = draws.saturating_sub(w.last_draws);
        w.sums.frames[slow] += 1;
        w.sums.wall[slow] += f64::from(interval_us) / 1e3;
        w.sums.draws[slow] += frame_draws;
        let mut used: Vec<(u32, f64)> = Vec::new();
        for (&id, &c) in &now {
            let Some(&b) = before.get(&id) else {
                continue;
            };
            let ms = c.saturating_sub(b) as f64 / per_ms;
            if ms > 0.0 {
                w.sums.threads.entry(id).or_default()[slow] += ms;
                if slow == 0 {
                    used.push((id, ms));
                }
            }
        }
        if slow == 0 && w.sums.said < SAID_MOST {
            w.sums.said += 1;
            used.sort_by(|a, b| b.1.total_cmp(&a.1));
            let total: f64 = used.iter().map(|(_, ms)| ms).sum();
            let tops: Vec<String> = used
                .iter()
                .take(8)
                .map(|&(id, ms)| format!("\"{}\" {ms:.1}", name(&mut w.names, id)))
                .collect();
            tracing::info!(
                "slow frame: {:.1} ms, {frame_draws} draws; processor {total:.0} ms in all; most: {}",
                f64::from(interval_us) / 1e3,
                tops.join(", ")
            );
        }
    }
    w.last = Some(now);
    w.last_draws = draws;
    if w.since.elapsed() >= std::time::Duration::from_secs(30) {
        w.since = std::time::Instant::now();
        let sums = std::mem::take(&mut w.sums);
        summary(&sums, &mut w.names);
    }
}

fn name(names: &mut HashMap<u32, String>, id: u32) -> String {
    names
        .entry(id)
        .or_insert_with(|| {
            let n = crate::stall::name_of(id);
            if n.is_empty() { format!("#{id}") } else { n }
        })
        .clone()
}

fn summary(sums: &Sums, names: &mut HashMap<u32, String>) {
    let [slow, other] = sums.frames;
    if slow == 0 || other == 0 {
        tracing::info!(slow, other, "slow frames over 30 s: too few to compare");
        return;
    }
    let (s, o) = (slow as f64, other as f64);
    // Per thread: average ms in a slow frame and in another, by how much
    // more it used in the slow ones.
    let mut rows: Vec<(u32, f64, f64)> =
        sums.threads.iter().map(|(&id, &[a, b])| (id, a / s, b / o)).filter(|r| r.1 > 0.2 || r.2 > 0.2).collect();
    rows.sort_by(|a, b| (b.1 - b.2).total_cmp(&(a.1 - a.2)));
    let mut kinds = [[0.0f64; 2]; 4];
    for &(id, a, b) in &rows {
        let k = crate::hitchcpu::group(&name(names, id));
        kinds[k][0] += a;
        kinds[k][1] += b;
    }
    let tops: Vec<String> = rows
        .iter()
        .take(10)
        .map(|&(id, a, b)| format!("\"{}\" {a:.1} vs {b:.1}", name(names, id)))
        .collect();
    tracing::info!(
        "slow frames over 30 s: {slow} of {} ({:.1} %), on average {:.1} ms against {:.1} ms, draws {:.0} against {:.0}; \
         processor ms a frame, slow vs other, by kind: ours {:.1} vs {:.1}, driver {:.1} vs {:.1}, title {:.1} vs {:.1}, \
         unnamed {:.1} vs {:.1}; threads that grew most: {}",
        slow + other,
        s * 100.0 / (s + o),
        sums.wall[0] / s,
        sums.wall[1] / o,
        sums.draws[0] as f64 / s,
        sums.draws[1] as f64 / o,
        kinds[0][0],
        kinds[0][1],
        kinds[1][0],
        kinds[1][1],
        kinds[2][0],
        kinds[2][1],
        kinds[3][0],
        kinds[3][1],
        tops.join(", ")
    );
}

#[cfg(test)]
mod tests {
    use super::parse_ms;

    #[test]
    fn the_threshold_is_whole_milliseconds_above_zero() {
        assert_eq!(parse_ms(None), None);
        assert_eq!(parse_ms(Some("0")), None);
        assert_eq!(parse_ms(Some("55")), Some(55));
        assert_eq!(parse_ms(Some(" 60 ")), Some(60));
        assert_eq!(parse_ms(Some("x")), None);
    }
}
