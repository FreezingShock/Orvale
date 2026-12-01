//! GPU timing for the chunk passes. Off unless `TERRANE_GPU_TIME` is set, and only on adapters that
//! support timestamp queries. Enable it on the PC with `set TERRANE_GPU_TIME=1` before `terrane_app`.
//!
//! Each timed pass writes a timestamp when it starts and when it ends. At the end of the frame the values
//! are copied into a small ring of staging buffers. They are read back a frame or two later, once the GPU
//! has finished them, so nothing waits for the GPU and the numbers do not slow the frame. Every 60 samples
//! the medians go to stderr, in milliseconds of GPU time.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// Index of the culling pass A (start and end at 0 and 1 of the query set).
pub const CULL_A: u32 = 0;
/// The opaque and leaf draws of pass 1.
pub const MAIN: u32 = 1;
/// The depth pyramid build and culling pass B. Only runs with occlusion on.
pub const HIZ_CULL_B: u32 = 2;
/// The opaque and leaf draws of pass B, and the water.
pub const PASS_2: u32 = 3;
const PASSES: usize = 4;
const NAMES: [&str; PASSES] = ["cull A", "main", "hi-z + cull B", "pass 2"];
/// Two timestamps per pass.
const QUERIES: u32 = 2 * PASSES as u32;
const BYTES: u64 = QUERIES as u64 * 8;
/// Staging buffers in flight. Three frames of latency is plenty for the readback to be ready.
const RING: usize = 3;
/// Samples per printed median.
const WINDOW: usize = 60;

/// True when the timer should run: the environment asks for it and the adapter has timestamp queries.
/// Prints a note when the environment asks for it but the adapter cannot.
pub fn enabled(adapter_has_timestamps: bool) -> bool {
    if std::env::var_os("TERRANE_GPU_TIME").is_none() {
        return false;
    }
    if !adapter_has_timestamps {
        eprintln!("TERRANE_GPU_TIME: this adapter has no timestamp queries; timing is off");
        return false;
    }
    true
}

struct Slot {
    buf: wgpu::Buffer,
    /// Set by the map callback once the values are readable.
    ready: Arc<AtomicBool>,
    /// True from the frame the slot is resolved into until its values are read back.
    busy: bool,
    /// Whether the hi-z pass ran in the frame held by this slot.
    hiz: bool,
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
    /// Milliseconds per pass, and the whole frame (cull A start to pass 2 end) last.
    samples: [Vec<f64>; PASSES + 1],
    /// Frames whose timestamps could not be taken because every staging slot was still in use.
    skipped: u32,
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
                hiz: false,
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
        }
    }

    /// Timestamps for a compute pass `pass` (one of the constants above).
    pub fn compute(&self, pass: u32) -> wgpu::ComputePassTimestampWrites<'_> {
        wgpu::ComputePassTimestampWrites {
            query_set: &self.set,
            beginning_of_pass_write_index: Some(2 * pass),
            end_of_pass_write_index: Some(2 * pass + 1),
        }
    }

    /// Timestamps for a render pass `pass`.
    pub fn render(&self, pass: u32) -> wgpu::RenderPassTimestampWrites<'_> {
        wgpu::RenderPassTimestampWrites {
            query_set: &self.set,
            beginning_of_pass_write_index: Some(2 * pass),
            end_of_pass_write_index: Some(2 * pass + 1),
        }
    }

    /// Copies this frame's timestamps into a free staging slot. Call once, after the last timed pass and
    /// before the frame's encoder is finished. `hiz` says whether the hi-z pass ran this frame.
    pub fn resolve(&mut self, encoder: &mut wgpu::CommandEncoder, hiz: bool) {
        let Some(i) = self.slots.iter().position(|s| !s.busy) else {
            self.skipped += 1;
            self.pending = None;
            return;
        };
        encoder.resolve_query_set(&self.set, 0..QUERIES, &self.resolve, 0);
        encoder.copy_buffer_to_buffer(&self.resolve, 0, &self.slots[i].buf, 0, BYTES);
        self.slots[i].busy = true;
        self.slots[i].hiz = hiz;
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

    /// Reads back every slot the GPU has finished. Never waits. Prints the medians every `WINDOW` samples.
    pub fn collect(&mut self, device: &wgpu::Device) {
        let _ = device.poll(wgpu::Maintain::Poll);
        let mut due = false;
        for slot in self.slots.iter_mut() {
            if !slot.busy || !slot.ready.load(Ordering::SeqCst) {
                continue;
            }
            let ms = {
                let view = slot.buf.slice(..).get_mapped_range();
                let t: &[u64] = bytemuck::cast_slice(&view);
                let mut ms = [0.0f64; PASSES + 1];
                for (p, m) in ms.iter_mut().take(PASSES).enumerate() {
                    *m = (t[2 * p + 1].saturating_sub(t[2 * p])) as f64 * self.period_ns / 1e6;
                }
                ms[PASSES] = (t[2 * PASSES - 1].saturating_sub(t[0])) as f64 * self.period_ns / 1e6;
                ms
            };
            slot.buf.unmap();
            slot.busy = false;
            slot.ready.store(false, Ordering::SeqCst);
            for p in 0..PASSES {
                // The hi-z pass is not written in frames without occlusion, so its value is not a sample.
                if p == HIZ_CULL_B as usize && !slot.hiz {
                    continue;
                }
                self.samples[p].push(ms[p]);
            }
            self.samples[PASSES].push(ms[PASSES]);
            due |= self.samples[PASSES].len() >= WINDOW;
        }
        if due {
            self.report();
        }
    }

    fn report(&mut self) {
        let mut line = String::from("gpu ms (median of 60):");
        for (p, name) in NAMES.iter().enumerate() {
            let m = median(&mut self.samples[p]);
            if m.is_nan() {
                line.push_str(&format!(" {name} n/a |"));
            } else {
                line.push_str(&format!(" {name} {m:.3} |"));
            }
        }
        let total = median(&mut self.samples[PASSES]);
        line.push_str(&format!(" total {total:.3}"));
        if self.skipped > 0 {
            line.push_str(&format!(" ({} frames not timed)", self.skipped));
            self.skipped = 0;
        }
        eprintln!("{line}");
        for s in self.samples.iter_mut() {
            s.clear();
        }
    }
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
    fn median_of_odd_and_even_counts() {
        assert_eq!(median(&mut [3.0, 1.0, 2.0]), 2.0);
        assert_eq!(median(&mut [4.0, 1.0, 3.0, 2.0]), 2.5);
        assert!(median(&mut []).is_nan());
    }

    #[test]
    fn pass_indices_fit_the_query_set() {
        assert_eq!(2 * PASS_2 + 1, QUERIES - 1);
        assert_eq!(2 * HIZ_CULL_B + 1, 5);
    }
}
