//! End-to-end tests of synthetic GFX10 VALU shaders lowered to DXIL, validated
//! by `dxil.dll` when present, and executed on the host GPU and WARP.
//!
//! Covers RDNA2 hardware semantics that differ from naive DXIL lowering:
//! `v_med3_f32`/`v_med3_f16` with NaN operands, `v_fract_f32`/`v_fract_f16`
//! near `1.0`, turn-range reduction for `v_sin_*`/`v_cos_*`, and the LDS
//! float atomics `ds_min_f32`/`ds_max_f32`.

use super::host::{Dispatch, Host, Root, View};
use super::{HostShader, lower, validator};
use crate::native::{
    ComputeIo, HwStage, NativeProgram, ResourceType, RootParam, RootType, StageIo, UsedResource,
};
use crate::{io, ir, resource, structure};

const S_ENDPGM: u32 = 0xBF81_0000;

/// SOP1 `s_mov_b32 sdst, src0`.
const fn s_mov_b32(sdst: u8, src0: u8) -> u32 {
    0xBE80_0000 | (sdst as u32) << 16 | 0x03 << 8 | src0 as u32
}

/// SOP2 `op sdst, src0, src1`.
const fn sop2(op: u8, sdst: u8, src0: u8, src1: u8) -> u32 {
    0x8000_0000
        | (op as u32 & 0x7F) << 23
        | (sdst as u32 & 0x7F) << 16
        | (src1 as u32) << 8
        | src0 as u32
}

/// SMEM `s_load_dwordx4 s[dst:dst+3], s[base:base+1], 0` (soffset = null).
const fn s_load_dwordx4(dst: u8, base: u8) -> [u32; 2] {
    [
        0x3D << 26 | 0x02 << 18 | (dst as u32) << 6 | (base as u32 >> 1),
        125 << 25,
    ]
}

/// VOP1 `op vdst, src0` (`src0`: 0..105 = SGPR, 256..511 = VGPR).
const fn vop1(op: u16, vdst: u8, src0: u16) -> u32 {
    0x7E00_0000 | (vdst as u32) << 17 | (op as u32) << 9 | (src0 as u32 & 0x1FF)
}

/// VOP1 SDWA `op_sdwa vdst, vsrc0 dst_sel dst_unused src0_sel`.
const fn vop1_sdwa(
    op: u16,
    vdst: u8,
    vsrc0: u8,
    dst_sel: u8,
    dst_unused: u8,
    src0_sel: u8,
) -> [u32; 2] {
    [
        vop1(op, vdst, 0xF9),
        vsrc0 as u32
            | (dst_sel as u32 & 7) << 8
            | (dst_unused as u32 & 3) << 11
            | (src0_sel as u32 & 7) << 16,
    ]
}

/// VOP2 SDWA `op_sdwa vdst, vsrc0, vsrc1 dst_sel dst_unused src0_sel src1_sel`.
const fn vop2_sdwa(
    op: u8,
    vdst: u8,
    vsrc0: u8,
    vsrc1: u8,
    dst: (u8, u8),
    src_sel: [u8; 2],
) -> [u32; 2] {
    [
        (op as u32) << 25 | (vdst as u32) << 17 | (vsrc1 as u32) << 9 | 0xF9,
        vsrc0 as u32
            | (dst.0 as u32 & 7) << 8
            | (dst.1 as u32 & 3) << 11
            | (src_sel[0] as u32 & 7) << 16
            | (src_sel[1] as u32 & 7) << 24,
    ]
}

/// VOP3 `op vdst, src0, src1, src2` (no modifiers).
const fn vop3(op: u16, vdst: u8, src0: u16, src1: u16, src2: u16) -> [u32; 2] {
    vop3_mod(op, vdst, src0, src1, src2, 0, 0, 0, false)
}

/// VOP3 `op vdst, src0, src1, src2` with explicit `abs`, `neg`, `omod`, `clamp`.
#[allow(clippy::too_many_arguments)]
const fn vop3_mod(
    op: u16,
    vdst: u8,
    src0: u16,
    src1: u16,
    src2: u16,
    abs: u8,
    neg: u8,
    omod: u8,
    clamp: bool,
) -> [u32; 2] {
    [
        0x35 << 26
            | (op as u32 & 0x3FF) << 16
            | (clamp as u32) << 15
            | (abs as u32 & 7) << 8
            | vdst as u32,
        (neg as u32 & 7) << 29
            | (omod as u32 & 3) << 27
            | (src0 as u32 & 0x1FF)
            | (src1 as u32 & 0x1FF) << 9
            | (src2 as u32 & 0x1FF) << 18,
    ]
}

/// MUBUF `buffer_store_dword vdata, off, s[srsrc:srsrc+3], 0 offset:byte_off`.
const fn buffer_store_dword(vdata: u8, srsrc: u8, byte_off: u16) -> [u32; 2] {
    [
        0x38 << 26 | 0x1C << 18 | (byte_off as u32 & 0xFFF),
        0x80 << 24 | ((srsrc as u32 >> 2) & 0x1F) << 16 | (vdata as u32) << 8,
    ]
}

const fn sgpr(n: u8) -> u16 {
    n as u16
}

const fn vgpr(n: u8) -> u16 {
    256 + n as u16
}

/// Builds and lowers a 1-thread synthetic RDNA2 compute shader that receives
/// 4 dwords of root constants in `s0..s3`, runs `body` (leaving its result in
/// `v0`), and stores `v0` to dword 0 of the raw UAV at heap index 0.
fn build_valu_cs(body: &[u32]) -> HostShader {
    build_cs(body, 1, 0)
}

/// [`build_valu_cs`] with `threads` threads in x (thread index in `v0`
/// on entry, before `body`) and `lds_bytes` of LDS (a multiple of 512).
fn build_cs(body: &[u32], threads: u32, lds_bytes: u32) -> HostShader {
    let mut words = Vec::new();
    // s[4:5] = descriptor table address (heap index 0 -> byte offset 0).
    words.push(s_mov_b32(5, 0x80)); // inline constant 0
    words.extend_from_slice(&s_load_dwordx4(8, 4));
    // Copy root constants s0..s3 into v1..v4 so VALU instructions operate on
    // VGPRs just as they do in real shaders.
    for i in 0..4u8 {
        words.push(vop1(0x001, i + 1, sgpr(i))); // v_mov_b32
    }
    words.extend_from_slice(body);
    words.extend_from_slice(&buffer_store_dword(0, 8, 0));
    words.push(S_ENDPGM);

    let code: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let native = NativeProgram {
        stage: HwStage::Cs,
        wave64: false,
        vgprs: 8,
        layout: vec![
            RootParam {
                root: RootType::Constants,
                table_offset_dwords: 0,
                sgprs: 4,
                base_register: 0,
                user_data: 0,
                slot: 0,
            },
            RootParam {
                root: RootType::Table,
                table_offset_dwords: 0,
                sgprs: 1,
                base_register: 0,
                user_data: 4,
                slot: 1,
            },
        ],
        used: vec![UsedResource {
            kind: ResourceType::Uav,
            root: RootType::Table,
            table_offset_dwords: 0,
            lower_bound: 0,
            stride: 0,
            dwords: 4,
            user_data: 4,
            slot: 1,
        }],
        io: StageIo::Cs(ComputeIo {
            rsrc2: (5 << 1) | ((lds_bytes / 512) << 15), // 5 user SGPRs: s0..s4
            threads: [threads, 1, 1],
        }),
        code,
    };

    let p = ir::build(&native.code, native.wave64, native.vgprs).expect("ir::build");
    let st = structure::structure(&p).expect("structure");
    let res =
        resource::track(&p, &native.layout, native.stage, Some(&st)).expect("resource::track");
    let io = io::raise(&p, &native).expect("io::raise");
    let lowered = lower::lower(&lower::Parts {
        native: &native,
        p: &p,
        st: &st,
        io: &io,
        res: &res,
        inputs: Vec::new(),
        outputs: Vec::new(),
        prims: Vec::new(),
        mesh_stride: 0,
    })
    .expect("lower");

    let shader = HostShader {
        ray_queries: Default::default(),
        stage: HwStage::Cs,
        dxil: lowered.dxil,
        user_data: lowered.user_data,
        samplers: lowered.samplers,
        static_samplers: Vec::new(),
        root_cbvs: lowered.root_cbvs,
        root_srvs: lowered.root_srvs,
        root_uavs: lowered.root_uavs,
        root_indexed_views: res.root_indexed_views,
    };

    if let Ok(mut v) = validator::Validator::load(validator::Validator::default_path().as_deref()) {
        let mut copy = shader.dxil.clone();
        let ours = copy[4..20].to_vec();
        v.validate(&mut copy).expect("DXIL validation failed");
        assert_eq!(copy[4..20], ours[..], "container hash mismatch");
    }

    shader
}

/// One GPU test at a time. With these tests on the hardware adapter and WARP
/// from several test threads at once, now and then none of their dispatches
/// ever completes and the test binary hangs; and two GPU tests at once on
/// WARP can end the test process with an access violation. Other GPU test
/// modules take this lock too.
pub(super) static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Runs `shader` on every available SM 6.6 host (hardware GPU and WARP) for
/// each 4-dword input set and invokes `check(backend, case_index, inputs, result_dword)`.
fn run_cases(
    shader: &HostShader,
    cases: &[[u32; 4]],
    check: impl FnMut(&str, usize, [u32; 4], u32),
) {
    run_cases_on(shader, cases, &[("hardware", false), ("warp", true)], check);
}

fn run_cases_on(
    shader: &HostShader,
    cases: &[[u32; 4]],
    devices: &[(&str, bool)],
    mut check: impl FnMut(&str, usize, [u32; 4], u32),
) {
    run_buffer_cases_on(shader, cases, devices, 1, |label, i, inputs, out| {
        check(label, i, inputs, out[0]);
    });
}

fn run_buffer_cases_on(
    shader: &HostShader,
    cases: &[[u32; 4]],
    devices: &[(&str, bool)],
    dwords: u32,
    mut check: impl FnMut(&str, usize, [u32; 4], &[u32]),
) {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let mut ran = 0;
    for &(label, warp) in devices {
        let host = match Host::new(warp) {
            Ok(host) => host,
            Err(e) => {
                eprintln!("no SM 6.6 {label} device ({e}); skipped");
                continue;
            }
        };
        let (root, pso) = host
            .compute_pipeline(shader)
            .unwrap_or_else(|e| panic!("{label}: compute_pipeline failed: {e}"));
        for (i, &inputs) in cases.iter().enumerate() {
            let mut ud = vec![0u32; shader.user_data_dwords().max(1) as usize];
            for u in &shader.user_data {
                ud[u.index as usize] = match (u.root, u.slot) {
                    (RootType::Constants, 0) => inputs[u.dword as usize],
                    (RootType::Table, 1) => 0,
                    other => panic!("unexpected user data {other:?}"),
                };
            }
            let out = host
                .dispatch(
                    &root,
                    &pso,
                    &Dispatch {
                        roots: vec![(0, Root::Constants(ud))],
                        views: &[View::RawUav(dwords)],
                        samplers: &[],
                        groups: [1, 1, 1],
                    },
                )
                .unwrap_or_else(|e| panic!("{label}: dispatch failed: {e}"));
            check(label, i, inputs, &out[0]);
        }
        ran += 1;
    }
    if ran == 0 && devices.iter().all(|&(_, warp)| !warp) {
        // A case for the hardware adapter alone, on a machine without one.
        eprintln!("no SM 6.6 hardware device; a hardware-only case not run");
        return;
    }
    assert!(ran > 0, "no SM 6.6 device available ({devices:?})");
}

#[test]
fn signed_scalar_arithmetic_preserves_scc() {
    // Assembled with LLVM MC for gfx1030. First exercise the unchanged
    // unsigned carry path, which also runs when signed lowering fails.
    let devices = [("hardware", false)];
    let unsigned = build_valu_cs(&[
        0x8006_0100, // s_add_u32 s6, s0, s1
        0x8507_8081, // s_cselect_b32 s7, 1, 0
        0x7E0A_0206, // v_mov_b32 v5, s6
        0xE070_0004, 0x8002_0500, // buffer_store_dword v5, off, s[8:11], 0 offset:4
        0x7E00_0207, // v_mov_b32 v0, s7
    ]);
    run_buffer_cases_on(&unsigned, &[[u32::MAX, 1, 0, 0]], &devices, 2, |backend, _, _, got| {
        eprintln!("{backend}: unsigned carry control readback={got:08x?}");
        assert_eq!(got, [1, 0], "{backend}: unsigned carry and sum");
    });

    // Capture SCC after each arithmetic operation. Word 0 contains the
    // four packed flags. Words 1 through 4 contain the arithmetic results.
    let shader = build_valu_cs(&[
        0x8106_0100, // s_add_i32 s6, s0, s1
        0x8507_8081, // s_cselect_b32 s7, 1, 0
        0x7E0A_0206, // v_mov_b32 v5, s6
        0xE070_0004, 0x8002_0500, // buffer_store_dword v5, off, s[8:11], 0 offset:4
        0x8186_0100, // s_sub_i32 s6, s0, s1
        0x850C_8082, // s_cselect_b32 s12, 2, 0
        0x7E0A_0206, // v_mov_b32 v5, s6
        0xE070_0008, 0x8002_0500, // buffer_store_dword v5, off, s[8:11], 0 offset:8
        0x8807_0C07, // s_or_b32 s7, s7, s12
        0xBE86_0300, // s_mov_b32 s6, s0
        0xB786_0001, // s_addk_i32 s6, 1
        0x850C_8084, // s_cselect_b32 s12, 4, 0
        0x7E0A_0206, // v_mov_b32 v5, s6
        0xE070_000C, 0x8002_0500, // buffer_store_dword v5, off, s[8:11], 0 offset:12
        0x8807_0C07, // s_or_b32 s7, s7, s12
        0xBE86_0300, // s_mov_b32 s6, s0
        0xB786_FFFF, // s_addk_i32 s6, -1
        0x850C_8088, // s_cselect_b32 s12, 8, 0
        0x7E0A_0206, // v_mov_b32 v5, s6
        0xE070_0010, 0x8002_0500, // buffer_store_dword v5, off, s[8:11], 0 offset:16
        0x8807_0C07, // s_or_b32 s7, s7, s12
        0x7E00_0207, // v_mov_b32 v0, s7
    ]);
    let cases = [
        (i32::MAX, 1),
        (i32::MAX, -1),
        (i32::MIN, 1),
        (i32::MIN, -1),
        (i32::MAX, i32::MAX),
        (i32::MIN, i32::MIN),
        (0, i32::MIN),
        (-1, 1),
        (0, 1),
        (1, -1),
        (0, 0),
    ];
    let inputs = cases.map(|(a, b)| [a as u32, b as u32, 0, 0]);
    run_buffer_cases_on(&shader, &inputs, &devices, 5, |backend, i, _, got| {
        let (a, b) = cases[i];
        let (sum, add) = a.overflowing_add(b);
        let (difference, sub) = a.overflowing_sub(b);
        let (incremented, inc) = a.overflowing_add(1);
        let (decremented, dec) = a.overflowing_add(-1);
        let scc = u32::from(add) | u32::from(sub) << 1 | u32::from(inc) << 2 | u32::from(dec) << 3;
        let expected = [scc, sum as u32, difference as u32, incremented as u32, decremented as u32];
        eprintln!("{backend}: a={a} b={b} SCC readback={got:08x?} expected={expected:08x?}");
        assert_eq!(got, expected, "{backend}: a={a} b={b}");
    });
}

#[test]
fn scalar_quad_masks_pack_nibbles_and_set_scc() {
    let pack_words = |opcode: u32| {
        [
            0xBE90_0000 | opcode << 8,   // s_quadmask s16, s0 (pairs for b64)
            sop2(0x0a, 18, 129, 128),  // s_cselect_b32 s18, 1, 0
            sop2(0x1e, 18, 18, 144),   // s_lshl_b32 s18, s18, 16
            sop2(0x10, 16, 16, 18),    // s_or_b32 s16, s16, s18
            vop1(1, 0, sgpr(16)),      // v_mov_b32 v0, s16
        ]
    };
    let cases = [
        ([0, 0, 0, 0], [0, 0]),
        ([0x8000_0420, 0x0100_0001, 0, 0], [0x1_0086, 0x1_4186]),
        ([0, 0x8000_0000, 0, 0], [0, 0x1_8000]),
        ([u32::MAX, u32::MAX, 0, 0], [0x1_00ff, 0x1_ffff]),
    ];
    let inputs = cases.map(|(input, _)| input);
    for (wide, opcode) in [0x2c, 0x2d].into_iter().enumerate() {
        let shader = build_valu_cs(&pack_words(opcode));
        run_cases(&shader, &inputs, |backend, i, _, got| {
            assert_eq!(got, cases[i].1[wide], "{backend}, opcode {opcode:#x}");
        });
    }
    let high = build_valu_cs(&[
        0xBE90_2D00, // s_quadmask_b64 s[16:17], s[0:1]
        vop1(1, 0, sgpr(17)),
    ]);
    run_cases(&high, &inputs, |backend, _, _, got| {
        assert_eq!(got, 0, "{backend}: high dword");
    });
}

/// `s_min` and `s_max` set SCC to the comparison of their operands: also when the result is
/// zero, and not when the operands are equal.
#[test]
fn scalar_min_max_pass_the_comparison_to_conditional_select() {
    // The flags of s_min_i32, s_min_u32, s_max_i32, s_max_u32.
    let cases = [
        ([0, 5, 0, 0], [1, 1, 0, 0]),
        ([5, 0, 0, 0], [0, 0, 1, 1]),
        ([7, 7, 0, 0], [0, 0, 0, 0]),
        ([u32::MAX, 1, 0, 0], [1, 0, 0, 1]),
        ([1, 0x8000_0000, 0, 0], [0, 1, 1, 0]),
        ([0x8000_0000, 0, 0, 0], [1, 0, 0, 1]),
    ];
    let inputs = cases.map(|(input, _)| input);
    for (column, opcode) in (0x06..=0x09).enumerate() {
        let shader = build_valu_cs(&[
            sop2(opcode, 2, 0, 1),   // s_min/max s2, s0, s1
            sop2(0x0A, 3, 129, 128), // s_cselect_b32 s3, 1, 0
            vop1(1, 0, sgpr(3)),     // v_mov_b32 v0, s3
        ]);
        run_cases(&shader, &inputs, |backend, i, _, got| {
            assert_eq!(got, cases[i].1[column], "{backend}, opcode {opcode:#x}, case {i}");
        });
    }
}

#[test]
fn scalar_pack_joins_two_halves() {
    let cases = [
        [0x1234_5678, 0x9abc_def0, 0, 0],
        [u32::MAX, 0, 0, 0],
        [0, u32::MAX, 0, 0],
        [0xdead_beef, 0xcafe_f00d, 0, 0],
    ];
    // (opcode, expected): s_pack_ll, s_pack_lh and s_pack_hh_b32_b16 s16, s0, s1.
    type Pack = fn(u32, u32) -> u32;
    let packs: [(u8, Pack); 3] = [
        (0x32, |a, b| a & 0xFFFF | b << 16),
        (0x33, |a, b| a & 0xFFFF | b & 0xFFFF_0000),
        (0x34, |a, b| a >> 16 | b & 0xFFFF_0000),
    ];
    for (opcode, expect) in packs {
        let shader = build_valu_cs(&[
            sop2(opcode, 16, 0, 1),
            vop1(1, 0, sgpr(16)), // v_mov_b32 v0, s16
        ]);
        run_cases(&shader, &cases, |backend, _, inputs, got| {
            assert_eq!(got, expect(inputs[0], inputs[1]), "{backend}, opcode {opcode:#x}, {inputs:x?}");
        });
    }
}

#[test]
fn scalar_wide_bit_operations_fill_both_dwords() {
    let cases = [
        [0, 0, 0, 0],
        [0x8000_0001, 3, 0, 0],
        [0xdead_beef, 0x0000_0045, 0, 0],
        [u32::MAX, 63, 0, 0],
        [12, 35, 0, 0],
    ];
    let replicate = |x: u32| (0..32).filter(|i| x >> i & 1 == 1).fold(0u64, |r, i| r | 3 << (2 * i));
    let mask = |a: u32, b: u32| (1u64 << (a & 63)).wrapping_sub(1) << (b & 63);
    for half in 0..2u8 {
        let take = move |v: u64| (v >> (32 * half)) as u32;
        // s_bitreplicate_b64_b32 s[16:17], s0
        let shader = build_valu_cs(&[0xBE90_3B00, vop1(1, 0, sgpr(16 + half))]);
        run_cases(&shader, &cases, |backend, _, inputs, got| {
            assert_eq!(got, take(replicate(inputs[0])), "{backend}, bitreplicate dword {half}, {inputs:x?}");
        });
        // s_bfm_b64 s[16:17], s0, s1
        let shader = build_valu_cs(&[sop2(0x25, 16, 0, 1), vop1(1, 0, sgpr(16 + half))]);
        run_cases(&shader, &cases, |backend, _, inputs, got| {
            assert_eq!(got, take(mask(inputs[0], inputs[1])), "{backend}, bfm dword {half}, {inputs:x?}");
        });
    }
}

fn is_f16_nan(bits: u16) -> bool {
    (bits & 0x7FFF) > 0x7C00
}

#[test]
fn a_branch_to_fallthrough_keeps_both_values_at_a_join() {
    let shader = build_valu_cs(&[
        0xBF06_0100,            // s_cmp_eq_u32 s0, s1
        0xBF85_0002,            // s_cbranch_scc1 -> the s2 = 1 path
        s_mov_b32(2, 128),      // s2 = 0
        0xBF82_0002,            // s_branch -> the join
        s_mov_b32(2, 129),      // s2 = 1
        0xBF85_0000,            // s_cbranch_scc1 -> the following instruction
        vop1(0x001, 0, sgpr(2)), // join: v0 = s2
    ]);
    run_cases(
        &shader,
        &[[7, 7, 0, 0], [7, 5, 0, 0]],
        |backend, _, inputs, actual| {
            assert_eq!(actual, u32::from(inputs[0] == inputs[1]), "{backend}");
        },
    );
}

fn f16_to_f32(bits: u16) -> f32 {
    let sign = u32::from(bits >> 15) << 31;
    let exp = (bits >> 10) & 0x1F;
    let mant = bits & 0x3FF;
    let f32_bits = match exp {
        0 => {
            if mant == 0 {
                sign
            } else {
                let mut m = u32::from(mant);
                let mut e = 127 - 14;
                while (m & 0x400) == 0 {
                    m <<= 1;
                    e -= 1;
                }
                sign | (e << 23) | ((m & 0x3FF) << 13)
            }
        }
        0x1F => sign | (0xFF << 23) | (u32::from(mant) << 13),
        _ => sign | ((u32::from(exp) + 112) << 23) | (u32::from(mant) << 13),
    };
    f32::from_bits(f32_bits)
}

/// MTBUF `op vdata, off, s[srsrc:srsrc+3], 0 format:format` (at byte 0).
const fn mtbuf(op: u8, vdata: u8, srsrc: u8, format: u8) -> [u32; 2] {
    [
        0x3A << 26 | (format as u32 & 0x7F) << 19 | (op as u32 & 7) << 16,
        0x80 << 24
            | (op as u32 >> 3 & 1) << 21
            | (srsrc as u32 >> 2 & 0x1F) << 16
            | (vdata as u32) << 8,
    ]
}

/// Stores `v1` to the buffer, then reads it back into `v0` with the tbuffer
/// load `op` in buffer format `format`.
fn tbuffer_load_of_v1(op: u8, format: u8) -> HostShader {
    let mut body = buffer_store_dword(1, 8, 0).to_vec();
    body.extend(mtbuf(op, 0, 8, format));
    build_valu_cs(&body)
}

#[test]
fn tbuffer_d16_loads_pack_two_channels_per_dword() {
    // tbuffer_load_format_d16_x and tbuffer_load_format_d16_xy.
    let (x, xy) = (8, 9);
    // (opcode, format, dword stored, dword loaded)
    let cases: &[(u8, u8, u32, u32)] = &[
        // 16_16_FLOAT: the f16 pair (1.0, 2.0) as it was stored.
        (xy, 29, 0x4000_3C00, 0x4000_3C00),
        // 16_16_UINT: the 16-bit integers as they were stored.
        (xy, 27, 0xBEEF_1234, 0xBEEF_1234),
        // 16_16_UNORM: 0.0 and 1.0, as f16.
        (xy, 23, 0xFFFF_0000, 0x3C00_0000),
        // 16_FLOAT, one channel: the high half is 0.
        (x, 13, 0x4000_3C00, 0x0000_3C00),
    ];
    for &(op, format, stored, want) in cases {
        let shader = tbuffer_load_of_v1(op, format);
        run_cases(&shader, &[[stored, 0, 0, 0]], |backend, _, _, got| {
            assert_eq!(
                got, want,
                "{backend}: d16 opcode {op} format {format} of {stored:#010x} = {got:#010x}, want {want:#010x}",
            );
        });
    }
}

#[test]
fn normalized_buffer_formats_load_their_ends_exactly() {
    // tbuffer_load_format_x.
    let x = 0;
    // (format, dword stored, value loaded)
    let cases: &[(u8, u32, f32)] = &[
        (1, 0xFF, 1.0),   // 8_UNORM
        (7, 0xFFFF, 1.0), // 16_UNORM
        (2, 0x7F, 1.0),   // 8_SNORM: the top, the one above the lowest, the lowest
        (2, 0x81, -1.0),
        (2, 0x80, -1.0),
        (8, 0x7FFF, 1.0), // 16_SNORM
        (8, 0x8001, -1.0),
        (8, 0x8000, -1.0),
    ];
    for &(format, stored, want) in cases {
        let shader = tbuffer_load_of_v1(x, format);
        run_cases(&shader, &[[stored, 0, 0, 0]], |backend, _, _, got| {
            assert_eq!(
                got,
                want.to_bits(),
                "{backend}: format {format} of {stored:#x} = {got:#010x}, want {want}",
            );
        });
    }
}

/// Codes of the normalized formats sampled below: every 8-bit code; for
/// 16 bits a stride, the RX 6700 XT's division misses (257, 261, ...) and
/// the ends.
fn normalized_codes(bits: u32) -> Vec<u32> {
    if bits <= 10 {
        return (0..1 << bits).collect();
    }
    let edges = [1, 2, 3, 255, 256, 257, 261, 265, 269, 511, 512, 1000, 0x7FFF, 0x8000, 0x8001, 0xFFFE];
    (0..=0xFFFF).step_by(257).chain(edges).collect()
}

/// Every normalized code loads as the float nearest its exact quotient,
/// as the console's buffer unit converts it, not as the host divides (the
/// RX 6700 XT gave 125 of the 8-bit codes one ulp high and 16-bit codes
/// such as 257 one ulp low): unsigned and signed, 8, 10 (the x channel of
/// 2_10_10_10) and 16 bits, the signed formats' two lowest codes -1.0.
#[test]
fn normalized_buffer_formats_load_correctly_rounded_quotients() {
    let x = 0;
    // (format, bits, signed): 8_UNORM, 16_UNORM, 8_SNORM, 16_SNORM,
    // 2_10_10_10_UNORM and _SNORM.
    for (format, bits, signed) in [(1u8, 8u32, false), (7, 16, false), (2, 8, true), (8, 16, true), (50, 10, false), (51, 10, true)] {
        let shader = tbuffer_load_of_v1(x, format);
        let cases: Vec<[u32; 4]> = normalized_codes(bits).iter().map(|&a| [a, 0, 0, 0]).collect();
        run_cases(&shader, &cases, |backend, _, [a, ..], got| {
            let want = if signed {
                let top = (1i32 << (bits - 1)) - 1;
                let s = ((a << (32 - bits)) as i32) >> (32 - bits);
                (s.max(-top) as f32 / top as f32).to_bits()
            } else {
                (a as f32 / ((1u32 << bits) - 1) as f32).to_bits()
            };
            let sign = if signed { "signed" } else { "unsigned" };
            assert_eq!(got, want, "{backend}: {bits}-bit {sign} normalized {a:#x} loads as {got:#010x}, want {want:#010x}");
        });
    }
}

/// A title truncates `x * (2^n - 1)` back to the code it stored (the
/// material index a mesh program reads from a vertex colour's alpha, as
/// `v_mul_legacy_f32` by 255.0 then `v_cvt_u32_f32`): every code comes back
/// as itself, on hardware and WARP, which a quotient one ulp low breaks.
#[test]
fn normalized_codes_truncate_back_to_themselves() {
    let x = 0;
    for (format, bits) in [(1u8, 8u32), (7, 16)] {
        let scale = (((1u32 << bits) - 1) as f32).to_bits();
        let mut body = buffer_store_dword(1, 8, 0).to_vec();
        body.extend(mtbuf(x, 0, 8, format));
        // v_mul_legacy_f32 v0, literal, v0; v_cvt_u32_f32 v0, v0.
        body.extend([0x07 << 25 | 0xFF, scale]);
        body.push(vop1(0x07, 0, vgpr(0)));
        let shader = build_valu_cs(&body);
        let cases: Vec<[u32; 4]> = normalized_codes(bits).iter().map(|&a| [a, 0, 0, 0]).collect();
        run_cases(&shader, &cases, |backend, _, [a, ..], got| {
            assert_eq!(got, a, "{backend}: {bits}-bit code {a} comes back as {got}");
        });
    }
}

#[test]
fn packed_add_selects_halves_of_inline_constants() {
    // Add the inline constant 1/(2*pi) to v1 (zero) to read back its two halves.
    // The same GFX10 source field (248) has a different bit pattern for a
    // packed floating-point and a packed integer instruction.
    let cases = [
        // v_pk_add_f16 v0, 0x3118, v1
        ([0xcc0f4000, 0x1a0202f8], 0x0000_3118),
        // v_pk_add_f16 v0, 0x3118, v1 op_sel_hi:[0,1] (use low twice)
        ([0xcc0f4000, 0x120202f8], 0x3118_3118),
        // v_pk_add_u16 v0, 0x3e22f983, v1
        ([0xcc0a4000, 0x1a0202f8], 0x3e22_f983),
    ];
    for (words, expected) in cases {
        let shader = build_valu_cs(&words);
        run_cases(&shader, &[[0; 4]], |backend, _, _, got| {
            assert_eq!(got, expected, "{backend}: {words:08x?}");
        });
    }
}

/// The float `v_cvt_f32_f64` gives for `x`: Rust's rounding (to nearest
/// even), with results below the smallest normal float flushed to signed
/// zero as the console's default float mode does.
fn cvt_f32_f64_reference(x: f64) -> u32 {
    let r = x as f32;
    if r.is_subnormal() || (r == 0.0 && x != 0.0) {
        r.to_bits() & 0x8000_0000
    } else {
        r.to_bits()
    }
}

#[test]
#[ignore = "expects results below the smallest normal float flushed to zero; the IEEE lowering (v_cvt_f32_f64_matches_ieee754) is kept until the console's mode is checked"]
fn v_cvt_f32_f64_rounds_to_nearest_even() {
    // v_cvt_f32_f64 v0, v[1:2] (VOP1 opcode 0x0f)
    let shader = build_valu_cs(&[vop1(0x00f, 0, vgpr(1))]);
    let tie_even = 1.0f64 + f64::from(f32::EPSILON) / 2.0; // ties to 1.0
    let tie_odd = 1.0f64 + 1.5 * f64::from(f32::EPSILON); // ties up to 1 + 2 ulp
    let values = [
        0.0,
        -0.0,
        1.0,
        -2.5,
        std::f64::consts::PI,
        1.0e-3,
        123_456_789.123,
        tie_even,
        tie_odd,
        1.0 + f64::from(f32::EPSILON) * 0.75,
        f64::from(f32::MAX),
        f64::from(f32::MAX) * 1.000_000_1, // rounds to infinity
        1.0e300,
        -1.0e300,
        1.0e-40, // a float denormal: flushed
        -1.0e-300,
        f64::from(f32::MIN_POSITIVE),
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
    ];
    let inputs: Vec<[u32; 4]> = values
        .iter()
        .map(|x| {
            let b = x.to_bits();
            [b as u32, (b >> 32) as u32, 0, 0]
        })
        .collect();
    run_cases(&shader, &inputs, |backend, i, _, got| {
        let x = values[i];
        if x.is_nan() {
            assert!(f32::from_bits(got).is_nan(), "{backend}: cvt({x}) = {got:#010x}, want NaN");
            return;
        }
        let want = cvt_f32_f64_reference(x);
        assert_eq!(got, want, "{backend}: cvt({x:e}) = {got:#010x}, want {want:#010x}");
    });
}

/// The lane `v_permlane16_b32` (`cross` false) or `v_permlanex16_b32` reads
/// for `lane`, with selector dwords `s1` (lanes 0-7 of a row) and `s2`.
fn permlane_source(lane: u32, s1: u32, s2: u32, cross: bool) -> u32 {
    let sel = u64::from(s1) | u64::from(s2) << 32;
    let pick = (sel >> (4 * (lane & 15)) & 15) as u32;
    let row = if cross {
        (lane & !31) | ((lane & 16) ^ 16)
    } else {
        lane & !15
    };
    row | pick
}

