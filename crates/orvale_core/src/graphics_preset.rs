//! Graphics presets and the logic behind the launcher's benchmark.
//!
//! A preset is a named bundle of the five settings that cost the most frame time: render distance, detail levels,
//! leaf quality, cloud quality and smooth lighting. Everything else (field of view, vsync, keys, sound) is the player's
//! own and a preset never touches it.
//!
//! The launcher's "Test this PC" runs the game hidden on a fixed set of camera poses (`BENCH_POSES`), once per preset
//! it needs, with the game's frame log on. `summarize` turns one frame log into a `Sample`, and `next_step` decides
//! from the samples so far which preset to try next or which one to recommend. Nothing here starts a process or
//! reads a file except `BenchReport::load` and `save`; the launcher owns the process.
//!
//! The numbers in `Preset::values` come from PC runs (RTX 3060 Ti, 1080p, 10 Dec; see
//! `memory/decisions/2026-12-10-graphics-preset-values.md`). On the benchmark's slowest view (the forest), clouds are the
//! biggest cost (High to Off about 18%, to Low about 8%), leaf quality is next (Fancy to Fast about 12%), and render
//! distance, detail levels and smooth lighting are within noise. So the presets differ mainly in clouds and leaves.

use crate::settings::{self, Settings};
use std::{fs, io, path::PathBuf};

/// The camera poses the benchmark runs, in the capture's own preset names (see `terrane_app::capture`): the village
/// at spawn (props, glass, many small meshes), the forest (leaves, the biggest triangle count) and the high view
/// (the farthest rings, so render distance and detail levels show). Seed 7, no save, no picture written.
pub const BENCH_POSES: &str = "preset:spawn,leaves,far_view";

/// Seconds the game holds each pose once its chunks have loaded. Frame-log windows are three seconds, so this gives
/// each pose at least one full quiet window.
pub const BENCH_HOLD_SECS: u32 = 6;

/// The picture size the benchmark draws at. A fixed size, so two PCs are measured on the same number of pixels.
pub const BENCH_SIZE: &str = "1920x1080";

/// The frame rate a player should get in play. A preset below this in its slowest view is not smooth.
pub const TARGET_FPS: f32 = 60.0;
/// The slowest ordinary frame (the 95th percentile) a smooth preset may have, in milliseconds. 25 ms is 40 fps.
pub const MAX_P95_MS: f32 = 25.0;
/// The rate the benchmark's slowest view must reach for Medium or High to be recommended. The benchmark holds still
/// poses with nothing loading, so play costs more (chunks streaming in, creatures, the HUD, edits). A quarter over the
/// target leaves room for that. A first PC run (RTX 3060 Ti, 1080p) read 85 to 106 fps at Medium and 74 to 98 at High,
/// which this bar splits: Medium comfortable, High just under it.
pub const COMFORT_FPS: f32 = 75.0;
/// Fewest quiet frame-log windows a run needs for its numbers to be trusted.
pub const MIN_WINDOWS: u32 = 2;

/// One of the three presets.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Preset {
    Low,
    Medium,
    High,
}

/// Every preset, lightest first.
pub const PRESETS: [Preset; 3] = [Preset::Low, Preset::Medium, Preset::High];

/// The five settings a preset sets.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Values {
    pub view_distance: i32,
    pub detail_levels: u8,
    pub leaf_quality: u8,
    pub cloud_quality: u8,
    pub smooth_lighting: bool,
}

/// One setting a preset would change: its label and the value now and after.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Change {
    pub label: &'static str,
    pub from: String,
    pub to: String,
}

const LEAVES: [&str; 4] = ["Solid", "Fast", "Balanced", "Fancy"];
const CLOUDS: [&str; 3] = ["Off", "Low", "High"];

