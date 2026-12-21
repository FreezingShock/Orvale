//! The plate style: the game's second menu style, next to the Options glass. Sharp bevelled corners, serif
//! type (Marcellus for names and tags, Spectral for text), a lined border inside each panel, and a gold bar
//! on the chosen row. The chat and its command list are built from these pieces; other UI adopts them the
//! same way. The rules and an example are in `docs/game/PLATE_STYLE.md`.
//!
//! Every draw function takes `fade` from 0 (invisible) to 1 (full), so a piece that is leaving can fade
//! with the rest of its group. Text is laid out in white and tinted when it is drawn, so a fade does not
//! lay the text out again: egui's galley cache keys on the colour, and a fade would miss it every frame.
use super::look::{body_font, chamfer_points, display_font};
use egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Shape, Stroke, Vec2};
use orvale_core::theme::{self, Rgb};

/// The palette, re-exported for the map and other plate users.
pub use orvale_core::theme as palette;

/// Bevel of a small piece: the command box and the key badge, in points.
pub const BEVEL_SMALL: f32 = 4.0;
/// Bevel of a panel: a list or a menu, in points.
pub const BEVEL: f32 = 6.0;
/// Height of one row in a list, in points.
pub const ROW: f32 = 40.0;
/// Height of the hint footer under a list, in points.
pub const FOOTER: f32 = 32.0;
/// Gap from a row's edge to its text, in points.
pub const INSET: f32 = 16.0;
/// Width of the gold bar on the chosen row, in points.
pub const BAR: f32 = 3.0;
/// How far the lined border sits inside a panel's edge, in points.
pub const LINE_INSET: f32 = 4.0;
/// The most rows a list shows at once. Longer lists scroll to keep the chosen row in view, and a bar
/// on the right shows where the window sits.
pub const LIST_ROWS: usize = 8;
/// Width of a list's scroll bar, in points, and the gap between it and the rows.
pub const SCROLL_W: f32 = 4.0;
pub const SCROLL_GAP: f32 = 4.0;

/// One row of a list: the label on the left, a short hint on the right.
#[derive(Clone, Copy, Debug)]
pub struct Item<'a> {
    pub label: &'a str,
    pub hint: &'a str,
    /// An inline icon and colour for the label's last word: the label's first part, then the icon, then that word in
    /// the colour. Chat suggestions use it for attributes and skills.
    pub accent: Option<(&'static orvale_core::glyphs::Glyph, Rgb)>,
}

/// An Orvale colour at `fade` (0 to 1).
pub fn col(c: Rgb, fade: f32) -> Color32 {
    let a = (fade.clamp(0.0, 1.0) * 255.0).round() as u8;
    Color32::from_rgba_unmultiplied(c[0], c[1], c[2], a)
}

/// A bevelled rectangle, filled.
pub fn fill_bevel(painter: &Painter, rect: Rect, cut: f32, fill: Color32) {
    painter.add(Shape::convex_polygon(
        chamfer_points(rect, cut),
        fill,
        Stroke::NONE,
    ));
}

/// The tooltip plate, shared by every tooltip: the shrine (button) tooltip, and every item tooltip (hotbar, Pack,
/// creative menu, Collections, Recipe Book and dropped-item hovers). A sharp chamfered panel with a drop shade,
/// a 1 point outline and a lined border inside it. `outline` and `inner` carry the accent: a rarity tier for an
/// item, the skill for a shrine. `fade` fades the whole plate.
pub fn tooltip_plate(painter: &Painter, r: Rect, fade: f32, outline: Rgb, inner: Rgb) {
    let c = BEVEL;
    super::look::chamfer_fill(
        painter,
        r.translate(Vec2::new(0.0, 3.0)),
        c,
        super::look::alpha(theme::SHADE, 0.5 * fade),
    );
    super::look::chamfer_fill(painter, r, c, super::look::alpha(theme::NIGHT, 0.94 * fade));
    super::look::chamfer_line(
        painter,
        r,
        c,
        Stroke::new(1.0_f32, super::look::alpha(outline, 0.8 * fade)),
    );
    super::look::chamfer_line(
        painter,
        r.shrink(4.0),
        c - 2.0,
        Stroke::new(1.0_f32, super::look::alpha(inner, 0.45 * fade)),
    );
}

