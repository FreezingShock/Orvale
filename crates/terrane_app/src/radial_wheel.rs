//! Draws a radial wheel (`terrane_core::radial`): a ring of slot plates round the screen's centre, each with a
//! one-colour pixel glyph, the slot under the pointer lifted and lit in its own colour, its name and a note in the
//! hub, and a small pointer mark. Shut slots are dimmed with their note in place of the skill line. The game fills
//! the slots and the look; this file names no content.
use crate::menu::look::{body_font, display_font};
use crate::menu::sprite::{draw_mono_centred, Mono};
use egui::{Align2, Color32, Context, Id, LayerId, Order, Pos2, Shape, Stroke, Vec2};
use std::f32::consts::TAU;

type Rgb = [u8; 3];

/// One slot as drawn.
pub struct Slot<'a> {
    pub name: &'a str,
    /// The line under the name in the hub (a skill, or why it is shut).
    pub note: &'a str,
    pub rgb: Rgb,
    pub glyph: &'a Mono,
    pub open: bool,
}

/// The wheel's colours, from the game's look.
#[derive(Clone, Copy)]
pub struct Look {
    /// The plates' fill and the hub's.
    pub plate: Rgb,
    /// The plates' outline.
    pub rule: Rgb,
    /// Names, and a shut slot's glyph.
    pub text: Rgb,
    pub muted: Rgb,
    /// The pointer and the hub's thin ring.
    pub accent: Rgb,
}

/// What to draw this frame.
pub struct View<'a> {
    pub slots: &'a [Slot<'a>],
    /// 0 shut to 1 open (eased by the caller).
    pub shown: f32,
    pub hover: Option<usize>,
    /// The pointer's offset from the centre, in points.
    pub pointer: [f32; 2],
    pub look: Look,
    /// The radius to the slot centres, in points: the one the pick uses.
    pub radius: f32,
}

fn col(c: Rgb, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c[0], c[1], c[2], (a.clamp(0.0, 1.0) * 255.0) as u8)
}

fn mix(a: Rgb, b: Rgb, k: f32) -> Rgb {
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * k).round() as u8;
    [m(a[0], b[0]), m(a[1], b[1]), m(a[2], b[2])]
}

/// An eight-sided plate (a circle cut to facets, in the chamfered style of the menus) at `c`.
fn facet(c: Pos2, r: f32, turn: f32) -> Vec<Pos2> {
    (0..8)
        .map(|i| {
            let a = turn + (i as f32 + 0.5) * TAU / 8.0;
            Pos2::new(c.x + r * a.cos(), c.y + r * a.sin())
        })
        .collect()
}

