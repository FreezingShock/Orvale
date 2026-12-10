//! The FPS counter and the state behind the debug plate: a small plate in the top left corner with the frame rate, and
//! the frame time in milliseconds beside it. The plate is the shared sharp plate style (`menu/plate.rs`,
//! `plate::panel`), the same one the season pill wears, so the two read as one set. `hud/readout.rs` stacks the
//! player's coordinates above it, and F3 grows the plate downward into a bigger one (`Preset`): this file keeps the
//! meter and draws the plate's header row (the numerals, the label and the frame time); `readout.rs` draws the rest.
//!
//! The numbers are smoothed over about half a second, so they read steady instead of flickering every frame.
//! The caller passes the colours and type sizes in (`Look`), so this file names no game look.
//! Options > Interface turns the counter on and off (`show_fps`). The `fps_*` capture presets show it too.
use super::frame_graph::{History, Stats};
use crate::menu::look::{body_font, display_font};
use crate::menu::plate;
use egui::{Align2, Painter, Pos2, Rect, Shape, Stroke};
use terrane_ui::motion::{self, Tween};

/// An RGB colour, as the game's palette gives them.
pub type Rgb = [u8; 3];

/// How long a frame takes to fade out of the reading, in seconds. Half a second reads steady and still follows a change.
const SMOOTH_SECONDS: f32 = 0.5;
/// Height of the plate, in points. The season pill's height, so the two match.
pub const H: f32 = 34.0;
/// Padding inside the plate, at the left and right, in points.
const PAD: f32 = 16.0;
/// Gap between the numerals, the diamond, the label and the frame time, in points.
const GAP: f32 = 6.0;
/// Size of the frame-time text, in points.
const DETAIL_SIZE: f32 = 13.0;
/// Half the width of the gold diamond, in points.
const DIAMOND: f32 = 3.0;
/// Size of the preset's name at the plate's right edge, in points.
const TAG_SIZE: f32 = 13.0;

/// The colours and type sizes the counter is drawn with. The caller fills them in from the game's look.
#[derive(Clone, Copy)]
pub struct Look {
    /// The frame rate's numerals.
    pub numeral: Rgb,
    /// The diamond between the numerals and the label.
    pub accent: Rgb,
    /// The label and the frame time.
    pub muted: Rgb,
    /// Small hints, such as the preset's name.
    pub faint: Rgb,
    /// The graph's bars for a clean frame (60 fps or better).
    pub good: Rgb,
    /// The graph's bars for a slow frame (30 to 60 fps).
    pub slow: Rgb,
    /// The graph's bars for a hitch (under 30 fps).
    pub hitch: Rgb,
    /// Size of the numerals, in points. The display face.
    pub numeral_size: f32,
    /// Size of the label, in points. The body face.
    pub label_size: f32,
}

/// How much the debug plate shows. F3 steps through them: the plate grows from one row into a card, then into the
/// full panel, and shuts again.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Preset {
    /// Only the plate: the frame rate and the frame time.
    #[default]
    Fps,
    /// The plate and a card under it: the frame-time graph, the lows, the biome and the chunks.
    Compact,
    /// Every group: performance, world, target, render and system, in two columns.
    Full,
}

impl Preset {
    /// The preset F3 moves to from this one. Full wraps back to the plate.
    pub fn next(self) -> Preset {
        match self {
            Preset::Fps => Preset::Compact,
            Preset::Compact => Preset::Full,
            Preset::Full => Preset::Fps,
        }
    }

    /// The name shown on the plate while it is open.
    pub fn name(self) -> &'static str {
        match self {
            Preset::Fps => "FPS",
            Preset::Compact => "COMPACT",
            Preset::Full => "FULL",
        }
    }

    /// The preset a capture preset's name asks for: `fps_compact` is Compact, `fps_debug`, `fps_aim`, `fps_ram`
    /// and `fps_full` are Full, and every other name is the plate alone.
    pub fn for_capture(name: &str) -> Preset {
        match name {
            "fps_compact" => Preset::Compact,
            "fps_debug" | "fps_aim" | "fps_ram" | "fps_full" => Preset::Full,
            _ => Preset::Fps,
        }
    }
}

