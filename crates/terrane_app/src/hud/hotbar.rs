//! The hotbar's motion and cell drawing, in terms that name no game.
//!
//! The look is code-drawn, with no textures. Each cell is a sharp beveled plate (the shared `menu::plate` style 2:
//! cut corners, a lined border, gold accents on the selected cell). The back panel is the glass style (style 1, the
//! same blurred sheet as the menus), with the sharp plate as the fallback when glass is off. The panel keeps the same
//! margin above and below the cells.
//!
//! One spring drives the bar. `slide` is the continuous position of the selection, and it eases to the selected key
//! on a critically damped spring (no overshoot). Every lift comes from it:
//! - each cell rises by `LIFT` times how close the slide is to it, so the cell under the slide is fully up and the
//!   cells on either side are partly up while it passes;
//! - the gold outline sits at the height of those lifts, interpolated between the two cells it spans, so it rides up
//!   and down with the lifted slot and never sits at panel level under a raised one.
//! Gold colour (the ticks, the glow, the key number) is only on the selected cell, at once. Hover is a second spring
//! per cell, a small lift that brightens the cell.

use crate::menu::{liquid, plate};
use egui::{pos2, vec2, Align2, Color32, Context, FontId, Painter, Rect, Stroke, StrokeKind};
use std::sync::atomic::{AtomicU8, Ordering};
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
/// How far the selected cell rises, in points. It clears the glass's top margin by 4 points, so the lifted slot
/// breaks the panel's top edge while the margin stays equal on both sides.
pub const LIFT: f32 = PANEL_PAD_Y + 4.0;
const HOVER_RISE: f32 = 2.5;
/// The slide spring. Damping ratio 1 (c = 2 sqrt k): it glides to its key and stops, with no overshoot.
const SLIDE_K: f32 = 420.0;
const SLIDE_C: f32 = 41.0;
/// The hover spring: quick and settled, so the lift does not bounce.
const HOVER_K: f32 = 300.0;
const HOVER_C: f32 = 26.0;
/// Under a thousandth of a unit, a spring has settled and stops asking for frames.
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

/// How a rarity shows on a slot. Every treatment draws outside the slot's own frame or on its well, so the bevel and
/// lined border stay as they are. `RARITY_LOOK` is the pick; `set_preview` lets the mockup captures draw each one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RarityLook {
    /// A sharp two-point ring in the gap just outside the cell's bevel. The cleanest read, with no fill.
    Halo,
    /// A soft glow: a full ring just outside the bevel and a dimmer one beyond it, like an icon's light spill.
    Glow,
    /// A rarity wash inside the well that fades out toward the bottom, under the item.
    Tint,
    /// Rarity corner brackets on the lined border, one at each corner.
    Corners,
    /// A solid rarity bar along the bottom of the well.
    Strip,
    /// The old inner ring, drawn over the bevel. Kept as the baseline to compare against.
    InnerRing,
}

/// The treatment the game draws. Change this constant to switch the look.
pub const RARITY_LOOK: RarityLook = RarityLook::Halo;

/// Every treatment, in the order the mockups list them.
pub const RARITY_LOOKS: [RarityLook; 6] = [
    RarityLook::Halo,
    RarityLook::Glow,
    RarityLook::Tint,
    RarityLook::Corners,
    RarityLook::Strip,
    RarityLook::InnerRing,
];

impl RarityLook {
    /// The name a `hud_rarity_<surface>_<name>` capture uses.
    pub const fn capture_name(self) -> &'static str {
        match self {
            RarityLook::Halo => "halo",
            RarityLook::Glow => "glow",
            RarityLook::Tint => "tint",
            RarityLook::Corners => "corners",
            RarityLook::Strip => "strip",
            RarityLook::InnerRing => "inner_ring",
        }
    }
}

/// The treatment a capture forces, as an index into `RARITY_LOOKS`. `u8::MAX` means none: the game's constant.
static PREVIEW: AtomicU8 = AtomicU8::new(u8::MAX);

/// Forces every slot to draw `look` (None goes back to `RARITY_LOOK`). Only the `hud_rarity_*` captures set it.
pub fn set_preview(look: Option<RarityLook>) {
    let index = look
        .and_then(|l| RARITY_LOOKS.iter().position(|x| *x == l))
        .map_or(u8::MAX, |i| i as u8);
    PREVIEW.store(index, Ordering::Relaxed);
}

/// The treatment in use this frame.
fn active_look() -> RarityLook {
    RARITY_LOOKS
        .get(PREVIEW.load(Ordering::Relaxed) as usize)
        .copied()
        .unwrap_or(RARITY_LOOK)
}

