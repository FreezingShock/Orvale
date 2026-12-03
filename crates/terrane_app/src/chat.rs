//! The chat: the lines in the bottom-left corner and the command box under them, drawn with egui over
//! the world. The rules are in `terrane_core::chat` and `terrane_core::command`; the keys and the
//! commands are in `app/chat_keys.rs`. This file only draws what they hold.
//!
//! Layout follows the mockup the team picked (A, Hearth Log): lines stack above the box, the box sits
//! on the bottom edge, and the suggestion list rises above the box.
use egui::text::{LayoutJob, TextFormat};
use egui::{
    Align2, Color32, Context, FontFamily, FontId, Id, LayerId, Order, Pos2, Rect, Shape, Stroke,
    Vec2,
};
use orvale::theme::{self, Rgb};
use terrane_core::chat::{alpha, Kind, Line, Log, Typing};
use terrane_core::command::{self, Suggestion};

/// Marcellus at `size`: the display face of the look. The same family the menus use.
fn display_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("display".into()))
}

/// Spectral at `size`: the body face of the look.
fn body_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

/// The carved shade behind text fields in the stat-loop design. Not in `theme.rs` yet, so it lives here.
const SHADE: Rgb = [0x16, 0x1A, 0x2C];

/// The chat's state, held by the app.
#[derive(Default)]
pub struct Chat {
    /// The box is open and takes the keys.
    pub open: bool,
    pub log: Log,
    pub typing: Typing,
}

/// Lines shown at most, newest at the bottom.
const MAX_LINES: usize = 8;
/// Height of one suggestion row, in points.
const ROW: f32 = 40.0;
/// Height of the key hints under the suggestions.
const FOOTER: f32 = 32.0;
/// Height of the command box.
const BOX_H: f32 = 44.0;
/// Gap from the screen edge to the box and the lines.
const EDGE: f32 = 24.0;
/// Gap between stacked pieces.
const GAP: f32 = 8.0;
/// The most suggestion rows at once. The list scrolls to keep the highlighted row in view.
const MAX_ROWS: usize = 6;

/// Draw the chat for this frame. `now` is the app's clock, the same one the lines were written on.
/// `instant` skips the open and close motion, so a capture shows the settled state.
pub fn show(ctx: &Context, chat: &Chat, now: f32, instant: bool) {
    let target = chat.open;
    let secs = if instant {
        0.0
    } else if target {
        0.16
    } else {
        0.12
    };
    // Eased from 0 (closed) to 1 (open): ease-out, cubic.
    let t = ctx.animate_bool_with_time(Id::new("chat-box"), target, secs);
    let e = 1.0 - (1.0 - t).powi(3);

    let screen = ctx.screen_rect();
    let painter = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("chat")));
    let width = (screen.width() - 2.0 * EDGE).clamp(160.0, 600.0);
    // The box rests on the bottom edge. It slides up into place as it opens.
    let rest = Rect::from_min_size(
        Pos2::new(EDGE, screen.bottom() - EDGE - BOX_H),
        Vec2::new(width, BOX_H),
    );
    let box_rect = rest.translate(Vec2::new(0.0, (1.0 - e) * GAP));

    let suggestions = if chat.open {
        command::suggest(&chat.typing.text, orvale::commands::SPECS)
    } else {
        Vec::new()
    };
    let mut above = rest.top() - GAP;
    if !suggestions.is_empty() && e > 0.0 {
        let rows = suggestions.len().min(MAX_ROWS);
        let h = rows as f32 * ROW + FOOTER;
        let panel = Rect::from_min_size(Pos2::new(EDGE, above - h), Vec2::new(width, h));
        let selected = chat.typing.selected.min(suggestions.len() - 1);
        draw_suggestions(&painter, panel, &suggestions, selected, e);
        above = panel.top() - GAP;
    }

    // The lines, newest at the bottom. While the box is open every line stays readable, as in Minecraft;
    // otherwise each one fades in, holds and fades out (see `terrane_core::chat::alpha`).
    let mut y = above;
    let lines: Vec<&Line> = chat.log.recent(MAX_LINES).collect();
    for line in lines.iter().rev() {
        let a = if chat.open { 1.0 } else { alpha(now - line.at) };
        if a <= 0.0 {
            continue;
        }
        let max_w = (width - 24.0).min(560.0);
        let galley = painter.layout_job(line_job(line, max_w, a));
        let size = galley.size();
        let rect = Rect::from_min_size(
            Pos2::new(EDGE, y - size.y - 8.0),
            Vec2::new(size.x + 20.0, size.y + 8.0),
        );
        if rect.top() < screen.top() + EDGE {
            break;
        }
        fill_chamfer(&painter, rect, 4.0, rgba(theme::NIGHT, 184.0 * a));
        if line.kind == Kind::Error {
            painter.rect_filled(
                Rect::from_min_size(rect.min, Vec2::new(3.0, rect.height())),
                0.0,
                rgba(theme::ROSE, 255.0 * a),
            );
        }
        painter.galley(rect.min + Vec2::new(10.0, 4.0), galley, Color32::WHITE);
        y = rect.top() - 4.0;
    }

    if e > 0.0 {
        draw_box(&painter, box_rect, &chat.typing, &suggestions, e);
    }
}

