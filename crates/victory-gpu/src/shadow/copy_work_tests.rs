//! Authored write-watch memory exercises the actual Shadow hooks and GPU
//! copies. Run once per switch setting in a fresh process: knobs are cached.
//! The complete readback includes unchanged borders around a cross-page edit.

use super::*;
use windows::Win32::Graphics::Direct3D12::*;
use windows::core::Interface;
use windows_sys::Win32::System::Memory as mem;

const BYTES: usize = 128 << 10;
const MEM_WRITE_WATCH: u32 = 0x20_0000;

struct Memory(usize);
impl Memory {
    fn new() -> Self {
        // SAFETY: this test owns the committed write-watched reservation.
        let at = unsafe { mem::VirtualAlloc(std::ptr::null(), BYTES,
            mem::MEM_RESERVE | mem::MEM_COMMIT | MEM_WRITE_WATCH, mem::PAGE_READWRITE) } as usize;
        assert_ne!(at, 0, "write-watched reservation");
        crate::watch::title_memory_freed(at, BYTES);
        Self(at)
    }
}
impl Drop for Memory {
    fn drop(&mut self) {
        crate::watch::writing(self.0, BYTES);
        crate::watch::title_memory_freed(self.0, BYTES);
        // SAFETY: all synchronous test copies have completed before release.
        unsafe { mem::VirtualFree(self.0 as *mut _, 0, mem::MEM_RELEASE) };
    }
}

// Production Host::submit keeps ask_once's answer across Batch refreshes.
// Private write-watch memory is not guard-published: after the submission
// ends a conservative clean check must ask again, even if no byte changed.
struct Asking;
impl Asking {
    fn new(at: usize) -> Self {
        let asking = Self;
        crate::watch::ask_once(&[(at, at + BYTES)]);
        assert!(crate::watch::is_kept());
        assert!(crate::watch::asked(at, at + BYTES).is_some(), "actual cached kernel asking");
        asking
    }
}
impl Drop for Asking {
    fn drop(&mut self) { crate::watch::ask_once_end(); }
}

// Independent of InfoQueue storage consumed by submission. The callback owns
// no resources and makes no D3D12 calls; keep only sixteen bounded errors.
// Test-only process-lifetime storage remains valid even if unregister fails
// or a previously dispatched callback arrives after removal returns. Run this
// isolated fixture in a fresh process; no callback-join guarantee is assumed.
static MESSAGES: Mutex<Vec<(i32, String)>> = Mutex::new(Vec::new());
struct Errors {
    queue: ID3D12InfoQueue1,
    cookie: Option<u32>,
    messages: &'static Mutex<Vec<(i32, String)>>,
}
impl Errors {
    fn new(device: &ID3D12Device) -> Self {
        let queue: ID3D12InfoQueue1 = device.cast().expect("VICTORY_D3D12_DEBUG=1 required");
        let messages = &MESSAGES;
        let mut cookie = 0;
        // SAFETY: static context stays fixed and alive for the process, even
        // if removal fails or the API does not drain dispatched callbacks.
        unsafe { queue.RegisterMessageCallback(Some(message), D3D12_MESSAGE_CALLBACK_FLAG_NONE,
            std::ptr::from_ref(messages).cast_mut().cast(), &mut cookie).unwrap(); }
        Self { queue, cookie: Some(cookie), messages }
    }
    fn assert_clean(&self) {
        let errors = self.messages.lock().unwrap_or_else(|e| e.into_inner());
        assert!(errors.is_empty(), "invalid copy states: {errors:?}");
    }
    fn finish(mut self) {
        let cookie = self.cookie.take().expect("active validation listener");
        // SAFETY: this listener owns its registration; its static context
        // survives success, failure and any late callback. No join is claimed.
        unsafe { self.queue.UnregisterMessageCallback(cookie) }.unwrap();
        self.assert_clean();
    }
}
impl Drop for Errors {
    fn drop(&mut self) {
        if let Some(cookie) = self.cookie.take() {
            // SAFETY: best-effort cleanup during unwinding. Failure cannot
            // free the process-lifetime context or turn into use-after-free.
            let _ = unsafe { self.queue.UnregisterMessageCallback(cookie) };
        }
    }
}
unsafe extern "system" fn message(
    _: D3D12_MESSAGE_CATEGORY, severity: D3D12_MESSAGE_SEVERITY,
    id: D3D12_MESSAGE_ID, description: windows::core::PCSTR, context: *mut core::ffi::c_void,
) {
    if severity.0 > D3D12_MESSAGE_SEVERITY_ERROR.0 || description.is_null() { return; }
    // SAFETY: D3D12 supplies a valid string; context has process lifetime.
    let messages = unsafe { &*context.cast::<Mutex<Vec<(i32, String)>>>() };
    let mut messages = messages.lock().unwrap_or_else(|e| e.into_inner());
    if messages.len() < 16 {
        // SAFETY: callback descriptions are NUL-terminated.
        let bytes = unsafe { std::ffi::CStr::from_ptr(description.as_ptr().cast()) }.to_bytes();
        let text = String::from_utf8_lossy(&bytes[..bytes.len().min(4096)]).into_owned();
        messages.push((id.0, text));
    }
}

fn checks(shadow: &Shadow, at: usize, clean: bool) {
    let mut ahead = Vec::new();
    crate::watch::ahead_snapshot_into(&mut ahead);
    assert_eq!(shadow.nothing_new(at, BYTES), clean, "serial clean check");
    assert_eq!(shadow.nothing_new_with(&ahead, at, BYTES), clean, "snapshot clean check");
    assert_eq!(super::nothing_new_all(std::iter::once((shadow, at, at + BYTES))), [clean], "batch clean check");
}

