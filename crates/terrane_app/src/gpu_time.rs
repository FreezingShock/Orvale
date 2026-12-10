//! GPU timing for the chunk passes, and a check for slow frame phases.
//!
//! `TERRANE_GPU_TIME` picks the mode (`Mode`): unset or `0`, no timer; `f3`, the timer records only while it is armed
//! (`arm`), which the debug plate does while F3 shows Compact or Full, so the GPU row has a reading; `1`, it records
//! all run, prints medians and runs the slow-phase check (`slow`). Everything that writes to stderr goes through a
//! thread of its own (`log_line`), so the frame loop never waits on a console.
//!
//! The PC bench (10 Dec, 3060 Ti) reported p50 unchanged but p99 of 24 to 34 ms against 5.5 ms with `=1`. The stderr
//! print every 60 samples is the first suspect; the readback itself is a ring of 8 slots mapped without waiting.
//! `f3` stays opt-in until a PC run shows its p99 clean.
//!
//! GPU timing needs the TIMESTAMP_QUERY feature. Each timed pass writes a timestamp when it starts and when
//! it ends. At the end of the frame the values are copied into a small ring of staging buffers. They are read
//! back a frame or two later, once the GPU has finished them, so nothing waits for the GPU and the numbers do
//! not slow the frame. Every 60 samples the medians go to stderr, in milliseconds of GPU time.
//!
//! `slow` prints any frame phase (surface acquire, submit, present, the timer) that takes over 50 ms. It
//! exists to find a stall on a machine where the frame hangs for about a second.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Instant;

/// The culling pass (start and end at 0 and 1 of the query set).
pub const CULL_A: u32 = 0;
/// The opaque and leaf draws.
pub const MAIN: u32 = 1;
/// The water pass.
pub const WATER: u32 = 2;
const PASSES: usize = 3;
const NAMES: [&str; PASSES] = ["cull", "main", "water"];
/// Two timestamps per pass.
const QUERIES: u32 = 2 * PASSES as u32;
const BYTES: u64 = QUERIES as u64 * 8;
/// Staging buffers in flight. At 600 fps the readback takes several frames, and three slots left about
/// two frames in three untimed on the PC. Eight covers that without a stall.
const RING: usize = 8;
/// Samples per printed median.
const WINDOW: usize = 60;

/// The capture pose now on screen. Set by the frame loop when a pose starts, and printed with every GPU
/// median and frame-log line, so a run can be split by view. Timings arrive a few frames late, so the first
/// samples after a pose change still belong to the pose before.
static LABEL: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

/// Names the pose now being drawn.
pub fn set_label(name: &str) {
    if let Ok(mut l) = LABEL.lock() {
        l.clear();
        l.push_str(name);
    }
}

/// The pose now being drawn, or an empty string when no capture runs.
pub fn label() -> String {
    LABEL.lock().map(|l| l.clone()).unwrap_or_default()
}
/// Phases slower than this are printed by `slow`.
const SLOW_MS: f64 = 50.0;

/// How `TERRANE_GPU_TIME` asks the timer to run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    /// No timer. The default until the PC shows the F3 mode is smooth (10 Dec: a PC rerun saw 24 to 34 ms p99 spikes
    /// with the timer on).
    Off,
    /// `f3`: the timer exists and records only while the debug plate shows Compact or Full. Nothing is printed.
    WithF3,
    /// Any other value (`1`): the timer records all run, the medians go to stderr, and `slow` prints stalled phases.
    Always,
}

fn mode_of(value: Option<&str>) -> Mode {
    match value {
        None | Some("") | Some("0") => Mode::Off,
        Some("f3") => Mode::WithF3,
        Some(_) => Mode::Always,
    }
}

fn mode() -> Mode {
    static MODE: OnceLock<Mode> = OnceLock::new();
    *MODE.get_or_init(|| mode_of(std::env::var("TERRANE_GPU_TIME").ok().as_deref()))
}

fn requested() -> bool {
    mode() == Mode::Always
}

