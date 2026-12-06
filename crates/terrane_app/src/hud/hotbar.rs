//! The hotbar: nine cells along the bottom of the screen on a glass plate, with the selection moving between them.
//!
//! The look is code-drawn, with no textures. Each cell is a sharp beveled plate (the shared `menu::plate` style 2:
//! cut corners, a lined border, gold accents on the selected cell). The back panel is the glass style (style 1, the
//! same blurred sheet as the Pack and the Hearthbook), with the sharp plate as the fallback when glass is off.
//!
//! The motion is the shared system in `terrane_ui::motion`. The selection is one spring (`motion::spring`) on a
//! continuous "slide" value, so a key press, a scroll step or a jump two keys away all glide to the new cell with
//! a hair of overshoot. Each cell lifts by how close the slide is to it, so the cell under the frame rises and the
//! cells it leaves settle back. Hover is a second spring per cell. The motion state is a fixed array of floats. The
//! bevel helpers still build a small point list per shape, which the `hotbar_draw_bench` test shows is cheap: about
//! 0.02 ms of egui work and 0.03 ms of tessellation a frame on the test machine (Linux, software fonts, no GPU).
//!
//! The slot drawing (`paint_cell`) is reusable: the Pack's own slots can call it when they are overhauled.
//! `hud::paint_slot_scaled` is still what the Pack draws with, so this file changes nothing in the Pack.

use super::{body, colour, hides, paint_stack, pop_scale, Hud, BAR_GAP, BAR_LIFT, BAR_SLOT};
use crate::menu::{liquid, plate};
use egui::{pos2, vec2, Context, Id, Painter, Rect, Sense, Stroke, StrokeKind};
use orvale_core::gameplay::inventory::{Stack, HOTBAR_SIZE};
use orvale_core::gameplay::profile::Profile;
use orvale_core::gameplay::rarity::{self, Rarity};
use orvale_core::gameplay::slots::Slot;
use orvale_core::theme;
use terrane_ui::motion;

/// The lift a selected cell gets over the others, in points: the others sit this far down the bar.
const LIFT: f32 = 8.0;
/// The selection spring. Damping ratio about 0.74 (c / (2 sqrt k)): it lands with a hair of overshoot, no wobble.
const SLIDE_K: f32 = 260.0;
const SLIDE_C: f32 = 24.0;
/// The hover spring: a touch stiffer and more damped, so the cell rises and settles without bounce.
const HOVER_K: f32 = 300.0;
const HOVER_C: f32 = 26.0;
/// How far a hovered cell rises, in points, at full hover. Zero: hover brightens the cell in place and does not lift it.
const HOVER_RISE: f32 = 0.0;
/// Under a tenth of a point and a tenth of a point a second, a spring has settled and stops asking for frames.
const SETTLED: f32 = 1e-3;
/// The cut of a cell's corners and of the back panel's corners, in points.
const CELL_CUT: f32 = 5.0;
const PANEL_CUT: f32 = 10.0;
/// The back panel's padding around the cells, in points: sideways and up or down.
const PANEL_PAD_X: f32 = 18.0;
const PANEL_PAD_Y: f32 = 10.0;
/// Pitch between two cells' left edges.
const PITCH: f32 = BAR_SLOT + BAR_GAP;

/// The hotbar's motion, kept between frames. Fixed size, so it never allocates.
#[derive(Default)]
pub struct Motion {
    /// False until the first frame, which puts the slide on the selection without a move.
    primed: bool,
    /// Where the selection is now, as a continuous key position (0 to 8).
    slide: f32,
    slide_v: f32,
    /// How far each cell is hovered, 0 to 1.
    hover: [f32; HOTBAR_SIZE],
    hover_v: [f32; HOTBAR_SIZE],
    /// A capture holds the slide here. `None` in play.
    held: Option<f32>,
}

impl Motion {
    /// Holds the selection between two keys, for a capture that shows the move mid-way. It stays until `release`.
    pub fn pose(&mut self, at: f32) {
        self.primed = true;
        self.held = Some(at);
        self.slide = at;
        self.slide_v = 0.0;
    }

