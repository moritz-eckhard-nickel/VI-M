//! Frame pacing: the title sets a frame interval and waits for each frame
//! to begin. Ours is a clock started by the first interval set, ticking
//! once per interval; the token is the frame number. Each event kind
//! (origin, vblank, flip) happens once per tick, so two waits for the same
//! kind never end on the same tick: the title polls the origin
//! with "token on time-out" (starting its next frame at once) and is paced
//! by a blocking wait for the flip before each present.
//!
//! shortcut: event offsets are ignored (every event is at the tick); tie
//! the clock to presentation if a title paces by them.
//!
//! `LARP_FRAME_RATE` (`larp_core::pacing`, the one parser the settings and
//! the display modes read too) puts our interval in place of the title's,
//! but only above the title's own range: `0`/`uncap`/`unlimited` is a zero
//! interval, so every wait ends at once and the run is limited by the
//! frame's work, not by a 60 Hz tick, and a rate above 60 is that rate.
//! A rate of 1..=60 and an unset variable leave the title's own interval in
//! place, exactly as before.
#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use crate::object::{HRESULT, S_FALSE, S_OK, This};

/// What a wait returns when its time is up first.
const TIMEOUT: HRESULT = S_FALSE;
/// The frame-origin event: the one that starts frames and makes tokens.
const ORIGIN: u32 = 0;
/// Make the frame's token even if the wait times out (the title starts the
/// frame early).
const TOKEN_ON_TIMEOUT: u32 = 2;
const SIXTIETH: Duration = Duration::from_micros(16_667);

struct Clock {
    start: Instant,
    interval: Duration,
    /// The tick number at `start` (ticks go on across interval changes).
    first: u64,
}

static CLOCK: Mutex<Option<Clock>> = Mutex::new(None);
static FRAME: AtomicU64 = AtomicU64::new(0);

fn clock() -> std::sync::MutexGuard<'static, Option<Clock>> {
    CLOCK.lock().unwrap_or_else(|e| e.into_inner())
}

/// `LARP_FRAME_RATE`: the interval asked for in place of the title's (zero:
/// no wait at all). Read once; `larp_core::pacing` is the parser the title's
/// setting and the display modes use, so all three take the same number.
fn asked() -> Option<Duration> {
    static ASKED: std::sync::OnceLock<Option<Duration>> = std::sync::OnceLock::new();
    *ASKED.get_or_init(|| larp_core::pacing::asked_rate().and_then(interval_of))
}

/// The interval our clock ticks at for a rate, or `None` when the title's
/// own interval keeps pacing: a rate the title itself can ask for (1..=60)
/// changes nothing, and only "no cap" and rates above 60 skip it.
fn interval_of(rate: larp_core::pacing::Rate) -> Option<Duration> {
    use larp_core::pacing::Rate;
    let interval = match rate {
        Rate::Uncut => rate.interval(),
        Rate::Fps(fps) if fps > 60 => rate.interval(),
        Rate::Fps(_) => {
            tracing::info!(
                asked = ?rate,
                "LARP_FRAME_RATE is a rate the title asks for itself: the title's frame interval stays"
            );
            return None;
        }
    };
    tracing::info!(
        ?interval,
        asked = ?rate,
        "frame interval of ours in place of the title's (LARP_FRAME_RATE)"
    );
    Some(interval)
}

/// The interval a `SetFrameIntervalX` takes: the one asked for through
/// `LARP_FRAME_RATE` when it is above 60 or has no cap, else the title's
/// (`length` 0 is its 60 Hz default).
fn interval_for(length: u32, asked: Option<Duration>) -> Duration {
    asked.unwrap_or(match length {
        0 => SIXTIETH,
        us => Duration::from_micros(u64::from(us)),
    })
}

/// Device method: a frame every `length` microseconds. The period is how
/// many intervals a frame may take to reach the display (pipeline depth),
/// not part of the rate.
pub(crate) extern "system" fn set_interval(
    _: This,
    _output: This,
    length: u32,
    _period: u32,
    _flags: u32,
) -> HRESULT {
    let asked_by_title = match length {
        0 => SIXTIETH,
        us => Duration::from_micros(u64::from(us)),
    };
    let interval = interval_for(length, asked());
    tracing::info!(?interval, title = ?asked_by_title, "frame interval");
    // A new interval starts from now, after the last tick handed out.
    let first = LAST
        .iter()
        .map(|t| t.load(Ordering::Relaxed))
        .max()
        .unwrap_or(0);
    *clock() = Some(Clock {
        start: Instant::now(),
        interval,
        first,
    });
    S_OK
}