/// A small solid diamond centred on `at`, `r` from its centre to each point. The Orvale ornament for a
/// marked row or tip, in place of a one-sided bar.
pub fn diamond(painter: &Painter, at: Pos2, r: f32, color: Color32) {
    painter.add(Shape::convex_polygon(
        vec![
            Pos2::new(at.x, at.y - r),
            Pos2::new(at.x + r, at.y),
            Pos2::new(at.x, at.y + r),
            Pos2::new(at.x - r, at.y),
        ],
        color,
        Stroke::NONE,
    ));
}

/// A soft glow of `rgb` round a bevelled frame, `strength` 0 to 1. Draw it under the plate. Shared by the
/// popup toasts and the milestone cards.
pub fn glow(painter: &Painter, r: Rect, rgb: Rgb, strength: f32) {
    for (grow, a) in [(2.0_f32, 1.0_f32), (4.0, 0.55), (7.0, 0.25)] {
        super::look::chamfer_line(
            painter,
            r.expand(grow),
            BEVEL + grow,
            Stroke::new(2.0_f32, super::look::alpha(rgb, strength * a)),
        );
    }
}

/// Diamonds where a frame's four edges meet their middles, in `rgb`. Draw them over the plate.
pub fn studs(painter: &Painter, r: Rect, rgb: Rgb, fade: f32) {
    for at in [r.center_top(), r.center_bottom()] {
        diamond(painter, at, 5.0, col(theme::NIGHT, fade));
        diamond(painter, at, 3.5, col(rgb, fade));
    }
    for at in [r.left_center(), r.right_center()] {
        diamond(painter, at, 4.0, col(rgb, fade));
    }
}

/// A light that crosses `r` once as `k` runs from 0 to 1. Pass a painter clipped to `r`.
pub fn sweep(painter: &Painter, r: Rect, k: f32, strength: f32) {
    if k <= 0.0 || k >= 1.0 {
        return;
    }
    let sx = r.left() - 40.0 + (r.width() + 80.0) * k;
    for (dx, a) in [(0.0_f32, 1.0_f32), (9.0, 0.5), (-9.0, 0.5)] {
        painter.line_segment(
            [
                Pos2::new(sx + dx + 14.0, r.top()),
                Pos2::new(sx + dx - 14.0, r.bottom()),
            ],
            Stroke::new(9.0_f32, super::look::alpha([255, 255, 255], strength * a)),
        );
    }
}

/// The outline of a bevelled rectangle, one point wide.
pub fn stroke_bevel(painter: &Painter, rect: Rect, cut: f32, color: Color32) {
    painter.add(Shape::closed_line(
        chamfer_points(rect, cut),
        Stroke::new(1.0_f32, color),
    ));
}

/// A panel: a filled bevelled plate, its outline, and the lined border inside it.
pub fn panel(painter: &Painter, rect: Rect, fade: f32) {
    fill_bevel(painter, rect, BEVEL, col(theme::PANEL, fade));
    stroke_bevel(painter, rect, BEVEL, col(theme::STROKE, fade));
    painter.rect_stroke(
        rect.shrink(LINE_INSET),
        0.0,
        Stroke::new(1.0_f32, col(theme::RULE, fade)),
        egui::StrokeKind::Inside,
    );
}

/// A well: a sunk field such as the command box. Carved shade with an outline, and no lined border.
pub fn well(painter: &Painter, rect: Rect, fade: f32) {
    fill_bevel(painter, rect, BEVEL_SMALL, col(theme::SHADE, fade * 0.96));
    stroke_bevel(painter, rect, BEVEL_SMALL, col(theme::STROKE, fade));
}

/// The first row a list shows, so that row `selected` is in view. Lists longer than `visible` scroll.
pub fn window_start(selected: usize, len: usize, visible: usize) -> usize {
    let rows = len.min(visible);
    if rows == 0 || selected < rows {
        0
    } else {
        (selected + 1 - rows).min(len - rows)
    }
}

