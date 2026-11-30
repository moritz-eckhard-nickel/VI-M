//! Actual Shadow clean-check overhead, not FPS or a model-counter nanobench.
//! Compare one frozen diagnostics binary in fresh COPY_WORK=0/1/0 processes.
//! Each sample checks 64 real copies 32768 times (2097152 checks). The same
//! production ask_once answer stands while immutable title memory is checked.
//! No command list or GPU submission is made in a measured loop.
//!
//! Serial, pre-snapshotted and batch paths are separate. The batch measurement
//! includes its real Vec allocation costs. Four workers check disjoint copies;
//! their startup/TLS warm-up is excluded, release/join is included. Parallel
//! ns/check is aggregate wall throughput, not CPU time or a contention claim.
//! Reporting is timed separately with structured fields formatted to a byte
//! counter: no disk I/O, no claim about 8192-record reporting or gameplay.
//! OFF is the instrumented diagnostics build: its Shadow field and cached
//! flag branch remain. This does not measure patched-OFF versus unpatched.

use super::*;
use std::sync::Barrier;
use std::time::Instant;
use windows_sys::Win32::System::Memory as mem;

const COPIES: usize = 64;
const BYTES: usize = 128 << 10;
const ROUNDS: usize = 32768;
const SAMPLES: usize = 5;
const MEM_WRITE_WATCH: u32 = 0x20_0000;

struct Memory(usize);
impl Memory {
    fn new() -> Self {
        // SAFETY: fresh write-watched memory owned until Drop.
        let at = unsafe { mem::VirtualAlloc(std::ptr::null(), COPIES * BYTES,
            mem::MEM_COMMIT | mem::MEM_RESERVE | MEM_WRITE_WATCH, mem::PAGE_READWRITE) } as usize;
        assert_ne!(at, 0);
        crate::watch::title_memory_freed(at, COPIES * BYTES);
        Self(at)
    }
}
impl Drop for Memory {
    fn drop(&mut self) {
        crate::watch::writing(self.0, COPIES * BYTES);
        crate::watch::title_memory_freed(self.0, COPIES * BYTES);
        // SAFETY: measured threads have joined; no GPU work reads this memory.
        unsafe { mem::VirtualFree(self.0 as *mut _, 0, mem::MEM_RELEASE) };
    }
}

struct Asking;
impl Asking {
    fn new(shadows: &[Arc<Shadow>]) -> Self {
        let asking = Self;
        let ranges: Vec<_> = shadows.iter().map(|s| (s.start as usize, (s.start + s.len) as usize)).collect();
        crate::watch::ask_once(&ranges);
        assert!(crate::watch::is_kept());
        assert!(ranges.iter().all(|&(a, b)| crate::watch::asked(a, b).is_some()));
        asking
    }
}
impl Drop for Asking {
    fn drop(&mut self) { crate::watch::ask_once_end(); }
}

#[derive(Clone, Copy)]
enum Path { Serial, Snapshot, Batch }
impl Path {
    fn name(self) -> &'static str {
        match self { Self::Serial => "serial", Self::Snapshot => "snapshot", Self::Batch => "batch" }
    }
}

fn run(path: Path, shadows: &[Arc<Shadow>], ahead: &[(usize, usize)], rounds: usize) -> usize {
    let mut clean = 0;
    for _ in 0..rounds {
        match path {
            Path::Serial => for shadow in shadows {
                clean += usize::from(std::hint::black_box(shadow.nothing_new(shadow.start as usize, BYTES)));
            },
            Path::Snapshot => for shadow in shadows {
                clean += usize::from(std::hint::black_box(shadow.nothing_new_with(ahead, shadow.start as usize, BYTES)));
            },
            Path::Batch => {
                let values = super::nothing_new_all(shadows.iter().map(|s| (&**s, s.start as usize, (s.start + s.len) as usize)));
                clean += std::hint::black_box(values).into_iter().filter(|&v| v).count();
            }
        }
    }
    clean
}

