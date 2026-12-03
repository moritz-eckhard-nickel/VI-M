"""Patch (lokal, 2026-12-02), Teil 2 von 2: Konstanten-Tabellen aufteilen, Laufzeit-Seite (victory-gpu).
Aendert descriptor.rs, draw.rs, pipeline.rs, shader_cache.rs, host.rs. Aufruf: python patch-cbv-split-gpu.py
"""
base = "E:/gta6/r25/crates/victory-gpu/src/"


def patch(path, pairs):
    s = open(base + path, encoding="utf-8", newline="").read()
    for old, new in pairs:
        assert s.count(old) == 1, (path, s.count(old), old[:70])
        s = s.replace(old, new)
    open(base + path, "w", encoding="utf-8", newline="").write(s)


patch(
    "descriptor.rs",
    [
        (
            """/// The view recorded at `handle`, if one is (and its resource is alive).
pub(crate) fn view(handle: u64) -> Option<View> {""",
            """/// Whether the record at `handle` is a constant buffer view's held whole in its words
/// ([`CONSTANT`]: all but those of a size the words cannot say); `None`: no view's record.
/// Read from the words alone, with no table and no lock.
pub(crate) fn record_is_constant(handle: u64) -> Option<bool> {
    record_at(handle).map(|words| words[2] >> KIND_SHIFT == CONSTANT)
}

/// The view recorded at `handle`, if one is (and its resource is alive).
pub(crate) fn view(handle: u64) -> Option<View> {""",
        ),
    ],
)