impl Preset {
    pub fn name(self) -> &'static str {
        match self {
            Preset::Low => "Low",
            Preset::Medium => "Medium",
            Preset::High => "High",
        }
    }

    /// The word the benchmark report file uses.
    pub fn key(self) -> &'static str {
        match self {
            Preset::Low => "low",
            Preset::Medium => "medium",
            Preset::High => "high",
        }
    }

    pub fn from_key(key: &str) -> Option<Preset> {
        PRESETS.into_iter().find(|p| p.key() == key.trim())
    }

    /// One line on who the preset is for.
    pub fn blurb(self) -> &'static str {
        match self {
            Preset::Low => "For integrated graphics and older laptops. Shorter view, plainer leaves, no clouds.",
            Preset::Medium => "The balanced look the game starts with: full leaves, soft clouds.",
            Preset::High => "Longest view, fuller leaves and the best clouds. Wants a recent graphics card.",
        }
    }

    pub fn values(self) -> Values {
        match self {
            Preset::Low => Values {
                view_distance: 4,
                detail_levels: 4,
                leaf_quality: 1,
                cloud_quality: 0,
                smooth_lighting: false,
            },
            // The same as `Settings::default()` on every platform, so a fresh install reads as Medium.
            Preset::Medium => Values {
                view_distance: 6,
                detail_levels: 5,
                leaf_quality: 2,
                cloud_quality: 1,
                smooth_lighting: true,
            },
            Preset::High => Values {
                view_distance: 10,
                detail_levels: 6,
                leaf_quality: 3,
                cloud_quality: 2,
                smooth_lighting: true,
            },
        }
    }

    /// Set the five settings. Nothing else in `s` changes.
    pub fn apply(self, s: &mut Settings) {
        let v = self.values();
        s.view_distance = v.view_distance;
        s.detail_levels = v.detail_levels;
        s.leaf_quality = v.leaf_quality;
        s.cloud_quality = v.cloud_quality;
        s.smooth_lighting = v.smooth_lighting;
    }

    /// Whether `s` already holds this preset's five values.
    pub fn matches(self, s: &Settings) -> bool {
        Values::of(s) == self.values()
    }

    /// The settings this preset would change in `s`, in the order the game's Options page lists them. Empty when
    /// `matches` is true. The launcher shows this before it writes anything.
    pub fn changes(self, s: &Settings) -> Vec<Change> {
        let now = Values::of(s);
        let to = self.values();
        let mut out = Vec::new();
        let mut add = |label: &'static str, from: String, new: String| {
            if from != new {
                out.push(Change {
                    label,
                    from,
                    to: new,
                });
            }
        };
        add(
            "Render distance",
            format!("{} chunks", now.view_distance),
            format!("{} chunks", to.view_distance),
        );
        add(
            "Detail levels",
            now.detail_levels.to_string(),
            to.detail_levels.to_string(),
        );
        add(
            "Leaf quality",
            list_name(&LEAVES, now.leaf_quality),
            list_name(&LEAVES, to.leaf_quality),
        );
        add(
            "Cloud quality",
            list_name(&CLOUDS, now.cloud_quality),
            list_name(&CLOUDS, to.cloud_quality),
        );
        add(
            "Smooth lighting",
            on_off(now.smooth_lighting),
            on_off(to.smooth_lighting),
        );
        out
    }
}

impl Values {
    /// The five values as `s` holds them now.
    pub fn of(s: &Settings) -> Values {
        Values {
            view_distance: s.view_distance,
            detail_levels: s.detail_levels,
            leaf_quality: s.leaf_quality,
            cloud_quality: s.cloud_quality,
            smooth_lighting: s.smooth_lighting,
        }
    }

    /// The five lines a card shows for these values.
    pub fn lines(&self) -> [String; 5] {
        [
            format!("Render distance {} chunks", self.view_distance),
            format!("Detail levels {}", self.detail_levels),
            format!("Leaves {}", list_name(&LEAVES, self.leaf_quality)),
            format!("Clouds {}", list_name(&CLOUDS, self.cloud_quality)),
            format!("Smooth lighting {}", on_off(self.smooth_lighting)),
        ]
    }
}

/// The preset whose five values `s` holds, or None when the player has set them by hand ("Custom").
pub fn detect(s: &Settings) -> Option<Preset> {
    PRESETS.into_iter().find(|p| p.matches(s))
}

fn list_name(names: &[&str], i: u8) -> String {
    names.get(i as usize).copied().unwrap_or("?").to_owned()
}

fn on_off(v: bool) -> String {
    if v { "On" } else { "Off" }.to_owned()
}

/// The settings a benchmark run starts the game with: the player's own settings with the preset's five values, and
/// the things that would skew a timing turned off (the battery saver's frame cap, vsync, the frame cap). The game reads
/// them from `ORVALE_CONFIG_DIR`, so the player's real settings file is never written.
pub fn bench_settings(base: &Settings, preset: Preset) -> Settings {
    let mut s = base.clone();
    preset.apply(&mut s);
    s.vsync = false;
    s.frame_cap = 0;
    s.battery_saver = false;
    s.auto_battery_saver = false;
    s.fullscreen = false;
    s
}

