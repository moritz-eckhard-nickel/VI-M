"""Patch (lokal, 2026-12-02), Teil 1 von 2: Konstanten-Tabellen aufteilen, Seite des Shader-Uebersetzers.
Aendert victory-shader/src/emit/{shader.rs,mod.rs,lower.rs}. Aufruf: python patch-cbv-split-shader.py
"""
base = "E:/gta6/r25/crates/victory-shader/src/emit/"


def patch(path, pairs):
    s = open(base + path, encoding="utf-8", newline="").read()
    for old, new in pairs:
        assert s.count(old) == 1, (path, s.count(old), old[:70])
        s = s.replace(old, new)
    open(base + path, "w", encoding="utf-8", newline="").write(s)


patch(
    "shader.rs",
    [
        (
            """pub const USER_TITLE_VIEWS: u32 = 0x109;
""",
            """pub const USER_TITLE_VIEWS: u32 = 0x109;
/// `RootType::Other` code of a user-data dword the host sets at every bind of a program
/// translated with [`table_cbv_split`] that reads a constant buffer through the descriptor
/// table of root parameter `slot`: how many heap slots the table's constant buffer views lie
/// past the table's own slots (a wrapping difference; 0: they are where the table is, as
/// without the switch). The program adds it to the heap index of every constant buffer it
/// reads through that table, and to nothing else: its textures and buffer views it reads at
/// the table's own slots, which the host keeps up to date without making them afresh.
pub const USER_TABLE_CBV: u32 = 0x10a;
""",
        ),
        (
            """/// See [`RAW_VIEWS`]: where shaders translated now read the buffers they pick (0: in place).
pub fn raw_views() -> u32 {""",
            """thread_local! {
    /// [`table_cbv_split`] for the translations of one test.
    #[cfg(test)]
    pub(crate) static TABLE_CBV_SPLIT_HERE: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

/// `VICTORY_TABLE_CBV_SPLIT=1` (off by default): a program reads the constant buffers of a
/// descriptor table at a place of their own ([`USER_TABLE_CBV`]) and everything else of the
/// table at the title's slots.
///
/// Why: the host wants a constant buffer view 256-byte aligned and the console 16, so a
/// constant buffer's bytes are copied for the draw and its view made anew, and with it the
/// whole table was made anew in dynamic slots, every entry up to the last the program names:
/// some 18,700 tables a frame in the open world, each slot found, copied and brought up to
/// date again (60 % of the time of the threads that translate the title's lists, 2026-12-02).
/// The other entries do not change with the constants; read at the title's slots they go the
/// way of a table without constants, which leaves an entry alone that nothing changed.
///
/// Not with [`constants_raw`] (its constant buffers are read through raw twins of their
/// slots). Part of the translation: the shader cache keys on the switch.
pub fn table_cbv_split() -> bool {
    #[cfg(test)]
    if let Some(on) = TABLE_CBV_SPLIT_HERE.get() {
        return on;
    }
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("VICTORY_TABLE_CBV_SPLIT").is_ok_and(|v| v.trim() == "1")) && !constants_raw()
}

/// See [`RAW_VIEWS`]: where shaders translated now read the buffers they pick (0: in place).
pub fn raw_views() -> u32 {""",
        ),
    ],
)

patch(
    "mod.rs",
    [
        (
            """    USER_TITLE_VIEWS, constants_raw, program_key, raw_views, set_raw_views, set_view_heap_limit, view_heap_limit,
};""",
            """    USER_TITLE_VIEWS, constants_raw, program_key, raw_views, set_raw_views, set_view_heap_limit, view_heap_limit,
    USER_TABLE_CBV, table_cbv_split,
};""",
        ),
    ],
)

