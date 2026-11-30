//! What a submission's preparation costs on title memory, measured with no
//! title and no window: synthetic title memory of the three kinds
//! the runtime mirrors, driven through the real refresh path
//! ([`Batch::add`], [`Batch::flush`], `crate::watch::ask_once`), the real
//! write watch and the real guards. A measurement, not a check: ignored by
//! default. Run it by name, in a process of its own:
//!
//! `cargo test --release --locked -p victory-gpu --lib -- --ignored --exact host::prepbench::preparation_without_the_title --nocapture --test-threads=1`
//!
//! or the built test executable with the arguments after `--`. Switches are
//! read once a process (`crate::switch`), so a switch is compared against its
//! default in two runs; every `VICTORY_*` variable set is printed with the
//! table and carried in each CSV line. Its sibling
//! `host::prepbench::submission_without_the_title` runs the same frames
//! through the real `Host::submit` on the PC's card (still no title), with
//! landing on as in the title (`VICTORY_RELAY=2` unless set).
//!
//! Why: every change to the refresh, the write watch or the guards could be
//! judged only by playing the title, a night an experiment. The audit says no
//! test drives `Host::submit` end to end (`docs/unified-memory-audit.md`, 4.3),
//! and `victory replay` prepares nothing. `Host::submit` needs host lists
//! recorded from the title's command streams, so this drives the nearest layer
//! that does not: what `Host::submit` hands its refreshes to.
//!
//! What it builds (all synthetic: sizes from frame-rate logs and from issue
//! #2415, no bytes from the title):
//! - 3,000 copies of 224 KiB in private memory under the kernel's write watch
//!   (as `XMemVirtualAlloc` memory is), copies in the PC's memory only;
//! - 1,400 copies of 224 KiB in a section's pages shown at two addresses: the
//!   one the copies are of (the "primary", made of views in a placeholder
//!   like the runtime's CPU-less pool, `VICTORY_PREP_VIEW_KB` a view, 64 by
//!   default) and one more (the "alias", one view, as the title's own CPU
//!   view of its page pool); copies with a card side;
//! - one copy of 174 MB of another section, shown the same two ways, with a
//!   card side (the view issue #2415 saw refreshed some 20 times a frame).
//!
//! A simulated frame is 30 submissions: the first refreshes every copy (the
//! heap's buffer views once a frame), the other 29 refresh 157 copies each,
//! and the first 20 also the big copy: some 8,973 refreshes a frame, near the
//! 9,000 a frame logged in play. Between submissions, as the title would, this thread
//! writes a share of the pages (`VICTORY_PREP_PERMILLE`, 10 = 1 %) at the
//! primary address or through the alias; writes into guarded blocks fault
//! into the runtime's own handler. The "174 MB view x20" scenarios are the
//! big copy alone, 20 submissions a frame.
//!
//! What it does not model: the title's real write pattern and its threads
//! writing while a submission is prepared (contention for the guards' lock
//! and for the asking; `VICTORY_PREP_WRITERS=n` threads writing beside the
//! submissions are a crude stand-in, off by default), the list threads, the
//! walks over recorded steps (`refresh_front` and the rest), shader writes
//! landing back (`crate::land`), textures, and the card (nothing is sent:
//! what would go up is counted and dropped).

