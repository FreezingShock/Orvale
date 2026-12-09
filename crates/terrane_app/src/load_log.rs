//! The load timeline: when the world finished the nearby chunks and then every chunk in view, in milliseconds from
//! `startup::begin`. Set `TERRANE_LOAD_LOG=1` and the game prints one `load <event> t=<ms>ms` line to stderr for each
//! event, once per launch. Nothing is read or changed; the marks are timestamps only, and off by default.
//!
//! Events: `near_done` (no unsent chunk within four chunks of the camera), `all_done` (nothing queued, in a batch or in
//! flight). Read them next to the `startup` line of the frame log for the first frame.
use std::sync::Mutex;
use std::sync::OnceLock;

/// Whether `TERRANE_LOAD_LOG` is set, read once.
pub fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("TERRANE_LOAD_LOG").is_some_and(|v| v == "1"))
}

/// Events already printed this launch, so each one shows once.
static DONE: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());

/// Prints `event` with its time, the first time it is seen. Does nothing when the log is off.
pub fn mark(event: &'static str) {
    if !enabled() {
        return;
    }
    if let Ok(mut done) = DONE.lock() {
        if done.contains(&event) {
            return;
        }
        done.push(event);
    }
    eprintln!("load {event} t={:.1}ms", crate::startup::elapsed_ms());
}