patch(
    "draw.rs",
    [
        # ---- der Plan: welche Tabellen der Shader an zwei Stellen liest, und wo ihre Konstanten stehen
        (
            """pub(crate) struct TablePlan {
    groups: Vec<TableGroup>,
    // Direct entries can interleave slots. Preserve their declaration order
    // when recording resource reads, writes, and transitions.
    direct: Vec<(usize, usize)>,
}
""",
            """pub(crate) struct TablePlan {
    groups: Vec<TableGroup>,
    // Direct entries can interleave slots. Preserve their declaration order
    // when recording resource reads, writes, and transitions.
    direct: Vec<(usize, usize)>,
    /// The root slots (a bit each) whose table the translated program reads in two places
    /// ([`TablePlan::split_at`]).
    split: u64,
}

/// In what [`State::tables`] returns: the table of this root slot is read in two places, and
/// the offset beside it is where its constant buffers are, not the table's
/// ([`State::split_constants`]).
const SPLIT_MADE: u8 = 0x80;

/// In a key of [`State::fresh_tables`]: the run holds a table's constant buffers only.
const SPLIT_KEY: u32 = 1 << 31;

/// For the frame line, since the last one: tables read in two places whose constant buffers
/// were made, and found made already in their list; tables with constant buffers made whole.
static SPLIT_STATS: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];

/// With the frame line: how the tables that hold constant buffers were made, per frame over
/// `frames` (`VICTORY_TABLE_CBV_SPLIT`). Nothing while none is read in two places.
pub(crate) fn split_line(frames: f64) {
    let [made, found, whole] = [0, 1, 2].map(|i| SPLIT_STATS[i].swap(0, Ordering::Relaxed));
    if made + found == 0 {
        return;
    }
    tracing::info!(
        "tables with constant buffers per frame (VICTORY_TABLE_CBV_SPLIT=1): {:.0} read in two places, their constant buffers made \\
         afresh ({:.0} more found made in their list), the rest read at the title's slots; {:.0} made whole in dynamic slots as before",
        made as f64 / frames,
        found as f64 / frames,
        whole as f64 / frames
    );
}
""",
        ),
        (
            """    indexed: Vec<RootIndexedView>,
    // Descriptor number -> first declaration, matching the bind-time search.
    by_descriptor: Vec<(u32, usize)>,
}

impl TablePlan {""",
            """    indexed: Vec<RootIndexedView>,
    // Descriptor number -> first declaration, matching the bind-time search.
    by_descriptor: Vec<(u32, usize)>,
    /// The descriptor numbers of its constant buffers, in order; empty if one of them does not
    /// begin a descriptor (such a table is never read in two places).
    cbvs: Vec<u32>,
}

impl TablePlan {
    /// The translated program reads the constant buffers of the tables of these root slots (a
    /// bit each) past the table's own slots, by the host's dword
    /// `victory_shader::emit::USER_TABLE_CBV` of the slot, and everything else at them: the
    /// slots it has such a dword for. For any other table, and for a draw at which such a
    /// table cannot be read so ([`State::splits`]), the dword is 0 and the table is made whole.
    pub(crate) fn split_at(&mut self, slots: u64) {
        self.split = slots;
    }
""",
        ),
        (
            """                entries: Vec::new(),
                written: Vec::new(),
                by_descriptor: Vec::new(),
                indexed: indexed.iter().filter(|v| v.table_slot == slot).copied().collect(),
            })
            .collect();""",
            """                entries: Vec::new(),
                written: Vec::new(),
                by_descriptor: Vec::new(),
                indexed: indexed.iter().filter(|v| v.table_slot == slot).copied().collect(),
                cbvs: Vec::new(),
            })
            .collect();""",
        ),
        (
            """        for group in &mut groups {
            group.by_descriptor.sort_unstable();
            group.by_descriptor.dedup_by_key(|item| item.0);
        }
        Self { groups, direct }
    }
}
""",
            """        for group in &mut groups {
            group.by_descriptor.sort_unstable();
            group.by_descriptor.dedup_by_key(|item| item.0);
            let constants = || group.entries.iter().filter(|u| u.kind == ResourceType::Cbv);
            if constants().all(|u| u.table_offset_dwords.is_multiple_of(8)) {
                group.cbvs = constants().map(|u| u.table_offset_dwords / 8).collect();
                group.cbvs.sort_unstable();
                group.cbvs.dedup();
            }
        }
        Self { groups, direct, split: 0 }
    }
}
""",
        ),
        # ---- bind: das Wort fuer den Shader
        (
            """                for u in &t.host.user_data {
                    if let RootType::Other(kind) = u.root {
                        if (USER_VIEW_ADDRESS..=USER_VIEW_ADDRESS + 1).contains(&kind) {""",
            """                for u in &t.host.user_data {
                    if let RootType::Other(kind) = u.root {
                        if kind == victory_shader::emit::USER_TABLE_CBV {
                            // How many slots past the table its constant buffers are: of a table
                            // read in two places, from the title's slots to the run made for
                            // them; 0 for a table made whole (the program's word for it is the
                            // made table's, below) and for one with nothing made.
                            values[u.index as usize] = match made.iter().find(|m| m.0 == u.slot | SPLIT_MADE) {
                                Some(&(_, constants)) => {
                                    let title = self.user_value(compute, u.slot, RootType::Table, 0);
                                    ((i64::from(constants) - i64::from(title)) / 32) as i32 as u32
                                }
                                None => 0,
                            };
                            continue;
                        }
                        if (USER_VIEW_ADDRESS..=USER_VIEW_ADDRESS + 1).contains(&kind) {""",
        ),
        # ---- tables: welche Gruppen an zwei Stellen gelesen werden
        (
            """        let mut fresh = [0u64; 4];
        let selected_slot = |mask: &[u64; 4], slot: u8| mask[usize::from(slot / 64)] & (1u64 << (slot % 64)) != 0;
        for group in &plan.groups {
            let slot = group.slot;
            let needs_snapshot = group.has_cbv
                || match self.roots_ref(compute).get(usize::from(slot)) {
                    Some(&Root::Table(table)) => self.heap_of(table).is_some_and(|heap| {
                        heap.host()
                            .is_some_and(|host| group.needs_snapshot(heap, host.count(), table))
                    }),
                    _ => false,
                };
            if needs_snapshot {
                fresh[usize::from(slot / 64)] |= 1u64 << (slot % 64);
            }
        }
        #[cfg(feature = "diagnostics")]
        crate::copystat::stage("tables.check", &mut mark);
        {
            let mut flusher: Option<crate::descriptor::host::QueueFlusher<'static>> = None;
            for &(g, e) in &plan.direct {
                let group = &plan.groups[g];
                if !selected_slot(&fresh, group.slot) {
                    BINDING_WRITES.set(group.written[e]);
                    self.table_entry(list, &group.entries[e], compute, &mut flusher);
                }
            }
        }
        #[cfg(feature = "diagnostics")]
        crate::copystat::stage("tables.direct", &mut mark);
        let mut made = Few::default();
        for group in &plan.groups {
            let slot = group.slot;
            if !selected_slot(&fresh, slot) {
                continue;
            }""",
            """        let mut fresh = [0u64; 4];
        // The tables read in two places at this draw (root slots, a bit each).
        let mut split = 0u64;
        let selected_slot = |mask: &[u64; 4], slot: u8| mask[usize::from(slot / 64)] & (1u64 << (slot % 64)) != 0;
        for group in &plan.groups {
            let slot = group.slot;
            // Past the host's slots: only a table made whole can be read at all.
            let past = match self.roots_ref(compute).get(usize::from(slot)) {
                Some(&Root::Table(table)) => self.heap_of(table).is_some_and(|heap| {
                    heap.host()
                        .is_some_and(|host| group.needs_snapshot(heap, host.count(), table))
                }),
                _ => false,
            };
            if !past && group.has_cbv && slot < 64 && plan.split & (1u64 << slot) != 0 && self.splits(group, compute) {
                split |= 1u64 << slot;
            } else if group.has_cbv || past {
                fresh[usize::from(slot / 64)] |= 1u64 << (slot % 64);
                if plan.split != 0 {
                    SPLIT_STATS[2].fetch_add(1, Ordering::Relaxed);
                }
            }
        }
        #[cfg(feature = "diagnostics")]
        crate::copystat::stage("tables.check", &mut mark);
        {
            let mut flusher: Option<crate::descriptor::host::QueueFlusher<'static>> = None;
            for &(g, e) in &plan.direct {
                let group = &plan.groups[g];
                // (Of a table read in two places the constant buffers are made below; the
                // rest is read at the title's slots, as a table without constants is.)
                let constant = group.slot < 64 && split & (1u64 << group.slot) != 0 && group.entries[e].kind == ResourceType::Cbv;
                if !selected_slot(&fresh, group.slot) && !constant {
                    BINDING_WRITES.set(group.written[e]);
                    self.table_entry(list, &group.entries[e], compute, &mut flusher);
                }
            }
        }
        #[cfg(feature = "diagnostics")]
        crate::copystat::stage("tables.direct", &mut mark);
        let mut made = Few::default();
        for group in &plan.groups {
            let slot = group.slot;
            if slot < 64 && split & (1u64 << slot) != 0 {
                // No room for its constant buffers: the draw is dropped, as one whose table
                // found no slots is.
                match self.split_constants(list, group, compute) {
                    Some(first) => made.push((slot | SPLIT_MADE, first * 32)),
                    None => made.push((slot, u32::MAX)),
                }
                continue;
            }
            if !selected_slot(&fresh, slot) {
                continue;
            }""",
        ),
        # ---- die beiden neuen Methoden, direkt vor tables()
        (
            """    /// The descriptors a shader reads through tables. Tables holding a
    /// constant buffer are made afresh for the draw in dynamic slots, with""",
            """    /// Whether the table of `group`, which the translated program reads in two places
    /// ([`TablePlan::split_at`]), can be read so at this draw: its constant buffers at a run
    /// of dynamic slots made for them ([`Self::split_constants`]) and everything else at the
    /// title's slots, brought up to date entry by entry as a table without constants is.
    ///
    /// Only if the table is as the program's list of what it reads says: every entry the list
    /// names a constant buffer holds a constant buffer view, and no other entry it names does
    /// (the console's descriptors are untyped: a program may read a constant buffer's bytes
    /// through a buffer load, which the table made whole serves by the raw twin of the
    /// constant's slot, and the title's slot cannot). And not a table the program picks
    /// entries from by an index it computes. Anything else is made whole, as before.
    fn splits(&self, group: &TableGroup, compute: bool) -> bool {
        let Some(&Root::Table(table)) = self.roots_ref(compute).get(usize::from(group.slot)) else {
            return false;
        };
        let (Some(&last), true) = (group.cbvs.last(), group.indexed.is_empty()) else {
            return false;
        };
        let Some(heap) = self.heap_of(table) else {
            return false;
        };
        if heap.samplers()
            || (table - heap.start) % 32 != 0
            || heap.host().is_none()
            || last >= crate::descriptor::host::DYNAMIC
            || heap.index(table + u64::from(last) * 32).is_none()
        {
            return false;
        }
        group.entries.iter().all(|u| {
            let constant = crate::descriptor::record_is_constant(table + u64::from(u.table_offset_dwords) * 4) == Some(true);
            constant == (u.kind == ResourceType::Cbv)
        })
    }

    /// The constant buffers of a table read in two places ([`Self::splits`]): a run of dynamic
    /// slots as long as the table is up to its last constant buffer, with each constant buffer
    /// at its own place in it (its bytes copied to upload memory when the list is submitted,
    /// as in a table made whole) and a null view everywhere else. The run's first slot; `None`
    /// when there are no free slots.
    ///
    /// Within a list the same constant buffers at the same table are made once, whatever the
    /// table's other entries hold meanwhile: those are not in the run.
    fn split_constants(&mut self, list: &HostList, group: &TableGroup, compute: bool) -> Option<u32> {
        let &Root::Table(table) = self.roots_ref(compute).get(usize::from(group.slot))? else {
            return None;
        };
        let heap = self.heap_of(table)?;
        let host = heap.host()?;
        let n = group.cbvs.last()? + 1;
        let key = {
            let mut h = RecordHash::default();
            for &k in &group.cbvs {
                let at = table + u64::from(k) * 32;
                // SAFETY: a descriptor slot in title memory.
                h.add(unsafe { (at as *const [u32; 3]).read_unaligned() });
            }
            (table, n | SPLIT_KEY, h.0)
        };
        if let Some(known) = self.fresh_tables.get(&key) {
            SPLIT_STATS[1].fetch_add(1, Ordering::Relaxed);
            return Some(known.first);
        }
        let heap_key = std::ptr::from_ref(heap) as usize;
        let first = host.dynamic(n).or_else(|| unparked_room(heap_key, host, n)).or_else(|| {
            crate::host::settle_for_fence();
            host.dynamic(n)
        })?;
        self.fresh_tables.insert(key, FreshTable { first, epoch: 0, ready: Vec::new() });
        // The title's own slots of these constant buffers are a table's, as in a table made
        // whole: not the heap pass's to make.
        let title_first = heap.index(table).filter(|title| title + n <= host.count());
        let mut constants = group.cbvs.iter().copied().peekable();
        for k in 0..n {
            let index = first + k;
            if constants.next_if_eq(&k).is_none() {
                // Nothing reads it; not left showing what the slot's last user put there.
                host.make_null(index);
                continue;
            }
            if let Some(title) = title_first {
                host.slot_tabled(title + k);
            }
            match crate::descriptor::view(table + u64::from(k) * 32) {
                Some(View::Constant(address, size)) => {
                    if let Some((buffer, gpu)) = list.place_constant(address as usize, size as usize) {
                        host.constant_at(index, &buffer, gpu, size);
                        continue;
                    }
                    match list.constants_held(address as *const u8, u64::from(size), (heap_key, index)) {
                        Some((buffer, gpu)) => host.constant_at(index, &buffer, gpu, size),
                        None => host.make_null(index),
                    }
                }
                _ => host.make_null(index),
            }
        }
        self.dynamic.push((heap_key, host.id(), first, n));
        SPLIT_STATS[0].fetch_add(1, Ordering::Relaxed);
        Some(first)
    }

    /// The descriptors a shader reads through tables. Tables holding a
    /// constant buffer are made afresh for the draw in dynamic slots, with""",
        ),
    ],
)

patch(
    "pipeline.rs",
    [
        (
            """    let tables = crate::draw::TablePlan::new(&used, &host.root_indexed_views, &used_written, write_unknown);
""",
            """    let mut tables = crate::draw::TablePlan::new(&used, &host.root_indexed_views, &used_written, write_unknown);
    // The tables whose constant buffers the translation reads at a place of their own
    // (`VICTORY_TABLE_CBV_SPLIT`): those it has the host's dword for.
    tables.split_at(
        host.user_data
            .iter()
            .filter(|u| u.root == victory_shader::native::RootType::Other(victory_shader::emit::USER_TABLE_CBV) && u.slot < 64)
            .fold(0, |slots, u| slots | 1u64 << u.slot),
    );
""",
        ),
    ],
)

patch(
    "host.rs",
    [
        (
            """        crate::shadow::lookup_line(frames);
""",
            """        crate::shadow::lookup_line(frames);
        crate::draw::split_line(frames);
""",
        ),
    ],
)
print("ok")