/// Writes `line` to stderr from a thread of its own. A write to a console can take tens of milliseconds on Windows,
/// so the frame loop never does it itself.
fn log_line(line: String) {
    static TX: OnceLock<std::sync::mpsc::Sender<String>> = OnceLock::new();
    let tx = TX.get_or_init(|| {
        let (tx, rx) = std::sync::mpsc::channel::<String>();
        std::thread::spawn(move || {
            for line in rx {
                log_line(line);
            }
        });
        tx
    });
    let _ = tx.send(line);
}

/// True when the timer should be made: the adapter has timestamp queries and `TERRANE_GPU_TIME` asks for one
/// (`f3` or any other value except `0`). Prints a note when the environment asks but the adapter cannot.
pub fn enabled(adapter_has_timestamps: bool) -> bool {
    if mode() == Mode::Off {
        return false;
    }
    if !adapter_has_timestamps {
        log_line(
            "TERRANE_GPU_TIME: this adapter has no timestamp queries; timing is off".to_string(),
        );
        return false;
    }
    true
}

/// Prints `phase` when it took longer than 50 ms. Does nothing unless `TERRANE_GPU_TIME=1` (or any value but `f3` and `0`).
pub fn slow(phase: &str, since: Instant) {
    if !requested() {
        return;
    }
    let ms = since.elapsed().as_secs_f64() * 1e3;
    if ms > SLOW_MS {
        log_line(format!("frame phase '{phase}' took {ms:.0} ms"));
    }
}

struct Slot {
    buf: wgpu::Buffer,
    /// Set by the map callback once the values are readable.
    ready: Arc<AtomicBool>,
    /// True from the frame the slot is resolved into until its values are read back.
    busy: bool,
    /// Which passes wrote their timestamps in the frame this slot holds (bit `p` for pass `p`).
    ran: u32,
}

/// Start and end timestamps for the chunk passes, read back without stalling the frame.
pub struct GpuTimer {
    set: wgpu::QuerySet,
    resolve: wgpu::Buffer,
    slots: Vec<Slot>,
    /// Nanoseconds per timestamp tick.
    period_ns: f64,
    /// The slot resolved this frame, waiting for `after_submit` to start its mapping.
    pending: Option<usize>,
    /// Milliseconds per pass, and the whole frame (cull start to water end) last.
    samples: [Vec<f64>; PASSES + 1],
    /// Frames whose timestamps could not be taken because every staging slot was still in use.
    skipped: u32,
    /// The last whole-frame GPU time read back, in milliseconds (cull start to water end), for the debug plate.
    last_ms: Option<f32>,
    /// True while passes record timestamps. See `arm`.
    armed: bool,
    /// Passes that were recorded with timestamps this frame (bit `p` for pass `p`). Cleared by `resolve`.
    ran: AtomicU32,
}