/// Paints the wheel. Does nothing while it is shut.
pub fn show(ctx: &Context, v: &View) {
    if v.shown <= 0.01 || v.slots.is_empty() {
        return;
    }
    let screen = ctx.content_rect();
    let p = ctx.layer_painter(LayerId::new(Order::Foreground, Id::unique("radial-wheel")));
    let c = screen.center();
    let k = v.shown;
    let ease = 1.0 - (1.0 - k).powi(3);
    let r = v.radius * (0.82 + 0.18 * ease);
    let l = v.look;
    // A soft dark veil over the world so the plates read, deepest at the centre.
    p.circle_filled(c, r * 1.75, col(l.plate, 0.28 * k));
    p.circle_filled(c, r * 1.25, col(l.plate, 0.22 * k));
    // The track joining the plates.
    p.circle_stroke(c, r, Stroke::new(2.0, col(l.rule, 0.6 * k)));
    let n = v.slots.len();
    let plate_r = (r * TAU / n as f32 * 0.36).clamp(30.0, 46.0);
    for (i, s) in v.slots.iter().enumerate() {
        let a = terrane_core::radial::angle(i, n);
        let hot = v.hover == Some(i);
        let lift: f32 = if hot { 1.12 } else { 1.0 };
        let at = Pos2::new(
            c.x + a.sin() * r * lift.min(1.06),
            c.y - a.cos() * r * lift.min(1.06),
        );
        let pr = plate_r * lift;
        // Each plate comes in a moment after the one before it, round the wheel.
        let own = ((k - i as f32 * 0.035) / 0.7).clamp(0.0, 1.0);
        if own <= 0.0 {
            continue;
        }
        let glow = if s.open { s.rgb } else { l.muted };
        if hot && s.open {
            p.circle_filled(at, pr * 1.55, col(s.rgb, 0.18 * own));
            p.circle_filled(at, pr * 1.25, col(s.rgb, 0.22 * own));
        }
        let fill = if hot {
            mix(l.plate, glow, 0.28)
        } else {
            l.plate
        };
        p.add(Shape::convex_polygon(
            facet(at, pr, a),
            col(fill, 0.92 * own),
            Stroke::new(
                if hot { 2.0 } else { 1.5 },
                col(if hot { glow } else { l.rule }, own),
            ),
        ));
        // An inner line in the slot's colour, the gold inner line of the plates.
        p.add(Shape::closed_line(
            facet(at, pr - 5.0, a),
            Stroke::new(1.0, col(glow, (if s.open { 0.55 } else { 0.25 }) * own)),
        ));
        let ink = if s.open {
            s.rgb
        } else {
            mix(l.muted, l.plate, 0.35)
        };
        draw_mono_centred(
            &p,
            s.glyph,
            ink,
            at,
            if hot { 3.0 } else { 2.0 + (pr / 46.0) },
        );
        if !s.open {
            // A shut slot: a thin bar across the lower edge of its plate.
            p.line_segment(
                [
                    Pos2::new(at.x - pr * 0.35, at.y + pr * 0.62),
                    Pos2::new(at.x + pr * 0.35, at.y + pr * 0.62),
                ],
                Stroke::new(1.5, col(l.muted, 0.5 * own)),
            );
        }
    }
    // The hub: the picked slot's name and note, or a hint.
    let hub = r * 0.52;
    p.add(Shape::convex_polygon(
        facet(c, hub, 0.0),
        col(l.plate, 0.94 * k),
        Stroke::new(1.5, col(l.rule, k)),
    ));
    let hot = v.hover.and_then(|i| v.slots.get(i));
    let ring = hot.map_or(l.accent, |s| if s.open { s.rgb } else { l.muted });
    p.add(Shape::closed_line(
        facet(c, hub - 6.0, 0.0),
        Stroke::new(1.0, col(ring, 0.6 * k)),
    ));
    match hot {
        Some(s) => {
            p.text(
                c + Vec2::new(0.0, -10.0),
                Align2::CENTER_CENTER,
                s.name,
                display_font(22.0),
                col(if s.open { l.text } else { l.muted }, k),
            );
            p.text(
                c + Vec2::new(0.0, 16.0),
                Align2::CENTER_CENTER,
                s.note,
                body_font(15.0),
                col(if s.open { s.rgb } else { l.muted }, k),
            );
        }
        None => {
            // Below the middle, where the pointer's mark rests until the drag begins.
            p.text(
                c + Vec2::new(0.0, 20.0),
                Align2::CENTER_CENTER,
                "Drag to a fold",
                body_font(15.0),
                col(l.muted, 0.9 * k),
            );
        }
    }
    // The pointer: a small diamond where the drag has got to, with a faint line back to the centre.
    let pt = Pos2::new(c.x + v.pointer[0], c.y + v.pointer[1]);
    if (pt - c).length() > hub * 0.5 {
        p.line_segment([c, pt], Stroke::new(1.0, col(ring, 0.35 * k)));
    }
    let d = 5.0;
    p.add(Shape::convex_polygon(
        vec![
            pt + Vec2::new(0.0, -d),
            pt + Vec2::new(d, 0.0),
            pt + Vec2::new(0.0, d),
            pt + Vec2::new(-d, 0.0),
        ],
        col(l.accent, k),
        Stroke::new(1.0, col(l.plate, k)),
    ));
}

/// A full-screen wash of `rgb` at `alpha` (a flash).
pub fn wash(ctx: &Context, rgb: Rgb, alpha: f32) {
    if alpha <= 0.003 {
        return;
    }
    let p = ctx.layer_painter(LayerId::new(Order::Foreground, Id::unique("screen-wash")));
    p.rect_filled(ctx.content_rect(), 0.0, col(rgb, alpha));
}
