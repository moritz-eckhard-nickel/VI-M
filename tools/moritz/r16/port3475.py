import sys

def load(p):
    return open(p, encoding='utf-8').read()

def save(p, s):
    open(p, 'w', encoding='utf-8', newline='').write(s)

def rep(s, a, b, cnt=1):
    n = s.count(a)
    assert n == cnt, (n, a[:90])
    return s.replace(a, b)

p = 'crates/victory-gpu/src/resource.rs'
s = load(p)
s = rep(s, '''    host_returned: std::sync::atomic::AtomicU64,
''', '''    host_returned: std::sync::atomic::AtomicU64,
    /// When a list or a slot was last seen holding its host copy, or a title
    /// slot was last written with or away from a view of it
    /// (`crate::host::moment`; 0: never): [`held_grace_ms`].
    held: std::sync::atomic::AtomicU64,
''')
s = rep(s, '''            host_returned: std::sync::atomic::AtomicU64::new(0),
''', '''            host_returned: std::sync::atomic::AtomicU64::new(0),
            held: std::sync::atomic::AtomicU64::new(0),
''')
s = rep(s, '''fn host_protected(returned: u64''', '''/// `VICTORY_SWEEP_HELD_GRACE_S` (10; 0: off; up to 120), ms: a copy seen
/// held by a list or a slot, or named by a title slot's write (one written
/// with a view of it, or away from one), within that time (and
/// `IDLE_FRAMES` frames) is in use, whatever its use stamp says. Draws pick
/// textures by index through slots made long before: nothing stamps those
/// uses, only the slot's reference keeps the copy. When the title moved a
/// view to another slot, the old slot let go of it at once, the new one was
/// made later (a placed view waits for a draw or the texture pass), and a
/// sweep in between found the copy idle since the first slot was made,
/// held by nothing, and let it go: the texture showed the grey stand-in
/// until it was made and uploaded again (flicker). The core of #3475
/// (nyxctura), fitted to this sweep.
#[cfg(windows)]
fn held_grace_ms() -> u64 {
    static S: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    *S.get_or_init(|| {
        std::env::var("VICTORY_SWEEP_HELD_GRACE_S")
            .ok()
            .and_then(|v| v.trim().parse::<u64>().ok())
            .map_or(10, |s| s.min(120))
            * 1000
    })
}

/// Tenths of a second from `then` to `now` (both `crate::host::moment`).
#[cfg(any(windows, test))]
fn tenths_between(then: u64, now: u64) -> u64 {
    (now & 0xffff_ffff).saturating_sub(then & 0xffff_ffff)
}

/// Whether `held` (a `crate::host::moment`, 0: never) lies within
/// `grace_ms` and `frames` of `now`: a copy held that lately stays.
#[cfg(any(windows, test))]
fn held_lately(held: u64, now: u64, grace_ms: u64, frames: u64) -> bool {
    grace_ms != 0
        && held != 0
        && ((now >> 32).saturating_sub(held >> 32) < frames || tenths_between(held, now) * 100 < grace_ms)
}

/// Whether the host copy `host` of `r` is in use: held now by a list or a
/// slot (then noted), or held or named within [`held_grace_ms`].
#[cfg(windows)]
fn held_now_or_lately(r: &Resource, host: &std::sync::Arc<HOSTTYPE>) -> bool {
    use std::sync::atomic::Ordering::Relaxed;
    let grace = held_grace_ms();
    let now = std::sync::Arc::strong_count(host) != 1 || crate::host::references(&host.texture) != 1;
    if now && grace != 0 {
        r.host.held.store(crate::host::moment().max(1), Relaxed);
    }
    now || held_lately(r.host.held.load(Relaxed), crate::host::moment(), grace, IDLE_FRAMES)
}

/// Title texture `this` is held, or named by a slot's write, now
/// ([`held_grace_ms`]).
#[cfg(windows)]
fn note_held(this: This) {
    resource(this).host.held.store(crate::host::moment().max(1), std::sync::atomic::Ordering::Relaxed);
}

/// A title slot was written with a view of the memory at `address` laid out
/// as `desc`, or away from one: the texture made for such views, if there
/// is one, is in use now ([`held_grace_ms`]). Never made here.
#[cfg(windows)]
pub(crate) fn placed_named(address: u64, desc: &[u32; 14]) {
    if let Some(texture) = placed_known(address, desc) {
        note_held(texture);
    }
}

/// A title slot was just written with a view of title resource `this` (a
/// live one): in use now ([`held_grace_ms`]).
#[cfg(windows)]
pub(crate) fn texture_named(this: This) {
    if !this.is_null() {
        note_held(this);
    }
}

/// Whether slot writes note the textures they name ([`held_grace_ms`]).
#[cfg(windows)]
pub(crate) fn held_noting() -> bool {
    held_grace_ms() != 0
}

fn host_protected(returned: u64''')
s = s.replace('HOSTTYPE', sys.argv[1])
s = rep(s, '''            let idle = made.as_ref().is_some_and(|(host, _)| {
                crate::host::long_ago(r.host.used.load(Relaxed), idle_ms, IDLE_FRAMES)
                    && std::sync::Arc::strong_count(host) == 1
                    && crate::host::references(&host.texture) == 1
            });''', '''            let idle = made.as_ref().is_some_and(|(host, _)| {
                crate::host::long_ago(r.host.used.load(Relaxed), idle_ms, IDLE_FRAMES) && !held_now_or_lately(r, host)
            });''')
