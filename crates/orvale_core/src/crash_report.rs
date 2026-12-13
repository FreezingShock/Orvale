//! Plain-language crash reports: turns the raw reason the game recorded (`start_error`) or its exit status into a
//! short headline and a few likely fixes, and builds the full log a player can copy.
//!
//! The game's panic hook writes two files in the settings folder: `last_error.txt` (the reason, read once and deleted
//! by the launcher) and `crash_log.txt` (version, system, thread and backtrace, kept so the player can copy it later).
//! This module is pure text work with no file or graphics access beyond `write_log`, so it is tested in plain unit tests.
use std::{fs, path::Path};

/// The full log's file name, next to `last_error.txt`.
pub const LOG_NAME: &str = "crash_log.txt";

/// What kind of failure it was. Drives the headline and the fixes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    OutOfMemory,
    GpuLost,
    NoGraphics,
    Shader,
    Texture,
    Disk,
    Save,
    Native,
    Killed,
    Unknown,
}

/// A crash in words a player can act on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Explained {
    pub kind: Kind,
    pub headline: &'static str,
    pub fixes: Vec<&'static str>,
}

fn has(text: &str, words: &[&str]) -> bool {
    words.iter().any(|w| text.contains(w))
}

/// Classify `reason` (the recorded panic text, may be empty) and `exit` (the process exit status text, may be empty).
pub fn explain(reason: &str, exit: &str) -> Explained {
    let r = reason.to_lowercase();
    let e = exit.to_lowercase();
    let (kind, headline, fixes): (Kind, &'static str, Vec<&'static str>) = if has(
        &r,
        &[
            "out of memory",
            "outofmemory",
            "out_of_memory",
            "failed to allocate",
            "memory allocation",
        ],
    ) || has(
        &e,
        &["sigkill", "signal: 9"],
    ) {
        (
            Kind::OutOfMemory,
            "Orvale ran out of memory.",
            vec![
                "Lower the Memory setting in the launcher, or close other programs and try again.",
                "Turn down the view distance in the game's graphics options.",
                "Update your graphics driver. Integrated graphics share memory with the system.",
            ],
        )
    } else if has(
        &r,
        &[
            "device lost",
            "device is lost",
            "devicelost",
            "device_lost",
            "surface lost",
            "gpu hang",
            "timeout",
        ],
    ) || has(&e, &["0xc0000409"])
    {
        (
            Kind::GpuLost,
            "The graphics card stopped responding.",
            vec![
                "Update your graphics driver, then restart the computer.",
                "Lower the view distance and graphics settings so the card has less to draw.",
                "If it keeps happening, check that the card is not overheating.",
            ],
        )
    } else if has(
        &r,
        &[
            "no graphics adapter",
            "refused orvale's device",
            "request a device",
            "no suitable",
            "adapter",
            "surface does not support",
        ],
    ) {
        (
            Kind::NoGraphics,
            "Orvale could not start your graphics card.",
            vec![
                "Update your graphics driver. Orvale needs Vulkan, DirectX 12 or Metal.",
                "On a laptop with two graphics chips, set Orvale to use the faster one.",
                "Remote desktop sessions and virtual machines often have no usable graphics. Run it on the machine itself.",
            ],
        )
    } else if has(&r, &["egui", "texture", "image size", "max_texture"]) {
        (
            Kind::Texture,
            "A menu image was too large or invalid for this graphics card.",
            vec![
                "Update the game from the launcher: this kind of crash is fixed in newer builds.",
                "Try a smaller window, or lower the display scaling.",
            ],
        )
    } else if has(
        &r,
        &["shader", "validation error", "pipeline", "wgsl", "wgpu"],
    ) {
        (
            Kind::Shader,
            "The graphics card rejected something Orvale tried to draw.",
            vec![
                "Update your graphics driver.",
                "Update the game from the launcher in case a newer build fixes it.",
                "Copy the log below and send it with a note on what you were doing.",
            ],
        )
    } else if has(
        &r,
        &[
            "no space left",
            "disk full",
            "not enough space",
            "os error 28",
            "os error 112",
        ],
    ) {
        (
            Kind::Disk,
            "Your disk is full.",
            vec![
                "Free some space on the drive that holds Orvale and your saves, then try again.",
                "Old worlds can be deleted from the launcher's world list.",
            ],
        )
    } else if has(
        &r,
        &[
            "permission denied",
            "access is denied",
            "os error 5",
            "os error 13",
            "save",
            "region",
            "corrupt",
        ],
    ) {
        (
            Kind::Save,
            "Orvale could not read or write a world file.",
            vec![
                "Make sure the Orvale folder is not read-only and no other program (backup, antivirus) has the saves open.",
                "If one world crashes every time, it may be damaged. Start a new world, or move the world's folder out of saves.",
            ],
        )
    } else if has(
        &e,
        &[
            "0xc0000005",
            "sigsegv",
            "signal: 11",
            "sigbus",
            "sigabrt",
            "signal: 6",
            "0xc0000142",
            "0xc0000135",
        ],
    ) {
        (
            Kind::Native,
            "The game crashed inside a system or driver library.",
            vec![
                "Update your graphics driver and restart the computer.",
                "Turn off overlays (screen recorders, FPS counters) while you play.",
                "Update the game from the launcher.",
            ],
        )
    } else if has(&e, &["terminated", "killed"]) {
        (
            Kind::Killed,
            "The game was shut down from outside.",
            vec!["Something ended the game's process. Check the task manager, or play again."],
        )
    } else {
        (
            Kind::Unknown,
            "Orvale stopped unexpectedly.",
            vec![
                "Play again. A one-off crash often does not repeat.",
                "Update the game from the launcher.",
                "If it keeps happening, copy the log below and send it with a note on what you were doing.",
            ],
        )
    };
    Explained {
        kind,
        headline,
        fixes,
    }
}

