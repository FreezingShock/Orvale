//! The frame-time history behind the debug plate's graph and its "1% low" reading.
//!
//! A fixed ring of the last `KEPT` frame times, in milliseconds. Pushing a frame writes one slot and moves one index:
//! no allocation, no sorting. The numbers that need a sort (the 1% low and the worst frame) are computed by `stats`,
//! which the caller asks for a few times a second, not every frame. The graph draws the newest `BARS` frames
//! (`bars`), scaled to the smallest step of `SCALES` that holds the slowest frame still in the ring, so the vertical
//! scale does not jitter from frame to frame.
//!
//! Pure data: nothing here draws, and the tests run without a window.

/// Frames kept. Four seconds at 60 frames a second, one second at 240.
pub const KEPT: usize = 240;
/// Frames the graph draws: the newest of the ring.
pub const BARS: usize = 120;
/// The graph's vertical scales, in milliseconds: 30 fps, 15 fps, and so on. Each is twice the one before.
pub const SCALES: [f32; 5] = [33.3, 66.7, 133.3, 266.7, 533.3];
/// The scale names, drawn in the graph's corner. Static, so drawing one allocates nothing.
pub const SCALE_NAMES: [&str; 5] = ["33 ms", "67 ms", "133 ms", "267 ms", "533 ms"];
/// A frame at or under this many milliseconds is a clean 60 fps frame.
pub const GOOD_MS: f32 = 1000.0 / 60.0;
/// A frame over `GOOD_MS` and at or under this is a slow frame (30 fps). Over it is a hitch.
pub const SLOW_MS: f32 = 1000.0 / 30.0;

/// What the ring says about its frames, computed on demand.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stats {
    /// The slowest frame in the ring, in milliseconds.
    pub worst_ms: f32,
    /// The frame rate of the slowest 1% of frames (at least one frame), averaged. 0 before any frame.
    pub low_fps: f32,
}

/// The last `KEPT` frame times.
#[derive(Clone)]
pub struct History {
    ms: [f32; KEPT],
    /// The slot the next frame goes into.
    head: usize,
    /// Frames held, up to `KEPT`.
    len: usize,
}

impl Default for History {
    fn default() -> Self {
        History {
            ms: [0.0; KEPT],
            head: 0,
            len: 0,
        }
    }
}

impl History {
    /// Add one frame of `ms` milliseconds. A zero, negative or non-finite time is skipped.
    pub fn push(&mut self, ms: f32) {
        if !(ms.is_finite() && ms > 0.0) {
            return;
        }
        self.ms[self.head] = ms;
        self.head = (self.head + 1) % KEPT;
        self.len = (self.len + 1).min(KEPT);
    }

    /// Frames held now.
    pub fn len(&self) -> usize {
        self.len
    }

    /// True before the first frame.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// The `i`th newest frame, 0 being the latest. 0.0 past the end.
    pub fn newest(&self, i: usize) -> f32 {
        if i >= self.len {
            return 0.0;
        }
        self.ms[(self.head + KEPT - 1 - i) % KEPT]
    }

    /// The newest `BARS` frames (fewer while the ring fills), oldest first, so a graph drawn left to right runs
    /// forward in time.
    pub fn bars(&self) -> impl Iterator<Item = f32> + '_ {
        let n = self.len.min(BARS);
        (0..n).rev().map(move |i| self.newest(i))
    }

    /// The slowest frame in the whole ring.
    pub fn worst(&self) -> f32 {
        (0..self.len).map(|i| self.newest(i)).fold(0.0, f32::max)
    }

    /// The index into `SCALES` the graph uses: the smallest scale that holds the slowest frame in the ring.
    pub fn scale_index(&self) -> usize {
        let worst = self.worst();
        SCALES
            .iter()
            .position(|&s| worst <= s)
            .unwrap_or(SCALES.len() - 1)
    }

    /// The worst frame and the 1% low. Copies the ring onto the stack and sorts it, so call it a few times a second.
    pub fn stats(&self) -> Stats {
        if self.len == 0 {
            return Stats::default();
        }
        let mut sorted = [0.0_f32; KEPT];
        for (i, slot) in sorted.iter_mut().enumerate().take(self.len) {
            *slot = self.newest(i);
        }
        let held = &mut sorted[..self.len];
        // Slowest first.
        held.sort_unstable_by(|a, b| b.total_cmp(a));
        let n = (self.len / 100).max(1);
        let mean: f32 = held[..n].iter().sum::<f32>() / n as f32;
        Stats {
            worst_ms: held[0],
            low_fps: 1000.0 / mean,
        }
    }
}

