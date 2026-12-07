//! The title's XAudio2 engine, measured (`LARP_AUDIO_GLITCHES=1`; off: the title's
//! imports of `xaudio2_9.dll` go to the host's DLL untouched, as before).
//!
//! The title makes its engine with `XAudio2Create` (ordinal 1, on the console and
//! in the host's `xaudio2_9.dll`). Measured, the call goes to the host's DLL as
//! ever, and the engine it gives is kept (one reference of ours, so it cannot go
//! away under the reader). A thread of ours asks each kept engine every five
//! seconds for its performance data and writes a line when the engine missed a
//! quantum since the last ask: `GlitchesSinceEngineStarted` grows when the
//! engine's own processing thread could not mix in time, the crackle of a PC
//! whose cores are all busy. A line a minute sums it up, also when nothing broke.
#![allow(non_snake_case)]

use std::ffi::c_void;
use std::sync::{Mutex, OnceLock};

use crate::{HleExport, HleModule, hle_export};

type Create = unsafe extern "system" fn(*mut *mut c_void, u32, u32) -> i32;
type CreateVersioned = unsafe extern "system" fn(*mut *mut c_void, u32, u32, u32) -> i32;
type AddRef = unsafe extern "system" fn(*mut c_void) -> u32;
type GetPerformanceData = unsafe extern "system" fn(*mut c_void, *mut PerformanceData);

/// `XAUDIO2_PERFORMANCE_DATA`.
#[repr(C)]
#[derive(Default, Clone, Copy)]
struct PerformanceData {
    audio_cycles_since_last_query: u64,
    total_cycles_since_last_query: u64,
    minimum_cycles_per_quantum: u32,
    maximum_cycles_per_quantum: u32,
    memory_usage_in_bytes: u32,
    current_latency_in_samples: u32,
    glitches_since_engine_started: u32,
    active_source_voice_count: u32,
    total_source_voice_count: u32,
    active_submix_voice_count: u32,
    active_resampler_count: u32,
    active_matrix_mix_count: u32,
    active_xma_source_voices: u32,
    active_xma_streams: u32,
}

/// `IXAudio2`'s vtable slots: IUnknown's three, then RegisterForCallbacks,
/// UnregisterForCallbacks, CreateSourceVoice, CreateSubmixVoice,
/// CreateMasteringVoice, StartEngine, StopEngine, CommitChanges,
/// GetPerformanceData (11).
const SLOT_ADD_REF: usize = 1;
const SLOT_GET_PERFORMANCE_DATA: usize = 11;

/// Whether the engine is measured (`LARP_AUDIO_GLITCHES=1`), read once.
fn measured() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("LARP_AUDIO_GLITCHES").is_ok_and(|v| v.trim() == "1"))
}

/// The host DLL's function `name`.
fn host(name: &[u8]) -> usize {
    use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryA};
    // SAFETY: NUL-terminated names; the DLL stays loaded for the process.
    unsafe {
        let module = LoadLibraryA(c"xaudio2_9.dll".as_ptr().cast());
        if module.is_null() {
            return 0;
        }
        GetProcAddress(module, name.as_ptr()).map_or(0, |f| f as usize)
    }
}

/// The engines the title made, by address (kept alive by one reference of ours).
static ENGINES: Mutex<Vec<usize>> = Mutex::new(Vec::new());

/// Keeps the engine at `engine` and starts the reader the first time.
fn keep(engine: *mut c_void) {
    if engine.is_null() {
        return;
    }
    // SAFETY: a live IXAudio2 the host's DLL just made; AddRef is slot 1.
    unsafe {
        let vtable = *(engine as *const *const usize);
        let add_ref: AddRef = std::mem::transmute(*vtable.add(SLOT_ADD_REF));
        add_ref(engine);
    }
    let mut engines = ENGINES.lock().unwrap_or_else(|e| e.into_inner());
    engines.push(engine as usize);
    tracing::info!(engines = engines.len(), "audio: the title made an XAudio2 engine, measured (LARP_AUDIO_GLITCHES)");
    static READER: std::sync::Once = std::sync::Once::new();
    READER.call_once(|| {
        let _ = std::thread::Builder::new().name("larp-audio-glitches".into()).spawn(reader);
    });
}

