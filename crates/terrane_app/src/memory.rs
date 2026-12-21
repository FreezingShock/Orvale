//! Memory-aware budgets. The launcher's Memory setting (TERRANE_MEMORY_MB) bounds how much chunk data the world
//! keeps in memory. With no setting (a run from a terminal), a Mac with 8 GB or less keeps a smaller chunk budget,
//! so the game leaves more room for the system and for other apps. Other machines keep the full budget.
//! Without the setting, the only source is the total physical memory, read from the OS. Nothing else is detected.

/// The full budget for chunks held in memory (bytes), as the world thread has always used.
const FULL_WORLD_BYTES: usize = 768 << 20;
/// The budget on machines with 8 GB or less of memory (bytes).
const LOW_WORLD_BYTES: usize = 192 << 20;
/// Machines at or under this much memory (bytes) get the low budget. Slightly over 8 GiB so an
/// 8 GB Mac counts as low even if the OS reports a little less than 8 GiB.
const LOW_MEMORY_LIMIT: u64 = 9 << 30;
/// The part of the Memory setting kept for everything other than chunk data (MiB): the renderer, meshes, UI and
/// runtime. The chunk budget is the setting minus this. Idle resident memory is about 657 MiB on the Linux container
/// (measured by the launcher's sizing notes), and the chunks in view are about 16 MB (`bench 7` reports 15.6 MB for
/// the seed 7 view), so the rest is about 640 MiB.
const OTHER_MB: u32 = 640;
/// The smallest and largest values a Memory setting may take (MiB). The launcher keeps its setting in this range.
const MIN_SETTING_MB: u32 = 1024;
const MAX_SETTING_MB: u32 = 32768;

pub struct Budget {
    /// Bytes of chunk data the world keeps in memory before it drops the chunks used longest ago.
    pub world_bytes: usize,
    /// True when the machine is at or under `LOW_MEMORY_LIMIT`.
    pub low_memory: bool,
}

/// The chunk budget (bytes) for a Memory setting of `memory_mb` MiB, on a machine whose own budget is `machine`.
/// The setting only bounds that budget: chunks get the setting minus `OTHER_MB`, and never more than `machine`.
/// So the launcher's default setting leaves every machine as it was, and a lower setting shrinks the budget.
pub fn world_bytes_for_setting(machine: usize, memory_mb: u32) -> usize {
    let chunk_mb = memory_mb.saturating_sub(OTHER_MB) as usize;
    machine.min(chunk_mb << 20)
}

/// The Memory setting from the environment, kept inside the range the settings file allows. None when the
/// variable is absent or is not a number, so the machine's own budget applies.
pub fn memory_mb_from_env() -> Option<u32> {
    let value = std::env::var("TERRANE_MEMORY_MB").ok()?;
    let mb: u32 = value.trim().parse().ok()?;
    Some(mb.clamp(MIN_SETTING_MB, MAX_SETTING_MB))
}

/// The budget for this machine. With TERRANE_MEMORY_MB set, the setting bounds the machine's budget; without it,
/// the machine's budget is used alone. Reads the total memory once per call, which is only called at start-up.
pub fn budget() -> Budget {
    let low = total_ram_bytes().is_some_and(|b| b <= LOW_MEMORY_LIMIT);
    let machine = if low {
        LOW_WORLD_BYTES
    } else {
        FULL_WORLD_BYTES
    };
    // `TERRANE_WORLD_MB=192`: the chunk budget itself, to run an 8 GB Mac's budget on any machine (stream check, tests).
    if let Some(mb) = std::env::var("TERRANE_WORLD_MB")
        .ok()
        .and_then(|v| v.trim().parse::<usize>().ok())
    {
        return Budget {
            world_bytes: mb << 20,
            low_memory: low,
        };
    }
    let world_bytes = match memory_mb_from_env() {
        Some(mb) => world_bytes_for_setting(machine, mb),
        None => machine,
    };
    Budget {
        world_bytes,
        low_memory: low,
    }
}

/// Total physical memory in bytes, or None when the OS does not give it (only macOS is read here).
pub fn total_ram_bytes() -> Option<u64> {
    #[cfg(target_os = "macos")]
    {
        use std::ffi::{c_char, c_void, CString};
        extern "C" {
            fn sysctlbyname(
                name: *const c_char,
                oldp: *mut c_void,
                oldlenp: *mut usize,
                newp: *mut c_void,
                newlen: usize,
            ) -> i32;
        }
        let name = CString::new("hw.memsize").ok()?;
        let mut value: u64 = 0;
        let mut len = std::mem::size_of::<u64>();
        // SAFETY: `name` is a valid C string, and `value` and `len` are valid for the 8 bytes requested.
        let rc = unsafe {
            sysctlbyname(
                name.as_ptr(),
                &mut value as *mut u64 as *mut c_void,
                &mut len,
                std::ptr::null_mut(),
                0,
            )
        };
        (rc == 0 && len == std::mem::size_of::<u64>()).then_some(value)
    }
    #[cfg(not(target_os = "macos"))]
    {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn low_budget_is_smaller_than_full() {
        assert!(LOW_WORLD_BYTES < FULL_WORLD_BYTES);
        assert!(LOW_MEMORY_LIMIT >= 8 << 30);
    }

    #[test]
    fn the_default_setting_keeps_both_machine_budgets() {
        // The launcher's default is 4096 MiB, which leaves 3456 MiB for chunks: more than either budget.
        assert_eq!(
            world_bytes_for_setting(FULL_WORLD_BYTES, 4096),
            FULL_WORLD_BYTES
        );
        assert_eq!(
            world_bytes_for_setting(LOW_WORLD_BYTES, 4096),
            LOW_WORLD_BYTES
        );
    }

    #[test]
    fn a_lower_setting_bounds_the_chunk_budget() {
        // 1280 MiB less OTHER_MB (640) leaves 640 MiB for chunks, below the full budget, so the setting bounds it.
        assert_eq!(world_bytes_for_setting(FULL_WORLD_BYTES, 1280), 640 << 20);
        // The smallest setting leaves 384 MiB for chunks.
        assert_eq!(world_bytes_for_setting(FULL_WORLD_BYTES, 1024), 384 << 20);
        // A value under OTHER_MB leaves nothing for chunks: the budget is zero and never wraps around.
        assert_eq!(world_bytes_for_setting(FULL_WORLD_BYTES, 600), 0);
    }

    #[test]
    fn the_recommended_setting_keeps_the_full_chunk_budget() {
        // The recommendation from the measured numbers (1536 MiB on a 16 GB machine) leaves 896 MiB for chunks.
        let rec = 1536;
        assert_eq!(
            world_bytes_for_setting(FULL_WORLD_BYTES, rec),
            FULL_WORLD_BYTES
        );
    }

    #[test]
    fn a_higher_setting_never_exceeds_the_machine_budget() {
        assert_eq!(
            world_bytes_for_setting(LOW_WORLD_BYTES, 32768),
            LOW_WORLD_BYTES
        );
        assert_eq!(
            world_bytes_for_setting(FULL_WORLD_BYTES, 32768),
            FULL_WORLD_BYTES
        );
    }
}