/// The text shown as "what happened", cut to the first line of `reason` and at most `max` characters.
pub fn short_reason(reason: &str, max: usize) -> String {
    let line = reason
        .lines()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("")
        .trim();
    if line.chars().count() <= max {
        line.to_string()
    } else {
        let cut: String = line.chars().take(max.saturating_sub(1)).collect();
        format!("{cut}…")
    }
}

/// The text the player copies: headline, reason, exit status, version and system, then the recorded details.
pub fn full_log(reason: &str, exit: &str, details: &str) -> String {
    let ex = explain(reason, exit);
    let mut out = format!("Orvale crash report\n{}\n", ex.headline);
    out.push_str(&format!("Version: {}\n", crate::version::label()));
    out.push_str(&format!(
        "System: {} {}\n",
        std::env::consts::OS,
        std::env::consts::ARCH
    ));
    if !exit.is_empty() {
        out.push_str(&format!("Exit status: {exit}\n"));
    }
    out.push_str(&format!("\nReason:\n{}\n", reason.trim()));
    if !details.trim().is_empty() {
        out.push_str(&format!("\nDetails:\n{}\n", details.trim()));
    }
    out
}

/// Write the detail log (kept across launches) to `file`. False when the write fails.
pub fn write_log(file: &Path, details: &str) -> bool {
    if let Some(dir) = file.parent() {
        let _ = fs::create_dir_all(dir);
    }
    fs::write(file, details).is_ok()
}

/// Read the detail log, if any.
pub fn read_log(file: &Path) -> String {
    fs::read_to_string(file).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_gpu_and_driver_crashes_get_their_own_words() {
        assert_eq!(
            explain("wgpu error: Out of Memory", "").kind,
            Kind::OutOfMemory
        );
        assert_eq!(explain("Parent device is lost", "").kind, Kind::GpuLost);
        assert_eq!(
            explain("No graphics adapter found.", "").kind,
            Kind::NoGraphics
        );
        assert_eq!(explain("", "exit code: 0xc0000005").kind, Kind::Native);
        assert_eq!(explain("", "signal: 9 (SIGKILL)").kind, Kind::OutOfMemory);
    }

    #[test]
    fn an_unrecognised_crash_still_gets_a_headline_and_fixes() {
        let e = explain("index out of bounds", "");
        assert_eq!(e.kind, Kind::Unknown);
        assert!(!e.headline.is_empty() && e.fixes.len() >= 2);
    }

    #[test]
    fn every_explanation_has_fixes() {
        for (r, x) in [
            ("out of memory", ""),
            ("device lost", ""),
            ("adapter", ""),
            ("egui texture", ""),
            ("shader", ""),
            ("no space left", ""),
            ("permission denied", ""),
            ("", "signal: 11"),
            ("", "terminated"),
            ("", ""),
        ] {
            assert!(!explain(r, x).fixes.is_empty(), "{r} {x}");
        }
    }

    #[test]
    fn short_reason_takes_the_first_line_and_cuts_long_text() {
        assert_eq!(short_reason("\n  boom\nWhere: x", 80), "boom");
        assert_eq!(short_reason(&"a".repeat(100), 10).chars().count(), 10);
    }

    #[test]
    fn the_full_log_carries_reason_exit_and_details() {
        let log = full_log("boom", "exit code: 1", "backtrace here");
        assert!(
            log.contains("boom") && log.contains("exit code: 1") && log.contains("backtrace here")
        );
    }
}
