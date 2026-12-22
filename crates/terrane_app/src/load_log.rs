//! The load timeline: when the world finished the nearby chunks and then every chunk in view, in milliseconds from
//! `startup::begin`. Set `TERRANE_LOAD_LOG=1` and the game prints one `load <event> t=<ms>ms` line to stderr for each
//! event, once per world load. Nothing is read or changed; the marks are timestamps only, and off by default.
//!
//! Events: `near_done` (no unsent chunk within four chunks of the camera), `near_in` (the render side has taken all of
//! those), `all_done` (nothing queued, in a batch or in flight). Times count from `startup::begin`; opening a listed
//! world prints `load open` and restarts them from there. Read the launch ones next to the `startup` line of the frame
//! log for the first frame.
use std::sync::atomic::{AtomicI64, AtomicU32, AtomicU64, Ordering};
use std::sync::Mutex;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

/// Whether `TERRANE_LOAD_LOG` is set, read once.
pub fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("TERRANE_LOAD_LOG").is_some_and(|v| v == "1"))
}

/// Events already printed for this world load, so each one shows once.
static DONE: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());

/// Counts world loads, so a world thread that is being replaced cannot mark the new load.
static EPOCH: AtomicU32 = AtomicU32::new(0);
/// When this world load began, in `startup::elapsed_ms` (the bits of an f32; zero for the launch).
static ZERO: AtomicU32 = AtomicU32::new(0);
/// Chunk messages the render side still has to take before the nearby chunks are all in. Negative: not waiting.
static NEAR_LEFT: AtomicI64 = AtomicI64::new(-1);

/// The load a world thread belongs to: read once as it starts and passed to `mark_from`.
pub fn epoch() -> u32 {
    EPOCH.load(Ordering::Relaxed)
}

/// Starts the timing over, for opening another world. Prints `load open` with the time since the launch.
pub fn restart() {
    if !enabled() {
        return;
    }
    let now = crate::startup::elapsed_ms();
    EPOCH.fetch_add(1, Ordering::Relaxed);
    ZERO.store(now.to_bits(), Ordering::Relaxed);
    NEAR_LEFT.store(-1, Ordering::Relaxed);
    if let Ok(mut done) = DONE.lock() {
        done.clear();
    }
    for total in TOTAL_NANOS.iter().chain(&TOTAL_CALLS) {
        total.store(0, Ordering::Relaxed);
    }
    MESSAGES.store(0, Ordering::Relaxed);
    eprintln!("load open t={now:.1}ms");
}

/// `near_done` from the world thread of load `epoch`, with `unsent_to_app` chunk messages still in the channel:
/// once the render side has taken that many, it marks `near_in`.
pub fn near_sent(epoch: u32, unsent_to_app: usize) {
    if !enabled() || epoch != self::epoch() || seen("near_done") {
        return;
    }
    mark("near_done");
    NEAR_LEFT.store(unsent_to_app as i64, Ordering::Relaxed);
    if unsent_to_app == 0 {
        mark("near_in");
    }
}

/// The render side took one chunk message.
pub fn chunk_taken() {
    if enabled()
        && NEAR_LEFT.load(Ordering::Relaxed) > 0
        && NEAR_LEFT.fetch_sub(1, Ordering::Relaxed) == 1
    {
        mark("near_in");
    }
}

/// `mark` for a world thread: nothing when its load has been replaced.
pub fn mark_from(epoch: u32, event: &'static str) {
    if epoch == self::epoch() {
        mark(event);
    }
}

fn seen(event: &str) -> bool {
    DONE.lock().is_ok_and(|d| d.contains(&event))
}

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
    let since = f32::from_bits(ZERO.load(Ordering::Relaxed));
    eprintln!(
        "load {event} t={:.1}ms",
        crate::startup::elapsed_ms() - since
    );
    eprintln!("load {event} {}", totals());
    // The launch steps so far (first frame, pipelines, play), so a wait can be told from work.
    eprint!("load {event} {}", crate::startup::line());
}

/// Counts the messages one frame took from the world thread. Does nothing when the load log is off.
pub fn took(messages: u32) {
    if enabled() {
        MESSAGES.fetch_add(u64::from(messages), Ordering::Relaxed);
    }
}

/// Every stage since the launch, so a load can be read off the line under its mark: `send` is the world thread
/// waiting for the mesh pool, `idle` is it waiting for the render side, and `upload`'s count is the frames drawn.
fn totals() -> String {
    let mut out = format!("totals: messages {};", MESSAGES.load(Ordering::Relaxed));
    for (i, name) in NAMES.iter().enumerate() {
        let ns = TOTAL_NANOS[i].load(Ordering::Relaxed);
        let n = TOTAL_CALLS[i].load(Ordering::Relaxed);
        out += &format!(" {name} {:.0} ms in {n};", ns as f64 / 1e6);
    }
    out
}

/// The stages timed by `add` while the load log is on.
#[derive(Clone, Copy)]
pub enum Stage {
    /// The world thread preparing a batch: cache reads, generation, edits, cache writes.
    Prepare,
    /// One chunk meshed on the pool (summed over the pool, so it can exceed wall time).
    Mesh,
    /// The world thread waiting to send a finished batch.
    Send,
    /// The world thread choosing what is wanted (the reselect).
    Reselect,
    /// The world thread asleep because the render side is behind.
    Idle,
    /// The render side taking finished chunks in one frame (the receive loop, including the GPU upload).
    Upload,
}

const NAMES: [&str; 6] = ["prepare", "mesh", "send", "reselect", "idle", "upload"];
static NANOS: [AtomicU64; 6] = [const { AtomicU64::new(0) }; 6];
static CALLS: [AtomicU64; 6] = [const { AtomicU64::new(0) }; 6];
static LAST_REPORT: Mutex<Option<Instant>> = Mutex::new(None);
/// The same sums since the launch, printed with `near_done` and `all_done` (`totals`).
static TOTAL_NANOS: [AtomicU64; 6] = [const { AtomicU64::new(0) }; 6];
static TOTAL_CALLS: [AtomicU64; 6] = [const { AtomicU64::new(0) }; 6];
/// Messages the render side has taken from the world thread since the launch.
static MESSAGES: AtomicU64 = AtomicU64::new(0);

/// Adds one span to `stage`. Does nothing when the load log is off.
pub fn add(stage: Stage, d: Duration) {
    if !enabled() {
        return;
    }
    let i = stage as usize;
    NANOS[i].fetch_add(d.as_nanos() as u64, Ordering::Relaxed);
    CALLS[i].fetch_add(1, Ordering::Relaxed);
    TOTAL_NANOS[i].fetch_add(d.as_nanos() as u64, Ordering::Relaxed);
    TOTAL_CALLS[i].fetch_add(1, Ordering::Relaxed);
}

/// The time spent in each stage since the last line, every 2 s while the load log is on. Each stage is a sum over
/// the threads that reach it, so the mesh total can be larger than the wall time. None between lines.
pub fn report_if_due() -> Option<String> {
    if !enabled() {
        return None;
    }
    let mut last = LAST_REPORT.lock().ok()?;
    let now = Instant::now();
    if last.is_some_and(|t| now.duration_since(t) < Duration::from_secs(2)) {
        return None;
    }
    *last = Some(now);
    let mut out = String::from("load spans (2 s, summed over threads):");
    for (i, name) in NAMES.iter().enumerate() {
        let ns = NANOS[i].swap(0, Ordering::Relaxed);
        let n = CALLS[i].swap(0, Ordering::Relaxed);
        out += &format!(" {name} {:.0} ms in {n};", ns as f64 / 1e6);
    }
    Some(out)
}
