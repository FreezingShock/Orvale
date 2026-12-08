//! The one tooltip toolkit. Every tooltip in the game places itself with `follow_pos`, draws its plate with
//! `plate::tooltip_plate`, and draws its rows with the pieces here: a header with a pixel icon, rules, pills, and the
//! stat row with its icon, coloured name, leader dots and coloured amount. A tooltip uses these rather than drawing
//! its own rows, so each one reads the same as the master reference.

use egui::{pos2, vec2, Align2, Color32, Context, Id, Painter, Pos2, Rect, Stroke, Vec2};

use crate::hud::{body, display};
use crate::menu::sprite::{self, Grid};

/// The size of a row's text, and the height one stat row takes.
pub const LINE_SIZE: f32 = 15.0;
pub const ROW_H: f32 = 30.0;
/// A pill's label size.
pub const PILL_SIZE: f32 = 10.0;
/// The header's icon scale (two points a cell) and its title size.
const HEAD_PX: f32 = 2.0;
const HEAD_SIZE: f32 = 16.0;

/// Where a tooltip of `size` goes for the pointer at `pointer`: `offset` down and to the right of it, flipped to the
/// left or up when it would leave the screen, and clamped inside the screen edge. The drawn spot eases to that target
/// within a couple of frames, so it trails the pointer without a visible lag, and it snaps when the tooltip first
/// appears or jumps far. `key` keeps the spot for one tooltip between frames.
pub fn follow_pos(ctx: &Context, key: Id, pointer: Pos2, size: Vec2, offset: Vec2) -> Pos2 {
    const EDGE: f32 = 8.0;
    let screen = ctx.screen_rect();
    let mut want = pointer + offset;
    if want.x + size.x > screen.right() - EDGE {
        want.x = pointer.x - offset.x - size.x;
    }
    if want.y + size.y > screen.bottom() - EDGE {
        want.y = pointer.y - offset.y - size.y;
    }
    want.x = want.x.clamp(
        screen.left() + EDGE,
        (screen.right() - size.x - EDGE).max(screen.left() + EDGE),
    );
    want.y = want.y.clamp(
        screen.top() + EDGE,
        (screen.bottom() - size.y - EDGE).max(screen.top() + EDGE),
    );
    let dt = ctx.input(|i| i.stable_dt).min(1.0 / 30.0);
    // About 40 per second: a tooltip reaches the pointer within two frames at 60 fps.
    let ease = 1.0 - (-dt * 40.0).exp();
    let shown = ctx.data_mut(|d| {
        let next = match d.get_temp::<Pos2>(key) {
            Some(prev) if (prev - want).length() < 240.0 => prev + (want - prev) * ease,
            _ => want,
        };
        d.insert_temp(key, next);
        next
    });
    if (shown - want).length() > 0.25 {
        ctx.request_repaint();
    }
    shown
}

pub fn shadow_of(c: Color32) -> Color32 {
    Color32::from_rgb(c.r() / 4, c.g() / 4, c.b() / 4)
}

/// One stat row in a tooltip. The icon, the name, the dots and the amount sit on whole pixels, and each has a 1 px
/// dark shadow. The dots are light grey, one every 6 px on the text's baseline, and run from the name to the amount.
#[allow(clippy::too_many_arguments)]
pub fn stat_row(
    p: &Painter,
    x: f32,
    y: f32,
    icon: &crate::menu::sprite::Grid,
    name_x: f32,
    name: &str,
    name_colour: Color32,
    amount: &[(String, Color32)],
    right: f32,
) {
    let (x, y) = (x.round(), y.round());
    let name_x = name_x.round();
    let right = right.round();
    // The icon is drawn at 2 points a cell, an integer scale, so every cell is a crisp 2x2 block.
    let icon_at = pos2(x, y + 1.0);
    let main = [name_colour.r(), name_colour.g(), name_colour.b()];
    crate::menu::sprite::draw_mono(p, icon, main, icon_at, 2.0);
    let font = body(LINE_SIZE);
    let shadowed = |at: Pos2, anchor: Align2, text: &str, c: Color32| {
        p.text(
            at + vec2(1.0, 1.0),
            anchor,
            text,
            font.clone(),
            shadow_of(c),
        );
        p.text(at, anchor, text, font.clone(), c)
    };
    let name_rect = shadowed(pos2(name_x, y), Align2::LEFT_TOP, name, name_colour);
    // The amount is a line of coloured segments, right-aligned, each with the same 1 px shadow. When the name and the
    // whole line will not fit side by side, the total stays on the row and the bracketed parts drop to a second line.
    let job_of = |segs: &[(String, Color32)], shadow: bool| {
        let mut job = egui::text::LayoutJob::default();
        for (text, c) in segs {
            let c = if shadow { shadow_of(*c) } else { *c };
            job.append(text, 0.0, egui::text::TextFormat::simple(font.clone(), c));
        }
        job
    };
    let name_w = p
        .layout_no_wrap(name.to_string(), font.clone(), Color32::WHITE)
        .size()
        .x;
    let full_w = p.layout_job(job_of(amount, false)).size().x;
    let split = amount.len() > 1 && name_x + name_w + 12.0 + full_w > right;
    let (row_segs, sub_segs): (&[(String, Color32)], &[(String, Color32)]) = if split {
        (&amount[..1], &amount[1..])
    } else {
        (amount, &[])
    };
    let width = p.layout_job(job_of(row_segs, false)).size().x;
    let amount_left = (right - width).round();
    for shadow in [true, false] {
        let at = if shadow {
            pos2(amount_left + 1.0, y + 1.0)
        } else {
            pos2(amount_left, y)
        };
        let galley = p.layout_job(job_of(row_segs, shadow));
        p.galley(at, galley, Color32::WHITE);
    }
    if !sub_segs.is_empty() {
        let sub_y = (y + 14.0).round();
        for shadow in [true, false] {
            let at = if shadow {
                pos2(name_x + 1.0, sub_y + 1.0)
            } else {
                pos2(name_x, sub_y)
            };
            let galley = p.layout_job(job_of(sub_segs, shadow));
            p.galley(at, galley, Color32::WHITE);
        }
    }
    let amount_rect = Rect::from_min_size(pos2(amount_left, y), vec2(width, ROW_H));
    let baseline = (y + LINE_SIZE * 0.85).round();
    let mut dx = (name_rect.right() + 6.0).round();
    while dx < amount_rect.left() - 6.0 {
        // A round dot of 0.9 points: a 1 point square is snapped away by egui at some positions.
        p.circle_filled(
            pos2(dx + 0.5, baseline + 0.5),
            0.9,
            Color32::from_rgb(168, 176, 196),
        );
        dx += 6.0;
    }
}