// Quiescent snapshots outside measured loops check that the instrumentation
// really observed every successful check, and stayed unallocated when off.
fn counts(shadows: &[Arc<Shadow>]) -> Option<[(u64, u64); 2]> {
    if !crate::copywork::on() {
        assert!(shadows.iter().all(|s| s.work.get().is_none()));
        return None;
    }
    let mut totals = [(0, 0); 2];
    for shadow in shadows {
        let row = shadow.work_record().expect("tracked benchmark copy").snapshot();
        for (total, event) in totals.iter_mut().zip([crate::copywork::Event::Check, crate::copywork::Event::CleanCheck]) {
            let (calls, bytes) = row.events[event as usize];
            total.0 += calls;
            total.1 += bytes;
        }
    }
    Some(totals)
}

fn checked(shadows: &[Arc<Shadow>], before: Option<[(u64, u64); 2]>, calls: usize) {
    let after = counts(shadows);
    if let (Some(before), Some(after)) = (before, after) {
        for i in 0..2 {
            assert_eq!(after[i].0 - before[i].0, calls as u64, "actual per-copy check/clean calls");
            assert_eq!(after[i].1 - before[i].1, (calls * BYTES) as u64, "overlapping requested bytes, not traffic");
        }
    }
}

fn parallel(shadows: &[Arc<Shadow>], ahead: &[(usize, usize)], workers: usize) -> u128 {
    let ready = Barrier::new(workers + 1);
    let go = Barrier::new(workers + 1);
    std::thread::scope(|scope| {
        let mut threads = Vec::new();
        for worker in 0..workers {
            let (ready, go) = (&ready, &go);
            threads.push(scope.spawn(move || {
                let check = |rounds| {
                    let mut clean = 0;
                    for _ in 0..rounds {
                        for shadow in shadows.iter().skip(worker).step_by(workers) {
                            clean += usize::from(std::hint::black_box(shadow.nothing_new_with(ahead, shadow.start as usize, BYTES)));
                        }
                    }
                    clean
                };
                let own = shadows.iter().skip(worker).step_by(workers).count();
                assert_eq!(check(32), own * 32);
                ready.wait();
                go.wait();
                check(ROUNDS)
            }));
        }
        ready.wait();
        let before = counts(shadows);
        let began = Instant::now();
        go.wait();
        let clean: usize = threads.into_iter().map(|thread| thread.join().expect("clean-check worker")).sum();
        let ns = began.elapsed().as_nanos();
        assert_eq!(clean, COPIES * ROUNDS);
        checked(shadows, before, clean);
        ns
    })
}

