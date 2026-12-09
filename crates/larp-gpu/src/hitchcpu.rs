//! VI-M: whose processor time a long frame went to.
//!
//! A `hitch:` line ([`crate::stall`]) says the waits of ours seen during a
//! long frame. "No wait of ours" left open whether our threads were busy
//! working (not waiting), the title's threads were, the driver's, or nobody
//! (the whole process waiting on the system). This keeps every thread's
//! processor time as it stood when each frame began, and at the end of a
//! long frame says the threads that used the most of it meanwhile, the
//! process's total in cores, and how busy the whole machine was.
//!
//! Cost: the watching thread reads each thread's times once a tick (every
//! 100 ms), one system call a thread through handles kept open, and lists
//! the process's threads anew once a second. That cost showed in the
//! slowest frames (VI-M 17.1, 2026-12-09: the slowest 1 % about 3 ms
//! longer with it, draw-corrected over 6 runs), so it is off unless
//! `LARP_HITCH_CPU=1`.

use std::collections::HashMap;
use windows_sys::Win32::Foundation::{CloseHandle, FILETIME, HANDLE, INVALID_HANDLE_VALUE};

/// Whether the reading is on (`LARP_HITCH_CPU`, off unless `1`).
pub(crate) fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| switch_on(std::env::var("LARP_HITCH_CPU").ok().as_deref()))
}

fn switch_on(raw: Option<&str>) -> bool {
    matches!(raw.map(str::trim), Some("1") | Some("on"))
}

/// The threads said in a line at most.
const SAID: usize = 8;

fn ticks(t: &FILETIME) -> u64 {
    (u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime)
}

/// Processor time as it stood at one moment: each thread's (kernel plus
/// user, in 100 ns), and the machine's busy and whole time.
#[derive(Clone, Default)]
pub(crate) struct Mark {
    threads: HashMap<u32, u64>,
    /// The machine's time spent working, all processors (100 ns).
    busy: u64,
    /// The machine's time in all, all processors (100 ns).
    all: u64,
    at: Option<std::time::Instant>,
}

/// The handles kept open, one a thread of this process.
pub(crate) struct Reader {
    handles: HashMap<u32, HANDLE>,
    listed: Option<std::time::Instant>,
    process: u32,
}

impl Drop for Reader {
    fn drop(&mut self) {
        for (_, h) in self.handles.drain() {
            // SAFETY: handles this reader opened.
            unsafe { CloseHandle(h) };
        }
    }
}

impl Reader {
    pub(crate) fn new() -> Reader {
        // SAFETY: a plain query.
        let process = unsafe { windows_sys::Win32::System::Threading::GetCurrentProcessId() };
        Reader { handles: HashMap::new(), listed: None, process }
    }

    /// Opens handles to threads not yet held and closes those of threads
    /// gone; at most once a second.
    fn relist(&mut self) {
        if self.listed.is_some_and(|t| t.elapsed() < std::time::Duration::from_secs(1)) {
            return;
        }
        self.listed = Some(std::time::Instant::now());
        use windows_sys::Win32::System::Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next,
        };
        use windows_sys::Win32::System::Threading::{OpenThread, THREAD_QUERY_LIMITED_INFORMATION};
        // SAFETY: a snapshot walked with a sized entry and closed; handles
        // opened here are kept in `handles` and closed when the thread is
        // gone or the reader dropped.
        unsafe {
            let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
            if snapshot == INVALID_HANDLE_VALUE {
                return;
            }
            let mut entry = THREADENTRY32 { dwSize: size_of::<THREADENTRY32>() as u32, ..std::mem::zeroed() };
            let mut alive = Vec::new();
            let mut more = Thread32First(snapshot, &mut entry) != 0;
            while more {
                if entry.th32OwnerProcessID == self.process {
                    alive.push(entry.th32ThreadID);
                }
                more = Thread32Next(snapshot, &mut entry) != 0;
            }
            CloseHandle(snapshot);
            for id in &alive {
                if !self.handles.contains_key(id) {
                    let h = OpenThread(THREAD_QUERY_LIMITED_INFORMATION, 0, *id);
                    if !h.is_null() {
                        self.handles.insert(*id, h);
                    }
                }
            }
            let gone: Vec<u32> = self.handles.keys().filter(|id| !alive.contains(id)).copied().collect();
            for id in gone {
                if let Some(h) = self.handles.remove(&id) {
                    CloseHandle(h);
                }
            }
        }
    }

    /// Every thread's cycles now (`QueryThreadCycleTime`: exact, where
    /// the processor times of [`Reader::mark`] move in clock ticks of
    /// 15.6 ms), for [`crate::slowframes`].
    pub(crate) fn cycles(&mut self) -> HashMap<u32, u64> {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn QueryThreadCycleTime(thread: HANDLE, cycles: *mut u64) -> i32;
        }
        self.relist();
        let mut out = HashMap::with_capacity(self.handles.len());
        for (&id, &h) in &self.handles {
            let mut c = 0u64;
            // SAFETY: a handle held open by this reader, a plain out value.
            if unsafe { QueryThreadCycleTime(h, &mut c) } != 0 {
                out.insert(id, c);
            }
        }
        out
    }

    /// Every thread's processor time now.
    pub(crate) fn mark(&mut self) -> Mark {
        use windows_sys::Win32::System::Threading::{GetSystemTimes, GetThreadTimes};
        self.relist();
        let mut threads = HashMap::with_capacity(self.handles.len());
        let zero = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
        for (&id, &h) in &self.handles {
            let (mut c, mut e, mut k, mut u) = (zero, zero, zero, zero);
            // SAFETY: a handle held open by this reader, plain out values.
            if unsafe { GetThreadTimes(h, &mut c, &mut e, &mut k, &mut u) } != 0 {
                threads.insert(id, ticks(&k) + ticks(&u));
            }
        }
        let (mut idle, mut kernel, mut user) = (zero, zero, zero);
        // SAFETY: plain out values.
        let (busy, all) = if unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) } != 0 {
            // The kernel's figure holds the idle time.
            let all = ticks(&kernel) + ticks(&user);
            (all.saturating_sub(ticks(&idle)), all)
        } else {
            (0, 0)
        };
        Mark { threads, busy, all, at: Some(std::time::Instant::now()) }
    }
}

