//! The one tooltip toolkit. Every tooltip in the game places itself with `follow_pos`, draws its plate with
//! `plate::tooltip_plate`, and draws its rows with the pieces here: a header with a pixel icon, rules, pills, and the
//! stat row with its icon, coloured name, leader dots and coloured amount. A tooltip uses these rather than drawing
//! its own rows, so each one reads the same as the master reference.

use egui::{pos2, vec2, Align2, Color32, Context, Id, Painter, Pos2, Rect, Stroke, Vec2};

use crate::hud::{display, tip_body as body};
use crate::menu::sprite::{self, Mono};
use terrane_ui::motion;

/// The size of a row's text, and the height one stat row takes.
pub const LINE_SIZE: f32 = 15.0;
/// The stat amounts: Micro 5 (`look::number_font`) at the name size, on the name's middle line.
pub const AMOUNT_SIZE: f32 = 15.0;
pub const ROW_H: f32 = 20.0;
/// A pill's label size. Pills are the bevelled header labels (rarity and kind) every tooltip shares.
pub const PILL_SIZE: f32 = 13.0;
/// The header's icon scale (two points a cell) and its title size.
const HEAD_PX: f32 = 1.0;
const HEAD_SIZE: f32 = 16.0;

/// Where a tooltip of `size` goes for the pointer at `pointer`: `offset` down and to the right of it, flipped to the
/// left or up when it would leave the screen, and clamped inside the screen edge. The drawn spot eases to that target
/// within a couple of frames, so it trails the pointer without a visible lag, and it snaps when the tooltip first
/// appears or jumps far. `key` keeps the spot for one tooltip between frames.
pub fn follow_pos(ctx: &Context, key: Id, pointer: Pos2, size: Vec2, offset: Vec2) -> Pos2 {
    const EDGE: f32 = 8.0;
    let screen = ctx.content_rect();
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

/// A stat icon's box: a 14 cell sprite at 1 point a cell.
pub const ICON_BOX: f32 = 14.0;
/// The least gap between a stat icon's box and its label. Callers may pass a closer label x; `stat_row` moves it out.
pub const ICON_GAP: f32 = 8.0;

/// One stat row in a tooltip. The icon, the name, the dots and the amount sit on whole pixels, and each has a 1 px
/// dark shadow. The dots are light grey, one every 6 px on the text's baseline, and run from the name to the amount.
#[allow(clippy::too_many_arguments)]
pub fn stat_row(
    p: &Painter,
    x: f32,
    y: f32,
    icon: &Mono,
    name_x: f32,
    name: &str,
    name_colour: Color32,
    amount: &[(String, Color32)],
    right: f32,
) {
    let (x, y) = (x.round(), y.round());
    // The label never sits closer than `ICON_GAP` to the icon's box, whatever the caller passed.
    let name_x = name_x.max(x + ICON_BOX + ICON_GAP).round();
    let right = right.round();
    // The icon is drawn at 1 point a cell (14 points square).
    let icon_at = pos2(x, y + 3.0);
    let main = [name_colour.r(), name_colour.g(), name_colour.b()];
    crate::menu::sprite::draw_mono(p, icon, main, icon_at, 1.0);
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
    // The amount is a line of coloured runs, right-aligned, each with the same 1 px shadow. Its digits sit on a fixed
    // advance and share the name's middle line, so the column lines up from row to row.
    let width = crate::menu::look::digit_runs_width(p, amount, AMOUNT_SIZE);
    let amount_left = (right - width).round();
    let mid = name_rect.center().y.round();
    // The shadow is the same runs in a darker tone, one point down and right.
    let dark: Vec<(String, Color32)> = amount
        .iter()
        .map(|(t, c)| (t.clone(), shadow_of(*c)))
        .collect();
    crate::menu::look::paint_digit_runs(
        p,
        pos2(amount_left + 1.0, mid + 1.0),
        &dark,
        AMOUNT_SIZE,
        None,
    );
    crate::menu::look::paint_digit_runs(p, pos2(amount_left, mid), amount, AMOUNT_SIZE, None);
    let amount_rect = Rect::from_min_size(pos2(amount_left, y), vec2(width, ROW_H));
    // Chakra Petch sits its baseline about one point lower than Spectral did, so the dots ride 1 pt lower.
    let baseline = (y + LINE_SIZE * 0.85 + 1.0).round();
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

/// How far a timed tooltip has unrolled, from 0 to 1, eased out. `who` names the thing hovered: when it changes, the
/// reveal restarts from zero. `time` is the seconds the unroll takes. `forced` shows the tooltip whole at once, which
/// a capture needs because it has no pointer to hover with. `key` keeps the start time for one tooltip between frames.
pub fn timed_reveal(ctx: &Context, key: Id, who: u64, forced: bool, time: f32) -> f32 {
    let now = ctx.input(|i| i.time);
    let since = ctx.data_mut(|d| {
        let e = d.get_temp_mut_or_insert_with(key, || (who, now));
        if e.0 != who {
            *e = (who, now);
        }
        e.1
    });
    let k = if forced {
        1.0
    } else {
        ((now - since) as f32 / time).min(1.0)
    };
    if k < 1.0 {
        ctx.request_repaint();
    }
    motion::out_cubic(k)
}

/// The width of a pill: its text, the padding, and room for a sparkle on each side when it has them.
pub fn pill_width(p: &Painter, text: &str, stars: bool) -> f32 {
    let galley = p.layout_no_wrap(text.to_string(), body(PILL_SIZE), Color32::WHITE);
    galley.size().x + 18.0 + if stars { 2.0 * 14.0 } else { 0.0 }
}

/// Mixes a colour toward `target` by `t` (0 keeps `base`, 1 is `target`).
pub fn mix(base: [u8; 3], target: [u8; 3], t: f32) -> [u8; 3] {
    let m = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
    [
        m(base[0], target[0]),
        m(base[1], target[1]),
        m(base[2], target[2]),
    ]
}

/// A bevelled, shaded pill that fills its rectangle: the one pill every tooltip uses. A gloss lies on its top half,
/// a darker foot sits along its bottom, a light outline runs round the bevel, a base-colour line sits inside it, and
/// the label is drawn with a drop shadow. `base` is the rarity or kind colour, `ink_rgb` the label colour, `dark_rgb`
/// the fill.
pub fn pill(p: &Painter, r: Rect, text: &str, base: [u8; 3], ink_rgb: [u8; 3], dark_rgb: [u8; 3]) {
    let cut = 3.0;
    crate::menu::plate::fill_bevel(p, r, cut, crate::menu::plate::col(dark_rgb, 1.0));
    let top = Rect::from_min_max(r.min + vec2(2.0, 2.0), pos2(r.right() - 2.0, r.center().y));
    p.rect_filled(top, 0.0, Color32::from_white_alpha(22));
    let foot = Rect::from_min_max(
        pos2(r.left() + 2.0, r.bottom() - 4.0),
        r.max - vec2(2.0, 2.0),
    );
    p.rect_filled(foot, 0.0, Color32::from_black_alpha(46));
    let outline = mix(base, ink_rgb, 0.5);
    crate::menu::plate::stroke_bevel(p, r, cut, crate::menu::plate::col(outline, 1.0));
    crate::menu::plate::stroke_bevel(
        p,
        r.shrink(2.0),
        cut - 1.0,
        crate::menu::plate::col(base, 1.0),
    );
    let ink = crate::menu::plate::col(ink_rgb, 1.0);
    // A dark shadow one pixel down keeps the label readable on light fills.
    p.text(
        r.center() + vec2(0.0, 1.0),
        Align2::CENTER_CENTER,
        text,
        body(PILL_SIZE),
        Color32::from_black_alpha(200),
    );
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
    icon: Option<&Mono>,
    tint: Color32,
    title: &str,
    title_colour: Color32,
    right: Option<(&str, Color32)>,
) -> f32 {
    let size = HEAD_PX * icon.map_or(12, |i| i.len()) as f32;
    // With no icon the title starts at the left edge; with one, it sits beside the icon.
    let text_x = match icon {
        Some(icon) => {
            let icon_main = [tint.r(), tint.g(), tint.b()];
            sprite::draw_mono(
                p,
                icon,
                icon_main,
                pos2(x.round(), (y + 2.0).round()),
                HEAD_PX,
            );
            x + size + 8.0
        }
        None => x,
    };
    let cy = y + size * 0.5;
    p.text(
        pos2(text_x.round() + 1.0, cy + 1.0),
        Align2::LEFT_CENTER,
        title,
        display(HEAD_SIZE),
        shadow_of(title_colour),
    );
    p.text(
        pos2(text_x.round(), cy),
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
