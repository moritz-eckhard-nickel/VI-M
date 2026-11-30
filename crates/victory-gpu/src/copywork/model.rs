//! Bounded metadata counters. These records own no resource or title memory.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};

pub(super) const EVENTS: usize = 5;

#[derive(Clone, Copy)]
#[repr(usize)]
pub(crate) enum Event {
    Refresh,
    Check,
    CleanCheck,
    Update,
    MirrorCopy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Identity {
    pub id: u64,
    pub start: u64,
    pub len: u64,
    pub window: bool,
    /// A second GPU-visible side exists; it need not be device-local VRAM.
    pub card: bool,
    /// CPU-mapped VRAM, not a claim about title address mappings.
    pub mapped: bool,
    pub in_place: bool,
}

#[derive(Default)]
pub(super) struct Counter {
    calls: AtomicU64,
    amount: AtomicU64,
}

impl Counter {
    pub const fn new() -> Self {
        Self { calls: AtomicU64::new(0), amount: AtomicU64::new(0) }
    }

    pub fn add(&self, amount: u64) {
        let _ = self.calls.fetch_update(Relaxed, Relaxed, |n| Some(n.saturating_add(1)));
        let _ = self.amount.fetch_update(Relaxed, Relaxed, |n| Some(n.saturating_add(amount)));
    }

    pub fn get(&self) -> (u64, u64) {
        (self.calls.load(Relaxed), self.amount.load(Relaxed))
    }
}

pub(crate) struct Record {
    pub identity: Identity,
    live: AtomicBool,
    events: [Counter; EVENTS],
}

impl Record {
    fn new(identity: Identity) -> Self {
        Self { identity, live: AtomicBool::new(true), events: std::array::from_fn(|_| Counter::default()) }
    }

    /// Repeated/overlapping requests count repeatedly; these are traffic
    /// requests, never a union of bytes or proof of which GPU lanes stored.
    pub fn note(&self, event: Event, address: u64, len: u64) {
        let from = address.max(self.identity.start);
        let to = address.saturating_add(len).min(self.identity.start.saturating_add(self.identity.len));
        if from < to {
            self.events[event as usize].add(to - from);
        }
    }

    pub fn check(&self, address: u64, len: u64, clean: bool) {
        self.note(Event::Check, address, len);
        if clean {
            self.note(Event::CleanCheck, address, len);
        }
    }

    /// Outcome counters count calls even when no byte changed.
    pub fn amount(&self, event: Event, bytes: u64) {
        self.events[event as usize].add(bytes);
    }

    pub fn retire(&self) {
        self.live.store(false, Relaxed);
    }