/// The width of a pill: its text, the padding, and room for a sparkle on each side when it has them.
pub fn pill_width(p: &Painter, text: &str, stars: bool) -> f32 {
    let galley = p.layout_no_wrap(text.to_string(), body(PILL_SIZE), Color32::WHITE);
    galley.size().x + 16.0 + if stars { 2.0 * 14.0 } else { 0.0 }
}

/// A sharp pill with its label centred.
pub fn pill(p: &Painter, r: Rect, text: &str, fill: Color32, edge: Color32, ink: Color32) {
    p.rect_filled(r, 0.0, fill);
    p.rect_stroke(r, 0.0, Stroke::new(1.0_f32, edge), egui::StrokeKind::Inside);
    p.text(
        r.center(),
        Align2::CENTER_CENTER,
        text,
        body(PILL_SIZE),
        ink,
    );
}

/// A four-point sparkle: a long cross with short diagonals. Drawn as lines, so it stays sharp at any size.
pub fn sparkle(p: &Painter, c: Pos2, ink: Color32) {
    let stroke = Stroke::new(1.5_f32, ink);
    p.line_segment([c - vec2(4.0, 0.0), c + vec2(4.0, 0.0)], stroke);
    p.line_segment([c - vec2(0.0, 4.0), c + vec2(0.0, 4.0)], stroke);
    p.line_segment(
        [c - vec2(2.0, 2.0), c + vec2(2.0, 2.0)],
        Stroke::new(1.0_f32, ink),
    );
    p.line_segment(
        [c - vec2(2.0, -2.0), c + vec2(2.0, -2.0)],
        Stroke::new(1.0_f32, ink),
    );
}

/// The tooltip header: the pixel icon in `tint` at the left, the title beside it in `title_colour`, and an optional
/// value right-aligned in the same display face. Returns the header's height. Each card puts its own rule below it.
#[allow(clippy::too_many_arguments)]
pub fn header(
    p: &Painter,
    x: f32,
    y: f32,
    w: f32,
    icon: &Grid,
    tint: Color32,
    title: &str,
    title_colour: Color32,
    right: Option<(&str, Color32)>,
) -> f32 {
    let size = HEAD_PX * 12.0;
    let icon_main = [tint.r(), tint.g(), tint.b()];
    sprite::draw_mono(
        p,
        icon,
        icon_main,
        pos2(x.round(), (y + 2.0).round()),
        HEAD_PX,
    );
    let cy = y + size * 0.5;
    p.text(
        pos2((x + size + 8.0).round() + 1.0, cy + 1.0),
        Align2::LEFT_CENTER,
        title,
        display(HEAD_SIZE),
        shadow_of(title_colour),
    );
    p.text(
        pos2((x + size + 8.0).round(), cy),
        Align2::LEFT_CENTER,
        title,
        display(HEAD_SIZE),
        title_colour,
    );
    if let Some((text, c)) = right {
        p.text(
            pos2((x + w).round(), cy),
            Align2::RIGHT_CENTER,
            text,
            display(HEAD_SIZE),
            c,
        );
    }
    size
}

/// A one-point rule across a tooltip, at `y`, from `x` to `x + w`.
pub fn rule(p: &Painter, x: f32, y: f32, w: f32, colour: Color32) {
    let y = y.round() + 0.5;
    p.line_segment([pos2(x, y), pos2(x + w, y)], Stroke::new(1.0_f32, colour));
}
