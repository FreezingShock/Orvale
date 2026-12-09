//! Power source: whether the machine is running on battery, for the battery saver's automatic mode.
//!
//! macOS only, through `pmset -g batt`, which names the source on its first line ("Now drawing from 'Battery
//! Power'" or "'AC Power'"). Other platforms report plugged in, so the automatic mode does nothing there.

/// Whether the machine is drawing from its battery now. A failed check counts as plugged in, so a missing tool
/// never turns the saver on by surprise.
pub fn on_battery() -> bool {
    #[cfg(target_os = "macos")]
    {
        use std::process::Command;
        Command::new("pmset")
            .args(["-g", "batt"])
            .output()
            .map(|out| String::from_utf8_lossy(&out.stdout).contains("'Battery Power'"))
            .unwrap_or(false)
    }
    #[cfg(not(target_os = "macos"))]
    {
        false
    }
}

/// How often the app asks again. A `pmset` call is a few milliseconds, so this is rare.
pub const RECHECK_EVERY: std::time::Duration = std::time::Duration::from_secs(30);