    pub fn snapshot(&self) -> Snapshot {
        Snapshot { identity: self.identity, live: self.live.load(Relaxed), retired_in_interval: false,
            events: std::array::from_fn(|i| self.events[i].get()) }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Snapshot {
    pub identity: Identity,
    pub live: bool,
    pub retired_in_interval: bool,
    pub events: [(u64, u64); EVENTS],
}

impl Snapshot {
    /// Previous and current loads are not an atomic transaction. Clamp
    /// independent deltas and do not derive invariants from adjacent fields.
    pub fn since(&self, before: &Self) -> Self {
        debug_assert_eq!(self.identity.id, before.identity.id);
        Self {
            identity: self.identity,
            live: self.live,
            retired_in_interval: before.live && !self.live,
            events: std::array::from_fn(|i| (
                self.events[i].0.saturating_sub(before.events[i].0),
                self.events[i].1.saturating_sub(before.events[i].1),
            )),
        }
    }

    pub fn active(&self) -> bool {
        self.retired_in_interval || self.events.iter().any(|&(calls, bytes)| calls > 0 || bytes > 0)
    }

    pub fn saturated(&self) -> bool {
        self.events.iter().any(|&(calls, bytes)| calls == u64::MAX || bytes == u64::MAX)
    }

    pub fn rank(&self) -> (u64, u64, u64) {
        (self.events[Event::Check as usize].0,
         self.events[Event::MirrorCopy as usize].1.saturating_add(self.events[Event::Update as usize].1),
         self.identity.id)
    }
}

pub(super) struct Registry {
    limit: usize,
    pub dropped: u64,
    pub records: Vec<Arc<Record>>,
}

impl Registry {
    pub const fn new(limit: usize) -> Self {
        Self { limit, dropped: 0, records: Vec::new() }
    }

    /// Called once per Shadow through its OnceLock. The lifetime limit
    /// includes retired records so creation/destruction cannot grow memory.
    pub fn register(&mut self, identity: Identity) -> Option<Arc<Record>> {
        if self.records.len() >= self.limit {
            self.dropped = self.dropped.saturating_add(1);
            return None;
        }
        let record = Arc::new(Record::new(identity));
        self.records.push(record.clone());
        Some(record)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity(id: u64) -> Identity {
        Identity { id, start: 4096, len: 4096, window: false, card: true, mapped: false, in_place: false }
    }

    #[test]
    fn overlapping_requests_are_not_mistaken_for_distinct_bytes() {
        let record = Record::new(identity(1));
        record.note(Event::Refresh, 4096, 1024);
        record.note(Event::Refresh, 4096, 1024);
        record.note(Event::Refresh, 0, 4100);
        record.note(Event::Refresh, 8190, 100);
        record.note(Event::Refresh, 9000, 10);
        assert_eq!(record.snapshot().events[Event::Refresh as usize], (4, 2054));
    }

    #[test]
    fn overflowing_request_ends_are_clipped_without_wrapping() {
        let record = Record::new(identity(1));
        record.note(Event::MirrorCopy, 4096, u64::MAX);
        assert_eq!(record.snapshot().events[Event::MirrorCopy as usize], (1, 4096));
        record.note(Event::MirrorCopy, u64::MAX, 20);
        assert_eq!(record.snapshot().events[Event::MirrorCopy as usize], (1, 4096));
    }

    #[test]
    fn concurrent_producers_preserve_all_completed_events() {
        let record = Arc::new(Record::new(identity(1)));
        std::thread::scope(|scope| {
            for _ in 0..4 {
                let record = &record;
                scope.spawn(move || { for _ in 0..1000 { record.check(4096, 64, true); } });
            }
        });
        assert_eq!(record.snapshot().events[Event::Check as usize], (4000, 256000));
        assert_eq!(record.snapshot().events[Event::CleanCheck as usize], (4000, 256000));
    }

    #[test]
    fn reused_addresses_keep_distinct_resource_lifetimes() {
        let mut registry = Registry::new(2);
        let first = registry.register(identity(1)).unwrap();
        first.note(Event::Update, 4096, 128);
        first.retire();
        let second = registry.register(identity(2)).unwrap();
        second.note(Event::Refresh, 4096, 64);
        assert!(!first.snapshot().live);
        assert!(second.snapshot().live);
        assert_eq!(second.snapshot().events[Event::Update as usize], (0, 0));
        assert_eq!(first.snapshot().events[Event::Refresh as usize], (0, 0));
    }

    #[test]
    fn retirement_does_not_allow_unbounded_diagnostic_retention() {
        let mut registry = Registry::new(1);
        registry.register(identity(1)).unwrap().retire();
        for id in 2..102 { assert!(registry.register(identity(id)).is_none()); }
        assert_eq!(registry.records.len(), 1);
        assert_eq!(registry.dropped, 100);
    }

    #[test]
    fn independent_snapshots_use_nonnegative_interval_deltas() {
        let record = Record::new(identity(1));
        record.check(4096, 64, false);
        let first = record.snapshot();
        record.check(4096, 128, true);
        let second = record.snapshot();
        assert_eq!(second.since(&first).events[Event::Check as usize], (1, 128));
        assert_eq!(second.since(&first).events[Event::CleanCheck as usize], (1, 128));
        assert!(!first.since(&second).active());
    }

    #[test]
    fn outcome_amounts_saturate_and_report_that_limit() {
        let record = Record::new(identity(1));
        record.amount(Event::Update, u64::MAX - 1);
        record.amount(Event::Update, 10);
        let snapshot = record.snapshot();
        assert_eq!(snapshot.events[Event::Update as usize], (2, u64::MAX));
        assert!(snapshot.saturated());
    }

    #[test]
    fn a_zero_registration_limit_allocates_no_records() {
        let mut registry = Registry::new(0);
        assert!(registry.register(identity(1)).is_none());
        assert!(registry.records.is_empty());
        assert_eq!(registry.dropped, 1);
    }


    #[test]
    fn an_amount_only_interval_is_not_lost_between_relaxed_loads() {
        let record = Record::new(identity(1));
        record.amount(Event::Update, 0);
        let first = record.snapshot();
        let mut second = first.clone();
        second.events[Event::Update as usize].1 = 64;
        let interval = second.since(&first);
        assert_eq!(interval.events[Event::Update as usize], (0, 64));
        assert!(interval.active());
    }

    #[test]
    fn retirement_is_an_interval_event_only_once() {
        let record = Record::new(identity(1));
        let before = record.snapshot();
        record.retire();
        let after = record.snapshot();
        let interval = after.since(&before);
        assert!(interval.active());
        assert!(interval.retired_in_interval);
        assert!(!after.since(&after).active());
    }

}
