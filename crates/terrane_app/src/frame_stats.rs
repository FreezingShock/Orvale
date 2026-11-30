//! Frame-time log for profiling. Off unless TERRANE_FRAME_LOG is set to a file path.
//!
//! Every frame the app calls `tick`. Every few seconds one line is appended to the file with the
//! frame count, the fps and the frame-time percentiles (milliseconds) over that window, plus the
//! chunk and triangle counts at the time of the line. The first frame of a window is not counted,
//! because its time includes whatever ran before the window started.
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

pub struct FrameStats {
    file: File,
    started: Instant,
    last_frame: Option<Instant>,
    window_start: Instant,
    /// Frame times in milliseconds for the current window.
    samples: Vec<f32>,
}

impl FrameStats {
    /// None unless TERRANE_FRAME_LOG is set. A file that cannot be opened turns the log off, with a note on stderr.
    pub fn from_env() -> Option<FrameStats> {
        let path = std::env::var("TERRANE_FRAME_LOG").ok()?;
        match open(Path::new(&path)) {
            Ok(file) => {
                let now = Instant::now();
                Some(FrameStats {
                    file,
                    started: now,
                    last_frame: None,
                    window_start: now,
                    samples: Vec::new(),
                })
            }
            Err(e) => {
                eprintln!("TERRANE_FRAME_LOG: cannot open {path}: {e}");
                None
            }
        }
    }

    /// Call once per drawn frame. `chunks` and `triangles` are written with each line.
    pub fn tick(&mut self, now: Instant, chunks: usize, triangles: u32) {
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
        let fps = times.len() as f32 / span.as_secs_f32();
        let line = format!(
            "t={:.1}s frames={} fps={:.1} p50={:.2}ms p95={:.2}ms p99={:.2}ms max={:.2}ms chunks={} tris={:.2}M\n",
            (now - self.started).as_secs_f32(),
            times.len(),
            fps,
            percentile(&mut times, 0.50),
            percentile(&mut times, 0.95),
            percentile(&mut times, 0.99),
            times.last().copied().unwrap_or(0.0),
            chunks,
            triangles as f32 / 1e6,
        );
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

#[cfg(test)]
mod tests {
    use super::percentile;

    #[test]
    fn percentiles_by_nearest_rank() {
        let mut v: Vec<f32> = (1..=100).map(|i| i as f32).collect();
        assert_eq!(percentile(&mut v, 0.50), 50.0);
        assert_eq!(percentile(&mut v, 0.95), 95.0);
        assert_eq!(percentile(&mut v, 0.99), 99.0);
        assert_eq!(percentile(&mut v, 1.0), 100.0);
        assert_eq!(percentile(&mut Vec::new(), 0.5), 0.0);
    }
}