fn readback(shadow: &Arc<Shadow>, expected: &[u8], deferred: bool, errors: &Errors) {
    let host = crate::host::host().unwrap();
    let result = host.read_back_buffer(BYTES as u64).expect("readback resource");
    let list = host.new_list().expect("command list");
    if deferred { shadow.refresh(&list, shadow.start, BYTES as u64); }
    // SAFETY: shared buffers start in COMMON and implicitly promote to
    // COPY_SOURCE; the readback is COPY_DEST. Resources survive completion.
    unsafe {
        list.list.CopyBufferRegion(&result, 0, &shadow.buffer, 0, BYTES as u64);
        list.list.Close().unwrap();
        host.execute_sync_internal(&list);
        let mut mapped = std::ptr::null_mut();
        result.Map(0, Some(&D3D12_RANGE { Begin: 0, End: BYTES }), Some(&mut mapped)).unwrap();
        let actual = std::slice::from_raw_parts(mapped.cast::<u8>(), BYTES).to_vec();
        result.Unmap(0, Some(&D3D12_RANGE { Begin: 0, End: 0 }));
        assert_eq!(actual, expected, "entire authored GPU readback");
        host.device.GetDeviceRemovedReason().expect("healthy device");
    }
    errors.assert_clean();
}

struct Reports(Arc<AtomicU64>);
impl tracing::Subscriber for Reports {
    fn enabled(&self, _: &tracing::Metadata<'_>) -> bool { true }
    fn new_span(&self, _: &tracing::span::Attributes<'_>) -> tracing::span::Id { tracing::span::Id::from_u64(1) }
    fn record(&self, _: &tracing::span::Id, _: &tracing::span::Record<'_>) {}
    fn record_follows_from(&self, _: &tracing::span::Id, _: &tracing::span::Id) {}
    fn event(&self, event: &tracing::Event<'_>) {
        if event.metadata().target().ends_with("::copywork") { self.0.fetch_add(1, Ordering::Relaxed); }
    }
    fn enter(&self, _: &tracing::span::Id) {}
    fn exit(&self, _: &tracing::span::Id) {}
}

#[test]
#[ignore = "hardware + diagnostics; fresh process per COPY_WORK=0/1, PROCESS_MEMORY=0 D3D12_DEBUG=1; run alone"]
fn copy_work_hooks_preserve_full_gpu_bytes_and_report_with_other_memory_logs_off() {
    assert_eq!(std::env::var("VICTORY_PROCESS_MEMORY").as_deref(), Ok("0"));
    let _one = crate::watch::one_view_test();
    let host = crate::host::host().expect("D3D12 adapter required");
    let errors = Errors::new(&host.device);
    let memory = Memory::new();
    let at = memory.0;
    let mut expected: Vec<u8> = (0..BYTES).map(|i| (i.wrapping_mul(73) ^ (i >> 8)) as u8).collect();
    // SAFETY: owned writable reservation; no GPU work is in flight.
    unsafe { (at as *mut u8).copy_from_nonoverlapping(expected.as_ptr(), BYTES); }
    let make = || {
        let (buffer, data) = host.shared_buffer(BYTES as u64).expect("shared mirror");
        // SAFETY: the resource is live.
        let gpu = unsafe { buffer.GetGPUVirtualAddress() };
        Arc::new(Shadow::new(buffer, data, gpu, at as u64, BYTES as u64))
    };
    let shadow = make();
    assert!(shadow.update(at, BYTES) > 0);
    readback(&shadow, &expected, false, &errors);
    {
        let _asking = Asking::new(at);
        checks(&shadow, at, true);
    }
    let change = (64 << 10) - 48;
    crate::watch::writing(at + change, 96);
    for byte in &mut expected[change..change + 96] { *byte ^= 0xa7; }
    // SAFETY: guards opened before the CPU write; no GPU work is in flight.
    unsafe { ((at + change) as *mut u8).copy_from_nonoverlapping(expected[change..].as_ptr(), 96); }
    crate::watch::stream_written(at + change, 96, false);
    {
        let _asking = Asking::new(at);
        checks(&shadow, at, false);
        assert!(shadow.update(at, BYTES) > 0);
        checks(&shadow, at, true);
    }
    readback(&shadow, &expected, false, &errors);
    let enabled = crate::copywork::on();
    if let Some(record) = shadow.work_record() {
        let row = record.snapshot();
        assert_eq!(row.events[1], (9, 9 * BYTES as u64));
        assert_eq!(row.events[2], (6, 6 * BYTES as u64));
        assert_eq!(row.events[3].0, 2);
        assert!(row.events[3].1 >= BYTES as u64);
        assert!(row.events[4].0 >= 2 && row.events[4].1 >= BYTES as u64);
    } else {
        assert!(!enabled);
        assert!(shadow.work.get().is_none(), "disabled hook registered a record");
    }
    readback(&shadow, &expected, true, &errors);
    if let Some(record) = shadow.work_record() { assert_eq!(record.snapshot().events[0], (1, BYTES as u64)); }
    // An unsubmitted copy proves the registry retains metadata, not Shadow.
    let temporary = make();
    temporary.update(at, BYTES);
    let record = temporary.work.get().and_then(Clone::clone);
    let weak = Arc::downgrade(&temporary);
    drop(temporary);
    assert!(weak.upgrade().is_none());
    if let Some(record) = record { assert!(!record.snapshot().live); }
    let reports = Arc::new(AtomicU64::new(0));
    let _reporter = tracing::subscriber::set_default(Reports(reports.clone()));
    crate::copystat::log(1.0);
    assert_eq!(reports.load(Ordering::Relaxed) > 0, enabled, "dedicated reporter flag");
    errors.finish();
}
