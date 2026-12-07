//! The card's memory as one budget for the whole layer: what the system
//! allows, what the layer aims to stay under, and what each pool may be
//! asked to give up for it.
//!
//! The system accounts a budget of the card's own memory to the process and
//! does not refuse what goes past it: it moves the excess to the PC's
//! memory, the card then reads it from there, and frames take seconds until
//! the device is removed (two release runs on a card with a budget of
//! 7.1 GB, as a Series S: 11.8 and 13.6 GB in use at the removal). Nothing
//! of the title's sizes itself by the host's card (its budgets are constants
//! by console), so the bound is the layer's to keep. `crate::hostmem` is
//! the account of what each pool holds; this module is what is done with it.
//!
//! **The figures.** The system's budget and use ([`figures`]) are asked once
//! a frame and held: every reader in a frame goes by the same figures, and
//! a copy made on a title thread costs no call into the system. The launch
//! may name a lower budget (`larp run --card-budget`, [`ask`]): for a
//! card other programs share, and for a run on a large card that is to
//! behave as a small one.
//!
//! **The target** is the budget less a margin ([`Figures::target`]): the
//! system's budget moves by hundreds of MB while a title runs, and what no
//! pool names (the runtime's and the driver's own) grows with it. The layer
//! aims to keep the use at or under the target.
//!
//! **The classes.** A pool is of one class ([`Class`]), which says what is
//! done with it when the use nears the target, in this order:
//! - a cache is dropped (the kept mip textures, `crate::mips` `Store::trim`;
//!   free space of the layer's heaps);
//! - what can be placed in the PC's memory instead is placed there
//!   ([`may_place`], asked when a copy is made);
//! - the title's own demand is left to the title, which bounds it by its
//!   stream budget: that budget stepped down while the world ran had the
//!   title retry refused loads tens of thousands of times a frame and shed
//!   slowly, so nothing here moves it; the player can ask for coarser
//!   streamed textures (the texture detail, [`ask_texture_drop`]), which the
//!   title then streams by its own level choice;
//! - the rest is required and is never refused.
//!
//! What was given up is counted in every build and said with the account's
//! line ([`line`]).

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

use crate::hostmem::Pool;

/// What may be done with a pool's memory when the use nears the target
/// (module comment), in the order it is done.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub(crate) enum Class {
    /// Held to save work, made again from what the title or the layer still
    /// has: dropped first.
    Cache = 0,
    /// On the card for speed, with a variant in the PC's memory.
    Placeable,
    /// What the title streams, bounded by its own stream budget.
    TitleDemand,
    /// What the title's frame cannot do without.
    Required,
}

/// Every class, in [`Class`]'s order, with its name in the line.
pub(crate) const CLASSES: [(Class, &str); 4] = [
    (Class::Cache, "cache"),
    (Class::Placeable, "placeable"),
    (Class::TitleDemand, "the title's streaming"),
    (Class::Required, "required"),
];

/// The class of `pool`'s memory on the card. The streamed textures are two
/// classes in one pool: the kept ones are a cache, counted apart by the
/// caller (`crate::mips::kept_bytes`).
pub(crate) fn class(pool: Pool) -> Class {
    match pool {
        Pool::Streamed | Pool::Geometry => Class::TitleDemand,
        Pool::Copies | Pool::Bind => Class::Placeable,
        Pool::Textures
        | Pool::FedHeap
        | Pool::RayTracing
        | Pool::FrameGen
        | Pool::Sharpen
        | Pool::Upload
        | Pool::ReadBack
        | Pool::Diagnostics
        | Pool::AliasPool => Class::Required,
    }
}

/// The budget the launch asked for, in bytes; 0: the system's.
static ASKED: AtomicU64 = AtomicU64::new(0);