/// One cell's state for a frame: whether it is selected and hovered, its key number, and the edge colour its item
/// asks for (a rarity, say), if any.
pub struct Cell<'a> {
    pub selected: bool,
    pub hovered: bool,
    pub key: Option<usize>,
    pub edge: Option<Rgb>,
    /// How strongly the rarity edge shows, 0 to 1. The slide hides it while the outline passes over the cell.
    pub edge_alpha: f32,
    pub look: &'a Look,
}

/// The bar's motion, kept between frames. Fixed size, so it never allocates.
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
    /// Holds the slide between two keys, for a capture that shows the move mid-way. It stays until it is set again.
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

    /// How far cell `k` is lifted by the slide, in points: full under the slide, none a key away.
    pub fn lift(&self, k: usize) -> f32 {
        LIFT * (1.0 - (self.slide - k as f32).abs()).clamp(0.0, 1.0)
    }

    /// How far cell `k` is hovered, 0 to 1.
    pub fn hover(&self, k: usize) -> f32 {
        self.hover.get(k).copied().unwrap_or(0.0)
    }

    /// Advances one frame toward the selected key and the hovered cell. Returns true while anything still moves, so
    /// the caller asks for a repaint only then.
    pub fn step(&mut self, dt: f32, selected: usize, hovered: Option<usize>) -> bool {
        let target = selected as f32;
        if !self.primed {
            self.primed = true;
            self.slide = target;
        }
        let mut moving = false;
        if let Some(held) = self.held {
            self.slide = held;
            self.slide_v = 0.0;
        } else {
            let (v, vel) = motion::spring(self.slide, self.slide_v, target, dt, SLIDE_K, SLIDE_C);
            self.slide = v;
            self.slide_v = vel;
            moving = (self.slide - target).abs() > SETTLED || self.slide_v.abs() > SETTLED;
        }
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
}

/// How much cell `k`'s rarity edge shows while the slide is at `slide`: full when the outline has arrived on it,
/// gone once the slide is a fifth of a key away, so the edges do not fight the outline as it passes.
pub fn edge_alpha(slide: f32, k: usize) -> f32 {
    // A rarity capture shows every cell's rarity at once, so the mockups compare all the treatments on the bar.
    if PREVIEW.load(Ordering::Relaxed) != u8::MAX {
        return 1.0;
    }
    let d = (slide - k as f32).abs();
    1.0 - ((d - 0.05) / 0.15).clamp(0.0, 1.0)
}

/// The cell's rectangle for key `k`: laid out along the bar, lifted by `lift` and by its hover.
pub fn cell_rect(bar: Rect, k: usize, lift: f32, hover: f32) -> Rect {
    let x = bar.left() + k as f32 * PITCH;
    let top = bar.top() - lift - hover * HOVER_RISE;
    Rect::from_min_size(pos2(x, top), vec2(BAR_SLOT, BAR_SLOT))
}

/// The top of key `k` at the slide: the lift of its cell, with no hover. The outline reads these.
fn top_at(bar: Rect, k: usize, slide: f32) -> f32 {
    let lift = LIFT * (1.0 - (slide - k as f32).abs()).clamp(0.0, 1.0);
    bar.top() - lift
}

/// The bar's full width for `KEYS` cells.
pub fn bar_width() -> f32 {
    KEYS as f32 * BAR_SLOT + (KEYS as f32 - 1.0) * BAR_GAP
}

/// The bar's allocated height: the cells' resting row. The panel adds its margin around it.
pub fn bar_height() -> f32 {
    BAR_SLOT
}

/// The glass panel around the resting row: the same margin above and below.
pub fn back_rect(bar: Rect) -> Rect {
    bar.expand2(vec2(PANEL_PAD_X, PANEL_PAD_Y))
}