#[test]
fn v_permlane16_and_x16_read_the_lanes_their_selectors_pick() {
    // 32 lanes, each with its lane number in v0; v1 = permute(v0, s0, s1);
    // lane `read` of v1 into s12, then into v0 for the store.
    let selectors: [(u32, u32); 3] = [
        (0x7654_3210, 0xfedc_ba98), // identity within the row
        (0x89ab_cdef, 0x0123_4567), // reversed
        (0x1111_1111, 0xf0f0_f0f0), // repeats
    ];
    for (op, cross) in [(0x377u16, false), (0x378, true)] {
        for read in [0u8, 5, 15, 16, 22, 31] {
            let mut body = Vec::new();
            body.extend_from_slice(&vop3(op, 1, vgpr(0), sgpr(0), sgpr(1)));
            // v_readlane_b32 s12, v1, read (inline constant 128 + read)
            body.extend_from_slice(&vop3(0x360, 12, vgpr(1), 128 + u16::from(read), 0));
            body.push(vop1(0x001, 0, sgpr(12))); // v_mov_b32 v0, s12
            let shader = build_cs(&body, 32, 0);
            let inputs: Vec<[u32; 4]> = selectors.iter().map(|&(a, b)| [a, b, 0, 0]).collect();
            // Cross-lane code declares WaveSize(32), which WARP's pipeline
            // creation refuses: hardware only.
            run_cases_on(&shader, &inputs, &[("hardware", false)], |backend, i, inp, got| {
                let want = permlane_source(u32::from(read), inp[0], inp[1], cross);
                assert_eq!(
                    got, want,
                    "{backend}: op {op:#x} selectors {:08x?}, lane {read}",
                    selectors[i]
                );
            });
        }
    }
}

#[test]
fn v_med3_f32_matches_rdna2_with_nan() {
    // v_med3_f32 v0, v1, v2, v3 (VOP3 opcode 0x157)
    let shader = build_valu_cs(&vop3(0x157, 0, vgpr(1), vgpr(2), vgpr(3)));
    let nan = f32::NAN.to_bits();
    let f = f32::to_bits;

    let cases: &[([u32; 4], Option<f32>)] = &[
        // Normal medians (all orderings).
        ([f(1.0), f(2.0), f(3.0), 0], Some(2.0)),
        ([f(3.0), f(1.0), f(2.0), 0], Some(2.0)),
        ([f(-5.0), f(0.0), f(5.0), 0], Some(0.0)),
        ([f(1.0), f(1.0), f(2.0), 0], Some(1.0)),
        // One NaN: RDNA2 returns min3 of the non-NaN operands.
        ([f(1.0), f(2.0), nan, 0], Some(1.0)),
        ([nan, f(1.0), f(0.0), 0], Some(0.0)),
        ([nan, f(0.0), f(1.0), 0], Some(0.0)),
        ([f(2.0), nan, f(1.0), 0], Some(1.0)),
        ([f(-3.0), nan, f(4.0), 0], Some(-3.0)),
        // Two NaNs: returns the sole non-NaN operand.
        ([nan, f(5.0), nan, 0], Some(5.0)),
        ([nan, nan, f(-2.0), 0], Some(-2.0)),
        ([f(7.0), nan, nan, 0], Some(7.0)),
        // Three NaNs: returns NaN.
        ([nan, nan, nan, 0], None),
    ];

    let inputs: Vec<[u32; 4]> = cases.iter().map(|c| c.0).collect();
    run_cases(&shader, &inputs, |backend, i, inp, got| {
        let expect = cases[i].1;
        let got_f = f32::from_bits(got);
        match expect {
            Some(want) => assert_eq!(
                got_f,
                want,
                "{backend}: v_med3_f32({:?}, {:?}, {:?}) = {got_f} ({got:#010x}), want {want}",
                f32::from_bits(inp[0]),
                f32::from_bits(inp[1]),
                f32::from_bits(inp[2]),
            ),
            None => assert!(
                got_f.is_nan(),
                "{backend}: v_med3_f32(NaN, NaN, NaN) = {got_f} ({got:#010x}), want NaN",
            ),
        }
    });
}

/// RDNA2 orders -0 below +0 in its maximums and minimums; DXIL's FMax and
/// FMin compare and select, which can give either zero.
#[test]
fn max_and_min_order_negative_zero_below_positive_zero() {
    let (pz, nz) = (0_u32, 0x8000_0000_u32);
    // Each case has a -0 and a +0 among its first two operands.
    let cases = [
        [nz, pz, nz, 0],
        [pz, nz, nz, 0],
        [nz, pz, pz, 0],
        [pz, nz, pz, 0],
    ];
    let ops = [
        ("v_max_f32", 0x110, pz),
        ("v_min_f32", 0x10F, nz),
        ("v_max3_f32", 0x154, pz),
        ("v_min3_f32", 0x151, nz),
    ];
    for (name, op, want) in ops {
        let shader = build_valu_cs(&vop3(op, 0, vgpr(1), vgpr(2), vgpr(3)));
        run_cases(&shader, &cases, |backend, _, inp, got| {
            assert_eq!(got, want, "{backend}: {name} {inp:x?}");
        });
    }
}

/// The f16 forms go through the same `max_min` helper, after widening to f32.
#[test]
fn f16_max_and_min_order_negative_zero_below_positive_zero() {
    let (pz, nz) = (0_u32, 0x8000_u32);
    let cases = [
        [nz, pz, nz, 0],
        [pz, nz, nz, 0],
        [nz, pz, pz, 0],
        [pz, nz, pz, 0],
    ];
    let ops = [
        ("v_max_f16", 0x139, pz),
        ("v_min_f16", 0x13A, nz),
        ("v_max3_f16", 0x354, pz),
        ("v_min3_f16", 0x351, nz),
    ];
    for (name, op, want) in ops {
        let shader = build_valu_cs(&vop3(op, 0, vgpr(1), vgpr(2), vgpr(3)));
        run_cases(&shader, &cases, |backend, _, inp, got| {
            // The f16 result is the low half of v0.
            assert_eq!(got & 0xFFFF, want, "{backend}: {name} {inp:x?}");
        });
    }
}

#[test]
fn v_min3_max3_med3_integer_forms_match_rdna2() {
    // v_{min3,max3,med3}_{i32,u32} v0, v1, v2, v3 (VOP3 0x152..0x159).
    type Pick = fn([u32; 3]) -> u32;
    let ops: [(&str, u16, Pick); 6] = [
        ("v_min3_i32", 0x152, |t| {
            t.into_iter().min_by_key(|&x| x as i32).unwrap()
        }),
        ("v_min3_u32", 0x153, |t| t.into_iter().min().unwrap()),
        ("v_max3_i32", 0x155, |t| {
            t.into_iter().max_by_key(|&x| x as i32).unwrap()
        }),
        ("v_max3_u32", 0x156, |t| t.into_iter().max().unwrap()),
        ("v_med3_i32", 0x158, |mut t| {
            t.sort_by_key(|&x| x as i32);
            t[1]
        }),
        ("v_med3_u32", 0x159, |mut t| {
            t.sort_unstable();
            t[1]
        }),
    ];
    // Every ordering of three values, with the sign bit set on some so that
    // the signed and unsigned answers differ.
    let values = [0u32, 1, 0x7FFF_FFFF, 0x8000_0000, 0xFFFF_FFFF];
    let mut cases = Vec::new();
    for a in values {
        for b in values {
            for c in values {
                cases.push([a, b, c, 0]);
            }
        }
    }
    for (name, op, pick) in ops {
        let shader = build_valu_cs(&vop3(op, 0, vgpr(1), vgpr(2), vgpr(3)));
        run_cases(&shader, &cases, |backend, _, inp, got| {
            let want = pick([inp[0], inp[1], inp[2]]);
            assert_eq!(
                got, want,
                "{backend}: {name}({:#010x}, {:#010x}, {:#010x}) = {got:#010x}, want {want:#010x}",
                inp[0], inp[1], inp[2],
            );
        });
    }
}

#[test]
fn v_med3_f16_matches_rdna2_with_nan() {
    // v_med3_f16 v0, v1, v2, v3 (VOP3 opcode 0x357)
    let shader = build_valu_cs(&vop3(0x357, 0, vgpr(1), vgpr(2), vgpr(3)));
    let h0 = 0x0000u32; // 0.0
    let h1 = 0x3C00u32; // 1.0
    let h2 = 0x4000u32; // 2.0
    let h3 = 0x4200u32; // 3.0
    let h5 = 0x4500u32; // 5.0
    let hn2 = 0xC000u32; // -2.0
    let nan = 0x7E00u32;

    let cases: &[([u32; 4], Option<u16>)] = &[
        ([h1, h2, h3, 0], Some(h2 as u16)),
        ([hn2, h0, h3, 0], Some(h0 as u16)),
        ([h1, h2, nan, 0], Some(h1 as u16)),
        ([nan, h1, h0, 0], Some(h0 as u16)),
        ([nan, h0, h1, 0], Some(h0 as u16)),
        ([h2, nan, h1, 0], Some(h1 as u16)),
        ([nan, h5, nan, 0], Some(h5 as u16)),
        ([nan, nan, nan, 0], None),
    ];

    let inputs: Vec<[u32; 4]> = cases.iter().map(|c| c.0).collect();
    run_cases(&shader, &inputs, |backend, i, inp, got| {
        let expect = cases[i].1;
        let got_h = got as u16;
        match expect {
            Some(want) => assert_eq!(
                got_h, want,
                "{backend}: v_med3_f16({:#06x}, {:#06x}, {:#06x}) = {got_h:#06x}, want {want:#06x}",
                inp[0], inp[1], inp[2],
            ),
            None => assert!(
                is_f16_nan(got_h),
                "{backend}: v_med3_f16(NaN, NaN, NaN) = {got_h:#06x}, want NaN",
            ),
        }
    });
}

/// `v_cmp_lg_*` is "less or greater": ordered and not equal, so false when
/// either operand is a NaN (RDNA2 ISA; the same on gfx1036 hardware).
#[test]
fn v_cmp_lg_is_false_for_nan() {
    // v_cmp_lg_{f32,f16}_e64 s20, v1, v2 (VOPC 0x005 / 0x0cd in VOP3);
    // v_cndmask_b32_e64 v0, 0, 1, s20 (VOP3 0x101)
    let nan = f32::NAN.to_bits();
    let (inf, ninf) = (f32::INFINITY.to_bits(), f32::NEG_INFINITY.to_bits());
    let f = f32::to_bits;
    let f32_cases: &[([u32; 4], u32)] = &[
        ([f(1.0), f(2.0), 0, 0], 1),
        ([f(2.0), f(1.0), 0, 0], 1),
        ([f(1.0), f(1.0), 0, 0], 0),
        ([f(0.0), f(-0.0), 0, 0], 0),
        ([inf, ninf, 0, 0], 1),
        ([inf, inf, 0, 0], 0),
        ([nan, f(1.0), 0, 0], 0),
        ([f(1.0), nan, 0, 0], 0),
        ([nan, nan, 0, 0], 0),
        ([0x7F80_0001, f(0.0), 0, 0], 0), // a signalling NaN
    ];
    let f16_cases: &[([u32; 4], u32)] = &[
        ([0x3C00, 0x4000, 0, 0], 1),
        ([0x4000, 0x3C00, 0, 0], 1),
        ([0x3C00, 0x3C00, 0, 0], 0),
        ([0x0000, 0x8000, 0, 0], 0),
        ([0x7C00, 0xFC00, 0, 0], 1),
        ([0x7E00, 0x3C00, 0, 0], 0),
        ([0x3C00, 0x7E00, 0, 0], 0),
        ([0x7E00, 0x7E00, 0, 0], 0),
        ([0x7C01, 0x0000, 0, 0], 0),           // a signalling NaN
        ([0xABCD_3C00, 0x1234_7E00, 0, 0], 0), // only the low halves are read
    ];
    for (op, what, cases) in [
        (0x005u16, "v_cmp_lg_f32", f32_cases),
        (0x0cd, "v_cmp_lg_f16", f16_cases),
    ] {
        let mut body = vop3(op, 20, vgpr(1), vgpr(2), 0x80).to_vec();
        body.extend_from_slice(&vop3(0x101, 0, 0x80, 0x81, sgpr(20)));
        let shader = build_valu_cs(&body);
        let inputs: Vec<[u32; 4]> = cases.iter().map(|c| c.0).collect();
        run_cases(&shader, &inputs, |backend, i, inp, got| {
            let want = cases[i].1;
            assert_eq!(
                got, want,
                "{backend}: {what}({:#010x}, {:#010x}) = {got}, want {want}",
                inp[0], inp[1],
            );
        });
    }
}

#[test]
fn v_cvt_off_f32_i4_uses_the_signed_low_nibble() {
    // v_cvt_off_f32_i4 v0, v1 (VOP1 opcode 0x00e)
    let shader = build_valu_cs(&[vop1(0x00e, 0, vgpr(1))]);
    let nibble = |n: u32| (((n as i32) << 28) >> 28) as f32 / 16.0;

    let mut cases: Vec<u32> = (0..16).collect();
    // Bits above the low nibble are ignored.
    cases.extend([0xABCD_EF05, 0xFFFF_FFF8, 0x1234_5670, 0x8000_000F, 0x0000_00F7]);
    let inputs: Vec<[u32; 4]> = cases.iter().map(|&x| [x, 0, 0, 0]).collect();
    run_cases(&shader, &inputs, |backend, i, inp, got| {
        let want = nibble(cases[i]).to_bits();
        assert_eq!(
            got, want,
            "{backend}: v_cvt_off_f32_i4({:#010x}) = {got:#010x} ({:?}), want {want:#010x}",
            inp[0],
            f32::from_bits(got),
        );
    });
    // Spot-check the reference itself: 0x5 -> 0.3125, 0x8 -> -0.5, 0xF -> -0.0625.
    assert_eq!(nibble(0xABCD_EF05), 0.3125);
    assert_eq!(nibble(8), -0.5);
    assert_eq!(nibble(0xF), -0.0625);
}

#[test]
fn v_fract_f32_never_returns_one() {
    // v_fract_f32 v0, v1 (VOP1 opcode 0x020)
    let shader = build_valu_cs(&[vop1(0x020, 0, vgpr(1))]);
    let f = f32::to_bits;
    let below_one = 0x3F7F_FFFFu32;

    let cases: &[(u32, Option<u32>)] = &[
        // Tiny negatives: must clamp strictly below 1.0 (not 0x3f800000).
        (f(-1e-10), Some(below_one)),
        (f(-1e-8), Some(below_one)),
        (f(-2.0f32.powi(-25)), Some(below_one)),
        (f(-2.0f32.powi(-24)), Some(below_one)),
        // Normal values.
        (f(0.0), Some(f(0.0))),
        (f(-0.0), Some(f(0.0))),
        (f(0.25), Some(f(0.25))),
        (f(3.75), Some(f(0.75))),
        (f(-0.25), Some(f(0.75))),
        (f(-3.25), Some(f(0.75))),
        (f(1.0), Some(f(0.0))),
        (f(-1.0), Some(f(0.0))),
        // Non-finite inputs yield NaN.
        (f(f32::NAN), None),
        (f(f32::INFINITY), None),
        (f(f32::NEG_INFINITY), None),
    ];

    let inputs: Vec<[u32; 4]> = cases.iter().map(|&(x, _)| [x, 0, 0, 0]).collect();
    run_cases(&shader, &inputs, |backend, i, inp, got| {
        let expect = cases[i].1;
        match expect {
            Some(want) => assert_eq!(
                got,
                want,
                "{backend}: v_fract_f32({:?} / {:#010x}) = {got:#010x} ({:?}), want {want:#010x}",
                f32::from_bits(inp[0]),
                inp[0],
                f32::from_bits(got),
            ),
            None => assert!(
                f32::from_bits(got).is_nan(),
                "{backend}: v_fract_f32({:?}) = {got:#010x}, want NaN",
                f32::from_bits(inp[0]),
            ),
        }
    });
}

#[test]
fn v_fract_f16_never_returns_one() {
    // v_fract_f16 v0, v1 (VOP1 opcode 0x05f)
    let shader = build_valu_cs(&[vop1(0x05f, 0, vgpr(1))]);
    let below_one = 0x3BFFu16; // 1.0 - 2^-11

    assert_eq!(f16_to_f32(0x9400), -2.0f32.powi(-10));
    assert_eq!(f16_to_f32(0x9000), -2.0f32.powi(-11));
    assert_eq!(f16_to_f32(0x8C00), -2.0f32.powi(-12));

    let cases: &[(u16, Option<u16>)] = &[
        // Negatives in (-2^-11, 0): must clamp to 0x3BFF, never 0x3C00 (1.0).
        (0x8C00, Some(below_one)), // -2^-12
        (0x8400, Some(below_one)), // -2^-14
        (0x8001, Some(below_one)), // -2^-24 (smallest negative f16 subnormal)
        (0x9000, Some(below_one)), // -2^-11 (exact 1 - 2^-11 = 0x3BFF)
        (0x9400, Some(0x3BFE)),    // -2^-10 (exact 1 - 2^-10 = 0x3BFE)
        // Normal values.
        (0x0000, Some(0x0000)), // 0.0 -> 0.0
        (0x3400, Some(0x3400)), // 0.25 -> 0.25
        (0xB400, Some(0x3A00)), // -0.25 -> 0.75
        (0x4300, Some(0x3800)), // 3.5 -> 0.5
        (0x3C00, Some(0x0000)), // 1.0 -> 0.0
        // Non-finite inputs yield NaN.
        (0x7E00, None), // NaN
        (0x7C00, None), // +inf
        (0xFC00, None), // -inf
    ];

    let inputs: Vec<[u32; 4]> = cases
        .iter()
        .map(|&(x, _)| [u32::from(x), 0, 0, 0])
        .collect();
    run_cases(&shader, &inputs, |backend, i, inp, got| {
        let expect = cases[i].1;
        let got_h = got as u16;
        match expect {
            Some(want) => assert_eq!(
                got_h, want,
                "{backend}: v_fract_f16({:#06x}) = {got_h:#06x}, want {want:#06x}",
                inp[0],
            ),
            None => assert!(
                is_f16_nan(got_h),
                "{backend}: v_fract_f16({:#06x}) = {got_h:#06x}, want NaN",
                inp[0],
            ),
        }
    });
}

/// `v_cvt_flr_i32_f32` and `v_cvt_rpi_i32_f32` as measured on an RDNA2 GPU
/// (gfx1036, wave32, IEEE mode on, round to nearest even): floor(x) and
/// floor(x + 0.5) taken exactly, with no rounding of the sum, saturated to
/// i32, and a NaN saturated by its sign as an infinity is (where
/// `v_cvt_i32_f32` gives 0). Denormal inputs are left out: their result
/// follows the MODE register's denormal setting.
///
/// Columns: input, flr(x), rpi(x), flr(-x), rpi(|x|).
#[rustfmt::skip]
const FLR_RPI_RDNA2: &[[u32; 5]] = &[
    [0x7FC0_0000, 0x7FFF_FFFF, 0x7FFF_FFFF, 0x8000_0000, 0x7FFF_FFFF],
    [0xFFC0_0000, 0x8000_0000, 0x8000_0000, 0x7FFF_FFFF, 0x7FFF_FFFF],
    [0x7F80_0001, 0x7FFF_FFFF, 0x7FFF_FFFF, 0x8000_0000, 0x7FFF_FFFF],
    [0xFF80_0001, 0x8000_0000, 0x8000_0000, 0x7FFF_FFFF, 0x7FFF_FFFF],
    [0xFF80_0000, 0x8000_0000, 0x8000_0000, 0x7FFF_FFFF, 0x7FFF_FFFF],
    [0xCF00_0000, 0x8000_0000, 0x8000_0000, 0x7FFF_FFFF, 0x7FFF_FFFF],
    [0xCF00_0001, 0x8000_0000, 0x8000_0000, 0x7FFF_FFFF, 0x7FFF_FFFF],
    [0xCEFF_FFFF, 0x8000_0080, 0x8000_0080, 0x7FFF_FF80, 0x7FFF_FF80],
    [0x4EFF_FFFF, 0x7FFF_FF80, 0x7FFF_FF80, 0x8000_0080, 0x7FFF_FF80],
    [0x3EFF_FFFF, 0x0000_0000, 0x0000_0000, 0xFFFF_FFFF, 0x0000_0000],
    [0xBEFF_FFFF, 0xFFFF_FFFF, 0x0000_0000, 0x0000_0000, 0x0000_0000],
    [0xBF00_0000, 0xFFFF_FFFF, 0x0000_0000, 0x0000_0000, 0x0000_0001],
    [0xBF00_0001, 0xFFFF_FFFF, 0xFFFF_FFFF, 0x0000_0000, 0x0000_0001],
    [0x3F00_0001, 0x0000_0000, 0x0000_0001, 0xFFFF_FFFF, 0x0000_0001],
    [0x3FC0_0000, 0x0000_0001, 0x0000_0002, 0xFFFF_FFFE, 0x0000_0002],
    [0xBFC0_0000, 0xFFFF_FFFE, 0xFFFF_FFFF, 0x0000_0001, 0x0000_0002],
    [0x4B00_0001, 0x0080_0001, 0x0080_0001, 0xFF7F_FFFF, 0x0080_0001],
    [0x4B00_0003, 0x0080_0003, 0x0080_0003, 0xFF7F_FFFD, 0x0080_0003],
    [0xCB00_0001, 0xFF7F_FFFF, 0xFF7F_FFFF, 0x0080_0001, 0x0080_0001],
    [0x4AFF_FFFF, 0x007F_FFFF, 0x0080_0000, 0xFF80_0000, 0x0080_0000],
    [0xCAFF_FFFF, 0xFF80_0000, 0xFF80_0001, 0x007F_FFFF, 0x0080_0000],
    [0x4B80_0001, 0x0100_0002, 0x0100_0002, 0xFEFF_FFFE, 0x0100_0002],
    [0x0080_0000, 0x0000_0000, 0x0000_0000, 0xFFFF_FFFF, 0x0000_0000],
    [0x3F7F_FFFF, 0x0000_0000, 0x0000_0001, 0xFFFF_FFFF, 0x0000_0001],
];

#[test]
fn v_cvt_flr_and_rpi_i32_f32_match_rdna2() {
    // VOP1 opcodes 0x00d (flr) and 0x00c (rpi); their VOP3 forms are 0x180 higher.
    let shaders = [
        (
            "v_cvt_flr_i32_f32",
            build_valu_cs(&[vop1(0x00D, 0, vgpr(1))]),
        ),
        (
            "v_cvt_rpi_i32_f32",
            build_valu_cs(&[vop1(0x00C, 0, vgpr(1))]),
        ),
        (
            "v_cvt_flr_i32_f32 neg",
            build_valu_cs(&vop3_mod(0x18D, 0, vgpr(1), 0, 0, 0, 1, 0, false)),
        ),
        (
            "v_cvt_rpi_i32_f32 abs",
            build_valu_cs(&vop3_mod(0x18C, 0, vgpr(1), 0, 0, 1, 0, 0, false)),
        ),
    ];
    let inputs: Vec<[u32; 4]> = FLR_RPI_RDNA2.iter().map(|r| [r[0], 0, 0, 0]).collect();
    for (column, (what, shader)) in shaders.iter().enumerate() {
        run_cases(shader, &inputs, |backend, i, inp, got| {
            let want = FLR_RPI_RDNA2[i][column + 1];
            assert_eq!(
                got,
                want,
                "{backend}: {what}({:?} / {:#010x}) = {got:#010x}, want {want:#010x}",
                f32::from_bits(inp[0]),
                inp[0],
            );
        });
    }
}

/// RDNA2's flt16_to_snorm16 / flt16_to_unorm16: clamp, scale by 32767 or
/// 65535, round the exact product to nearest even; NaN gives 0.
fn cvt_norm16_reference(bits: u16, signed: bool) -> u16 {
    let x = f16_to_f32(bits);
    if x.is_nan() {
        return 0;
    }
    let (lo, scale) = if signed {
        (-1.0, 32767.0)
    } else {
        (0.0, 65535.0)
    };
    // f64 holds the product of an f16 and a 16-bit scale exactly.
    let p = f64::from(x.clamp(lo, 1.0)) * scale;
    p.round_ties_even() as i32 as u16
}

#[test]
fn v_cvt_norm_i16_and_u16_f16_round_the_exact_product() {
    // Every 251st f16 pattern, plus the values where an f32 product would
    // round before the rounding to an integer, ties, and the edges.
    let mut bits: Vec<u16> = (0..=u16::MAX).step_by(251).collect();
    bits.extend([
        0x0000, 0x8000, 0x0001, 0x8001, 0x03FF, 0x0400, 0x3800, 0xB800, 0x3801, 0xB801, 0x37FF,
        0x3BFF, 0xBBFF, 0x3C00, 0xBC00, 0x3C01, 0x7BFF, 0x7C00, 0xFC00, 0x7E00, 0xFE00, 0x7C01,
        0x3A9B, 0xBA9B, 0x2E66, 0x1400,
    ]);
    for (op, signed, what) in [
        (0x063u16, true, "v_cvt_norm_i16_f16"),
        (0x064, false, "v_cvt_norm_u16_f16"),
    ] {
        // v_cvt_norm_*16_f16 v0, v1 (VOP1); v0's high half starts at 0.
        let shader = build_valu_cs(&[vop1(0x001, 0, 128), vop1(op, 0, vgpr(1))]);
        let inputs: Vec<[u32; 4]> = bits.iter().map(|&b| [u32::from(b), 0, 0, 0]).collect();
        run_cases(&shader, &inputs, |backend, i, _, got| {
            let want = cvt_norm16_reference(bits[i], signed);
            assert_eq!(
                got,
                u32::from(want),
                "{backend}: {what}({:#06x}) = {got:#010x}, want {want:#06x}",
                bits[i],
            );
        });
    }
}

/// Measured on an RDNA2 GPU (gfx1036, hw-oracle, both denorm modes): src0,
/// src1, then v_cvt_pknorm_i16_f32, v_cvt_pknorm_u16_f32, the same with
/// |src0|, -src1 (i16) and -src0, |src1| (u16), v_cvt_pk_u16_u32,
/// v_cvt_pk_i16_i32, v_cvt_off_f32_i4 of src0. In the last 24 rows an f32
/// product would round to another integer than the exact one.
#[rustfmt::skip]
const PACK_RDNA2: [[u32; 9]; 44] = [
    [0x3EFFFFFF, 0x3F800000, 0x7FFF3FFF, 0xFFFF7FFF, 0x80013FFF, 0xFFFF0000, 0xFFFFFFFF, 0x7FFF7FFF, 0xBD800000],
    [0xBEFFFFFF, 0xBF800000, 0x8001C001, 0x00000000, 0x7FFF3FFF, 0xFFFF7FFF, 0xFFFFFFFF, 0x80008000, 0xBD800000],
    [0x3F000000, 0x3F000000, 0x40004000, 0x80008000, 0xC0004000, 0x80000000, 0xFFFFFFFF, 0x7FFF7FFF, 0x00000000],
    [0xBF000000, 0xBF000000, 0xC000C000, 0x00000000, 0x40004000, 0x80008000, 0xFFFFFFFF, 0x80008000, 0x00000000],
    [0x40200000, 0x3FC00000, 0x7FFF7FFF, 0xFFFFFFFF, 0x80017FFF, 0xFFFF0000, 0xFFFFFFFF, 0x7FFF7FFF, 0x00000000],
    [0xC0200000, 0xBFC00000, 0x80018001, 0x00000000, 0x7FFF7FFF, 0xFFFFFFFF, 0xFFFFFFFF, 0x80008000, 0x00000000],
    [0x4B000001, 0x4AFFFFFE, 0x7FFF7FFF, 0xFFFFFFFF, 0x80017FFF, 0xFFFF0000, 0xFFFFFFFF, 0x7FFF7FFF, 0x3D800000],
    [0x4AFFFFFF, 0xCAFFFFFF, 0x80017FFF, 0x0000FFFF, 0x7FFF7FFF, 0xFFFF0000, 0xFFFFFFFF, 0x80007FFF, 0xBD800000],
    [0x7FC00000, 0xFFC00000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xFFFFFFFF, 0x80007FFF, 0x00000000],
    [0x7F800001, 0x7FFFFFFF, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xFFFFFFFF, 0x7FFF7FFF, 0x3D800000],
    [0x7F800000, 0xFF800000, 0x80017FFF, 0x0000FFFF, 0x7FFF7FFF, 0xFFFF0000, 0xFFFFFFFF, 0x80007FFF, 0x00000000],
    [0x4F000000, 0xCF000000, 0x80017FFF, 0x0000FFFF, 0x7FFF7FFF, 0xFFFF0000, 0xFFFFFFFF, 0x80007FFF, 0x00000000],
    [0x4F800000, 0xCF000001, 0x80017FFF, 0x0000FFFF, 0x7FFF7FFF, 0xFFFF0000, 0xFFFFFFFF, 0x80007FFF, 0x00000000],
    [0x80000000, 0x00000001, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x0001FFFF, 0x00018000, 0x00000000],
    [0x437F8000, 0x437E8000, 0x7FFF7FFF, 0xFFFFFFFF, 0x80017FFF, 0xFFFF0000, 0xFFFFFFFF, 0x7FFF7FFF, 0x00000000],
    [0x477FFFFF, 0x477FF000, 0x7FFF7FFF, 0xFFFFFFFF, 0x80017FFF, 0xFFFF0000, 0xFFFFFFFF, 0x7FFF7FFF, 0xBD800000],
    [0x3F7FFF00, 0xBF7FFF00, 0x80017FFF, 0x0000FFFE, 0x7FFF7FFF, 0xFFFE0000, 0xFFFFFFFF, 0x80007FFF, 0x00000000],
    [0x3F7FFF80, 0xBF7FFF80, 0x80017FFF, 0x0000FFFF, 0x7FFF7FFF, 0xFFFF0000, 0xFFFFFFFF, 0x80007FFF, 0x00000000],
    [0x0001FFFE, 0xFFFF8000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xFFFFFFFF, 0x80007FFF, 0xBE000000],
    [0x12345678, 0x87654321, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xFFFFFFFF, 0x80007FFF, 0xBF000000],
    [0x3EE0A7C1, 0xBEE0A7C1, 0xC7D73829, 0x00007053, 0x38293829, 0x70530000, 0xFFFFFFFF, 0x80007FFF, 0x3D800000],
    [0x3E778DEF, 0xBE778DEF, 0xE10F1EF1, 0x00003DE3, 0x1EF11EF1, 0x3DE30000, 0xFFFFFFFF, 0x80007FFF, 0xBD800000],
    [0x3F589AB1, 0xBF589AB1, 0x93B46C4C, 0x0000D89A, 0x6C4C6C4C, 0xD89A0000, 0xFFFFFFFF, 0x80007FFF, 0x3D800000],
    [0x3E7DBDFB, 0xBE7DBDFB, 0xE0491FB7, 0x00003F6F, 0x1FB71FB7, 0x3F6F0000, 0xFFFFFFFF, 0x80007FFF, 0xBEA00000],
    [0x3ED32BA6, 0xBED32BA6, 0xCB3634CA, 0x00006995, 0x34CA34CA, 0x69950000, 0xFFFFFFFF, 0x80007FFF, 0x3EC00000],
    [0x3F5E9CBD, 0xBF5E9CBD, 0x90B36F4D, 0x0000DE9C, 0x6F4D6F4D, 0xDE9C0000, 0xFFFFFFFF, 0x80007FFF, 0xBE400000],
    [0x3D429185, 0xBD429185, 0xF9EC0614, 0x00000C29, 0x06140614, 0x0C290000, 0xFFFFFFFF, 0x80007FFF, 0x3EA00000],
    [0x3DA8C952, 0xBDA8C952, 0xF5730A8D, 0x00001519, 0x0A8D0A8D, 0x15190000, 0xFFFFFFFF, 0x80007FFF, 0x3E000000],
    [0x3F4D349A, 0xBF4D349A, 0x99676699, 0x0000CD34, 0x66996699, 0xCD340000, 0xFFFFFFFF, 0x80007FFF, 0xBEC00000],
    [0x3EC76B8F, 0xBEC76B8F, 0xCE2531DB, 0x000063B5, 0x31DB31DB, 0x63B50000, 0xFFFFFFFF, 0x80007FFF, 0xBD800000],
    [0x3F2C0C58, 0xBF2C0C58, 0xA9FB5605, 0x0000AC0C, 0x56055605, 0xAC0C0000, 0xFFFFFFFF, 0x80007FFF, 0xBF000000],
    [0x3E890B12, 0xBE890B12, 0xDDBE2242, 0x00004485, 0x22422242, 0x44850000, 0xFFFFFFFF, 0x80007FFF, 0x3E000000],
    [0x3E21EAA2, 0xBE21EAA2, 0xEBC3143D, 0x0000287B, 0x143D143D, 0x287B0000, 0xFFFFFFFF, 0x80007FFF, 0x3E000000],
    [0x3DA734A7, 0xBDA734A7, 0xF58D0A73, 0x000014E6, 0x0A730A73, 0x14E60000, 0xFFFFFFFF, 0x80007FFF, 0x3EE00000],
    [0x3E2912A9, 0xBE2912A9, 0xEADE1522, 0x00002A44, 0x15221522, 0x2A440000, 0xFFFFFFFF, 0x80007FFF, 0xBEE00000],
    [0x3E7832F8, 0xBE7832F8, 0xE0FA1F06, 0x00003E0C, 0x1F061F06, 0x3E0C0000, 0xFFFFFFFF, 0x80007FFF, 0xBF000000],
    [0x3E703EF0, 0xBE703EF0, 0xE1F81E08, 0x00003C0F, 0x1E081E08, 0x3C0F0000, 0xFFFFFFFF, 0x80007FFF, 0x00000000],
    [0x3F772177, 0xBF772177, 0x84707B90, 0x0000F720, 0x7B907B90, 0xF7200000, 0xFFFFFFFF, 0x80007FFF, 0x3EE00000],
    [0x3F715971, 0xBF715971, 0x875478AC, 0x0000F158, 0x78AC78AC, 0xF1580000, 0xFFFFFFFF, 0x80007FFF, 0x3D800000],
    [0x3F766C76, 0xBF766C76, 0x84CB7B35, 0x0000F66B, 0x7B357B35, 0xF66B0000, 0xFFFFFFFF, 0x80007FFF, 0x3EC00000],
    [0x3F2A492A, 0xBF2A492A, 0xAADC5524, 0x0000AA48, 0x55245524, 0xAA480000, 0xFFFFFFFF, 0x80007FFF, 0xBEC00000],
    [0x3F0B110B, 0xBF0B110B, 0xBA784588, 0x00008B10, 0x45884588, 0x8B100000, 0xFFFFFFFF, 0x80007FFF, 0xBEA00000],
    [0x3F0A710A, 0xBF0A710A, 0xBAC84538, 0x00008A70, 0x45384538, 0x8A700000, 0xFFFFFFFF, 0x80007FFF, 0xBEC00000],
    [0x3E5FA2E0, 0xBE5FA2E0, 0xE40C1BF4, 0x000037E9, 0x1BF41BF4, 0x37E90000, 0xFFFFFFFF, 0x80007FFF, 0x00000000],
];

