//! The hotbar's motion and cell drawing, in terms that name no game.
//!
//! The look is code-drawn, with no textures. Each cell is a sharp beveled plate (the shared `menu::plate` style 2:
//! cut corners, a lined border, gold accents on the selected cell). The back panel is the glass style (style 1, the
//! same blurred sheet as the menus), with the sharp plate as the fallback when glass is off. The panel has the same
//! margin above and below the cells.
//!
//! The selection is logical and instant: the selected cell is lit and lifted the frame it is chosen, and no other cell
//! is. Only the gold frame moves. Its position is one critically damped spring (`terrane_ui::motion::spring`) on a
//! continuous "slide" value, so it glides to the new cell without overshooting and settles in about a fifth of a second.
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
/// A cell's side, the gap between cells, and how far the panel's foot sits above the screen's foot, in points.
pub const BAR_SLOT: f32 = 56.0;
pub const BAR_GAP: f32 = 10.0;
pub const BAR_LIFT: f32 = 12.0;
/// The margin the glass panel keeps above and below the cells, in points. The same on both sides.
pub const PANEL_PAD_Y: f32 = 10.0;
/// The margin on each side of the cells, sideways, in points.
const PANEL_PAD_X: f32 = 18.0;
/// How far the selected cell rises, in points. It stays inside the panel's top margin.
const LIFT: f32 = 8.0;
/// The frame's spring. Damping ratio 1 (c = 2 sqrt k): it glides to its cell and stops, with no overshoot.
const SLIDE_K: f32 = 420.0;
const SLIDE_C: f32 = 41.0;
/// Under a thousandth of a point, the spring has settled and stops asking for frames.
const SETTLED: f32 = 1e-3;
/// The cut of a cell's corners and of the back panel's corners, in points.
const CELL_CUT: f32 = 5.0;
const PANEL_CUT: f32 = 10.0;
/// Pitch between two cells' left edges.
const PITCH: f32 = BAR_SLOT + BAR_GAP;
/// The glass panel's full height, from the screen's foot: its margin, the cells and the lift room above them.
pub const PANEL_RISE: f32 = BAR_LIFT + BAR_SLOT + 2.0 * PANEL_PAD_Y;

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

/// One cell's state for a frame: whether it is selected and hovered, its key number, and the edge colour its item
/// asks for (a rarity, say), if any.
pub struct Cell<'a> {
    pub selected: bool,
    pub hovered: bool,
    pub key: Option<usize>,
    pub edge: Option<Rgb>,
    pub look: &'a Look,
}

/// The hotbar's motion, kept between frames. Fixed size, so it never allocates.
#[derive(Default)]
pub struct Motion {
    /// False until the first frame, which puts the frame on the selection without a move.
    primed: bool,
    /// Where the frame is now, as a continuous key position (0 to KEYS - 1).
    slide: f32,
    slide_v: f32,
    /// A capture holds the frame here. `None` in play.
    held: Option<f32>,
}

impl Motion {
    /// Holds the frame between two keys, for a capture that shows the move mid-way. It stays until it is set again.
    pub fn pose(&mut self, at: f32) {
        self.primed = true;
        self.held = Some(at);
        self.slide = at;
        self.slide_v = 0.0;
    }

    /// Where the frame is now, as a continuous key position.
    pub fn slide(&self) -> f32 {
        self.slide
    }

    /// Advances one frame toward the selected key. Returns true while the frame still moves, so the caller asks for a
    /// repaint only then.
    pub fn step(&mut self, dt: f32, selected: usize) -> bool {
        let target = selected as f32;
        if !self.primed {
            self.primed = true;
            self.slide = target;
        }
        if let Some(held) = self.held {
            self.slide = held;
            self.slide_v = 0.0;
            return false;
        }
        let (v, vel) = motion::spring(self.slide, self.slide_v, target, dt, SLIDE_K, SLIDE_C);
        self.slide = v;
        self.slide_v = vel;
        (self.slide - target).abs() > SETTLED || self.slide_v.abs() > SETTLED
    }
}

/// The cell's rectangle for key `k`: laid out along the bar, with the selected cell lifted.
pub fn cell_rect(bar: Rect, k: usize, selected: bool) -> Rect {
    let x = bar.left() + k as f32 * PITCH;
    let top = bar.top() - if selected { LIFT } else { 0.0 };
    Rect::from_min_size(pos2(x, top), vec2(BAR_SLOT, BAR_SLOT))
}

/// The bar's full width for `KEYS` cells.
pub fn bar_width() -> f32 {
    KEYS as f32 * BAR_SLOT + (KEYS as f32 - 1.0) * BAR_GAP
}

/// The bar's allocated height: the cells' resting row. The panel adds its margin around it.
pub fn bar_height() -> f32 {
    BAR_SLOT
}

/// The glass panel around the resting row: the same margin on the top and the bottom.
pub fn back_rect(bar: Rect) -> Rect {
    bar.expand2(vec2(PANEL_PAD_X, PANEL_PAD_Y))
}