/// The launch names a budget of the card's memory (`larp run
/// --card-budget`), in bytes: it takes the place of the system's where it
/// is lower. Call before the title runs.
pub fn ask(budget: Option<u64>) {
    ASKED.store(budget.unwrap_or(0), Relaxed);
    if let Some(b) = budget {
        tracing::info!("card memory: budget {} MB (--card-budget); the lower of it and the system's holds", b >> 20);
    }
    let on = overbudget_reclaim_enabled();
    tracing::info!(on, "card memory: over-budget idle pool reclaim (LARP_OVERBUDGET_RECLAIM)");
}

fn parse_reclaim_switch(value: Option<&std::ffi::OsStr>) -> bool {
    value
        .and_then(|v| v.to_str())
        .map(str::trim)
        .is_none_or(|v| {
            v != "0"
                && !v.eq_ignore_ascii_case("off")
                && !v.eq_ignore_ascii_case("false")
                && !v.eq_ignore_ascii_case("no")
        })
}

/// Whether idle pool draining and WDDM paging-cliff recovery under DXGI
/// over-budget VRAM pressure are enabled (`LARP_OVERBUDGET_RECLAIM`, default on).
#[inline]
pub(crate) fn overbudget_reclaim_enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| parse_reclaim_switch(std::env::var_os("LARP_OVERBUDGET_RECLAIM").as_deref()))
}

/// Whether the process's reported card memory usage exceeds its DXGI budget.
#[inline]
pub(crate) fn is_over_budget(f: Figures) -> bool {
    f.budget > 0 && f.used > f.budget
}

/// Detects sustained WDDM oversubscription paging cliffs (`used > budget` and
/// average frame time >= 100 ms for 3 consecutive 1 s samples) with a 60 s
/// cooldown between recovery triggers.
pub(crate) struct CliffTracker {
    streak: u32,
    last_trigger_ms: u64,
}

impl CliffTracker {
    pub(crate) const fn new() -> Self {
        Self { streak: 0, last_trigger_ms: 0 }
    }

    pub(crate) fn observe(&mut self, now_ms: u64, over_budget: bool, frame_ms: f64) -> bool {
        if over_budget && frame_ms >= 100.0 {
            self.streak += 1;
        } else {
            self.streak = 0;
            return false;
        }
        if self.streak >= 3 && (self.last_trigger_ms == 0 || now_ms.saturating_sub(self.last_trigger_ms) >= 60_000) {
            self.streak = 0;
            self.last_trigger_ms = now_ms;
            return true;
        }
        false
    }
}

/// The card's memory as the layer goes by it, in bytes.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Figures {
    /// The budget: the system's, or the launch's where that is lower.
    pub(crate) budget: u64,
    /// The system's own budget.
    pub(crate) system: u64,
    /// The card's own memory in use, by the system's count.
    pub(crate) used: u64,
}

impl Figures {
    /// What the layer aims to stay under: the budget less a sixteenth of
    /// it, at least [`MARGIN_LEAST`].
    pub(crate) fn target(&self) -> u64 {
        self.budget.saturating_sub((self.budget / 16).max(MARGIN_LEAST))
    }

    /// The free space the streamed textures' heaps are held at while the
    /// use is near the target (`crate::mips` `Store::trim`): what the
    /// textures of the next frames take with no heap made. A sixteenth of
    /// the budget, between [`RESERVE_LEAST`] and [`RESERVE_MOST`].
    pub(crate) fn reserve(&self) -> u64 {
        (self.budget / 16).clamp(RESERVE_LEAST, RESERVE_MOST)
    }
}

/// The least margin between the budget and the target.
const MARGIN_LEAST: u64 = 256 << 20;
/// The bounds of [`Figures::reserve`].
const RESERVE_LEAST: u64 = 256 << 20;
const RESERVE_MOST: u64 = 1 << 30;

/// How long figures are held when no frame begins (a load).
const HELD: Duration = Duration::from_millis(50);

/// The last look at the system: the frame and the time of it, what it
/// gave, and the bytes of the streamed textures' heaps then.
struct Look {
    frame: u64,
    at: Option<Instant>,
    figures: Option<Figures>,
    heaps: u64,
}

