//! Bounded refresh-work census (`VICTORY_COPY_WORK=1`, diagnostics only).
//!
//! Adapted from the November 30 memory-research handoff. Existing #2960 and
//! #3271 observe refresh costs; this narrow counter-only census distinguishes
//! Shadow lifetimes, including reused addresses, and observes clean checks
//! that skip update entirely. It does not replace their timers or reader probes.
//!
//! The registry retains at most 8192 metadata records, never Shadows, D3D12
//! objects or title bytes. A copy registers lazily once; events then touch its
//! cached atomics, without a registry lookup or lock. Feature-off builds omit
//! the hooks. With diagnostics compiled, each Shadow still has a dormant
//! OnceLock and checks read the cached flag while off. Off creates no census
//! registry records or batched observation allocations; it is not zero cost.
//! The first 8192 registered lifetimes, including retired records, fill the book; later
//! lifetimes are explicitly untracked. Request events ignore empty overlap.
//!
//! A Shadow ID is a host-copy lifetime, not a physical allocation identity.
//! Refresh and mirror-copy bytes are requests; update bytes are the existing
//! method's reported result. Repeated/overlapping requests count repeatedly.
//! Native CPU reads, GPU stores and ownership are not inferred. These counters
//! neither certify GPU-only memory nor authorize changing readback policy.

mod model;

use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, Ordering};
pub(crate) use model::{Event, Identity, Record};
use model::{Counter, Registry, Snapshot};

const LIMIT: usize = 8192;
const TOP: usize = 12;
static BOOK: Mutex<Registry> = Mutex::new(Registry::new(LIMIT));
static PREVIOUS: Mutex<Vec<Snapshot>> = Mutex::new(Vec::new());
static REPORTING: AtomicBool = AtomicBool::new(false);
static BATCH_UNOBSERVED: Counter = Counter::new();

pub(crate) fn on() -> bool {
    crate::asked_for!("VICTORY_COPY_WORK")
}

pub(crate) fn register(identity: Identity) -> Option<Arc<Record>> {
    BOOK.lock().unwrap_or_else(|e| e.into_inner()).register(identity)
}

/// At most LIMIT borrowed metadata records per batched call, not Shadows.
/// Keeping this optional avoids a new allocation while the switch is off.
pub(crate) struct Batch<'a> {
    records: Vec<(usize, &'a Record, u64, u64)>,
}

impl<'a> Batch<'a> {
    pub(crate) fn new() -> Option<Self> {
        on().then(|| Self { records: Vec::new() })
    }

    pub(crate) fn record(&mut self, index: usize, record: &'a Record, address: u64, len: u64) {
        if self.records.len() < LIMIT {
            self.records.push((index, record, address, len));
        } else {
            // Explicitly report missing observations; never turn a full
            // diagnostic book into a false claim that work was clean.
            // Totals count skipped input spans and their unclipped lengths.
            BATCH_UNOBSERVED.add(len);
        }
    }

    pub(crate) fn finish(self, results: &[bool]) {
        for (index, record, address, len) in self.records {
            record.check(address, len, results[index]);
        }
    }
}

struct Reporting;
impl Drop for Reporting {
    fn drop(&mut self) { REPORTING.store(false, Ordering::Release); }
}

/// Report every retained lifetime against its preceding snapshot, including
/// copies absent from the previous top twelve. Relaxed multi-field snapshots
/// are approximate, not coherent transactions. Saturated counters stop growing.
pub(crate) fn log() {
    if !on() || REPORTING.compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed).is_err() {
        return;
    }
    let _reporting = Reporting;
    let began = std::time::Instant::now();
    let (now, untracked) = {
        let book = BOOK.lock().unwrap_or_else(|e| e.into_inner());
        (book.records.iter().map(|r| r.snapshot()).collect::<Vec<_>>(), book.dropped)
    };
    let (tracked, live, saturated) = (now.len(), now.iter().filter(|r| r.live).count(),
        now.iter().filter(|r| r.saturated()).count());
    let mut previous = PREVIOUS.lock().unwrap_or_else(|e| e.into_inner());
    let mut changed: Vec<_> = now.iter().enumerate().map(|(i, row)| {
        previous.get(i).filter(|before| before.identity.id == row.identity.id)
            .map_or_else(|| row.clone(), |before| row.since(before))
    }).filter(Snapshot::active).collect();
    *previous = now;
    drop(previous);
    changed.sort_unstable_by_key(|row| std::cmp::Reverse(row.rank()));
    let (batch_unobserved_spans_total, batch_unobserved_requested_bytes_total) = BATCH_UNOBSERVED.get();
    tracing::info!(tracked, live, untracked_lifetimes_total = untracked, saturated,
        batch_unobserved_spans_total, batch_unobserved_requested_bytes_total,
        active = changed.len(), shown = changed.len().min(TOP), limit = LIMIT,
        "copy work census: interval copy rows; cumulative coverage totals, not ownership or native CPU reads");
    for row in changed.into_iter().take(TOP) {
        let c = row.events;
        tracing::info!(id = row.identity.id, start = format_args!("{:#x}", row.identity.start),
            len = row.identity.len, live = row.live, retired_in_interval = row.retired_in_interval,
            window = row.identity.window, two_sided = row.identity.card,
            cpu_mapped_vram = row.identity.mapped, in_place = row.identity.in_place,
            refresh_calls = c[0].0, refresh_requested = c[0].1,
            check_calls = c[1].0, check_requested = c[1].1,
            clean_calls = c[2].0, clean_requested = c[2].1,
            update_calls = c[3].0, update_reported = c[3].1,
            mirror_copy_calls = c[4].0, mirror_copy_requested = c[4].1,
            "copy work census copy");
    }
    tracing::info!(us = began.elapsed().as_micros() as u64, "copy work census report time");
}
