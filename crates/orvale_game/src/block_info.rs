//! The block info panel, on Orvale's side: a small plate at the top middle that names the block under the
//! crosshair, shows its icon, the tool that breaks it, and a check or cross for whether the held tool suits it.
//! The rules and the timeline are in `orvale_core::block_info`; this file only draws. The plate is the sharp
//! bevelled plate (`terrane_app::menu::plate`), the icons are the items' own baked icons (`hud::model`), and the
//! check, cross and lock are Nate's glyphs (`orvale_core::glyphs`, drawn by `menu::sprite`).
//!
//! It keeps clear of the other top-middle cards: it slides below the biome card while that is up, and steps aside
//! (fades) while an unlock card is on screen. The engine sends no aim while a menu, the Pack or the chat is open.
use egui::{Align2, Context, Id, LayerId, Order, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2};
use orvale_core::block_info::{self, Need, Pose, Track};
use orvale_core::breaking::Held;
use orvale_core::chat_palette::Chat;
use orvale_core::gameplay::inventory::Stack;
use orvale_core::gameplay::item::Gear;
use orvale_core::{glyphs, theme, theme::Rgb};
use terrane_app::hud::model;
use terrane_app::menu::{look, plate, sprite};
use terrane_core::block::BlockId;
use terrane_core::registry::Tool;
use terrane_ui::motion::{out_back, out_cubic};

/// Top of the plate, from the top of the screen: below the season pill (top 16, height 34) with a gap.
const TOP: f32 = 60.0;
/// How far the plate moves down while the biome card (44 high, at the same top) is showing.
const BELOW_BIOME: f32 = 52.0;
/// Height of the plate.
const H: f32 = 50.0;
/// Padding at each end.
const PAD: f32 = 10.0;
/// The block icon's box, and the gap after it.
const ICON: f32 = 32.0;
const ICON_GAP: f32 = 10.0;
/// The tool well's size and the gap before it.
const WELL: f32 = 32.0;
const WELL_GAP: f32 = 16.0;
/// Type sizes: the name in Marcellus, the need line in Spectral.
const NAME_SIZE: f32 = 18.0;
const LINE_SIZE: f32 = 14.0;
/// The narrowest plate, so a short name does not make a stub.
const MIN_W: f32 = 196.0;
/// How far the plate drops in on open and rises out on close, and how far a row slides on a change.
const DROP: f32 = 10.0;
const RISE: f32 = 6.0;
const SLIDE: f32 = 6.0;

/// The panel's state: the timeline, the block shown and what it needs, and the one it replaced.
#[derive(Default)]
pub struct BlockInfo {
    track: Track,
    held: Option<Held>,
    /// A capture's fixed tool, so a preset's mark does not follow the sample bag.
    pinned: bool,
}

