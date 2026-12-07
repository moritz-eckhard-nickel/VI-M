//! Keeps the driver's own re-optimization off the title's cores.
//!
//! In play the NVIDIA driver recompiles pipelines on threads it names
//! "D3D Background Thread N" (nvgpucomp64.dll): measured 1.0 to 1.4 cores,
//! 40% of the hottest threads' samples, on a CPU the title already fills.
//! `SetBackgroundProcessingMode` would turn that work off, but it needs
//! Windows' developer mode. Instead, once the pipeline hold is over (the
//! title is past its menu), those threads get the lowest priority and the
//! last logical CPUs only, so the work goes on, slower, beside the title.
//!
//! `LARP_D3D_BG`: unset or `tame` = lowest priority and the last two logical
//! CPUs; `idle` = idle priority and those CPUs; `free` (or `0`, `off`) =
//! untouched. `LARP_D3D_BG_CPUS=N` sets how many of the last logical CPUs
//! they get (1 up to half of them; default 2, one core with its sibling).

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// What `LARP_D3D_BG` asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Free,
    Lowest,
    Idle,
}

fn mode_said(value: Option<&str>) -> Mode {
    match value.map(|v| v.trim().to_ascii_lowercase()).as_deref() {
        Some("free" | "0" | "off") => Mode::Free,
        Some("idle") => Mode::Idle,
        _ => Mode::Lowest,
    }
}

/// The affinity mask of the last `want` of `cpus` logical CPUs (clamped to
/// 1 up to half of them); 0 if there are fewer than 4.
fn last_cpus(cpus: usize, want: usize) -> usize {
    let cpus = cpus.min(usize::BITS as usize);
    if cpus < 4 {
        return 0;
    }
    let want = want.clamp(1, cpus / 2);
    let mut mask = 0usize;
    for cpu in cpus - want..cpus {
        mask |= 1 << cpu;
    }
    mask
}

static STARTED: AtomicBool = AtomicBool::new(false);

/// Starts the watcher once (called with every report line); it tames each
/// new background thread from the end of the pipeline hold on.
pub(crate) fn start() {
    if STARTED.swap(true, Ordering::Relaxed) {
        return;
    }
    let mode = mode_said(std::env::var("LARP_D3D_BG").ok().as_deref());
    if mode == Mode::Free {
        tracing::info!("driver background threads: left free (LARP_D3D_BG=free)");
        return;
    }
    let cpus = std::thread::available_parallelism().map_or(1, |n| n.get());
    let want = std::env::var("LARP_D3D_BG_CPUS")
        .ok()
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(2);
    let mask = last_cpus(cpus, want);
    let _ = std::thread::Builder::new()
        .name("larp d3d-bg tamer".into())
        .spawn(move || watch(mode, mask));
}

fn watch(mode: Mode, mask: usize) {
    let mut tamed = std::collections::HashSet::new();
    let mut said = false;
    loop {
        std::thread::sleep(Duration::from_secs(5));
        if !crate::pipeline::hold_over() {
            continue;
        }
        let mut new = 0;
        for (id, name) in own_threads() {
            if name.starts_with("D3D Background Thread") && tamed.insert(id) && tame(id, mode, mask) {
                new += 1;
            }
        }
        if new > 0 {
            tracing::info!(
                new,
                total = tamed.len(),
                ?mode,
                cpus = format_args!("{mask:#x}"),
                "driver background threads: held to low priority and the last cpus (LARP_D3D_BG=free undoes)"
            );
            said = true;
        } else if !said && tamed.is_empty() {
            tracing::info!("driver background threads: none found yet");
            said = true;
        }
    }
}

/// Every thread of this process with its description.
fn own_threads() -> Vec<(u32, String)> {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next,
    };
    use windows_sys::Win32::System::Threading::GetCurrentProcessId;
    // SAFETY: a snapshot of every thread, walked with a sized entry and closed.
    let ids: Vec<u32> = unsafe {
        let process = GetCurrentProcessId();
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return Vec::new();
        }
        let mut entry = THREADENTRY32 {
            dwSize: size_of::<THREADENTRY32>() as u32,
            ..std::mem::zeroed()
        };
        let mut ids = Vec::new();
        let mut more = Thread32First(snapshot, &mut entry) != 0;
        while more {
            if entry.th32OwnerProcessID == process {
                ids.push(entry.th32ThreadID);
            }
            more = Thread32Next(snapshot, &mut entry) != 0;
        }
        CloseHandle(snapshot);
        ids
    };
    ids.into_iter().map(|id| (id, crate::stall::name_of(id))).collect()
}

/// Lowers one thread; whether it was opened.
fn tame(id: u32, mode: Mode, mask: usize) -> bool {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{
        OpenThread, SetThreadAffinityMask, SetThreadPriority, THREAD_PRIORITY_IDLE, THREAD_PRIORITY_LOWEST,
        THREAD_QUERY_LIMITED_INFORMATION, THREAD_SET_INFORMATION,
    };
    let priority = if mode == Mode::Idle { THREAD_PRIORITY_IDLE } else { THREAD_PRIORITY_LOWEST };
    // SAFETY: a handle to a thread of this process, opened and closed here.
    unsafe {
        let handle = OpenThread(THREAD_SET_INFORMATION | THREAD_QUERY_LIMITED_INFORMATION, 0, id);
        if handle.is_null() {
            return false;
        }
        SetThreadPriority(handle, priority);
        if mask != 0 {
            SetThreadAffinityMask(handle, mask);
        }
        CloseHandle(handle);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_switch_reads_its_words() {
        assert_eq!(mode_said(None), Mode::Lowest);
        assert_eq!(mode_said(Some("tame")), Mode::Lowest);
        assert_eq!(mode_said(Some(" free ")), Mode::Free);
        assert_eq!(mode_said(Some("OFF")), Mode::Free);
        assert_eq!(mode_said(Some("0")), Mode::Free);
        assert_eq!(mode_said(Some("idle")), Mode::Idle);
    }

    #[test]
    fn the_last_cpus_are_one_core_by_default() {
        assert_eq!(last_cpus(12, 2), 0b1100_0000_0000);
        assert_eq!(last_cpus(12, 1), 0b1000_0000_0000);
        assert_eq!(last_cpus(12, 99), 0b1111_1100_0000);
        assert_eq!(last_cpus(12, 0), 0b1000_0000_0000);
        assert_eq!(last_cpus(2, 2), 0);
    }
}