// Consume actual tracing field formatting without adding disk/console I/O
// to the report measurement. Hot checks themselves emit no report events.
struct Formatted(usize);
impl std::fmt::Write for Formatted {
    fn write_str(&mut self, text: &str) -> std::fmt::Result { self.0 += text.len(); Ok(()) }
}
impl tracing::field::Visit for Formatted {
    fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
        use std::fmt::Write;
        let _ = write!(self, "{}={value:?};", field.name());
    }
}
struct Reports(Arc<AtomicU64>);
impl tracing::Subscriber for Reports {
    fn enabled(&self, _: &tracing::Metadata<'_>) -> bool { true }
    fn new_span(&self, _: &tracing::span::Attributes<'_>) -> tracing::span::Id { tracing::span::Id::from_u64(1) }
    fn record(&self, _: &tracing::span::Id, _: &tracing::span::Record<'_>) {}
    fn record_follows_from(&self, _: &tracing::span::Id, _: &tracing::span::Id) {}
    fn event(&self, event: &tracing::Event<'_>) {
        if event.metadata().target().ends_with("::copywork") {
            let mut fields = Formatted(0);
            event.record(&mut fields);
            self.0.fetch_add(fields.0 as u64, Ordering::Relaxed);
        }
    }
    fn enter(&self, _: &tracing::span::Id) {}
    fn exit(&self, _: &tracing::span::Id) {}
}

fn report(formatted: &AtomicU64) -> (u128, u64) {
    let before = formatted.load(Ordering::Relaxed);
    let began = Instant::now();
    crate::copywork::log();
    let ns = began.elapsed().as_nanos();
    let bytes = formatted.load(Ordering::Relaxed) - before;
    assert_eq!(bytes > 0, crate::copywork::on(), "real dedicated report formatting");
    (ns, bytes)
}

#[test]
#[ignore = "benchmark; D3D12 setup; fresh frozen diagnostics binary COPY_WORK0/1/0, ASK_ONCE1, PROCESS_MEMORY0; run alone"]
fn actual_shadow_clean_check_overhead() {
    assert_eq!(std::env::var("VICTORY_PROCESS_MEMORY").as_deref(), Ok("0"));
    let _one = crate::watch::one_view_test();
    let formatted = Arc::new(AtomicU64::new(0));
    let _reporter = tracing::subscriber::set_default(Reports(formatted.clone()));
    let host = crate::host::host().expect("D3D12 adapter required for real Shadow buffers");
    let memory = Memory::new();
    let initial: Vec<u8> = (0..COPIES * BYTES).map(|i| (i.wrapping_mul(37) ^ (i >> 9)) as u8).collect();
    // SAFETY: owned writable reservation; no concurrent stores or GPU reads.
    unsafe { (memory.0 as *mut u8).copy_from_nonoverlapping(initial.as_ptr(), initial.len()); }
    let shadows: Vec<_> = (0..COPIES).map(|i| {
        let at = memory.0 + i * BYTES;
        let (buffer, data) = host.shared_buffer(BYTES as u64).expect("real shared copy");
        // SAFETY: the live resource and its CPU mapping cover BYTES.
        let gpu = unsafe { buffer.GetGPUVirtualAddress() };
        let shadow = Arc::new(Shadow::new(buffer, data, gpu, at as u64, BYTES as u64));
        assert!(shadow.update(at, BYTES) > 0);
        // SAFETY: synchronous CPU update completed, and no GPU work is submitted.
        let actual = unsafe { std::slice::from_raw_parts(data, BYTES) };
        assert_eq!(actual, &initial[i * BYTES..(i + 1) * BYTES], "complete setup mirror");
        shadow
    }).collect();
    let _asking = Asking::new(&shadows);
    let mut ahead = Vec::new();
    crate::watch::ahead_snapshot_into(&mut ahead);
    let calls = COPIES * ROUNDS;
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get()).min(4);
    println!("COPY_WORK_BENCH {{\"enabled\":{},\"copies\":{COPIES},\"bytes_per_copy\":{BYTES},\"rounds\":{ROUNDS},\"samples\":{SAMPLES},\"calls_per_sample\":{calls},\"workers\":{workers}}}", crate::copywork::on());
    for path in [Path::Serial, Path::Snapshot, Path::Batch] {
        assert_eq!(run(path, &shadows, &ahead, 512), COPIES * 512);
        for sample in 0..SAMPLES {
            let before = counts(&shadows);
            let began = Instant::now();
            let clean = run(path, &shadows, &ahead, ROUNDS);
            let ns = began.elapsed().as_nanos();
            assert_eq!(clean, calls);
            checked(&shadows, before, calls);
            let (report_ns, formatted_bytes) = report(&formatted);
            println!("COPY_WORK_BENCH {{\"case\":\"{}\",\"sample\":{sample},\"calls\":{calls},\"ns\":{ns},\"ns_per_check\":{},\"report_ns\":{report_ns},\"formatted_bytes\":{formatted_bytes}}}", path.name(), ns as f64 / calls as f64);
        }
    }
    for sample in 0..SAMPLES {
        let ns = parallel(&shadows, &ahead, workers);
        let (report_ns, formatted_bytes) = report(&formatted);
        println!("COPY_WORK_BENCH {{\"case\":\"snapshot_parallel_disjoint\",\"sample\":{sample},\"calls\":{calls},\"ns\":{ns},\"ns_per_check\":{},\"report_ns\":{report_ns},\"formatted_bytes\":{formatted_bytes}}}", ns as f64 / calls as f64);
    }
    // The separate full-byte GPU fixture remains the correctness gate. This
    // benchmark measures warm CPU checks/report formatting, never frame rate.
}