#[test]
fn v_cvt_pack_instructions_match_rdna2() {
    #[rustfmt::skip]
    let vop3s = [
        ("v_cvt_pknorm_i16_f32", vop3(0x368, 0, vgpr(1), vgpr(2), 0)),
        ("v_cvt_pknorm_u16_f32", vop3(0x369, 0, vgpr(1), vgpr(2), 0)),
        ("v_cvt_pknorm_i16_f32 |a|, -b", vop3_mod(0x368, 0, vgpr(1), vgpr(2), 0, 1, 2, 0, false)),
        ("v_cvt_pknorm_u16_f32 -a, |b|", vop3_mod(0x369, 0, vgpr(1), vgpr(2), 0, 2, 1, 0, false)),
        ("v_cvt_pk_u16_u32", vop3(0x36A, 0, vgpr(1), vgpr(2), 0)),
        ("v_cvt_pk_i16_i32", vop3(0x36B, 0, vgpr(1), vgpr(2), 0)),
    ];
    let mut forms: Vec<(&str, HostShader)> = vop3s
        .iter()
        .map(|(what, w)| (*what, build_valu_cs(w)))
        .collect();
    let off = build_valu_cs(&[vop1(0x00E, 0, vgpr(1))]);
    forms.push(("v_cvt_off_f32_i4", off));
    let inputs: Vec<[u32; 4]> = PACK_RDNA2.iter().map(|r| [r[0], r[1], 0, 0]).collect();
    for (col, (what, shader)) in forms.iter().enumerate() {
        run_cases(shader, &inputs, |backend, i, _, got| {
            let row = PACK_RDNA2[i];
            let want = row[2 + col];
            assert_eq!(
                got, want,
                "{backend}: {what}({:#010x}, {:#010x}) = {got:#010x}, want {want:#010x}",
                row[0], row[1],
            );
        });
    }
}

/// Measured on an RDNA2 GPU (gfx1036, hw-oracle; rows that agree in both
/// f32 denormal modes): src0, src1, then v_ldexp_f32, v_frexp_mant_f32,
/// v_frexp_exp_i32_f32, and v_ldexp_f32 -|src0|, v_frexp_mant_f32 -src0,
/// v_frexp_exp_i32_f32 |src0|.
#[rustfmt::skip]
const EXP_RDNA2: [[u32; 8]; 49] = [
    [0x3F800000, 0x00000000, 0x3F800000, 0x3F000000, 0x00000001, 0xBF800000, 0xBF000000, 0x00000001],
    [0x3F800000, 0x00000001, 0x40000000, 0x3F000000, 0x00000001, 0xC0000000, 0xBF000000, 0x00000001],
    [0x3F800000, 0xFFFFFFFF, 0x3F000000, 0x3F000000, 0x00000001, 0xBF000000, 0xBF000000, 0x00000001],
    [0x3FC00000, 0x0000007F, 0x7F400000, 0x3F400000, 0x00000001, 0xFF400000, 0xBF400000, 0x00000001],
    [0x3FC00000, 0x00000080, 0x7F800000, 0x3F400000, 0x00000001, 0xFF800000, 0xBF400000, 0x00000001],
    [0x3F800000, 0x00000080, 0x7F800000, 0x3F000000, 0x00000001, 0xFF800000, 0xBF000000, 0x00000001],
    [0x3F800000, 0xFFFFFF82, 0x00800000, 0x3F000000, 0x00000001, 0x80800000, 0xBF000000, 0x00000001],
    [0x3F800000, 0xFFFFFF6A, 0x00000000, 0x3F000000, 0x00000001, 0x80000000, 0xBF000000, 0x00000001],
    [0x7F7FFFFF, 0x00000001, 0x7F800000, 0x3F7FFFFF, 0x00000080, 0xFF800000, 0xBF7FFFFF, 0x00000080],
    [0xFF7FFFFF, 0x00000001, 0xFF800000, 0xBF7FFFFF, 0x00000080, 0xFF800000, 0x3F7FFFFF, 0x00000080],
    [0x00800000, 0xFFFFFFE8, 0x00000000, 0x3F000000, 0xFFFFFF83, 0x80000000, 0xBF000000, 0xFFFFFF83],
    [0x7F800000, 0xFFFFFC18, 0x7F800000, 0x7F800000, 0x00000000, 0xFF800000, 0xFF800000, 0x00000000],
    [0xFF800000, 0x00000005, 0xFF800000, 0xFF800000, 0x00000000, 0xFF800000, 0x7F800000, 0x00000000],
    [0x7FC00000, 0x00000003, 0x7FC00000, 0x7FC00000, 0x00000000, 0xFFC00000, 0xFFC00000, 0x00000000],
    [0x7F800001, 0x00000000, 0x7FC00001, 0x7FC00001, 0x00000000, 0xFFC00001, 0xFFC00001, 0x00000000],
    [0xFFC12345, 0x00000001, 0xFFC12345, 0xFFC12345, 0x00000000, 0xFFC12345, 0x7FC12345, 0x00000000],
    [0x00000000, 0x00000064, 0x00000000, 0x00000000, 0x00000000, 0x80000000, 0x80000000, 0x00000000],
    [0x80000000, 0xFFFFFFFB, 0x80000000, 0x80000000, 0x00000000, 0x80000000, 0x00000000, 0x00000000],
    [0x3F800000, 0x7FFFFFFF, 0x7F800000, 0x3F000000, 0x00000001, 0xFF800000, 0xBF000000, 0x00000001],
    [0x3F800000, 0x80000000, 0x00000000, 0x3F000000, 0x00000001, 0x80000000, 0xBF000000, 0x00000001],
    [0x3F800000, 0x0000012C, 0x7F800000, 0x3F000000, 0x00000001, 0xFF800000, 0xBF000000, 0x00000001],
    [0x3F800000, 0xFFFFFED4, 0x00000000, 0x3F000000, 0x00000001, 0x80000000, 0xBF000000, 0x00000001],
    [0x40490FDB, 0x00000100, 0x7F800000, 0x3F490FDB, 0x00000002, 0xFF800000, 0xBF490FDB, 0x00000002],
    [0x40490FDB, 0xFFFFFFF0, 0x38490FDB, 0x3F490FDB, 0x00000002, 0xB8490FDB, 0xBF490FDB, 0x00000002],
    [0x3EAAAAAB, 0x00000005, 0x412AAAAB, 0x3F2AAAAB, 0xFFFFFFFF, 0xC12AAAAB, 0xBF2AAAAB, 0xFFFFFFFF],
    [0xC2F6E979, 0xFFFFFFFD, 0xC176E979, 0xBF76E979, 0x00000007, 0xC176E979, 0x3F76E979, 0x00000007],
    [0x4B7FFFFF, 0xFFFFFFE2, 0x3C7FFFFF, 0x3F7FFFFF, 0x00000018, 0xBC7FFFFF, 0xBF7FFFFF, 0x00000018],
    [0x34000000, 0x00000064, 0x66000000, 0x3F000000, 0xFFFFFFEA, 0xE6000000, 0xBF000000, 0xFFFFFFEA],
    [0x3F7FFFFF, 0x00000000, 0x3F7FFFFF, 0x3F7FFFFF, 0x00000000, 0xBF7FFFFF, 0xBF7FFFFF, 0x00000000],
    [0x3F000000, 0x00000000, 0x3F000000, 0x3F000000, 0x00000000, 0xBF000000, 0xBF000000, 0x00000000],
    [0x52E6B438, 0xFFFFFF85, 0x1566B438, 0x3F66B438, 0x00000027, 0x9566B438, 0xBF66B438, 0x00000027],
    [0x6513270E, 0x00000085, 0x7F800000, 0x3F13270E, 0x0000004C, 0xFF800000, 0xBF13270E, 0x0000004C],
    [0x0C5C7FD0, 0xFFFFFF5D, 0x00000000, 0x3F5C7FD0, 0xFFFFFF9A, 0x80000000, 0xBF5C7FD0, 0xFFFFFF9A],
    [0xD23F0824, 0x0000004A, 0xF73F0824, 0xBF3F0824, 0x00000026, 0xF73F0824, 0x3F3F0824, 0x00000026],
    [0x1818E811, 0xFFFFFFF3, 0x1198E811, 0x3F18E811, 0xFFFFFFB2, 0x9198E811, 0xBF18E811, 0xFFFFFFB2],
    [0x9531985D, 0xFFFFFF55, 0x80000000, 0xBF31985D, 0xFFFFFFAC, 0x80000000, 0x3F31985D, 0xFFFFFFAC],
    [0xE8E25D94, 0x0000003B, 0xFF800000, 0xBF625D94, 0x00000053, 0xFF800000, 0x3F625D94, 0x00000053],
    [0x36F675CC, 0xFFFFFF4B, 0x00000000, 0x3F7675CC, 0xFFFFFFEF, 0x80000000, 0xBF7675CC, 0xFFFFFFEF],
    [0x1600A35A, 0x00000016, 0x2100A35A, 0x3F00A35A, 0xFFFFFFAE, 0xA100A35A, 0xBF00A35A, 0xFFFFFFAE],
    [0x6B0D549B, 0xFFFFFF5B, 0x188D549B, 0x3F0D549B, 0x00000058, 0x988D549B, 0xBF0D549B, 0x00000058],
    [0x3D9C1724, 0xFFFFFF66, 0x00000000, 0x3F1C1724, 0xFFFFFFFD, 0x80000000, 0xBF1C1724, 0xFFFFFFFD],
    [0x8D116ECE, 0x00000011, 0x95916ECE, 0xBF116ECE, 0xFFFFFF9C, 0x95916ECE, 0x3F116ECE, 0xFFFFFF9C],
    [0x0F21DDB6, 0x00000059, 0x3BA1DDB6, 0x3F21DDB6, 0xFFFFFFA0, 0xBBA1DDB6, 0xBF21DDB6, 0xFFFFFFA0],
    [0xA170B338, 0x00000079, 0xDDF0B338, 0xBF70B338, 0xFFFFFFC4, 0xDDF0B338, 0x3F70B338, 0xFFFFFFC4],
    [0x953F48F1, 0xFFFFFF57, 0x80000000, 0xBF3F48F1, 0xFFFFFFAC, 0x80000000, 0x3F3F48F1, 0xFFFFFFAC],
    [0x93BD04CF, 0x00000063, 0xC53D04CF, 0xBF3D04CF, 0xFFFFFFA9, 0xC53D04CF, 0x3F3D04CF, 0xFFFFFFA9],
    [0x658CDA14, 0xFFFFFF51, 0x0E0CDA14, 0x3F0CDA14, 0x0000004D, 0x8E0CDA14, 0xBF0CDA14, 0x0000004D],
    [0xF9EBDACC, 0xFFFFFFA9, 0xCE6BDACC, 0xBF6BDACC, 0x00000075, 0xCE6BDACC, 0x3F6BDACC, 0x00000075],
    [0x0BECD7B0, 0x00000055, 0x366CD7B0, 0x3F6CD7B0, 0xFFFFFF99, 0xB66CD7B0, 0xBF6CD7B0, 0xFFFFFF99],
];

#[test]
fn v_ldexp_and_v_frexp_f32_match_rdna2() {
    #[rustfmt::skip]
    let forms: [(&str, [u32; 2]); 6] = [
        ("v_ldexp_f32", vop3(0x362, 0, vgpr(1), vgpr(2), 0)),
        ("v_frexp_mant_f32", vop3(0x1C0, 0, vgpr(1), 0, 0)),
        ("v_frexp_exp_i32_f32", vop3(0x1BF, 0, vgpr(1), 0, 0)),
        ("v_ldexp_f32 -|a|", vop3_mod(0x362, 0, vgpr(1), vgpr(2), 0, 1, 1, 0, false)),
        ("v_frexp_mant_f32 -a", vop3_mod(0x1C0, 0, vgpr(1), 0, 0, 0, 1, 0, false)),
        ("v_frexp_exp_i32_f32 |a|", vop3_mod(0x1BF, 0, vgpr(1), 0, 0, 1, 0, 0, false)),
    ];
    let inputs: Vec<[u32; 4]> = EXP_RDNA2.iter().map(|r| [r[0], r[1], 0, 0]).collect();
    for (col, (what, w)) in forms.iter().enumerate() {
        let shader = build_valu_cs(w);
        run_cases(&shader, &inputs, |backend, i, _, got| {
            let row = EXP_RDNA2[i];
            let want = row[2 + col];
            assert_eq!(
                got, want,
                "{backend}: {what}({:#010x}, {:#010x}) = {got:#010x}, want {want:#010x}",
                row[0], row[1],
            );
        });
    }
    // The VOP1 forms.
    let mant = build_valu_cs(&[vop1(0x040, 0, vgpr(1))]);
    let exp = build_valu_cs(&[vop1(0x03F, 0, vgpr(1))]);
    for (col, shader) in [(3, &mant), (4, &exp)] {
        run_cases(shader, &inputs, |backend, i, _, got| {
            let want = EXP_RDNA2[i][col];
            assert_eq!(got, want, "{backend}: VOP1 column {col}, row {i}");
        });
    }
}

#[test]
fn v_sin_and_v_cos_f32_reduce_large_turns() {
    let sin_shader = build_valu_cs(&[vop1(0x035, 0, vgpr(1))]);
    let cos_shader = build_valu_cs(&[vop1(0x036, 0, vgpr(1))]);
    let f = f32::to_bits;
    let half_sqrt2 = std::f32::consts::FRAC_1_SQRT_2;

    let sin_cases: &[(f32, Option<f32>)] = &[
        (0.0, Some(0.0)),
        (0.25, Some(1.0)),
        (255.0, Some(0.0)),
        (255.25, Some(1.0)),
        (255.5, Some(0.0)),
        (-255.25, Some(-1.0)),
        (10_000.125, Some(half_sqrt2)),
        (f32::NAN, None),
        (f32::INFINITY, None),
        (f32::NEG_INFINITY, None),
    ];
    let sin_inputs: Vec<[u32; 4]> = sin_cases.iter().map(|&(x, _)| [f(x), 0, 0, 0]).collect();
    run_cases(&sin_shader, &sin_inputs, |backend, i, inp, got| {
        let expect = sin_cases[i].1;
        let got_f = f32::from_bits(got);
        match expect {
            Some(want) => assert!(
                (got_f - want).abs() < 1e-5,
                "{backend}: v_sin_f32({}) = {got_f}, want {want} (err = {})",
                f32::from_bits(inp[0]),
                (got_f - want).abs(),
            ),
            None => assert!(
                got_f.is_nan(),
                "{backend}: v_sin_f32({}) = {got_f}, want NaN",
                f32::from_bits(inp[0]),
            ),
        }
    });

    let cos_cases: &[(f32, Option<f32>)] = &[
        (0.0, Some(1.0)),
        (0.25, Some(0.0)),
        (255.0, Some(1.0)),
        (255.25, Some(0.0)),
        (255.5, Some(-1.0)),
        (-255.5, Some(-1.0)),
        (10_000.125, Some(half_sqrt2)),
        (f32::NAN, None),
        (f32::INFINITY, None),
        (f32::NEG_INFINITY, None),
    ];
    let cos_inputs: Vec<[u32; 4]> = cos_cases.iter().map(|&(x, _)| [f(x), 0, 0, 0]).collect();
    run_cases(&cos_shader, &cos_inputs, |backend, i, inp, got| {
        let expect = cos_cases[i].1;
        let got_f = f32::from_bits(got);
        match expect {
            Some(want) => assert!(
                (got_f - want).abs() < 1e-5,
                "{backend}: v_cos_f32({}) = {got_f}, want {want} (err = {})",
                f32::from_bits(inp[0]),
                (got_f - want).abs(),
            ),
            None => assert!(
                got_f.is_nan(),
                "{backend}: v_cos_f32({}) = {got_f}, want NaN",
                f32::from_bits(inp[0]),
            ),
        }
    });

    // Main's `trig_turns` preserves sin(-0.0) = -0.0 and produces exact +0.0 at
    // half-turns (sin) and quarter-turns (cos).
    let exact_sin: &[(u32, u32)] = &[
        (0x8000_0000, 0x8000_0000), // sin(-0.0) = -0.0
        (f(255.0), 0),              // sin(255.0) = +0.0
        (f(255.5), 0),              // sin(255.5) = +0.0
    ];
    let exact_sin_in: Vec<[u32; 4]> = exact_sin.iter().map(|&(x, _)| [x, 0, 0, 0]).collect();
    run_cases(&sin_shader, &exact_sin_in, |backend, i, inp, got| {
        let want = exact_sin[i].1;
        assert_eq!(
            got, want,
            "{backend}: v_sin_f32({:#010x}) = {got:#010x}, want {want:#010x}",
            inp[0],
        );
    });
    let exact_cos: &[(u32, u32)] = &[
        (f(0.25), 0),   // cos(0.25) = +0.0
        (f(255.25), 0), // cos(255.25) = +0.0
    ];
    let exact_cos_in: Vec<[u32; 4]> = exact_cos.iter().map(|&(x, _)| [x, 0, 0, 0]).collect();
    run_cases(&cos_shader, &exact_cos_in, |backend, i, inp, got| {
        let want = exact_cos[i].1;
        assert_eq!(
            got, want,
            "{backend}: v_cos_f32({:#010x}) = {got:#010x}, want {want:#010x}",
            inp[0],
        );
    });
}

/// RDNA2 ISA 12.8, opcode 12: nearest integer with ties towards +infinity.
/// The exact-sum cases were also measured on gfx1036 by Lyrnc:
/// https://github.com/Marvisak/VIctory/pull/605#issuecomment-7123302580
#[test]
fn v_cvt_rpi_i32_f32_rounds_without_an_intermediate_f32_sum() {
    let shader = build_valu_cs(&[vop1(0x00C, 0, vgpr(1))]);
    let cases: &[(u32, u32)] = &[
        (0x0000_0000, 0x0000_0000), // +0
        (0x8000_0000, 0x0000_0000), // -0
        (0x3EFF_FFFF, 0x0000_0000), // just below 0.5; f32(x + 0.5) rounds to 1
        (0x3F00_0000, 0x0000_0001), // 0.5
        (0x3F00_0001, 0x0000_0001), // just above 0.5
        (0xBEFF_FFFF, 0x0000_0000), // just above -0.5
        (0xBF00_0000, 0x0000_0000), // -0.5
        (0xBF00_0001, 0xFFFF_FFFF), // just below -0.5
        (0x3F80_0000, 0x0000_0001), // 1
        (0xBF80_0000, 0xFFFF_FFFF), // -1
        (0x3FC0_0000, 0x0000_0002), // 1.5
        (0xBFC0_0000, 0xFFFF_FFFF), // -1.5
        (0x4020_0000, 0x0000_0003), // 2.5
        (0xC020_0000, 0xFFFF_FFFE), // -2.5
        (0x4B00_0001, 0x0080_0001), // 2^23 + 1, already integral
        (0x4B00_0003, 0x0080_0003), // 2^23 + 3
        (0x4B7F_FFFF, 0x00FF_FFFF), // 2^24 - 1
        (0xCB00_0001, 0xFF7F_FFFF), // -(2^23 + 1)
        (0xCB7F_FFFF, 0xFF00_0001), // -(2^24 - 1)
        (0x4EFF_FFFF, 0x7FFF_FF80), // largest f32 below 2^31
        (0x4F00_0000, 0x7FFF_FFFF), // 2^31 saturates
        (0xCF00_0000, 0x8000_0000), // -2^31
        (0xCF00_0001, 0x8000_0000), // below -2^31 saturates
        (0x7F7F_FFFF, 0x7FFF_FFFF), // largest finite f32
        (0xFF7F_FFFF, 0x8000_0000), // smallest finite f32
        (0x7F80_0000, 0x7FFF_FFFF), // +infinity
        (0xFF80_0000, 0x8000_0000), // -infinity
    ];
    let inputs: Vec<[u32; 4]> = cases.iter().map(|&(x, _)| [x, 0, 0, 0]).collect();
    run_cases(&shader, &inputs, |backend, i, inp, got| {
        let want = cases[i].1;
        assert_eq!(
            got, want,
            "{backend}: v_cvt_rpi_i32_f32({:#010x}) = {got:#010x}, want {want:#010x}",
            inp[0],
        );
    });
}

#[test]
fn v_cvt_u16_and_i16_f16_saturate() {
    // v_mov_b32 v0, 0; v_cvt_u16_f16 / v_cvt_i16_f16 v0, v1 (VOP1 0x052 / 0x053).
    let cases: &[(u16, u16, u16)] = &[
        // (f16 input, u16 result, i16 result)
        (0x0000, 0, 0),          // 0
        (0x8000, 0, 0),          // -0
        (0x3E00, 1, 1),          // 1.5 -> 1 (toward zero)
        (0xBE00, 0, 0xFFFF),     // -1.5 -> 0 / -1
        (0x57D0, 125, 125),      // 125.0
        (0x7800, 32768, 32767),  // 32768 saturates i16
        (0x77FF, 32752, 32752),  // 32752, the largest f16 below 32768
        (0xF800, 0, 0x8000),     // -32768 fits i16
        (0xF801, 0, 0x8000),     // -32800 saturates i16
        (0x7BFF, 65504, 32767),  // max finite f16
        (0xFBFF, 0, 0x8000),     // -65504
        (0x7C00, 0xFFFF, 32767), // +inf
        (0xFC00, 0, 0x8000),     // -inf
        (0x7E00, 0, 0),          // NaN
        (0xFE00, 0, 0),          // -NaN
        (0x0001, 0, 0),          // smallest subnormal
    ];
    for (op, what, pick) in [
        (0x052u16, "v_cvt_u16_f16", 0usize),
        (0x053, "v_cvt_i16_f16", 1),
    ] {
        let shader = build_valu_cs(&[vop1(0x001, 0, 128), vop1(op, 0, vgpr(1))]);
        let inputs: Vec<[u32; 4]> = cases.iter().map(|c| [u32::from(c.0), 0, 0, 0]).collect();
        run_cases(&shader, &inputs, |backend, i, _, got| {
            let want = if pick == 0 { cases[i].1 } else { cases[i].2 };
            assert_eq!(
                got,
                u32::from(want),
                "{backend}: {what}({:#06x}) = {got:#010x}, want {want:#06x}",
                cases[i].0,
            );
        });
    }
}

#[test]
fn v_cvt_f16_u16_and_i16_widen_the_integer_first() {
    // v_mov_b32 v0, 0; v_cvt_f16_u16 / v_cvt_f16_i16 v0, v1 (VOP1 0x050 / 0x051).
    // Only integers f16 holds exactly: how the others round is the narrowing's
    // business, not this conversion's. `None`: the result depends on rounding.
    let cases: &[(u16, Option<u16>, Option<u16>)] = &[
        // (u16 / i16 input bits, f16 of the unsigned value, f16 of the signed value)
        (0x0000, Some(0x0000), Some(0x0000)), // 0
        (0x0001, Some(0x3C00), Some(0x3C00)), // 1.0
        (0x07FF, Some(0x67FF), Some(0x67FF)), // 2047, the last integer below 2048 that f16 holds
        (0x8000, Some(0x7800), Some(0xF800)), // 32768 / -32768
        (0xFC00, Some(0x7BE0), Some(0xE400)), // 64512 / -1024
        (0xFFFE, None, Some(0xC000)),         // 65534 does not fit f16 / -2
        (0xFFFF, None, Some(0xBC00)),         // 65535 does not fit f16 / -1
    ];
    for (op, what, pick) in [
        (0x050u16, "v_cvt_f16_u16", 0usize),
        (0x051, "v_cvt_f16_i16", 1),
    ] {
        let shader = build_valu_cs(&[vop1(0x001, 0, 128), vop1(op, 0, vgpr(1))]);
        let inputs: Vec<[u32; 4]> = cases.iter().map(|c| [u32::from(c.0), 0, 0, 0]).collect();
        run_cases(&shader, &inputs, |backend, i, _, got| {
            let want = if pick == 0 { cases[i].1 } else { cases[i].2 };
            let Some(want) = want else { return };
            assert_eq!(
                got,
                u32::from(want),
                "{backend}: {what}({:#06x}) = {got:#010x}, want {want:#06x}",
                cases[i].0,
            );
        });
    }
}

#[test]
fn v_sin_and_v_cos_f16_reduce_large_turns() {
    let sin_shader = build_valu_cs(&[vop1(0x060, 0, vgpr(1))]);
    let cos_shader = build_valu_cs(&[vop1(0x061, 0, vgpr(1))]);

    // Sanity-check the f16 bit encodings of large turns.
    assert_eq!(f16_to_f32(0x5BF8), 255.0);
    assert_eq!(f16_to_f32(0x5BFA), 255.25);
    assert_eq!(f16_to_f32(0x5BFC), 255.5);
    assert_eq!(f16_to_f32(0x7BFF), 65504.0);

    let sin_cases: &[(u16, Option<f32>)] = &[
        (0x5BF8, Some(0.0)),  // 255.0
        (0x5BFA, Some(1.0)),  // 255.25
        (0x5BFC, Some(0.0)),  // 255.5
        (0xDBFA, Some(-1.0)), // -255.25
        (0x7BFF, Some(0.0)),  // 65504.0 (largest finite f16, exact integer)
        (0x7E00, None),       // NaN
        (0x7C00, None),       // +inf
        (0xFC00, None),       // -inf
    ];
    let sin_inputs: Vec<[u32; 4]> = sin_cases
        .iter()
        .map(|&(x, _)| [u32::from(x), 0, 0, 0])
        .collect();
    run_cases(&sin_shader, &sin_inputs, |backend, i, inp, got| {
        let expect = sin_cases[i].1;
        let got_h = got as u16;
        match expect {
            Some(want) => {
                let got_f = f16_to_f32(got_h);
                assert!(
                    (got_f - want).abs() < 1e-3,
                    "{backend}: v_sin_f16({:#06x} = {}) = {got_f} ({got_h:#06x}), want {want}",
                    inp[0],
                    f16_to_f32(inp[0] as u16),
                );
            }
            None => assert!(
                is_f16_nan(got_h),
                "{backend}: v_sin_f16({:#06x}) = {got_h:#06x}, want NaN",
                inp[0],
            ),
        }
    });

    let cos_cases: &[(u16, Option<f32>)] = &[
        (0x5BF8, Some(1.0)),  // 255.0
        (0x5BFA, Some(0.0)),  // 255.25
        (0x5BFC, Some(-1.0)), // 255.5
        (0x7BFF, Some(1.0)),  // 65504.0 (largest finite f16, exact integer)
        (0x7E00, None),       // NaN
        (0x7C00, None),       // +inf
        (0xFC00, None),       // -inf
    ];
    let cos_inputs: Vec<[u32; 4]> = cos_cases
        .iter()
        .map(|&(x, _)| [u32::from(x), 0, 0, 0])
        .collect();
    run_cases(&cos_shader, &cos_inputs, |backend, i, inp, got| {
        let expect = cos_cases[i].1;
        let got_h = got as u16;
        match expect {
            Some(want) => {
                let got_f = f16_to_f32(got_h);
                assert!(
                    (got_f - want).abs() < 1e-3,
                    "{backend}: v_cos_f16({:#06x} = {}) = {got_f} ({got_h:#06x}), want {want}",
                    inp[0],
                    f16_to_f32(inp[0] as u16),
                );
            }
            None => assert!(
                is_f16_nan(got_h),
                "{backend}: v_cos_f16({:#06x}) = {got_h:#06x}, want NaN",
                inp[0],
            ),
        }
    });
}

/// A 32-bit literal in a signed 64-bit operand is sign-extended (an
/// unsigned one's is zero-extended): -100 compared with `v[1:2]`, and
/// shifted by `s_ashr_i64`.
#[test]
fn signed_64_bit_operands_sign_extend_their_literal() {
    const MINUS_100: u32 = -100_i32 as u32;
    let check = |name: &str, body: &[u32], cases: &[([u32; 4], u32)]| {
        let shader = build_valu_cs(body);
        let inputs: Vec<[u32; 4]> = cases.iter().map(|c| c.0).collect();
        run_cases(&shader, &inputs, |backend, i, inp, got| {
            let want = cases[i].1;
            assert_eq!(got, want, "{backend}: {name} {inp:x?}");
        });
    };
    // v_cmp_*_i64 s6, v[1:2], -100 (VOP3, literal src1), then
    // v_cndmask_b32 v0, 0, 1, s6.
    let compare = |op: u16| {
        let [a, b] = vop3(op, 6, vgpr(1), 255, 0);
        let [c, d] = vop3(0x101, 0, 0x80, 0x81, sgpr(6));
        [a, b, MINUS_100, c, d]
    };
    // An i64 as the two input dwords of `v[1:2]`.
    let pair = |n: i64| [n as u32, (n >> 32) as u32, 0, 0];
    let eq = [(pair(-100), 1), ([MINUS_100, 0, 0, 0], 0), (pair(0), 0)];
    check("v_cmp_eq_i64", &compare(0x0A2), &eq);
    let lt = [(pair(-200), 1), (pair(-50), 0), (pair(0), 0)];
    check("v_cmp_lt_i64", &compare(0x0A1), &lt);
    // s_ashr_i64 s[6:7], -100, 4; v_mov_b32 v0, s7: the high dword.
    let ashr = [sop2(0x23, 6, 255, 0x84), MINUS_100, vop1(0x001, 0, sgpr(7))];
    check("s_ashr_i64", &ashr, &[([0; 4], u32::MAX)]);
}