/// The smoothed frame time, the frame-time history, and the debug plate's preset, kept between frames.
pub struct FpsMeter {
    /// The smoothed frame time, in milliseconds.
    frame_ms: f32,
    /// False until the first frame is in. The reading is not shown before then.
    primed: bool,
    /// Set by the app in capture mode: true only for the `fps_*` presets, so every other shot stays as it was.
    pub capture_on: bool,
    /// What the plate shows. F3 steps it (`cycle`).
    pub preset: Preset,
    /// How far the plate has opened under its header: a shared `motion::Tween`, 0 shut to 1 open. It plays toward
    /// "the preset is not Fps" (`animate`).
    pub reveal: Tween,
    /// The app clock at the last `animate`, so the step is the time since then.
    last_animate: Option<f32>,
    /// The last frames, for the graph and the lows.
    pub history: History,
    /// The worst frame and the 1% low, refreshed with the readout's sample (`refresh_stats`).
    pub stats: Stats,
    /// The smoothed milliseconds the CPU spent on a frame, and the smoothed milliseconds it waited on the display.
    cpu_ms: f32,
    wait_ms: f32,
}

impl Default for FpsMeter {
    fn default() -> Self {
        FpsMeter {
            frame_ms: 0.0,
            primed: false,
            capture_on: false,
            preset: Preset::Fps,
            // The panel opens slowly enough to read its rows come in, and shuts on the shared close time.
            reveal: Tween::new(motion::SLOW, motion::BASE),
            last_animate: None,
            history: History::default(),
            stats: Stats::default(),
            cpu_ms: 0.0,
            wait_ms: 0.0,
        }
    }
}

impl FpsMeter {
    /// F3: step to the next preset: the plate alone, the compact card, the full panel, and back.
    pub fn cycle(&mut self) {
        self.preset = self.preset.next();
    }

    /// True while the plate shows more than its header row.
    pub fn expanded(&self) -> bool {
        self.preset != Preset::Fps
    }

    /// Move the panel's reveal toward the preset by the time since the last call, at `now` (seconds on the app clock).
    /// A long gap (a menu, a hitch) counts as a tenth of a second at most, so the panel never jumps. A capture
    /// settles at once, so its picture is the open or shut panel, not a frame of the motion.
    pub fn animate(&mut self, now: f32) {
        let dt = self.last_animate.map_or(0.0, |t| (now - t).clamp(0.0, 0.1));
        self.last_animate = Some(now);
        if self.capture_on {
            self.reveal.pose(if self.expanded() { 1.0 } else { 0.0 });
            return;
        }
        self.reveal.go(self.expanded());
        self.reveal.step(dt);
    }

    /// Add one frame that took `dt` seconds. A zero, negative or non-finite step is skipped, so a bad clock
    /// reading never shows as a dead or infinite frame rate.
    pub fn tick(&mut self, dt: f32) {
        if !(dt.is_finite() && dt > 0.0) {
            return;
        }
        let ms = dt * 1000.0;
        self.history.push(ms);
        if !self.primed {
            self.frame_ms = ms;
            self.primed = true;
            return;
        }
        // An exponential average in time: a frame that lasts `dt` seconds moves the reading by this share of the gap.
        let share = 1.0 - (-dt / SMOOTH_SECONDS).exp();
        self.frame_ms += (ms - self.frame_ms) * share;
    }

    /// Add what one frame cost: `cpu_ms` of the frame's own work and `wait_ms` waiting on the display (the surface
    /// acquire and the present). Smoothed over the same half second as the frame time.
    pub fn record_work(&mut self, dt: f32, cpu_ms: f32, wait_ms: f32) {
        if !(dt.is_finite() && dt > 0.0 && cpu_ms.is_finite() && wait_ms.is_finite()) {
            return;
        }
        let share = 1.0 - (-dt / SMOOTH_SECONDS).exp();
        if self.cpu_ms == 0.0 {
            self.cpu_ms = cpu_ms;
            self.wait_ms = wait_ms;
        } else {
            self.cpu_ms += (cpu_ms - self.cpu_ms) * share;
            self.wait_ms += (wait_ms - self.wait_ms) * share;
        }
    }

    /// Recompute the worst frame and the 1% low from the history. This sorts the ring, so the app calls it with
    /// the readout's sample, a few times a second, and not every frame.
    pub fn refresh_stats(&mut self) {
        self.stats = self.history.stats();
    }

    /// The smoothed milliseconds of CPU work per frame. 0 before the first frame.
    pub fn cpu_ms(&self) -> f32 {
        self.cpu_ms
    }

    /// The smoothed milliseconds a frame waits on the display. 0 before the first frame.
    pub fn wait_ms(&self) -> f32 {
        self.wait_ms
    }

    /// True once a frame has been measured, so there is a reading to show.
    pub fn ready(&self) -> bool {
        self.primed && self.frame_ms > 0.0
    }

    /// The smoothed frame time, in milliseconds.
    pub fn frame_ms(&self) -> f32 {
        self.frame_ms
    }

    /// The smoothed frame rate, in frames per second.
    pub fn fps(&self) -> f32 {
        if self.ready() {
            1000.0 / self.frame_ms
        } else {
            0.0
        }
    }
}

