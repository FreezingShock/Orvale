//! The hotbar's item tooltip: the plate, the header with its preview and rarity pills, the stat rows and the set
//! block. `hud::show_tip` and `hud::show_empty_tip` are the entry points. Moved out of `hud/mod.rs` as a pure move.

use super::*;

/// The tooltip's layout, in egui points: a sharp panel of this width, with these paddings, lines and tags.
const TIP_WIDTH: f32 = 264.0;
const TIP_PAD: f32 = 14.0;
const TIP_NAME_SIZE: f32 = 22.0;
const TIP_LINE_SIZE: f32 = crate::menu::tooltip::LINE_SIZE;
const TIP_LINE_H: f32 = 20.0;
/// A stat row: tall enough for its 2x icon (14 cells at 2 points, with the outline) and its text.
const STAT_ROW_H: f32 = crate::menu::tooltip::ROW_H;
/// The tooltip header: the preview square, the name's size, and the pills' height and text size.
const TIP_HEAD_ICON: f32 = 48.0;
/// The header labels' text size.
const PILL_TEXT: f32 = 13.0;
const TIP_HEAD_H: f32 = TIP_HEAD_ICON;
/// The set bonus label's column (centred "2 PIECES" / "4 PIECES") and the set labels' text size.
const SET_LABEL_COL: f32 = 76.0;
const TIP_SET_SIZE: f32 = 12.5;
const TIP_HEAD_NAME: f32 = 16.0;
const TIP_HEAD_CUT: f32 = 6.0;
/// How far the tooltip sits from the pointer.
const TIP_OFFSET: f32 = 18.0;

/// The tooltip for an empty gear slot: the slot's name, and a line saying nothing is worn there. It uses the same
/// plate and placement as `show_tip`, so a blank slot and an item read as one kind of hover.
pub fn show_empty_tip(ctx: &Context, name: &str, pointer: Pos2) {
    let height = TIP_PAD + TIP_NAME_SIZE + 8.0 + TIP_LINE_H + TIP_PAD;
    let at = follow_pos(
        ctx,
        Id::new("hud_tip_pos"),
        pointer,
        vec2(TIP_WIDTH, height),
        vec2(TIP_OFFSET, TIP_OFFSET),
    );
    let r = Rect::from_min_size(at, vec2(TIP_WIDTH, height));
    let p = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::new("hud_tip")));
    crate::menu::plate::tooltip_plate(&p, r, 1.0, theme::STROKE, theme::STROKE);
    let x = r.left() + TIP_PAD;
    let y = r.top() + TIP_PAD;
    p.text(
        pos2(x, y),
        Align2::LEFT_TOP,
        name,
        display(TIP_NAME_SIZE),
        colour(theme::MUTED),
    );
    p.text(
        pos2(x, y + TIP_NAME_SIZE + 8.0),
        Align2::LEFT_TOP,
        "Empty",
        body(TIP_LINE_SIZE),
        colour(theme::FAINT),
    );
}

/// Draws the tooltip for `stack` beside `pointer`, kept on the screen.
pub fn show_tip(ctx: &Context, stack: &Stack, pointer: Pos2, profile: Option<&Profile>) {
    let Some(c) = tip::content(stack) else { return };
    draw_tip(ctx, stack, &c, pointer, profile);
}