patch(
    "lower.rs",
    [
        (
            """    handles: HashMap<(usize, Site, u8, bool, (u32, u32)), V>,
    /// The title's heap index and dedup key of each texture handle made from""",
            """    handles: HashMap<(usize, Site, u8, bool, (u32, u32)), V>,
    /// The handle being made is a constant buffer's ([`Lower::handle`], with
    /// [`super::shader::table_cbv_split`]): a heap index found through a descriptor table is
    /// moved to where the host puts the table's constant buffers ([`Lower::table_constant_index`]).
    table_constant: bool,
    /// The title's heap index and dedup key of each texture handle made from""",
        ),
        (
            """            handles: HashMap::new(),
            heap_indices: HashMap::new(),""",
            """            handles: HashMap::new(),
            table_constant: false,
            heap_indices: HashMap::new(),""",
        ),
        (
            """    /// A handle for the descriptor `src` read at `site`.
    fn handle(
        &mut self,
        site: Site,
        src: &Source,
        sampler: bool,
        props: (u32, u32),
    ) -> Result<V, Why> {
        match src {""",
            """    /// A handle for the descriptor `src` read at `site`.
    fn handle(
        &mut self,
        site: Site,
        src: &Source,
        sampler: bool,
        props: (u32, u32),
    ) -> Result<V, Why> {
        // A constant buffer (DXIL resource kind 13) read through a table: its heap index is
        // the table's place for constant buffers, whatever way the index is found below (a
        // load, a choice by a condition or by control flow, a lane's own).
        const CONSTANT: u32 = 13;
        let constant = !sampler && props.0 & 0xFF == CONSTANT && super::shader::table_cbv_split();
        let before = std::mem::replace(&mut self.table_constant, constant);
        let handle = self.handle_at(site, src, sampler, props);
        self.table_constant = before;
        handle
    }

    /// With [`super::shader::table_cbv_split`]: the heap index of a constant buffer view read
    /// through the descriptor table of root parameter `param`, `index` being its slot in the
    /// table as the title laid it out: the host's dword [`super::shader::USER_TABLE_CBV`] of
    /// that table's root slot past it.
    fn table_constant_index(&mut self, param: usize, index: V) -> V {
        let Some(slot) = self.x.native.layout.get(param).map(|p| p.slot) else {
            return index;
        };
        let past = self.host_word(RootType::Other(super::shader::USER_TABLE_CBV), slot, 0);
        self.s.m.bin(self.cur, Bin::Add, index, past)
    }

    /// [`Lower::handle`], with what kind of handle it is noted.
    fn handle_at(
        &mut self,
        site: Site,
        src: &Source,
        sampler: bool,
        props: (u32, u32),
    ) -> Result<V, Why> {
        match src {""",
        ),
        (
            """        let shift = self.s.m.i32(if sampler { 4 } else { 5 });
        let index = self.s.m.bin(c, Bin::LShr, at, shift);
        if root == Some(RootType::ResourceHeap) && !sampler {
            return Ok(self.title_view(index));
        }
        Ok(index)
    }""",
            """        let shift = self.s.m.i32(if sampler { 4 } else { 5 });
        let index = self.s.m.bin(c, Bin::LShr, at, shift);
        if root == Some(RootType::ResourceHeap) && !sampler {
            return Ok(self.title_view(index));
        }
        if root == Some(RootType::Table) && !sampler && self.table_constant {
            return Ok(self.table_constant_index(a.param, index));
        }
        Ok(index)
    }""",
        ),
        (
            """        let shift = self.s.m.i32(if sampler { 4 } else { 5 });
        let index = self.s.m.bin(c, Bin::LShr, addr, shift);
        if root == Some(RootType::ResourceHeap) && !sampler {
            return Ok(self.title_view(index));
        }
        Ok(index)
    }""",
            """        let shift = self.s.m.i32(if sampler { 4 } else { 5 });
        let index = self.s.m.bin(c, Bin::LShr, addr, shift);
        if root == Some(RootType::ResourceHeap) && !sampler {
            return Ok(self.title_view(index));
        }
        if root == Some(RootType::Table) && !sampler && self.table_constant {
            return Ok(self.table_constant_index(a.param, index));
        }
        Ok(index)
    }""",
        ),
    ],
)
print("ok")