/// Width of the plate, in points. It is sized for the widest reading ("000" and "000.0 ms"), so it never changes
/// width from frame to frame. The plate is right-aligned by its caller.
pub fn plate_width(painter: &Painter, look: &Look) -> f32 {
    let num_font = display_font(look.numeral_size);
    let label_font = body_font(look.label_size);
    let detail_font = body_font(DETAIL_SIZE);
    let num_slot = plate::measure(painter, "000", num_font);
    let label_w = plate::measure(painter, "fps", label_font);
    let detail_slot = plate::measure(painter, "000.0 ms", detail_font);
    let mark = GAP * 2.0 + DIAMOND * 2.0;
    PAD + num_slot + mark + label_w + GAP * 2.0 + detail_slot + PAD
}

/// Paint the plate's header row into `r`: the numerals, the diamond, the label and the frame time. The plate's
/// panel is drawn by the caller, so the row can sit at the top of a bigger plate. With `tag` above zero the
/// preset's name is drawn at the right edge at that fade. Nothing is drawn until a frame has been measured.
pub fn paint_header(painter: &Painter, r: Rect, meter: &FpsMeter, look: &Look, tag: f32) {
    if !meter.ready() {
        return;
    }
    let num_font = display_font(look.numeral_size);
    let label_font = body_font(look.label_size);
    let detail_font = body_font(DETAIL_SIZE);

    // Inside the plate, the numerals, the diamond and the label sit tight together, and the frame time follows the label.
    let num = format!("{:.0}", meter.fps());
    let detail = format!("{:.1} ms", meter.frame_ms());
    let num_w = plate::measure(painter, &num, num_font.clone());
    let label_w = plate::measure(painter, "fps", label_font.clone());

    let cy = r.center().y;
    let x_num = r.left() + PAD;
    plate::text(
        painter,
        Pos2::new(x_num, cy),
        Align2::LEFT_CENTER,
        &num,
        num_font,
        look.numeral,
        1.0,
    );

    // A small diamond between the numerals and the label, as the toast puts between its tag and text.
    let x_mark = x_num + num_w + GAP + DIAMOND;
    painter.add(Shape::convex_polygon(
        vec![
            Pos2::new(x_mark, cy - DIAMOND),
            Pos2::new(x_mark + DIAMOND, cy),
            Pos2::new(x_mark, cy + DIAMOND),
            Pos2::new(x_mark - DIAMOND, cy),
        ],
        plate::col(look.accent, 1.0),
        Stroke::NONE,
    ));
    let x_label = x_mark + DIAMOND + GAP;
    plate::text(
        painter,
        Pos2::new(x_label, cy),
        Align2::LEFT_CENTER,
        "fps",
        label_font,
        look.muted,
        1.0,
    );

    let x_detail = x_label + label_w + GAP * 2.0;
    plate::text(
        painter,
        Pos2::new(x_detail, cy),
        Align2::LEFT_CENTER,
        &detail,
        detail_font,
        look.muted,
        1.0,
    );

    if tag > 0.0 {
        plate::text(
            painter,
            Pos2::new(r.right() - PAD, cy),
            Align2::RIGHT_CENTER,
            meter.preset.name(),
            display_font(TAG_SIZE),
            look.faint,
            tag,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_read_before_a_frame() {
        let m = FpsMeter::default();
        assert!(!m.ready());
        assert_eq!(m.fps(), 0.0);
    }

    #[test]
    fn the_first_frame_sets_the_reading() {
        let mut m = FpsMeter::default();
        m.tick(1.0 / 60.0);
        assert!(m.ready());
        assert!((m.fps() - 60.0).abs() < 0.01, "fps was {}", m.fps());
    }

    #[test]
    fn a_steady_rate_holds_its_reading() {
        let mut m = FpsMeter::default();
        for _ in 0..600 {
            m.tick(1.0 / 144.0);
        }
        assert!((m.fps() - 144.0).abs() < 0.01, "fps was {}", m.fps());
    }

    #[test]
    fn a_change_of_rate_settles_within_a_few_seconds() {
        let mut m = FpsMeter::default();
        for _ in 0..120 {
            m.tick(1.0 / 60.0);
        }
        // Five seconds at 30 frames a second is far past the half-second smoothing.
        for _ in 0..150 {
            m.tick(1.0 / 30.0);
        }
        assert!((m.fps() - 30.0).abs() < 0.1, "fps was {}", m.fps());
    }

    #[test]
    fn one_hitch_moves_the_reading_but_not_all_the_way() {
        let mut m = FpsMeter::default();
        for _ in 0..120 {
            m.tick(1.0 / 60.0);
        }
        m.tick(0.1);
        assert!(m.fps() < 60.0 && m.fps() > 25.0, "fps was {}", m.fps());
    }

    #[test]
    fn the_panel_opens_over_half_a_second_and_shuts_faster() {
        // Frames of 0.05 s, the most a step may count for in one go is 0.1 s.
        let mut m = FpsMeter::default();
        m.preset = Preset::Compact;
        m.animate(0.0);
        assert_eq!(m.reveal.linear(), 0.0, "nothing has moved yet");
        for k in 1..=5 {
            m.animate(0.05 * k as f32);
        }
        assert!(
            (m.reveal.linear() - 0.5).abs() < 1e-3,
            "half way at 0.25 s: {}",
            m.reveal.linear()
        );
        for k in 6..=12 {
            m.animate(0.05 * k as f32);
        }
        assert_eq!(m.reveal.linear(), 1.0);
        m.preset = Preset::Fps;
        let t0 = 0.6;
        // Shutting takes motion::BASE (0.24 s), so five frames of 0.05 s close it; the opening took ten.
        for k in 1..=5 {
            m.animate(t0 + 0.05 * k as f32);
        }
        assert_eq!(m.reveal.linear(), 0.0, "shut after 0.24 s");
        m.animate(t0 + 2.0);
        assert_eq!(m.reveal.linear(), 0.0);
    }

    #[test]
    fn a_long_gap_moves_the_panel_no_more_than_a_tenth_of_a_second() {
        let mut m = FpsMeter::default();
        m.preset = Preset::Compact;
        m.animate(0.0);
        m.animate(30.0);
        assert!(
            (m.reveal.linear() - 0.2).abs() < 1e-3,
            "0.1 s of a 0.5 s opening: {}",
            m.reveal.linear()
        );
    }

    #[test]
    fn a_capture_settles_at_once() {
        let mut m = FpsMeter::default();
        m.capture_on = true;
        m.preset = Preset::Compact;
        m.animate(0.0);
        assert_eq!(m.reveal.linear(), 1.0);
        m.preset = Preset::Fps;
        m.animate(0.01);
        assert_eq!(m.reveal.linear(), 0.0);
    }

    #[test]
    fn f3_steps_the_presets_and_starts_on_the_plate() {
        let mut m = FpsMeter::default();
        assert_eq!(m.preset, Preset::Fps);
        assert!(!m.expanded());
        m.cycle();
        assert_eq!(m.preset, Preset::Compact);
        assert!(m.expanded());
        m.cycle();
        assert_eq!(m.preset, Preset::Full);
        m.cycle();
        assert_eq!(m.preset, Preset::Fps, "full wraps back to the plate");
        assert!(!m.expanded());
    }

    #[test]
    fn capture_presets_ask_for_their_preset() {
        assert_eq!(Preset::for_capture("fps_counter"), Preset::Fps);
        assert_eq!(Preset::for_capture("fps_compact"), Preset::Compact);
        for n in ["fps_debug", "fps_aim", "fps_ram", "fps_full"] {
            assert_eq!(Preset::for_capture(n), Preset::Full, "{n}");
        }
        assert_eq!(Preset::for_capture("plaza"), Preset::Fps);
    }

    #[test]
    fn each_frame_goes_into_the_history() {
        let mut m = FpsMeter::default();
        m.tick(1.0 / 60.0);
        m.tick(1.0 / 30.0);
        m.tick(0.0);
        assert_eq!(m.history.len(), 2, "a bad step is not kept");
        m.refresh_stats();
        assert!((m.stats.worst_ms - 33.333).abs() < 0.01);
    }

    #[test]
    fn cpu_and_wait_follow_the_frames_and_skip_bad_readings() {
        let mut m = FpsMeter::default();
        assert_eq!((m.cpu_ms(), m.wait_ms()), (0.0, 0.0));
        m.record_work(1.0 / 60.0, 4.0, 2.0);
        assert_eq!(
            (m.cpu_ms(), m.wait_ms()),
            (4.0, 2.0),
            "the first frame sets the reading"
        );
        for _ in 0..600 {
            m.record_work(1.0 / 60.0, 8.0, 1.0);
        }
        assert!((m.cpu_ms() - 8.0).abs() < 0.01 && (m.wait_ms() - 1.0).abs() < 0.01);
        m.record_work(1.0 / 60.0, f32::NAN, 1.0);
        m.record_work(0.0, 100.0, 100.0);
        assert!(
            (m.cpu_ms() - 8.0).abs() < 0.01,
            "bad readings change nothing"
        );
    }

    #[test]
    fn bad_steps_are_skipped() {
        let mut m = FpsMeter::default();
        m.tick(0.0);
        m.tick(-1.0);
        m.tick(f32::NAN);
        m.tick(f32::INFINITY);
        assert!(!m.ready());
        m.tick(1.0 / 60.0);
        assert!(m.ready());
    }
}