/// Draws the tooltip for `c`, the content of `stack`, beside `pointer`. The stack gives the header's rarity and kind.
pub(super) fn draw_tip(
    ctx: &Context,
    stack: &Stack,
    c: &orvale_core::gameplay::tip::Content,
    pointer: Pos2,
    profile: Option<&Profile>,
) {
    let rar = rarity::of(stack).colour();
    let screen = ctx.screen_rect();
    let p = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::new("hud_tip")));
    // The panel grows to hold the header row (the name, and the rarity and kind pills beside each other) and any
    // set row that runs wider than the standard width, so nothing spills past the plate's right edge.
    let width = tip_width(&p, stack, c);

    let stats_h = if c.stat_lines.is_empty() {
        0.0
    } else {
        8.0 + c.stat_lines.len() as f32 * STAT_ROW_H
    };
    let set_h = c.set.as_ref().map_or(0.0, |s| {
        10.0 + TIP_LINE_H + STAT_ROW_H * s.rows.len() as f32
    });
    let lines_h = stats_h + c.lines.len() as f32 * TIP_LINE_H + set_h;
    // The header's gap is only needed when lines follow it; a header-only tooltip ends at its pills, not below them.
    let head_gap = if lines_h > 0.0 { 10.0 } else { 0.0 };
    let height = TIP_PAD + TIP_HEAD_H + head_gap + lines_h + TIP_PAD;

    let mut at = pointer + vec2(TIP_OFFSET, TIP_OFFSET);
    if at.x + width > screen.right() {
        at.x = pointer.x - TIP_OFFSET - width;
    }
    if at.y + height > screen.bottom() {
        at.y = pointer.y - TIP_OFFSET - height;
    }
    let r = Rect::from_min_size(at, vec2(width, height));
    let stat_w = width - 2.0 * TIP_PAD;

    // The shared tooltip plate (the shrine tooltip's style), with the outline and inner border in the rarity colour.
    crate::menu::plate::tooltip_plate(&p, r, 1.0, rar, rar);
    crate::menu::plate::stroke_bevel(&p, r, crate::menu::plate::BEVEL, colour(rar));

    let x = r.left() + TIP_PAD;
    let mut y = r.top() + TIP_PAD;
    header(&p, x, y, stack, &c.name, rarity::of(stack));
    y += TIP_HEAD_H + if lines_h > 0.0 { 10.0 } else { 0.0 };
    if !c.stat_lines.is_empty() {
        p.line_segment(
            [pos2(x, y + 2.0), pos2(x + stat_w, y + 2.0)],
            Stroke::new(1.0_f32, colour(theme::RULE)),
        );
        y += 8.0;
    }
    // The stats section: one row per stat, its pixel icon, its name in its colour, a dotted leader, and the amount.
    for (stat, value) in &c.stat_lines {
        let info = stat.info();
        let parts: Vec<_> = c
            .stat_parts
            .iter()
            .filter(|part| part.stat == *stat)
            .collect();
        let amount = amount_segments(*stat, *value, &parts);
        stat_row(
            &p,
            x,
            y,
            stat.icon(),
            x + 32.0,
            info.name,
            colour(orvale_core::profile_page::tint(info.name)),
            &amount,
            x + stat_w,
        );
        y += STAT_ROW_H;
    }
    for line in &c.lines {
        p.text(
            pos2(x, y),
            Align2::LEFT_TOP,
            line,
            body(TIP_LINE_SIZE),
            colour(theme::MUTED),
        );
        y += TIP_LINE_H;
    }
    // The armour set's section: a rule, the set's name in its own colour, then each bonus row. The piece count is
    // gold on every set, and the attribute it raises shows in that attribute's colour, with its icon.
    if let Some(section) = &c.set {
        p.line_segment(
            [pos2(x, y + 3.0), pos2(x + stat_w, y + 3.0)],
            Stroke::new(1.0_f32, colour(theme::RULE)),
        );
        y += 10.0;
        p.text(
            pos2(x, y),
            Align2::LEFT_TOP,
            set_title(section, profile),
            body(TIP_SET_SIZE),
            colour(orvale_core::stats::set_colour(section.key)),
        );
        y += TIP_LINE_H;
        for row in section.rows {
            // The piece label is centred in a fixed column, so every bonus's icon and name line up under it.
            let label = format!("{} PIECES", row.pieces);
            p.text(
                pos2(x + SET_LABEL_COL / 2.0, y),
                Align2::CENTER_TOP,
                &label,
                body(TIP_SET_SIZE),
                colour(theme::GLOW),
            );
            let info = row.stat.info();
            let icon_x = x + SET_LABEL_COL + 4.0;
            let stat_colour = colour(orvale_core::profile_page::tint(info.name));
            let amount = vec![(
                orvale_core::stats::amount_text(row.stat, row.amount),
                stat_colour,
            )];
            stat_row(
                &p,
                icon_x,
                y,
                row.stat.icon(),
                icon_x + 32.0,
                info.name,
                stat_colour,
                &amount,
                x + stat_w,
            );
            y += STAT_ROW_H;
        }
    }
}