static LOOK: Mutex<Look> = Mutex::new(Look { frame: 0, at: None, figures: None, heaps: 0 });

/// The figures of this frame and the streamed textures' heaps' bytes at the
/// look that gave them; the system is asked at the first call of a frame
/// (and after [`HELD`] where none begins). `None`: the system reports none,
/// or no host is made yet (the frame line's telemetry asks too, and must
/// not make one).
fn look() -> (Option<Figures>, u64) {
    // Before the look is kept: a later caller with a host gets its own.
    let Some(host) = crate::host::host_if_initialized() else {
        return (None, 0);
    };
    let frame = crate::frame::current();
    let mut l = LOOK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if l.at.is_some_and(|at| l.frame == frame && at.elapsed() < HELD) {
        return (l.figures, l.heaps);
    }
    let asked = ASKED.load(Relaxed);
    l.figures = host.video_memory().map(|[system, used, ..]| Figures {
        budget: if asked == 0 { system } else { system.min(asked) },
        system,
        used,
    });
    l.heaps = crate::texheap::bytes().map_or(0, |[heaps, _]| heaps);
    PLACED_SINCE.store(0, Relaxed);
    (l.frame, l.at) = (frame, Some(Instant::now()));
    add(LOOKS, 1);
    if l.figures.is_some_and(|f| f.used > f.target()) {
        add(LOOKS_OVER, 1);
    }
    (l.figures, l.heaps)
}

/// The card's memory as the layer goes by it this frame; `None`: the
/// system reports no figures.
pub(crate) fn figures() -> Option<Figures> {
    look().0
}

/// The texture detail the player asked for (`larp_game` `settings.rs`
/// `Target::TextureDetail`): how many levels below the title's choice every
/// streamed texture is asked for, 0 to 2. The title's own band choice is
/// replaced whole by one that takes this many bands off its answer
/// (`apps/larp` `hooks.rs` `stream_band`); the title then drops the
/// levels through its own jobs and sets its own views. Textures loaded
/// whole with their resource have no bands and keep every level.
///
/// VI-M: [`TEXTURE_DROP_DEFAULT`] while the player has chosen nothing, which
/// is what the card's size gives ([`texture_drop_default`]).
static TEXTURE_DROP: AtomicU64 = AtomicU64::new(TEXTURE_DROP_DEFAULT);

/// [`TEXTURE_DROP`] left at its default.
const TEXTURE_DROP_DEFAULT: u64 = u64::MAX;

/// What [`texture_drop_default`] found for this card; [`TEXTURE_DROP_DEFAULT`]
/// until the host's adapter is known.
static TEXTURE_DROP_OF_CARD: AtomicU64 = AtomicU64::new(TEXTURE_DROP_DEFAULT);

/// The default levels down for a card with `dedicated` bytes of its own
/// memory: one for a card of 6 GB or less, none above (VI-M; larp's default
/// is none on every card). VI-M 1 to 10 dropped a level on 8 GB cards too:
/// one PC's log (RTX 2080 SUPER, 7987 MB, as a Series S) had shown frames of
/// 2 to 5 s every 20 to 40 s, before the stream budget was lowered for
/// such cards (`pager::auto_stream_budget`). With that budget the level
/// down only blurred what is near the camera (VI-M 11: the player close up
/// blurry, people further off sharp), with 1.4 GB of the card unused. A
/// level down takes about three quarters off the nearest streamed textures.
/// 0 bytes (no figure) keeps every level.
fn default_drop_for(dedicated: u64) -> u32 {
    const SMALL: u64 = 6656 << 20; // 6 GB cards report 5.8 to 6.2 GB
    u32::from(dedicated != 0 && dedicated <= SMALL)
}