/// What one benchmark run measured.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Sample {
    /// Mean frames a second over the quiet windows.
    pub fps: f32,
    /// Frames a second in the slowest quiet window. Each window is three seconds, so this is the heaviest view.
    pub fps_min: f32,
    /// Mean of the windows' 95th-percentile frame times, in milliseconds.
    pub p95_ms: f32,
    /// The worst 99th-percentile frame time of any window, in milliseconds.
    pub p99_ms: f32,
    /// How many quiet windows the numbers come from.
    pub windows: u32,
}

impl Sample {
    /// Holds the target frame rate in its slowest view, with no long slow frames.
    pub fn smooth(&self) -> bool {
        self.fps_min >= TARGET_FPS && self.p95_ms <= MAX_P95_MS
    }

    /// Holds `COMFORT_FPS` in its slowest view, so play (which costs more than the still poses) should stay smooth.
    pub fn comfortable(&self) -> bool {
        self.fps_min >= COMFORT_FPS && self.p95_ms <= MAX_P95_MS
    }
}

/// Reads one benchmark run's frame log (`TERRANE_FRAME_LOG`). Only windows marked `quiet=1` count: the game logs
/// nothing before its first quiet window, and a window where chunks were still arriving would measure the loading,
/// not the drawing. None when fewer than `MIN_WINDOWS` quiet windows were logged.
pub fn summarize(log: &str) -> Option<Sample> {
    let (mut fps, mut fps_min, mut p95, mut p99, mut n) =
        (0.0_f32, f32::MAX, 0.0_f32, 0.0_f32, 0_u32);
    for line in log.lines() {
        if !line.starts_with("t=") {
            continue;
        }
        let field = |name: &str| -> Option<f32> {
            line.split_whitespace()
                .find_map(|t| t.strip_prefix(name)?.strip_prefix('='))
                .map(|v| v.trim_end_matches("ms"))
                .and_then(|v| v.parse().ok())
        };
        if field("quiet") != Some(1.0) {
            continue;
        }
        let (Some(f), Some(a), Some(b)) = (field("fps"), field("p95"), field("p99")) else {
            continue;
        };
        if !(f.is_finite() && a.is_finite() && b.is_finite()) {
            continue;
        }
        fps += f;
        fps_min = fps_min.min(f);
        p95 += a;
        p99 = p99.max(b);
        n += 1;
    }
    (n >= MIN_WINDOWS).then(|| Sample {
        fps: fps / n as f32,
        fps_min,
        p95_ms: p95 / n as f32,
        p99_ms: p99,
        windows: n,
    })
}

/// What the benchmark does after a run.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Step {
    /// Run the game again at this preset.
    Test(Preset),
    /// Stop and recommend this preset.
    Done(Preset),
}

/// The next step, given the runs so far in the order they ran. It starts at Medium, so a PC that suits the middle
/// takes two runs and never three:
///
/// - Medium comfortable: try High. High comfortable: High. Otherwise Medium.
/// - Medium smooth but not comfortable: Medium.
/// - Medium not smooth: try Low, and recommend Low whatever it measures (it is the lightest there is).
pub fn next_step(runs: &[(Preset, Sample)]) -> Step {
    let Some(&(last, sample)) = runs.last() else {
        return Step::Test(Preset::Medium);
    };
    match last {
        Preset::Medium if sample.comfortable() => Step::Test(Preset::High),
        Preset::Medium if sample.smooth() => Step::Done(Preset::Medium),
        Preset::Medium => Step::Test(Preset::Low),
        Preset::High if sample.comfortable() => Step::Done(Preset::High),
        Preset::High => Step::Done(Preset::Medium),
        Preset::Low => Step::Done(Preset::Low),
    }
}

/// A finished benchmark: when it ran, what each tested preset measured, and the preset it recommends. Saved as
/// `graphics_bench.txt` in the config folder, so the picker can show the last result.
#[derive(Clone, PartialEq, Debug)]
pub struct BenchReport {
    /// Seconds since the Unix epoch.
    pub when: u64,
    pub recommended: Preset,
    pub runs: Vec<(Preset, Sample)>,
}

impl BenchReport {
    /// Builds the report from the finished runs, taking the recommendation from `next_step`.
    pub fn from_runs(when: u64, runs: Vec<(Preset, Sample)>) -> Option<BenchReport> {
        match next_step(&runs) {
            Step::Done(recommended) => Some(BenchReport {
                when,
                recommended,
                runs,
            }),
            Step::Test(_) => None,
        }
    }

