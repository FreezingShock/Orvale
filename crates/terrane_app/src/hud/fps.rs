//! The FPS counter: a small plate in the top left corner with the frame rate in gold, and the frame time in
//! milliseconds beside it. It wears the plate look of the toasts (`toast.rs`): a dark plate with cut corners and a
//! shadow, a lined border with a gold inner line, numerals in Marcellus and a muted label in Spectral.
//!
//! The numbers are smoothed over about half a second, so they read steady instead of flickering every frame.
//! Options > Interface turns the counter on and off (`show_fps`). The `fps_counter` capture preset shows it too.
use crate::menu::look::{self, body_font, display_font};
use crate::menu::plate;
use egui::{Align2, Context, Id, LayerId, Order, Pos2, Rect, Shape, Stroke, Vec2};
use orvale::theme;

/// How long a frame takes to fade out of the reading, in seconds. Half a second reads steady and still follows a change.
const SMOOTH_SECONDS: f32 = 0.5;
/// Gap from the top-left corner of the screen to the plate, in points.
const INSET: f32 = 12.0;
/// Height of the plate, in points.
const H: f32 = 36.0;
/// Padding inside the plate, at the left and right, in points.
const PAD: f32 = 14.0;
/// Gap between the numerals, the diamond, the label and the frame time, in points.
const GAP: f32 = 6.0;
/// Size of the frame-time text, in points.
const DETAIL_SIZE: f32 = 13.0;

/// The smoothed frame time, kept between frames.
#[derive(Default)]
pub struct FpsMeter {
    /// The smoothed frame time, in milliseconds.
    frame_ms: f32,
    /// False until the first frame is in. The reading is not shown before then.
    primed: bool,
    /// Set by the app in capture mode: true only for the `fps_*` presets, so every other shot stays as it was.
    pub capture_on: bool,
}

impl FpsMeter {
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

/// Draw the counter for this frame in the top left corner. Nothing is drawn until a frame has been measured.
pub fn show(ctx: &Context, meter: &FpsMeter) {
    if !meter.ready() {
        return;
    }
    let painter = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("fps")));
    let num_font = display_font(theme::SIZE_HEADING);
    let label_font = body_font(theme::SIZE_LABEL);
    let detail_font = body_font(DETAIL_SIZE);

    // The plate is sized for the widest reading ("000" and "000.0 ms"), so it never changes width from frame to frame.
    // Inside it, the numerals, the diamond and the label sit tight together, and the frame time follows the label.
    let num = format!("{:.0}", meter.fps());
    let detail = format!("{:.1} ms", meter.frame_ms());
    let num_slot = plate::measure(&painter, "000", num_font.clone());
    let num_w = plate::measure(&painter, &num, num_font.clone());
    let label_w = plate::measure(&painter, "fps", label_font.clone());
    let detail_slot = plate::measure(&painter, "000.0 ms", detail_font.clone());
    let mark = GAP * 2.0 + 6.0;
    let width = PAD + num_slot + mark + label_w + GAP * 2.0 + detail_slot + PAD;

    let screen = ctx.screen_rect();
    let r = Rect::from_min_size(screen.left_top() + Vec2::splat(INSET), Vec2::new(width, H));
    let c = theme::PANEL_CHAMFER;

    // The toast's layers: a shadow, the plate, the outline, then the gold inner line.
    look::chamfer_fill(
        &painter,
        r.translate(Vec2::new(0.0, 3.0)),
        c,
        look::alpha(theme::SHADE, 0.5),
    );
    look::chamfer_fill(&painter, r, c, look::alpha(theme::NIGHT, 0.92));
    look::chamfer_line(
        &painter,
        r,
        c,
        Stroke::new(1.0_f32, look::alpha(theme::STROKE, 0.8)),
    );
    look::chamfer_line(
        &painter,
        r.shrink(theme::PANEL_FRAME_INSET),
        c * 0.6,
        Stroke::new(1.0_f32, look::alpha(theme::EMBER, 0.45)),
    );

    let cy = r.center().y;
    let x_num = r.left() + PAD;
    plate::text(
        &painter,
        Pos2::new(x_num, cy),
        Align2::LEFT_CENTER,
        &num,
        num_font,
        theme::GLOW,
        1.0,
    );

    // A small gold diamond between the numerals and the label, as the toast puts between its tag and text.
    let x_mark = x_num + num_w + GAP + 3.0;
    painter.add(Shape::convex_polygon(
        vec![
            Pos2::new(x_mark, cy - 3.0),
            Pos2::new(x_mark + 3.0, cy),
            Pos2::new(x_mark, cy + 3.0),
            Pos2::new(x_mark - 3.0, cy),
        ],
        look::alpha(theme::EMBER, 1.0),
        Stroke::NONE,
    ));
    let x_label = x_mark + 3.0 + GAP;
    plate::text(
        &painter,
        Pos2::new(x_label, cy),
        Align2::LEFT_CENTER,
        "fps",
        label_font,
        theme::MUTED,
        1.0,
    );

    let x_detail = x_label + label_w + GAP * 2.0;
    plate::text(
        &painter,
        Pos2::new(x_detail, cy),
        Align2::LEFT_CENTER,
        &detail,
        detail_font,
        theme::MUTED,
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
