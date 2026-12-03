"""Patch (lokal, 2026-12-02): Thread-Gedaechtnis fuer die Fenster-Suche in shadow.rs (grown), wie FOUND fuer Puffer.
Aufruf: python patch-fenster-memo.py   (aus beliebigem Ordner; aendert E:/gta6/r25/crates/victory-gpu/src/shadow.rs)
"""
p = r"E:\gta6\r25\crates\victory-gpu\src\shadow.rs"
s = open(p, encoding="utf-8", newline="").read()


def rep(old, new, count=1):
    global s
    assert s.count(old) == count, (s.count(old), old[:70])
    s = s.replace(old, new)


# 1. Zaehler + Gedaechtnis, direkt vor der Tabelle der Fenster.
rep(
    "static LOOSE: std::sync::RwLock<BTreeMap<(u64, u64), Arc<Shadow>>> = std::sync::RwLock::new(BTreeMap::new());\n",
    '''static LOOSE: std::sync::RwLock<BTreeMap<(u64, u64), Arc<Shadow>>> = std::sync::RwLock::new(BTreeMap::new());

/// How often [`LOOSE`] was taken to put a window in or take one out. Counted under its write
/// lock, before the look that decides what goes: what threads remember of it
/// ([`WINDOWS_FOUND`]) is of before.
static LOOSE_CHANGED: AtomicU64 = AtomicU64::new(1);

/// [`LOOSE`] is about to change (called with its write lock held).
fn loose_changing() {
    LOOSE_CHANGED.fetch_add(1, Ordering::SeqCst);
}

thread_local! {
    /// The windows [`grown`] last gave this thread, by a hash of the ask (address, where it
    /// reads to), with the count of changes then: the same windows are asked for draw after
    /// draw from every translating thread, each time through the table's lock and its tree
    /// (as [`FOUND`] for title buffers).
    static WINDOWS_FOUND: std::cell::RefCell<Vec<Found>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Whether [`WINDOWS_FOUND`] is kept (`VICTORY_QUICK_WINDOW=0`: not).
fn quick_window() -> bool {
    crate::toggled!("VICTORY_QUICK_WINDOW")
}

/// What this thread remembers of an ask of [`grown`], if no window came or went since.
fn window_found(address: u64, reach: u64) -> Option<Arc<Shadow>> {
    let changed = LOOSE_CHANGED.load(Ordering::SeqCst);
    let shadow = WINDOWS_FOUND.with(|f| {
        let f = f.borrow();
        let (a, r, at, shadow) = f.get(found_at(address, reach))?;
        ((*a, *r, *at) == (address, reach, changed)).then(|| shadow.upgrade()).flatten()
    })?;
    // Whoever takes the table to let a window go that nobody holds counts first: it finds
    // this one held now, or this thread finds the count changed and does not hand it out
    // (as [`found`]).
    std::sync::atomic::fence(Ordering::SeqCst);
    (LOOSE_CHANGED.load(Ordering::SeqCst) == changed).then_some(shadow)
}

/// Remembers a window given for an ask while `changed` was the count.
fn remember_window(address: u64, reach: u64, changed: u64, shadow: &Arc<Shadow>) {
    WINDOWS_FOUND.with(|f| {
        let mut f = f.borrow_mut();
        if f.is_empty() {
            f.resize_with(FOUND_MOST, || (0, 0, 0, std::sync::Weak::new()));
        }
        f[found_at(address, reach)] = (address, reach, changed, Arc::downgrade(shadow));
    });
}
''',
)

# 2. grown: Gedaechtnis vor dem Lock, merken unter dem Lese-Lock, zaehlen vor der Aenderung.
rep(
    '''    if let Some(shadow) = holding_in(&LOOSE.read().unwrap_or_else(|e| e.into_inner()), cell, address, reach) {
        note(&shadow);
        return Some(shadow);
    }
    let mut map = LOOSE.write().unwrap_or_else(|e| e.into_inner());
    if let Some(shadow) = holding_in(&map, cell, address, reach) {
        note(&shadow);
        return Some(shadow);
    }
''',
    '''    let quick = quick_window();
    if quick && let Some(shadow) = window_found(address, reach) {
        note(&shadow);
        return Some(shadow);
    }
    {
        let map = LOOSE.read().unwrap_or_else(|e| e.into_inner());
        if let Some(shadow) = holding_in(&map, cell, address, reach) {
            if quick {
                // (No window comes or goes while this lock is held.)
                remember_window(address, reach, LOOSE_CHANGED.load(Ordering::SeqCst), &shadow);
            }
            note(&shadow);
            return Some(shadow);
        }
    }
    let mut map = LOOSE.write().unwrap_or_else(|e| e.into_inner());
    if let Some(shadow) = holding_in(&map, cell, address, reach) {
        note(&shadow);
        return Some(shadow);
    }
    loose_changing();
''',
)

# 3. Die anderen Stellen, die Fenster einsetzen oder herausnehmen: zaehlen direkt nach dem Lock.
rep(
    '''        let mut map = LOOSE.write().unwrap_or_else(|e| e.into_inner());
        for (key, old, shadow) in made {''',
    '''        let mut map = LOOSE.write().unwrap_or_else(|e| e.into_inner());
        loose_changing();
        for (key, old, shadow) in made {''',
)
rep(
    '''        let mut map = LOOSE.write().unwrap_or_else(|e| e.into_inner());
        if map.is_empty() {
            return;
        }
        let idle_ms = crate::host::ram_idle_ms(crate::host::available_physical_ram());''',
    '''        let mut map = LOOSE.write().unwrap_or_else(|e| e.into_inner());
        if map.is_empty() {
            return;
        }
        // (Before the look: a thread that remembers a window either holds it by now, and it
        // stays, or finds this count and asks under the lock.)
        loose_changing();
        let idle_ms = crate::host::ram_idle_ms(crate::host::available_physical_ram());''',
)
rep(
    '''        let mut map = LOOSE.write().unwrap_or_else(|e| e.into_inner());
        for shadow in &gone {
            let key = (shadow.start, shadow.len);''',
    '''        let mut map = LOOSE.write().unwrap_or_else(|e| e.into_inner());
        loose_changing();
        for shadow in &gone {
            let key = (shadow.start, shadow.len);''',
)
rep(
    '''    LOOSE.write().unwrap_or_else(|e| e.into_inner()).remove(&(start, len));''',
    '''    let mut map = LOOSE.write().unwrap_or_else(|e| e.into_inner());
    loose_changing();
    map.remove(&(start, len));''',
)
rep(
    '''    let mut map = LOOSE.write().unwrap_or_else(|e| e.into_inner());
    let (start, len) = if unsized_ask && tails() {''',
    '''    let mut map = LOOSE.write().unwrap_or_else(|e| e.into_inner());
    loose_changing();
    let (start, len) = if unsized_ask && tails() {''',
)
open(p, "w", encoding="utf-8", newline="").write(s)
print("ok")