s = rep(s, '''                let free = made.as_ref().is_some_and(|(host, _)| {
                    crate::host::long_ago(r.host.used.load(Relaxed), STREAMED_OUT_IDLE_MS, IDLE_FRAMES)
                        && std::sync::Arc::strong_count(host) == 1
                        && crate::host::references(&host.texture) == 1
                });''', '''                let free = made.as_ref().is_some_and(|(host, _)| {
                    crate::host::long_ago(r.host.used.load(Relaxed), STREAMED_OUT_IDLE_MS, IDLE_FRAMES)
                        && !held_now_or_lately(r, host)
                });''')
s = rep(s, '''    #[test]
    fn slot_evict_backoff_slows_empty_passes() {''', '''    #[test]
    fn a_copy_held_lately_stays() {
        // moment: frame << 32 | tenths of a second.
        let at = |frame: u64, tenths: u64| frame << 32 | tenths;
        let now = at(1000, 10_000);
        assert!(!held_lately(0, now, 10_000, 4));
        assert!(!held_lately(at(999, 9_990), now, 0, 4));
        // Within the frames, or within the 10 s.
        assert!(held_lately(at(998, 9_990), now, 10_000, 4));
        assert!(held_lately(at(800, 9_901), now, 10_000, 4));
        // Past both.
        assert!(!held_lately(at(800, 9_900), now, 10_000, 4));
    }

    #[test]
    fn slot_evict_backoff_slows_empty_passes() {''')
save(p, s)

p = 'crates/victory-gpu/src/descriptor/host.rs'
s = load(p)
s = rep(s, '''        if shown != key {
            // Views of other textures in the memory this one describes''', '''        if shown != key {
            // The texture the slot showed and the one it is written with are
            // in use now: a title moving a view to another slot let go of it
            // here, and the slot it went to is made later; a sweep in
            // between found its copy idle since this slot was made (uses by
            // index stamp nothing) and let it go (`VICTORY_SWEEP_HELD_GRACE_S`,
            // #3475).
            if !self.sampler && crate::resource::held_noting() {
                if shown != 0
                    && let Some(old) = view_at(shown as u32, (shown >> 32) as u32)
                {
                    note_named(&old, false);
                }
                note_named(&view, true);
            }
            // Views of other textures in the memory this one describes''')
s = rep(s, '''fn same_placed_texture(a: &View, b: &View) -> bool {''', '''/// A title slot was written with `view` (`live`: the record just read, its
/// resource alive), or away from it: the texture it shows is noted as in
/// use (`crate::resource::placed_named`, `texture_named`). A placed view's
/// texture is looked up only, never made; a resource object is named only
/// from a live record.
fn note_named(view: &View, live: bool) {
    match view {
        View::Placed(false, resource, desc) if resource[0] != 1 => {
            let address = u64::from(desc[10]) | u64::from(desc[11]) << 32;
            crate::resource::placed_named(address, resource);
        }
        View::Shader(resource, _) | View::Unordered(resource, _, _) if live => {
            crate::resource::texture_named(*resource as crate::object::This);
        }
        _ => {}
    }
}

fn same_placed_texture(a: &View, b: &View) -> bool {''')
save(p, s)
print('ok')
