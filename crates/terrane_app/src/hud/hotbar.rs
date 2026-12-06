//! The hotbar's motion and cell drawing, in terms that name no game.
//!
//! The look is code-drawn, with no textures. Each cell is a sharp beveled plate (the shared `menu::plate` style 2:
//! cut corners, a lined border, gold accents on the selected cell). The back panel is the glass style (style 1, the
//! same blurred sheet as the menus), with the sharp plate as the fallback when glass is off.
//!
//! The motion is the shared system in `terrane_ui::motion`. The selection is one spring (`motion::spring`) on a
//! continuous "slide" value, so a key press, a scroll step or a jump two keys away all glide to the new cell with a
//! hair of overshoot. Each cell lifts by how close the slide is to it, so the cell under the frame rises and the cells
//! it leaves settle back. Hover is a second spring per cell. The motion state is a fixed array of floats.
//!
//! This file takes colours from a `Look` the caller fills in, and draws an item through a closure, so it names no
//! game. The bag, the profile and the choice of which stack sits in which key live in `hud/mod.rs`.

use crate::menu::{liquid, plate};
use egui::{pos2, vec2, Align2, Color32, Context, FontId, Painter, Rect, Stroke, StrokeKind};
use terrane_ui::motion;

/// An RGB colour, as the caller's palette gives them.
pub type Rgb = [u8; 3];

/// Cells on the bar. `hud/mod.rs` checks this against the bag's hotbar size at compile time.
pub const KEYS: usize = 9;
/// A cell's side, the gap between cells, and how far the bar's foot sits above the screen's foot, in points.
pub const BAR_SLOT: f32 = 56.0;
pub const BAR_GAP: f32 = 10.0;
pub const BAR_LIFT: f32 = 12.0;
/// The lift a selected cell gets over the others, in points: the others sit this far down the bar.
const LIFT: f32 = 8.0;
/// The selection spring. Damping ratio about 0.74 (c / (2 sqrt k)): it lands with a hair of overshoot, no wobble.
const SLIDE_K: f32 = 260.0;
const SLIDE_C: f32 = 24.0;
/// The hover spring: a touch stiffer and more damped, so the cell settles without bounce.
const HOVER_K: f32 = 300.0;
const HOVER_C: f32 = 26.0;
/// How far a hovered cell rises, in points, at full hover. Zero: hover brightens the cell in place and does not lift it.
const HOVER_RISE: f32 = 0.0;
/// Under a thousandth of a point, a spring has settled and stops asking for frames.
const SETTLED: f32 = 1e-3;
/// The cut of a cell's corners and of the back panel's corners, in points.
const CELL_CUT: f32 = 5.0;
const PANEL_CUT: f32 = 10.0;
/// The back panel's padding around the cells, in points: sideways and up or down.
const PANEL_PAD_X: f32 = 18.0;
const PANEL_PAD_Y: f32 = 10.0;
/// Pitch between two cells' left edges.
const PITCH: f32 = BAR_SLOT + BAR_GAP;

/// The colours the bar is drawn with. The caller fills them in from its palette.
#[derive(Clone, Copy)]
pub struct Look {
    pub shade: Rgb,
    pub panel: Rgb,
    pub panel_hi: Rgb,
    pub haze: Rgb,
    pub night: Rgb,
    pub rule: Rgb,
    pub stroke: Rgb,
    pub glow: Rgb,
    pub ember: Rgb,
    pub muted: Rgb,
}

/// One cell's state for a frame: how far it is selected and hovered, its key number, and the edge colour its item
/// asks for (a rarity, say), if any.
pub struct Cell<'a> {
    pub lit: f32,
    pub hover: f32,
    pub key: Option<usize>,
    pub edge: Option<Rgb>,
    pub look: &'a Look,
}