/// What went on between two marks, as a line's text.
pub(crate) fn between(before: &Mark, after: &Mark, name: impl Fn(u32) -> String) -> String {
    let (Some(t0), Some(t1)) = (before.at, after.at) else {
        return "processor time not read".to_owned();
    };
    let wall_ms = t1.duration_since(t0).as_secs_f64() * 1e3;
    if wall_ms <= 0.0 {
        return "processor time not read".to_owned();
    }
    let mut used: Vec<(u32, u64)> = after
        .threads
        .iter()
        .map(|(id, &t)| (*id, t.saturating_sub(before.threads.get(id).copied().unwrap_or(0))))
        .filter(|(_, d)| *d > 0)
        .collect();
    used.sort_by_key(|(_, d)| std::cmp::Reverse(*d));
    let process_ms: f64 = used.iter().map(|(_, d)| *d as f64 / 1e4).sum();
    let all = after.all.saturating_sub(before.all);
    let machine = if all == 0 { 0.0 } else { after.busy.saturating_sub(before.busy) as f64 * 100.0 / all as f64 };
    let mut groups: [f64; 4] = [0.0; 4];
    let tops: Vec<String> = used
        .iter()
        .enumerate()
        .map(|(i, (id, d))| {
            let n = name(*id);
            let ms = *d as f64 / 1e4;
            groups[group(&n)] += ms;
            (i, n, id, ms)
        })
        .filter(|(i, ..)| *i < SAID)
        .map(|(_, n, id, ms)| {
            let n = if n.is_empty() { "(no name)".to_owned() } else { n };
            format!("\"{n}\" {id} {ms:.0} ms")
        })
        .collect();
    format!(
        "processor over {wall_ms:.0} ms: the process {:.1} cores, the machine {machine:.0}% busy; by kind: ours {:.1}, \
         driver {:.1}, named by the title {:.1}, unnamed {:.1} cores; most: {}",
        process_ms / wall_ms,
        groups[0] / wall_ms,
        groups[1] / wall_ms,
        groups[2] / wall_ms,
        groups[3] / wall_ms,
        tops.join(", ")
    )
}

/// 0: ours (`larp…`), 1: the driver's or the system's, 2: another name
/// (the title's), 3: none.
pub(crate) fn group(name: &str) -> usize {
    let lower = name.to_ascii_lowercase();
    if lower.starts_with("larp") || lower.starts_with("tokio") || lower.starts_with("mimalloc") {
        0
    } else if ["d3d", "dxgi", "ngx", "nv"].iter().any(|p| lower.starts_with(p)) || lower.contains("nvidia") {
        1
    } else if name.is_empty() {
        3
    } else {
        2
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_switch_is_off_unless_one() {
        assert!(!switch_on(None));
        assert!(switch_on(Some("1")));
        assert!(!switch_on(Some(" 0")));
        assert!(!switch_on(Some("off")));
        assert!(switch_on(Some("on")));
    }

    #[test]
    fn names_fall_into_kinds() {
        assert_eq!(group("larp: list worker 2"), 0);
        assert_eq!(group("larp-wide-1"), 0);
        assert_eq!(group("D3D Background Thread 3"), 1);
        assert_eq!(group("RenderThread"), 2);
        assert_eq!(group(""), 3);
    }

    #[test]
    fn a_long_frame_says_the_busiest_first() {
        let t0 = std::time::Instant::now();
        let t1 = t0 + std::time::Duration::from_millis(1000);
        let before = Mark { threads: HashMap::from([(1, 0), (2, 0)]), busy: 0, all: 0, at: Some(t0) };
        // Thread 1 used 900 ms, thread 2 100 ms, thread 3 came new with 500.
        let after = Mark {
            threads: HashMap::from([(1, 9_000_000), (2, 1_000_000), (3, 5_000_000)]),
            busy: 60,
            all: 100,
            at: Some(t1),
        };
        let names = |id: u32| match id {
            1 => "larp: list worker 0".to_owned(),
            2 => String::new(),
            _ => "Streamer".to_owned(),
        };
        let text = between(&before, &after, names);
        assert!(text.starts_with("processor over 1000 ms: the process 1.5 cores, the machine 60% busy"), "{text}");
        assert!(text.contains("ours 0.9, driver 0.0, named by the title 0.5, unnamed 0.1 cores"), "{text}");
        assert!(text.ends_with("most: \"larp: list worker 0\" 1 900 ms, \"Streamer\" 3 500 ms, \"(no name)\" 2 100 ms"), "{text}");
    }
}