/// Draws one slot's rarity in `look`, at `alpha`. The outside treatments sit in the gap between cells (BAR_GAP is 10),
/// so neighbours never touch.
fn paint_rarity(p: &Painter, r: Rect, rgb: Rgb, alpha: f32, look: RarityLook) {
    let full = c(rgb, alpha);
    match look {
        RarityLook::Halo => {
            // Two one-point rings, 3 and 4 points out, cut to the same corner as the bevel.
            for grow in [3.0, 4.0] {
                plate::stroke_bevel(p, r.expand(grow), CELL_CUT + grow, full);
            }
        }
        RarityLook::Glow => {
            plate::stroke_bevel(p, r.expand(3.0), CELL_CUT + 3.0, full);
            plate::stroke_bevel(p, r.expand(5.0), CELL_CUT + 5.0, c(rgb, alpha * 0.35));
        }
        RarityLook::Tint => {
            // Six bands from the top of the well, each fainter than the last, so the wash steps down like pixel art.
            let well = r.shrink(6.0);
            const BANDS: usize = 6;
            for i in 0..BANDS {
                let top = i as f32 / BANDS as f32;
                let bottom = (i + 1) as f32 / BANDS as f32;
                let band = Rect::from_min_max(
                    pos2(well.left(), well.top() + well.height() * top),
                    pos2(well.right(), well.top() + well.height() * bottom),
                );
                p.rect_filled(band, 0.0, c(rgb, alpha * 0.30 * (1.0 - top)));
            }
        }
        RarityLook::Corners => {
            // An L of two points at each corner of the lined border.
            let q = r.shrink(4.0);
            const ARM: f32 = 6.0;
            let stroke = Stroke::new(2.0, full);
            for (x, y, dx, dy) in [
                (q.left(), q.top(), 1.0, 1.0),
                (q.right(), q.top(), -1.0, 1.0),
                (q.left(), q.bottom(), 1.0, -1.0),
                (q.right(), q.bottom(), -1.0, -1.0),
            ] {
                p.line_segment([pos2(x, y), pos2(x + dx * ARM, y)], stroke);
                p.line_segment([pos2(x, y), pos2(x, y + dy * ARM)], stroke);
            }
        }
        RarityLook::Strip => {
            // Three points tall, along the bottom of the well and clear of the bevel corners.
            let bar = Rect::from_min_max(
                pos2(r.left() + CELL_CUT + 2.0, r.bottom() - 9.0),
                pos2(r.right() - CELL_CUT - 2.0, r.bottom() - 6.0),
            );
            p.rect_filled(bar, 0.0, full);
        }
        RarityLook::InnerRing => {
            plate::stroke_bevel(p, r.shrink(6.0), (CELL_CUT - 3.0).max(1.0), full);
        }
    }
}

