//! Hang watchdog. A background thread watches a heartbeat the main thread keeps while it works. When the main
//! thread stays inside one event or frame for longer than the limit (default 5 s, `TERRANE_HANG_SECS`), the thread
//! appends a report to the log file: how long it has been stuck, the frame number, the last frame span that finished
//! (so the stall is in the span after it), the last startup mark and how many threads the process has.
//! Windows closes a window that stops answering for ~5 s with no trace; this leaves one. Off unless `start` is given
//! a path, so the engine stays generic: the game picks the file. Cost: a few relaxed atomic stores per frame.
use std::{
    fs::OpenOptions,
    io::Write,
    path::PathBuf,
    sync::atomic::{AtomicU64, AtomicU8, Ordering::Relaxed},
    sync::OnceLock,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const IDLE: u8 = 0;
const IN_EVENT: u8 = 1;
const IN_FRAME: u8 = 2;

static ORIGIN: OnceLock<Instant> = OnceLock::new();
static ON: AtomicU8 = AtomicU8::new(0);
static STATE: AtomicU8 = AtomicU8::new(IDLE);
static BEAT_MS: AtomicU64 = AtomicU64::new(0);
static FRAME: AtomicU64 = AtomicU64::new(0);
static NOTE: AtomicU8 = AtomicU8::new(0);
const NOTES: [&str; 3] = [
    "",
    "waiting for the world thread to finish and save (quit)",
    "waiting for the world thread's save reply",
];
/// Index of the last frame span that finished (`frame_stats` constants), 255 before the first.
static SPAN: AtomicU8 = AtomicU8::new(255);

fn now_ms() -> u64 {
    ORIGIN.get_or_init(Instant::now).elapsed().as_millis() as u64
}

fn beat() {
    if ON.load(Relaxed) != 0 {
        BEAT_MS.store(now_ms(), Relaxed);
    }
}

/// Called at the top of a window event. Dropping the guard marks the main thread idle again.
pub struct EventGuard;

pub fn event() -> EventGuard {
    if ON.load(Relaxed) != 0 && STATE.load(Relaxed) != IN_FRAME {
        STATE.store(IN_EVENT, Relaxed);
        beat();
    }
    EventGuard
}

impl Drop for EventGuard {
    fn drop(&mut self) {
        if ON.load(Relaxed) != 0 {
            STATE.store(IDLE, Relaxed);
        }
    }
}

/// Called at the start of `App::frame`.
pub fn frame_start() {
    if ON.load(Relaxed) != 0 {
        FRAME.fetch_add(1, Relaxed);
        SPAN.store(255, Relaxed);
        STATE.store(IN_FRAME, Relaxed);
        beat();
    }
}

/// Names a blocking wait the main thread is about to start (1 = quit join, 2 = save reply); 0 clears it.
pub fn note(n: u8) {
    if ON.load(Relaxed) != 0 {
        NOTE.store(n, Relaxed);
        beat();
    }
}

/// Called whenever a frame span finishes.
pub fn span_done(span: usize) {
    if ON.load(Relaxed) != 0 {
        SPAN.store(span as u8, Relaxed);
        beat();
    }
}

fn thread_count() -> String {
    #[cfg(target_os = "linux")]
    if let Ok(s) = std::fs::read_to_string("/proc/self/status") {
        if let Some(l) = s.lines().find(|l| l.starts_with("Threads:")) {
            return l[8..].trim().to_string();
        }
    }
    "unknown".to_string()
}

fn report(path: &PathBuf, stuck_ms: u64, state: u8) {
    if let Ok(meta) = std::fs::metadata(path) {
        if meta.len() > 64 * 1024 {
            let _ = std::fs::remove_file(path);
        }
    }
    let span = SPAN.load(Relaxed);
    let names = crate::frame_stats::SPAN_NAMES;
    let after = names.get(span as usize).copied().unwrap_or("(frame start)");
    let unix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let text = format!(
        "[unix {unix}] main thread stuck {stuck_ms} ms in {} (frame {}). Last span that finished: {after}; \
         the stall is in the work after it. Blocking wait: {}. Last startup mark: {}. Process threads: {}. Run time {:.0} s.\n",
        if state == IN_FRAME { "a frame" } else { "an event handler" },
        FRAME.load(Relaxed),
        NOTES.get(NOTE.load(Relaxed) as usize).copied().filter(|n| !n.is_empty()).unwrap_or("none noted"),
        crate::startup::line().replace('\n', " "),
        thread_count(),
        now_ms() as f64 / 1e3,
    );
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = f.write_all(text.as_bytes());
    }
}

/// Start the watchdog thread, writing reports to `path`. Call once, before the window opens.
pub fn start(path: PathBuf) {
    let limit_ms = std::env::var("TERRANE_HANG_SECS")
        .ok()
        .and_then(|v| v.parse::<f64>().ok())
        .map_or(5000, |s| (s * 1000.0) as u64);
    now_ms();
    if ON.swap(1, Relaxed) != 0 {
        return;
    }
    let _ = std::thread::Builder::new()
        .name("hang-watchdog".into())
        .spawn(move || {
            let mut reported_beat = u64::MAX;
            loop {
                std::thread::sleep(Duration::from_millis(500));
                let state = STATE.load(Relaxed);
                let beat = BEAT_MS.load(Relaxed);
                if state == IDLE {
                    continue;
                }
                let stuck = now_ms().saturating_sub(beat);
                if stuck >= limit_ms && beat != reported_beat {
                    reported_beat = beat;
                    report(&path, stuck, state);
                }
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stalled_frame_is_reported_once() {
        let path = std::env::temp_dir().join(format!("terrane_hang_{}.txt", std::process::id()));
        let _ = std::fs::remove_file(&path);
        std::env::set_var("TERRANE_HANG_SECS", "0.6");
        start(path.clone());
        frame_start();
        span_done(crate::frame_stats::WORLD);
        std::thread::sleep(Duration::from_millis(2500));
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(text.lines().count(), 1, "{text}");
        assert!(text.contains("a frame"));
        let _ = std::fs::remove_file(&path);
    }
}