/// The levels down while the player has chosen nothing ([`default_drop_for`]
/// of the host's card); 0 until the host is there.
pub fn texture_drop_default() -> u32 {
    match TEXTURE_DROP_OF_CARD.load(Relaxed) {
        TEXTURE_DROP_DEFAULT => {
            let Some(host) = crate::host::host() else { return 0 };
            let levels = default_drop_for(host.dedicated_video_memory());
            if TEXTURE_DROP_OF_CARD.swap(u64::from(levels), Relaxed) == TEXTURE_DROP_DEFAULT {
                tracing::info!(
                    "card memory: texture detail left at default, streamed textures {levels} levels below the title's choice                      for this card (texture_detail in the menu, LARP_TEXTURE_DETAIL)"
                );
            }
            levels
        }
        levels => levels as u32,
    }
}

/// Whether the title's band choice is the layer's (`stream_band` placed).
static TEXTURE_DROP_PLACED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The player's texture detail: `levels` below the title's choice; `None`:
/// nothing chosen, the card's default ([`texture_drop_default`]).
pub fn ask_texture_drop(levels: Option<u32>) {
    let Some(levels) = levels else {
        TEXTURE_DROP.store(TEXTURE_DROP_DEFAULT, Relaxed);
        return;
    };
    let levels = levels.min(MOST_TEXTURE_DROP);
    if TEXTURE_DROP.swap(u64::from(levels), Relaxed) != u64::from(levels) {
        tracing::info!("card memory: streamed textures {levels} levels below the title's choice");
    }
}

/// The most levels [`ask_texture_drop`] takes: the bands are four, and the
/// coarsest stays.
const MOST_TEXTURE_DROP: u32 = 2;

/// The levels below the title's choice; read at every band the title
/// chooses.
pub fn texture_drop() -> u32 {
    match TEXTURE_DROP.load(Relaxed) {
        TEXTURE_DROP_DEFAULT => texture_drop_default(),
        levels => levels as u32,
    }
}

/// The title's band choice is the layer's: [`ask_texture_drop`] reaches it.
pub fn texture_drop_placed() {
    TEXTURE_DROP_PLACED.store(true, Relaxed);
}

/// The texture detail's line for the menu: empty when it takes effect.
pub fn texture_drop_status() -> String {
    if TEXTURE_DROP_PLACED.load(Relaxed) {
        String::new()
    } else {
        larp_core::i18n::text("status.texture_drop_inactive").to_owned()
    }
}

/// Whether the streamed textures' heaps may grow by `bytes`: the use, with
/// what those heaps grew by since the frame's look, stays at or under the
/// target. With no figures, they may.
pub(crate) fn may_grow(bytes: u64) -> bool {
    let (Some(f), at_look) = look() else { return true };
    let grown = crate::texheap::bytes().map_or(0, |[heaps, _]| heaps.saturating_sub(at_look));
    f.used + grown + bytes <= f.target()
}

/// Whether a copy of title memory of `bytes` may be made in the card's
/// memory instead of the PC's (`crate::shadow`): with it the use stays
/// under four fifths of the budget. Copies are made as the world loads,
/// before its textures and targets are on the card: the fifth is theirs.
/// With no figures, it may. What was allowed since the frame's look is
/// counted with the use: a load makes many copies between two looks.
pub(crate) fn may_place(bytes: u64) -> bool {
    let Some(f) = figures() else { return true };
    let may = f.used + PLACED_SINCE.load(Relaxed) + bytes <= f.budget / 10 * 8;
    if may {
        PLACED_SINCE.fetch_add(bytes, Relaxed);
    }
    may
}

/// Whether the host copies of the title's alias pool share memory as the
/// title's resources share pages (`crate::poolheap`): on a card whose
/// budget is under [`SHARE_UNDER`]. Sharing saves memory and nothing else,
/// so a card with room keeps a host copy of its own for each resource.
/// `LARP_ALIAS_SHARE=1` or `0` says it for the run, whatever the card.
pub(crate) fn share_pool() -> bool {
    static ASKED: std::sync::LazyLock<Option<bool>> =
        std::sync::LazyLock::new(|| match std::env::var("LARP_ALIAS_SHARE").as_deref() {
            Ok("1") => Some(true),
            Ok("0") => Some(false),
            _ => None,
        });
    // By the first figures there are, and then for the run: the budget
    // moves while the title runs, and a pool laid out is not taken apart.
    static BY_BUDGET: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    ASKED.unwrap_or_else(|| match BY_BUDGET.get() {
        Some(&share) => share,
        None => figures().is_some_and(|f| *BY_BUDGET.get_or_init(|| f.budget < SHARE_UNDER)),
    })
}