use super::{Batch, FLUSHES, PREPARING};
use crate::shadow::Shadow;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::time::Instant;
use windows_sys::Win32::Foundation::{EXCEPTION_ACCESS_VIOLATION, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::Diagnostics::Debug::{AddVectoredExceptionHandler, EXCEPTION_CONTINUE_SEARCH, EXCEPTION_POINTERS};
use windows_sys::Win32::System::Memory::{
    CreateFileMappingW, FILE_MAP_WRITE, MEM_COMMIT, MEM_PRESERVE_PLACEHOLDER, MEM_RELEASE, MEM_REPLACE_PLACEHOLDER, MEM_RESERVE,
    MEM_RESERVE_PLACEHOLDER, MapViewOfFile, MapViewOfFile3, PAGE_NOACCESS, PAGE_READWRITE, VirtualAlloc, VirtualAlloc2, VirtualFree,
};
use windows_sys::Win32::System::Threading::GetCurrentProcess;

const PAGE: usize = 64 << 10;
const MEM_WRITE_WATCH: u32 = 0x20_0000;
/// One small copy, as `refresh_tests::frame_of_refreshes` has them.
const EACH: usize = 224 << 10;
const WATCHED: usize = 3000;
const VIEWED: usize = 1400;
const BIG: usize = 174 << 20;
/// Submissions in a simulated frame; of them, those that refresh the big copy.
const SUBMISSIONS: usize = 30;
const BIG_REFRESHES: usize = 20;
/// Small copies each later submission refreshes.
const LATER: usize = 157;
/// Flushes a submission's refreshes are cut into.
const FLUSHES_EACH: usize = 3;
/// Frames not counted at a scenario's start.
const WARM: usize = 2;

/// Write faults seen in the harness's memory: in write-watched memory, at a
/// primary address, through an alias. Counted ahead of the runtime's own
/// handler, which then handles them.
static FAULTS: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];
/// The harness's memory, by kind as [`FAULTS`] counts it: (start, end).
static SPANS: [[AtomicUsize; 2]; 16] = [const { [const { AtomicUsize::new(0) }; 2] }; 16];
static KINDS: [AtomicUsize; 16] = [const { AtomicUsize::new(0) }; 16];
static SPANS_USED: AtomicUsize = AtomicUsize::new(0);

fn note_span(kind: usize, at: usize, len: usize) {
    let i = SPANS_USED.fetch_add(1, Relaxed);
    assert!(i < SPANS.len());
    SPANS[i][0].store(at, Relaxed);
    SPANS[i][1].store(at + len, Relaxed);
    KINDS[i].store(kind, Relaxed);
}

unsafe extern "system" fn count_fault(info: *mut EXCEPTION_POINTERS) -> i32 {
    // SAFETY: the system passes the exception being dispatched.
    let r = unsafe { &*(*info).ExceptionRecord };
    if r.ExceptionCode == EXCEPTION_ACCESS_VIOLATION && r.NumberParameters >= 2 && r.ExceptionInformation[0] == 1 {
        let at = r.ExceptionInformation[1];
        for i in 0..SPANS_USED.load(Relaxed).min(SPANS.len()) {
            if SPANS[i][0].load(Relaxed) <= at && at < SPANS[i][1].load(Relaxed) {
                FAULTS[KINDS[i].load(Relaxed)].fetch_add(1, Relaxed);
                break;
            }
        }
    }
    EXCEPTION_CONTINUE_SEARCH
}

struct Random(u64);

impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as usize % n
    }
}

fn knob(name: &str, default: usize) -> usize {
    std::env::var(name).ok().and_then(|v| v.trim().parse().ok()).unwrap_or(default)
}

/// Memory for a copy's CPU side.
fn memory(len: usize) -> *mut u8 {
    // SAFETY: a plain allocation.
    let at: *mut u8 = unsafe { VirtualAlloc(std::ptr::null(), len, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE).cast() };
    assert!(!at.is_null());
    at
}

/// Private title memory under the kernel's write watch.
fn watched(len: usize) -> usize {
    // SAFETY: a plain allocation.
    let at = unsafe { VirtualAlloc(std::ptr::null(), len, MEM_RESERVE | MEM_COMMIT | MEM_WRITE_WATCH, PAGE_READWRITE) } as usize;
    assert_ne!(at, 0);
    at
}

/// A section's pages shown at two addresses, both told to the runtime as
/// views of it: `primary`, views of `view` bytes in a placeholder (one view
/// if 0), and `alias`, one view.
struct Pool {
    primary: usize,
    alias: usize,
    views: usize,
}