    /// Advances one frame toward the selected key and the hovered cell. Returns true while anything still moves,
    /// so the caller asks for a repaint only then.
    fn step(&mut self, dt: f32, selected: usize, hovered: Option<usize>) -> bool {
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
        for k in 0..HOTBAR_SIZE {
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
    fn lit(&self, k: usize) -> f32 {
        (1.0 - (self.slide - k as f32).abs()).clamp(0.0, 1.0)
    }
}

/// The cell's rectangle for key `k`: laid out along the bar, rising with its selection and its hover.
fn cell_rect(bar: Rect, k: usize, lit: f32, hover: f32) -> Rect {
    let x = bar.left() + k as f32 * PITCH;
    let top = bar.top() + (1.0 - lit) * LIFT - hover * HOVER_RISE;
    Rect::from_min_size(pos2(x, top), vec2(BAR_SLOT, BAR_SLOT))
}

/// The hotbar's glass plate: the bar with room around it, the same for the glass and the fallback. The padding is
/// wider at the sides than above and below, so the cells sit in a frame with even margins.
fn back_rect(bar: Rect) -> Rect {
    bar.expand2(vec2(PANEL_PAD_X, PANEL_PAD_Y))
}

/// Paints one cell: the beveled well, its lined border, the selection's gold, the item, its key number. Reusable for
/// any slot strip. `lit` is the selection (0 to 1), `hover` the hover (0 to 1), `scale` the icon's size before the
/// selection pop.
#[allow(clippy::too_many_arguments)]
pub fn paint_cell(
    p: &Painter,
    r: Rect,
    stack: Option<&Stack>,
    lit: f32,
    hover: f32,
    key: Option<usize>,
    scale: f32,
) {
    // The bevel: a dark outer plate, a lighter inner well that brightens on hover, and a lit top edge.
    plate::fill_bevel(p, r, CELL_CUT, colour(theme::SHADE));
    let well = lerp_rgb(theme::PANEL, theme::HAZE, hover.max(0.0));
    plate::fill_bevel(p, r.shrink(2.0), CELL_CUT - 1.0, colour(well));
    let top = r.left_top() + vec2(CELL_CUT, 2.5);
    p.line_segment(
        [top, pos2(r.right() - CELL_CUT, r.top() + 2.5)],
        Stroke::new(1.0_f32, colour(theme::PANEL_HI)),
    );
    p.line_segment(
        [
            pos2(r.left() + CELL_CUT, r.bottom() - 2.5),
            pos2(r.right() - CELL_CUT, r.bottom() - 2.5),
        ],
        Stroke::new(1.0_f32, colour(theme::NIGHT)),
    );
    // The lined border inside the outline, as the sharp style draws its panels.
    p.rect_stroke(
        r.shrink(4.0),
        0.0,
        Stroke::new(1.0_f32, colour(theme::RULE)),
        StrokeKind::Inside,
    );
    // The outline: stone grey at rest, gold as the cell is selected.
    let edge = lerp_rgb(theme::STROKE, theme::GLOW, lit);
    plate::stroke_bevel(p, r, CELL_CUT, colour(edge));
    if lit > 0.0 {
        // Gold corner ticks, the sharp style's accent. They grow with the selection.
        let t = 4.0 + 3.0 * lit;
        let gold = colour(theme::EMBER);
        for (corner, dx, dy) in [
            (r.left_top(), 1.0, 1.0),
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
    if let Some(stack) = stack {
        let rar = rarity::of(stack);
        if rar != Rarity::Common {
            p.rect_stroke(
                r.shrink(1.0),
                0.0,
                Stroke::new(2.0_f32, colour(rar.colour())),
                StrokeKind::Inside,
            );
        }
        // The selection pops the item up a little, so it reads as picked.
        paint_stack(p, r, stack, scale * (1.0 + 0.08 * lit));
    }
    if let Some(k) = key {
        p.text(
            r.left_top() + vec2(5.0, 3.0),
            egui::Align2::LEFT_TOP,
            k.to_string(),
            body(13.0),
            colour(lerp_rgb(theme::MUTED, theme::GLOW, lit)),
        );
    }
}

/// Linear blend of two Orvale colours, `t` from 0 (`a`) to 1 (`b`).
fn lerp_rgb(a: theme::Rgb, b: theme::Rgb, t: f32) -> theme::Rgb {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    [mix(a[0], b[0]), mix(a[1], b[1]), mix(a[2], b[2])]
}

/// The sliding selection frame: a gold beveled outline at the slide's place, between two cells as it moves.
fn paint_frame(p: &Painter, bar: Rect, slide: f32) {
    let x = bar.left() + slide.clamp(0.0, (HOTBAR_SIZE - 1) as f32) * PITCH;
    let lift = (1.0 - (slide - slide.round()).abs()).clamp(0.0, 1.0);
    let top = bar.top() + (1.0 - lift) * LIFT;
    let r = Rect::from_min_size(pos2(x, top), vec2(BAR_SLOT, BAR_SLOT)).expand(2.0);
    plate::stroke_bevel(p, r, CELL_CUT + 1.0, colour(theme::GLOW));
    p.rect_stroke(
        r.shrink(1.0),
        0.0,
        Stroke::new(1.0_f32, colour(theme::EMBER)),
        StrokeKind::Inside,
    );
}

/// The back panel for the hotbar. Glass when the glass pass is on, the sharp plate otherwise.
fn back_panel(ctx: &Context, p: &Painter, bar: Rect) {
    let r = back_rect(bar);
    if liquid::on(ctx) {
        let index = liquid::reserve(ctx);
        liquid::sheet_at(ctx, index, r);
    } else {
        plate::fill_bevel(p, r, PANEL_CUT, colour(theme::SHADE));
        plate::stroke_bevel(p, r, PANEL_CUT, colour(theme::STROKE));
    }
}

/// The hotbar along the bottom of the screen. It stays up while the Pack is open, and then its cells are drop
/// targets and tooltips, and the Pack sits above it.
pub fn show(ctx: &Context, hud: &mut Hud, profile: &Profile) {
    let width = HOTBAR_SIZE as f32 * BAR_SLOT + (HOTBAR_SIZE as f32 - 1.0) * BAR_GAP;
    let tray = hud.pack_open;
    let pointer = ctx.input(|i| i.pointer.latest_pos());
    let dt = ctx.input(|i| i.stable_dt).min(1.0 / 30.0);
    let selected = profile.hotbar.selected();
    egui::Area::new(Id::new("hud_hotbar"))
        .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -BAR_LIFT])
        .interactable(false)
        .fade_in(false)
        .show(ctx, |ui| {
            let (bar, _) = ui.allocate_exact_size(vec2(width, BAR_SLOT + 8.0), Sense::hover());
            let p = ui.painter().clone();
            back_panel(ui.ctx(), &p, bar);
            // The hotbar cannot be clicked, so its cells are only drop targets and tooltips while the Pack is open.
            let hovered = if tray {
                pointer.and_then(|q| {
                    (0..HOTBAR_SIZE)
                        .find(|&k| cell_rect(bar, k, hud.hotbar_motion.lit(k), 0.0).contains(q))
                })
            } else {
                None
            };
            if hud.hotbar_motion.step(dt, selected, hovered) {
                ui.ctx().request_repaint();
            }
            for k in 0..HOTBAR_SIZE {
                let lit = hud.hotbar_motion.lit(k);
                let hover = hud.hotbar_motion.hover[k];
                let r = cell_rect(bar, k, lit, hover);
                let slot = Slot::Hotbar(k);
                let stack = profile
                    .hotbar
                    .binding(k)
                    .and_then(|s| profile.inventory.get(s));
                hud.slots.push((slot, r));
                let shown = if hides(hud, profile, slot) {
                    None
                } else {
                    stack
                };
                let scale = pop_scale(hud, slot);
                paint_cell(&p, r, shown, lit, hover, Some(k + 1), scale);
                if tray && hover > 0.0 {
                    if let Some(stack) = stack {
                        hud.tip = Some(stack.clone());
                    }
                }
            }
            // The selection frame is drawn last, so it stays visible while it slides between two cells.
            paint_frame(&p, bar, hud.hotbar_motion.slide);
        });
}

/// The hotbar drawn under the glass while the Pack is open. The glass blurs it with the rest of the screen, so it
/// draws the cells only. The Pack's own hotbar row takes drops while the Pack is open.
pub fn show_under(ctx: &Context, profile: &Profile, motion: &Motion) {
    let width = HOTBAR_SIZE as f32 * BAR_SLOT + (HOTBAR_SIZE as f32 - 1.0) * BAR_GAP;
    egui::Area::new(Id::new("hud_hotbar"))
        .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -BAR_LIFT])
        .interactable(false)
        .fade_in(false)
        .show(ctx, |ui| {
            let (bar, _) = ui.allocate_exact_size(vec2(width, BAR_SLOT + 8.0), Sense::hover());
            let p = ui.painter();
            // The same motion as in play, read from the last frame's state (the under pass runs before the HUD).
            for k in 0..HOTBAR_SIZE {
                let lit = motion.lit(k);
                let r = cell_rect(bar, k, lit, 0.0);
                let stack = profile
                    .hotbar
                    .binding(k)
                    .and_then(|s| profile.inventory.get(s));
                paint_cell(p, r, stack, lit, 0.0, Some(k + 1), 1.0);
            }
        });
}