/// Asks every kept engine for its data each five seconds.
fn reader() {
    let mut last: Vec<u32> = Vec::new();
    let mut minute = (0u64, 0u32, 0u32);
    let mut ticks = 0u32;
    loop {
        std::thread::sleep(std::time::Duration::from_secs(5));
        let engines = ENGINES.lock().unwrap_or_else(|e| e.into_inner()).clone();
        last.resize(engines.len(), 0);
        for (i, &engine) in engines.iter().enumerate() {
            let mut data = PerformanceData::default();
            // SAFETY: an engine we hold a reference on; GetPerformanceData is slot 11
            // and only fills the structure.
            unsafe {
                let engine = engine as *mut c_void;
                let vtable = *(engine as *const *const usize);
                let get: GetPerformanceData = std::mem::transmute(*vtable.add(SLOT_GET_PERFORMANCE_DATA));
                get(engine, &mut data);
            }
            let new = data.glitches_since_engine_started.saturating_sub(last[i]);
            last[i] = data.glitches_since_engine_started;
            minute.0 += u64::from(new);
            minute.1 = minute.1.max(data.current_latency_in_samples);
            minute.2 = minute.2.max(data.active_source_voice_count);
            if new > 0 {
                let busy = if data.total_cycles_since_last_query > 0 {
                    data.audio_cycles_since_last_query as f64 * 100.0 / data.total_cycles_since_last_query as f64
                } else {
                    0.0
                };
                tracing::info!(
                    engine = i,
                    new,
                    total = data.glitches_since_engine_started,
                    latency_samples = data.current_latency_in_samples,
                    voices = data.active_source_voice_count,
                    xma_voices = data.active_xma_source_voices,
                    audio_busy_percent = format!("{busy:.1}"),
                    "audio: the XAudio2 engine missed quanta since the last look (crackle)"
                );
            }
        }
        ticks += 1;
        if ticks.is_multiple_of(12) {
            tracing::info!(
                glitches = minute.0,
                latency_samples_max = minute.1,
                voices_max = minute.2,
                "audio: XAudio2 engine glitches in the last minute"
            );
            minute = (0, 0, 0);
        }
    }
}

/// `XAudio2Create(ppXAudio2, Flags, XAudio2Processor)`, the host's, measured.
extern "system" fn XAudio2Create(engine: *mut *mut c_void, flags: u32, processor: u32) -> i32 {
    static REAL: OnceLock<usize> = OnceLock::new();
    let real = *REAL.get_or_init(|| host(b"XAudio2Create\0"));
    if real == 0 {
        return 0x8007_007Fu32 as i32; // ERROR_PROC_NOT_FOUND
    }
    // SAFETY: the host's export of this signature.
    let hr = unsafe { std::mem::transmute::<usize, Create>(real)(engine, flags, processor) };
    if hr >= 0 && !engine.is_null() {
        // SAFETY: the out pointer the title passed, filled on success.
        keep(unsafe { *engine });
    }
    hr
}

/// `XAudio2CreateWithVersionInfo(ppXAudio2, Flags, XAudio2Processor, ntddiVersion)`.
extern "system" fn XAudio2CreateWithVersionInfo(engine: *mut *mut c_void, flags: u32, processor: u32, version: u32) -> i32 {
    static REAL: OnceLock<usize> = OnceLock::new();
    let real = *REAL.get_or_init(|| host(b"XAudio2CreateWithVersionInfo\0"));
    if real == 0 {
        return 0x8007_007Fu32 as i32;
    }
    // SAFETY: the host's export of this signature.
    let hr = unsafe { std::mem::transmute::<usize, CreateVersioned>(real)(engine, flags, processor, version) };
    if hr >= 0 && !engine.is_null() {
        // SAFETY: as above.
        keep(unsafe { *engine });
    }
    hr
}

pub(crate) fn module() -> HleModule {
    let exports = if measured() {
        vec![
            hle_export!(XAudio2Create),
            HleExport { name: "#1", address: XAudio2Create as *const () as usize },
            hle_export!(XAudio2CreateWithVersionInfo),
        ]
    } else {
        Vec::new()
    };
    HleModule { name: "xaudio2", dlls: &["xaudio2_9.dll"], exports }
}