impl BlockInfo {
    /// One frame's aim from the engine.
    pub fn aimed(&mut self, block: Option<(BlockId, &'static str)>, held: (Tool, u8), now: f32) {
        if self.pinned {
            return;
        }
        let held = Held {
            class: held.0,
            tier: held.1,
        };
        self.held = Some(held);
        let target = block
            .map(|(_, name)| name)
            .filter(|n| block_info::need(n).is_some());
        let ok = target
            .and_then(block_info::need)
            .is_some_and(|n| block_info::suits(n, held));
        self.track.aim(target, ok, now);
    }

    /// Capture presets. Each poses one moment, on the plaza view:
    /// `block_info` settled on coal ore with bare hands (cross); `block_info_ok` settled on iron ore with an iron
    /// pickaxe (check); `block_info_open` 0.12 s into the open; `block_info_change` partway from grass to coal ore;
    /// `block_info_mark` just after the mark flipped to a check; `block_info_close` partway through the close;
    /// `block_info_hand` a plant (by hand); `block_info_biome` stepped below the biome card.
    pub fn preset(&mut self, name: &str, now: f32) {
        let base = name.split('+').next().unwrap_or(name);
        let far = -1.0e6;
        let mut t = Track {
            current: Some("coal_ore"),
            previous: None,
            opened_at: now - 2.0,
            changed_at: far,
            mark_at: far,
            ok: false,
            lost_at: None,
            closed_at: None,
        };
        match base {
            "block_info" | "block_info_biome" => {}
            "block_info_ok" => {
                t.current = Some("iron_ore");
                t.ok = true;
            }
            "block_info_open" => t.opened_at = now - 0.12,
            "block_info_change" => {
                t.previous = Some("grass");
                t.changed_at = now - 0.09;
            }
            "block_info_mark" => {
                t.ok = true;
                t.mark_at = now - 0.08;
            }
            "block_info_close" => t.closed_at = Some(now - 0.07),
            "block_info_hand" => {
                t.current = Some("tall_grass");
                t.ok = true;
            }
            _ => return,
        }
        self.track = t;
        self.pinned = true;
    }

    /// Draws the panel at `now`. `biome` is how shown the biome card is (0 to 1); `covered` is true while an
    /// unlock card holds the top middle.
    pub fn ui(&self, ctx: &Context, now: f32, biome: f32, covered: bool) {
        if covered {
            return;
        }
        let Some(pose) = self.track.pose(now) else {
            return;
        };
        let Some(cur) = self.track.current.and_then(Row::of) else {
            return;
        };
        let prev = self.track.previous.and_then(Row::of);
        let screen = ctx.content_rect();
        let mut painter =
            ctx.layer_painter(LayerId::new(Order::Foreground, Id::unique("block-info")));

        let open = out_cubic(pose.open);
        let close = out_cubic(pose.close);
        let change = out_cubic(pose.change);
        let alpha = out_cubic((pose.open / 0.6).min(1.0)) * (1.0 - close);
        if alpha <= 0.002 {
            return;
        }
        painter.multiply_opacity(alpha);

        // The plate's width follows the row: on a change it eases from the old row's width to the new one.
        let cur_w = cur.width(&painter);
        let w = match (&prev, pose.change < 1.0) {
            (Some(p), true) => lerp(p.width(&painter), cur_w, change),
            _ => cur_w,
        };
        // Open: a slight widen with a small overshoot, and a drop from above. Close: rise and narrow a touch.
        let w = w * (0.86 + 0.14 * out_back(pose.open)) * (1.0 - 0.04 * close);
        let y = screen.top() + TOP + BELOW_BIOME * out_cubic(biome)
            - DROP * (1.0 - open)
            - RISE * close;
        let r = Rect::from_min_size(Pos2::new(screen.center().x - w * 0.5, y), Vec2::new(w, H));

        // The plate: dark bevelled face, soft stroke, fine inner rule, and an ember hairline along the bottom.
        plate::fill_bevel(&painter, r, plate::BEVEL, look::alpha(theme::NIGHT, 0.9));
        plate::stroke_bevel(&painter, r, plate::BEVEL, look::alpha(theme::STROKE, 0.55));
        painter.rect_stroke(
            r.shrink(plate::LINE_INSET),
            0.0,
            Stroke::new(1.0_f32, look::alpha(theme::RULE, 0.5)),
            StrokeKind::Inside,
        );
        let base_y = r.bottom() - plate::LINE_INSET - 1.5;
        hairline(
            &painter,
            r.center().x,
            base_y,
            (w * 0.5 - 18.0) * open,
            theme::EMBER,
            0.55,
        );
        // A change sends a short glint along the hairline, left to right.
        if prev.is_some() && pose.change < 1.0 {
            let gx = r.left() + 18.0 + (w - 36.0) * change;
            glint(&painter, gx, base_y, (1.0 - change) * 0.9);
        }

        // The rows. Without a change only the current row draws; during one the old row slides up and out while
        // the new one slides up into place.
        let clip = painter.with_clip_rect(r.shrink(2.0));
        match (&prev, pose.change < 1.0) {
            (Some(p), true) => {
                let out = (pose.change * 2.0).min(1.0);
                p.draw(
                    &clip,
                    r,
                    -SLIDE * out_cubic(out),
                    1.0 - out_cubic(out),
                    Enter::done(),
                    None,
                );
                let inn = ((pose.change - 0.25) / 0.75).clamp(0.0, 1.0);
                let e = Enter {
                    icon: inn,
                    name: inn,
                    line: inn,
                    tool: inn,
                };
                cur.draw(
                    &clip,
                    r,
                    SLIDE * (1.0 - out_cubic(inn)),
                    out_cubic(inn),
                    e,
                    self.mark(&pose),
                );
            }
            _ => {
                // The open's stagger: icon, then name, then the need line, then the tool and its mark.
                let step = |k: f32| ((pose.open - 0.1 * k) / 0.6).clamp(0.0, 1.0);
                let e = Enter {
                    icon: step(0.0),
                    name: step(1.0),
                    line: step(2.0),
                    tool: step(3.0),
                };
                cur.draw(&clip, r, 0.0, 1.0, e, self.mark(&pose));
            }
        }
    }

    /// The mark's state for drawing: whether the tool suits, and how far its flip has played.
    fn mark(&self, pose: &Pose) -> Option<(bool, f32)> {
        Some((self.track.ok, pose.mark))
    }
}

/// How far each piece of a row has come in, 0 to 1.
#[derive(Clone, Copy)]
struct Enter {
    icon: f32,
    name: f32,
    line: f32,
    tool: f32,
}

impl Enter {
    fn done() -> Enter {
        Enter {
            icon: 1.0,
            name: 1.0,
            line: 1.0,
            tool: 1.0,
        }
    }
}

/// One block's row: its name, its icon, and what it needs.
struct Row {
    key: &'static str,
    name: String,
    need: Need,
    line: String,
}

impl Row {
    fn of(key: &'static str) -> Option<Row> {
        let need = block_info::need(key)?;
        Some(Row {
            key,
            name: block_info::display_name(key),
            need,
            line: block_info::need_line(need),
        })
    }

