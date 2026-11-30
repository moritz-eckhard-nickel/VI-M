//! Programs no compiler would write go through the translator without a
//! panic: every stage either translates them or refuses them with an error.
//!
//! The title hands us its shader bytes at pipeline creation, and a panic on
//! that thread ends the game where an error lets the runtime fall back (the
//! pipeline is refused, a stand-in is drawn). So beside the tests of what
//! the translator makes of real shapes, this one feeds it shapes nobody
//! wrote: instructions of every encoding the decoder knows, in random
//! order, with branches to random instruction boundaries and EXEC narrowed
//! and widened at random, through `spill::build`, `structure`,
//! `resource::track`, `io::raise` and `emit`. The instructions are drawn
//! from a dictionary of single instructions the decoder and `ir::build`
//! accept alone, so most programs get past the first stage: of 5,000, 92 %
//! built, 12 % reached `emit` and 3 % came out as DXIL.
//!
//! Synthetic and seeded: the same programs every run, nothing from a title
//! (rule #1). A failure prints the seed; `VICTORY_MALFORMED_SEED=<seed>`
//! runs that program alone. 300 programs run here (under a second in a
//! debug build); a longer sweep is `VICTORY_MALFORMED_PROGRAMS=200000 cargo
//! test --release -p victory-shader --test malformed_programs` (about a
//! minute). When this was written that sweep found no panic, nor did one
//! of the same kind in a debug build with overflow checks.
//!
//! What it does not reach: every program is a compute program with an empty
//! root layout, so the vertex and pixel paths of `io::raise` and the lowering,
//! and `resource::track` with a real layout, are left out. And what it cannot
//! report: an endless loop in a stage hangs the test instead of failing it, and
//! a stack overflow ends the process instead of naming a seed.
//!
//! The ISA census (`emit::census_tests`) puts each opcode alone in a
//! straight program; this puts them together, with the branches and EXEC
//! changes that only `structure` and the lowering of control flow see.

use std::panic;

use victory_shader::native::{ComputeIo, StageIo};
use victory_shader::{Container, HwStage, NativeProgram, dxbc, emit, gfx10, io, ir, resource, spill, structure};

/// xorshift64: small, and the same everywhere.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n.max(1)
    }
}

const S_ENDPGM: u32 = 0xBF81_0000;

/// A first word in one of the GFX10 encodings, so the decoder gets past it.
fn first_word(r: &mut Rng) -> u32 {
    let w = r.next() as u32;
    match r.below(10) {
        0 => 0xBE80_0000 | (w & 0x007F_FFFF), // SOP1
        1 => 0x8000_0000 | (w & 0x3FFF_FFFF), // SOP2, SOPK
        2 => 0xBF80_0000 | (w & 0x007F_FFFF), // SOPP, SOPC
        3 => w & 0x7FFF_FFFF,                 // VOP2, VOPC
        4 => 0x7E00_0000 | (w & 0x01FF_FFFF), // VOP1
        5 => 0xD400_0000 | (w & 0x03FF_FFFF), // VOP3, VOP3P
        6 => 0xF400_0000 | (w & 0x03FF_FFFF), // SMEM
        7 => 0xE000_0000 | (w & 0x0FFF_FFFF), // MUBUF, MTBUF, MIMG
        8 => 0xD800_0000 | (w & 0x03FF_FFFF), // DS
        _ => w,
    }
}

/// Single instructions of one to three words that build alone.
fn dictionary(samples: usize) -> Vec<Vec<u32>> {
    let mut r = Rng(0xD1C7_0001);
    let mut seen = std::collections::BTreeSet::new();
    let mut out = Vec::new();
    for _ in 0..samples {
        let n = 1 + r.below(3) as usize;
        let words: Vec<u32> = (0..n)
            .map(|k| if k == 0 { first_word(&mut r) } else { r.next() as u32 })
            .collect();
        // One instruction per encoding and opcode bits, so no shape crowds
        // out the others.
        if !seen.insert((n, words[0] >> 9)) {
            continue;
        }
        let mut code: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        code.extend(S_ENDPGM.to_le_bytes());
        if gfx10::decode(&code).is_ok_and(|i| i.len() == 2) && ir::build(&code, false, 64).is_ok() {
            out.push(words);
        }
    }
    out
}