/// Holds a hotbar capture's motion mid-move, for the `hud_hotbar_slide` preset: the selection is key 6 and the frame
/// is held between keys 3 and 4, so the shot shows a slot switch in progress.
pub fn capture_pose(hud: &mut Hud, profile: &mut Profile, name: &str) {
    if name == "hud_hotbar_slide" {
        profile.hotbar.select(5);
        hud.hotbar_motion.pose(2.4);
    }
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
        assert!((m.slide - 4.0).abs() < 1e-6);
        assert!(!m.step(1.0 / 60.0, 4, None), "nothing moves at rest");
    }

    #[test]
    fn a_slide_lands_on_its_key_and_then_stops_asking_for_frames() {
        let mut m = Motion::default();
        m.step(1.0 / 60.0, 0, None);
        run(&mut m, 7, 2.0);
        assert!((m.slide - 7.0).abs() < SETTLED, "slide {}", m.slide);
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
            peak = peak.max(m.slide);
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
        // Halfway between two keys, both cells are half lit.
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
        assert!((m.slide - 2.4).abs() < 1e-6);
    }

    #[test]
    fn a_hover_rises_and_settles() {
        let mut m = Motion::default();
        m.step(1.0 / 60.0, 0, None);
        for _ in 0..60 {
            m.step(1.0 / 60.0, 0, Some(2));
        }
        assert!((m.hover[2] - 1.0).abs() < SETTLED);
        for _ in 0..120 {
            m.step(1.0 / 60.0, 0, None);
        }
        assert!(m.hover[2].abs() < SETTLED);
    }

    /// Times the hotbar's egui pass: the shapes, then tessellation, with the selection moving every 30 frames so the
    /// slide and lift run. Ignored by default. Run with `cargo test --release -p terrane_app -- --ignored hotbar_draw_bench --nocapture`.
    #[test]
    #[ignore]
    fn hotbar_draw_bench() {
        let ctx = Context::default();
        let mut hud = Hud::default();
        let mut profile = crate::hud::fresh_profile();
        let frames = 600;
        let mut run_ms = 0.0_f64;
        let mut tess_ms = 0.0_f64;
        let mut shapes = 0;
        for i in 0..frames {
            if i % 30 == 0 {
                profile.hotbar.select((i / 30) % HOTBAR_SIZE);
            }
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 720.0))),
                ..Default::default()
            };
            let t0 = std::time::Instant::now();
            let out = ctx.run(input, |c| crate::hud::hotbar::show(c, &mut hud, &profile));
            let t1 = std::time::Instant::now();
            let prims = ctx.tessellate(out.shapes, out.pixels_per_point);
            let t2 = std::time::Instant::now();
            shapes = prims.len();
            run_ms += (t1 - t0).as_secs_f64() * 1000.0;
            tess_ms += (t2 - t1).as_secs_f64() * 1000.0;
        }
        println!(
            "hotbar: {:.3} ms a frame in egui, {:.3} ms tessellating, {} clipped meshes (over {frames} frames)",
            run_ms / frames as f64,
            tess_ms / frames as f64,
            shapes
        );
    }

    #[test]
    fn a_bad_clock_reading_does_not_move_the_slide() {
        let mut m = Motion::default();
        m.step(1.0 / 60.0, 0, None);
        m.step(f32::NAN, 6, None);
        assert!(m.slide.is_finite() && m.slide.abs() < 1e-6);
    }
}