/// Paints one cell: the beveled well, its lined border, the selection's gold, the item (through `item`, which gets the
/// cell's rectangle and its selection), and the key number.
pub fn paint_cell(p: &Painter, r: Rect, cell: &Cell, item: impl FnOnce(&Painter, Rect, bool)) {
    let l = cell.look;
    let lit = if cell.selected { 1.0 } else { 0.0 };
    // The bevel: a dark outer plate, a lighter inner well that brightens when hovered, and a lit top edge.
    plate::fill_bevel(p, r, CELL_CUT, c(l.shade, 1.0));
    let well = if cell.hovered { l.haze } else { l.panel };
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
    // The outline: stone grey at rest, gold on the selected cell only.
    let edge = if cell.selected { l.glow } else { l.stroke };
    plate::stroke_bevel(p, r, CELL_CUT, c(edge, 1.0));
    if lit > 0.0 {
        // Gold corner ticks, the sharp style's accent.
        let t = 7.0;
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
    item(p, r, cell.selected);
    if let Some(k) = cell.key {
        p.text(
            r.left_top() + vec2(5.0, 3.0),
            Align2::LEFT_TOP,
            k.to_string(),
            FontId::proportional(13.0),
            c(if cell.selected { l.glow } else { l.muted }, 1.0),
        );
    }
}

/// The sliding selection frame: a gold beveled outline at the slide's place. Between two keys it sits between the two
/// cells' rows, and it is the only highlight that moves.
pub fn paint_frame(p: &Painter, bar: Rect, slide: f32, look: &Look) {
    let x = bar.left() + slide.clamp(0.0, (KEYS - 1) as f32) * PITCH;
    // Halfway between two keys the frame is at the rest row, and on a key it is lifted like that cell.
    let lift = (1.0 - (slide - slide.round()).abs()).clamp(0.0, 1.0);
    let top = bar.top() - lift * LIFT;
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

#[cfg(test)]
mod tests {
    use super::*;

    fn run(m: &mut Motion, selected: usize, secs: f32) -> f32 {
        let mut peak: f32 = 0.0;
        let mut left = secs;
        while left > 0.0 {
            let h = left.min(1.0 / 60.0);
            m.step(h, selected);
            peak = peak.max(m.slide());
            left -= h;
        }
        peak
    }

    #[test]
    fn the_first_frame_puts_the_frame_on_the_selection_without_a_move() {
        let mut m = Motion::default();
        m.step(1.0 / 60.0, 4);
        assert!((m.slide() - 4.0).abs() < 1e-6);
        assert!(!m.step(1.0 / 60.0, 4), "nothing moves at rest");
    }

    #[test]
    fn a_frame_lands_on_its_key_and_then_stops_asking_for_frames() {
        let mut m = Motion::default();
        m.step(1.0 / 60.0, 0);
        run(&mut m, 7, 2.0);
        assert!((m.slide() - 7.0).abs() < SETTLED, "slide {}", m.slide());
        assert!(!m.step(1.0 / 60.0, 7));
    }

    #[test]
    fn a_frame_never_overshoots_its_key() {
        let mut m = Motion::default();
        m.step(1.0 / 60.0, 0);
        let peak = run(&mut m, 5, 2.0);
        assert!(peak <= 5.0 + 1e-3, "overshoot to {peak}");
    }

    #[test]
    fn only_the_selected_cell_is_lifted() {
        let bar = Rect::from_min_size(pos2(0.0, 100.0), vec2(bar_width(), bar_height()));
        assert!(cell_rect(bar, 3, true).top() < cell_rect(bar, 3, false).top());
        assert!((cell_rect(bar, 2, false).top() - bar.top()).abs() < 1e-6);
        assert!((cell_rect(bar, 4, false).top() - bar.top()).abs() < 1e-6);
    }

    #[test]
    fn the_panel_margin_is_the_same_above_and_below_the_cells() {
        let bar = Rect::from_min_size(pos2(0.0, 100.0), vec2(bar_width(), bar_height()));
        let glass = back_rect(bar);
        assert!((bar.top() - glass.top()) - (glass.bottom() - bar.bottom()) < 1e-6);
        assert!((bar.top() - glass.top() - PANEL_PAD_Y).abs() < 1e-6);
        // The lifted cell stays inside the panel's top margin.
        assert!(cell_rect(bar, 0, true).top() > glass.top());
    }

    #[test]
    fn a_held_pose_stays_still_for_a_capture() {
        let mut m = Motion::default();
        m.pose(2.4);
        assert!(!m.step(1.0 / 30.0, 7), "a held pose asks for no frames");
        assert!((m.slide() - 2.4).abs() < 1e-6);
    }

    #[test]
    fn a_bad_clock_reading_does_not_move_the_frame() {
        let mut m = Motion::default();
        m.step(1.0 / 60.0, 0);
        m.step(f32::NAN, 6);
        assert!(m.slide().is_finite() && m.slide().abs() < 1e-6);
    }
}