/// The rows of a list, from the top of `rect`. The chosen row (`selected`, an index into `items`) is
/// filled in Haze and marked with the gold bar. Pass only the visible window (`window_start` gives its
/// first row), so only those rows are laid out and drawn.
pub fn rows(painter: &Painter, rect: Rect, items: &[Item], selected: usize, fade: f32) {
    for (i, item) in items.iter().enumerate() {
        let row = Rect::from_min_size(
            Pos2::new(rect.left(), rect.top() + i as f32 * ROW),
            Vec2::new(rect.width(), ROW),
        );
        let chosen = selected == i;
        if chosen {
            painter.rect_filled(row, 0.0, col(theme::HAZE, fade));
            painter.rect_filled(
                Rect::from_min_size(row.min, Vec2::new(BAR, ROW)),
                0.0,
                col(theme::EMBER, fade),
            );
        }
        let label_color = if chosen { theme::CREAM } else { theme::MUTED };
        let at = Pos2::new(row.left() + INSET, row.center().y);
        match item.accent {
            Some((glyph, rgb)) => {
                // Prefix, a 14 point icon, then the name in its colour.
                let split = item.label.rfind(' ').map_or(0, |i| i + 1);
                let (prefix, name) = item.label.split_at(split);
                let font = body_font(18.0);
                let w = painter
                    .layout_no_wrap(prefix.to_string(), font.clone(), Color32::WHITE)
                    .size()
                    .x;
                text(
                    painter,
                    at,
                    Align2::LEFT_CENTER,
                    prefix,
                    font.clone(),
                    label_color,
                    fade,
                );
                let icon_c = Pos2::new(at.x + w + 7.0, at.y);
                crate::menu::sprite::draw_mono_centred(painter, glyph, rgb, icon_c, 1.0);
                text(
                    painter,
                    Pos2::new(at.x + w + 18.0, at.y),
                    Align2::LEFT_CENTER,
                    name,
                    font,
                    rgb,
                    fade,
                );
            }
            None => {
                text(
                    painter,
                    at,
                    Align2::LEFT_CENTER,
                    item.label,
                    body_font(18.0),
                    label_color,
                    fade,
                );
            }
        }
        text(
            painter,
            Pos2::new(row.right() - INSET, row.center().y),
            Align2::RIGHT_CENTER,
            item.hint,
            body_font(15.0),
            theme::FAINT,
            fade,
        );
    }
}

/// A thin scroll bar on the right of a list of `len` rows, showing rows `start..start + visible`.
/// Draws nothing when the whole list fits. `rect` is the list's rows, not its footer.
pub fn scrollbar(
    painter: &Painter,
    rect: Rect,
    start: usize,
    visible: usize,
    len: usize,
    fade: f32,
) {
    if len <= visible || visible == 0 {
        return;
    }
    let track = Rect::from_min_size(
        Pos2::new(rect.right() - SCROLL_GAP - SCROLL_W, rect.top() + 2.0),
        Vec2::new(SCROLL_W, visible as f32 * ROW - 4.0),
    );
    painter.rect_filled(track, 0.0, col(theme::RULE, fade));
    let thumb_h = (track.height() * visible as f32 / len as f32).max(12.0);
    let travel = track.height() - thumb_h;
    let max_start = (len - visible) as f32;
    let y = track.top() + travel * start as f32 / max_start;
    let thumb = Rect::from_min_size(Pos2::new(track.left(), y), Vec2::new(SCROLL_W, thumb_h));
    painter.rect_filled(thumb, 0.0, col(theme::EMBER, fade));
}

/// The footer under a list: a rule across the top of `rect`, then the key hints.
pub fn footer(painter: &Painter, rect: Rect, hints: &str, fade: f32) {
    painter.line_segment(
        [
            Pos2::new(rect.left() + 12.0, rect.top()),
            Pos2::new(rect.right() - 12.0, rect.top()),
        ],
        Stroke::new(1.0_f32, col(theme::RULE, fade)),
    );
    text(
        painter,
        Pos2::new(rect.left() + INSET, rect.center().y),
        Align2::LEFT_CENTER,
        hints,
        body_font(14.0),
        theme::FAINT,
        fade,
    );
}

/// The width of one line of text in `font`, so a piece can be sized to its words before it is drawn.
pub fn measure(painter: &Painter, text: &str, font: FontId) -> f32 {
    painter
        .layout_no_wrap(text.to_owned(), font, Color32::WHITE)
        .size()
        .x
}