/// One line as text: its tag in Marcellus capitals, then the words in Spectral.
fn line_job(line: &Line, max_w: f32, a: f32) -> LayoutJob {
    let (tag, tag_color) = match line.kind {
        Kind::System => ("SYSTEM ", theme::GLOW),
        Kind::Command => ("COMMAND ", theme::FAINT),
        Kind::Error => ("ERROR ", theme::CREAM),
        Kind::Player => ("YOU ", theme::MUTED),
    };
    let mut job = LayoutJob::default();
    job.wrap.max_width = max_w;
    job.append(
        tag,
        0.0,
        TextFormat {
            font_id: display_font(14.0),
            color: rgba(tag_color, 255.0 * a),
            ..Default::default()
        },
    );
    job.append(
        &line.text,
        0.0,
        TextFormat {
            font_id: body_font(16.0),
            color: rgba(theme::CREAM, 255.0 * a),
            ..Default::default()
        },
    );
    job
}

/// The command box: the typed text, a caret, the autofill in faint text after it, and the Tab key badge.
fn draw_box(
    painter: &egui::Painter,
    rect: Rect,
    typing: &Typing,
    suggestions: &[Suggestion],
    e: f32,
) {
    fill_chamfer(painter, rect, 4.0, rgba(SHADE, 245.0 * e));
    stroke_chamfer(painter, rect, 4.0, rgba(theme::STROKE, 255.0 * e));

    let font = body_font(18.0);
    let mid_y = rect.center().y;
    let x0 = rect.left() + 14.0;
    if typing.text.is_empty() {
        painter.text(
            Pos2::new(x0, mid_y),
            Align2::LEFT_CENTER,
            "Say something, or type / for commands",
            font,
            rgba(theme::FAINT, 255.0 * e),
        );
        caret(painter, Pos2::new(x0, mid_y), e);
        return;
    }
    let typed = painter.text(
        Pos2::new(x0, mid_y),
        Align2::LEFT_CENTER,
        &typing.text,
        font.clone(),
        rgba(theme::CREAM, 255.0 * e),
    );
    let caret_x = typed.right() + 2.0;
    caret(painter, Pos2::new(caret_x, mid_y), e);

    // Autofill: the selected suggestion, past what is typed, in faint text. Tab takes it.
    if let Some(sel) = suggestions.get(typing.selected.min(suggestions.len().saturating_sub(1))) {
        let typed_len = typing.text.len();
        let starts = sel
            .insert
            .get(..typed_len)
            .is_some_and(|p| p.eq_ignore_ascii_case(&typing.text));
        if starts {
            if let Some(rest) = sel.insert.get(typed_len..).filter(|r| !r.is_empty()) {
                painter.text(
                    Pos2::new(caret_x + 2.0, mid_y),
                    Align2::LEFT_CENTER,
                    rest,
                    font,
                    rgba(theme::STONE, 255.0 * e),
                );
            }
        }
        // The Tab key badge, on the right, while a suggestion is there to take.
        let badge =
            Rect::from_center_size(Pos2::new(rect.right() - 36.0, mid_y), Vec2::new(44.0, 24.0));
        stroke_chamfer(painter, badge, 2.0, rgba(theme::STROKE, 255.0 * e));
        painter.text(
            badge.center(),
            Align2::CENTER_CENTER,
            "TAB",
            display_font(14.0),
            rgba(theme::CREAM, 255.0 * e),
        );
    }
}

