//! The FPS counter: a small plate in the top left corner with the frame rate, and the frame time in milliseconds
//! beside it. The plate is the shared sharp plate style (`menu/plate.rs`, `plate::panel`), the same one the season
//! pill wears, so the two read as one set. `hud/readout.rs` stacks the player's coordinates above it and the F3 panel
//! below it; this file draws only the plate.
//!
//! The numbers are smoothed over about half a second, so they read steady instead of flickering every frame.
//! The caller passes the colours and type sizes in (`Look`), so this file names no game look.
//! Options > Interface turns the counter on and off (`show_fps`). The `fps_*` capture presets show it too.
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

/// The colours and type sizes the counter is drawn with. The caller fills them in from the game's look.
#[derive(Clone, Copy)]
pub struct Look {
    /// The frame rate's numerals.
    pub numeral: Rgb,
    /// The diamond between the numerals and the label.
    pub accent: Rgb,
    /// The label and the frame time.
    pub muted: Rgb,
    /// Size of the numerals, in points. The display face.
    pub numeral_size: f32,
    /// Size of the label, in points. The body face.
    pub label_size: f32,
}

/// The smoothed frame time, kept between frames.
pub struct FpsMeter {
    /// The smoothed frame time, in milliseconds.
    frame_ms: f32,
    /// False until the first frame is in. The reading is not shown before then.
    primed: bool,
    /// Set by the app in capture mode: true only for the `fps_*` presets, so every other shot stays as it was.
    pub capture_on: bool,
    /// The F3 panel is open. F3 toggles it; it starts closed.
    pub expanded: bool,
    /// How far the F3 panel has opened: a shared `motion::Tween`, 0 shut to 1 open. It plays toward `expanded` (`animate`).
    pub reveal: Tween,
    /// The app clock at the last `animate`, so the step is the time since then.
    last_animate: Option<f32>,
}

impl Default for FpsMeter {
    fn default() -> Self {
        FpsMeter {
            frame_ms: 0.0,
            primed: false,
            capture_on: false,
            expanded: false,
            // The panel opens slowly enough to read its rows come in, and shuts on the shared close time.
            reveal: Tween::new(motion::SLOW, motion::BASE),
            last_animate: None,
        }
    }
}

impl FpsMeter {
    /// F3: open or close the expanded debug panel.
    pub fn toggle_expanded(&mut self) {
        self.expanded = !self.expanded;
    }

    /// Move the panel's reveal toward `expanded` by the time since the last call, at `now` (seconds on the app clock).
    /// A long gap (a menu, a hitch) counts as a tenth of a second at most, so the panel never jumps. A capture
    /// settles at once, so its picture is the open or shut panel, not a frame of the motion.
    pub fn animate(&mut self, now: f32) {
        let dt = self.last_animate.map_or(0.0, |t| (now - t).clamp(0.0, 0.1));
        self.last_animate = Some(now);
        if self.capture_on {
            self.reveal.pose(if self.expanded { 1.0 } else { 0.0 });
            return;
        }
        self.reveal.go(self.expanded);
        self.reveal.step(dt);
    }

    /// Add one frame that took `dt` seconds. A zero, negative or non-finite step is skipped, so a bad clock
    /// reading never shows as a dead or infinite frame rate.
    pub fn tick(&mut self, dt: f32) {
        if !(dt.is_finite() && dt > 0.0) {
            return;
        }
        let ms = dt * 1000.0;
        if !self.primed {
            self.frame_ms = ms;
            self.primed = true;
            return;
        }
        // An exponential average in time: a frame that lasts `dt` seconds moves the reading by this share of the gap.
        let share = 1.0 - (-dt / SMOOTH_SECONDS).exp();
        self.frame_ms += (ms - self.frame_ms) * share;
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

/// Paint the plate into `r`. Nothing is drawn until a frame has been measured.
pub fn paint(painter: &Painter, r: Rect, meter: &FpsMeter, look: &Look) {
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
    plate::panel(painter, r, 1.0);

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
        m.expanded = true;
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
        m.expanded = false;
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
        m.expanded = true;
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
        m.expanded = true;
        m.animate(0.0);
        assert_eq!(m.reveal.linear(), 1.0);
        m.expanded = false;
        m.animate(0.01);
        assert_eq!(m.reveal.linear(), 0.0);
    }

    #[test]
    fn f3_toggles_the_expanded_panel_and_starts_closed() {
        let mut m = FpsMeter::default();
        assert!(!m.expanded);
        m.toggle_expanded();
        assert!(m.expanded);
        m.toggle_expanded();
        assert!(!m.expanded);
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
