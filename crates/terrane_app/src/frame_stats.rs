//! Frame-time log for profiling. Off unless TERRANE_FRAME_LOG is set to a file path.
//!
//! Every frame the app calls `tick`. Every few seconds one line is appended to the file with the
//! frame count, the fps and the frame-time percentiles (milliseconds) over that window, plus the
//! chunk and triangle counts at the time of the line. The first frame of a window is not counted,
//! because its time includes whatever ran before the window started.
//!
//! Each line also splits the frame: `cpu_*` is the frame's own work (without the display waits), `recv_max` the
//! world-message loop, `pump_max` the prop uploads, `submit_max` the queue submit, `acquire_max` and `present_max`
//! the waits on the display. A high `present_max` with a low `cpu_max` is the GPU or vsync, not the CPU. With
//! TERRANE_FRAME_LOG_SETTLED set, nothing is written until a window with no streaming (`quiet=1`) has passed.
//!
//! Each line also ends with `span_<name>_max`: the largest time in the window for each main-thread span of the
//! frame (see `SPAN_NAMES`). The spans are measured with a `Lap`, which times the work between two marks, so the
//! spans add up to the frame's CPU work less recv and pump (those keep their own fields) and less the display waits.
//!
//! Example (Mac, Terminal):  TERRANE_FRAME_LOG=frames.log ./target/release/terrane_app 7
use std::{
    fs::{File, OpenOptions},
    io::Write,
    path::Path,
    time::{Duration, Instant},
};

/// How long one line of the log covers.
const WINDOW: Duration = Duration::from_secs(3);

/// The main-thread spans of one frame, in the order the frame runs them. Index `i` of a `Lap` is `SPAN_NAMES[i]`.
/// The last column of the frame-stats line prints the largest time each span took in its window.
pub const SPAN_NAMES: [&str; 13] = [
    "menu",       // capture pose, menu frame
    "world",      // world view sync (chunk requests and the sync id)
    "toast",      // toast frame
    "chat",       // chat frame (egui pass for the box and the notifications)
    "player",     // hub clock, item title, player and HUD pickup, sky step
    "aim",        // aim, mining
    "character",  // frame view, character frame, camera eye
    "uniforms",   // globals, lamps, sun, light grid
    "shadow",     // shadow pass recording (inside draw)
    "world_draw", // cull, opaque world, leaves, plants, sky (inside draw)
    "water",      // water, first-person hand (inside draw)
    "ui",         // under layer, glass, pause menu paint (inside draw)
    "readback",   // capture readback and save
];
/// The number of spans in a frame.
pub const SPANS: usize = SPAN_NAMES.len();
pub const MENU: usize = 0;
pub const WORLD: usize = 1;
pub const TOAST: usize = 2;
pub const CHAT: usize = 3;
pub const PLAYER: usize = 4;
pub const AIM: usize = 5;
pub const CHARACTER: usize = 6;
pub const UNIFORMS: usize = 7;
pub const SHADOW: usize = 8;
pub const WORLD_DRAW: usize = 9;
pub const WATER: usize = 10;
pub const UI: usize = 11;
pub const READBACK: usize = 12;

/// Times the work between marks. `end(span)` adds the time since the last mark to that span, then makes this moment
/// the new mark. `reset` moves the mark without adding anything, for work that has its own field.
pub struct Lap {
    last: Instant,
    pub ms: [f32; SPANS],
}

impl Lap {
    pub fn start() -> Lap {
        Lap {
            last: Instant::now(),
            ms: [0.0; SPANS],
        }
    }

    pub fn end(&mut self, span: usize) {
        let now = Instant::now();
        self.ms[span] += (now - self.last).as_secs_f32() * 1e3;
        self.last = now;
        crate::watchdog::span_done(span);
    }

    pub fn reset(&mut self) {
        self.last = Instant::now();
    }
}

/// Where one frame's time went, in milliseconds. `acquire` and `present` are waits on the display (vsync, or the
/// GPU catching up); `cpu` is the frame's own work, everything else.
#[derive(Clone, Copy, Default)]
pub struct Parts {
    pub cpu: f32,
    pub recv: f32,
    pub pump: f32,
    pub submit: f32,
    pub acquire: f32,
    pub present: f32,
    /// Messages taken from the world thread this frame.
    pub msgs: u32,
    /// Prop chunks still waiting for upload.
    pub pending: usize,
    /// The frame's main-thread spans (see `SPAN_NAMES`).
    pub spans: [f32; SPANS],
}