/// The tooltip header: a square preview on the left (its background a dark shade of the rarity colour, its border a
/// light shade), and the item's name beside it in the light shade. Under the name, the rarity pill (dark fill, light
/// ink and border, a sparkle on each side for Legendary) and a grey pill with the kind: sword, drill, chestplate.
fn header(p: &Painter, x: f32, y: f32, stack: &Stack, name: &str, rar: Rarity) {
    let base_rgb = rar.colour();
    let dark = mix(base_rgb, [0, 0, 0], 0.62);
    let light = mix(base_rgb, [255, 255, 255], 0.38);
    // The preview is a bevelled frame: a dark fill, a gloss on its top half, a rarity outline and an inner rarity
    // line that follows the bevel.
    let icon = Rect::from_min_size(pos2(x, y), vec2(TIP_HEAD_ICON, TIP_HEAD_ICON));
    crate::menu::plate::fill_bevel(p, icon, TIP_HEAD_CUT, colour(dark));
    let gloss = Rect::from_min_max(
        icon.min + vec2(3.0, 3.0),
        pos2(icon.right() - 3.0, icon.center().y),
    );
    p.rect_filled(gloss, 0.0, Color32::from_white_alpha(20));
    crate::menu::plate::stroke_bevel(p, icon, TIP_HEAD_CUT, colour(light));
    crate::menu::plate::stroke_bevel(p, icon.shrink(3.0), TIP_HEAD_CUT - 2.0, colour(base_rgb));
    crate::hud::model::paint_icon(p, icon.shrink(7.0), stack);

    let tx = x + TIP_HEAD_ICON + 10.0;
    p.text(
        pos2(tx, y - 1.0),
        Align2::LEFT_TOP,
        name,
        display(TIP_HEAD_NAME),
        colour(light),
    );
    // The pills sit under the title and run down to the preview's bottom edge, so the two labels and the preview read
    // as one block.
    let py = y + TIP_HEAD_NAME + 9.0;
    let pill_h = (y + TIP_HEAD_ICON) - py;
    let label = rar.name().to_uppercase();
    let stars = rar >= Rarity::Legendary;
    let rarity_w = header_pill_width(p, &label, stars);
    let rarity_rect = Rect::from_min_size(pos2(tx, py), vec2(rarity_w, pill_h));
    // Rarity ink is near-white with a dark drop shadow, so it stays legible on every rarity fill.
    let ink = mix(base_rgb, [255, 255, 255], 0.9);
    header_pill(p, rarity_rect, &label, base_rgb, ink, dark);
    if stars {
        sparkle(
            p,
            pos2(rarity_rect.left() + 8.0, rarity_rect.center().y),
            colour(light),
        );
        sparkle(
            p,
            pos2(rarity_rect.right() - 8.0, rarity_rect.center().y),
            colour(light),
        );
    }

    let kind = orvale_core::gameplay::kind::kind(stack);
    let kind_w = header_pill_width(p, kind, false);
    let kind_rect = Rect::from_min_size(pos2(rarity_rect.right() + 6.0, py), vec2(kind_w, pill_h));
    header_pill(
        p,
        kind_rect,
        kind,
        [44, 46, 58],
        [232, 234, 242],
        [58, 61, 76],
    );
}