/// A program of dictionary instructions, EXEC narrowed and restored, and
/// branches (all of GFX10's kinds) to instruction boundaries anywhere in it.
fn program(r: &mut Rng, dict: &[Vec<u32>]) -> Vec<u8> {
    const BRANCH: u32 = u32::MAX;
    let n = 2 + r.below(120) as usize;
    let mut items: Vec<Vec<u32>> = (0..n)
        .map(|_| match r.below(12) {
            0 => vec![0x7DA4_0080 | ((r.below(8) as u32) << 9)], // v_cmpx_eq_u32 0, v[k]
            1 => vec![0xBEFE_03C1],                              // s_mov_b32 exec_lo, -1
            2 => vec![0xBE80_3C6A | ((r.below(8) as u32 * 2) << 16)], // s_and_saveexec_b32 s[k], vcc_lo
            3 => vec![BRANCH],
            _ => dict[r.below(dict.len() as u64) as usize].clone(),
        })
        .collect();
    items.push(vec![S_ENDPGM]);
    let mut at = vec![0usize; items.len() + 1];
    for (k, item) in items.iter().enumerate() {
        at[k + 1] = at[k] + item.len();
    }
    // s_branch, s_cbranch_scc0, _scc1, _vccz, _vccnz, _execz, _execnz.
    const OPS: [u32; 7] = [2, 4, 5, 6, 7, 8, 9];
    for k in 0..items.len() {
        if items[k] == [BRANCH] {
            let target = r.below(items.len() as u64) as usize;
            let words = at[target] as i64 - (at[k] as i64 + 1);
            let op = OPS[r.below(OPS.len() as u64) as usize];
            items[k] = vec![0xBF80_0000 | op << 16 | u32::from(words as i16 as u16)];
        }
    }
    items.concat().iter().flat_map(|w| w.to_le_bytes()).collect()
}

/// Every stage of the translation, as far as the program gets.
fn translate(code: Vec<u8>, wave64: bool) {
    let native = NativeProgram {
        stage: HwStage::Cs,
        wave64,
        vgprs: 64,
        layout: vec![],
        used: vec![],
        io: StageIo::Cs(ComputeIo {
            rsrc2: 0,
            threads: [if wave64 { 64 } else { 32 }, 1, 1],
        }),
        code,
    };
    let Ok(p) = spill::build(&native) else {
        return;
    };
    let st = structure::structure(&p);
    let res = resource::track(&p, &native.layout, native.stage, st.as_ref().ok());
    let io = io::raise(&p, &native);
    if let (Ok(st), Ok(res), Ok(io)) = (st, res, io) {
        let bytes = dxbc::build(&[]);
        let c = Container::parse(&bytes).expect("an empty container parses");
        let _ = emit::emit(&c, &native, &p, &st, &io, &res);
    }
}

#[test]
fn malformed_programs_are_refused_not_panicked_on() {
    let dict = dictionary(20_000);
    assert!(dict.len() > 1_000, "only {} instructions in the dictionary", dict.len());
    let seeds: Vec<u64> = match std::env::var("VICTORY_MALFORMED_SEED") {
        Ok(seed) => vec![u64::from_str_radix(seed.trim_start_matches("0x"), 16).expect("a hex seed")],
        Err(_) => {
            let n = std::env::var("VICTORY_MALFORMED_PROGRAMS").ok().and_then(|v| v.parse().ok()).unwrap_or(300u64);
            (0..n).map(|i| (0x9E37_79B9_7F4A_7C15 ^ i.wrapping_mul(0x2545_F491_4F6C_DD1D)) | 1).collect()
        }
    };
    let mut panicked = Vec::new();
    for &seed in &seeds {
        let mut r = Rng(seed);
        let code = program(&mut r, &dict);
        let wave64 = r.below(2) == 0;
        if panic::catch_unwind(|| translate(code, wave64)).is_err() {
            panicked.push(format!("{seed:#x}"));
        }
    }
    assert!(
        panicked.is_empty(),
        "{} of {} programs panicked; VICTORY_MALFORMED_SEED=<seed> runs one alone: {}",
        panicked.len(),
        seeds.len(),
        panicked.join(" ")
    );
}