    /// The plate width this row needs.
    fn width(&self, p: &Painter) -> f32 {
        let name = plate::measure(p, &self.name, look::display_font(NAME_SIZE));
        let line = plate::measure(p, &self.line, look::body_font(LINE_SIZE));
        (PAD + ICON + ICON_GAP + name.max(line) + WELL_GAP + WELL + PAD + 4.0).max(MIN_W)
    }

    /// Draws the row in the plate `r`, moved down by `dy`, at opacity `a`. `mark` is the suits flag and its flip
    /// progress, or None to leave the mark out.
    fn draw(&self, p: &Painter, r: Rect, dy: f32, a: f32, e: Enter, mark: Option<(bool, f32)>) {
        if a <= 0.002 {
            return;
        }
        let mut p = p.clone();
        p.multiply_opacity(a);
        let cy = r.center().y + dy;

        // The block icon pops in from a little smaller, with a small overshoot.
        if e.icon > 0.0 {
            let s = 0.6 + 0.4 * out_back(e.icon);
            let c = Pos2::new(r.left() + PAD + ICON * 0.5, cy);
            let mut ip = p.clone();
            ip.multiply_opacity(out_cubic(e.icon));
            let stack = Stack::Material {
                key: self.key,
                count: 1,
            };
            model::paint_icon(
                &ip,
                Rect::from_center_size(c, Vec2::splat((ICON + 4.0) * s)),
                &stack,
            );
        }

        // The name reveals left to right; the need line fades up under it.
        let tx = r.left() + PAD + ICON + ICON_GAP;
        let name_font = look::display_font(NAME_SIZE);
        let name_w = plate::measure(&p, &self.name, name_font.clone());
        let shown = name_w * out_cubic(e.name) + 2.0;
        let name_clip =
            Rect::from_min_size(Pos2::new(tx - 1.0, r.top()), Vec2::new(shown + 1.0, H));
        let np = p.with_clip_rect(name_clip.intersect(p.clip_rect()));
        plate::text(
            &np,
            Pos2::new(tx, cy - 8.0),
            Align2::LEFT_CENTER,
            &self.name,
            name_font,
            theme::CREAM,
            1.0,
        );
        if e.line > 0.0 {
            let lc = match (self.need, mark) {
                (Need::Unbreakable, _) => theme::STONE,
                (_, Some((true, _))) => theme::MUTED,
                (Need::Tool { strict: true, .. }, Some((false, _))) => Chat::Red.rgb(),
                _ => theme::FAINT,
            };
            let ly = cy + 11.0 + 3.0 * (1.0 - out_cubic(e.line));
            let lf = look::body_font(LINE_SIZE);
            plate::text(
                &p,
                Pos2::new(tx, ly),
                Align2::LEFT_CENTER,
                &self.line,
                lf,
                lc,
                out_cubic(e.line),
            );
        }

        // The tool well at the right: the lowest tool that suits, with the check or cross on its corner.
        if e.tool <= 0.0 {
            return;
        }
        let mut tp = p.clone();
        tp.multiply_opacity(out_cubic(e.tool));
        let well = Rect::from_center_size(
            Pos2::new(r.right() - PAD - 4.0 - WELL * 0.5, cy),
            Vec2::splat(WELL),
        );
        plate::fill_bevel(&tp, well, 4.0, look::alpha(theme::SHADE, 0.85));
        plate::stroke_bevel(&tp, well, 4.0, look::alpha(theme::RULE, 0.9));
        match self.need {
            Need::Unbreakable => {
                sprite::draw_mono_centred(
                    &tp,
                    glyphs::glyph("E066"),
                    theme::STONE,
                    well.center(),
                    1.0,
                );
                return;
            }
            Need::Hand => {}
            Need::Tool { .. } => {
                if let Some(key) = block_info::tool_key(self.need) {
                    let stack = Stack::Gear(Gear::new(key));
                    model::paint_icon(&tp, well.shrink(3.0), &stack);
                }
            }
        }
        let Some((ok, flip)) = mark else { return };
        let (code, rgb) = if ok {
            ("2714", Chat::Green.rgb())
        } else {
            ("2716", Chat::Red.rgb())
        };
        // A hand need shows its check in the middle of the well; a tool need puts the mark on the corner.
        let at = if matches!(self.need, Need::Hand) {
            well.center()
        } else {
            well.right_bottom() + Vec2::new(-1.0, -1.0)
        };
        // The mark's own pop: it comes in last on open, and when it flips it drops in with a ring that fades.
        let pop = if flip < 1.0 {
            flip
        } else {
            ((e.tool - 0.4) / 0.6).clamp(0.0, 1.0)
        };
        if pop <= 0.0 {
            return;
        }
        if flip < 1.0 {
            let rad = 8.0 + 9.0 * out_cubic(flip);
            tp.circle_stroke(
                at,
                rad,
                Stroke::new(1.5, look::alpha(rgb, 0.7 * (1.0 - flip))),
            );
        }
        // A dark disc under the mark so it reads over any tool art.
        tp.circle_filled(at, 8.5, look::alpha(theme::SHADE, 0.92 * out_cubic(pop)));
        let mut mp = tp.clone();
        mp.multiply_opacity(out_cubic(pop));
        let lift = 3.0 * (1.0 - out_back(pop));
        sprite::draw_mono_centred(
            &mp,
            glyphs::glyph(code),
            rgb,
            at - Vec2::new(0.0, lift),
            1.0,
        );
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// A hairline centred on `cx`, `half` long each way, solid in the middle and clear at its ends. One mesh.
fn hairline(p: &Painter, cx: f32, y: f32, half: f32, color: Rgb, a: f32) {
    if half < 1.0 {
        return;
    }
    const SEGS: usize = 24;
    let mut mesh = egui::Mesh::default();
    for i in 0..=SEGS {
        let f = i as f32 / SEGS as f32;
        let x = cx - half + 2.0 * half * f;
        let fade = 1.0 - (2.0 * f - 1.0).abs();
        let c = look::alpha(color, a * fade.powf(0.8));
        mesh.colored_vertex(Pos2::new(x, y - 0.5), c);
        mesh.colored_vertex(Pos2::new(x, y + 0.5), c);
    }
    for i in 0..SEGS as u32 {
        let (t0, b0, t1, b1) = (2 * i, 2 * i + 1, 2 * i + 2, 2 * i + 3);
        mesh.add_triangle(t0, b0, t1);
        mesh.add_triangle(b0, b1, t1);
    }
    p.add(egui::Shape::mesh(mesh));
}

/// A short bright glint on the hairline at `x`.
fn glint(p: &Painter, x: f32, y: f32, a: f32) {
    hairline(p, x, y, 22.0, theme::GLOW, a);
    hairline(p, x, y, 8.0, theme::FIRST_LIGHT, a);
}
