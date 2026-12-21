//! A/B toggles for the wgpu 30 port's performance suspects. One PC run can compare them. Each reads one
//! environment variable, and an unset variable keeps the default. Remove them once the port is measured.
//!
//! - `TERRANE_AB_LATENCY=<n>`: swapchain `desired_maximum_frame_latency` (default 2).
//! - `TERRANE_AB_MEMORY=usage`: device `MemoryHints::MemoryUsage` (default `Performance`).
//! - `TERRANE_AB_NO_INDIRECT=1`: skip the multi-draw indirect culler, so the CPU path runs.

/// The swapchain frame latency to use, if the variable is set to a number.
pub fn frame_latency() -> Option<u32> {
    std::env::var("TERRANE_AB_LATENCY").ok()?.parse().ok()
}

/// True when the device should favour memory over speed.
pub fn memory_usage_hint() -> bool {
    std::env::var("TERRANE_AB_MEMORY").is_ok_and(|v| v == "usage")
}

/// True when the multi-draw indirect culler must stay off.
pub fn no_indirect() -> bool {
    std::env::var("TERRANE_AB_NO_INDIRECT").is_ok_and(|v| v == "1")
}

/// True when the UI pass timer is on (`TERRANE_AB_UI_TIMING=1`). Read once.
pub fn ui_timing() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("TERRANE_AB_UI_TIMING").is_ok_and(|v| v == "1"))
}

/// Adds one UI pass time in milliseconds to its name's running mean, and prints the mean every 300 frames.
/// With `ui_timing` on, a single pass over 8 ms is also printed as a `ui spike` line, so a long-play log names
/// which piece of the HUD pass took a stall. Costs nothing unless `ui_timing` is on.
pub fn record_ui(name: &'static str, ms: f32) {
    use std::collections::HashMap;
    use std::sync::Mutex;
    static STATS: Mutex<Option<HashMap<&'static str, (f64, u32)>>> = Mutex::new(None);
    if !ui_timing() {
        return;
    }
    if ms > 8.0 {
        eprintln!("ui spike {name}: {ms:.2} ms");
    }
    let mut guard = STATS.lock().unwrap_or_else(|e| e.into_inner());
    let map = guard.get_or_insert_with(HashMap::new);
    let entry = map.entry(name).or_insert((0.0, 0));
    entry.0 += ms as f64;
    entry.1 += 1;
    if entry.1.is_multiple_of(300) {
        eprintln!(
            "ui timing {name}: mean {:.3} ms over {} frames",
            entry.0 / entry.1 as f64,
            entry.1
        );
    }
}