#[test]
fn bfe_signed_and_unsigned_match_rdna2() {
    // v_bfe_i32 v0, v1, v2, v3 (VOP3 opcode 0x149)
    let v_signed = build_valu_cs(&vop3(0x149, 0, vgpr(1), vgpr(2), vgpr(3)));
    // v_bfe_u32 v0, v1, v2, v3 (VOP3 opcode 0x148)
    let v_unsigned = build_valu_cs(&vop3(0x148, 0, vgpr(1), vgpr(2), vgpr(3)));
    // s_bfe_i32 s6, s0, s1 (SOP2 opcode 0x28: s1 = off[4:0] | width[22:16]); v_mov_b32 v0, s6
    let s_signed = build_valu_cs(&[sop2(0x28, 6, 0, 1), vop1(0x001, 0, sgpr(6))]);

    let signed_cases: &[([u32; 4], u32)] = &[
        // Field crosses bit 31: extends from bit 31.
        ([0xd2f9_0159, 28, 16, 0], 0xffff_fffd),
        ([0x8000_0000, 31, 4, 0], 0xffff_ffff),
        ([0x7000_0000, 28, 8, 0], 0x0000_0007),
        // Normal fields inside 32 bits.
        ([0x0000_0080, 4, 4, 0], 0xffff_fff8),
        ([0x0000_0070, 4, 4, 0], 0x0000_0007),
        // Edge widths: 0 yields 0; v_bfe masks width to 5 bits (32 -> 0),
        // while 31 extracts all remaining bits from offset 4.
        ([0xffff_ffff, 4, 0, 0], 0),
        ([0x8000_0000, 4, 31, 0], 0xf800_0000),
    ];
    let v_in: Vec<[u32; 4]> = signed_cases.iter().map(|c| c.0).collect();
    run_cases(&v_signed, &v_in, |backend, i, inp, got| {
        let want = signed_cases[i].1;
        assert_eq!(
            got, want,
            "{backend}: v_bfe_i32({:#010x}, {}, {}) = {got:#010x}, want {want:#010x}",
            inp[0], inp[1], inp[2],
        );
    });
    // v_bfe_i32 width is 5-bit (src2[4:0]), so width=32 wraps to 0.
    run_cases(
        &v_signed,
        &[[0x8000_0000, 4, 32, 0]],
        |backend, _, _, got| {
            assert_eq!(got, 0, "{backend}: v_bfe_i32 width 32 should mask to 0");
        },
    );

    // s_bfe_i32 width is 7-bit (src1[22:16]), so width=32 keeps all 32 bits.
    let mut s_cases = signed_cases.to_vec();
    s_cases.push(([0x8000_0000, 4, 32, 0], 0xf800_0000));
    let s_in: Vec<[u32; 4]> = s_cases
        .iter()
        .map(|&(inp, _)| [inp[0], (inp[1] & 31) | ((inp[2] & 0x7F) << 16), 0, 0])
        .collect();
    run_cases(&s_signed, &s_in, |backend, i, inp, got| {
        let want = s_cases[i].1;
        assert_eq!(
            got, want,
            "{backend}: s_bfe_i32({:#010x}, {:#010x}) = {got:#010x}, want {want:#010x}",
            inp[0], inp[1],
        );
    });

    let unsigned_cases: &[([u32; 4], u32)] = &[
        ([0xd2f9_0159, 28, 16, 0], 0x0000_000d),
        ([0x8000_0000, 31, 4, 0], 0x0000_0001),
        ([0xffff_ffff, 4, 0, 0], 0),
        ([0x8000_0000, 4, 31, 0], 0x0800_0000),
    ];
    let u_in: Vec<[u32; 4]> = unsigned_cases.iter().map(|c| c.0).collect();
    run_cases(&v_unsigned, &u_in, |backend, i, inp, got| {
        let want = unsigned_cases[i].1;
        assert_eq!(
            got, want,
            "{backend}: v_bfe_u32({:#010x}, {}, {}) = {got:#010x}, want {want:#010x}",
            inp[0], inp[1], inp[2],
        );
    });
}

/// Measured on an RDNA2 GPU (gfx1036, hw-oracle): src0, src1, src2, then
/// v_mul_hi_u32_u24, v_mul_hi_i32_i24, v_sad_u8, v_sad_hi_u8, v_sad_u16,
/// v_sad_u32, v_msad_u8, v_lerp_u8, v_mad_u32_u16, v_mad_i32_i16, the same
/// two with op_sel src0 high (u16) and src1 high (i16), v_add_nc_i32,
/// v_sub_nc_i32, and both with clamp.
#[rustfmt::skip]
const INT_RDNA2: [[u32; 19]; 42] = [
    [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x00000001, 0x00000001, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000001, 0x00000001, 0x00000001, 0x00000000, 0x00000000, 0x00000002, 0x00000000, 0x00000002, 0x00000000],
    [0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0x0000FFFF, 0x00000000, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFE0000, 0x00000000, 0xFFFE0000, 0x00000000, 0xFFFFFFFE, 0x00000000, 0xFFFFFFFE, 0x00000000],
    [0x00FFFFFF, 0x00FFFFFF, 0x00000005, 0x0000FFFF, 0x00000000, 0x00000005, 0x00000005, 0x00000005, 0x00000005, 0x00000005, 0x00FFFFFF, 0xFFFE0006, 0x00000006, 0x00FEFF06, 0xFFFFFF06, 0x01FFFFFE, 0x00000000, 0x01FFFFFE, 0x00000000],
    [0x00800000, 0x00800000, 0x00000000, 0x00004000, 0x00004000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00800000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x01000000, 0x00000000, 0x01000000, 0x00000000],
    [0xFF7FFFFF, 0x00FFFFFF, 0x00000001, 0x00007FFF, 0xFFFFFFFF, 0x00000180, 0x017F0001, 0x0000FE81, 0xFE800001, 0x00000081, 0x7FBFFFFF, 0xFFFE0002, 0x00000002, 0xFF7E0082, 0xFFFFFF02, 0x007FFFFE, 0xFE800000, 0x007FFFFE, 0xFE800000],
    [0x12345678, 0x9ABCDEF0, 0x11111111, 0x0000269D, 0xFFFFF246, 0x11111321, 0x13211111, 0x11122211, 0x99999989, 0x11111321, 0x56789AB4, 0x5C5E3191, 0x05E63191, 0x20EB39D1, 0xEEDCC131, 0xACF13568, 0x77777788, 0xACF13568, 0x77777788],
    [0x80000000, 0x00000001, 0x00000000, 0x00000000, 0x00000000, 0x00000081, 0x00810000, 0x00008001, 0x7FFFFFFF, 0x00000001, 0x40000000, 0x00000000, 0x00000000, 0x00008000, 0x00000000, 0x80000001, 0x7FFFFFFF, 0x80000001, 0x80000000],
    [0x7FFFFFFF, 0x00000001, 0x00000000, 0x00000000, 0xFFFFFFFF, 0x0000037B, 0x037B0000, 0x00017FFD, 0x7FFFFFFE, 0x000000FE, 0x3F7F7F80, 0x0000FFFF, 0xFFFFFFFF, 0x00007FFF, 0x00000000, 0x80000000, 0x7FFFFFFE, 0x7FFFFFFF, 0x7FFFFFFE],
    [0x80000000, 0x80000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x80000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x80000000, 0x00000000],
    [0x7FFFFFFF, 0x80000000, 0x00000000, 0x00000000, 0x00000000, 0x000002FE, 0x02FE0000, 0x00010000, 0x00000001, 0x00000001, 0x7F7F7F7F, 0x00000000, 0x00000000, 0x00000000, 0x00008000, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0x7FFFFFFF],
    [0x00FF00FF, 0xFF00FF00, 0x00010001, 0x000000FE, 0xFFFFFFFF, 0x000103FD, 0x03FD0001, 0x0002FC03, 0xFE02FE02, 0x000101FF, 0x7F807F80, 0x00FF0101, 0x00000101, 0x00FF0101, 0x00000101, 0xFFFFFFFF, 0x01FE01FF, 0xFFFFFFFF, 0x01FE01FF],
    [0x01020304, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x0000000A, 0x000A0000, 0x00000406, 0x01020304, 0x00000000, 0x00010102, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x01020304, 0x01020304, 0x01020304, 0x01020304],
    [0x01020304, 0x04030201, 0xFFFFFFF0, 0x00000006, 0x00000006, 0xFFFFFFF8, 0x0007FFF0, 0x000003F4, 0x0300FEED, 0xFFFFFFF8, 0x03030302, 0x00060AF4, 0x00060AF4, 0x000204F2, 0x000C18FC, 0x05050505, 0xFCFF0103, 0x05050505, 0xFCFF0103],
    [0xFF00FF00, 0x01000100, 0x01010101, 0x00000000, 0x00000000, 0x010102FD, 0x02FD0101, 0x0102FD01, 0xFF01FF01, 0x010102FD, 0x80008000, 0x02000101, 0x01000101, 0x02000101, 0x01000101, 0x00010000, 0xFE00FE00, 0x00010000, 0xFE00FE00],
    [0x80808080, 0x7F7F7F7F, 0x00010001, 0x00003FFF, 0xFFFFC080, 0x00010005, 0x00050001, 0x00010203, 0x01020102, 0x00010005, 0x7F807F80, 0x40003F81, 0xC0813F81, 0x40003F81, 0xC0813F81, 0xFFFFFFFF, 0x01010101, 0xFFFFFFFF, 0x80000000],
    [0x0000FFFF, 0x0000FFFF, 0xFFFFFFFF, 0x00000000, 0x00000000, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0x0000FFFF, 0xFFFE0000, 0x00000000, 0xFFFFFFFF, 0xFFFFFFFF, 0x0001FFFE, 0x00000000, 0x0001FFFE, 0x00000000],
    [0xFFFF8000, 0x00008000, 0x7FFFFFFF, 0x0000007F, 0xFFFFFFFF, 0x800001FD, 0x81FDFFFF, 0x8000FFFE, 0x7FFEFFFF, 0x7FFFFFFF, 0x80808000, 0xBFFFFFFF, 0xBFFFFFFF, 0xFFFF7FFF, 0x7FFFFFFF, 0x00000000, 0xFFFF0000, 0x00000000, 0xFFFF0000],
    [0x80007FFF, 0x7FFF8000, 0x80000000, 0x0000007F, 0xFFFFFFFF, 0x80000200, 0x82000000, 0x80000002, 0x8000FFFF, 0x80000101, 0x7F7F7F7F, 0xBFFF8000, 0x40008000, 0xC0000000, 0xBFFF0001, 0xFFFFFFFF, 0x0000FFFF, 0xFFFFFFFF, 0x80000000],
    [0xDEADBEEF, 0xCAFEBABE, 0x0BADF00D, 0x0000ACE2, 0x00000068, 0x0BADF0A7, 0x0C47F00D, 0x0BAE07ED, 0x1F5CF43E, 0x0BADF0A7, 0xD4D6BCD7, 0x96F54B6F, 0x1D484B6F, 0xAE1CE673, 0x1926F72F, 0xA9AC79AD, 0x13AF0431, 0xA9AC79AD, 0x13AF0431],
    [0x00000001, 0xFFFFFFFF, 0x00000002, 0x00000000, 0xFFFFFFFF, 0x000003FD, 0x03FB0002, 0x0001FFFF, 0x00000000, 0x000003FD, 0x7F7F7F80, 0x00010001, 0x00000001, 0x00000002, 0x00000001, 0x00000000, 0x00000002, 0x00000000, 0x00000002],
    [0xFFFFFFFE, 0x00000001, 0xFFFFFFFD, 0x00000000, 0xFFFFFFFF, 0x000003F7, 0x03F9FFFD, 0x0001FFF9, 0xFFFFFFFA, 0x000000FA, 0x80808080, 0x0000FFFB, 0xFFFFFFFB, 0x0000FFFC, 0xFFFFFFFD, 0xFFFFFFFF, 0xFFFFFFFD, 0xFFFFFFFF, 0xFFFFFFFD],
    [0x73CF256D, 0xDDA1494C, 0x8F4D3E27, 0x00008281, 0x00001213, 0x8F4D3F04, 0x902A3E27, 0x8F4DCBD8, 0xF91F6206, 0x8F4D3F04, 0xA8B8375D, 0x9A046F83, 0x9A046F83, 0xB075A69B, 0x8A46E0B4, 0x51706EB9, 0x962DDC21, 0x51706EB9, 0x7FFFFFFF],
    [0xDB5B5FAB, 0xEC99108D, 0xC7FDE805, 0x000036A2, 0xFFFFDB42, 0xC7FDE8C1, 0xC8B9E805, 0xC7FE4861, 0xD93B98E7, 0xC7FDE8C1, 0xE47A379C, 0xCE2D4934, 0xCE2D4934, 0xD62C6924, 0xC0BDB938, 0xC7F47038, 0xEEC24F1E, 0xC7F47038, 0xEEC24F1E],
    [0x7734D7C1, 0x73AB4876, 0x8201E2BD, 0x0000235B, 0xFFFFEE83, 0x8201E412, 0x8356E2BD, 0x82027591, 0x858B7208, 0x8201E412, 0x75708F9C, 0xBF139DB3, 0x769D9DB3, 0xA3BF74B5, 0x6FD2B3A8, 0xEAE02037, 0x03898F4B, 0x7FFFFFFF, 0x03898F4B],
    [0xDAE44550, 0x965EDA32, 0x309D6B79, 0x00005494, 0xFFFFF5B9, 0x309D6CF6, 0x321A6B79, 0x309E44E1, 0x7522D697, 0x309D6CF6, 0xB8A19041, 0x6BB11519, 0x26611519, 0xEB2E5401, 0x1403BED9, 0x71431F82, 0x44856B1E, 0x80000000, 0x44856B1E],
    [0x2F45E678, 0xCDCC6929, 0x830C71C2, 0x000037D0, 0xFFFFF1E9, 0x830C73B3, 0x84FD71C2, 0x830D8D98, 0x2192F473, 0x830C73B3, 0x7E88A850, 0xE1B892FA, 0x788F92FA, 0x967750CF, 0x880E3162, 0xFD124FA1, 0x61797D4F, 0xFD124FA1, 0x61797D4F],
    [0x79CB9E86, 0xA13FFE79, 0x9D2C67ED, 0x000032E6, 0xFFFFF2E7, 0x9D2C690E, 0x9E4D67ED, 0x9D2CEF54, 0xC4A0C7E0, 0x9D2C690E, 0x8D85CE80, 0x3AC04943, 0x9DC14943, 0x163D62E0, 0xC140B0E7, 0x1B0B9CFF, 0xD88BA00D, 0x1B0B9CFF, 0x7FFFFFFF],
    [0xCB008853, 0x2FA91425, 0x18187993, 0x0000005A, 0xFFFFFFD1, 0x18187B7A, 0x19FF7993, 0x18198918, 0xB36FEDC1, 0x18187B7A, 0x7D544E3C, 0x22D2A992, 0x0EADA992, 0x2811D093, 0x01D0B55E, 0xFAA99C78, 0x9B57742E, 0xFAA99C78, 0x9B57742E],
    [0x7253EDC6, 0x4DABB481, 0x244CAF9C, 0x0000384B, 0xFFFFE45D, 0x244CB097, 0x2547AF9C, 0x244D0D89, 0x48F4E8E1, 0x244CB097, 0x5F7FD1A3, 0xCBF3B862, 0x29ACB862, 0x74E8A76F, 0x1EC510DE, 0xBFFFA247, 0x24A83945, 0x7FFFFFFF, 0x24A83945],
    [0x17362F25, 0x89E7D15F, 0xCF44DD3F, 0x00003110, 0xFFFFFAE1, 0xCF44DF3E, 0xD143DD3F, 0xCF45F22A, 0x41F67F79, 0xCF44DF3E, 0x508E8042, 0xF5D390FA, 0xC6AE90FA, 0xE2409049, 0xB98534A2, 0xA11E0084, 0x8D4E5DC6, 0xA11E0084, 0x7FFFFFFF],
    [0xE3EFF9C0, 0xB1852F27, 0xA26B7F62, 0x00007CD8, 0x000007B0, 0xA26B8161, 0xA46A7F62, 0xA26C7C65, 0xD4D649FB, 0xA26B8161, 0xCABA9473, 0xD06BCBA2, 0xA144CBA2, 0xCC6719CB, 0xA4560022, 0x957528E7, 0x326ACA99, 0x957528E7, 0x326ACA99],
    [0x0AB8AB67, 0x986E86CB, 0xFB710734, 0x00004FBA, 0xFFFFE134, 0xFB710895, 0xFCD20734, 0xFB71B986, 0x8926E298, 0xFB710895, 0x51939999, 0x55B0DBE1, 0x237EDBE1, 0x0115D71C, 0x1DAAD576, 0xA3273232, 0x724A249C, 0xA3273232, 0x724A249C],
    [0x656ABD72, 0xF6FA5DB8, 0x73F778AA, 0x00006864, 0xFFFFFDA6, 0x73F77A71, 0x75BE78AA, 0x73F869F4, 0x058718F0, 0x73F77A71, 0xAEB28D95, 0xB9520C9A, 0x5B9A0C9A, 0x9917DEDA, 0x765005FE, 0x5C651B2A, 0x6E705FBA, 0x5C651B2A, 0x6E705FBA],
    [0xA7677796, 0xBD299753, 0x9D95847E, 0x000010CF, 0x000010CF, 0x9D958535, 0x9E4C847E, 0x9D95B9FD, 0xB357A43B, 0x9D958535, 0xB2488774, 0xE445C420, 0x6CAFC420, 0x00898BE3, 0x7E5C6984, 0x64910EE9, 0xEA3DE043, 0x80000000, 0xEA3DE043],
    [0xA66B0D38, 0x28518867, 0x9F8558A6, 0x00002218, 0x00002218, 0x9F8559E8, 0xA0C758A6, 0x9F8651EF, 0x1D9EDD77, 0x9F8559E8, 0x675E4A4F, 0xA6906A2E, 0x99586A2E, 0xF83125B3, 0xA19A475E, 0xCEBC959F, 0x7E1984D1, 0xCEBC959F, 0x80000000],
    [0x03D71684, 0xD4EA65D0, 0x8743FEB6, 0x0000C4F0, 0x00000373, 0x87440035, 0x88C2FEB6, 0x87451F15, 0x58574E02, 0x87440035, 0x6CE13DAA, 0x90385DF6, 0x90385DF6, 0x88CAF066, 0x8379E35E, 0xD8C17C54, 0x2EECB0B4, 0xD8C17C54, 0x2EECB0B4],
    [0x102B938B, 0x0F3EBDD3, 0x09208A65, 0x00000AAE, 0x00000AAE, 0x09208AEB, 0x09A68A65, 0x0920B59A, 0x0A0D601D, 0x09208AEB, 0x1034A8AF, 0x7687C4F6, 0x2529C4F6, 0x151D9CD6, 0x02AB6B0F, 0x1F6A515E, 0x00ECD5B8, 0x1F6A515E, 0x00ECD5B8],
    [0x30B17D0B, 0xE12B2B8F, 0x3DEFFA38, 0x00001DEE, 0xFFFFF2C2, 0x3DEFFC45, 0x3FFCFA38, 0x3DF0FC2E, 0xEE69A8BC, 0x3DEFFC45, 0x896E544D, 0x5336AC5D, 0x5336AC5D, 0x4638E817, 0x2EE0A611, 0x11DCA89A, 0x4F86517C, 0x11DCA89A, 0x4F86517C],
    [0x99809225, 0x07B37E14, 0xC7321CC0, 0x00005A25, 0x00002615, 0xC7321DAA, 0xC81C1CC0, 0xC732C29E, 0x58FF30D1, 0xC7321DAA, 0x5099881C, 0x0F2BBDA4, 0x9117BDA4, 0x12CB1AC0, 0xC3E44F9F, 0xA1341039, 0x91CD1411, 0xA1341039, 0x91CD1411],
    [0x76C468AE, 0x5387F613, 0x70C6A5B8, 0x0000684F, 0x00001BF1, 0x70C6A741, 0x724FA5B8, 0x70C7565A, 0x94031853, 0x70C6A741, 0x64A5AF60, 0xD5659EA2, 0x6CB79EA2, 0xE2EFCE44, 0x92EE437A, 0xCA4C5EC1, 0x233C729B, 0x7FFFFFFF, 0x233C729B],
    [0x97491E23, 0xD7A94DED, 0x320094EA, 0x0000305B, 0xFFFFE73D, 0x32009683, 0x339994EA, 0x32010514, 0x7260C4B4, 0x32009683, 0xB7793588, 0x3B2D0251, 0x3B2D0251, 0x600D987F, 0x2D40DF05, 0x6EF26C10, 0xBF9FD036, 0x80000000, 0xBF9FD036],
];

#[test]
fn integer_vop3_instructions_match_rdna2() {
    let op_sel = |w: [u32; 2], bits: u32| [w[0] | bits << 11, w[1]];
    let three = |op| vop3(op, 0, vgpr(1), vgpr(2), vgpr(3));
    let two = |op| vop3(op, 0, vgpr(1), vgpr(2), 0);
    let clamped = |op| vop3_mod(op, 0, vgpr(1), vgpr(2), 0, 0, 0, 0, true);
    let forms: [(&str, [u32; 2]); 16] = [
        ("v_mul_hi_u32_u24", two(0x10C)),
        ("v_mul_hi_i32_i24", two(0x10A)),
        ("v_sad_u8", three(0x15A)),
        ("v_sad_hi_u8", three(0x15B)),
        ("v_sad_u16", three(0x15C)),
        ("v_sad_u32", three(0x15D)),
        ("v_msad_u8", three(0x171)),
        ("v_lerp_u8", three(0x14D)),
        ("v_mad_u32_u16", three(0x373)),
        ("v_mad_i32_i16", three(0x375)),
        ("v_mad_u32_u16 op_sel:[1,0]", op_sel(three(0x373), 1)),
        ("v_mad_i32_i16 op_sel:[0,1]", op_sel(three(0x375), 2)),
        ("v_add_nc_i32", two(0x37F)),
        ("v_sub_nc_i32", two(0x376)),
        ("v_add_nc_i32 clamp", clamped(0x37F)),
        ("v_sub_nc_i32 clamp", clamped(0x376)),
    ];
    let inputs: Vec<[u32; 4]> = INT_RDNA2.iter().map(|r| [r[0], r[1], r[2], 0]).collect();
    for (col, (what, w)) in forms.iter().enumerate() {
        let shader = build_valu_cs(w);
        run_cases(&shader, &inputs, |backend, i, _, got| {
            let row = INT_RDNA2[i];
            let want = row[3 + col];
            assert_eq!(
                got, want,
                "{backend}: {what}({:#010x}, {:#010x}, {:#010x}) = {got:#010x}, want {want:#010x}",
                row[0], row[1], row[2],
            );
        });
    }
}

#[test]
fn f16_omod_applies_before_clamp() {
    // VOP3 v_add_f16 (0x132 = 0x100 + VOP2 0x32): v0 = (v1 + v2) * omod [clamp]
    let mul2 = build_valu_cs(&vop3_mod(0x132, 0, vgpr(1), vgpr(2), 0, 0, 0, 1, false));
    let mul4 = build_valu_cs(&vop3_mod(0x132, 0, vgpr(1), vgpr(2), 0, 0, 0, 2, false));
    let div2 = build_valu_cs(&vop3_mod(0x132, 0, vgpr(1), vgpr(2), 0, 0, 0, 3, false));
    let div2_clamp = build_valu_cs(&vop3_mod(0x132, 0, vgpr(1), vgpr(2), 0, 0, 0, 3, true));

    // f16 constants: 0.25=0x3400, 0.5=0x3800, 0.75=0x3A00, 1.0=0x3C00, 1.5=0x3E00, 2.0=0x4000, -0.5=0xB800
    run_cases(
        &mul2,
        &[[0x3400, 0x3800, 0, 0]], // (0.25 + 0.5) * 2 = 1.5 (0x3E00)
        |backend, _, _, got| {
            assert_eq!(got as u16, 0x3E00, "{backend}: v_add_f16 mul:2");
        },
    );
    run_cases(
        &mul4,
        &[[0x3400, 0x3400, 0, 0]], // (0.25 + 0.25) * 4 = 2.0 (0x4000)
        |backend, _, _, got| {
            assert_eq!(got as u16, 0x4000, "{backend}: v_add_f16 mul:4");
        },
    );
    run_cases(
        &div2,
        &[[0x3E00, 0x3E00, 0, 0]], // (1.5 + 1.5) / 2 = 1.5 (0x3E00)
        |backend, _, _, got| {
            assert_eq!(got as u16, 0x3E00, "{backend}: v_add_f16 div:2");
        },
    );
    // Ordering check: (0.75 + 0.75) = 1.5; div:2 before clamp gives 0.75 (0x3A00),
    // whereas clamp before div:2 would give 0.5 (0x3800).
    let clamp_cases: &[(u16, u16, u16)] = &[
        (0x3A00, 0x3A00, 0x3A00), // (0.75 + 0.75) / 2 = 0.75 -> 0.75
        (0x3E00, 0x3E00, 0x3C00), // (1.5 + 1.5) / 2 = 1.5 -> clamped to 1.0
        (0xB800, 0xB800, 0x0000), // (-0.5 + -0.5) / 2 = -0.5 -> clamped to 0.0
    ];
    let inputs: Vec<[u32; 4]> = clamp_cases
        .iter()
        .map(|&(a, b, _)| [u32::from(a), u32::from(b), 0, 0])
        .collect();
    run_cases(&div2_clamp, &inputs, |backend, i, _, got| {
        let want = clamp_cases[i].2;
        assert_eq!(
            got as u16, want,
            "{backend}: v_add_f16 div:2 clamp case {i}: got {:#06x}, want {want:#06x}",
            got as u16,
        );
    });
}

/// Measured on an RDNA2 GPU (gfx1036, hw-oracle): src0, src1, src2, then
/// v_mad_u16, v_mad_i16, v_add_nc_i16, v_sub_nc_i16, both with clamp,
/// v_min3/v_max3/v_med3 _i16 and _u16, and v_mad_u16 op_sel:[1,0,1],
/// v_med3_i16 op_sel:[0,1,1], v_add_nc_i16 op_sel:[1,1] clamp,
/// v_max3_u16 op_sel:[1,1,1].
#[rustfmt::skip]
const INT16_RDNA2: [[u32; 19]; 40] = [
    [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x00000001, 0x00000002, 0x00000003, 0x00000005, 0x00000005, 0x00000003, 0x0000FFFF, 0x00000003, 0x0000FFFF, 0x00000001, 0x00000001, 0x00000003, 0x00000003, 0x00000002, 0x00000002, 0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x0000FFFF, 0x0000FFFF, 0x0000FFFF, 0x00000000, 0x00000000, 0x0000FFFE, 0x00000000, 0x0000FFFE, 0x00000000, 0x0000FFFF, 0x0000FFFF, 0x0000FFFF, 0x0000FFFF, 0x0000FFFF, 0x0000FFFF, 0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x00007FFF, 0x00000001, 0x00000000, 0x00007FFF, 0x00007FFF, 0x00008000, 0x00007FFE, 0x00007FFF, 0x00007FFE, 0x00000000, 0x00000000, 0x00007FFF, 0x00007FFF, 0x00000001, 0x00000001, 0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x00008000, 0x00000001, 0x00000000, 0x00008000, 0x00008000, 0x00008001, 0x00007FFF, 0x00008001, 0x00008000, 0x00008000, 0x00000000, 0x00000001, 0x00008000, 0x00000000, 0x00000001, 0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x00008000, 0x00008000, 0x00007FFF, 0x00007FFF, 0x00007FFF, 0x00000000, 0x00000000, 0x00008000, 0x00000000, 0x00008000, 0x00007FFF, 0x00007FFF, 0x00008000, 0x00008000, 0x00008000, 0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x00007FFF, 0x00008000, 0x00000001, 0x00008001, 0x00008001, 0x0000FFFF, 0x0000FFFF, 0x0000FFFF, 0x00007FFF, 0x00008000, 0x00000001, 0x00007FFF, 0x00008000, 0x00000001, 0x00007FFF, 0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x00007FFF, 0x00007FFF, 0x00008000, 0x00008001, 0x00008001, 0x0000FFFE, 0x00000000, 0x00007FFF, 0x00000000, 0x00008000, 0x00007FFF, 0x00007FFF, 0x00008000, 0x00007FFF, 0x00007FFF, 0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x12345678, 0x9ABCDEF0, 0x0FEDCBA9, 0x0000EC29, 0x0000EC29, 0x00003568, 0x00007788, 0x00003568, 0x00007788, 0x0000CBA9, 0x00005678, 0x00005678, 0x0000DEF0, 0x0000DEF0, 0x0000CBA9, 0x000038AD, 0x00000FED, 0x0000ACF0, 0x00009ABC],
    [0xFFFF0001, 0x0001FFFF, 0x80007FFF, 0x00007FFE, 0x00007FFE, 0x00000000, 0x00000002, 0x00000000, 0x00000002, 0x0000FFFF, 0x00000001, 0x00007FFF, 0x0000FFFF, 0x00000001, 0x00007FFF, 0x00008001, 0x00000001, 0x00000000, 0x0000FFFF],
    [0x80000005, 0x7FFF0003, 0xFFFF0004, 0x00000013, 0x00000013, 0x00000008, 0x00000002, 0x00000008, 0x00000002, 0x00000003, 0x00000003, 0x00000005, 0x00000005, 0x00000004, 0x00000004, 0x00007FFF, 0x00000005, 0x0000FFFF, 0x0000FFFF],
    [0x000000FF, 0x0000FF00, 0x00000F0F, 0x0000100F, 0x0000100F, 0x0000FFFF, 0x000001FF, 0x0000FFFF, 0x000001FF, 0x0000FF00, 0x000000FF, 0x00000F0F, 0x0000FF00, 0x000000FF, 0x00000F0F, 0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x7FFF8000, 0x80007FFF, 0x00010001, 0x00008001, 0x00008001, 0x0000FFFF, 0x00000001, 0x0000FFFF, 0x00008000, 0x00008000, 0x00000001, 0x00007FFF, 0x00008000, 0x00000001, 0x00007FFF, 0x00000002, 0x00008000, 0x0000FFFF, 0x00008000],
    [0xFFFE0002, 0x0003FFFD, 0x7FFE8001, 0x00007FFB, 0x00007FFB, 0x0000FFFF, 0x00000005, 0x0000FFFF, 0x00000005, 0x00008001, 0x00000002, 0x00000002, 0x0000FFFD, 0x0000FFFD, 0x00008001, 0x00008004, 0x00000003, 0x00000001, 0x0000FFFE],
    [0x00001234, 0x00005678, 0x00009ABC, 0x00009B1C, 0x00009B1C, 0x000068AC, 0x0000BBBC, 0x000068AC, 0x0000BBBC, 0x00009ABC, 0x00001234, 0x00005678, 0x00009ABC, 0x00001234, 0x00005678, 0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x00008001, 0x00007FFE, 0x00008000, 0x0000FFFE, 0x0000FFFE, 0x0000FFFF, 0x00000003, 0x0000FFFF, 0x00008000, 0x00008000, 0x00007FFE, 0x00007FFE, 0x00008001, 0x00008001, 0x00008000, 0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x9F767C45, 0x4164D839, 0xBDE5C099, 0x0000A3F6, 0x0000A3F6, 0x0000547E, 0x0000A40C, 0x0000547E, 0x00007FFF, 0x0000C099, 0x00007C45, 0x00007C45, 0x0000D839, 0x0000D839, 0x0000C099, 0x0000CF2B, 0x00004164, 0x0000E0DA, 0x0000BDE5],
    [0x5BC8FBBC, 0xCB91CE37, 0xB0C11FDE, 0x00007D42, 0x00007D42, 0x0000C9F3, 0x00002D85, 0x0000C9F3, 0x00002D85, 0x0000CE37, 0x00001FDE, 0x00001FDE, 0x0000FBBC, 0x0000FBBC, 0x0000CE37, 0x000058B9, 0x0000CB91, 0x00002759, 0x0000CB91],
    [0xF1446BEA, 0xD76D4330, 0xBD69FE29, 0x00007809, 0x00007809, 0x0000AF1A, 0x000028BA, 0x00007FFF, 0x000028BA, 0x0000FE29, 0x00004330, 0x00006BEA, 0x0000FE29, 0x00004330, 0x00006BEA, 0x0000C629, 0x0000D76D, 0x0000C8B1, 0x0000F144],
    [0xA6EB8C9E, 0xEC1D7DA0, 0x87B0B125, 0x0000B9E5, 0x0000B9E5, 0x00000A3E, 0x00000EFE, 0x00000A3E, 0x00008000, 0x00008C9E, 0x00007DA0, 0x00007DA0, 0x0000B125, 0x0000B125, 0x00008C9E, 0x00009990, 0x00008C9E, 0x00009308, 0x0000EC1D],
    [0x076CE2EF, 0xD7210DFF, 0x77330BDB, 0x00003AEC, 0x00003AEC, 0x0000F0EE, 0x0000D4F0, 0x0000F0EE, 0x0000D4F0, 0x0000E2EF, 0x00000BDB, 0x00000DFF, 0x0000E2EF, 0x00000BDB, 0x00000DFF, 0x000057C7, 0x0000E2EF, 0x0000DE8D, 0x0000D721],
    [0xC6A53877, 0xF17FD374, 0x3FC1EA36, 0x00009522, 0x00009522, 0x00000BEB, 0x00006503, 0x00000BEB, 0x00006503, 0x0000D374, 0x00003877, 0x00003877, 0x0000EA36, 0x0000EA36, 0x0000D374, 0x00004185, 0x00003877, 0x0000B824, 0x0000F17F],
    [0xA6233255, 0x0D464138, 0xE6A16A3B, 0x000001D3, 0x000001D3, 0x0000738D, 0x0000F11D, 0x0000738D, 0x0000F11D, 0x00003255, 0x00003255, 0x00006A3B, 0x00006A3B, 0x00004138, 0x00004138, 0x00002149, 0x00000D46, 0x0000B369, 0x0000E6A1],
    [0x2827688D, 0x1CFB10F6, 0x5F2DD97F, 0x000020FD, 0x000020FD, 0x00007983, 0x00005797, 0x00007983, 0x00005797, 0x0000D97F, 0x000010F6, 0x0000688D, 0x0000D97F, 0x000010F6, 0x0000688D, 0x000064A7, 0x00005F2D, 0x00004522, 0x00005F2D],
    [0x7814E8A2, 0xDE527100, 0x3F1F65A8, 0x0000E7A8, 0x0000E7A8, 0x000059A2, 0x000077A2, 0x000059A2, 0x00008000, 0x0000E8A2, 0x000065A8, 0x00007100, 0x0000E8A2, 0x000065A8, 0x00007100, 0x0000131F, 0x0000E8A2, 0x00005666, 0x0000DE52],
    [0x617959CE, 0x8B33E968, 0x1A1AFE87, 0x0000F837, 0x0000F837, 0x00004336, 0x00007066, 0x00004336, 0x00007066, 0x0000E968, 0x000059CE, 0x000059CE, 0x0000FE87, 0x0000FE87, 0x0000E968, 0x0000D442, 0x00001A1A, 0x0000ECAC, 0x00008B33],
    [0x92EDCF45, 0x3FD42359, 0x035B7399, 0x0000F196, 0x0000F196, 0x0000F29E, 0x0000ABEC, 0x0000F29E, 0x0000ABEC, 0x0000CF45, 0x00002359, 0x00007399, 0x0000CF45, 0x00002359, 0x00007399, 0x00007EC0, 0x0000035B, 0x0000D2C1, 0x000092ED],
    [0xBB2EDB20, 0x377B9AA2, 0x687C966C, 0x000080AC, 0x000080AC, 0x000075C2, 0x0000407E, 0x00008000, 0x0000407E, 0x0000966C, 0x0000966C, 0x0000DB20, 0x0000DB20, 0x00009AA2, 0x00009AA2, 0x00008798, 0x0000377B, 0x0000F2A9, 0x0000BB2E],
    [0x478C281D, 0x2E9C82B1, 0xEA959C21, 0x0000122E, 0x0000122E, 0x0000AACE, 0x0000A56C, 0x0000AACE, 0x00007FFF, 0x000082B1, 0x0000281D, 0x0000281D, 0x00009C21, 0x00009C21, 0x000082B1, 0x00007A61, 0x0000281D, 0x00007628, 0x0000EA95],
    [0xDE11CC9D, 0xC4069545, 0x63B229F1, 0x0000B142, 0x0000B142, 0x000061E2, 0x00003758, 0x00008000, 0x00003758, 0x00009545, 0x000029F1, 0x000029F1, 0x0000CC9D, 0x0000CC9D, 0x00009545, 0x00002347, 0x0000CC9D, 0x0000A217, 0x0000DE11],
    [0x28DBD25E, 0xC30D8B76, 0xCC11D357, 0x0000D4AB, 0x0000D4AB, 0x00005DD4, 0x000046E8, 0x00008000, 0x000046E8, 0x00008B76, 0x00008B76, 0x0000D357, 0x0000D357, 0x0000D25E, 0x0000D25E, 0x00008A03, 0x0000CC11, 0x0000EBE8, 0x0000CC11],
    [0x126A1E48, 0x238642EA, 0x9E30691C, 0x0000A6EC, 0x0000A6EC, 0x00006132, 0x0000DB5E, 0x00006132, 0x0000DB5E, 0x00001E48, 0x00001E48, 0x0000691C, 0x0000691C, 0x000042EA, 0x000042EA, 0x0000C714, 0x00001E48, 0x000035F0, 0x00009E30],
    [0x9E115E4B, 0x71E0C07E, 0x206F5C66, 0x00000550, 0x00000550, 0x00001EC9, 0x00009DCD, 0x00001EC9, 0x00007FFF, 0x0000C07E, 0x00005C66, 0x00005E4B, 0x0000C07E, 0x00005C66, 0x00005E4B, 0x0000ACCD, 0x00005E4B, 0x00000FF1, 0x00009E11],
    [0x21DA8978, 0x00745130, 0xF8EB18B9, 0x0000D739, 0x0000D739, 0x0000DAA8, 0x00003848, 0x0000DAA8, 0x00008000, 0x00008978, 0x000018B9, 0x00005130, 0x00008978, 0x000018B9, 0x00005130, 0x00004BCB, 0x0000F8EB, 0x0000224E, 0x0000F8EB],
    [0xDF1461AA, 0x015C33B2, 0x359EEEFB, 0x0000B52F, 0x0000B52F, 0x0000955C, 0x00002DF8, 0x00007FFF, 0x00002DF8, 0x0000EEFB, 0x000033B2, 0x000061AA, 0x0000EEFB, 0x000033B2, 0x000061AA, 0x00004D86, 0x0000359E, 0x0000E070, 0x0000DF14],
    [0xC60A3CAB, 0x3729C619, 0xF5CAE3BF, 0x00001272, 0x00001272, 0x000002C4, 0x00007692, 0x000002C4, 0x00007692, 0x0000C619, 0x00003CAB, 0x00003CAB, 0x0000E3BF, 0x0000E3BF, 0x0000C619, 0x000008C4, 0x00003729, 0x0000FD33, 0x0000F5CA],
    [0xFB7FF337, 0x2A759159, 0xDF561D80, 0x0000D29F, 0x0000D29F, 0x00008490, 0x000061DE, 0x00008490, 0x000061DE, 0x00009159, 0x00001D80, 0x00001D80, 0x0000F337, 0x0000F337, 0x00009159, 0x00003D7D, 0x0000F337, 0x000025F4, 0x0000FB7F],
    [0x2A9EBA0C, 0x4A0FE75D, 0x504B74BA, 0x0000DF16, 0x0000DF16, 0x0000A169, 0x0000D2AF, 0x0000A169, 0x0000D2AF, 0x0000BA0C, 0x000074BA, 0x000074BA, 0x0000E75D, 0x0000E75D, 0x0000BA0C, 0x00005DB1, 0x00004A0F, 0x000074AD, 0x0000504B],
    [0xF6236BF2, 0x32EA6928, 0x8A0A8C96, 0x0000AC66, 0x0000AC66, 0x0000D51A, 0x000002CA, 0x00007FFF, 0x000002CA, 0x00008C96, 0x00006928, 0x00006BF2, 0x00008C96, 0x00006928, 0x00006BF2, 0x00005A82, 0x000032EA, 0x0000290D, 0x0000F623],
    [0xE049548E, 0xAD864C44, 0xA02FDAA1, 0x00007859, 0x00007859, 0x0000A0D2, 0x0000084A, 0x00007FFF, 0x0000084A, 0x0000DAA1, 0x00004C44, 0x0000548E, 0x0000DAA1, 0x00004C44, 0x0000548E, 0x0000DF93, 0x0000AD86, 0x00008DCF, 0x0000E049],
];