/// The hotbar's motion, kept between frames. Fixed size, so it never allocates.
#[derive(Default)]
pub struct Motion {
    /// False until the first frame, which puts the slide on the selection without a move.
    primed: bool,
    /// Where the selection is now, as a continuous key position (0 to KEYS - 1).
    slide: f32,
    slide_v: f32,
    /// How far each cell is hovered, 0 to 1.
    hover: [f32; KEYS],
    hover_v: [f32; KEYS],
    /// A capture holds the slide here. `None` in play.
    held: Option<f32>,
}

impl Motion {
    /// Holds the selection between two keys, for a capture that shows the move mid-way. It stays until it is set again.
    pub fn pose(&mut self, at: f32) {
        self.primed = true;
        self.held = Some(at);
        self.slide = at;
        self.slide_v = 0.0;
    }

    /// Where the selection is now, as a continuous key position.
    pub fn slide(&self) -> f32 {
        self.slide
    }

    /// How far cell `k` is hovered, 0 to 1.
    pub fn hover(&self, k: usize) -> f32 {
        self.hover.get(k).copied().unwrap_or(0.0)
    }

    /// Advances one frame toward the selected key and the hovered cell. Returns true while anything still moves,
    /// so the caller asks for a repaint only then.
    pub fn step(&mut self, dt: f32, selected: usize, hovered: Option<usize>) -> bool {
        let target = selected as f32;
        if !self.primed {
            self.primed = true;
            self.slide = target;
        }
        if let Some(held) = self.held {
            self.slide = held;
            self.slide_v = 0.0;
        } else {
            let (v, vel) = motion::spring(self.slide, self.slide_v, target, dt, SLIDE_K, SLIDE_C);
            self.slide = v;
            self.slide_v = vel;
        }
        let mut moving = self.held.is_none()
            && ((self.slide - target).abs() > SETTLED || self.slide_v.abs() > SETTLED);
        for k in 0..KEYS {
            let goal = if hovered == Some(k) { 1.0 } else { 0.0 };
            let (v, vel) =
                motion::spring(self.hover[k], self.hover_v[k], goal, dt, HOVER_K, HOVER_C);
            self.hover[k] = v;
            self.hover_v[k] = vel;
            moving |= (v - goal).abs() > SETTLED || vel.abs() > SETTLED;
        }
        moving
    }

    /// How far cell `k` is selected, 0 to 1: full on its own key, nothing a key away. It is what lifts the cell.
    pub fn lit(&self, k: usize) -> f32 {
        (1.0 - (self.slide - k as f32).abs()).clamp(0.0, 1.0)
    }
}

/// The cell's rectangle for key `k`: laid out along the bar, rising with its selection and its hover.
pub fn cell_rect(bar: Rect, k: usize, lit: f32, hover: f32) -> Rect {
    let x = bar.left() + k as f32 * PITCH;
    let top = bar.top() + (1.0 - lit) * LIFT - hover * HOVER_RISE;
    Rect::from_min_size(pos2(x, top), vec2(BAR_SLOT, BAR_SLOT))
}

/// The bar's full width for `KEYS` cells.
pub fn bar_width() -> f32 {
    KEYS as f32 * BAR_SLOT + (KEYS as f32 - 1.0) * BAR_GAP
}

/// The bar's allocated height: a cell and the drop of the unselected ones.
pub fn bar_height() -> f32 {
    BAR_SLOT + 8.0
}

/// The hotbar's glass plate: the bar with room around it, the same for the glass and the fallback. The padding is
/// wider at the sides than above and below, so the cells sit in a frame with even margins.
fn back_rect(bar: Rect) -> Rect {
    bar.expand2(vec2(PANEL_PAD_X, PANEL_PAD_Y))
}