/// The blinking-free caret: a 2 by 20 point Ember bar. It does not blink, so it never flashes.
fn caret(painter: &egui::Painter, at: Pos2, e: f32) {
    painter.rect_filled(
        Rect::from_min_size(Pos2::new(at.x, at.y - 10.0), Vec2::new(2.0, 20.0)),
        0.0,
        rgba(theme::EMBER, 255.0 * e),
    );
}

/// The suggestion list above the box: one row per suggestion, the highlighted row in Haze with an
/// Ember mark, then the key hints. Long lists scroll to keep the highlight in view.
fn draw_suggestions(
    painter: &egui::Painter,
    rect: Rect,
    suggestions: &[Suggestion],
    selected: usize,
    e: f32,
) {
    fill_chamfer(painter, rect, 6.0, rgba(theme::PANEL, 255.0 * e));
    stroke_chamfer(painter, rect, 6.0, rgba(theme::STROKE, 255.0 * e));
    painter.rect_stroke(
        rect.shrink(4.0),
        0.0,
        Stroke::new(1.0_f32, rgba(theme::RULE, 255.0 * e)),
        egui::StrokeKind::Inside,
    );

    let rows = suggestions.len().min(MAX_ROWS);
    let start = if selected >= rows {
        selected + 1 - rows
    } else {
        0
    };
    for (i, sug) in suggestions[start..start + rows].iter().enumerate() {
        let row = Rect::from_min_size(
            Pos2::new(rect.left(), rect.top() + i as f32 * ROW),
            Vec2::new(rect.width(), ROW),
        );
        let is_selected = start + i == selected;
        if is_selected {
            painter.rect_filled(row, 0.0, rgba(theme::HAZE, 255.0 * e));
            painter.rect_filled(
                Rect::from_min_size(row.min, Vec2::new(3.0, ROW)),
                0.0,
                rgba(theme::EMBER, 255.0 * e),
            );
        }
        let label_color = if is_selected {
            theme::CREAM
        } else {
            theme::MUTED
        };
        painter.text(
            Pos2::new(row.left() + 16.0, row.center().y),
            Align2::LEFT_CENTER,
            &sug.label,
            body_font(18.0),
            rgba(label_color, 255.0 * e),
        );
        painter.text(
            Pos2::new(row.right() - 14.0, row.center().y),
            Align2::RIGHT_CENTER,
            &sug.hint,
            body_font(15.0),
            rgba(theme::FAINT, 255.0 * e),
        );
    }

    let footer_top = rect.top() + rows as f32 * ROW;
    painter.line_segment(
        [
            Pos2::new(rect.left() + 12.0, footer_top),
            Pos2::new(rect.right() - 12.0, footer_top),
        ],
        Stroke::new(1.0_f32, rgba(theme::RULE, 255.0 * e)),
    );
    painter.text(
        Pos2::new(rect.left() + 16.0, footer_top + FOOTER / 2.0),
        Align2::LEFT_CENTER,
        "Tab complete · ↑ ↓ choose · Enter run · Esc close",
        body_font(14.0),
        rgba(theme::FAINT, 255.0 * e),
    );
}

/// The corners of a rectangle cut at 45 degrees, as the Orvale look's buttons and panels are.
fn chamfer_points(rect: Rect, cut: f32) -> Vec<Pos2> {
    let c = cut.min(rect.width() / 2.0).min(rect.height() / 2.0);
    vec![
        Pos2::new(rect.left() + c, rect.top()),
        Pos2::new(rect.right() - c, rect.top()),
        Pos2::new(rect.right(), rect.top() + c),
        Pos2::new(rect.right(), rect.bottom() - c),
        Pos2::new(rect.right() - c, rect.bottom()),
        Pos2::new(rect.left() + c, rect.bottom()),
        Pos2::new(rect.left(), rect.bottom() - c),
        Pos2::new(rect.left(), rect.top() + c),
    ]
}

fn fill_chamfer(painter: &egui::Painter, rect: Rect, cut: f32, fill: Color32) {
    painter.add(Shape::convex_polygon(
        chamfer_points(rect, cut),
        fill,
        Stroke::NONE,
    ));
}

fn stroke_chamfer(painter: &egui::Painter, rect: Rect, cut: f32, color: Color32) {
    painter.add(Shape::closed_line(
        chamfer_points(rect, cut),
        Stroke::new(1.0_f32, color),
    ));
}

/// An Orvale colour at `alpha` (0 to 255).
fn rgba(c: Rgb, alpha: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c[0], c[1], c[2], alpha.clamp(0.0, 255.0) as u8)
}