pub struct FrameStats {
    /// Set by TERRANE_FRAME_LOG_SETTLED: write nothing until a window with no streaming has passed.
    wait_settle: bool,
    settled: bool,
    last_chunks: usize,
    cpu: Vec<f32>,
    max: Parts,
    msgs: u32,
    file: File,
    started: Instant,
    last_frame: Option<Instant>,
    window_start: Instant,
    /// Frame times in milliseconds for the current window.
    samples: Vec<f32>,
    /// The largest of each span in the current window.
    max_spans: [f32; SPANS],
}

impl FrameStats {
    /// None unless TERRANE_FRAME_LOG is set. A file that cannot be opened turns the log off, with a note on stderr.
    pub fn from_env() -> Option<FrameStats> {
        let path = std::env::var("TERRANE_FRAME_LOG").ok()?;
        match open(Path::new(&path)) {
            Ok(file) => {
                let now = Instant::now();
                Some(FrameStats {
                    wait_settle: std::env::var_os("TERRANE_FRAME_LOG_SETTLED").is_some(),
                    settled: false,
                    last_chunks: usize::MAX,
                    cpu: Vec::new(),
                    max: Parts::default(),
                    msgs: 0,
                    file,
                    started: now,
                    last_frame: None,
                    window_start: now,
                    samples: Vec::new(),
                    max_spans: [0.0; SPANS],
                })
            }
            Err(e) => {
                eprintln!("TERRANE_FRAME_LOG: cannot open {path}: {e}");
                None
            }
        }
    }

    /// Whether a window with no streaming has passed (see `quiet` in `flush`).
    pub fn settled(&self) -> bool {
        self.settled
    }

    /// Writes `text` into the log as it is, for one-off lines such as the launch timeline. A failed write is dropped.
    pub fn note(&mut self, text: &str) {
        let _ = self.file.write_all(text.as_bytes());
    }

    /// Call once per drawn frame. `chunks` and `triangles` are written with each line.
    pub fn tick(&mut self, now: Instant, chunks: usize, triangles: u32, parts: Parts) {
        self.cpu.push(parts.cpu);
        let m = &mut self.max;
        m.cpu = m.cpu.max(parts.cpu);
        m.recv = m.recv.max(parts.recv);
        m.pump = m.pump.max(parts.pump);
        m.submit = m.submit.max(parts.submit);
        m.acquire = m.acquire.max(parts.acquire);
        m.present = m.present.max(parts.present);
        m.pending = parts.pending;
        self.msgs += parts.msgs;
        for (m, &s) in self.max_spans.iter_mut().zip(parts.spans.iter()) {
            *m = m.max(s);
        }
        if let Some(last) = self.last_frame {
            self.samples.push((now - last).as_secs_f32() * 1000.0);
        }
        self.last_frame = Some(now);
        let span = now - self.window_start;
        if span >= WINDOW && !self.samples.is_empty() {
            self.flush(now, span, chunks, triangles);
        }
    }