/// The budget under which the alias pool's host copies share memory
/// ([`share_pool`]): as a Series S, with a host copy each, the layer held
/// 9.4 to 9.7 GB on the card. (The system's budget is under the card's
/// size: a card of 10 GB has about 9.)
const SHARE_UNDER: u64 = 10 << 30;

/// The bytes [`may_place`] allowed since the last look at the system.
static PLACED_SINCE: AtomicU64 = AtomicU64::new(0);

// What was given up and what went past the target, since the last line.
const LOOKS: usize = 0;
const LOOKS_OVER: usize = 1;
/// Kept textures dropped for the target, and their bytes.
pub(crate) const KEPT_DROPPED: usize = 2;
pub(crate) const KEPT_DROPPED_BYTES: usize = 3;
/// Textures placed in a heap made past the target (no room in the heaps
/// there were), and textures larger than a heap, given one of their own.
pub(crate) const PAST_TARGET: usize = 4;
pub(crate) const OWN_HEAP: usize = 5;
/// Streamed textures placed; those of them placed on 4 KiB, and the bytes
/// that took less than the default alignment would have
/// (`crate::texheap`).
pub(crate) const PLACED: usize = 6;
pub(crate) const PLACED_SMALL: usize = 7;
pub(crate) const PLACED_SMALL_SAVED: usize = 8;
const COUNTS: usize = 9;

static COUNT: [AtomicU64; COUNTS] = [const { AtomicU64::new(0) }; COUNTS];

/// Counts `n` of `what` (one of the constants above).
pub(crate) fn add(what: usize, n: u64) {
    COUNT[what].fetch_add(n, Relaxed);
}

/// The budget's part of the account's line (`crate::hostmem` `line`), with
/// `kept` bytes of kept textures and the account `a`; the counts are since
/// the last call.
pub(crate) fn line(a: &crate::hostmem::Account, kept: u64) -> String {
    let c: [u64; COUNTS] = std::array::from_fn(|i| COUNT[i].swap(0, Relaxed));
    let mb = |b: u64| b >> 20;
    let Some(f) = figures() else {
        return "; the card's budget: the system reports no figures, so nothing is bounded".to_owned();
    };
    let mut by = [0u64; CLASSES.len()];
    for (pool, bytes) in a.largest(crate::hostmem::Place::Card) {
        by[class(pool) as usize] += bytes;
    }
    // The kept textures are the streamed pool's cache; the heaps' free
    // space is nobody's.
    let kept = kept.min(by[Class::TitleDemand as usize]);
    by[Class::TitleDemand as usize] -= kept;
    by[Class::Cache as usize] += kept + a.free[crate::hostmem::Place::Card as usize];
    let named: u64 = by.iter().sum();
    by[Class::Required as usize] += f.used.saturating_sub(named);
    let classes = CLASSES.iter().map(|&(class, name)| format!("{name} {}", mb(by[class as usize]))).collect::<Vec<_>>().join(", ");
    let heaps = crate::texheap::blocks().map_or(String::new(), |[blocks, pooled, all]| {
        format!(
            "; the streamed textures' heaps: {blocks} blocks ({} MB pooled), {} MB in heaps of one texture",
            mb(pooled),
            mb(all.saturating_sub(pooled))
        )
    });
    format!(
        "; the card's budget: target {} of a budget of {}{}, the use {} it by {}; by class: {classes} (what no pool names \
         is with the required){heaps}; since the last line: {} of {} looks over the target, {} kept textures dropped for \
         it ({} MB), {} textures placed in a heap made past it, {} given a heap of their own; of {} streamed textures \
         placed {} on 4 KiB, {} MB less than at 64 KiB",
        mb(f.target()),
        mb(f.budget),
        if f.budget < f.system { " (--card-budget)" } else { "" },
        if f.used > f.target() { "over" } else { "under" },
        mb(f.used.abs_diff(f.target())),
        c[LOOKS_OVER],
        c[LOOKS],
        c[KEPT_DROPPED],
        mb(c[KEPT_DROPPED_BYTES]),
        c[PAST_TARGET],
        c[OWN_HEAP],
        c[PLACED],
        c[PLACED_SMALL],
        mb(c[PLACED_SMALL_SAVED]),
    )
}