/// How a frame of `ms` milliseconds is graded: 0 clean, 1 slow, 2 hitch.
pub fn grade(ms: f32) -> u8 {
    if ms <= GOOD_MS {
        0
    } else if ms <= SLOW_MS {
        1
    } else {
        2
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_ring_has_no_frames_and_no_stats() {
        let h = History::default();
        assert!(h.is_empty());
        assert_eq!(h.bars().count(), 0);
        assert_eq!(h.stats(), Stats::default());
        assert_eq!(h.scale_index(), 0);
    }

    #[test]
    fn bad_frames_are_skipped() {
        let mut h = History::default();
        for bad in [0.0, -3.0, f32::NAN, f32::INFINITY] {
            h.push(bad);
        }
        assert!(h.is_empty());
        h.push(8.0);
        assert_eq!(h.len(), 1);
    }

    #[test]
    fn bars_run_oldest_to_newest() {
        let mut h = History::default();
        for k in 1..=5 {
            h.push(k as f32);
        }
        let bars: Vec<f32> = h.bars().collect();
        assert_eq!(bars, vec![1.0, 2.0, 3.0, 4.0, 5.0]);
        assert_eq!(h.newest(0), 5.0);
        assert_eq!(h.newest(4), 1.0);
        assert_eq!(h.newest(5), 0.0, "past the end reads zero");
    }

    #[test]
    fn the_ring_keeps_the_newest_and_the_graph_the_newest_bars() {
        let mut h = History::default();
        for k in 0..(KEPT + 50) {
            h.push(1.0 + k as f32);
        }
        assert_eq!(h.len(), KEPT);
        let bars: Vec<f32> = h.bars().collect();
        assert_eq!(bars.len(), BARS);
        assert_eq!(*bars.last().unwrap(), (KEPT + 50) as f32);
        assert_eq!(bars[0], (KEPT + 50 - BARS + 1) as f32);
        // The oldest frame still held is KEPT frames back.
        assert_eq!(h.newest(KEPT - 1), 51.0);
    }

    #[test]
    fn the_scale_steps_up_to_hold_the_slowest_frame() {
        let mut h = History::default();
        h.push(7.0);
        assert_eq!(h.scale_index(), 0);
        h.push(40.0);
        assert_eq!(h.scale_index(), 1);
        h.push(200.0);
        assert_eq!(h.scale_index(), 3);
        h.push(5000.0);
        assert_eq!(
            h.scale_index(),
            SCALES.len() - 1,
            "the top scale is the cap"
        );
    }

    #[test]
    fn a_hitch_leaves_the_scale_until_it_scrolls_out_of_the_ring() {
        let mut h = History::default();
        h.push(90.0);
        assert_eq!(h.scale_index(), 2);
        for _ in 0..KEPT {
            h.push(7.0);
        }
        assert_eq!(h.scale_index(), 0);
    }

    #[test]
    fn one_percent_low_is_the_mean_of_the_slowest_frames() {
        let mut h = History::default();
        // 200 frames: 198 at 10 ms and two at 50 ms. 1% of 200 is two frames.
        for _ in 0..198 {
            h.push(10.0);
        }
        h.push(50.0);
        h.push(50.0);
        let s = h.stats();
        assert!((s.low_fps - 20.0).abs() < 1e-3, "low {}", s.low_fps);
        assert_eq!(s.worst_ms, 50.0);
    }

    #[test]
    fn a_short_ring_uses_its_one_slowest_frame() {
        let mut h = History::default();
        h.push(10.0);
        h.push(20.0);
        let s = h.stats();
        assert!((s.low_fps - 50.0).abs() < 1e-3);
    }

    #[test]
    fn frames_are_graded_against_sixty_and_thirty_fps() {
        assert_eq!(grade(8.0), 0);
        assert_eq!(grade(16.6), 0);
        assert_eq!(grade(17.0), 1);
        assert_eq!(grade(33.3), 1);
        assert_eq!(grade(34.0), 2);
    }
}