    fn flush(&mut self, now: Instant, span: Duration, chunks: usize, triangles: u32) {
        let mut times = std::mem::take(&mut self.samples);
        let mut cpu = std::mem::take(&mut self.cpu);
        let m = std::mem::take(&mut self.max);
        let msgs = std::mem::take(&mut self.msgs);
        let spans = std::mem::replace(&mut self.max_spans, [0.0; SPANS]);
        // Settled: the world sent nothing this window, the chunk count did not move and no props wait.
        let quiet = window_is_quiet(msgs, chunks, self.last_chunks, m.pending);
        self.last_chunks = chunks;
        if quiet {
            self.settled = true;
        }
        if self.wait_settle && !self.settled {
            // Say why the window was not quiet, so a run that never settles can be diagnosed from the log.
            let note = format!(
                "waiting t={:.1}s pose={} msgs={} chunks={} pending={}\n",
                (now - self.started).as_secs_f32(),
                crate::gpu_time::label(),
                msgs,
                chunks,
                m.pending,
            );
            let _ = self.file.write_all(note.as_bytes());
            self.window_start = now;
            return;
        }
        let fps = times.len() as f32 / span.as_secs_f32();
        let mut line = format!(
            "t={:.1}s frames={} fps={:.1} p50={:.2}ms p95={:.2}ms p99={:.2}ms max={:.2}ms chunks={} tris={:.2}M cpu_p99={:.2}ms cpu_max={:.2}ms recv_max={:.2}ms pump_max={:.2}ms submit_max={:.2}ms acquire_max={:.2}ms present_max={:.2}ms msgs={} props_pending={} quiet={}",
            (now - self.started).as_secs_f32(),
            times.len(),
            fps,
            percentile(&mut times, 0.50),
            percentile(&mut times, 0.95),
            percentile(&mut times, 0.99),
            times.last().copied().unwrap_or(0.0),
            chunks,
            triangles as f32 / 1e6,
            percentile(&mut cpu, 0.99),
            m.cpu,
            m.recv,
            m.pump,
            m.submit,
            m.acquire,
            m.present,
            msgs,
            m.pending,
            quiet as u8,
        );
        for (name, ms) in SPAN_NAMES.iter().zip(spans.iter()) {
            line.push_str(&format!(" span_{name}_max={ms:.2}ms"));
        }
        line.push_str(&crate::gpu_time::last_report());
        let pose = crate::gpu_time::label();
        if !pose.is_empty() {
            line.push_str(&format!(" pose={pose}"));
        }
        line.push('\n');
        // A failed write must not stop the game, so the error is dropped.
        let _ = self.file.write_all(line.as_bytes());
        self.window_start = now;
    }
}

fn open(path: &Path) -> std::io::Result<File> {
    OpenOptions::new().create(true).append(true).open(path)
}

/// The value at fraction `p` (0 to 1) of a sorted list, by nearest rank. Sorts `values` in place.
fn percentile(values: &mut [f32], p: f32) -> f32 {
    if values.is_empty() {
        return 0.0;
    }
    values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let rank = ((values.len() as f32 * p).ceil() as usize).clamp(1, values.len());
    values[rank - 1]
}

/// The settle gate: a window is quiet when the world sent no streaming work, the chunk count did not move and no
/// props are waiting. Heartbeats (stats, aim target, pending count) are left out of `msgs` by the caller.
pub fn window_is_quiet(msgs: u32, chunks: usize, last_chunks: usize, pending: usize) -> bool {
    msgs == 0 && chunks == last_chunks && pending == 0
}

#[cfg(test)]
mod tests {
    use super::{percentile, window_is_quiet};

    #[test]
    fn a_lap_adds_the_time_since_its_last_mark_to_one_span() {
        use super::{Lap, CHAT, MENU};
        let mut lap = Lap::start();
        std::thread::sleep(std::time::Duration::from_millis(3));
        lap.end(CHAT);
        assert!(lap.ms[CHAT] >= 2.0, "chat span {}", lap.ms[CHAT]);
        assert_eq!(lap.ms[MENU], 0.0);
        // A reset moves the mark without adding time, so the next span starts from now.
        std::thread::sleep(std::time::Duration::from_millis(3));
        lap.reset();
        let before = lap.ms[CHAT];
        lap.end(MENU);
        assert!(
            lap.ms[MENU] < 2.0,
            "reset should not count the sleep: {}",
            lap.ms[MENU]
        );
        assert_eq!(lap.ms[CHAT], before);
    }

    #[test]
    fn percentiles_by_nearest_rank() {
        let mut v: Vec<f32> = (1..=100).map(|i| i as f32).collect();
        assert_eq!(percentile(&mut v, 0.50), 50.0);
        assert_eq!(percentile(&mut v, 0.95), 95.0);
        assert_eq!(percentile(&mut v, 0.99), 99.0);
        assert_eq!(percentile(&mut v, 1.0), 100.0);
        assert_eq!(percentile(&mut Vec::new(), 0.5), 0.0);
    }

    /// A still camera with nothing loading must settle: a window with no streaming work, the same chunk count and no
    /// props waiting is quiet; any one of those three moving keeps the log waiting.
    #[test]
    fn the_settle_gate_fires_on_a_still_window_and_not_otherwise() {
        assert!(
            window_is_quiet(0, 120, 120, 0),
            "still window should settle"
        );
        assert!(
            !window_is_quiet(1, 120, 120, 0),
            "one streaming message is not quiet"
        );
        assert!(
            !window_is_quiet(0, 121, 120, 0),
            "a chunk added is not quiet"
        );
        assert!(
            !window_is_quiet(0, 120, 120, 3),
            "props waiting are not quiet"
        );
    }
}