#[cfg(test)]
mod texture_default_tests {
    use super::default_drop_for;

    #[test]
    fn a_card_of_6_gb_or_less_streams_a_level_down() {
        assert_eq!(default_drop_for(6144 << 20), 1);
        assert_eq!(default_drop_for(4096 << 20), 1);
    }

    #[test]
    fn an_8_gb_card_keeps_every_level() {
        assert_eq!(default_drop_for(7987 << 20), 0); // RTX 2080 SUPER as the system reports it
        assert_eq!(default_drop_for(8192 << 20), 0);
    }

    #[test]
    fn a_larger_card_or_one_without_a_figure_keeps_every_level() {
        assert_eq!(default_drop_for(10240 << 20), 0);
        assert_eq!(default_drop_for(12 << 30), 0);
        assert_eq!(default_drop_for(0), 0);
    }
}

#[cfg(test)]
mod overbudget_tests {
    use std::ffi::OsStr;

    use super::{CliffTracker, Figures, is_over_budget, parse_reclaim_switch};

    #[test]
    fn reclaim_switch_defaults_on_and_honors_disable_words() {
        assert!(parse_reclaim_switch(None));
        assert!(parse_reclaim_switch(Some(OsStr::new(""))));
        assert!(parse_reclaim_switch(Some(OsStr::new("1"))));
        assert!(parse_reclaim_switch(Some(OsStr::new("on"))));
        for off in ["0", "off", "OFF", "false", "FALSE", "no", "NO", " 0 ", "off\r\n"] {
            assert!(!parse_reclaim_switch(Some(OsStr::new(off))), "{off:?} should disable");
        }
    }

    #[test]
    fn is_over_budget_requires_positive_budget_and_strict_excess() {
        assert!(!is_over_budget(Figures { budget: 0, system: 0, used: 100 }));
        assert!(!is_over_budget(Figures { budget: 1000, system: 1000, used: 1000 }));
        assert!(is_over_budget(Figures { budget: 1000, system: 1000, used: 1001 }));
    }

    #[test]
    fn cliff_tracker_triggers_after_three_slow_overbudget_samples_and_cools_down() {
        let mut tracker = CliffTracker::new();
        assert!(!tracker.observe(1_000, true, 110.0));
        assert!(!tracker.observe(2_000, true, 120.0));
        // Recovery resets the streak.
        assert!(!tracker.observe(3_000, false, 120.0));
        assert!(!tracker.observe(4_000, true, 120.0));
        assert!(!tracker.observe(5_000, true, 50.0));

        // 3 consecutive slow over-budget samples trigger.
        assert!(!tracker.observe(6_000, true, 100.0));
        assert!(!tracker.observe(7_000, true, 115.0));
        assert!(tracker.observe(8_000, true, 125.0));

        // Suppressed during 60s cooldown even after 3 more slow samples.
        assert!(!tracker.observe(9_000, true, 125.0));
        assert!(!tracker.observe(10_000, true, 125.0));
        assert!(!tracker.observe(11_000, true, 125.0));

        // Fires again once 60s have elapsed since last trigger (8_000 + 60_000 = 68_000).
        assert!(!tracker.observe(66_000, true, 125.0));
        assert!(!tracker.observe(67_000, true, 125.0));
        assert!(tracker.observe(68_000, true, 125.0));
    }
}
