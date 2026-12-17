//! The update countdown. Estimates the time left from the timings of past updates (kept in
//! `target/update_times.tsv`), corrected by how the current build is going, and smooths it so the shown
//! time counts down once a second and never jumps up.

use std::path::Path;

const FILE: &str = "update_times.tsv";
const KEEP: usize = 8;
/// Used before any update has been recorded.
const DEFAULT_DOWNLOAD: f32 = 6.0;
const DEFAULT_BUILD: f32 = 120.0;
const DEFAULT_CRATES: f32 = 60.0;

/// One finished update: seconds spent downloading, seconds building and how many crates cargo compiled.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Run {
    pub download: f32,
    pub build: f32,
    pub crates: u32,
}

/// The last few updates, oldest first.
#[derive(Clone, Debug, Default)]
pub struct History(pub Vec<Run>);

impl History {
    pub fn parse(text: &str) -> Self {
        let mut runs: Vec<Run> = text
            .lines()
            .filter_map(|l| {
                let mut f = l.split('\t');
                Some(Run {
                    download: f.next()?.trim().parse().ok()?,
                    build: f.next()?.trim().parse().ok()?,
                    crates: f.next()?.trim().parse().ok()?,
                })
            })
            .collect();
        let extra = runs.len().saturating_sub(KEEP);
        runs.drain(..extra);
        History(runs)
    }

    pub fn text(&self) -> String {
        self.0
            .iter()
            .map(|r| format!("{:.1}\t{:.1}\t{}\n", r.download, r.build, r.crates))
            .collect()
    }

    pub fn load(root: &Path) -> Self {
        std::fs::read_to_string(root.join("target").join(FILE))
            .map(|t| Self::parse(&t))
            .unwrap_or_default()
    }

    /// Append a finished update and save, keeping the last few.
    pub fn record(root: &Path, run: Run) {
        let mut h = Self::load(root);
        h.0.push(run);
        let extra = h.0.len().saturating_sub(KEEP);
        h.0.drain(..extra);
        let _ = std::fs::write(root.join("target").join(FILE), h.text());
    }

    fn median(mut v: Vec<f32>) -> Option<f32> {
        if v.is_empty() {
            return None;
        }
        v.sort_by(|a, b| a.total_cmp(b));
        Some(v[v.len() / 2])
    }

    /// Typical download seconds, build seconds and crates compiled. Builds that compiled nothing are left out.
    fn typical(&self) -> (f32, f32, f32) {
        let dl =
            Self::median(self.0.iter().map(|r| r.download).collect()).unwrap_or(DEFAULT_DOWNLOAD);
        let built: Vec<&Run> = self.0.iter().filter(|r| r.crates > 0).collect();
        let build = Self::median(built.iter().map(|r| r.build).collect()).unwrap_or(DEFAULT_BUILD);
        let crates =
            Self::median(built.iter().map(|r| r.crates as f32).collect()).unwrap_or(DEFAULT_CRATES);
        (dl, build, crates)
    }
}

/// Which part of the update is running.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    Download,
    Build,
}

/// Seconds left in the whole update (before smoothing). `phase_secs` is the time in the current phase and
/// `crates` the crates compiled so far (only used while building).
pub fn estimate(h: &History, phase: Phase, phase_secs: f32, crates: f32) -> f32 {
    let (dl, build, n) = h.typical();
    match phase {
        Phase::Download => (dl - phase_secs).max(1.0) + build,
        Phase::Build => {
            if crates >= n {
                // Past the usual size: assume a short tail that grows with the time already spent.
                return (phase_secs * 0.1).max(5.0);
            }
            let by_time = (build - phase_secs).max(0.0);
            if crates >= 3.0 && phase_secs > 2.0 {
                let by_rate = phase_secs * (n - crates) / crates;
                // Trust the recorded total early on and the live rate as the build goes on.
                let w = (crates / n).clamp(0.0, 1.0);
                (by_time * (1.0 - w) + by_rate * w).max(1.0)
            } else {
                by_time.max(1.0)
            }
        }
    }
}

/// Crates compiled so far, read back from the bar's progress (the inverse of `update::build_fraction`).
pub fn crates_from_progress(progress: f32) -> f32 {
    let f = ((progress - 0.1) / 0.8).clamp(0.0, 0.99);
    -80.0 * (1.0 - f).ln()
}

/// The shown countdown: falls one second per second, drops toward a lower estimate, and rises at most slowly.
#[derive(Clone, Copy, Debug, Default)]
pub struct Smoother {
    shown: Option<f32>,
}

impl Smoother {
    pub fn step(&mut self, dt: f32, est: f32) -> f32 {
        let dt = dt.clamp(0.0, 1.0);
        let Some(s) = self.shown else {
            self.shown = Some(est);
            return est;
        };
        let mut s = s - dt;
        if est < s {
            s -= (s - est) * (dt * 1.5).min(1.0);
        } else {
            // The estimate says more time: let the clock slow to half speed instead of jumping up.
            s += (est - s).min(dt * 0.5);
        }
        let s = s.max(1.0);
        self.shown = Some(s);
        s
    }
}

/// `m:ss`.
pub fn clock(secs: f32) -> String {
    let s = secs.max(0.0).round() as u32;
    format!("{}:{:02}", s / 60, s % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_format() {
        assert_eq!(clock(0.0), "0:00");
        assert_eq!(clock(65.4), "1:05");
        assert_eq!(clock(600.0), "10:00");
    }

    #[test]
    fn history_round_trips_and_keeps_last() {
        let mut h = History::default();
        for i in 0..12 {
            h.0.push(Run {
                download: 1.0,
                build: i as f32,
                crates: 5,
            });
        }
        let t = History::parse(&h.text());
        assert_eq!(t.0.len(), KEEP);
        assert_eq!(t.0.last().unwrap().build, 11.0);
    }

    #[test]
    fn counts_down_and_never_jumps_up() {
        let mut s = Smoother::default();
        let first = s.step(0.0, 60.0);
        let mut prev = first;
        for _ in 0..10 {
            let v = s.step(1.0, 200.0); // estimate suddenly much larger
            assert!(v <= prev + 0.01, "rose from {prev} to {v}");
            prev = v;
        }
        assert!(prev > 50.0);
    }

    #[test]
    fn estimate_shrinks_as_build_proceeds() {
        let h = History(vec![
            Run {
                download: 4.0,
                build: 100.0,
                crates: 50
            };
            3
        ]);
        let a = estimate(&h, Phase::Build, 10.0, 5.0);
        let b = estimate(&h, Phase::Build, 60.0, 30.0);
        assert!(b < a);
        assert!(estimate(&h, Phase::Build, 200.0, 60.0) >= 5.0);
    }
}