impl GpuTimer {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> GpuTimer {
        let set = device.create_query_set(&wgpu::QuerySetDescriptor {
            label: Some("gpu timer"),
            ty: wgpu::QueryType::Timestamp,
            count: QUERIES,
        });
        let resolve = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("gpu timer resolve"),
            size: BYTES,
            usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let slots = (0..RING)
            .map(|_| Slot {
                buf: device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("gpu timer staging"),
                    size: BYTES,
                    usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                }),
                ready: Arc::new(AtomicBool::new(false)),
                busy: false,
                ran: 0,
            })
            .collect();
        GpuTimer {
            set,
            resolve,
            slots,
            period_ns: queue.get_timestamp_period() as f64,
            pending: None,
            samples: std::array::from_fn(|_| Vec::with_capacity(WINDOW)),
            skipped: 0,
            last_ms: None,
            armed: requested(),
            ran: AtomicU32::new(0),
        }
    }

    /// Arm or disarm the timer for the next frame. `TERRANE_GPU_TIME=1` keeps it armed. A timer that was off starts
    /// with no reading, so a stale one is not shown.
    pub fn arm(&mut self, on: bool) {
        let on = match mode() {
            Mode::Off => false,
            Mode::WithF3 => on,
            Mode::Always => true,
        };
        if on && !self.armed {
            self.last_ms = None;
        }
        self.armed = on;
    }

    /// True while passes record timestamps this frame.
    pub fn armed(&self) -> bool {
        self.armed
    }

    /// True while the frame must still resolve, map or read back: armed, or a slot is still in flight.
    pub fn busy(&self) -> bool {
        self.armed || self.pending.is_some() || self.slots.iter().any(|s| s.busy)
    }

    /// Timestamps for a compute pass `pass` (one of the constants above).
    pub fn compute(&self, pass: u32) -> wgpu::ComputePassTimestampWrites<'_> {
        self.mark(pass);
        wgpu::ComputePassTimestampWrites {
            query_set: &self.set,
            beginning_of_pass_write_index: Some(2 * pass),
            end_of_pass_write_index: Some(2 * pass + 1),
        }
    }

    /// Timestamps for a render pass `pass`.
    pub fn render(&self, pass: u32) -> wgpu::RenderPassTimestampWrites<'_> {
        self.mark(pass);
        wgpu::RenderPassTimestampWrites {
            query_set: &self.set,
            beginning_of_pass_write_index: Some(2 * pass),
            end_of_pass_write_index: Some(2 * pass + 1),
        }
    }

    /// Notes that `pass` was recorded with timestamps this frame.
    fn mark(&self, pass: u32) {
        self.ran.fetch_or(1 << pass, Ordering::Relaxed);
    }

    /// Copies this frame's timestamps into a free staging slot. Call once, after the last timed pass and
    /// before the frame's encoder is finished.
    pub fn resolve(&mut self, encoder: &mut wgpu::CommandEncoder) {
        if !self.armed {
            return;
        }
        let ran = self.ran.swap(0, Ordering::Relaxed);
        let Some(i) = self.slots.iter().position(|s| !s.busy) else {
            self.skipped += 1;
            self.pending = None;
            return;
        };
        encoder.resolve_query_set(&self.set, 0..QUERIES, &self.resolve, 0);
        encoder.copy_buffer_to_buffer(&self.resolve, 0, &self.slots[i].buf, 0, BYTES);
        self.slots[i].busy = true;
        self.slots[i].ran = ran;
        self.pending = Some(i);
    }

    /// Call after the frame's submit. Starts mapping the staging slot this frame wrote; the mapping is
    /// only allowed once the copy has been submitted.
    pub fn after_submit(&mut self) {
        let Some(i) = self.pending.take() else {
            return;
        };
        let slot = &self.slots[i];
        let ready = slot.ready.clone();
        ready.store(false, Ordering::SeqCst);
        slot.buf.slice(..).map_async(wgpu::MapMode::Read, move |r| {
            if r.is_ok() {
                ready.store(true, Ordering::SeqCst);
            }
        });
    }

    /// The last whole-frame GPU time read back, in milliseconds, or None before the first one.
    pub fn last_ms(&self) -> Option<f32> {
        self.last_ms
    }

    /// Reads back every slot the GPU has finished. Never waits. Prints the medians every `WINDOW` samples.
    pub fn collect(&mut self, device: &wgpu::Device) {
        let _ = device.poll(wgpu::PollType::Poll);
        let mut due = false;
        for slot in self.slots.iter_mut() {
            if !slot.busy || !slot.ready.load(Ordering::SeqCst) {
                continue;
            }
            let ms = {
                let view = slot
                    .buf
                    .slice(..)
                    .get_mapped_range()
                    .expect("timing buffer is mapped");
                let t: &[u64] = bytemuck::cast_slice(&view);
                pass_ms(slot.ran, t, self.period_ns)
            };
            slot.buf.unmap();
            slot.busy = false;
            slot.ready.store(false, Ordering::SeqCst);
            if let Some(&total) = ms.get(PASSES).filter(|m| !m.is_nan()) {
                self.last_ms = Some(total as f32);
            }
            // The stderr medians are for `TERRANE_GPU_TIME=1` runs; the debug plate only needs `last_ms`.
            if requested() {
                for (p, &m) in ms.iter().enumerate() {
                    // A pass that did not run this frame has no timestamps, so it adds no sample.
                    if !m.is_nan() {
                        self.samples[p].push(m);
                    }
                }
                due |= self.samples[PASSES].len() >= WINDOW;
            }
        }
        if due {
            self.report();
        }
    }

    fn report(&mut self) {
        let pose = label();
        let mut line = if pose.is_empty() {
            String::from("gpu ms (median of 60):")
        } else {
            format!("gpu ms (median of 60) pose={pose}:")
        };
        for (p, name) in NAMES.iter().enumerate() {
            let m = median(&mut self.samples[p]);
            line.push_str(&format!(" {name} {} |", fmt_ms(m)));
        }
        let total = median(&mut self.samples[PASSES]);
        line.push_str(&format!(" total {}", fmt_ms(total)));
        if self.skipped > 0 {
            line.push_str(&format!(" ({} frames not timed)", self.skipped));
            self.skipped = 0;
        }
        log_line(line);
        for s in self.samples.iter_mut() {
            s.clear();
        }
    }
}