fn pool(len: usize, view: usize) -> Pool {
    // SAFETY (all blocks): a section and a placeholder of our own; every
    // view is checked to be where it was asked for.
    unsafe {
        let section = CreateFileMappingW(
            INVALID_HANDLE_VALUE,
            std::ptr::null(),
            PAGE_READWRITE,
            (len as u64 >> 32) as u32,
            len as u32,
            std::ptr::null(),
        );
        assert!(!section.is_null());
        crate::title_memory_section(section as usize, len as u64, true);
        let mut views = 0;
        let primary = if view == 0 || view >= len {
            let at = MapViewOfFile(section, FILE_MAP_WRITE, 0, 0, len).Value as usize;
            assert_ne!(at, 0);
            crate::title_memory_remapped(at, len);
            crate::title_memory_view(at, len, section as usize, 0);
            views += 1;
            at
        } else {
            let at = VirtualAlloc2(
                GetCurrentProcess(),
                std::ptr::null(),
                len,
                MEM_RESERVE | MEM_RESERVE_PLACEHOLDER,
                PAGE_NOACCESS,
                std::ptr::null_mut(),
                0,
            ) as usize;
            assert_ne!(at, 0);
            let mut offset = 0;
            while offset < len {
                let n = view.min(len - offset);
                let to = at + offset;
                // (The last piece is the placeholder that is left.)
                if offset + n < len {
                    assert_ne!(VirtualFree(to as *mut _, n, MEM_RELEASE | MEM_PRESERVE_PLACEHOLDER), 0);
                }
                let mapped = MapViewOfFile3(
                    section,
                    GetCurrentProcess(),
                    to as *const _,
                    offset as u64,
                    n,
                    MEM_REPLACE_PLACEHOLDER,
                    PAGE_READWRITE,
                    std::ptr::null_mut(),
                    0,
                );
                assert_eq!(mapped.Value as usize, to);
                crate::title_memory_remapped(to, n);
                crate::title_memory_view(to, n, section as usize, offset as u64);
                views += 1;
                offset += n;
            }
            at
        };
        let alias = MapViewOfFile(section, FILE_MAP_WRITE, 0, 0, len).Value as usize;
        assert_ne!(alias, 0);
        crate::title_memory_remapped(alias, len);
        crate::title_memory_view(alias, len, section as usize, 0);
        views += 1;
        Pool { primary, alias, views }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Writes {
    None,
    Primary,
    Alias,
}

#[derive(Clone, Copy, PartialEq)]
enum Shape {
    /// Every copy: the frame above.
    Frame,
    /// The big copy alone, [`BIG_REFRESHES`] submissions.
    BigOnly,
}

struct Scenario {
    name: &'static str,
    shape: Shape,
    writes: Writes,
}

const SCENARIOS: [Scenario; 6] = [
    Scenario { name: "nothing written", shape: Shape::Frame, writes: Writes::None },
    Scenario { name: "1% at the primary address", shape: Shape::Frame, writes: Writes::Primary },
    Scenario { name: "1% through an alias", shape: Shape::Frame, writes: Writes::Alias },
    Scenario { name: "174 MB view x20: nothing written", shape: Shape::BigOnly, writes: Writes::None },
    Scenario { name: "174 MB view x20: 1% at the primary", shape: Shape::BigOnly, writes: Writes::Primary },
    Scenario { name: "174 MB view x20: 1% through an alias", shape: Shape::BigOnly, writes: Writes::Alias },
];

type Range = (Arc<Shadow>, usize, usize);

/// Prepares as a submission does: one asking for all its ranges, the
/// refreshes in [`FLUSHES_EACH`] flushes, the asking's end. Nanoseconds.
fn submission(ranges: &[Range]) -> u64 {
    let started = Instant::now();
    let asked: Vec<(usize, usize)> = ranges.iter().filter(|r| !r.0.unwatched()).map(|r| (r.1, r.1 + r.2)).collect();
    crate::watch::ask_once(&asked);
    let mut batch = Batch::reused();
    for part in ranges.chunks(ranges.len().div_ceil(FLUSHES_EACH).max(1)) {
        for (shadow, at, len) in part {
            batch.add(shadow, *at, *len);
        }
        batch.flush();
    }
    crate::watch::ask_once_end();
    batch.give_back();
    started.elapsed().as_nanos() as u64
}

/// What would go up to the card for the copies of `ranges`, taken (as the
/// send would) and counted.
fn taken_up(ranges: &[Range]) -> u64 {
    let mut bytes = 0;
    for (shadow, _, _) in ranges {
        if shadow.carded() {
            bytes += shadow.take_dirty().iter().map(|(a, b)| (b - a) as u64).sum::<u64>();
        }
    }
    bytes
}

/// The counters a scenario reads, at one moment.
#[derive(Clone, Copy, Default)]
struct Counters {
    unchanged: u64,
    taken: u64,
    compared: u64,
    faults: [u64; 3],
}

impl Counters {
    fn now() -> Counters {
        Counters {
            unchanged: FLUSHES[2].load(Relaxed),
            taken: PREPARING[1].load(Relaxed),
            compared: crate::shadow::SEND[0].load(Relaxed),
            faults: [0, 1, 2].map(|i| FAULTS[i].load(Relaxed)),
        }
    }

    fn since(self, before: Counters) -> Counters {
        Counters {
            // (Saturating: a frame line, if one ran, swaps these to zero.)
            unchanged: self.unchanged.saturating_sub(before.unchanged),
            taken: self.taken.saturating_sub(before.taken),
            compared: self.compared.saturating_sub(before.compared),
            faults: [0, 1, 2].map(|i| self.faults[i].saturating_sub(before.faults[i])),
        }
    }
}

struct World {
    watched: usize,
    views: Pool,
    big: Pool,
    /// Copy, range refreshed, its CPU side (for a copy the runtime made, the
    /// mapping it refreshes into).
    small: Vec<(Range, *mut u8)>,
    heap: (Range, *mut u8),
}

/// A copy of title memory `[start, start + len)`: with no buffer behind it
/// (`card`: with a card side), or, given the host, the copy the runtime makes
/// of a title buffer there ([`crate::shadow::register`], `find`), which
/// decides for itself where it lies.
fn copy(start: usize, len: usize, card: bool, host: Option<&'static super::Host>, resource: usize) -> (Arc<Shadow>, *mut u8) {
    if host.is_some() {
        crate::shadow::register(resource, start as u64, len as u64);
        let shadow = crate::shadow::find(start as u64, 64).expect("a copy of a title buffer");
        let data = shadow.card_data().cast_mut();
        (shadow, data)
    } else {
        let data = memory(len);
        (Shadow::unbacked(start as u64, data, len as u64, card), data)
    }
}

impl World {
    fn new(view: usize, host: Option<&'static super::Host>) -> World {
        let watched = watched(WATCHED * EACH);
        let views = pool(VIEWED * EACH, view);
        let big = pool(BIG, view);
        note_span(0, watched, WATCHED * EACH);
        note_span(1, views.primary, VIEWED * EACH);
        note_span(2, views.alias, VIEWED * EACH);
        note_span(1, big.primary, BIG);
        note_span(2, big.alias, BIG);
        // SAFETY: the harness's own memory, nothing guarded yet.
        unsafe {
            std::ptr::write_bytes(watched as *mut u8, 1, WATCHED * EACH);
            std::ptr::write_bytes(views.primary as *mut u8, 1, VIEWED * EACH);
            std::ptr::write_bytes(big.primary as *mut u8, 1, BIG);
        }
        const RESOURCES: usize = 0x5EED_0000;
        let mut small = Vec::with_capacity(WATCHED + VIEWED);
        for i in 0..WATCHED + VIEWED {
            let (start, card) = if i < WATCHED { (watched + i * EACH, false) } else { (views.primary + (i - WATCHED) * EACH, true) };
            let (shadow, data) = copy(start, EACH, card, host, RESOURCES + i);
            // The range views read, not all of the copy (its ends inside pages).
            small.push(((shadow, start + 4000, EACH - 9000), data));
        }
        let (shadow, data) = copy(big.primary, BIG, true, host, RESOURCES + WATCHED + VIEWED);
        let heap = ((shadow, big.primary, BIG), data);
        World { watched, views, big, small, heap }
    }

    fn everything(&self) -> Vec<Range> {
        self.small.iter().map(|c| c.0.clone()).chain([self.heap.0.clone()]).collect()
    }

    fn ranges(&self, shape: Shape, s: usize, random: &mut Random) -> Vec<Range> {
        match shape {
            Shape::BigOnly => vec![self.heap.0.clone()],
            Shape::Frame if s == 0 => self.everything(),
            Shape::Frame => {
                let mut ranges: Vec<Range> = (0..LATER).map(|_| self.small[random.below(self.small.len())].0.clone()).collect();
                if s < BIG_REFRESHES {
                    ranges.push(self.heap.0.clone());
                }
                ranges
            }
        }
    }

    /// Whether a copy's bytes can be held against title memory: a CPU side
    /// of its own (one placed in title memory, `crate::inplace`, is no check).
    fn checked(copy: &(Range, *mut u8)) -> bool {
        !copy.1.is_null() && !copy.0.0.in_place()
    }

    /// Copies whose refreshed range differs from title memory (of those
    /// [`World::checked`]).
    fn stale(&self) -> usize {
        let differs = |range: &Range, data: *mut u8| {
            let start = range.0.span().0 as usize;
            // SAFETY: title memory and a copy of the harness's own, nothing
            // writing either now.
            unsafe { std::slice::from_raw_parts(range.1 as *const u8, range.2) != std::slice::from_raw_parts(data.add(range.1 - start), range.2) }
        };
        self.small.iter().chain([&self.heap]).filter(|c| World::checked(c) && differs(&c.0, c.1)).count()
    }
}

/// The pages a frame writes: (address at the primary, address through the
/// alias, the submission it comes before).
fn frame_writes(world: &World, scenario: &Scenario, permille: usize, submissions: usize, random: &mut Random) -> Vec<(usize, usize, usize)> {
    if scenario.writes == Writes::None {
        return Vec::new();
    }
    let mut writes = Vec::new();
    let mut region = |primary: usize, alias: usize, len: usize, writes: &mut Vec<(usize, usize, usize)>| {
        let pages = len / PAGE;
        for k in 0..(pages * permille).div_ceil(1000) {
            let at = random.below(pages) * PAGE + random.below(PAGE / 8) * 8;
            writes.push((primary + at, alias + at, k % submissions));
        }
    };
    if scenario.shape == Shape::Frame {
        // Write-watched memory has no alias: written the same in both.
        region(world.watched, world.watched, WATCHED * EACH, &mut writes);
        region(world.views.primary, world.views.alias, VIEWED * EACH, &mut writes);
    }
    region(world.big.primary, world.big.alias, BIG, &mut writes);
    writes
}

/// One submission through the real `Host::submit`: a host list with a
/// refresh step for each range, closed and sent as the layer sends its own
/// (`Host::execute_own`). Nanoseconds of the sending alone: making the list
/// and recording its steps is the list threads' work in the runtime.
fn submission_on_the_card(host: &'static super::Host, ranges: &[Range], lists: &mut Vec<super::HostList>) -> u64 {
    let list = host.new_list().expect("a host list");
    for (shadow, at, len) in ranges {
        shadow.refresh(&list, *at as u64, *len as u64);
    }
    list.close();
    let started = Instant::now();
    host.execute_own(&list);
    let ns = started.elapsed().as_nanos() as u64;
    lists.push(list);
    ns
}

/// Title threads writing while submissions are prepared
/// (`VICTORY_PREP_WRITERS` of them, one 8-byte write each
/// `VICTORY_PREP_WRITE_US`, spinning between): the faults then meet the
/// refresh's guarding and asking, as the title's threads' do.
struct Writers {
    stop: Arc<std::sync::atomic::AtomicBool>,
    written: Arc<AtomicU64>,
    threads: Vec<std::thread::JoinHandle<()>>,
}

impl Writers {
    fn start(n: usize, gap_us: u64, regions: Vec<(usize, usize)>) -> Writers {
        let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let written = Arc::new(AtomicU64::new(0));
        let n = if regions.is_empty() { 0 } else { n };
        let threads = (0..n)
            .map(|t| {
                let (stop, written, regions) = (stop.clone(), written.clone(), regions.clone());
                std::thread::Builder::new()
                    .name(format!("prepbench-writer-{t}"))
                    .spawn(move || {
                        let mut random = Random(0x0BAD_5EED_0000_0001 + (t as u64) * 0x9E37_79B9);
                        let gap = std::time::Duration::from_micros(gap_us);
                        let mut value = 1u64;
                        while !stop.load(Relaxed) {
                            let started = Instant::now();
                            let (at, len) = regions[random.below(regions.len())];
                            let to = at + random.below(len / 8) * 8;
                            // SAFETY: the harness's title memory, 8-aligned,
                            // never unmapped.
                            unsafe { (to as *mut u64).write_volatile(value) };
                            value += 1;
                            written.fetch_add(1, Relaxed);
                            while started.elapsed() < gap {
                                std::hint::spin_loop();
                            }
                        }
                    })
                    .expect("a writer thread")
            })
            .collect();
        Writers { stop, written, threads }
    }

    fn written(&self) -> u64 {
        self.written.load(Relaxed)
    }

    fn stop(&mut self) {
        self.stop.store(true, Relaxed);
        for thread in self.threads.drain(..) {
            let _ = thread.join();
        }
    }
}

impl Drop for Writers {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Where a scenario's background writers write: the memory it writes, at
/// the address it writes through.
fn background_regions(world: &World, scenario: &Scenario) -> Vec<(usize, usize)> {
    let pick = |pool: &Pool| if scenario.writes == Writes::Alias { pool.alias } else { pool.primary };
    match (scenario.writes, scenario.shape) {
        (Writes::None, _) => Vec::new(),
        (_, Shape::Frame) => vec![(world.watched, WATCHED * EACH), (pick(&world.views), VIEWED * EACH), (pick(&world.big), BIG)],
        (_, Shape::BigOnly) => vec![(pick(&world.big), BIG)],
    }
}

fn split_now() -> [u64; 16] {
    std::array::from_fn(|i| super::SPLIT[i].load(Relaxed))
}

struct Row {
    refreshes: f64,
    looked: f64,
    up: f64,
    counters: Counters,
    prep_ms: f64,
    best_ms: f64,
    write_ms: f64,
    stale: usize,
    /// With the card: [`super::SPLIT`]'s parts, ms a frame.
    split: [f64; 16],
    /// Background writers' writes a frame.
    background: f64,
}

fn run(world: &World, scenario: &Scenario, frames: usize, permille: usize, host: Option<&'static super::Host>) -> Row {
    let mut ranges_random = Random(0x9876_5432_1234_5671);
    let mut writes_random = Random(0x1357_9BDF_2468_ACE1);
    let submissions = if scenario.shape == Shape::Frame { SUBMISSIONS } else { BIG_REFRESHES };
    let (mut refreshes, mut looked, mut up) = (0u64, 0u64, 0u64);
    let (mut prep_ns, mut write_ns, mut best) = (0u64, 0u64, u64::MAX);
    let mut before = Counters::now();
    let mut split_before = split_now();
    let mut lists = Vec::new();
    let mut writers =
        Writers::start(knob("VICTORY_PREP_WRITERS", 0), knob("VICTORY_PREP_WRITE_US", 20) as u64, background_regions(world, scenario));
    let mut written_before = 0;
    for frame in 0..frames {
        if frame == WARM {
            before = Counters::now();
            split_before = split_now();
            written_before = writers.written();
        }
        let measured = frame >= WARM;
        let writes = frame_writes(world, scenario, permille, submissions, &mut writes_random);
        let value = frame as u64 + 2;
        let mut frame_ns = 0;
        for s in 0..submissions {
            let started = Instant::now();
            for &(primary, alias, when) in &writes {
                if when == s {
                    let at = if scenario.writes == Writes::Alias { alias } else { primary };
                    // SAFETY: the harness's own title memory, 8-aligned.
                    unsafe { (at as *mut u64).write_volatile(value) };
                }
            }
            let wrote = started.elapsed().as_nanos() as u64;
            let ranges = world.ranges(scenario.shape, s, &mut ranges_random);
            let (ns, sent) = match host {
                Some(host) => (submission_on_the_card(host, &ranges, &mut lists), 0),
                None => (submission(&ranges), taken_up(&ranges)),
            };
            if measured {
                write_ns += wrote;
                prep_ns += ns;
                frame_ns += ns;
                refreshes += ranges.len() as u64;
                looked += ranges.iter().map(|r| r.2 as u64).sum::<u64>();
                up += sent;
            }
        }
        if measured {
            best = best.min(frame_ns);
        }
        if host.is_some() {
            // The frame's flights landed before the next frame, untimed.
            super::settle_now(super::WHY_SYNC);
            lists.clear();
        }
    }
    let counters = Counters::now().since(before);
    let split_after = split_now();
    let n = (frames - WARM) as f64;
    let background = (writers.written() - written_before) as f64 / n;
    writers.stop();
    let split = std::array::from_fn(|i| split_after[i].saturating_sub(split_before[i]) as f64 / n / 1e6);
    // Everything once more, then every refreshed range must hold what title
    // memory holds.
    let all = world.everything();
    match host {
        Some(host) => {
            submission_on_the_card(host, &all, &mut lists);
            super::settle_now(super::WHY_SYNC);
            lists.clear();
        }
        None => {
            submission(&all);
            taken_up(&all);
        }
    }
    // With the card: and words of copies in the card's memory that are not
    // what their CPU sides hold (nothing in the air now).
    let card_words = host.map_or(0, |host| super::upcheck::differs_now(host).unwrap_or(u64::MAX));
    let stale = world.stale() + usize::from(card_words != 0);
    Row {
        refreshes: refreshes as f64 / n,
        looked: looked as f64 / n,
        up: up as f64 / n,
        counters,
        prep_ms: prep_ns as f64 / n / 1e6,
        best_ms: best as f64 / 1e6,
        write_ms: write_ns as f64 / n / 1e6,
        stale,
        split,
        background,
    }
}

/// The switches set for this process: every `VICTORY_` variable but the
/// bench's own knobs, so a run names what it compared (a switch added later
/// comes with no change here). `none` if nothing is set: every switch at its
/// default.
fn switches() -> String {
    let mut set: Vec<String> = std::env::vars()
        .filter(|(name, _)| name.starts_with("VICTORY_") && !name.starts_with("VICTORY_PREP_"))
        .map(|(name, value)| format!("{}={value}", name.trim_start_matches("VICTORY_")))
        .collect();
    set.sort();
    if set.is_empty() { "none".into() } else { set.join(" ") }
}

/// Both benches: the world, the scenarios, the table. `host`: through the
/// real `Host::submit` on that device; else the refresh layer alone.
fn bench(host: Option<&'static super::Host>) {
    let frames = knob("VICTORY_PREP_FRAMES", 12).max(WARM + 1);
    let permille = knob("VICTORY_PREP_PERMILLE", 10).clamp(1, 1000);
    let view = knob("VICTORY_PREP_VIEW_KB", 64).div_ceil(64) * PAGE;
    let only = std::env::var("VICTORY_PREP_ONLY").ok();
    let what = if host.is_some() { "prepcard" } else { "prepbench" };
    crate::watch::install();
    static COUNTING: std::sync::Once = std::sync::Once::new();
    // SAFETY: a handler that only counts and passes every exception on; put
    // in front of the runtime's, which is installed first.
    COUNTING.call_once(|| unsafe {
        AddVectoredExceptionHandler(1, Some(count_fault));
    });
    let setup = Instant::now();
    let world = World::new(view, host);
    // Everything taken once, whole, as at a title's first frames.
    let all = world.everything();
    match host {
        Some(host) => {
            let mut lists = Vec::new();
            submission_on_the_card(host, &all, &mut lists);
            super::settle_now(super::WHY_SYNC);
        }
        None => {
            submission(&all);
            taken_up(&all);
        }
    }
    let carded = world.small.iter().chain([&world.heap]).filter(|c| c.0.0.carded()).count();
    let seen = world.small.iter().chain([&world.heap]).filter(|c| World::checked(c)).count();
    println!(
        "{what}: {} copies ({carded} with a card side, {seen} with a CPU side checked for staleness), {} views ({} KiB each at the primary), {} frames ({} warm), {} per mille of pages \
         written, {} background writers; set up in {:.1} s",
        world.small.len() + 1,
        world.views.views + world.big.views,
        view >> 10,
        frames,
        WARM,
        permille,
        knob("VICTORY_PREP_WRITERS", 0),
        setup.elapsed().as_secs_f64()
    );
    println!(
        "{what} switches: {}; light={} ask_once={} logical processors={}",
        switches(),
        crate::watch::light(),
        crate::watch::once(),
        std::thread::available_parallelism().map_or(0, |n| n.get())
    );
    if host.is_some() && !super::relay() {
        println!(
            "{what}: the relay is off, so no submission lands: every send keeps its upload memory and its list, and the split's \
             \"card copies\" measures buffers never given back, not copies (VICTORY_RELAY=2 is the title's default)"
        );
    }
    println!(
        "{:<38} {:>9} {:>9} {:>9} {:>9} {:>9} {:>9} {:>8} {:>8} {:>9} {:>9} {:>8} {:>6}",
        "scenario (per simulated frame)", "refreshes", "unchanged", "MB looked", "MB compar", "MB taken", "MB up", "faults", "fault al", "prep ms", "best ms", "ns/refr", "stale"
    );
    let mut stale = 0;
    for scenario in SCENARIOS.iter().filter(|s| only.as_deref().is_none_or(|o| s.name.contains(o))) {
        let row = run(&world, scenario, frames, permille, host);
        let n = (frames - WARM) as f64;
        let c = row.counters;
        let ns_per = row.prep_ms * 1e6 / row.refreshes.max(1.0);
        println!(
            "{:<38} {:>9.0} {:>9.0} {:>9.1} {:>9.1} {:>9.2} {:>9.2} {:>8.0} {:>8.0} {:>9.3} {:>9.3} {:>8.0} {:>6}",
            scenario.name,
            row.refreshes,
            c.unchanged as f64 / n,
            row.looked / 1e6,
            c.compared as f64 / n / 1e6,
            c.taken as f64 / n / 1e6,
            row.up / 1e6,
            (c.faults[0] + c.faults[1]) as f64 / n,
            c.faults[2] as f64 / n,
            row.prep_ms,
            row.best_ms,
            ns_per,
            row.stale
        );
        if row.background > 0.0 {
            println!("    background writers: {:.0} writes a frame beside the submissions", row.background);
        }
        if host.is_some() {
            let ms = row.split;
            println!(
                "    split ms a frame (the submitting thread, as the frame line has it): asking {:.2} (finding what to ask {:.2}), \
                 under flights' writes {:.2}, the lists' steps {:.2} (refreshes {:.2}), snapshots {:.2}, card copies {:.2}, sending {:.2}, \
                 lock {:.2}, card steps planned {:.2}, flights {:.2}, heaps and sweep {:.2}, heaps at the end {:.2}",
                ms[0], ms[8], ms[1], ms[2], ms[6], ms[3], ms[4], ms[5], ms[11], ms[12], ms[13], ms[14], ms[15]
            );
        }
        println!(
            "{what},{},{},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0},{:.1},{:.1},{:.4},{:.4},{:.4},{:.1},{},{:.0}",
            switches().replace([' ', ','], ";"),
            scenario.name,
            row.refreshes,
            c.unchanged as f64 / n,
            row.looked,
            c.compared as f64 / n,
            c.taken as f64 / n,
            row.up,
            (c.faults[0] + c.faults[1]) as f64 / n,
            c.faults[2] as f64 / n,
            row.prep_ms,
            row.best_ms,
            row.write_ms,
            ns_per,
            row.stale,
            row.background
        );
        stale += row.stale;
    }
    println!(
        "columns: refreshes asked; of them known unchanged where a flush counts it (FLUSHES[2]); bytes of the ranges asked; bytes compared \
         dword by dword (copies with a card side, VICTORY_SEND_CHANGED=1 only); bytes taken from title memory into copies; bytes that would \
         go up to the card (CPU-only bench; the card bench sends them inside its submissions); write faults at primary addresses and in \
         write-watched memory; write faults through aliases; ms of preparation (mean, best frame); ns of preparation a refresh asked; \
         copies stale after a last full refresh and the card's work waited for (must be 0: CPU sides against title memory, plus 1 in the card \
         bench if any word of a copy in the card's memory is not its CPU side's). Title writes' own \
         time, faults included, is the 13th CSV field (ms a frame); background writers' writes a frame the 16th."
    );
    assert_eq!(stale, 0, "a refreshed range did not hold what title memory holds");
}

#[test]
#[ignore = "a measurement, not a check: run it by name with --ignored --exact --nocapture --test-threads=1"]
fn preparation_without_the_title() {
    bench(None);
}

/// As [`preparation_without_the_title`], with each submission a host list
/// of refresh steps sent through the real `Host::submit` on the PC's card
/// (the refreshes of its steps, the asking, the sends up to copies in the
/// card's memory, `ExecuteCommandLists`), and the copies the runtime's own. Its
/// time is `Host::execute_own`'s; making and recording the lists, and the
/// card's own work (waited for after each frame), are not timed.
///
/// The crate's tests run with the relay off unless they ask
/// (`crate::shadow::relay`), and with it off no submission lands: every
/// send keeps its upload memory and its list, and the "card copies" part
/// grows with buffers never given back. The title runs with it on, so with
/// `VICTORY_RELAY` unset this runs itself again in a child process with
/// `VICTORY_RELAY=2`, the title's default; set it to compare.
#[test]
#[ignore = "on the card, a process of its own: run it by name with --ignored --exact --nocapture --test-threads=1"]
fn submission_without_the_title() {
    if std::env::var_os("VICTORY_RELAY").is_none() {
        let child = std::process::Command::new(std::env::current_exe().expect("the test executable"))
            .args(["--ignored", "--exact", "host::prepbench::submission_without_the_title", "--nocapture", "--test-threads=1"])
            .env("VICTORY_RELAY", "2")
            .status()
            .expect("the bench in a child process");
        assert!(child.success(), "the bench's child process failed");
        return;
    }
    let Some(host) = super::host() else {
        eprintln!("no host GPU");
        return;
    };
    bench(Some(host));
}
