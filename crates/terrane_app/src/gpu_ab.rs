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
