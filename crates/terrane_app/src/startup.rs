//! The launch timeline: when each step of starting the game finished, in milliseconds from `begin`.
//!
//! Steps call `mark` as they finish. The app writes them as one `startup` line into the frame log (TERRANE_FRAME_LOG)
//! once the first frame is on screen, so a launch can be read next to the frame times. Marks cost one lock and one
//! `Instant` read each, and nothing is written when the frame log is off.
//!
//! Example line: `startup first_frame=1234.5ms seed=12.3ms gpu=540.1ms ...` (each value is the time since `begin`).
use std::sync::Mutex;
use std::sync::OnceLock;
use std::time::Instant;

static START: OnceLock<Instant> = OnceLock::new();
static MARKS: Mutex<Vec<(&'static str, f32)>> = Mutex::new(Vec::new());
static BACKEND: Mutex<String> = Mutex::new(String::new());
static ADAPTER: Mutex<String> = Mutex::new(String::new());

/// Starts the clock. The first call wins, so the earliest caller sets the zero.
pub fn begin() {
    START.get_or_init(Instant::now);
}

/// Milliseconds since `begin`, or zero before it.
pub fn elapsed_ms() -> f32 {
    START.get().map_or(0.0, |s| s.elapsed().as_secs_f32() * 1e3)
}

/// Records that step `name` has finished, now. Does nothing before `begin`. Only the first time a name is marked
/// counts, so a step inside the frame loop is timed for the first frame and later frames add nothing.
pub fn mark(name: &'static str) {
    if let Some(start) = START.get() {
        let ms = start.elapsed().as_secs_f32() * 1e3;
        if let Ok(mut marks) = MARKS.lock() {
            if !marks.iter().any(|(n, _)| *n == name) {
                marks.push((name, ms));
            }
        }
    }
}

/// How many of `names` have been marked so far, counting from the first (stops at the first one still missing),
/// so the launch splash can show real progress.
pub fn reached(names: &[&str]) -> usize {
    MARKS.lock().map_or(0, |m| {
        names
            .iter()
            .take_while(|n| m.iter().any(|(k, _)| k == *n))
            .count()
    })
}

/// Notes which graphics backend the device runs on (Vulkan, Metal or DX12), for the launch line.
pub fn set_backend(name: &str) {
    if let Ok(mut b) = BACKEND.lock() {
        *b = name.to_string();
    }
}

/// Notes the graphics adapter's name (such as "NVIDIA GeForce RTX 3060 Ti"), for the debug plate.
pub fn set_adapter(name: &str) {
    if let Ok(mut a) = ADAPTER.lock() {
        *a = name.to_string();
    }
}

/// The adapter's name, or "-" before the device is made.
pub fn adapter() -> String {
    let name = ADAPTER.lock().map(|a| a.clone()).unwrap_or_default();
    if name.is_empty() {
        "-".to_string()
    } else {
        name
    }
}

/// The graphics backend (Vulkan, Metal or DX12), or "-" before the device is made.
pub fn backend() -> String {
    let b = BACKEND.lock().map(|b| b.clone()).unwrap_or_default();
    if b.is_empty() {
        "-".to_string()
    } else {
        b
    }
}

/// The marks so far, in the order they were recorded, as one log line. Empty if nothing was recorded.
pub fn line() -> String {
    let marks = MARKS.lock().map(|m| m.clone()).unwrap_or_default();
    let mut out = String::from("startup");
    if let Ok(b) = BACKEND.lock() {
        if !b.is_empty() {
            out.push_str(&format!(" backend={b}"));
        }
    }
    for (name, ms) in marks {
        out.push_str(&format!(" {name}={ms:.1}ms"));
    }
    out.push('\n');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_come_out_in_order() {
        begin();
        mark("a");
        mark("b");
        let line = line();
        let a = line.find("a=").expect("mark a");
        let b = line.find("b=").expect("mark b");
        assert!(line.starts_with("startup") && a < b && line.ends_with('\n'));
    }
}