/// Paints one cell: the beveled well, its lined border, the selection's gold, the item (through `item`, which gets the
/// cell's rectangle and whether it is selected), and the key number.
pub fn paint_cell(p: &Painter, r: Rect, cell: &Cell, item: impl FnOnce(&Painter, Rect, bool)) {
    let l = cell.look;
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
    // The rarity layer. It never touches the bevel above, except for the old inner ring baseline.
    if let Some(rgb) = cell.edge.filter(|_| cell.edge_alpha > 0.0) {
        paint_rarity(p, r, rgb, cell.edge_alpha, active_look());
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

/// The gold outline that marks the selection. It slides between keys on the slide, and its top is the cells' tops
/// interpolated between the two keys it spans, so it rides with the lifted slot.
pub fn paint_frame(p: &Painter, bar: Rect, slide: f32, look: &Look) {
    let s = slide.clamp(0.0, (KEYS - 1) as f32);
    let i = (s.floor() as usize).min(KEYS - 1);
    let j = (i + 1).min(KEYS - 1);
    let f = s - i as f32;
    let top = top_at(bar, i, s) * (1.0 - f) + top_at(bar, j, s) * f;
    let x = bar.left() + s * PITCH;
    // Sits inside the cell's outer bevel and above its lined border, so it reads as part of the slot's styling.
    let r = Rect::from_min_size(pos2(x, top), vec2(BAR_SLOT, BAR_SLOT));
    paint_outline(p, r, look);
}

/// The selection's gold outline on a cell at `r`: inside the cell's outer bevel and above its lined border. Other
/// grids (the Pack's) draw it on their selected slot the same way.
pub fn paint_outline(p: &Painter, r: Rect, look: &Look) {
    plate::stroke_bevel(p, r.shrink(3.0), CELL_CUT - 2.0, c(look.glow, 1.0));
}

/// The bevelled frame for a clear window (the player preview): the cell's lined border, lit top and dark bottom
/// edges and stone outline, with no fill so the glass shows through.
pub fn paint_window_frame(p: &Painter, r: Rect, look: &Look) {
    let cut = CELL_CUT + 2.0;
    plate::stroke_bevel(p, r, cut, c(look.stroke, 1.0));
    plate::stroke_bevel(p, r.shrink(2.0), cut - 1.0, c(look.shade, 1.0));
    p.line_segment(
        [
            pos2(r.left() + cut, r.top() + 3.5),
            pos2(r.right() - cut, r.top() + 3.5),
        ],
        Stroke::new(1.0_f32, c(look.panel_hi, 1.0)),
    );
    p.line_segment(
        [
            pos2(r.left() + cut, r.bottom() - 3.5),
            pos2(r.right() - cut, r.bottom() - 3.5),
        ],
        Stroke::new(1.0_f32, c(look.night, 1.0)),
    );
    p.rect_stroke(
        r.shrink(5.0),
        0.0,
        Stroke::new(1.0_f32, c(look.rule, 1.0)),
        StrokeKind::Inside,
    );
}

/// A cell lifted off the table and held in the hand: the slot's own bevelled plate and gold outline, a slab edge
/// under it for thickness, and a hard shadow that grows with `lift` (0 flat to 1 fully up) and slides away from the
/// lean (`lean`, radians), so a tilt reads as the plate turning in the light. `item` draws what it carries.
pub fn paint_held(
    p: &Painter,
    r: Rect,
    lift: f32,
    lean: f32,
    edge: Option<Rgb>,
    look: &Look,
    item: impl FnOnce(&Painter, Rect, bool),
) {
    plate::fill_bevel(
        p,
        r.translate(vec2(-lean * 36.0, 4.0 + 8.0 * lift)),
        CELL_CUT,
        c(look.night, 0.6),
    );
    plate::fill_bevel(
        p,
        r.translate(vec2(-lean * 12.0, 3.0)),
        CELL_CUT,
        c(look.shade, 1.0),
    );
    let cell = Cell {
        selected: true,
        hovered: true,
        key: None,
        edge,
        edge_alpha: 1.0,
        look,
    };
    paint_cell(p, r, &cell, item);
    paint_outline(p, r, look);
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
            m.step(h, selected, None);
            peak = peak.max(m.slide());
            left -= h;
        }
        peak
    }

    fn bar() -> Rect {
        Rect::from_min_size(pos2(0.0, 100.0), vec2(bar_width(), bar_height()))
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
    fn a_slide_never_overshoots_its_key() {
        let mut m = Motion::default();
        m.step(1.0 / 60.0, 0, None);
        let peak = run(&mut m, 5, 2.0);
        assert!(peak <= 5.0 + 1e-3, "overshoot to {peak}");
    }

    #[test]
    fn the_lift_follows_the_slide_and_is_full_only_on_its_key() {
        let mut m = Motion::default();
        m.pose(2.5);
        assert!((m.lift(2) - LIFT * 0.5).abs() < 1e-6);
        assert!((m.lift(3) - LIFT * 0.5).abs() < 1e-6);
        assert!(m.lift(5).abs() < 1e-6);
        m.pose(4.0);
        assert!((m.lift(4) - LIFT).abs() < 1e-6);
    }

    #[test]
    fn the_frame_sits_between_the_lifts_of_the_cells_it_spans() {
        // Halfway between keys 2 and 3, the frame is at the mean of the two cells' tops.
        let b = bar();
        let mid = (top_at(b, 2, 2.5) + top_at(b, 3, 2.5)) / 2.0;
        assert!((mid - (b.top() - LIFT * 0.5)).abs() < 1e-6);
        // On a key, the frame's top is that cell's top.
        assert!((top_at(b, 4, 4.0) - (b.top() - LIFT)).abs() < 1e-6);
    }

    #[test]
    fn the_panel_margin_is_the_same_above_and_below_the_cells() {
        let b = bar();
        let glass = back_rect(b);
        assert!(((b.top() - glass.top()) - (glass.bottom() - b.bottom())).abs() < 1e-6);
        assert!((b.top() - glass.top() - PANEL_PAD_Y).abs() < 1e-6);
    }

    #[test]
    fn the_lifted_slot_breaks_the_glass_top_edge() {
        let b = bar();
        let glass = back_rect(b);
        let lifted = cell_rect(b, 4, LIFT, 0.0);
        assert!(lifted.top() < glass.top());
    }

    #[test]
    fn the_rarity_edge_shows_on_arrival_and_fades_out_mid_slide() {
        assert!((edge_alpha(4.0, 4) - 1.0).abs() < 1e-6);
        assert!(edge_alpha(4.5, 4) < 1e-6);
        assert!(edge_alpha(4.1, 4) > 0.0 && edge_alpha(4.1, 4) < 1.0);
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
    fn a_bad_clock_reading_does_not_move_the_slide() {
        let mut m = Motion::default();
        m.step(1.0 / 60.0, 0, None);
        m.step(f32::NAN, 6, None);
        assert!(m.slide().is_finite() && m.slide().abs() < 1e-6);
    }
}