/// Milliseconds to three decimals, or "-" when no frame produced a sample (a pass that never ran).
fn fmt_ms(ms: f64) -> String {
    if ms.is_nan() {
        "-".to_string()
    } else {
        format!("{ms:.3}")
    }
}

/// Milliseconds for each timed pass, and the whole timed span last, from one slot's timestamps.
///
/// `ran` holds bit `p` for each pass `p` that was recorded this frame. A pass that did not run (the cull pass
/// when the GPU culler is off) has stale or zero timestamps, so it is NaN and it is left out of the span. The
/// span runs from the earliest start to the latest end among the passes that ran. It is NaN when none ran.
fn pass_ms(ran: u32, t: &[u64], period_ns: f64) -> [f64; PASSES + 1] {
    let mut ms = [f64::NAN; PASSES + 1];
    let mut start = u64::MAX;
    let mut end = 0u64;
    for p in 0..PASSES {
        if ran & (1 << p) == 0 {
            continue;
        }
        let (s, e) = (t[2 * p], t[2 * p + 1]);
        ms[p] = e.saturating_sub(s) as f64 * period_ns / 1e6;
        start = start.min(s);
        end = end.max(e);
    }
    if ran & ((1 << PASSES) - 1) != 0 {
        ms[PASSES] = end.saturating_sub(start) as f64 * period_ns / 1e6;
    }
    ms
}

/// Median of `v`, which it sorts. NaN when empty.
fn median(v: &mut [f64]) -> f64 {
    if v.is_empty() {
        return f64::NAN;
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let n = v.len();
    if n % 2 == 1 {
        v[n / 2]
    } else {
        (v[n / 2 - 1] + v[n / 2]) / 2.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_environment_picks_a_mode() {
        assert_eq!(mode_of(None), Mode::Off);
        assert_eq!(mode_of(Some("")), Mode::Off);
        assert_eq!(mode_of(Some("0")), Mode::Off);
        assert_eq!(mode_of(Some("f3")), Mode::WithF3);
        assert_eq!(mode_of(Some("1")), Mode::Always);
        assert_eq!(mode_of(Some("yes")), Mode::Always);
    }

    #[test]
    fn median_of_odd_and_even_counts() {
        assert_eq!(median(&mut [3.0, 1.0, 2.0]), 2.0);
        assert_eq!(median(&mut [4.0, 1.0, 3.0, 2.0]), 2.5);
        assert!(median(&mut []).is_nan());
    }

    #[test]
    fn total_leaves_out_a_pass_that_did_not_run() {
        // The cull pass (0, 1) did not run, so its slots still hold zero. Main is 1 ms, water is 0.5 ms, and
        // the timer ticks in 1 ns. The total must be main's start to water's end, not water's end from zero.
        let t = [0, 0, 5_000_000, 6_000_000, 6_000_000, 6_500_000];
        let ms = pass_ms(0b110, &t, 1.0);
        assert!(ms[0].is_nan());
        assert!((ms[1] - 1.0).abs() < 1e-9);
        assert!((ms[2] - 0.5).abs() < 1e-9);
        assert!((ms[PASSES] - 1.5).abs() < 1e-9);
    }

    #[test]
    fn total_spans_every_pass_when_all_run() {
        let t = [1_000, 2_000, 3_000, 4_000, 4_500, 6_000];
        let ms = pass_ms(0b111, &t, 1.0);
        assert!((ms[PASSES] - 5_000.0 / 1e6).abs() < 1e-12);
        assert!(pass_ms(0, &t, 1.0)[PASSES].is_nan());
    }

    #[test]
    fn pass_indices_fit_the_query_set() {
        assert_eq!(2 * WATER + 1, QUERIES - 1);
        assert_eq!(2 * MAIN + 1, 3);
    }
}