/// The small key badge, such as TAB: a bevelled outline with a label in Marcellus.
pub fn key_badge(painter: &Painter, center: Pos2, label: &str, fade: f32) {
    let rect = Rect::from_center_size(center, Vec2::new(44.0, 24.0));
    stroke_bevel(painter, rect, BEVEL_SMALL, col(theme::STROKE, fade));
    text(
        painter,
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        display_font(14.0),
        theme::CREAM,
        fade,
    );
}

/// A key cap for a HUD button: a solid dark pill with an ember edge, a short gradient, a shadow step and the key in
/// gold, so the letter reads on any scene (the bare `key_badge` outline lets the world show through). It is 22 points
/// tall and as wide as the label needs, at least 26 (38 for a word such as Esc). Centred on `center`.
pub fn key_cap(painter: &Painter, center: Pos2, label: &str, fade: f32) {
    key_cap_max(painter, center, label, fade, f32::INFINITY);
}

/// A key cap that never grows wider than `max_w`: a long label ("Space", "Ctrl") shrinks its type to fit, so a
/// row of caps under evenly spaced buttons cannot run into each other.
pub fn key_cap_max(painter: &Painter, center: Pos2, label: &str, fade: f32, max_w: f32) {
    let mut font = display_font(14.0);
    let mut min_w: f32 = if label.chars().count() > 1 {
        38.0
    } else {
        26.0
    };
    min_w = min_w.min(max_w);
    let mut w = (measure(painter, label, font.clone()) + 14.0).max(min_w);
    if w > max_w {
        let size = (14.0 * (max_w - 14.0) / (w - 14.0)).clamp(8.0, 14.0);
        font = display_font(size);
        w = (measure(painter, label, font.clone()) + 14.0)
            .max(min_w)
            .min(max_w);
    }
    let rect = Rect::from_center_size(center, Vec2::new(w, 22.0));
    fill_bevel(
        painter,
        rect.translate(Vec2::new(0.0, 3.0)),
        BEVEL_SMALL,
        col(theme::SHADE, 0.95 * fade),
    );
    fill_bevel(painter, rect, BEVEL_SMALL, col(theme::EMBER, fade));
    let body = rect.shrink(1.0);
    let (top, bottom) = ([0x4A, 0x4F, 0x72], theme::PANEL);
    let bands = 6;
    for i in 0..bands {
        let a = i as f32 / bands as f32;
        let band = Rect::from_min_max(
            Pos2::new(body.left(), body.top() + body.height() * a),
            Pos2::new(
                body.right(),
                body.top() + body.height() * (i + 1) as f32 / bands as f32 + 0.5,
            ),
        );
        let clip = painter.with_clip_rect(band.intersect(painter.clip_rect()));
        let mix = |k: usize| (top[k] as f32 + (bottom[k] as f32 - top[k] as f32) * a) as u8;
        fill_bevel(
            &clip,
            body,
            BEVEL_SMALL - 1.0,
            col([mix(0), mix(1), mix(2)], fade),
        );
    }
    text(
        painter,
        rect.center() + Vec2::new(0.0, 1.0),
        Align2::CENTER_CENTER,
        label,
        font,
        theme::GLOW,
        fade,
    );
}

/// The text caret: a two by twenty point Ember bar. It does not blink, so it never flashes.
pub fn caret(painter: &Painter, at: Pos2, fade: f32) {
    painter.rect_filled(
        Rect::from_min_size(Pos2::new(at.x, at.y - 10.0), Vec2::new(2.0, 20.0)),
        0.0,
        col(theme::EMBER, fade),
    );
}

/// One line of text in a colour at a fade, anchored at `at`. Laid out in white and tinted on draw, so the
/// galley is reused while the colour changes. Returns the rectangle the text covers.
pub fn text(
    painter: &Painter,
    at: Pos2,
    anchor: Align2,
    text: &str,
    font: FontId,
    color: Rgb,
    fade: f32,
) -> Rect {
    let galley = painter.layout_no_wrap(text.to_owned(), font, Color32::WHITE);
    let rect = anchor.anchor_size(at, galley.size());
    painter.galley_with_override_text_color(rect.min, galley, col(color, fade));
    rect
}