/// Device method: events are scheduled at every tick.
pub(crate) extern "system" fn schedule(
    _: This,
    _kind: u32,
    _offset: u32,
    _list: *const u8,
    _flags: u32,
) -> HRESULT {
    S_OK
}

/// Frames begun so far (frame waits that ended).
pub fn current() -> u64 {
    FRAME.load(Ordering::Relaxed)
}

/// Per event kind (origin, vblank, flip and later kinds): the last tick a
/// wait for it ended on.
static LAST: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];

fn last(kind: u32) -> &'static AtomicU64 {
    &LAST[(kind as usize).min(LAST.len() - 1)]
}

/// The next tick after `last` a wait for its kind ended on, and how long
/// until it: an event happens once per tick, so a wait woken a little early
/// must not let the next one end on the same tick.
fn next_tick_in(c: &Clock, last: u64) -> (u64, Duration, Duration) {
    if c.interval.is_zero() {
        // No wait: every wait ends at once, on a tick of its own.
        return (last + 1, Duration::ZERO, Duration::ZERO);
    }
    let elapsed = c.start.elapsed().as_nanos();
    let interval = c.interval;
    let interval_ns = interval.as_nanos().max(1);
    let tick = (c.first + (elapsed / interval_ns + 1) as u64).max(last + 1);
    let at = u128::from(tick - c.first) * interval_ns;
    (
        tick,
        Duration::from_nanos(at.saturating_sub(elapsed) as u64),
        interval,
    )
}

/// The next tick after now and after the last one a wait for `kind` ended
/// on, and how long until it.
fn next_tick(kind: u32) -> (u64, Duration, Duration) {
    let mut clock = clock();
    let c = clock.get_or_insert_with(|| Clock {
        start: Instant::now(),
        interval: asked().unwrap_or(SIXTIETH),
        first: 0,
    });
    next_tick_in(c, last(kind).load(Ordering::Relaxed))
}

/// Device method: blocks until the next tick (or the time-out); an origin
/// wait then hands out the new frame's token. Other events keep the token
/// the title passes. Ticks are absolute (start plus whole intervals), so
/// lateness never accumulates.
pub(crate) extern "system" fn wait(
    _: This,
    kind: u32,
    timeout_ms: u32,
    _list: *const u8,
    flags: u32,
    token: *mut u64,
) -> HRESULT {
    larp_tracy::title_thread_name("title: waits for frame events");
    let _zones = crate::submitzones::enter(crate::submitzones::Place::FrameWait);
    let origin = kind == ORIGIN;
    let (mut tick, mut wait, interval) = next_tick(kind);
    let limit = Duration::from_millis(u64::from(timeout_ms));
    // A poll: its time is up before the clock's next tick can come.
    let _timed = crate::framewaits::call(if limit < interval {
        crate::framewaits::Call::EventPoll
    } else {
        crate::framewaits::Call::EventWait
    });
    // A blocking wait for an event that has happened since the last wait
    // for it ended (a frame took longer than a tick) ends at once, on the
    // tick that passed: sleeping on to the next one cost 17 ms of every
    // 730 ms frame (one run: "2.0 frame waits sleeping 16.8 ms"). Polls (a
    // time-out shorter than a tick) answer as before.
    if limit >= wait && tick > last(kind).load(Ordering::Relaxed) + 1 {
        tick -= 1;
        wait = Duration::ZERO;
    }
    crate::framewaits::slept(wait.min(limit).as_micros() as u64);
    let hr = if wait > limit {
        if !limit.is_zero() {
            std::thread::sleep(limit);
        }
        TIMEOUT
    } else {
        if !wait.is_zero() {
            std::thread::sleep(wait);
        }
        last(kind).fetch_max(tick, Ordering::Relaxed);
        S_OK
    };
    #[cfg(feature = "diagnostics")]
    {
        use crate::copystat::{C, add};
        add(C::PaceWaits, 1);
        add(C::PaceUs, wait.min(limit).as_micros() as u64);
    }
    // A frame begun on a time-out takes no tick: its flip still does.
    if origin && (hr == S_OK || flags & TOKEN_ON_TIMEOUT != 0) {
        // Tokens count frames (consecutive), not ticks.
        let frame = FRAME.fetch_add(1, Ordering::Relaxed) + 1;
        // The title's frame as it begins one: the origin event's new token.
        larp_tracy::frame_mark_named!("title frame (origin event)");
        crate::host::tick();
        crate::stall::start();
        crate::reflex::submit_begin();
        if !token.is_null() {
            // SAFETY: checked non-null; the title passes its token.
            unsafe { token.write(frame) };
        }
    }
    #[cfg(feature = "diagnostics")]
    tracing::trace!(
        kind,
        timeout_ms,
        flags,
        hr,
        tick,
        wait_us = wait.as_micros() as u64,
        frame = current(),
        "frame wait: returned"
    );
    hr
}