#[test]
fn integer_16bit_vop3_instructions_match_rdna2() {
    let op_sel = |w: [u32; 2], bits: u32| [w[0] | bits << 11, w[1]];
    let three = |op| vop3(op, 0, vgpr(1), vgpr(2), vgpr(3));
    let two = |op| vop3(op, 0, vgpr(1), vgpr(2), 0);
    let clamped = |op| vop3_mod(op, 0, vgpr(1), vgpr(2), 0, 0, 0, 0, true);
    let forms: [(&str, [u32; 2]); 16] = [
        ("v_mad_u16", three(0x340)),
        ("v_mad_i16", three(0x35E)),
        ("v_add_nc_i16", two(0x30D)),
        ("v_sub_nc_i16", two(0x30E)),
        ("v_add_nc_i16 clamp", clamped(0x30D)),
        ("v_sub_nc_i16 clamp", clamped(0x30E)),
        ("v_min3_i16", three(0x352)),
        ("v_min3_u16", three(0x353)),
        ("v_max3_i16", three(0x355)),
        ("v_max3_u16", three(0x356)),
        ("v_med3_i16", three(0x358)),
        ("v_med3_u16", three(0x359)),
        ("v_mad_u16 op_sel:[1,0,1]", op_sel(three(0x340), 5)),
        ("v_med3_i16 op_sel:[0,1,1]", op_sel(three(0x358), 6)),
        ("v_add_nc_i16 op_sel:[1,1] clamp", op_sel(clamped(0x30D), 3)),
        ("v_max3_u16 op_sel:[1,1,1]", op_sel(three(0x356), 7)),
    ];
    let inputs: Vec<[u32; 4]> = INT16_RDNA2.iter().map(|r| [r[0], r[1], r[2], 0]).collect();
    for (col, (what, w)) in forms.iter().enumerate() {
        // v0's high half starts at 0, as the measured registers did.
        let shader = build_valu_cs(&[vop1(0x001, 0, 128), w[0], w[1]]);
        run_cases(&shader, &inputs, |backend, i, _, got| {
            let row = INT16_RDNA2[i];
            let want = row[3 + col];
            assert_eq!(
                got, want,
                "{backend}: {what}({:#010x}, {:#010x}, {:#010x}) = {got:#010x}, want {want:#010x}",
                row[0], row[1], row[2],
            );
        });
    }
}

#[test]
fn cvt_16bit_int_from_f16_saturates_and_honors_modifiers() {
    // VOP3 v_cvt_u16_f16 = 0x1D2 (0x180 + VOP1 0x52)
    // VOP3 v_cvt_i16_f16 = 0x1D3 (0x180 + VOP1 0x53)
    let cvt_u16 = build_valu_cs(&vop3_mod(0x1D2, 0, vgpr(1), 0, 0, 0, 0, 0, false));
    let cvt_u16_abs = build_valu_cs(&vop3_mod(0x1D2, 0, vgpr(1), 0, 0, 1, 0, 0, false));
    let cvt_i16 = build_valu_cs(&vop3_mod(0x1D3, 0, vgpr(1), 0, 0, 0, 0, 0, false));
    let cvt_i16_neg = build_valu_cs(&vop3_mod(0x1D3, 0, vgpr(1), 0, 0, 0, 1, 0, false));

    let u16_cases: &[(u16, u16)] = &[
        (0xBC00, 0),      // -1.0 -> 0
        (0xFC00, 0),      // -inf -> 0
        (0x7E00, 0),      // NaN -> 0
        (0x57BC, 123),    // 123.75 -> 123
        (0x7BFF, 65504),  // 65504.0 (max finite f16) -> 65504
        (0x7C00, 0xFFFF), // +inf -> 65535 (saturated)
    ];
    let u16_in: Vec<[u32; 4]> = u16_cases.iter().map(|&(x, _)| [u32::from(x), 0, 0, 0]).collect();
    run_cases(&cvt_u16, &u16_in, |backend, i, inp, got| {
        let want = u16_cases[i].1;
        assert_eq!(
            got as u16, want,
            "{backend}: v_cvt_u16_f16({:#06x}) = {:#06x}, want {want:#06x}",
            inp[0], got as u16,
        );
    });
    run_cases(
        &cvt_u16_abs,
        &[[0xD7BC, 0, 0, 0]], // |-123.75| -> 123
        |backend, _, _, got| {
            assert_eq!(got as u16, 123, "{backend}: v_cvt_u16_f16 |src0|");
        },
    );

    let i16_cases: &[(u16, u16)] = &[
        (0xFC00, 0x8000),       // -inf -> -32768
        (0xF8E2, 0x8000),       // -40000.0 -> -32768 (saturated, not wrapped)
        (0xD7BC, (-123i16) as u16), // -123.75 -> -123
        (0x7E00, 0),            // NaN -> 0
        (0x57BC, 123),          // 123.75 -> 123
        (0x78E2, 0x7FFF),       // +40000.0 -> 32767 (saturated, not wrapped)
        (0x7C00, 0x7FFF),       // +inf -> 32767
    ];
    let i16_in: Vec<[u32; 4]> = i16_cases.iter().map(|&(x, _)| [u32::from(x), 0, 0, 0]).collect();
    run_cases(&cvt_i16, &i16_in, |backend, i, inp, got| {
        let want = i16_cases[i].1;
        assert_eq!(
            got as u16, want,
            "{backend}: v_cvt_i16_f16({:#06x}) = {:#06x}, want {want:#06x}",
            inp[0], got as u16,
        );
    });
    run_cases(
        &cvt_i16_neg,
        &[[0x57BC, 0, 0, 0], [0x78E2, 0, 0, 0]], // -(123.75) -> -123; -(40000.0) -> -32768
        |backend, i, _, got| {
            let want = [(-123i16) as u16, 0x8000][i];
            assert_eq!(got as u16, want, "{backend}: v_cvt_i16_f16 -src0 case {i}");
        },
    );
}

const S_BARRIER: u32 = 0xBF8A_0000;

/// VOP2 `op vdst, src0, vsrc1`.
const fn vop2(op: u8, vdst: u8, src0: u16, vsrc1: u8) -> u32 {
    (op as u32 & 0x3F) << 25 | (vdst as u32) << 17 | (vsrc1 as u32) << 9 | (src0 as u32 & 0x1FF)
}

/// DS `op vdst, addr, data0` at offset 0.
const fn ds(op: u8, vdst: u8, addr: u8, data0: u8) -> [u32; 2] {
    [
        0x36 << 26 | (op as u32) << 18,
        (vdst as u32) << 24 | (data0 as u32) << 8 | addr as u32,
    ]
}

const DS_WRITE_B32: u8 = 0x0D;
const DS_MIN_F32: u8 = 0x12;
const DS_MAX_F32: u8 = 0x13;
const DS_MIN_RTN_F32: u8 = 0x32;
const DS_MAX_RTN_F32: u8 = 0x33;
const DS_READ_B32: u8 = 0x36;

/// [`ds`] with an offset in the instruction (`offset0`, and `offset1` above it).
const fn ds_at(op: u8, offset: u16, vdst: u8, addr: u8, data0: u8) -> [u32; 2] {
    let [w0, w1] = ds(op, vdst, addr, data0);
    [w0 | offset as u32, w1]
}