/// Paints one cell: the beveled well, its lined border, the selection's gold, the item (through `item`, which gets the
/// cell's rectangle and its selection), and the key number.
pub fn paint_cell(p: &Painter, r: Rect, cell: &Cell, item: impl FnOnce(&Painter, Rect, f32)) {
    let l = cell.look;
    // The bevel: a dark outer plate, a lighter inner well that brightens on hover, and a lit top edge.
    plate::fill_bevel(p, r, CELL_CUT, c(l.shade, 1.0));
    let well = lerp_rgb(l.panel, l.haze, cell.hover);
    plate::fill_bevel(p, r.shrink(2.0), CELL_CUT - 1.0, c(well, 1.0));
    p.line_segment(
        [
            pos2(r.left() + CELL_CUT, r.top() + 2.5),
            pos2(r.right() - CELL_CUT, r.top() + 2.5),
        ],
        Stroke::new(1.0_f32, c(l.panel_hi, 1.0)),
    );
    p.line_segment(
        [
            pos2(r.left() + CELL_CUT, r.bottom() - 2.5),
            pos2(r.right() - CELL_CUT, r.bottom() - 2.5),
        ],
        Stroke::new(1.0_f32, c(l.night, 1.0)),
    );
    // The lined border inside the outline, as the sharp style draws its panels.
    p.rect_stroke(
        r.shrink(4.0),
        0.0,
        Stroke::new(1.0_f32, c(l.rule, 1.0)),
        StrokeKind::Inside,
    );
    // The outline: stone grey at rest, gold as the cell is selected.
    let edge = lerp_rgb(l.stroke, l.glow, cell.lit);
    plate::stroke_bevel(p, r, CELL_CUT, c(edge, 1.0));
    if cell.lit > 0.0 {
        // Gold corner ticks, the sharp style's accent. They grow with the selection.
        let t = 4.0 + 3.0 * cell.lit;
        let gold = c(l.ember, 1.0);
        for (corner, dx, dy) in [
            (r.left_top(), 1.0_f32, 1.0_f32),
            (r.right_top(), -1.0, 1.0),
            (r.left_bottom(), 1.0, -1.0),
            (r.right_bottom(), -1.0, -1.0),
        ] {
            let stroke = Stroke::new(1.5_f32, gold);
            p.line_segment(
                [
                    corner + vec2(dx * 2.0, dy * 2.0),
                    corner + vec2(dx * (2.0 + t), dy * 2.0),
                ],
                stroke,
            );
            p.line_segment(
                [
                    corner + vec2(dx * 2.0, dy * 2.0),
                    corner + vec2(dx * 2.0, dy * (2.0 + t)),
                ],
                stroke,
            );
        }
    }
    if let Some(rgb) = cell.edge {
        p.rect_stroke(
            r.shrink(1.0),
            0.0,
            Stroke::new(2.0_f32, c(rgb, 1.0)),
            StrokeKind::Inside,
        );
    }
    item(p, r, cell.lit);
    if let Some(k) = cell.key {
        p.text(
            r.left_top() + vec2(5.0, 3.0),
            Align2::LEFT_TOP,
            k.to_string(),
            FontId::proportional(13.0),
            c(lerp_rgb(l.muted, l.glow, cell.lit), 1.0),
        );
    }
}

/// The sliding selection frame: a gold beveled outline at the slide's place, between two cells as it moves.
pub fn paint_frame(p: &Painter, bar: Rect, slide: f32, look: &Look) {
    let x = bar.left() + slide.clamp(0.0, (KEYS - 1) as f32) * PITCH;
    let lift = (1.0 - (slide - slide.round()).abs()).clamp(0.0, 1.0);
    let top = bar.top() + (1.0 - lift) * LIFT;
    let r = Rect::from_min_size(pos2(x, top), vec2(BAR_SLOT, BAR_SLOT)).expand(2.0);
    plate::stroke_bevel(p, r, CELL_CUT + 1.0, c(look.glow, 1.0));
    p.rect_stroke(
        r.shrink(1.0),
        0.0,
        Stroke::new(1.0_f32, c(look.ember, 1.0)),
        StrokeKind::Inside,
    );
}