/// The tooltip's width: the standard width, or wider when the header row or a set row needs more room. The header row
/// is the preview, the name, and the rarity and kind pills beside each other. A set row is its label column, its icon,
/// its name and its amount.
fn tip_width(p: &Painter, stack: &Stack, c: &orvale_core::gameplay::tip::Content) -> f32 {
    let rar = rarity::of(stack);
    let label = rar.name().to_uppercase();
    let stars = rar >= Rarity::Legendary;
    let kind = orvale_core::gameplay::kind::kind(stack);
    let name_w = p
        .layout_no_wrap(c.name.clone(), display(TIP_HEAD_NAME), Color32::WHITE)
        .size()
        .x;
    let pills_w = header_pill_width(p, &label, stars) + 6.0 + header_pill_width(p, kind, false);
    let head_w = TIP_PAD + TIP_HEAD_ICON + 10.0 + name_w.max(pills_w) + TIP_PAD;
    let mut need = head_w;
    // A stat row is its icon, its name, a short leader of dots, and its amount (the breakdown included).
    let text_w = |text: &str| {
        p.layout_no_wrap(text.to_string(), body(TIP_LINE_SIZE), Color32::WHITE)
            .size()
            .x
    };
    for (stat, value) in &c.stat_lines {
        let parts: Vec<_> = c
            .stat_parts
            .iter()
            .filter(|part| part.stat == *stat)
            .collect();
        let amount_w: f32 = amount_segments(*stat, *value, &parts)
            .iter()
            .map(|(text, _)| text_w(text))
            .sum();
        let row_w = TIP_PAD + 32.0 + text_w(stat.info().name) + 36.0 + amount_w + TIP_PAD;
        need = need.max(row_w);
    }
    if let Some(section) = &c.set {
        for row in section.rows {
            let amount = orvale_core::stats::amount_text(row.stat, row.amount);
            // The name, then at least a short leader of dots, then the amount: a row never runs into its value.
            let row_w = TIP_PAD
                + SET_LABEL_COL
                + 4.0
                + 32.0
                + text_w(row.stat.info().name)
                + 36.0
                + text_w(&amount)
                + TIP_PAD;
            need = need.max(row_w);
        }
    }
    need.max(TIP_WIDTH).ceil()
}

/// The width of a header label: its text at the label size, the padding, and room for a sparkle each side if starred.
fn header_pill_width(p: &Painter, text: &str, stars: bool) -> f32 {
    let galley = p.layout_no_wrap(text.to_string(), body(PILL_TEXT), Color32::WHITE);
    galley.size().x + 18.0 + if stars { 2.0 * 14.0 } else { 0.0 }
}

/// A header label: a bevelled, shaded pill that fills its rectangle. A gloss lies on its top half, a darker foot
/// sits along its bottom, a light outline runs round the bevel, a base-colour line sits inside it, and the label
/// is drawn with a drop shadow.
fn header_pill(p: &Painter, r: Rect, text: &str, base: Rgb, ink_rgb: Rgb, dark_rgb: Rgb) {
    let cut = 3.0;
    crate::menu::plate::fill_bevel(p, r, cut, colour(dark_rgb));
    let top = Rect::from_min_max(r.min + vec2(2.0, 2.0), pos2(r.right() - 2.0, r.center().y));
    p.rect_filled(top, 0.0, Color32::from_white_alpha(22));
    let foot = Rect::from_min_max(
        pos2(r.left() + 2.0, r.bottom() - 4.0),
        r.max - vec2(2.0, 2.0),
    );
    p.rect_filled(foot, 0.0, Color32::from_black_alpha(46));
    let outline = mix(base, ink_rgb, 0.5);
    crate::menu::plate::stroke_bevel(p, r, cut, colour(outline));
    crate::menu::plate::stroke_bevel(p, r.shrink(2.0), cut - 1.0, colour(base));
    let ink = colour(ink_rgb);
    // A dark shadow one pixel down keeps the label readable on light fills.
    p.text(
        r.center() + vec2(0.0, 1.0),
        Align2::CENTER_CENTER,
        text,
        body(PILL_TEXT),
        Color32::from_black_alpha(200),
    );
    p.text(
        r.center(),
        Align2::CENTER_CENTER,
        text,
        body(PILL_TEXT),
        ink,
    );
}

/// Mixes a colour toward `target` by `t` (0 keeps `base`, 1 is `target`).
fn mix(base: Rgb, target: Rgb, t: f32) -> Rgb {
    let m = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
    [
        m(base[0], target[0]),
        m(base[1], target[1]),
        m(base[2], target[2]),
    ]
}
