use std::collections::{BTreeMap, VecDeque};
use std::sync::Mutex;

pub(super) const LINEAR_POOL_MOST: u64 = 256 << 20;
/// Minimum idle time for a returned buffer before eviction under pressure.
pub(super) const LINEAR_IDLE_MS: u64 = 2_000;

pub(super) struct LinearSpares<T> {
    buffers: BTreeMap<u64, VecDeque<(u64, T)>>,
    bytes: u64,
    over_budget: bool,
}

impl<T> LinearSpares<T> {
    pub(super) const fn new() -> Self {
        Self {
            buffers: BTreeMap::new(),
            bytes: 0,
            over_budget: false,
        }
    }

    pub(super) fn take(&mut self, size: u64) -> Option<T> {
        let (_, item) = self.buffers.get_mut(&size)?.pop_back()?;
        self.bytes -= size;
        Some(item)
    }

    /// `now` is sampled under the pool lock, so entries are ordered by return.
    pub(super) fn give(&mut self, size: u64, now: u64, clone: impl FnOnce() -> T) {
        if size <= LINEAR_POOL_MOST - self.bytes {
            self.buffers
                .entry(size)
                .or_default()
                .push_back((now, clone()));
            self.bytes += size;
        }
    }

    /// Every spare, for a trim under pressure: the caller drops them after
    /// unlocking.
    pub(super) fn take_all(&mut self) -> Vec<T> {
        self.bytes = 0;
        std::mem::take(&mut self.buffers).into_values().flatten().map(|(_, item)| item).collect()
    }

    /// The bytes the spares hold.
    #[cfg(test)]
    pub(super) fn bytes(&self) -> u64 {
        self.bytes
    }

    fn pressured(&self, budget: u64, used: u64) -> bool {
        if budget == 0 { self.over_budget } else { used >= budget }
    }

    /// Returns expired spares; the caller drops them after unlocking.
    pub(super) fn room(&mut self, budget: u64, used: u64, now: u64) -> Vec<T> {
        self.over_budget = self.pressured(budget, used);
        let mut retired = Vec::new();
        if self.over_budget {
            self.buffers.retain(|size, bucket| {
                while bucket
                    .front()
                    .is_some_and(|(returned, _)| now.saturating_sub(*returned) >= LINEAR_IDLE_MS)
                {
                    let (_, item) = bucket.pop_front().unwrap();
                    self.bytes -= size;
                    retired.push(item);
                }
                !bucket.is_empty()
            });
        }
        retired
    }
}

/// The texture pool has already had its turn with the original sample.
/// Recheck the card only if this pool has a buffer it would trim, with the
/// mutex released while the driver answers.
pub(super) fn sweep<T>(
    spares: &Mutex<LinearSpares<T>>,
    video: [u64; 4],
    now: u64,
    refresh: impl FnOnce() -> Option<[u64; 4]>,
) -> Vec<T> {
    let [budget, used, ..] = video;
    let mut pool = spares.lock().unwrap_or_else(|e| e.into_inner());
    let could_trim = pool.pressured(budget, used) && pool.buffers.values().any(|bucket| {
        bucket.front().is_some_and(|(returned, _)| now.saturating_sub(*returned) >= LINEAR_IDLE_MS)
    });
    if !could_trim {
        return pool.room(budget, used, now);
    }
    drop(pool);
    let [budget, used, ..] = refresh().filter(|v| v[0] != 0).unwrap_or(video);
    spares.lock().unwrap_or_else(|e| e.into_inner()).room(budget, used, now)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linear_spares_recheck_only_when_they_would_trim() {
        let spares = Mutex::new(LinearSpares::new());
        let over = [64, 64, 0, 0];
        let under = [64, 63, 0, 0];
        assert!(sweep(&spares, over, LINEAR_IDLE_MS, || panic!("empty pool")).is_empty());
        spares.lock().unwrap().give(16, 0, || 1);
        assert!(sweep(&spares, over, LINEAR_IDLE_MS - 1, || panic!("warm spare")).is_empty());
        assert!(sweep(&spares, under, LINEAR_IDLE_MS, || panic!("under budget")).is_empty());
        assert!(sweep(&spares, over, LINEAR_IDLE_MS, || {
            assert!(spares.try_lock().is_ok(), "do not query DXGI with the pool locked");
            Some(under)
        }).is_empty());
        assert_eq!(sweep(&spares, over, LINEAR_IDLE_MS, || Some([0; 4])), vec![1]);
    }

    #[test]
    fn linear_spares_expire_only_cold_returned_buffers_at_the_local_budget() {
        let mut pool = LinearSpares::new();
        pool.give(16, 0, || 1);
        pool.give(16, 1, || 2);
        let checked_out = pool.take(16).unwrap();
        pool.give(16, LINEAR_IDLE_MS - 1, || 3);
        assert!(pool.room(64, 64, LINEAR_IDLE_MS - 1).is_empty());
        assert!(pool.room(64, 63, LINEAR_IDLE_MS).is_empty());
        assert_eq!(pool.room(64, 64, LINEAR_IDLE_MS), vec![1]);
        assert_eq!(pool.take(16), Some(3));
        assert_eq!(checked_out, 2);
        assert_eq!(pool.bytes, 0);
    }

    #[test]
    fn linear_spares_reuse_hot_buffers_under_persistent_pressure() {
        let mut pool = LinearSpares::new();
        pool.give(LINEAR_POOL_MOST, 0, || 1);
        pool.give(16, 0, || panic!("cache limit must still apply"));
        assert!(pool.room(64, 65, 0).is_empty());
        for now in (1_000..=4_000).step_by(1_000) {
            assert!(pool.room(0, 0, now).is_empty());
            let item = pool.take(LINEAR_POOL_MOST).expect("recently used spare");
            pool.give(LINEAR_POOL_MOST, now, || item);
        }
        assert_eq!(pool.room(0, 0, 4_000 + LINEAR_IDLE_MS), vec![1]);
        assert_eq!(pool.bytes, 0);
    }
}