/// The back panel for the bar. Glass when the glass pass is on, the sharp plate otherwise.
pub fn back_panel(ctx: &Context, p: &Painter, bar: Rect, look: &Look) {
    let r = back_rect(bar);
    if liquid::on(ctx) {
        let index = liquid::reserve(ctx);
        liquid::sheet_at(ctx, index, r);
    } else {
        plate::fill_bevel(p, r, PANEL_CUT, c(look.shade, 1.0));
        plate::stroke_bevel(p, r, PANEL_CUT, c(look.stroke, 1.0));
    }
}

/// A palette colour at an alpha, as egui wants it.
fn c(rgb: Rgb, alpha: f32) -> Color32 {
    let a = (alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
    Color32::from_rgba_unmultiplied(rgb[0], rgb[1], rgb[2], a)
}

/// Linear blend of two colours, `t` from 0 (`a`) to 1 (`b`).
fn lerp_rgb(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    [mix(a[0], b[0]), mix(a[1], b[1]), mix(a[2], b[2])]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(m: &mut Motion, selected: usize, secs: f32) {
        let mut left = secs;
        while left > 0.0 {
            let h = left.min(1.0 / 60.0);
            m.step(h, selected, None);
            left -= h;
        }
    }

    #[test]
    fn the_first_frame_puts_the_slide_on_the_selection_without_a_move() {
        let mut m = Motion::default();
        m.step(1.0 / 60.0, 4, None);
        assert!((m.slide() - 4.0).abs() < 1e-6);
        assert!(!m.step(1.0 / 60.0, 4, None), "nothing moves at rest");
    }

    #[test]
    fn a_slide_lands_on_its_key_and_then_stops_asking_for_frames() {
        let mut m = Motion::default();
        m.step(1.0 / 60.0, 0, None);
        run(&mut m, 7, 2.0);
        assert!((m.slide() - 7.0).abs() < SETTLED, "slide {}", m.slide());
        assert!(!m.step(1.0 / 60.0, 7, None));
    }

    #[test]
    fn a_slide_overshoots_a_little_but_never_runs_away() {
        let mut m = Motion::default();
        m.step(1.0 / 60.0, 0, None);
        let mut peak: f32 = 0.0;
        let mut left = 2.0_f32;
        while left > 0.0 {
            m.step(1.0 / 60.0, 5, None);
            peak = peak.max(m.slide());
            left -= 1.0 / 60.0;
        }
        assert!(peak > 5.0 && peak < 5.5, "peak {peak}");
    }

    #[test]
    fn a_selected_cell_is_lit_and_its_neighbours_are_not() {
        let mut m = Motion::default();
        m.step(1.0 / 60.0, 3, None);
        assert!((m.lit(3) - 1.0).abs() < 1e-6);
        assert!(m.lit(2).abs() < 1e-6 && m.lit(4).abs() < 1e-6);
        m.pose(2.5);
        assert!((m.lit(2) - 0.5).abs() < 1e-6 && (m.lit(3) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn a_held_pose_stays_still_for_a_capture() {
        let mut m = Motion::default();
        m.pose(2.4);
        assert!(
            !m.step(1.0 / 30.0, 7, None),
            "a held pose asks for no frames"
        );
        assert!((m.slide() - 2.4).abs() < 1e-6);
    }

    #[test]
    fn a_hover_settles_and_then_stops() {
        let mut m = Motion::default();
        m.step(1.0 / 60.0, 0, None);
        for _ in 0..60 {
            m.step(1.0 / 60.0, 0, Some(2));
        }
        assert!((m.hover(2) - 1.0).abs() < SETTLED);
        for _ in 0..120 {
            m.step(1.0 / 60.0, 0, None);
        }
        assert!(m.hover(2).abs() < SETTLED);
    }

    #[test]
    fn a_bad_clock_reading_does_not_move_the_slide() {
        let mut m = Motion::default();
        m.step(1.0 / 60.0, 0, None);
        m.step(f32::NAN, 6, None);
        assert!(m.slide().is_finite() && m.slide().abs() < 1e-6);
    }
}