/// Device method: no statistics are kept. The GDK reports unavailable records with S_FALSE.
pub(crate) extern "system" fn statistics(
    _: This,
    _token: u64,
    _kinds: u32,
    count: *mut u32,
    _out: *mut u8,
) -> HRESULT {
    if !count.is_null() {
        // SAFETY: checked non-null.
        unsafe { count.write(0) };
    }
    S_FALSE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_frame_statistics_are_unavailable_and_leave_output_untouched() {
        let mut count = 1;
        let mut out = [0xa5; 64];
        let status = statistics(std::ptr::null(), 1, 0x11100, &mut count, out.as_mut_ptr());
        assert_eq!(status, S_FALSE);
        assert_eq!(count, 0);
        assert_eq!(out, [0xa5; 64]);
    }
}

#[cfg(test)]
mod rate_tests {
    use super::*;
    use larp_core::pacing::Rate;

    #[test]
    fn the_switch_sets_the_interval_and_zero_is_no_wait() {
        // Unset: the title's, with its 0 meaning a sixtieth.
        assert_eq!(interval_for(0, None), SIXTIETH);
        assert_eq!(interval_for(16_667, None), Duration::from_micros(16_667));
        // A rate: ours in place of the title's, whatever it asked for.
        assert_eq!(
            interval_for(0, interval_of(Rate::Fps(60))),
            SIXTIETH,
            "60 is the title's own rate: its interval stays"
        );
        assert_eq!(
            interval_for(0, interval_of(Rate::Fps(120))),
            Duration::from_nanos(8_333_333)
        );
        assert_eq!(
            interval_for(33_333, interval_of(Rate::Fps(120))),
            Duration::from_nanos(8_333_333)
        );
        // No cap: no wait, even when the title asks for 33,333 us.
        assert_eq!(interval_for(0, interval_of(Rate::Uncut)), Duration::ZERO);
        assert_eq!(
            interval_for(33_333, interval_of(Rate::Uncut)),
            Duration::ZERO
        );
    }

    #[test]
    fn a_rate_the_title_asks_for_itself_keeps_the_title_interval() {
        // 30 and 40 are the title's own caps: larp's clock follows the
        // interval the title asks for, as on `main`, so a setting made
        // before LARP_FRAME_RATE keeps its meaning.
        for fps in [1, 30, 40, 60] {
            assert_eq!(interval_of(Rate::Fps(fps)), None, "{fps} was overridden");
        }
        // 30 keeps whatever interval the title asks for, in its own units.
        assert_eq!(
            interval_for(0, interval_of(Rate::Fps(30))),
            SIXTIETH,
            "0 means the title's 60 Hz default"
        );
        assert_eq!(
            interval_for(33_333, interval_of(Rate::Fps(30))),
            Duration::from_micros(33_333)
        );
        // 61 and up, and no cap, are ours.
        assert_eq!(
            interval_of(Rate::Fps(61)),
            Some(Duration::from_nanos(16_393_442))
        );
        assert_eq!(
            interval_of(Rate::Fps(240)),
            Some(Duration::from_nanos(4_166_666))
        );
        assert_eq!(interval_of(Rate::Uncut), Some(Duration::ZERO));
    }

    #[test]
    fn a_zero_interval_never_waits() {
        // A clock of the test's own: the slowest thing this test could do
        // is fail, and it never writes the process-wide clock().
        let zero = Clock {
            start: Instant::now(),
            interval: Duration::ZERO,
            first: 0,
        };
        let (tick, wait, interval) = next_tick_in(&zero, 7);
        assert_eq!(wait, Duration::ZERO, "a zero interval slept");
        assert_eq!(interval, Duration::ZERO);
        assert_eq!(tick, 8, "a zero-interval tick follows the last one");
        // The same clock with an interval does wait, and says for how long.
        let timed = Clock {
            start: Instant::now(),
            interval: Duration::from_nanos(8_333_333),
            first: 0,
        };
        let (_, wait, interval) = next_tick_in(&timed, 0);
        assert!(wait <= Duration::from_nanos(8_333_333));
        assert_eq!(interval, Duration::from_nanos(8_333_333));
    }
}
