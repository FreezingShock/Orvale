//! Sizing the game's Memory setting from the machine. The launcher reads the RAM (with sysinfo) and passes the
//! totals here, so these are plain functions with no OS calls and are tested by `cargo test`.
//! All amounts are in MiB. "GB" in the labels is GiB (1024 MiB), the same unit the OS shows for RAM.

/// The smallest Memory setting.
pub const MIN_MB: u32 = 1024;
/// The largest value the settings file accepts (see `Settings::clamped`).
pub const SETTING_MAX_MB: u32 = 32768;
/// The slider moves in steps of this size.
pub const STEP_MB: u32 = 512;
/// The OS keeps at least this much, or 25 percent of the total, whichever is more.
const HEADROOM_FLOOR_MB: u64 = 4096;
const HEADROOM_PERCENT: u64 = 25;

/// Measured game memory, resident set size in MiB, on the Linux build container (headless, software Vulkan).
/// Idle: the capture preset `spawn`, settled after loading, 633 and 657 MiB over two runs; the larger is kept.
/// Peak: `spawn` plus six views (far, rings, shore, near, shadow, back to spawn), 820 and 883 MiB; the larger is
/// kept. Not measured on Windows or macOS.
pub const MEASURED_IDLE_MB: u32 = 657;
pub const MEASURED_PEAK_MB: u32 = 883;

/// The most the Memory slider offers on a machine with `total_mb` of RAM: the total minus the larger of 4096 MiB
/// and 25 percent of it, rounded down to a whole step. Never below `MIN_MB` (a small machine still gets the
/// smallest setting) and never above `SETTING_MAX_MB`.
pub fn max_mb(total_mb: u64) -> u32 {
    let reserve = HEADROOM_FLOOR_MB.max(total_mb * HEADROOM_PERCENT / 100);
    let usable = total_mb.saturating_sub(reserve).min(SETTING_MAX_MB as u64) as u32;
    let stepped = usable / STEP_MB * STEP_MB;
    stepped.clamp(MIN_MB, SETTING_MAX_MB)
}

/// The Memory value the launcher uses on a machine with `total_mb` of RAM. A setting of 0 means Recommended, from the
/// measured idle and peak use. Any other setting is kept within the machine's most.
pub fn setting_for(setting: u32, total_mb: u64) -> u32 {
    let max = max_mb(total_mb);
    if setting == 0 {
        recommended_mb(total_mb, MEASURED_IDLE_MB, MEASURED_PEAK_MB).min(max)
    } else {
        setting.min(max)
    }
}

/// The recommended Memory setting from measured use: the larger of peak plus a quarter, and twice idle, rounded up
/// to a whole step, then kept between `MIN_MB` and the machine's `max_mb`. The idle floor covers a peak that a
/// single run may have missed.
pub fn recommended_mb(total_mb: u64, idle_mb: u32, peak_mb: u32) -> u32 {
    let want = (peak_mb + peak_mb / 4).max(idle_mb * 2);
    let stepped = want.div_ceil(STEP_MB) * STEP_MB;
    stepped.clamp(MIN_MB, max_mb(total_mb))
}

/// A megabyte amount for the slider: "2048 MiB (2.0 GB)".
pub fn label_mb(mb: u32) -> String {
    format!("{mb} MiB ({})", gb_text(mb as u64))
}

/// A RAM total or amount in gigabytes with one decimal, for context lines: "15.7 GB".
pub fn gb_text(mb: u64) -> String {
    // Rounded to tenths of a GB first, so 1023 MiB shows as "1.0 GB" and not "0.9 GB".
    let tenths = (mb * 10 + 512) / 1024;
    format!("{}.{} GB", tenths / 10, tenths % 10)
}

#[cfg(test)]
mod tests {
    use super::*;

    const GB16: u64 = 16 * 1024;
    const GB8: u64 = 8 * 1024;

    #[test]
    fn max_keeps_the_larger_of_4_gib_and_a_quarter_free() {
        // 16 GB: 25 percent is 4096 MiB, equal to the floor, so 12288 is left for the game.
        assert_eq!(max_mb(GB16), 12288);
        // 32 GB: 25 percent (8192) is more than the floor, so it is the reserve.
        assert_eq!(max_mb(32 * 1024), 24576);
        // 8 GB: the floor (4096) is more than 25 percent (2048), so 4096 is left.
        assert_eq!(max_mb(GB8), 4096);
    }

    #[test]
    fn max_is_on_a_step_and_never_past_the_settings_cap() {
        assert_eq!(max_mb(GB16) % STEP_MB, 0);
        // 15.7 GB of real RAM (16100 MiB) leaves 12004 MiB, which rounds down to 11776 on a step.
        assert_eq!(max_mb(16100), 11776);
        assert_eq!(max_mb(1 << 20), SETTING_MAX_MB);
    }

    #[test]
    fn max_never_drops_below_the_minimum() {
        assert_eq!(max_mb(0), MIN_MB);
        assert_eq!(max_mb(4096), MIN_MB);
        assert_eq!(max_mb(5000), MIN_MB);
    }

    #[test]
    fn recommendation_is_inside_the_range_on_any_machine() {
        for total in [0u64, 2048, GB8, GB16, 64 * 1024] {
            for (idle, peak) in [(0, 0), (500, 600), (1800, 1900), (40_000, 50_000)] {
                let r = recommended_mb(total, idle, peak);
                assert!(r >= MIN_MB, "{r} below the minimum on {total}");
                assert!(r <= max_mb(total), "{r} above max on {total}");
                assert_eq!(r % STEP_MB, 0);
            }
        }
    }

    #[test]
    fn recommendation_covers_the_peak_with_a_quarter_to_spare() {
        // Peak 1900 plus a quarter is 2375, rounded up to a step: 2560. Twice idle (3600) is less than that.
        assert_eq!(recommended_mb(GB16, 1000, 1900), 2560);
        // Idle has the last word when it is large: twice 3000 is 6000, past the peak plus a quarter.
        assert_eq!(recommended_mb(GB16, 3000, 3100), 6144);
    }

    #[test]
    fn recommendation_is_clamped_on_small_machines() {
        // On an 8 GB machine the largest setting is 4096, so a bigger measured need is clamped there.
        assert_eq!(recommended_mb(GB8, 4000, 9000), 4096);
    }

    #[test]
    fn label_shows_mib_and_one_decimal_gb() {
        assert_eq!(label_mb(1024), "1024 MiB (1.0 GB)");
        assert_eq!(label_mb(2560), "2560 MiB (2.5 GB)");
        assert_eq!(label_mb(12288), "12288 MiB (12.0 GB)");
        assert_eq!(label_mb(1536), "1536 MiB (1.5 GB)");
    }

    #[test]
    fn gb_text_rounds_to_tenths() {
        assert_eq!(gb_text(1023), "1.0 GB");
        assert_eq!(gb_text(16100), "15.7 GB");
        assert_eq!(gb_text(16384), "16.0 GB");
        assert_eq!(gb_text(0), "0.0 GB");
    }

    #[test]
    fn zero_setting_means_the_recommended_value_for_the_machine() {
        assert_eq!(
            setting_for(0, GB16),
            recommended_mb(GB16, MEASURED_IDLE_MB, MEASURED_PEAK_MB)
        );
        // A set value is kept, but never above the machine's most.
        assert_eq!(setting_for(2048, GB16), 2048);
        assert_eq!(setting_for(30000, GB8), max_mb(GB8));
    }
}