    pub fn sample(&self, preset: Preset) -> Option<&Sample> {
        self.runs.iter().find(|(p, _)| *p == preset).map(|(_, s)| s)
    }

    /// One sentence on why this preset is recommended, from its own numbers.
    pub fn reason(&self) -> String {
        let Some(s) = self.sample(self.recommended) else {
            return format!(
                "{} is the lightest preset, and the next one up did not hold {TARGET_FPS:.0} fps.",
                self.recommended.name()
            );
        };
        let held = format!(
            "{} averaged {:.0} fps and held {:.0} fps in its slowest view",
            self.recommended.name(),
            s.fps,
            s.fps_min
        );
        match self.recommended {
            Preset::Low if !s.smooth() => {
                format!("{held}. That is below the {TARGET_FPS:.0} fps target; Low is the lightest preset there is.")
            }
            Preset::High => format!("{held}. High is the most the game offers."),
            _ => {
                let up = match self.recommended {
                    Preset::Low => Preset::Medium,
                    _ => Preset::High,
                };
                match self.sample(up) {
                    Some(u) => format!(
                        "{held}. {} averaged {:.0} fps but fell to {:.0} fps in its slowest view, under the {COMFORT_FPS:.0} fps bar.",
                        up.name(),
                        u.fps,
                        u.fps_min
                    ),
                    None => format!("{held}, enough to stay above {TARGET_FPS:.0} fps in play."),
                }
            }
        }
    }

    pub fn to_text(&self) -> String {
        let mut t = format!(
            "when = {}\nrecommended = {}\n",
            self.when,
            self.recommended.key()
        );
        for (p, s) in &self.runs {
            t.push_str(&format!(
                "run = {} {:.2} {:.2} {:.2} {} {:.2}\n",
                p.key(),
                s.fps,
                s.p95_ms,
                s.p99_ms,
                s.windows,
                s.fps_min
            ));
        }
        t
    }