#[test]
fn ds_bytes_and_halves_keep_their_neighbours_and_extend() {
    // A dword of LDS = v1. Writes: a byte or a half of v2 (its high half
    // for `_d16_hi`) goes in at the byte address v3 plus the instruction's
    // offset, and the dword is read back whole: the bytes beside it stay.
    // Reads: v0 = v4, then the byte or half at that address is read into v0,
    // zero- or sign-extended, or (`_d16`) into one half of v0, the other
    // kept. Naturally aligned places only, as the lowering takes them to be.
    // (opcode, bits, the data's high half)
    let writes: [(u8, u32, bool); 4] =
        [(0x1E, 8, false), (0x1F, 16, false), (0xA0, 8, true), (0xA1, 16, true)];
    // (opcode, bits, signed, the half of the register for `_d16`: high?)
    let reads: [(u8, u32, bool, Option<bool>); 10] = [
        (0x3A, 8, false, None),
        (0x39, 8, true, None),
        (0x3C, 16, false, None),
        (0x3B, 16, true, None),
        (0xA2, 8, false, Some(false)),
        (0xA3, 8, false, Some(true)),
        (0xA4, 8, true, Some(false)),
        (0xA5, 8, true, Some(true)),
        (0xA6, 16, false, Some(false)),
        (0xA7, 16, false, Some(true)),
    ];
    const OLD: u32 = 0xCAFE_BABE;
    let values = [(0xA1B2_C3D4u32, 0x1234_85F6u32), (0x7F80_0180, 0xFEDC_007F)];
    // The offset in the instruction and the addresses in v3: dword 0 by the
    // address alone, dword 1 by an offset that is not a whole dword.
    let places = |bits: u32| -> [(u16, &'static [u32]); 2] {
        if bits == 8 { [(0, &[0, 1, 2, 3]), (5, &[0, 1, 2])] } else { [(0, &[0, 2]), (6, &[0])] }
    };
    let cases = |addresses: &[u32]| -> Vec<[u32; 4]> {
        let of = |&at: &u32| values.map(|(dword, data)| [dword, data, at, OLD]);
        addresses.iter().flat_map(of).collect()
    };
    type Want<'a> = &'a dyn Fn([u32; 4], u32) -> u32;
    let run = |op: u8, offset: u16, addresses: &[u32], read: bool, want: Want| {
        let dword = offset & !3;
        let mut body = vec![vop1(0x001, 5, 0x80)]; // v_mov_b32 v5, 0
        body.extend(ds_at(DS_WRITE_B32, dword, 0, 5, 1));
        if read {
            body.push(vop1(0x001, 0, vgpr(4))); // v_mov_b32 v0, v4
            body.extend(ds_at(op, offset, 0, 3, 0));
        } else {
            body.extend(ds_at(op, offset, 0, 3, 2));
            body.extend(ds_at(DS_READ_B32, dword, 0, 5, 0));
        }
        // One thread with LDS declares WaveSize(32), which WARP refuses.
        let shader = build_cs(&body, 1, 512);
        run_cases_on(&shader, &cases(addresses), &[("hardware", false)], |backend, _, inp, got| {
            let shift = 8 * ((inp[2] + u32::from(offset)) & 3);
            assert_eq!(
                got,
                want(inp, shift),
                "{backend}: ds {op:#x} +{offset} at byte {} of {:#010x}, data {:#010x}",
                inp[2],
                inp[0],
                inp[1],
            );
        });
    };
    for (op, bits, high) in writes {
        let mask = (1u32 << bits) - 1;
        for (offset, addresses) in places(bits) {
            run(op, offset, addresses, false, &|inp, shift| {
                let data = if high { inp[1] >> 16 } else { inp[1] };
                inp[0] & !(mask << shift) | (data & mask) << shift
            });
        }
    }
    for (op, bits, signed, half) in reads {
        let mask = (1u32 << bits) - 1;
        for (offset, addresses) in places(bits) {
            run(op, offset, addresses, true, &|inp, shift| {
                let x = inp[0] >> shift;
                let x = if signed {
                    ((x << (32 - bits)) as i32 >> (32 - bits)) as u32
                } else {
                    x & mask
                };
                match half {
                    None => x,
                    Some(false) => inp[3] & 0xFFFF_0000 | x & 0xFFFF,
                    Some(true) => inp[3] & 0xFFFF | (x & 0xFFFF) << 16,
                }
            });
        }
    }
}

/// What RDNA2 writes for `ds_max_f32` / `ds_min_f32` over a dword holding
/// `old` with `data` (bits), as measured on gfx1036 with f32 denormals kept:
/// an sNaN, data first, then memory, is written quieted; otherwise a NaN
/// loses to a number (two quiet NaNs give the data); numbers compare as
/// floats with -0 below +0.
fn lds_min_max_ref(old: u32, data: u32, max: bool) -> u32 {
    let nan = |x: u32| x & 0x7FFF_FFFF > 0x7F80_0000;
    let snan = |x: u32| nan(x) && x & 0x40_0000 == 0;
    let key = |x: u32| {
        let b = x as i32;
        if b < 0 { b ^ 0x7FFF_FFFF } else { b }
    };
    if snan(data) {
        return data | 0x40_0000;
    }
    if snan(old) {
        return old | 0x40_0000;
    }
    match (nan(data), nan(old)) {
        (true, true) | (false, true) => return data,
        (true, false) => return old,
        (false, false) => {}
    }
    let take = if max {
        key(data) > key(old)
    } else {
        key(data) < key(old)
    };
    if take { data } else { old }
}

#[test]
fn ds_min_max_f32_order_floats_and_return_the_old_value() {
    let values = [
        0.0f32,
        -0.0,
        1.0,
        -1.0,
        2.5,
        -2.5,
        1e-30,
        -1e-30,
        f32::from_bits(1), // denormal
        f32::from_bits(0x8000_0001),
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::MAX,
        f32::MIN,
    ];
    // Quiet and signalling NaNs of both signs, in memory and as data.
    let nans = [
        0x7FC0_0000u32,
        0xFFC0_0000,
        0x7F80_0001,
        0xFFA0_0000,
        0x7FBF_FFFF,
    ];
    let bits: Vec<u32> = values.iter().map(|v| v.to_bits()).chain(nans).collect();
    let mut cases: Vec<[u32; 4]> = Vec::new();
    for &old in &bits {
        for &data in &bits {
            cases.push([old, data, 0, 0]);
        }
    }
    for (rtn, plain, max, what) in [
        (DS_MAX_RTN_F32, DS_MAX_F32, true, "ds_max"),
        (DS_MIN_RTN_F32, DS_MIN_F32, false, "ds_min"),
    ] {
        // v5 = 0; LDS[v5] = v1; the atomic with v2; v0 = the old value
        // (rtn) or the dword afterwards (read back).
        let mut returns_old = vec![vop1(0x001, 5, 0x80)];
        returns_old.extend(ds(DS_WRITE_B32, 0, 5, 1));
        returns_old.extend(ds(rtn, 0, 5, 2));
        let mut returns_new = vec![vop1(0x001, 5, 0x80)];
        returns_new.extend(ds(DS_WRITE_B32, 0, 5, 1));
        returns_new.extend(ds(plain, 0, 5, 2));
        returns_new.extend(ds(DS_READ_B32, 0, 5, 0));
        for (body, old_result) in [(returns_old, true), (returns_new, false)] {
            // One thread with LDS declares WaveSize(32), which WARP's
            // pipeline creation refuses: hardware only (the 64-thread test
            // below runs on WARP too).
            let shader = build_cs(&body, 1, 512);
            run_cases_on(
                &shader,
                &cases,
                &[("hardware", false)],
                |backend, _, inp, got| {
                    let (old, data) = (f32::from_bits(inp[0]), f32::from_bits(inp[1]));
                    let want = if old_result {
                        inp[0]
                    } else {
                        lds_min_max_ref(inp[0], inp[1], max)
                    };
                    assert_eq!(
                        got,
                        want,
                        "{backend}: {what}_f32 on {old:e} [{:#010x}] with {data:e} [{:#010x}] gave {got:#010x}, want {want:#010x} ({})",
                        inp[0],
                        inp[1],
                        if old_result {
                            "old value"
                        } else {
                            "dword after"
                        },
                    );
                },
            );
        }
    }
}

#[test]
fn ds_min_max_f32_are_atomic_across_waves() {
    // 64 threads (two host waves of 32 or one of 64): LDS[0] = v1, then
    // every thread applies (thread - 32) as a float; v0 = LDS[0].
    for (op, max, init, want) in [
        (DS_MAX_F32, true, f32::NEG_INFINITY, 31.0f32),
        (DS_MAX_F32, true, 100.0, 100.0),
        (DS_MIN_F32, false, f32::INFINITY, -32.0),
        (DS_MIN_F32, false, -0.0, -32.0),
    ] {
        let mut body = vec![vop1(0x001, 5, 0x80)];
        body.extend(ds(DS_WRITE_B32, 0, 5, 1));
        body.push(S_BARRIER);
        body.push(vop2(0x26, 6, vgpr(0), 3)); // v_sub_nc_u32 v6, v0, v3
        body.push(vop1(0x005, 6, vgpr(6))); // v_cvt_f32_i32
        body.extend(ds(op, 0, 5, 6));
        body.push(S_BARRIER);
        body.extend(ds(DS_READ_B32, 0, 5, 0));
        let shader = build_cs(&body, 64, 512);
        run_cases(
            &shader,
            &[[init.to_bits(), 0, 32, 0]],
            |backend, _, _, got| {
                assert_eq!(
                    f32::from_bits(got),
                    want,
                    "{backend}: {} from {init} over 64 threads",
                    if max { "max" } else { "min" },
                );
            },
        );
    }
}

/// Measured on an RDNA2 GPU (gfx1036, hw-oracle; rows that agree in both f32
/// denormal modes, f16 denormals kept): src0, src1, src2, then v_cvt_f16_f32,
/// v_cvt_f16_u16, v_cvt_f16_i16, v_add_f16, v_mul_f16, v_floor_f16, v_min_f16
/// (VOP3, the result's high half starting at 0). No f16 NaN source: NVIDIA's
/// f16tof32 does not keep a NaN's payload, which this test is not about.
#[rustfmt::skip]
const F16_NEAREST_RDNA2: [[u32; 10]; 46] = [
    [0x00000000, 0xBF800000, 0x3FC00000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x80000000, 0x00800000, 0x4B000001, 0x00008000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x3F000000, 0xC5004500, 0x00000021, 0x00003800, 0x00000000, 0x00000000, 0x00004500, 0x00000000, 0x00000000, 0x00000000],
    [0x3FC00000, 0xC0200000, 0xC0200000, 0x00003E00, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0xC0200000, 0xFF800000, 0xFFFFFFFF, 0x0000C100, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x477FE000, 0x3C00BC00, 0xFF800000, 0x00007BFF, 0x00007B00, 0x0000F000, 0x0000E002, 0x00006000, 0x0000E000, 0x0000E000],
    [0x00010000, 0x3F800000, 0xDEADBEEF, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x00800000, 0x00010000, 0x40490FDB, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x7F800000, 0x00008000, 0x80000000, 0x00007C00, 0x00000000, 0x00000000, 0x00000000, 0x00008000, 0x00000000, 0x00008000],
    [0xFF800000, 0x35553555, 0x7FC00000, 0x0000FC00, 0x00000000, 0x00000000, 0x00003555, 0x00000000, 0x00000000, 0x00000000],
    [0x7FC00000, 0x3FC00000, 0x3C00BC00, 0x00007E00, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x00008000, 0x3F000000, 0xFFC00000, 0x00000000, 0x00007800, 0x0000F800, 0x00000000, 0x00008000, 0x00008000, 0x00008000],
    [0x3C00BC00, 0x00000000, 0x3F000000, 0x00002006, 0x000079E0, 0x0000F440, 0x0000BC00, 0x00008000, 0x0000BC00, 0x0000BC00],
    [0x7C00FC00, 0x40490FDB, 0x3EFFFFFF, 0x00007C00, 0x00007BE0, 0x0000E400, 0x0000FC00, 0x0000FC00, 0x0000FC00, 0x0000FC00],
    [0xC5004500, 0x7C00FC00, 0x0000001F, 0x0000E802, 0x00007450, 0x00007450, 0x0000FC00, 0x0000FC00, 0x00004500, 0x0000FC00],
    [0xC4BB94A6, 0x16F224FA, 0xC859DAF6, 0x0000E5DD, 0x000078A5, 0x0000F6B6, 0x000024B0, 0x00008172, 0x0000BC00, 0x000094A6],
    [0xD01B9CEE, 0x5E2E9EDD, 0xA73CA1CB, 0x0000FC00, 0x000078E7, 0x0000F631, 0x0000A1E6, 0x0000021D, 0x0000BC00, 0x00009EDD],
    [0xC731D871, 0x2D1C1ACA, 0x2C689FD4, 0x0000F98F, 0x00007AC4, 0x0000F0F2, 0x0000D871, 0x0000B78A, 0x0000D878, 0x0000D871],
    [0x916F6142, 0xE82C326A, 0x79833E25, 0x00008000, 0x00007614, 0x00007614, 0x00006142, 0x00005837, 0x00006142, 0x0000326A],
    [0x47426448, 0x324FD38A, 0xD8E95C47, 0x00007A13, 0x00007644, 0x00007644, 0x0000640C, 0x0000FC00, 0x00006448, 0x0000D38A],
    [0xA5D07067, 0x316B6D75, 0xFABBD911, 0x00008000, 0x00007706, 0x00007706, 0x00007322, 0x00007C00, 0x00007067, 0x00006D75],
    [0xC70EC3DC, 0x20A79A22, 0xFA8FB514, 0x0000F876, 0x00007A1F, 0x0000F384, 0x0000C3DE, 0x00002206, 0x0000C400, 0x0000C3DC],
    [0x22BD8E94, 0x88EAEF12, 0x35120B38, 0x00000000, 0x00007875, 0x0000F717, 0x0000EF12, 0x000041D0, 0x0000BC00, 0x0000EF12],
    [0xC756042B, 0xACD9CF81, 0x7A92C195, 0x0000FAB0, 0x0000642B, 0x0000642B, 0x0000CF81, 0x000097D2, 0x00000000, 0x0000CF81],
    [0xA6FCE23E, 0x3572BB97, 0x0F051609, 0x00008000, 0x00007B12, 0x0000EF70, 0x0000E240, 0x000061EC, 0x0000E23E, 0x0000E23E],
    [0xC60F49EB, 0x3A629B2B, 0x3E1DB586, 0x0000F07A, 0x0000749F, 0x0000749F, 0x000049EB, 0x0000A94D, 0x00004980, 0x00009B2B],
    [0xCB71F898, 0x92BA86B8, 0x66904B00, 0x0000FC00, 0x00007BC5, 0x0000E768, 0x0000F898, 0x000043B7, 0x0000F898, 0x0000F898],
    [0xC6899404, 0xE38019D0, 0xE4B6A7E3, 0x0000F44D, 0x000078A0, 0x0000F6C0, 0x0000179C, 0x0000802F, 0x0000BC00, 0x00009404],
    [0x466FAB5D, 0x9A28957E, 0xF800E7B0, 0x0000737D, 0x0000795B, 0x0000F54A, 0x0000AB89, 0x0000050E, 0x0000BC00, 0x0000AB5D],
    [0x46E508AF, 0xF7F013B7, 0x88F6693A, 0x00007728, 0x00006858, 0x00006858, 0x00001471, 0x00000002, 0x00000000, 0x000008AF],
    [0x8C57913E, 0xE6214343, 0xC3C99483, 0x00008000, 0x0000788A, 0x0000F6EC, 0x00004343, 0x000098C2, 0x0000BC00, 0x0000913E],
    [0x3C7BBF99, 0x865A2041, 0x8448225A, 0x000023DE, 0x000079FD, 0x0000F406, 0x0000BF90, 0x0000A40A, 0x0000C000, 0x0000BF99],
    [0xC656A207, 0xAC48F420, 0xC0DBA11D, 0x0000F2B5, 0x00007910, 0x0000F5E0, 0x0000F420, 0x00005A37, 0x0000BC00, 0x0000F420],
    [0xE3BD21DF, 0x23234E4E, 0x906369A0, 0x0000FC00, 0x0000703C, 0x0000703C, 0x00004E4F, 0x000034A0, 0x00000000, 0x000021DF],
    [0x46A613B5, 0xE037B9DE, 0x103ED7EF, 0x00007531, 0x00006CED, 0x00006CED, 0x0000B9DC, 0x000091A7, 0x00000000, 0x0000B9DE],
    [0x1E2510FE, 0x25D915B0, 0xBF3B73B1, 0x00000000, 0x00006C40, 0x00006C40, 0x00001818, 0x0000000E, 0x00000000, 0x000010FE],
    [0xC53DB4CC, 0x8FB44B58, 0x39F170F2, 0x0000E9EE, 0x000079A6, 0x0000F4B3, 0x00004B32, 0x0000C467, 0x0000BC00, 0x0000B4CC],
    [0xF19A36B8, 0x07F008A8, 0x69D1A7B4, 0x0000FC00, 0x000072D7, 0x000072D7, 0x000036B9, 0x000003E9, 0x00000000, 0x000008A8],
    [0x4723437D, 0xCAA5E3FB, 0xA8DE409E, 0x0000791A, 0x00007438, 0x00007438, 0x0000E3F4, 0x0000EB78, 0x00004200, 0x0000E3FB],
    [0x88330AFD, 0x721FC202, 0x0F678BD7, 0x00008000, 0x0000697E, 0x0000697E, 0x0000C202, 0x0000913F, 0x00000000, 0x0000C202],
    [0xC70B761B, 0xB47A5B72, 0x4E607647, 0x0000F85C, 0x00007762, 0x00007762, 0x0000762A, 0x00007C00, 0x0000761B, 0x00005B72],
    [0x8DAD9E8F, 0x2FBDCE42, 0x2CF49EAD, 0x00008000, 0x000078F4, 0x0000F617, 0x0000CE42, 0x00003121, 0x0000BC00, 0x0000CE42],
    [0x45F56593, 0xAFB75533, 0xBE7C784A, 0x00006FAB, 0x00007659, 0x00007659, 0x000065E6, 0x00007C00, 0x00006593, 0x00005533],
    [0x17BB1E06, 0x217AF446, 0x4AD099C0, 0x00000000, 0x00006F82, 0x00006F82, 0x0000F446, 0x0000D66F, 0x00000000, 0x0000F446],
    [0xC71C87CB, 0xD86AC932, 0x138F7489, 0x0000F8E4, 0x0000783E, 0x0000F783, 0x0000C932, 0x00001510, 0x0000BC00, 0x0000C932],
    [0x489FBE0F, 0x5D5F2A6B, 0x2605DA89, 0x00007C00, 0x000079F0, 0x0000F41F, 0x0000BDDC, 0x0000ACDC, 0x0000C000, 0x0000BE0F],
];

#[test]
fn f16_nearest_switch_matches_rdna2_and_keeps_the_high_half() {
    // With VICTORY_F16_NEAREST=1 an RDNA2 iGPU (gfx1036) left an f32 intermediate
    // in the high half of these results (v_add_f16 of 0 and 0 gave 0x33800000).
    let three = |op: u32| [0xD400_0000 | op << 16, 257 | 258 << 9 | 259 << 18];
    let forms: [(&str, [u32; 2]); 7] = [
        ("v_cvt_f16_f32", three(0x18A)),
        ("v_cvt_f16_u16", three(0x1D0)),
        ("v_cvt_f16_i16", three(0x1D1)),
        ("v_add_f16", three(0x132)),
        ("v_mul_f16", three(0x135)),
        ("v_floor_f16", three(0x1DB)),
        ("v_min_f16", three(0x13A)),
    ];
    let inputs: Vec<[u32; 4]> = F16_NEAREST_RDNA2
        .iter()
        .map(|r| [r[0], r[1], r[2], 0])
        .collect();
    for (col, (what, w)) in forms.iter().enumerate() {
        let was = lower::TEST_F16_NEAREST.replace(Some(true));
        let shader = build_valu_cs(&[vop1(0x001, 0, 128), w[0], w[1]]);
        lower::TEST_F16_NEAREST.set(was);
        run_cases(&shader, &inputs, |backend, i, _, got| {
            let row = F16_NEAREST_RDNA2[i];
            let want = row[3 + col];
            assert_eq!(
                got, want,
                "{backend}: {what}({:#010x}, {:#010x}, {:#010x}) = {got:#010x}, want {want:#010x}",
                row[0], row[1], row[2],
            );
        });
    }
}

/// `ds_sub_u32` and `ds_sub_rtn_u32` take the data off the LDS dword. DXIL has
/// no atomic subtraction, and the card's compiler refuses both an atomic
/// subtraction and an atomic addition of the negated data on LDS
/// (E_OUTOFMEMORY at pipeline creation, the pipeline then dropped), so these
/// are a compare-exchange loop. LDS[0] = a, then the subtraction of b, then a
/// read: a - b, wrapping. `ds_sub_rtn_u32` also returns a.
#[test]
fn an_lds_subtraction_takes_the_data_off_and_runs_on_the_card() {
    const DS_SUB_U32: u8 = 0x01;
    const DS_SUB_RTN_U32: u8 = 0x21;
    let cases = [[10u32, 3, 0, 0], [3, 10, 0, 0], [0, 1, 0, 0], [0x8000_0000, 0xFFFF_FFFF, 0, 0]];
    for (op, name, returns_old) in [
        (DS_SUB_U32, "ds_sub_u32", false),
        (DS_SUB_RTN_U32, "ds_sub_rtn_u32", false),
        (DS_SUB_RTN_U32, "ds_sub_rtn_u32 (old value)", true),
    ] {
        let mut body = vec![vop1(0x001, 5, 0x80)]; // v5 = 0
        body.extend(ds(DS_WRITE_B32, 0, 5, 1)); // LDS[0] = v1 (a)
        if returns_old {
            body.extend(ds(op, 0, 5, 2)); // v0 = old; LDS[0] -= v2 (b)
        } else {
            body.extend(ds(op, 3, 5, 2)); // LDS[0] -= v2 (b); old into v3 (rtn)
            body.extend(ds(DS_READ_B32, 0, 5, 0)); // v0 = LDS[0]
        }
        // (one thread with LDS: WaveSize(32), which WARP refuses: hardware only)
        let shader = build_cs(&body, 1, 512);
        run_cases_on(&shader, &cases, &[("hardware", false)], |backend, _, inp, got| {
            let want = if returns_old { inp[0] } else { inp[0].wrapping_sub(inp[1]) };
            assert_eq!(got, want, "{backend}: {name} of {:#x} from {:#x} gave {got:#x}", inp[1], inp[0]);
        });
    }
}
/// A subtraction on a buffer (a UAV, not LDS) is an atomic addition of the
/// negated data, as DXC writes `InterlockedAdd(x, -b)`, and unlike on LDS (see
/// the test above) the card takes it: the program has a pipeline, and the
/// dword is a - b, wrapping, with the old value (a) back with `glc`.
/// (The image and global atomic subtractions are lowered the same way.)
#[test]
fn a_buffer_atomic_addition_of_negated_data_runs_on_the_card() {
    const fn mubuf(op: u8, vdata: u8, glc: bool) -> [u32; 2] {
        [
            0x38 << 26 | (op as u32) << 18 | (glc as u32) << 14,
            0x80 << 24 | (8 >> 2) << 16 | (vdata as u32) << 8,
        ]
    }
    const BUFFER_LOAD_DWORD: u8 = 0x0C;
    const BUFFER_ATOMIC_ADD: u8 = 0x32;
    let cases = [[10u32, 3, 0, 0], [3, 10, 0, 0], [0, 1, 0, 0], [0x8000_0000, 0xFFFF_FFFF, 0, 0]];
    for returns_old in [false, true] {
        let mut body = Vec::new();
        body.extend(buffer_store_dword(1, 8, 0)); // buffer[0] = v1 (a)
        body.push(vop2(0x26, 2, 0x80, 2)); // v_sub_nc_u32 v2, 0, v2 (-b)
        body.extend(mubuf(BUFFER_ATOMIC_ADD, 2, returns_old)); // buffer[0] += v2; old into v2 (glc)
        if returns_old {
            body.push(vop1(0x001, 0, vgpr(2))); // v0 = old
        } else {
            body.extend(mubuf(BUFFER_LOAD_DWORD, 0, false)); // v0 = buffer[0]
        }
        let shader = build_cs(&body, 1, 0);
        run_cases(&shader, &cases, |backend, _, inp, got| {
            let want = if returns_old { inp[0] } else { inp[0].wrapping_sub(inp[1]) };
            assert_eq!(got, want, "{backend}: {:#x} - {:#x} (old value back: {returns_old}) gave {got:#x}", inp[0], inp[1]);
        });
    }
}
#[test]
fn v_cmp_class_f16_matches_rdna2() {
    // v_cmp_class_f16_e64 s6, v1, v2 (VOP3 opcode 0x08f); v_cndmask_b32_e64 v0, 0, 1, s6
    let cmp_lo = build_valu_cs(&[
        vop3(0x08f, 6, vgpr(1), vgpr(2), 0)[0],
        vop3(0x08f, 6, vgpr(1), vgpr(2), 0)[1],
        vop3(0x101, 0, 0x80, 0x81, sgpr(6))[0],
        vop3(0x101, 0, 0x80, 0x81, sgpr(6))[1],
    ]);
    // Same with op_sel:[1,0] (high half of v1) + neg on src0 (bit 29 of w1).
    let [mut w0, mut w1] = vop3(0x08f, 6, vgpr(1), vgpr(2), 0);
    w0 |= 1 << 11; // opsel[0] = 1 (high half)
    w1 |= 1 << 29; // neg[0] = 1
    let cmp_hi_neg = build_valu_cs(&[
        w0,
        w1,
        vop3(0x101, 0, 0x80, 0x81, sgpr(6))[0],
        vop3(0x101, 0, 0x80, 0x81, sgpr(6))[1],
    ]);

    // All 10 IEEE-754 binary16 classes: bit k corresponds to class k.
    let classes: &[(u32, u32)] = &[
        (0x7C01, 0), // sNaN (+sNaN, quiet bit 0x0200 clear)
        (0xFDFF, 0), // -sNaN (sign ignored for NaNs)
        (0x7E00, 1), // +qNaN
        (0xFE01, 1), // -qNaN
        (0xFC00, 2), // -inf
        (0xBC00, 3), // -normal (-1.0)
        (0x8001, 4), // -denormal
        (0x8000, 5), // -0.0
        (0x0000, 6), // +0.0
        (0x0001, 7), // +denormal
        (0x3C00, 8), // +normal (+1.0)
        (0x7C00, 9), // +inf
    ];
    let mut cases = Vec::new();
    for &(bits, cls) in classes {
        // Exact class bit -> true; complement of class bit across all 10 bits -> false.
        cases.push(([bits, 1u32 << cls, 0, 0], 1u32));
        cases.push(([bits, 0x3FF & !(1u32 << cls), 0, 0], 0u32));
    }
    let inputs: Vec<[u32; 4]> = cases.iter().map(|c| c.0).collect();
    run_cases(&cmp_lo, &inputs, |backend, i, inp, got| {
        let want = cases[i].1;
        assert_eq!(
            got, want,
            "{backend}: v_cmp_class_f16({:#06x}, {:#05x}) = {got}, want {want}",
            inp[0], inp[1],
        );
    });

    // High half with neg: high half 0x3C00 (+1.0) negated -> -normal (class 3);
    // high half 0x7C01 (+sNaN) negated -> still sNaN (class 0, not quieted).
    let hi_cases: &[([u32; 4], u32)] = &[
        ([0x3C00_0000, 1 << 3, 0, 0], 1),
        ([0x3C00_0000, 1 << 8, 0, 0], 0),
        ([0x7C01_FFFF, 1 << 0, 0, 0], 1),
        ([0x7C01_FFFF, 1 << 1, 0, 0], 0),
    ];
    let hi_in: Vec<[u32; 4]> = hi_cases.iter().map(|c| c.0).collect();
    run_cases(&cmp_hi_neg, &hi_in, |backend, i, inp, got| {
        let want = hi_cases[i].1;
        assert_eq!(
            got, want,
            "{backend}: v_cmp_class_f16(-hi({:#010x}), {:#05x}) = {got}, want {want}",
            inp[0], inp[1],
        );
    });
}

#[test]
fn v_cvt_f32_u32_rounds_once_on_warp() {
    let shader = build_valu_cs(&[vop1(0x06, 0, vgpr(1))]); // v_cvt_f32_u32 v0, v1
    // Marvisak #2186's two WARP misroundings, then both kinds of ties and
    // their neighbors at every exponent where the conversion can be inexact.
    let mut cases = vec![[0xDE84_975E, 0, 0, 0], [0xFFFF_FF7F, 0, 0, 0]];
    for exponent in 24..32 {
        let base = 1u32 << exponent;
        let ulp = base >> 23;
        for midpoint in [base + ulp / 2, base + ulp + ulp / 2] {
            cases.extend([midpoint - 1, midpoint, midpoint + 1].map(|x| [x, 0, 0, 0]));
        }
    }
    // The original conversion probe also tests U32_EDGES on its own.
    cases.extend(
        [
            0, 1, 2, 3, 7, 0x1F, 0x20, 0x21, 0x3F, 0x40, 0x7F, 0x80, 0xFF, 0x100,
            0x7FFF, 0x8000, 0xFFFF, 0x1_0000, 0x7F_FFFF, 0x80_0000, 0xFF_FFFF,
            0x100_0000, 0x7FFF_FFFF, 0x8000_0000, 0x8000_0001, 0xFFFF_FFFF,
            0xFFFF_FFFE, 0xFFFF_FFE0, 0x1234_5678, 0xDEAD_BEEF, 0x5555_5555,
            0xAAAA_AAAA, 0xFF00_0001, 0x00FF_FF00,
        ]
        .map(|x| [x, 0, 0, 0]),
    );
    let mut seen = std::collections::HashSet::new();
    cases.retain(|[x, ..]| seen.insert(*x));
    eprintln!("Checking {} distinct unsigned inputs", cases.len());
    run_cases_on(&shader, &cases, &[("WARP", true)], |backend, i, [x, ..], got| {
        let want = (x as f32).to_bits();
        if i < 2 {
            eprintln!("{backend}: v_cvt_f32_u32({x:#010x}) = {got:#010x}, expected {want:#010x}");
        }
        assert_eq!(got, want, "{backend}: v_cvt_f32_u32({x:#010x})");
    });
}

#[test]
fn v_cvt_f32_f64_matches_ieee754() {
    // v_cvt_f32_f64 v0, v[1:2] (VOP1 opcode 0x00f -> VOP3 opcode 0x18f).
    let plain = build_valu_cs(&[vop1(0x00f, 0, vgpr(1))]);
    // Same with abs + neg on src0 (VOP3: abs[0] = bit 8 of w0, neg[0] = bit 29 of w1).
    let [mut w0, mut w1] = vop3(0x18f, 0, vgpr(1), 0, 0);
    w0 |= 1 << 8;
    w1 |= 1 << 29;
    let neg_abs = build_valu_cs(&[w0, w1]);

    let values: &[f64] = &[
        0.0,
        -0.0,
        1.0,
        -1.0,
        3.5,
        -123456.75,
        // Tie-to-even: even mantissa stays, odd mantissa rounds up.
        f64::from_bits(0x3FF0_0000_1000_0000), // 1.0 + 0.5 ulp(f32) -> 1.0
        f64::from_bits(0x3FF0_0000_3000_0000), // (1.0 + 1 ulp) + 0.5 ulp -> 1.0 + 2 ulp
        f64::from_bits(0x3FF0_0000_1000_0001), // > 0.5 ulp -> rounds up
        // Largest finite f32 and overflow to +Inf / -Inf.
        f64::from(f32::MAX),
        f64::from(f32::MAX) * 1.000_001,
        -f64::from(f32::MAX) * 1.000_001,
        1e300,
        // Subnormal range (exp64 in [874, 896]), including carry into smallest normal.
        f64::from(f32::MIN_POSITIVE),
        f64::from(f32::MIN_POSITIVE) * 0.5,
        f64::from(f32::MIN_POSITIVE) * 0.75,
        f64::from(f32::from_bits(0x007F_FFFF)),
        f64::from_bits(0x380F_FFFF_F000_0000), // max subnormal + 0.5 ulp -> min normal
        // exp64 == 873: exact 2^-150 ties to 0; strictly greater rounds to min subnormal (1).
        f64::from_bits(0x3690_0000_0000_0000),
        f64::from_bits(0x3690_0000_0000_0001),
        f64::from_bits(0xB690_0000_0000_0001),
        // Deep underflow -> +/-0.0.
        1e-200,
        -1e-200,
        // Infinities and NaNs.
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::from_bits(0x7FF8_0000_0000_0000), // +qNaN
        f64::from_bits(0x7FF0_0000_0000_0001), // +sNaN -> quieted
    ];
    let inputs: Vec<[u32; 4]> = values
        .iter()
        .map(|&x| {
            let b = x.to_bits();
            [b as u32, (b >> 32) as u32, 0, 0]
        })
        .collect();
    run_cases(&plain, &inputs, |backend, i, _, got| {
        let x = values[i];
        let want = (x as f32).to_bits();
        if x.is_nan() {
            assert!(
                f32::from_bits(got).is_nan() && (got & 0x0040_0000) != 0,
                "{backend}: v_cvt_f32_f64({:#018x}) = {got:#010x}, expected qNaN",
                x.to_bits(),
            );
        } else {
            assert_eq!(
                got, want,
                "{backend}: v_cvt_f32_f64({x} / {:#018x}) = {got:#010x}, want {want:#010x}",
                x.to_bits(),
            );
        }
    });

    // -|x| via VOP3 abs + neg modifiers.
    let mod_values: &[f64] = &[2.5, -2.5, 0.0, f64::INFINITY];
    let mod_in: Vec<[u32; 4]> = mod_values
        .iter()
        .map(|&x| {
            let b = x.to_bits();
            [b as u32, (b >> 32) as u32, 0, 0]
        })
        .collect();
    run_cases(&neg_abs, &mod_in, |backend, i, _, got| {
        let x = mod_values[i];
        let want = (-(x.abs()) as f32).to_bits();
        assert_eq!(
            got, want,
            "{backend}: v_cvt_f32_f64(-|{x}|) = {got:#010x}, want {want:#010x}",
        );
    });
}

#[test]
fn whole_wave_sections_keep_rounding_mode_changes() {
    let save = 0xBE86_3DC1; // s_or_saveexec_b32 s6, -1
    let restore = s_mov_b32(126, 6);
    let inputs = [[0x3F7F_FFFF, 0, 0, 0], [0xBF7F_FFFF, 0, 0, 0]];
    let convert = vop1(0x0A, 0, sgpr(0));

    let toward_zero = [save, 0xBFA4_000C, restore, convert]; // s_round_mode
    run_cases(&build_valu_cs(&toward_zero), &inputs, |backend, i, _, got| {
        assert_eq!(got & 0xffff, [0x3bff, 0xbbff][i], "{backend}");
    });

    let nearest = [
        save, 0xBFA4_000C, restore,
        save, 0xBA80_0881, 0, restore, // s_setreg_imm32_b32 HW_REG_MODE[3:2], 0
        convert,
    ];
    run_cases(&build_valu_cs(&nearest), &inputs, |backend, i, _, got| {
        assert_eq!(got & 0xffff, [0x3c00, 0xbc00][i], "{backend}");
    });
}

#[test]
fn whole_wave_f64_sum_and_cvt_f32_f64() {
    let s_or_saveexec_b32 =
        |sdst: u8, src0: u8| 0xBE80_0000 | (sdst as u32) << 16 | 0x3D << 8 | src0 as u32;
    let v_mov_dpp8 = |vdst: u8, vsrc: u8, sel: u32| [vop1(0x001, vdst, 0xE9), vsrc as u32 | (sel << 8)];
    let v_mov_row_mirror = |vdst: u8, vsrc: u8| {
        [
            vop1(0x001, vdst, 0xFA),
            vsrc as u32 | (0x140 << 8) | (1 << 19) | (0xF << 24) | (0xF << 28),
        ]
    };

    let mut words = Vec::new();
    words.push(s_mov_b32(5, 0x80));
    words.extend_from_slice(&s_load_dwordx4(8, 4));
    // Per-lane f64 input in v[6:7] = (s0, s1).
    words.push(vop1(0x001, 6, sgpr(0)));
    words.push(vop1(0x001, 7, sgpr(1)));
    // Whole-wave f64 sum over Wave32 with s_mov_b32 copy before EXEC restore.
    words.push(s_or_saveexec_b32(12, 0xC1));
    words.extend_from_slice(&vop3(0x101, 2, 0x80, vgpr(6), sgpr(12)));
    words.extend_from_slice(&vop3(0x101, 3, 0x80, vgpr(7), sgpr(12)));
    for sel in [14570689u32, 9658386, 2340] {
        words.extend_from_slice(&v_mov_dpp8(4, 2, sel));
        words.extend_from_slice(&v_mov_dpp8(5, 3, sel));
        words.extend_from_slice(&vop3(0x164, 2, vgpr(4), vgpr(2), 0)); // v_add_f64
    }
    words.extend_from_slice(&v_mov_row_mirror(4, 2));
    words.extend_from_slice(&v_mov_row_mirror(5, 3));
    words.extend_from_slice(&vop3(0x164, 2, vgpr(4), vgpr(2), 0));
    words.extend_from_slice(&vop3(0x378, 4, vgpr(2), 0x80, 0x80)); // v_permlanex16_b32
    words.extend_from_slice(&vop3(0x378, 5, vgpr(3), 0x80, 0x80));
    words.extend_from_slice(&vop3(0x164, 2, vgpr(4), vgpr(2), 0));
    words.extend_from_slice(&vop3(0x360, 14, vgpr(2), 0x80, 0)); // v_readlane_b32 s14, v2, 0
    words.extend_from_slice(&vop3(0x360, 15, vgpr(3), 0x80, 0)); // v_readlane_b32 s15, v3, 0
    words.push(s_mov_b32(16, 14));
    words.push(s_mov_b32(17, 15));
    words.push(s_mov_b32(126, 12)); // restore exec_lo
    words.push(vop1(0x00f, 0, sgpr(16))); // v_cvt_f32_f64 v0, s[16:17]
    words.extend_from_slice(&buffer_store_dword(0, 8, 0));
    words.push(S_ENDPGM);

    let code: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let native = NativeProgram {
        stage: HwStage::Cs,
        wave64: false,
        vgprs: 12,
        layout: vec![
            RootParam {
                root: RootType::Constants,
                table_offset_dwords: 0,
                sgprs: 4,
                base_register: 0,
                user_data: 0,
                slot: 0,
            },
            RootParam {
                root: RootType::Table,
                table_offset_dwords: 0,
                sgprs: 1,
                base_register: 0,
                user_data: 4,
                slot: 1,
            },
        ],
        used: vec![UsedResource {
            kind: ResourceType::Uav,
            root: RootType::Table,
            table_offset_dwords: 0,
            lower_bound: 0,
            stride: 0,
            dwords: 4,
            user_data: 4,
            slot: 1,
        }],
        io: StageIo::Cs(ComputeIo {
            rsrc2: 5 << 1,
            threads: [4, 1, 1],
        }),
        code,
    };

    let p = ir::build(&native.code, native.wave64, native.vgprs).expect("ir::build");
    let st = structure::structure(&p).expect("structure");
    let res =
        resource::track(&p, &native.layout, native.stage, Some(&st)).expect("resource::track");
    let io = io::raise(&p, &native).expect("io::raise");
    let lowered = lower::lower(&lower::Parts {
        native: &native,
        p: &p,
        st: &st,
        io: &io,
        res: &res,
        inputs: Vec::new(),
        outputs: Vec::new(),
        prims: Vec::new(),
        mesh_stride: 0,
    })
    .expect("lower");

    let shader = HostShader {
        ray_queries: Default::default(),
        stage: HwStage::Cs,
        dxil: lowered.dxil,
        user_data: lowered.user_data,
        samplers: lowered.samplers,
        static_samplers: Vec::new(),
        root_cbvs: lowered.root_cbvs,
        root_srvs: lowered.root_srvs,
        root_uavs: lowered.root_uavs,
        root_indexed_views: Vec::new(),
    };
    if let Ok(mut v) = validator::Validator::load(validator::Validator::default_path().as_deref()) {
        let mut copy = shader.dxil.clone();
        v.validate(&mut copy).expect("DXIL validation failed");
    }

    let cases: &[(f64, f32)] = &[(1.25, 5.0), (-0.75, -3.0)];
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    for (label, warp) in [("hardware", false), ("warp", true)] {
        let Ok(host) = Host::new(warp) else {
            continue;
        };
        let (root, pso) = match host.compute_pipeline(&shader) {
            Ok(p) => p,
            // WARP does not support fixed WaveSize(32) on SM 6.6.
            Err(e) if warp => {
                eprintln!("{label}: compute_pipeline skipped ({e})");
                continue;
            }
            Err(e) => panic!("{label}: compute_pipeline failed: {e}"),
        };
        for &(x, want) in cases {
            let b = x.to_bits();
            let inputs = [b as u32, (b >> 32) as u32, 0, 0];
            let mut ud = vec![0u32; shader.user_data_dwords().max(1) as usize];
            for u in &shader.user_data {
                ud[u.index as usize] = match (u.root, u.slot) {
                    (RootType::Constants, 0) => inputs[u.dword as usize],
                    (RootType::Table, 1) => 0,
                    other => panic!("unexpected user data {other:?}"),
                };
            }
            let out = host
                .dispatch(
                    &root,
                    &pso,
                    &Dispatch {
                        roots: vec![(0, Root::Constants(ud))],
                        views: &[View::RawUav(1)],
                        samplers: &[],
                        groups: [1, 1, 1],
                    },
                )
                .unwrap_or_else(|e| panic!("{label}: dispatch failed: {e}"));
            assert_eq!(
                out[0][0],
                want.to_bits(),
                "{label}: wave f64 sum({x}) = {:#010x}, want {:#010x}",
                out[0][0],
                want.to_bits(),
            );
        }
    }
}

/// Whether the hardware adapter is an AMD RDNA card's: what the translator
/// writes for one ([`super::rdna`]) holds there.
fn rdna_card() -> bool {
    use windows::Win32::Graphics::Direct3D12::*;
    use windows::Win32::Graphics::Dxgi::*;
    let Ok(host) = Host::new(false) else { return false };
    let mut waves = D3D12_FEATURE_DATA_D3D12_OPTIONS1::default();
    // SAFETY: plain queries.
    unsafe {
        let amd = CreateDXGIFactory2::<IDXGIFactory4>(DXGI_CREATE_FACTORY_FLAGS(0))
            .and_then(|f| f.EnumAdapterByLuid::<IDXGIAdapter1>(host.device.GetAdapterLuid()))
            .and_then(|a| a.GetDesc1())
            .is_ok_and(|d| d.VendorId == 0x1002);
        amd && host
            .device
            .CheckFeatureSupport(
                D3D12_FEATURE_D3D12_OPTIONS1,
                (&raw mut waves).cast(),
                size_of_val(&waves) as u32,
            )
            .is_ok()
            && waves.WaveLaneCountMin == 32
            && waves.WaveLaneCountMax == 64
    }
}

/// The forms written for the console's own kind of hardware give, on such a
/// card, what the ones spelled out for every host give; a legacy product's
/// zero may have the other sign.
#[test]
fn rdna_forms_give_what_the_spelled_out_ones_give() {
    if !rdna_card() {
        eprintln!("no RDNA card; skipped");
        return;
    }
    const ONE: u16 = 242;
    const MINUS_ONE: u16 = 243;
    let (a, b, c) = (vgpr(1), vgpr(2), vgpr(3));
    let saturated = vop3_mod(0x110, 5, vgpr(1), vgpr(1), 0, 0, 0, 0, true);
    let two = |x: [u32; 2], y: [u32; 2]| [x, y].concat();
    let bodies: [(&str, Vec<u32>, bool); 14] = [
        ("max", vop3(0x110, 0, a, b, 0).to_vec(), true),
        ("min", vop3(0x10F, 0, a, b, 0).to_vec(), true),
        ("max3", vop3(0x154, 0, a, b, c).to_vec(), true),
        ("min3", vop3(0x151, 0, a, b, c).to_vec(), true),
        ("med3 0 1", vop3(0x157, 0, a, 128, ONE).to_vec(), true),
        ("med3 1 0", vop3(0x157, 0, ONE, a, 128).to_vec(), true),
        ("med3 1 -1", vop3(0x157, 0, ONE, MINUS_ONE, a).to_vec(), true),
        ("fract", vec![vop1(0x020, 0, a)], true),
        ("mul_legacy", vop3(0x107, 0, a, b, 0).to_vec(), false),
        ("mul_legacy by itself", vop3(0x107, 0, a, a, 0).to_vec(), false),
        ("mul_legacy by a constant", vop3(0x107, 0, a, MINUS_ONE, 0).to_vec(), false),
        ("mul_legacy of a saturated", two(saturated, vop3(0x107, 0, vgpr(5), b, 0)), false),
        ("mad_legacy", vop3(0x140, 0, a, b, c).to_vec(), false),
        ("max of a mul_legacy", two(vop3(0x107, 5, a, b, 0), vop3(0x110, 0, vgpr(5), c, 0)), false),
    ];
    let numbers = [0.0f32, -0.0, 1.0, -1.0, 0.3, -2.5e-7, 3e38, f32::INFINITY, f32::NEG_INFINITY, f32::NAN];
    let mut cases = Vec::new();
    for (i, x) in numbers.iter().enumerate() {
        for (j, y) in numbers.iter().enumerate() {
            let z = numbers[(3 * i + j) % numbers.len()];
            cases.push([x.to_bits(), y.to_bits(), z.to_bits(), 0]);
        }
    }
    for (name, body, exact) in bodies {
        let mut got: Vec<Vec<u32>> = Vec::new();
        let mut written = Vec::new();
        for bits in [0, super::rdna::ALL] {
            lower::TEST_RDNA.set(Some(bits));
            let shader = build_valu_cs(&body);
            lower::TEST_RDNA.set(None);
            written.push(shader.dxil.clone());
            let mut all = Vec::new();
            run_cases_on(&shader, &cases, &[("hardware", false)], |_, _, _, r| all.push(r));
            got.push(all);
        }
        assert_ne!(written[0], written[1], "{name}: written alike");
        for (case, (&was, &is)) in cases.iter().zip(got[0].iter().zip(&got[1])) {
            let (x, y) = (f32::from_bits(was), f32::from_bits(is));
            let same = was == is || x.is_nan() && y.is_nan() || !exact && x == 0.0 && y == 0.0;
            assert!(same, "{name} of {:?}: {x} ({was:#x}), now {y} ({is:#x})", case.map(f32::from_bits));
        }
    }
}

/// MUBUF `op vdata, vaddr, s[srsrc:srsrc+3], 0 idxen`.
const fn mubuf_idxen(op: u8, vdata: u8, vaddr: u8, srsrc: u8) -> [u32; 2] {
    [
        0x38 << 26 | (op as u32) << 18 | 1 << 13,
        0x80 << 24 | ((srsrc as u32 >> 2) & 0x1F) << 16 | (vdata as u32) << 8 | vaddr as u32,
    ]
}

/// SMEM `s_load_dwordx4 s[dst:dst+3], s[base:base+1], byte_offset` (soffset = null).
const fn s_load_dwordx4_off(dst: u8, base: u8, byte_offset: u32) -> [u32; 2] {
    [
        0x3D << 26 | 0x02 << 18 | (dst as u32) << 6 | (base as u32 >> 1),
        (125 << 25) | (byte_offset & 0x1F_FFFF),
    ]
}

/// Builds a compute shader whose descriptors live in a `RootType::Table` at
/// `s4` (like `compute_graph_ops` and `ped_standard_head_cs`).
fn build_table_typed_cs(
    body: &[u32],
    used: Vec<UsedResource>,
) -> Result<HostShader, crate::ShaderError> {
    let mut words = Vec::new();
    words.push(s_mov_b32(5, 0x80)); // s5 = 0
    words.extend_from_slice(body);
    words.push(S_ENDPGM);
    let code: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let native = NativeProgram {
        stage: HwStage::Cs,
        wave64: false,
        vgprs: 8,
        layout: vec![RootParam {
            root: RootType::Table,
            table_offset_dwords: 0,
            sgprs: 1,
            base_register: 0,
            user_data: 4,
            slot: 0,
        }],
        used,
        io: StageIo::Cs(ComputeIo {
            rsrc2: 5 << 1, // 5 user SGPRs: s0..s4
            threads: [4, 1, 1],
        }),
        code,
    };
    let p = ir::build(&native.code, native.wave64, native.vgprs).expect("ir::build");
    let st = structure::structure(&p).expect("structure");
    let res =
        resource::track(&p, &native.layout, native.stage, Some(&st)).expect("resource::track");
    let io = io::raise(&p, &native).expect("io::raise");
    let lowered = lower::lower(&lower::Parts {
        native: &native,
        p: &p,
        st: &st,
        io: &io,
        res: &res,
        inputs: Vec::new(),
        outputs: Vec::new(),
        prims: Vec::new(),
        mesh_stride: 0,
    })?;
    let shader = HostShader {
        ray_queries: Default::default(),
        stage: HwStage::Cs,
        dxil: lowered.dxil,
        user_data: lowered.user_data,
        samplers: lowered.samplers,
        static_samplers: Vec::new(),
        root_cbvs: lowered.root_cbvs,
        root_srvs: lowered.root_srvs,
        root_uavs: lowered.root_uavs,
        root_indexed_views: res.root_indexed_views,
    };
    if let Ok(mut v) = validator::Validator::load(validator::Validator::default_path().as_deref()) {
        let mut copy = shader.dxil.clone();
        v.validate(&mut copy).expect("DXIL validation failed");
    }
    Ok(shader)
}

fn table_buffer(kind: ResourceType, entry: u32) -> UsedResource {
    UsedResource {
        kind,
        root: RootType::Table,
        table_offset_dwords: 8 * entry,
        lower_bound: 0,
        stride: 0,
        dwords: 4,
        user_data: 4,
        slot: 0,
    }
}

#[test]
fn cbv_byte_and_halfword_loads_read_the_addressed_bytes() {
    let mut body = s_load_dwordx4_off(8, 4, 0).to_vec(); // input at table[0]
    body.extend(s_load_dwordx4_off(12, 4, 32)); // raw UAV at table[1]
    // Each thread reads at byte 12 + thread id. Thread 3's halfword spans
    // two 16-byte constant-buffer rows. Keep all four results in v[2:5].
    for (dst, op) in [(2, 0x08), (3, 0x09), (4, 0x0a), (5, 0x0b)] {
        body.extend([0xe000_1000 | op << 18 | 12, 0x8002_0000 | dst << 8]);
    }
    body.push(0x340c_0084); // v_lshlrev_b32 v6, 4, v0
    body.extend([0xe078_1000, 0x8003_0206]); // store v[2:5] at byte v6
    let mut data = [0u32; 64]; // one 256-byte D3D12 CBV
    data[3] = 0x807f_fe01;
    data[4] = 0x1234_56ab;
    let expected = [
        1, 1, 0xfe01, 0xffff_fe01,
        0xfe, 0xffff_fffe, 0x7ffe, 0x7ffe,
        0x7f, 0x7f, 0x807f, 0xffff_807f,
        0x80, 0xffff_ff80, 0xab80, 0xffff_ab80,
    ];
    let raw = View::Buffer { data: &data, stride: super::host::Stride::Raw };
    for (kind, input) in [(ResourceType::Srv, raw), (ResourceType::Cbv, View::Cbv(&data))] {
        let used = vec![table_buffer(kind, 0), table_buffer(ResourceType::Uav, 1)];
        let shader = build_table_typed_cs(&body, used).expect("lower");
        let results = super::waterfall_tests::run(&shader, &[input, View::RawUav(16)]);
        assert!(!results.is_empty(), "no SM 6.6 device available");
        for (backend, words) in results {
            assert_eq!(words, expected, "{backend} {kind:?} readback");
        }
    }
}

#[test]
fn cbv_writes_report_the_instruction_offset() {
    for op in [0x18, 0x32] { // buffer_store_byte and buffer_atomic_add
        let mut body = s_load_dwordx4_off(8, 4, 0).to_vec();
        body.extend([0xe000_1000 | op << 18, 0x8002_0000]);
        let used = vec![table_buffer(ResourceType::Cbv, 0)];
        assert!(matches!(
            build_table_typed_cs(&body, used),
            Err(crate::ShaderError::Unsupported { offset: 12, what: "a write through a constant buffer view" })
        ), "opcode {op:#x}");
    }
}

/// `compute_graph_ops` (facial lip-sync & wrapped submesh solver) binds
/// `R16G16B16A16_UINT` / `R16_UINT` UAVs via `RootType::Table` (which on NVIDIA
/// are snapshotted into dynamic descriptor slots) and reads/writes FP16 bit
/// patterns with `buffer_load_format_d16_xyzw` and `buffer_store_format_d16_xyzw`.
/// Verify bit-exact round-trips for UINT, SINT, and FLOAT views (including
/// non-zero table offsets matching dynamic descriptor snapshots) on hardware
/// GPU and WARP.
#[test]
fn typed_d16_table_uav_roundtrip_uint_sint_and_float() {
    use windows::Win32::Graphics::Dxgi::Common::{
        DXGI_FORMAT_R16G16B16A16_FLOAT, DXGI_FORMAT_R16G16B16A16_SINT,
        DXGI_FORMAT_R16G16B16A16_UINT,
    };
    let _serial = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let mut body = Vec::new();
    // s[8:11] = table[0] (src typed UAV), s[12:15] = table[1] (dst typed UAV),
    // s[16:19] = table[2] (raw UAV dump of loaded v[2:3]).
    body.extend_from_slice(&s_load_dwordx4_off(8, 4, 0));
    body.extend_from_slice(&s_load_dwordx4_off(12, 4, 32));
    body.extend_from_slice(&s_load_dwordx4_off(16, 4, 64));
    // buffer_load_format_d16_xyzw v[2:3], v0, s[8:11], 0 idxen (op 0x83)
    body.extend_from_slice(&mubuf_idxen(0x83, 2, 0, 8));
    // buffer_store_format_d16_xyzw v[2:3], v0, s[12:15], 0 idxen (op 0x87)
    body.extend_from_slice(&mubuf_idxen(0x87, 2, 0, 12));
    // Also dump thread 0's loaded v[2:3] into raw UAV (table[2]) to verify the load itself.
    // v4 = v0 << 3 (byte offset = thread * 8)
    body.push(0x3408_0083); // v_lshlrev_b32 v4, 3, v0
    // buffer_store_dwordx2 v[2:3], v4, s[16:19], 0 offen (op 0x1D, offen bit 12)
    body.extend_from_slice(&[
        0x38 << 26 | 0x1D << 18 | 1 << 12,
        0x80 << 24 | (16u32 >> 2) << 16 | (2u32 << 8) | 4u32,
    ]);
    let used = (0..3u32)
        .map(|k| UsedResource {
            kind: ResourceType::Uav,
            root: RootType::Table,
            table_offset_dwords: k * 8,
            lower_bound: k,
            stride: 4,
            dwords: 4,
            user_data: 4,
            slot: 0,
        })
        .collect();
    let shader = build_table_typed_cs(&body, used).expect("lower");
    assert!(
        shader.root_srvs.contains(&super::SLOT_TABLE_STRIDES),
        "table typed d16 shader should request SLOT_TABLE_STRIDES"
    );
    assert!(
        !shader.root_srvs.contains(&super::SLOT_STRIDES),
        "table-only shader must not trigger the bindless SLOT_STRIDES sweep"
    );

    // 4 elements x 4 u16 channels = 8 u32 dwords.
    // Includes FP16 subnormal (0x0001), -0.0 (0x8000), 1.0 (0x3C00), -1.0 (0xBC00),
    // NaN (0x7E00), max u16 (0xFFFF), and arbitrary patterns.
    let uint_bits: [u32; 8] = [
        0x3C00_0001, 0x7E00_BC00,
        0xFFFF_8000, 0xABCD_1234,
        0x0002_0000, 0x7BFF_FBFF,
        0xDEAD_BEEF, 0xCAFE_BABE,
    ];
    let sint_bits: [u32; 8] = [
        0xFFFF_8000, 0x7FFF_0001,
        0xC000_0000, 0x8001_7FFE,
        0xFFFF_FFFF, 0x0000_0000,
        0xFEDC_BA98, 0x7654_3210,
    ];
    // Normal finite FP16 values that round-trip cleanly through f32.
    let float_bits: [u32; 8] = [
        0x4000_3C00, 0x3800_BC00, // 1.0, 2.0, -1.0, 0.5
        0xC200_3400, 0x4500_0000, // 0.25, -3.0, 0.0, 5.0
        0x3E00_BE00, 0x4400_C400, // -1.5, 1.5, -4.0, 4.0
        0x3C00_0000, 0x4200_C000, // 0.0, 1.0, -2.0, 3.0
    ];
    let zeros = [0u32; 8];

    let cases = [
        ("R16G16B16A16_UINT @0", DXGI_FORMAT_R16G16B16A16_UINT, 8 | super::VIEW_INTEGER, &uint_bits, 0u32),
        ("R16G16B16A16_UINT @3 (dynamic offset)", DXGI_FORMAT_R16G16B16A16_UINT, 8 | super::VIEW_INTEGER, &uint_bits, 3u32),
        ("R16G16B16A16_SINT @0", DXGI_FORMAT_R16G16B16A16_SINT, 8 | super::VIEW_INTEGER | super::VIEW_SIGNED, &sint_bits, 0u32),
        ("R16G16B16A16_FLOAT @0", DXGI_FORMAT_R16G16B16A16_FLOAT, 8, &float_bits, 0u32),
    ];

    for (backend, warp) in [("hardware", false), ("warp", true)] {
        let Ok(host) = Host::new(warp) else { continue };
        let (root, pso) = host
            .compute_pipeline(&shader)
            .unwrap_or_else(|e| panic!("{backend}: compute_pipeline failed: {e}"));
        for &(label, format, stride_word, input, base_slot) in &cases {
            let mut views = Vec::new();
            let mut strides = Vec::new();
            for _ in 0..base_slot {
                views.push(View::RawUav(1));
                strides.push(0u32);
            }
            let uav_base = base_slot as usize;
            views.push(View::TypedUav { data: input, format, elem_bytes: 8 });
            strides.push(stride_word);
            views.push(View::TypedUav { data: &zeros, format, elem_bytes: 8 });
            strides.push(stride_word);
            views.push(View::RawUav(8));
            strides.push(1);

            let mut ud = vec![0u32; shader.user_data_dwords().max(1) as usize];
            for u in &shader.user_data {
                if u.root == RootType::Table && u.slot == 0 {
                    ud[u.index as usize] = base_slot * 32;
                }
            }
            let out = host
                .dispatch(
                    &root,
                    &pso,
                    &Dispatch {
                        roots: vec![
                            (0, Root::Constants(ud)),
                            (1, Root::View { srv: true, data: strides }),
                        ],
                        views: &views,
                        samplers: &[],
                        groups: [1, 1, 1],
                    },
                )
                .unwrap_or_else(|e| panic!("{backend} {label}: dispatch failed: {e}"));
            assert_eq!(
                out[uav_base + 2],
                input,
                "{backend} {label}: buffer_load_format_d16_xyzw mismatch"
            );
            assert_eq!(
                out[uav_base + 1],
                input,
                "{backend} {label}: buffer_store_format_d16_xyzw mismatch"
            );
        }
    }
}

/// Non-`d16` typed loads (`buffer_load_format_x`) are used by
/// `CS_BlendshapeTranslationsHSSGraphOutputExtract` (reading `HSSGraphOut`
/// `R16_UINT`) and `CS_PedStandardSkinning_*` (reading bone indices). Verify
/// exact integer bits for `R16_UINT`, `R16_SINT`, and `R32_UINT`.
#[test]
fn typed_non_d16_table_load_preserves_integer_bits() {
    use windows::Win32::Graphics::Dxgi::Common::{
        DXGI_FORMAT_R16_SINT, DXGI_FORMAT_R16_UINT, DXGI_FORMAT_R32_UINT,
    };
    let _serial = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let mut body = Vec::new();
    // s[8:11] = table[0] (src typed SRV), s[12:15] = table[1] (raw UAV out)
    body.extend_from_slice(&s_load_dwordx4_off(8, 4, 0));
    body.extend_from_slice(&s_load_dwordx4_off(12, 4, 32));
    // buffer_load_format_x v2, v0, s[8:11], 0 idxen (op 0x00)
    body.extend_from_slice(&mubuf_idxen(0x00, 2, 0, 8));
    // v4 = v0 << 2 (byte offset = thread * 4)
    body.push(0x3408_0082); // v_lshlrev_b32 v4, 2, v0
    // buffer_store_dword v2, v4, s[12:15], 0 offen (op 0x1C, offen bit 12)
    body.extend_from_slice(&[
        0x38 << 26 | 0x1C << 18 | 1 << 12,
        0x80 << 24 | (12u32 >> 2) << 16 | (2u32 << 8) | 4u32,
    ]);
    let used = vec![
        UsedResource {
            kind: ResourceType::Srv,
            root: RootType::Table,
            table_offset_dwords: 0,
            lower_bound: 0,
            stride: 4,
            dwords: 4,
            user_data: 4,
            slot: 0,
        },
        UsedResource {
            kind: ResourceType::Uav,
            root: RootType::Table,
            table_offset_dwords: 8,
            lower_bound: 1,
            stride: 4,
            dwords: 4,
            user_data: 4,
            slot: 0,
        },
    ];
    let shader = build_table_typed_cs(&body, used).expect("lower");
    // Non-d16 typed loads stay untouched (no SLOT_TABLE_STRIDES root SRV, no
    // CFG branches) so non-d16 pixel/mesh/particle/skinning shaders keep
    // identical DXIL and pipeline cache keys while still preserving raw bits.
    assert!(
        !shader.root_srvs.contains(&super::SLOT_TABLE_STRIDES),
        "non-d16 typed load should not add SLOT_TABLE_STRIDES"
    );

    let r16_data = [0x3C00_0001u32, 0xFFFF_BC00u32];
    let r32_data = [0xDEAD_BEEFu32, 0x0000_0001, 0x8000_0000, 0x7FFF_FFFF];
    let cases: [(&str, _, u32, &[u32], [u32; 4]); 3] = [
        (
            "R16_UINT",
            DXGI_FORMAT_R16_UINT,
            2,
            &r16_data,
            [0x0001, 0x3C00, 0xBC00, 0xFFFF],
        ),
        (
            "R16_SINT",
            DXGI_FORMAT_R16_SINT,
            2,
            &r16_data,
            [0x0001, 0x3C00, 0xFFFF_BC00, 0xFFFF_FFFF],
        ),
        (
            "R32_UINT",
            DXGI_FORMAT_R32_UINT,
            4,
            &r32_data,
            r32_data,
        ),
    ];

    for (backend, warp) in [("hardware", false), ("warp", true)] {
        let Ok(host) = Host::new(warp) else { continue };
        let (root, pso) = host
            .compute_pipeline(&shader)
            .unwrap_or_else(|e| panic!("{backend}: compute_pipeline failed: {e}"));
        for &(label, format, elem_bytes, input, want) in &cases {
            let views = [
                View::Buffer {
                    data: input,
                    stride: super::host::Stride::Format(format, elem_bytes),
                },
                View::RawUav(4),
            ];
            let mut ud = vec![0u32; shader.user_data_dwords().max(1) as usize];
            for u in &shader.user_data {
                if u.root == RootType::Table && u.slot == 0 {
                    ud[u.index as usize] = 0;
                }
            }
            let out = host
                .dispatch(
                    &root,
                    &pso,
                    &Dispatch {
                        roots: vec![(0, Root::Constants(ud))],
                        views: &views,
                        samplers: &[],
                        groups: [1, 1, 1],
                    },
                )
                .unwrap_or_else(|e| panic!("{backend} {label}: dispatch failed: {e}"));
            assert_eq!(out[0], want, "{backend} {label}: buffer_load_format_x mismatch");
        }
    }
}

#[test]
fn sdwa_16bit_dst_unused_sext_sign_extends_word0() {
    // SDWA dst_sel: 4 = WORD_0, 5 = WORD_1.
    // SDWA dst_unused: 0 = UNUSED_PAD, 1 = UNUSED_SEXT, 2 = UNUSED_PRESERVE.
    // Pre-seed v0 from v4 (0xABCD_1234) so UNUSED_SEXT/UNUSED_PAD/UNUSED_PRESERVE
    // are distinguishable from each other.
    let seed = 0xABCD_1234u32;

    // v_cvt_i16_f16_sdwa v0, v1 dst_sel:WORD_0 dst_unused:UNUSED_SEXT src0_sel:WORD_0
    let mut body = vec![vop1(0x001, 0, vgpr(4))];
    body.extend_from_slice(&vop1_sdwa(0x053, 0, 1, 4, 1, 4));
    let cvt_sext = build_valu_cs(&body);
    let cvt_cases: &[(u32, u32)] = &[
        (0xBC00, 0xFFFF_FFFF), // -1.0 -> -1i16 sign-extended to -1i32
        (0xF800, 0xFFFF_8000), // -32768.0 -> -32768i16 sign-extended
        (0x3C00, 0x0000_0001), // +1.0 -> +1i16 zero-extended (old v0 upper bits cleared)
        (0x7BFF, 0x0000_7FFF), // +65504.0 -> saturated +32767i16
        (0x0000, 0x0000_0000), // 0.0 -> 0
    ];
    let cvt_in: Vec<[u32; 4]> = cvt_cases.iter().map(|&(x, _)| [x, 0, 0, seed]).collect();
    run_cases(&cvt_sext, &cvt_in, |backend, i, inp, got| {
        let want = cvt_cases[i].1;
        assert_eq!(
            got, want,
            "{backend}: v_cvt_i16_f16_sdwa({:#06x}, WORD_0, UNUSED_SEXT) = {got:#010x}, want {want:#010x}",
            inp[0],
        );
    });

    // v_cvt_norm_i16_f16_sdwa v0, v1 dst_sel:WORD_0 dst_unused:UNUSED_SEXT src0_sel:WORD_1
    let mut body = vec![vop1(0x001, 0, vgpr(4))];
    body.extend_from_slice(&vop1_sdwa(0x063, 0, 1, 4, 1, 5));
    let norm_sext = build_valu_cs(&body);
    let norm_cases: &[(u32, u32)] = &[
        (0xBC00_3C00, 0xFFFF_8001), // high half -1.0 -> -32767i16 sign-extended
        (0x3C00_BC00, 0x0000_7FFF), // high half +1.0 -> +32767i16
    ];
    let norm_in: Vec<[u32; 4]> = norm_cases.iter().map(|&(x, _)| [x, 0, 0, seed]).collect();
    run_cases(&norm_sext, &norm_in, |backend, i, inp, got| {
        let want = norm_cases[i].1;
        assert_eq!(
            got, want,
            "{backend}: v_cvt_norm_i16_f16_sdwa({:#010x}, WORD_0, UNUSED_SEXT) = {got:#010x}, want {want:#010x}",
            inp[0],
        );
    });

    // v_add_f16_sdwa v0, v1, v2 dst_sel:WORD_0 dst_unused:UNUSED_SEXT src0_sel:WORD_0 src1_sel:WORD_0
    let mut body = vec![vop1(0x001, 0, vgpr(4))];
    body.extend_from_slice(&vop2_sdwa(0x32, 0, 1, 2, (4, 1), [4, 4]));
    let add_sext = build_valu_cs(&body);
    let add_cases: &[(u32, u32, u32)] = &[
        (0xBC00, 0xC000, 0xFFFF_C200), // -1.0 + -2.0 = -3.0 (0xC200, bit 15 set -> sign-extended)
        (0x3C00, 0x4000, 0x0000_4200), // +1.0 + +2.0 = +3.0 (0x4200, bit 15 clear)
    ];
    let add_in: Vec<[u32; 4]> = add_cases.iter().map(|&(a, b, _)| [a, b, 0, seed]).collect();
    run_cases(&add_sext, &add_in, |backend, i, inp, got| {
        let want = add_cases[i].2;
        assert_eq!(
            got, want,
            "{backend}: v_add_f16_sdwa({:#06x}, {:#06x}, WORD_0, UNUSED_SEXT) = {got:#010x}, want {want:#010x}",
            inp[0], inp[1],
        );
    });

    // Regression check for the other dst_sel / dst_unused modes on v_cvt_i16_f16_sdwa(-1.0):
    // WORD_0 + UNUSED_PAD -> 0x0000_FFFF, WORD_0 + UNUSED_PRESERVE -> 0xABCD_FFFF,
    // WORD_1 + UNUSED_PAD / UNUSED_SEXT -> 0xFFFF_0000 (bits below WORD_1 pad with 0),
    // WORD_1 + UNUSED_PRESERVE -> 0xFFFF_1234, DWORD -> 0x0000_FFFF.
    let modes: &[(u8, u8, u32)] = &[
        (4, 0, 0x0000_FFFF),
        (4, 2, 0xABCD_FFFF),
        (5, 0, 0xFFFF_0000),
        (5, 1, 0xFFFF_0000),
        (5, 2, 0xFFFF_1234),
        (6, 0, 0x0000_FFFF),
    ];
    for &(dst_sel, dst_unused, want) in modes {
        let mut body = vec![vop1(0x001, 0, vgpr(4))];
        body.extend_from_slice(&vop1_sdwa(0x053, 0, 1, dst_sel, dst_unused, 4));
        let shader = build_valu_cs(&body);
        run_cases(&shader, &[[0xBC00, 0, 0, seed]], |backend, _, _, got| {
            assert_eq!(
                got, want,
                "{backend}: v_cvt_i16_f16_sdwa(-1.0, dst_sel={dst_sel}, dst_unused={dst_unused}) = {got:#010x}, want {want:#010x}",
            );
        });
    }
}

/// `v_mov_b32` and `v_cndmask_b32` source modifiers (`abs`/`neg`) are bitwise
/// sign-bit operations on 32-bit patterns (preserving denormals, `-0.0`, and
/// NaN payloads/signaling bits), unless float output modifiers (`clamp`/`omod`)
/// are active on `v_mov_b32`.
#[test]
fn v_mov_and_cndmask_b32_modifiers_are_bitwise() {
    let vmov_e64 = |abs: u8, neg: u8, clamp: bool, omod: u8| -> [u32; 2] {
        [
            0x35 << 26 | 0x181 << 16 | u32::from(clamp) << 15 | (u32::from(abs) & 7) << 8,
            (u32::from(neg) & 7) << 29 | (u32::from(omod) & 3) << 27 | u32::from(vgpr(1)),
        ]
    };
    let vmov_sdwa = |src_sel: u8, sext: bool, abs: bool, neg: bool| -> [u32; 2] {
        [
            vop1(0x001, 0, 0xF9),
            u32::from(abs) << 21
                | u32::from(neg) << 20
                | u32::from(sext) << 19
                | (u32::from(src_sel) & 7) << 16
                | 6 << 8
                | 1,
        ]
    };

    let patterns: &[u32] = &[
        0x0000_0000, // +0.0
        0x8000_0000, // -0.0
        0x3F80_0000, // +1.0
        0xBF80_0000, // -1.0
        0x7F80_0000, // +inf
        0xFF80_0000, // -inf
        0x0000_0001, // smallest +denorm
        0x8000_0001, // smallest -denorm
        0x007F_FFFF, // largest +denorm
        0x807F_FFFF, // largest -denorm
        0x7F80_0001, // +sNaN
        0xFF80_0001, // -sNaN
        0x7FC0_1234, // +qNaN with payload
        0xFFC0_1234, // -qNaN with payload
    ];
    let inputs: Vec<[u32; 4]> = patterns.iter().map(|&x| [x, 0, 0, 0]).collect();

    type BitwiseCase = ([u32; 2], fn(u32) -> u32, &'static str);
    let bitwise_cases: &[BitwiseCase] = &[
        (vmov_e64(0, 1, false, 0), |x| x ^ 0x8000_0000, "e64 -v1"),
        (vmov_e64(1, 0, false, 0), |x| x & 0x7FFF_FFFF, "e64 |v1|"),
        (vmov_e64(1, 1, false, 0), |x| x | 0x8000_0000, "e64 -|v1|"),
        (
            vmov_sdwa(6, false, false, true),
            |x| x ^ 0x8000_0000,
            "sdwa -v1",
        ),
        (
            vmov_sdwa(4, false, false, true),
            |x| (x & 0xFFFF) ^ 0x8000_0000,
            "sdwa -v1.w0",
        ),
        (
            vmov_sdwa(0, true, true, false),
            |x| ((x as i8 as i32) as u32) & 0x7FFF_FFFF,
            "sdwa |sext(v1.b0)|",
        ),
    ];

    for &(inst, expected, label) in bitwise_cases {
        let shader = build_valu_cs(&inst);
        run_cases(&shader, &inputs, |backend, _, inp, got| {
            let want = expected(inp[0]);
            assert_eq!(
                got, want,
                "{backend}: {label}({:#010x}) = {got:#010x}, want {want:#010x}",
                inp[0]
            );
        });
    }

    // Float output modifiers (`clamp` + `omod = mul:2`) take the negated bits as f32.
    let float_shader = build_valu_cs(&vmov_e64(0, 1, true, 1));
    let float_cases: &[(u32, u32)] = &[
        ((-0.25f32).to_bits(), 0.5f32.to_bits()),
        ((-0.75f32).to_bits(), 1.0f32.to_bits()),
        ((0.25f32).to_bits(), 0.0f32.to_bits()),
    ];
    let float_inputs: Vec<[u32; 4]> = float_cases.iter().map(|&(x, _)| [x, 0, 0, 0]).collect();
    run_cases(&float_shader, &float_inputs, |backend, i, inp, got| {
        let want = float_cases[i].1;
        assert_eq!(
            got, want,
            "{backend}: e64 -v1 clamp mul:2 ({:#010x}) = {got:#010x}, want {want:#010x}",
            inp[0]
        );
    });

    // `v_cndmask_b32_e64 v0, -v1, |v2|, vcc`: select `-v1` when v3 == 0, `|v2|` when v3 != 0.
    let cndmask_body: [u32; 3] = [
        0x7C00_0000 | (0xC5 << 17) | (3 << 9) | 0x80, // v_cmp_ne_u32_e32 vcc, 0, v3
        0x35 << 26 | 0x101 << 16 | (2 << 8), // VOP3 v_cndmask_b32 v0, abs=0b010 (src1)
        (1 << 29) | (106 << 18) | (u32::from(vgpr(2)) << 9) | u32::from(vgpr(1)), // neg=0b001 (src0), src2=vcc_lo (106)
    ];
    let cndmask_shader = build_valu_cs(&cndmask_body);
    let mut cndmask_inputs: Vec<[u32; 4]> = Vec::new();
    for &x in patterns {
        cndmask_inputs.push([x, 0x1234_5678, 0, 0]);
        cndmask_inputs.push([0x1234_5678, x, 1, 0]);
    }
    run_cases(&cndmask_shader, &cndmask_inputs, |backend, _, inp, got| {
        let want = if inp[2] == 0 {
            inp[0] ^ 0x8000_0000
        } else {
            inp[1] & 0x7FFF_FFFF
        };
        assert_eq!(
            got, want,
            "{backend}: v_cndmask_b32_e64(cond={}, {:#010x}, {:#010x}) = {got:#010x}, want {want:#010x}",
            inp[2], inp[0], inp[1]
        );
    });
}

#[test]
fn rcp_arcp_matches_rdna2_accuracy_and_specials() {
    // v_rcp_f32 v0, v1 (VOP1 opcode 0x02a).
    let shader = build_valu_cs(&[vop1(0x02a, 0, vgpr(1))]);
    let inputs: &[f32] = &[
        1.0,
        -1.0,
        2.0,
        -0.5,
        3.0,
        -7.0,
        0.123_456_79,
        1e-20,
        1e20,
        0.0,
        -0.0,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NAN,
    ];
    let cases: Vec<[u32; 4]> = inputs.iter().map(|&x| [x.to_bits(), 0, 0, 0]).collect();
    run_cases(&shader, &cases, |backend, i, _, got| {
        let x = inputs[i];
        let y = f32::from_bits(got);
        if x.is_nan() {
            assert!(y.is_nan(), "{backend}: v_rcp_f32(NaN) = {y} ({got:#010x})");
        } else if x == 0.0 {
            let want = if x.is_sign_negative() { f32::NEG_INFINITY } else { f32::INFINITY };
            assert_eq!(got, want.to_bits(), "{backend}: v_rcp_f32({x:?}) = {y:?} ({got:#010x})");
        } else if x.is_infinite() {
            let want = if x.is_sign_negative() { -0.0f32 } else { 0.0f32 };
            assert_eq!(got, want.to_bits(), "{backend}: v_rcp_f32({x:?}) = {y:?} ({got:#010x})");
        } else {
            let exact = 1.0f32 / x;
            let ulp = got.abs_diff(exact.to_bits());
            assert!(
                ulp <= 1,
                "{backend}: v_rcp_f32({x}) = {y} ({got:#010x}), exact {exact} ({:#010x}), ulp={ulp}",
                exact.to_bits(),
            );
        }
    });
}

mod cost_checks;

/// SOP1 `op sdst, src0`.
const fn sop1(op: u8, sdst: u8, src0: u8) -> u32 {
    0xBE80_0000 | (sdst as u32) << 16 | (op as u32) << 8 | src0 as u32
}

#[test]
fn scalar_sign_extension_takes_the_low_byte_or_half() {
    let cases = [
        [0x0000_007F, 0, 0, 0],
        [0x0000_0080, 0, 0, 0],
        [0x1234_80FF, 0, 0, 0],
        [0xFFFF_7F00, 0, 0, 0],
        [0xABCD_8000, 0, 0, 0],
        [u32::MAX, 0, 0, 0],
    ];
    // (opcode, expected): s_sext_i32_i8 and s_sext_i32_i16 s16, s0.
    type Sext = fn(u32) -> u32;
    let sexts: [(u8, Sext); 2] = [
        (0x19, |a| a as u8 as i8 as i32 as u32),
        (0x1A, |a| a as u16 as i16 as i32 as u32),
    ];
    for (opcode, expect) in sexts {
        let shader = build_valu_cs(&[
            sop1(opcode, 16, 0),
            vop1(1, 0, sgpr(16)), // v_mov_b32 v0, s16
        ]);
        run_cases(&shader, &cases, |backend, _, inputs, got| {
            assert_eq!(
                got,
                expect(inputs[0]),
                "{backend}, opcode {opcode:#x}, {inputs:x?}"
            );
        });
    }
}

#[test]
fn scalar_absolute_difference_wraps_and_sets_scc() {
    let cases = [
        [5, 3, 0, 0],
        [3, 5, 0, 0],
        [7, 7, 0, 0],
        [(-4i32) as u32, 6, 0, 0],
        [i32::MIN as u32, 1, 0, 0],
        [i32::MAX as u32, (-1i32) as u32, 0, 0],
        [i32::MIN as u32, i32::MAX as u32, 0, 0],
    ];
    // The ISA's definition: the wrapped difference, negated when negative.
    let expect = |a: u32, b: u32| {
        let d = (a as i32).wrapping_sub(b as i32);
        if d < 0 {
            d.wrapping_neg() as u32
        } else {
            d as u32
        }
    };
    let shader = build_valu_cs(&[
        sop2(0x2C, 16, 0, 1), // s_absdiff_i32 s16, s0, s1
        0x8511_8081,          // s_cselect_b32 s17, 1, 0
        vop1(1, 0, sgpr(16)), // v_mov_b32 v0, s16
        vop1(1, 1, sgpr(17)), // v_mov_b32 v1, s17
        buffer_store_dword(1, 8, 4)[0],
        buffer_store_dword(1, 8, 4)[1],
    ]);
    run_buffer_cases_on(
        &shader,
        &cases,
        &[("hardware", false), ("warp", true)],
        2,
        |backend, _, inputs, got| {
            let want = expect(inputs[0], inputs[1]);
            assert_eq!(got, [want, (want != 0) as u32], "{backend}: {inputs:x?}");
        },
    );
}

#[test]
fn sixteen_bit_multiply_add_reads_the_selected_halves() {
    let cases = [
        [0x0003_0002, 0x0005_0007, 100, 0],
        [0xFFFF_8000, 0x7FFF_FFFF, 1, 0],
        [0x1234_FFFE, 0x8001_0003, (-10i32) as u32, 0],
        [0xFFFF_FFFF, 0xFFFF_FFFF, 0, 0],
    ];
    fn lo(x: u32) -> u32 {
        x & 0xFFFF
    }
    fn hi(x: u32) -> u32 {
        x >> 16
    }
    fn signed(x: u32) -> u32 {
        x as u16 as i16 as i32 as u32
    }
    // (opcode, op_sel for src0 and src1, expected).
    type Mad = fn(u32, u32, u32) -> u32;
    let mads: [(u16, u32, Mad); 4] = [
        (0x373, 0, |a, b, c| {
            lo(a).wrapping_mul(lo(b)).wrapping_add(c)
        }),
        (0x373, 3, |a, b, c| {
            hi(a).wrapping_mul(hi(b)).wrapping_add(c)
        }),
        (0x375, 0, |a, b, c| {
            signed(lo(a)).wrapping_mul(signed(lo(b))).wrapping_add(c)
        }),
        (0x375, 1, |a, b, c| {
            signed(hi(a)).wrapping_mul(signed(lo(b))).wrapping_add(c)
        }),
    ];
    for (opcode, op_sel, expect) in mads {
        let [w0, w1] = vop3(opcode, 0, sgpr(0), sgpr(1), vgpr(1));
        let shader = build_valu_cs(&[
            vop1(1, 1, sgpr(2)), // v_mov_b32 v1, s2
            w0 | op_sel << 11,
            w1,
        ]);
        run_cases(&shader, &cases, |backend, _, inputs, got| {
            assert_eq!(
                got,
                expect(inputs[0], inputs[1], inputs[2]),
                "{backend}, opcode {opcode:#x}, op_sel {op_sel}, {inputs:x?}"
            );
        });
    }
}

#[test]
fn ldexp_keeps_every_factor_normal() {
    // (a, n): results that are normal f32 (no denormal-mode question), with
    // exponents whose halves alone would overflow or underflow a factor,
    // and exponents past the clamp.
    let pairs: [(f32, i32); 14] = [
        (2f32.powi(-140), 260), // review case: -> 2^120, not +inf
        (2f32.powi(120), -256), // review case: -> 2^-136 or a flushed 0
        (1.0, 0),
        (1.5, 10),
        (-3.0, -5),
        (f32::from_bits(0x0080_0000) * 1.5, 252), // 1.5 * 2^-126 -> 1.5 * 2^126
        (2f32.powi(126), -250),                   // -> 2^-124
        (2f32.powi(-120), 240),                   // -> 2^120
        (2f32.powi(120), -240),                   // -> 2^-120
        (1.0, 128),                               // overflows: +inf
        (-1.0, 1000),                             // past the clamp: -inf
        (1.0, -1000),                             // past the clamp: 0
        (f32::INFINITY, -50),
        (0.0, 200),
    ];
    let cases: Vec<[u32; 4]> = pairs
        .iter()
        .map(|&(a, n)| [a.to_bits(), n as u32, 0, 0])
        .collect();
    let shader = build_valu_cs(&[
        vop3(0x362, 0, sgpr(0), sgpr(1), 0)[0], // v_ldexp_f32 v0, s0, s1
        vop3(0x362, 0, sgpr(0), sgpr(1), 0)[1],
    ]);
    run_cases(&shader, &cases, |backend, i, _, got| {
        let (a, n) = pairs[i];
        let want = (a as f64 * 2f64.powi(n.clamp(-300, 300))) as f32;
        let got = f32::from_bits(got);
        // A denormal input or result may be flushed to a zero of its sign.
        let flushed = (a.is_subnormal() || want.is_subnormal())
            && got == 0.0
            && got.is_sign_negative() == want.is_sign_negative();
        assert!(
            got.to_bits() == want.to_bits() || flushed,
            "{backend}: ldexp({a:e}, {n}) = {got:e}, not {want:e}"
        );
    });
}

#[test]
fn v_cmp_class_f32_matches_rdna2() {
    let build_mod = |abs0: bool, neg0: bool| {
        let [mut w0, mut w1] = vop3(0x088, 6, vgpr(1), vgpr(2), 0);
        if abs0 {
            w0 |= 1 << 8;
        }
        if neg0 {
            w1 |= 1 << 29;
        }
        let sel = vop3(0x101, 0, 0x80, 0x81, sgpr(6));
        build_valu_cs(&[w0, w1, sel[0], sel[1]])
    };
    let plain = build_mod(false, false);
    let neg = build_mod(false, true);
    let abs = build_mod(true, false);
    let abs_neg = build_mod(true, true);

    // SDWA: v_cmp_class_f32_sdwa s6, -v1, v2 src0_sel:WORD_0 src1_sel:DWORD.
    // Zero-extending WORD_0 of 0xDEAD_0001 yields +denormal 0x0000_0001;
    // bitwise `neg` must flip bit 31 to -denormal 0x8000_0001 (class 4),
    // not flush under FTZ to -0.0 (class 5).
    let sdwa_w0 = 0x7C00_0000 | 0x088 << 17 | 2 << 9 | 0xF9;
    let sdwa_ext = 1 | 6 << 8 | 1 << 15 | 4 << 16 | 1 << 20 | 6 << 24;
    let sel = vop3(0x101, 0, 0x80, 0x81, sgpr(6));
    let sdwa_word0_neg = build_valu_cs(&[sdwa_w0, sdwa_ext, sel[0], sel[1]]);

    let classes: &[(u32, u32)] = &[
        (0x7F80_0001, 0), // +sNaN (quiet bit 0x0040_0000 clear)
        (0xFFBF_FFFF, 0), // -sNaN
        (0x7FC0_0000, 1), // +qNaN
        (0xFFC0_0001, 1), // -qNaN
        (0xFF80_0000, 2), // -inf
        (0xBF80_0000, 3), // -normal (-1.0)
        (0x8000_0001, 4), // -denormal
        (0x8000_0000, 5), // -0.0
        (0x0000_0000, 6), // +0.0
        (0x0000_0001, 7), // +denormal
        (0x3F80_0000, 8), // +normal (+1.0)
        (0x7F80_0000, 9), // +inf
    ];
    let classify = |bits: u32| -> u32 {
        let exp = (bits >> 23) & 0xFF;
        let mant = bits & 0x007F_FFFF;
        let sign = bits >> 31;
        if exp == 0xFF && mant != 0 {
            u32::from(mant & 0x0040_0000 != 0)
        } else {
            let pos = if exp == 0xFF {
                9
            } else if exp == 0 {
                if mant == 0 { 6 } else { 7 }
            } else {
                8
            };
            if sign != 0 { 11 - pos } else { pos }
        }
    };

    for (label, cs, xform) in [
        ("plain", &plain, (|b: u32| b) as fn(u32) -> u32),
        ("neg", &neg, |b| b ^ 0x8000_0000),
        ("abs", &abs, |b| b & 0x7FFF_FFFF),
        ("abs+neg", &abs_neg, |b| (b & 0x7FFF_FFFF) ^ 0x8000_0000),
    ] {
        let mut cases = Vec::new();
        for &(bits, base_cls) in classes {
            if label == "plain" {
                assert_eq!(classify(bits), base_cls);
            }
            let cls = classify(xform(bits));
            cases.push(([bits, 1u32 << cls, 0, 0], 1u32));
            cases.push(([bits, 0x3FF & !(1u32 << cls), 0, 0], 0u32));
        }
        let inputs: Vec<[u32; 4]> = cases.iter().map(|c| c.0).collect();
        run_cases(cs, &inputs, |backend, i, inp, got| {
            let want = cases[i].1;
            assert_eq!(
                got, want,
                "{backend}: v_cmp_class_f32[{label}]({:#010x}, {:#05x}) = {got}, want {want}",
                inp[0], inp[1],
            );
        });
    }

    let sdwa_cases: &[([u32; 4], u32)] = &[
        ([0xDEAD_0001, 1 << 4, 0, 0], 1), // -denormal
        ([0xDEAD_0001, 1 << 5, 0, 0], 0), // must not flush to -0.0
        ([0xBEEF_0000, 1 << 5, 0, 0], 1), // -0.0
    ];
    let sdwa_in: Vec<[u32; 4]> = sdwa_cases.iter().map(|c| c.0).collect();
    run_cases(&sdwa_word0_neg, &sdwa_in, |backend, i, inp, got| {
        let want = sdwa_cases[i].1;
        assert_eq!(
            got, want,
            "{backend}: v_cmp_class_f32_sdwa(-word0({:#010x}), {:#05x}) = {got}, want {want}",
            inp[0], inp[1],
        );
    });
}

#[test]
fn add_scc_carry_in_table_and_code_addresses_runs_on_host() {
    // Load the UAV descriptor through `s_add_u32 lo, s4, 0` + `src_scc` in
    // the high half (`s_add_u32 s7, 0/src_scc, src_scc/0` and `s_mov_b32 s7, src_scc`).
    for (hi_inst, add_k) in [
        (0x8007_FD80u32, 1u32), // s_add_u32 s7, 0, src_scc
        (0x8007_80FD, 2),       // s_add_u32 s7, src_scc, 0
        (0xBE87_03FD, 3),       // s_mov_b32 s7, src_scc
    ] {
        let shader = build_valu_cs(&[
            0x8006_8004,                         // s_add_u32 s6, s4, 0
            hi_inst,                             // s7 = 0 + SCC
            0xF408_0203,                         // s_load_dwordx4 s[8:11], s[6:7], null
            0xFA00_0000,                         // ^
            0x25 << 25 | 1 << 9 | (128 + add_k), // v_add_nc_u32 v0, add_k, v1
        ]);
        run_cases(&shader, &[[10, 0, 0, 0]], |backend, _, _, got| {
            assert_eq!(got, 10 + add_k, "{backend}: {hi_inst:#010x}");
        });
    }

    // `CODE` table: `s_getpc_b64 s[6:7]` + `s_add_u32 s6, s6, 32` + `s_add_u32 s7, s7, src_scc`.
    let mut words = vec![s_mov_b32(5, 0x80)];
    words.extend_from_slice(&s_load_dwordx4(8, 4));
    words.extend_from_slice(&[
        0xBE86_1F00,              // s_getpc_b64 s[6:7] (returns P + 4)
        0x8006_A006,              // s_add_u32 s6, s6, 32 (points right after S_ENDPGM)
        0x8007_FD07,              // s_add_u32 s7, s7, src_scc
        0xF400_0303,              // s_load_dword s12, s[6:7], null
        0xFA00_0000,              // ^
        vop1(0x001, 0, sgpr(12)), // v_mov_b32 v0, s12
    ]);
    words.extend_from_slice(&buffer_store_dword(0, 8, 0));
    words.push(S_ENDPGM);
    words.push(0xCAFE_BABE);

    let code: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let native = NativeProgram {
        stage: HwStage::Cs,
        wave64: false,
        vgprs: 16,
        layout: vec![
            RootParam {
                root: RootType::Constants,
                table_offset_dwords: 0,
                sgprs: 4,
                base_register: 0,
                user_data: 0,
                slot: 0,
            },
            RootParam {
                root: RootType::Table,
                table_offset_dwords: 0,
                sgprs: 1,
                base_register: 0,
                user_data: 4,
                slot: 1,
            },
        ],
        used: vec![UsedResource {
            kind: ResourceType::Uav,
            root: RootType::Table,
            table_offset_dwords: 0,
            lower_bound: 0,
            stride: 0,
            dwords: 4,
            user_data: 4,
            slot: 1,
        }],
        io: StageIo::Cs(ComputeIo {
            rsrc2: 5 << 1,
            threads: [1, 1, 1],
        }),
        code,
    };
    let p = ir::build(&native.code, native.wave64, native.vgprs).unwrap();
    let st = structure::structure(&p).unwrap();
    let res = resource::track(&p, &native.layout, native.stage, Some(&st)).unwrap();
    let io = io::raise(&p, &native).unwrap();
    let lowered = lower::lower(&lower::Parts {
        native: &native,
        p: &p,
        st: &st,
        io: &io,
        res: &res,
        inputs: Vec::new(),
        outputs: Vec::new(),
        prims: Vec::new(),
        mesh_stride: 0,
    })
    .unwrap();
    let shader = HostShader {
        stage: HwStage::Cs,
        dxil: lowered.dxil,
        user_data: lowered.user_data,
        samplers: lowered.samplers,
        static_samplers: Vec::new(),
        root_cbvs: lowered.root_cbvs,
        root_srvs: lowered.root_srvs,
        root_uavs: lowered.root_uavs,
        root_indexed_views: res.root_indexed_views,
        ray_queries: Default::default(),
    };
    if let Ok(mut v) = validator::Validator::load(validator::Validator::default_path().as_deref()) {
        let mut copy = shader.dxil.clone();
        v.validate(&mut copy).expect("DXIL validation failed");
    }
    run_cases(&shader, &[[0; 4]], |backend, _, _, got| {
        assert_eq!(got, 0xCAFE_BABE, "{backend}");
    });
}

/// SMEM `s_load_dwordx4` (count 2) or `s_load_dwordx8` (count 3) with byte offset.
const fn smem_load(count_code: u8, dst: u8, base: u8, byte_off: u32) -> [u32; 2] {
    [
        0x3D << 26 | (count_code as u32) << 18 | (dst as u32) << 6 | (base as u32 >> 1),
        125 << 25 | (byte_off & 0x1F_FFFF),
    ]
}

/// MIMG instruction (`dim` 3 = CUBE).
const fn mimg_cube(
    op: u8,
    vdata: u8,
    vaddr: u8,
    srsrc: u8,
    ssamp: u8,
    dmask: u8,
    a16: bool,
) -> [u32; 2] {
    [
        0x3C << 26 | (op as u32) << 18 | (dmask as u32) << 8 | 3 << 3,
        (vaddr as u32)
            | (vdata as u32) << 8
            | ((srsrc as u32 >> 2) & 0x1F) << 16
            | ((ssamp as u32 >> 2) & 0x1F) << 21
            | (a16 as u32) << 30,
    ]
}

/// Builds a 1-thread compute shader with root constants `s0..s3` copied into
/// `v1..v4`, SRV 0 (`s[8:15]`) at view heap index 0, raw UAV (`s[20:23]`) at
/// view heap index 1, and point-clamp sampler (`s[16:19]`) at sampler index 0.
/// `body` writes `uav_dwords` result dwords starting at `v0`.
fn build_cube_cs(body: &[u32], uav_dwords: u8) -> HostShader {
    let mut words = Vec::new();
    // Copy user SGPR s5 (sampler table) into s6 before zeroing s5 for s[4:5].
    words.push(s_mov_b32(6, 5));
    words.push(s_mov_b32(7, 0x80));
    words.push(s_mov_b32(5, 0x80));
    words.extend_from_slice(&smem_load(0x03, 8, 4, 0));
    words.extend_from_slice(&smem_load(0x02, 16, 6, 0));
    words.extend_from_slice(&smem_load(0x02, 20, 4, 32));
    for i in 0..4u8 {
        words.push(vop1(0x001, i + 1, sgpr(i)));
    }
    words.extend_from_slice(body);
    for k in 0..uav_dwords {
        words.extend_from_slice(&buffer_store_dword(k, 20, 4 * u16::from(k)));
    }
    words.push(S_ENDPGM);

    let code: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let native = NativeProgram {
        stage: HwStage::Cs,
        wave64: false,
        vgprs: 16,
        layout: vec![
            RootParam {
                root: RootType::Constants,
                table_offset_dwords: 0,
                sgprs: 4,
                base_register: 0,
                user_data: 0,
                slot: 0,
            },
            RootParam {
                root: RootType::Table,
                table_offset_dwords: 0,
                sgprs: 1,
                base_register: 0,
                user_data: 4,
                slot: 1,
            },
            RootParam {
                root: RootType::Table,
                table_offset_dwords: 0,
                sgprs: 1,
                base_register: 0,
                user_data: 5,
                slot: 2,
            },
        ],
        used: vec![
            UsedResource {
                kind: ResourceType::Srv,
                root: RootType::Table,
                table_offset_dwords: 0,
                lower_bound: 0,
                stride: 0,
                dwords: 8,
                user_data: 4,
                slot: 1,
            },
            UsedResource {
                kind: ResourceType::Uav,
                root: RootType::Table,
                table_offset_dwords: 8,
                lower_bound: 0,
                stride: 0,
                dwords: 4,
                user_data: 4,
                slot: 1,
            },
            UsedResource {
                kind: ResourceType::Sampler,
                root: RootType::Table,
                table_offset_dwords: 0,
                lower_bound: 0,
                stride: 0,
                dwords: 4,
                user_data: 5,
                slot: 2,
            },
        ],
        io: StageIo::Cs(ComputeIo {
            rsrc2: 6 << 1,
            threads: [1, 1, 1],
        }),
        code,
    };

    let p = ir::build(&native.code, native.wave64, native.vgprs).expect("ir::build");
    let st = structure::structure(&p).expect("structure");
    let res =
        resource::track(&p, &native.layout, native.stage, Some(&st)).expect("resource::track");
    let io = io::raise(&p, &native).expect("io::raise");
    let lowered = lower::lower(&lower::Parts {
        native: &native,
        p: &p,
        st: &st,
        io: &io,
        res: &res,
        inputs: Vec::new(),
        outputs: Vec::new(),
        prims: Vec::new(),
        mesh_stride: 0,
    })
    .expect("lower");

    let shader = HostShader {
        stage: HwStage::Cs,
        dxil: lowered.dxil,
        user_data: lowered.user_data,
        samplers: lowered.samplers,
        static_samplers: Vec::new(),
        root_cbvs: lowered.root_cbvs,
        root_srvs: lowered.root_srvs,
        root_uavs: lowered.root_uavs,
        root_indexed_views: res.root_indexed_views,
        ray_queries: Default::default(),
    };

    if let Ok(mut v) = validator::Validator::load(validator::Validator::default_path().as_deref()) {
        let mut copy = shader.dxil.clone();
        let ours = copy[4..20].to_vec();
        v.validate(&mut copy).expect("DXIL validation failed");
        assert_eq!(copy[4..20], ours[..], "container hash mismatch");
    }

    shader
}

/// Runs `shader` on every SM 6.6 adapter (`Host::adapters`, including hardware
/// GPUs and WARP) with `srv` at heap index 0 and a raw UAV of `uav_dwords` at
/// heap index 1.
fn run_cube_cases(
    shader: &HostShader,
    srv: View,
    uav_dwords: u32,
    cases: &[[u32; 4]],
    mut check: impl FnMut(&str, usize, [u32; 4], &[u32]),
) {
    use windows::Win32::Graphics::Direct3D12::*;
    let samplers = [D3D12_SAMPLER_DESC {
        Filter: D3D12_FILTER_MIN_MAG_MIP_POINT,
        AddressU: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
        AddressV: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
        AddressW: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
        MaxAnisotropy: 1,
        MaxLOD: f32::MAX,
        ..Default::default()
    }];
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let adapters = Host::adapters();
    assert!(
        !adapters.is_empty(),
        "no SM 6.6 hardware or WARP device available"
    );
    let views = [srv, View::RawUav(uav_dwords)];
    for (label, host) in &adapters {
        eprintln!("cube test adapter: {label}");
        let (root, pso) = host
            .compute_pipeline(shader)
            .unwrap_or_else(|e| panic!("{label}: compute_pipeline failed: {e}"));
        for (i, &inputs) in cases.iter().enumerate() {
            let mut ud = vec![0u32; shader.user_data_dwords().max(1) as usize];
            for u in &shader.user_data {
                ud[u.index as usize] = match (u.root, u.slot) {
                    (RootType::Constants, 0) => inputs[u.dword as usize],
                    (RootType::Table, 1 | 2) => 0,
                    other => panic!("unexpected user data {other:?}"),
                };
            }
            let out = host
                .dispatch(
                    &root,
                    &pso,
                    &Dispatch {
                        roots: vec![(0, Root::Constants(ud))],
                        views: &views,
                        samplers: &samplers,
                        groups: [1, 1, 1],
                    },
                )
                .unwrap_or_else(|e| panic!("{label}: dispatch failed: {e}"));
            check(label, i, inputs, &out[0]);
        }
    }
}

#[test]
fn cube_array_samples_layers_faces_and_clamped_ids() {
    // 2-cube array (12 faces, 4x4 per face): each texel encodes layer, face
    // and (x, y) in RGBA so both layer/face selection and s/t direction
    // reconstruction are checked on every face of every layer.
    let mut texels = Vec::with_capacity(12 * 16);
    for layer in 0..2u32 {
        for face in 0..6u32 {
            for y in 0..4u32 {
                for x in 0..4u32 {
                    texels.push([
                        (10 * layer + face) as f32,
                        x as f32,
                        y as f32,
                        (100 + layer) as f32,
                    ]);
                }
            }
        }
    }

    // v1 = s, v2 = t, v3 = layer, v4 = face:
    // v_fma_f32 v3, v3, 8.0, v4  (VOP3 0x14b, src1 = literal 0x4100_0000)
    // image_sample_lz v[0:3], v[1:3], s[8:15], s[16:19] dmask:0xf dim:CUBE
    let [fma_w0, fma_w1] = vop3(0x14b, 3, vgpr(3), 255, vgpr(4));
    let [img_w0, img_w1] = mimg_cube(0x27, 0, 1, 8, 16, 0xF, false);
    let shader = build_cube_cs(&[fma_w0, fma_w1, 0x4100_0000, img_w0, img_w1], 4);

    // Centre of texel (x=2, y=1) in [1, 2] face space: 1.0 + (idx + 0.5) / 4.0.
    let (s, t) = (1.625f32.to_bits(), 1.375f32.to_bits());
    let mut cases = Vec::new();
    let mut expected = Vec::new();
    for layer in 0..2u32 {
        // Faces 0..=5 plus out-of-range 6 and 7, which clamp to face 5 (-Z)
        // of the same layer on RDNA2.
        for face in 0..8u32 {
            cases.push([s, t, (layer as f32).to_bits(), (face as f32).to_bits()]);
            expected.push((layer, face.min(5)));
        }
    }
    run_cube_cases(
        &shader,
        View::CubeArray(4, 2, &texels),
        4,
        &cases,
        |backend, i, inp, got| {
            let (layer, clamped_face) = expected[i];
            let want_r = (10 * layer + clamped_face) as f32;
            let got_rgba = [got[0], got[1], got[2], got[3]].map(f32::from_bits);
            assert_eq!(
                got_rgba,
                [want_r, 2.0, 1.0, (100 + layer) as f32],
                "{backend}: layer={} face={} got {got_rgba:?}",
                f32::from_bits(inp[2]),
                f32::from_bits(inp[3]),
            );
        },
    );

    // Literal-operand reproducer: v3 = 10.0 (layer 1, face 2 = +Y)
    // with no v_fma in the shader still infers TextureCubeArray and reads 12.0.
    let const_face = build_cube_cs(
        &[
            0x7E02_02FF,
            0x3FC0_0000, // v_mov_b32 v1, 1.5
            0x7E04_02FF,
            0x3FC0_0000, // v_mov_b32 v2, 1.5
            0x7E06_02FF,
            0x4120_0000, // v_mov_b32 v3, 10.0
            mimg_cube(0x27, 0, 1, 8, 16, 0x1, false)[0],
            mimg_cube(0x27, 0, 1, 8, 16, 0x1, false)[1],
        ],
        1,
    );
    run_cube_cases(
        &const_face,
        View::CubeArray(4, 2, &texels),
        1,
        &[[0; 4]],
        |backend, _, _, got| {
            assert_eq!(
                f32::from_bits(got[0]),
                12.0,
                "{backend}: constant face 10.0"
            );
        },
    );
}

#[test]
fn cube_samples_bare_faces_on_plain_cube_view() {
    // Plain 1-cube view (`D3D12_SRV_DIMENSION_TEXTURECUBE`): a bare face
    // operand stays `TextureCube` (kind 5) without regressing single cubes.
    let mut texels = Vec::with_capacity(6 * 16);
    for face in 0..6u32 {
        for _ in 0..16 {
            texels.push([face as f32, 0.0, 0.0, 1.0]);
        }
    }
    let [img_w0, img_w1] = mimg_cube(0x27, 0, 1, 8, 16, 0x1, false);
    let shader = build_cube_cs(&[img_w0, img_w1], 1);
    let mid = 1.5f32.to_bits();
    let cases: Vec<[u32; 4]> = (0..8u32)
        .map(|f| [mid, mid, (f as f32).to_bits(), 0])
        .collect();
    run_cube_cases(
        &shader,
        View::Cube(4, 1, &texels),
        1,
        &cases,
        |backend, f, _, got| {
            let want = f.min(5) as f32;
            assert_eq!(
                f32::from_bits(got[0]),
                want,
                "{backend}: plain cube face {f}"
            );
        },
    );
}

#[test]
fn cube_array_gather_and_resinfo_match_rdna2() {
    // 3-cube array (18 faces, 4x4 per face): texel = 100 * layer + 10 * face + y * 4 + x.
    let mut texels = Vec::with_capacity(18 * 16);
    for layer in 0..3u32 {
        for face in 0..6u32 {
            for y in 0..4u32 {
                for x in 0..4u32 {
                    texels.push([(100 * layer + 10 * face + y * 4 + x) as f32; 4]);
                }
            }
        }
    }

    // `image_gather4_lz` (0x47, dmask 1) with `v_fma_f32 v3, v3, 8.0, v4`.
    let [fma_w0, fma_w1] = vop3(0x14b, 3, vgpr(3), 255, vgpr(4));
    let [gat_w0, gat_w1] = mimg_cube(0x47, 0, 1, 8, 16, 0x1, false);
    let gather_cs = build_cube_cs(&[fma_w0, fma_w1, 0x4100_0000, gat_w0, gat_w1], 4);
    // At s = t = 1.5 (centre of the 4x4 face, footprint across texels (1,1)..(2,2)),
    // all four gathered texels come from the requested (layer, face) and sum to
    // 4 * (100 * layer + 10 * face) + (5 + 6 + 9 + 10) = 400 * layer + 40 * face + 30.
    let mid = 1.5f32.to_bits();
    let gather_cases = [
        ([mid, mid, 0.0f32.to_bits(), 0.0f32.to_bits()], 0, 0),
        ([mid, mid, 1.0f32.to_bits(), 2.0f32.to_bits()], 1, 2),
        ([mid, mid, 2.0f32.to_bits(), 5.0f32.to_bits()], 2, 5),
    ];
    let g_in: Vec<[u32; 4]> = gather_cases.iter().map(|c| c.0).collect();
    run_cube_cases(
        &gather_cs,
        View::CubeArray(4, 3, &texels),
        4,
        &g_in,
        |backend, i, _, got| {
            let (_, layer, face) = gather_cases[i];
            let vals = [got[0], got[1], got[2], got[3]].map(f32::from_bits);
            let sum: f32 = vals.iter().sum();
            let want_sum = (400 * layer + 40 * face + 30) as f32;
            assert_eq!(
                sum, want_sum,
                "{backend}: gather4 layer={layer} face={face} got {vals:?}"
            );
        },
    );

    // Standalone `image_get_resinfo v[0:3], v1, s[8:15] dmask:0xf dim:CUBE`:
    // RDNA2 returns [width, height, 6 * cubes, levels] = [4, 4, 18, 1] for 3 cubes,
    // and [4, 4, 12, 1] for 2 cubes.
    let [res_w0, res_w1] = mimg_cube(0x0e, 0, 1, 8, 0, 0xF, false);
    let resinfo_cs = build_cube_cs(&[res_w0, res_w1], 4);
    run_cube_cases(
        &resinfo_cs,
        View::CubeArray(4, 3, &texels),
        4,
        &[[0; 4]],
        |backend, _, _, got| {
            assert_eq!(&got[..4], &[4, 4, 18, 1], "{backend}: 3-cube resinfo");
        },
    );
    run_cube_cases(
        &resinfo_cs,
        View::CubeArray(4, 2, &texels[..12 * 16]),
        4,
        &[[0; 4]],
        |backend, _, _, got| {
            assert_eq!(&got[..4], &[4, 4, 12, 1], "{backend}: 2-cube resinfo");
        },
    );
}

/// Three-XOR swaps on a descriptor table SGPR (via `vcc_lo`, then `s_xor_b64`)
/// preserve its root origin across lowering and run on hardware and WARP.
#[test]
fn three_xor_swap_tracks_table_through_vcc_and_64bit_pair() {
    let mut words = vec![
        s_mov_b32(12, 4),         // s12 = s4 (descriptor table)
        s_mov_b32(106, 193),      // vcc_lo = -1
        sop2(0x12, 12, 12, 106),  // s_xor_b32 s12, s12, vcc_lo
        sop2(0x12, 106, 12, 106), // s_xor_b32 vcc_lo, s12, vcc_lo
        sop2(0x12, 12, 12, 106),  // s_xor_b32 s12, s12, vcc_lo
        s_mov_b32(14, 106),       // s14 = vcc_lo (descriptor table)
        s_mov_b32(15, 0x80),      // s15 = 0
        s_mov_b32(16, 0x80),      // s16 = 0
        s_mov_b32(17, 0x80),      // s17 = 0
        sop2(0x13, 14, 14, 16),   // s_xor_b64 s[14:15], s[14:15], s[16:17]
        sop2(0x13, 16, 14, 16),   // s_xor_b64 s[16:17], s[14:15], s[16:17]
        sop2(0x13, 14, 14, 16),   // s_xor_b64 s[14:15], s[14:15], s[16:17]
    ];
    words.extend_from_slice(&s_load_dwordx4(8, 16));
    words.push(vop1(0x001, 0, sgpr(0))); // v_mov_b32 v0, s0
    words.extend_from_slice(&buffer_store_dword(0, 8, 0));
    words.push(S_ENDPGM);

    let code: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let native = NativeProgram {
        stage: HwStage::Cs,
        wave64: false,
        vgprs: 16,
        layout: vec![
            RootParam {
                root: RootType::Constants,
                table_offset_dwords: 0,
                sgprs: 4,
                base_register: 0,
                user_data: 0,
                slot: 0,
            },
            RootParam {
                root: RootType::Table,
                table_offset_dwords: 0,
                sgprs: 1,
                base_register: 0,
                user_data: 4,
                slot: 1,
            },
        ],
        used: vec![UsedResource {
            kind: ResourceType::Uav,
            root: RootType::Table,
            table_offset_dwords: 0,
            lower_bound: 0,
            stride: 0,
            dwords: 4,
            user_data: 4,
            slot: 1,
        }],
        io: StageIo::Cs(ComputeIo {
            rsrc2: 5 << 1,
            threads: [1, 1, 1],
        }),
        code,
    };

    let p = ir::build(&native.code, native.wave64, native.vgprs).unwrap();
    let st = structure::structure(&p).unwrap();
    let res = resource::track(&p, &native.layout, native.stage, Some(&st)).unwrap();
    let io = io::raise(&p, &native).unwrap();
    let lowered = lower::lower(&lower::Parts {
        native: &native,
        p: &p,
        st: &st,
        io: &io,
        res: &res,
        inputs: Vec::new(),
        outputs: Vec::new(),
        prims: Vec::new(),
        mesh_stride: 0,
    })
    .unwrap();

    let shader = HostShader {
        stage: HwStage::Cs,
        dxil: lowered.dxil,
        user_data: lowered.user_data,
        samplers: lowered.samplers,
        static_samplers: Vec::new(),
        root_cbvs: lowered.root_cbvs,
        root_srvs: lowered.root_srvs,
        root_uavs: lowered.root_uavs,
        root_indexed_views: res.root_indexed_views,
        ray_queries: Default::default(),
    };
    if let Ok(mut v) = validator::Validator::load(validator::Validator::default_path().as_deref()) {
        let mut copy = shader.dxil.clone();
        v.validate(&mut copy).expect("DXIL validation failed");
    }

    run_cases(&shader, &[[0xCAFE_BEEF, 0, 0, 0]], |backend, _, _, got| {
        assert_eq!(got, 0xCAFE_BEEF, "{backend}");
    });
}

#[test]
fn global_loads_keep_each_lanes_offset_after_exec_is_restored() {
    // The first load covers lanes 0-15, which all add 128 to their
    // offset. After restoring EXEC, lanes 16-31 still read at lane * 4.
    let words: &[u32] = &[
        s_mov_b32(4, 2),    // s4 = s2 (UAV table)
        s_mov_b32(5, 0x80), // s5 = 0
        s_load_dwordx4(8, 4)[0],
        s_load_dwordx4(8, 4)[1],
        0x3402_0082, // v_lshlrev_b32 v1, 2, v0 (byte offset = lane * 4)
        0x3408_0082, // v_lshlrev_b32 v4, 2, v0 (UAV byte offset = lane * 4)
        0x7E04_0280, // v_mov_b32 v2, 0
        0x7D88_0090, // v_cmp_gt_u32 vcc_lo, 16, v0
        0xBE94_3C6A, // s_and_saveexec_b32 s20, vcc_lo
        0x4A02_02FF,
        128, // v_add_nc_u32 v1, 128, v1
        0xDC30_8100,
        0x0200_0001, // global_load_dword v2, v1, s[0:1] offset:256
        0xBEFE_0314, // s_mov_b32 exec_lo, s20
        0xDC30_8000,
        0x0300_0001, // global_load_dword v3, v1, s[0:1]
        0xBF8C_3F70, // s_waitcnt vmcnt(0)
        0xE070_1000,
        0x8002_0204, // buffer_store_dword v2, v4, s[8:11], 0 offen
        0xE070_1080,
        0x8002_0304, // buffer_store_dword v3, v4, s[8:11], 0 offen offset:128
        S_ENDPGM,
    ];
    let native = NativeProgram {
        stage: HwStage::Cs,
        wave64: false,
        vgprs: 5,
        layout: vec![
            RootParam {
                root: RootType::Descriptor,
                table_offset_dwords: 0,
                sgprs: 2,
                base_register: 0,
                user_data: 0,
                slot: 0,
            },
            RootParam {
                root: RootType::Table,
                table_offset_dwords: 0,
                sgprs: 1,
                base_register: 0,
                user_data: 2,
                slot: 1,
            },
        ],
        used: vec![
            UsedResource {
                kind: ResourceType::Srv,
                root: RootType::Descriptor,
                table_offset_dwords: 0,
                lower_bound: 0,
                stride: 0,
                dwords: 2,
                user_data: 0,
                slot: 0,
            },
            UsedResource {
                kind: ResourceType::Uav,
                root: RootType::Table,
                table_offset_dwords: 0,
                lower_bound: 0,
                stride: 0,
                dwords: 4,
                user_data: 2,
                slot: 1,
            },
        ],
        io: StageIo::Cs(ComputeIo {
            rsrc2: 3 << 1,
            threads: [32, 1, 1],
        }),
        code: words.iter().flat_map(|w| w.to_le_bytes()).collect(),
    };
    let p = ir::build(&native.code, native.wave64, native.vgprs).expect("ir::build");
    let st = structure::structure(&p).expect("structure");
    let res = resource::track(&p, &native.layout, native.stage, Some(&st)).expect("track");
    let io = io::raise(&p, &native).expect("io");
    let lowered = lower::lower(&lower::Parts {
        native: &native,
        p: &p,
        st: &st,
        io: &io,
        res: &res,
        inputs: Vec::new(),
        outputs: Vec::new(),
        prims: Vec::new(),
        mesh_stride: 0,
    })
    .expect("lower");
    let shader = HostShader {
        stage: HwStage::Cs,
        dxil: lowered.dxil,
        user_data: lowered.user_data,
        samplers: lowered.samplers,
        static_samplers: Vec::new(),
        root_cbvs: lowered.root_cbvs,
        root_srvs: lowered.root_srvs,
        root_uavs: lowered.root_uavs,
        root_indexed_views: res.root_indexed_views,
        ray_queries: Default::default(),
    };
    if let Ok(mut v) = validator::Validator::load(validator::Validator::default_path().as_deref()) {
        v.validate(&mut shader.dxil.clone())
            .expect("DXIL validation failed");
    }
    let srv_data: Vec<u32> = (0..112u32).map(|i| 0x1000 + i).collect();
    let mut want = vec![0u32; 64];
    for lane in 0..32 {
        if lane < 16 {
            want[lane] = srv_data[96 + lane];
            want[32 + lane] = srv_data[32 + lane];
        } else {
            want[lane] = 0;
            want[32 + lane] = srv_data[lane];
        }
    }
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let mut ran = 0;
    for (label, warp) in [("hardware", false), ("warp", true)] {
        let Ok(host) = Host::new(warp) else {
            continue;
        };
        let (root, pso) = host.compute_pipeline(&shader).expect("pipeline");
        let out = host
            .dispatch(
                &root,
                &pso,
                &Dispatch {
                    roots: vec![
                        (
                            0,
                            Root::Constants(vec![0; shader.user_data_dwords().max(1) as usize]),
                        ),
                        (
                            1,
                            Root::View {
                                srv: true,
                                data: srv_data.clone(),
                            },
                        ),
                    ],
                    views: &[View::RawUav(64)],
                    samplers: &[],
                    groups: [1, 1, 1],
                },
            )
            .unwrap_or_else(|e| panic!("{label}: dispatch: {e}"));
        assert_eq!(out[0], want, "{label}");
        ran += 1;
    }
    assert!(ran > 0, "neither hardware nor WARP SM 6.6 device available");
}
