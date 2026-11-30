//! Ending the process so the host driver can keep what it compiled.
//!
//! `TerminateProcess` on our own process is `_exit` under Wine: no DLL
//! detach, no `atexit`, no ELF destructors, so NVIDIA's shader disk cache
//! (`__GL_SHADER_DISK_CACHE`) is never finished and the next run starts a new
//! file. `ExitProcess` runs the loader's shutdown and then `exit()`, and the
//! driver's teardown with it. That shutdown can hang (Streamline's unloading,
//! a lost device), and it ends every other thread of ours first, so the bound
//! is kept by a second, small process: `victory reap <pid> <ms>` ends this one
//! if it is still there when the time is up.

use windows_sys::Win32::Foundation::{CloseHandle, WAIT_TIMEOUT};
use windows_sys::Win32::System::Threading::{
    CREATE_NO_WINDOW, CreateProcessW, DETACHED_PROCESS, ExitProcess, GetCurrentProcess,
    GetCurrentProcessId, OpenProcess, PROCESS_INFORMATION, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE,
    STARTUPINFOW, TerminateProcess, WaitForSingleObject,
};

/// How long the driver and the DLLs get to end before the process is ended
/// outright (`VICTORY_EXIT_WAIT_MS`, 0 = end at once as before).
fn exit_wait_ms() -> u32 {
    std::env::var("VICTORY_EXIT_WAIT_MS").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(15_000)
}

/// Starts `victory reap <this pid> <ms>`: whether it started.
fn start_reaper(ms: u32) -> bool {
    let Ok(exe) = std::env::current_exe() else { return false };
    // SAFETY: a plain query.
    let pid = unsafe { GetCurrentProcessId() };
    let line = format!("\"{}\" reap {pid} {ms}", exe.display());
    let mut line: Vec<u16> = line.encode_utf16().chain(Some(0)).collect();
    // SAFETY: zeroed is a valid STARTUPINFOW / PROCESS_INFORMATION; the
    // command line is a writable, nul-ended buffer as CreateProcessW needs.
    unsafe {
        let mut si: STARTUPINFOW = std::mem::zeroed();
        si.cb = std::mem::size_of::<STARTUPINFOW>() as u32;
        let mut pi: PROCESS_INFORMATION = std::mem::zeroed();
        let ok = CreateProcessW(
            std::ptr::null(),
            line.as_mut_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            0,
            DETACHED_PROCESS | CREATE_NO_WINDOW,
            std::ptr::null(),
            std::ptr::null(),
            &si,
            &mut pi,
        );
        if ok == 0 {
            return false;
        }
        CloseHandle(pi.hThread);
        CloseHandle(pi.hProcess);
    }
    true
}

/// Ends this process with `code`, letting the host driver finish its shader
/// cache: the pipeline library is saved, a reaper bounds the shutdown, then
/// `ExitProcess`. Without a reaper (or with `VICTORY_EXIT_WAIT_MS=0`) it ends
/// at once, as `TerminateProcess` always did.
pub fn end_process(code: u32, save: bool) -> ! {
    let ms = exit_wait_ms();
    let reaped = ms > 0 && start_reaper(ms);
    if save {
        crate::pipeline::save_pipeline_cache();
    }
    if reaped {
        tracing::info!(code, ms, "ending the process with the driver's teardown");
        // SAFETY: ends this process; the reaper ends it if this does not return in time.
        unsafe { ExitProcess(code) }
    }
    // SAFETY: ends our own process.
    unsafe { TerminateProcess(GetCurrentProcess(), code) };
    unreachable!("the process has ended")
}

/// `victory reap <pid> <ms>`: waits for process `pid` to end, and ends it if
/// it is still there after `ms`. Whether these arguments were that command
/// (then the caller returns at once).
pub fn reap_from_args() -> bool {
    let args: Vec<String> = std::env::args().skip(1).take(4).collect();
    if args.len() != 3 || args[0] != "reap" {
        return false;
    }
    let (Ok(pid), Ok(ms)) = (args[1].parse::<u32>(), args[2].parse::<u32>()) else { return true };
    // SAFETY: a handle to another process, closed below.
    unsafe {
        let h = OpenProcess(PROCESS_SYNCHRONIZE | PROCESS_TERMINATE, 0, pid);
        if h.is_null() {
            return true;
        }
        if WaitForSingleObject(h, ms) == WAIT_TIMEOUT {
            TerminateProcess(h, 1);
        }
        CloseHandle(h);
    }
    true
}