    /// None for a file that does not name a recommendation. Unknown lines are ignored.
    pub fn from_text(text: &str) -> Option<BenchReport> {
        let (mut when, mut recommended, mut runs) = (0_u64, None, Vec::new());
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let value = value.trim();
            match key.trim() {
                "when" => when = value.parse().unwrap_or(0),
                "recommended" => recommended = Preset::from_key(value),
                "run" => {
                    let p: Vec<&str> = value.split_whitespace().collect();
                    // The slowest-window rate was added later; an older report counts its average as the slowest.
                    if let [name, fps, p95, p99, windows, rest @ ..] = &p[..] {
                        if let (Some(preset), Ok(fps), Ok(p95_ms), Ok(p99_ms), Ok(windows)) = (
                            Preset::from_key(name),
                            fps.parse::<f32>(),
                            p95.parse(),
                            p99.parse(),
                            windows.parse(),
                        ) {
                            let fps_min = rest.first().and_then(|v| v.parse().ok()).unwrap_or(fps);
                            runs.push((
                                preset,
                                Sample {
                                    fps,
                                    fps_min,
                                    p95_ms,
                                    p99_ms,
                                    windows,
                                },
                            ));
                        }
                    }
                }
                _ => {}
            }
        }
        Some(BenchReport {
            when,
            recommended: recommended?,
            runs,
        })
    }

    /// Where the last report lives: `graphics_bench.txt` in the config folder.
    pub fn path() -> Option<PathBuf> {
        settings::config_dir().map(|d| d.join("graphics_bench.txt"))
    }

    /// The last saved report, if there is a readable one.
    pub fn load() -> Option<BenchReport> {
        BenchReport::from_text(&fs::read_to_string(BenchReport::path()?).ok()?)
    }

    pub fn save(&self) -> io::Result<()> {
        let path =
            BenchReport::path().ok_or_else(|| io::Error::other("no user config folder found"))?;
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::write(path, self.to_text())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(fps: f32, p95_ms: f32) -> Sample {
        sample_min(fps, fps, p95_ms)
    }

    fn sample_min(fps: f32, fps_min: f32, p95_ms: f32) -> Sample {
        Sample {
            fps,
            fps_min,
            p95_ms,
            p99_ms: p95_ms * 1.5,
            windows: 4,
        }
    }

    fn line(fps: f32, p95: f32, p99: f32, quiet: u8) -> String {
        format!(
            "t=9.0s frames=300 fps={fps:.1} p50=8.00ms p95={p95:.2}ms p99={p99:.2}ms max=30.00ms chunks=900 tris=1.20M cpu_p99=6.00ms cpu_max=9.00ms recv_max=0.10ms pump_max=0.00ms submit_max=0.50ms acquire_max=0.10ms present_max=2.00ms msgs=0 props_pending=0 quiet={quiet}\n"
        )
    }

    #[test]
    fn medium_is_the_default_and_presets_do_not_overlap() {
        let mut s = Settings::default();
        assert_eq!(
            detect(&s),
            Some(Preset::Medium),
            "a fresh install reads as Medium"
        );
        for p in PRESETS {
            let mut t = Settings::default();
            p.apply(&mut t);
            assert_eq!(detect(&t), Some(p));
            assert!(p.changes(&t).is_empty());
            // The values survive the clamp the game applies on load.
            assert_eq!(Values::of(&t.clone().clamped()), p.values());
        }
        s.view_distance = 10;
        assert_eq!(detect(&s), None);
    }

    #[test]
    fn a_preset_changes_only_its_five_settings() {
        let mut s = Settings::default();
        s.fov_deg = 75.0;
        s.master_volume = 33;
        s.vsync = false;
        let before = s.clone();
        Preset::High.apply(&mut s);
        assert_eq!(s.fov_deg, 75.0);
        assert_eq!(s.master_volume, 33);
        assert!(!s.vsync);
        assert_eq!(s.keys, before.keys);
        assert_eq!(s.view_distance, 10);
        assert_eq!(s.leaf_quality, 3);
    }

    #[test]
    fn changes_list_only_what_differs_and_name_both_values() {
        let mut s = Settings::default();
        Preset::Medium.apply(&mut s);
        let c = Preset::Low.changes(&s);
        let labels: Vec<_> = c.iter().map(|c| c.label).collect();
        assert_eq!(
            labels,
            [
                "Render distance",
                "Detail levels",
                "Leaf quality",
                "Cloud quality",
                "Smooth lighting"
            ]
        );
        assert_eq!(c[0].from, "6 chunks");
        assert_eq!(c[0].to, "4 chunks");
        assert_eq!(c[2].from, "Balanced");
        assert_eq!(c[2].to, "Fast");
        // High over Medium leaves smooth lighting alone.
        let c = Preset::High.changes(&s);
        assert_eq!(c.len(), 4);
        assert!(c.iter().all(|c| c.label != "Smooth lighting"));
    }

    #[test]
    fn a_benchmark_never_inherits_a_cap_or_the_saver() {
        let mut s = Settings::default();
        s.vsync = true;
        s.frame_cap = 1;
        s.battery_saver = true;
        s.auto_battery_saver = true;
        s.fov_deg = 80.0;
        let b = bench_settings(&s, Preset::Low);
        assert!(!b.vsync && b.frame_cap == 0 && !b.battery_saver && !b.auto_battery_saver);
        assert_eq!(b.fov_deg, 80.0);
        assert_eq!(b.view_distance, 4);
        // The real settings are untouched.
        assert!(s.vsync && s.battery_saver);
    }

    #[test]
    fn the_summary_counts_only_quiet_windows() {
        let mut log = String::from("waiting t=3.0s pose= msgs=40 chunks=100 pending=0\n");
        log.push_str(&line(20.0, 90.0, 120.0, 0));
        log.push_str(&line(100.0, 10.0, 14.0, 1));
        log.push_str(&line(120.0, 12.0, 20.0, 1));
        log.push_str(&line(40.0, 40.0, 80.0, 0));
        let s = summarize(&log).expect("two quiet windows");
        assert_eq!(s.windows, 2);
        assert!((s.fps - 110.0).abs() < 0.01);
        assert_eq!(s.fps_min, 100.0);
        assert!((s.p95_ms - 11.0).abs() < 0.01);
        assert_eq!(s.p99_ms, 20.0);
    }

    #[test]
    fn too_few_quiet_windows_is_no_result() {
        assert_eq!(summarize(""), None);
        assert_eq!(summarize(&line(100.0, 10.0, 12.0, 1)), None);
        assert_eq!(
            summarize("garbage\nt=1 quiet=1 fps=abc p95=1ms p99=1ms\n"),
            None
        );
    }

    #[test]
    fn smooth_needs_both_the_rate_and_no_long_frames() {
        assert!(sample(75.0, 20.0).smooth());
        assert!(!sample(59.0, 10.0).smooth());
        assert!(
            !sample(120.0, 30.0).smooth(),
            "stutter fails a high average"
        );
        assert!(
            sample(75.0, 20.0).comfortable(),
            "exactly the comfort bar counts"
        );
        assert!(!sample(70.0, 12.0).comfortable());
        // The slowest view decides, not the average.
        assert!(!sample_min(95.0, 55.0, 12.0).smooth());
        assert!(sample_min(95.0, 80.0, 12.0).comfortable());
        assert!(!sample_min(95.0, 74.0, 12.0).comfortable());
    }

    /// PC numbers (RTX 3060 Ti, 1080p, 10 Dec), the forest view being the slowest: Medium with Low clouds 93 to 95 fps,
    /// High (view 10, Fancy leaves, High clouds) 73. Medium clears the comfort bar and High falls two frames under it,
    /// so the recommendation is Medium, with High a clear step (about 20%) above.
    #[test]
    fn the_3060_ti_numbers_recommend_medium() {
        use Preset::*;
        let medium = sample_min(103.0, 93.0, 9.0);
        let high = sample_min(88.0, 73.0, 12.0);
        assert_eq!(next_step(&[(Medium, medium)]), Step::Test(High));
        assert_eq!(
            next_step(&[(Medium, medium), (High, high)]),
            Step::Done(Medium)
        );
        let r = BenchReport::from_runs(1, vec![(Medium, medium), (High, high)]).unwrap();
        let why = r.reason();
        assert!(why.contains("held 93 fps in its slowest view"), "{why}");
        assert!(why.contains("fell to 73 fps"), "{why}");
    }

    #[test]
    fn an_old_report_without_the_slowest_rate_still_loads() {
        let r = BenchReport::from_text(
            "when = 5\nrecommended = high\nrun = high 96.40 13.80 19.00 5\n",
        )
        .expect("parses");
        let s = r.sample(Preset::High).unwrap();
        assert_eq!(s.fps_min, 96.4);
    }

    #[test]
    fn the_ladder_runs_at_most_twice() {
        use Preset::*;
        assert_eq!(next_step(&[]), Step::Test(Medium));
        // Strong PC: Medium has headroom, High holds.
        let strong = sample(140.0, 9.0);
        assert_eq!(next_step(&[(Medium, strong)]), Step::Test(High));
        assert_eq!(
            next_step(&[(Medium, strong), (High, sample(90.0, 14.0))]),
            Step::Done(High)
        );
        // High misses: stay on Medium.
        assert_eq!(
            next_step(&[(Medium, strong), (High, sample(45.0, 30.0))]),
            Step::Done(Medium)
        );
        // Medium is fine but without room: do not even try High.
        assert_eq!(
            next_step(&[(Medium, sample(65.0, 18.0))]),
            Step::Done(Medium)
        );
        // Weak PC: Medium misses, Low is the answer whatever it measures.
        let weak = sample(30.0, 40.0);
        assert_eq!(next_step(&[(Medium, weak)]), Step::Test(Low));
        assert_eq!(
            next_step(&[(Medium, weak), (Low, sample(25.0, 50.0))]),
            Step::Done(Low)
        );
    }

    #[test]
    fn the_report_round_trips_and_explains_itself() {
        let runs = vec![
            (Preset::Medium, sample(140.0, 9.0)),
            (Preset::High, sample(45.0, 30.0)),
        ];
        let r = BenchReport::from_runs(1_700_000_000, runs).expect("finished");
        assert_eq!(r.recommended, Preset::Medium);
        let back = BenchReport::from_text(&r.to_text()).expect("parses");
        assert_eq!(back.recommended, Preset::Medium);
        assert_eq!(back.when, 1_700_000_000);
        assert_eq!(back.runs.len(), 2);
        assert!((back.runs[1].1.fps - 45.0).abs() < 0.01);
        let why = r.reason();
        assert!(why.contains("Medium averaged 140 fps"), "{why}");
        assert!(why.contains("High averaged 45 fps"), "{why}");
        // A report with no run list yet is still not finished.
        assert!(BenchReport::from_runs(0, vec![]).is_none());
        assert!(BenchReport::from_text("nothing useful").is_none());
    }

    #[test]
    fn a_weak_pc_is_told_plainly() {
        let r = BenchReport::from_runs(
            1,
            vec![
                (Preset::Medium, sample(30.0, 40.0)),
                (Preset::Low, sample(25.0, 50.0)),
            ],
        )
        .unwrap();
        assert_eq!(r.recommended, Preset::Low);
        assert!(
            r.reason().contains("below the 60 fps target"),
            "{}",
            r.reason()
        );
    }
}
