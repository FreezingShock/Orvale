//! `TERRANE_LOW_PRIORITY_WORKERS=1` (off by default): the world thread and the parallel pool (meshing, generation)
//! run below normal priority, so a busy pool cannot hold the main thread off the CPU. A test toggle for the HUD-pass
//! stalls of 13 Dec (`memory/sessions/2026-12-13-worker-priority.md`): the HUD's own work averages about 2 ms, but
//! frames stalled 100 ms to 3 s with no timed step to blame. Windows uses `SetThreadPriority`; Linux lowers the calling
//! thread's nice value. macOS does nothing (`nice` there acts on the whole process).

/// True when the toggle is on. Read once.
pub fn enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("TERRANE_LOW_PRIORITY_WORKERS").is_ok_and(|v| v == "1"))
}

/// Installs the pool hook when the toggle is on. Call before the first parallel job.
pub fn install() {
    if enabled() {
        terrane_core::par::on_worker_start(lower_current);
        eprintln!("worker priority: below normal (TERRANE_LOW_PRIORITY_WORKERS=1)");
    }
}

/// Lowers the calling thread when the toggle is on. Called by the world thread as it starts.
pub fn lower_if_enabled() {
    if enabled() {
        lower_current();
    }
}

#[cfg(windows)]
fn lower_current() {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentThread() -> isize;
        fn SetThreadPriority(thread: isize, priority: i32) -> i32;
    }
    const THREAD_PRIORITY_BELOW_NORMAL: i32 = -1;
    // SAFETY: GetCurrentThread returns a pseudo handle for this thread, valid for the call.
    unsafe {
        SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL);
    }
}

#[cfg(target_os = "linux")]
fn lower_current() {
    extern "C" {
        fn nice(inc: i32) -> i32;
    }
    // SAFETY: nice only changes this thread's scheduling weight on Linux (NPTL). A thread started by an already
    // lowered thread inherits its value, so it is lowered only from 0.
    unsafe {
        if nice(0) == 0 {
            nice(5);
        }
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
fn lower_current() {}
