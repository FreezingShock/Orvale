//! The chat: the lines in the bottom-left corner and the command box under them, drawn with egui over
//! the world. The rules are in `terrane_core::chat` and `terrane_core::command`; the keys and the
//! commands are in `app/chat_keys.rs`. This file only lays the chat out. The pieces (bevelled plates,
//! rows, the footer, the caret) are the plate style in `menu/plate.rs`, documented in `docs/game/`.
//!
//! Layout follows the mockup the team picked (A, Hearth Log): lines stack above the box, the box sits
//! on the bottom edge, and the suggestion list rises above the box.
use crate::hud;
use crate::menu::look::{body_font, display_font};
use crate::menu::plate::{self, col, Item};
use egui::{Align2, Color32, Context, Id, LayerId, Order, Pos2, Rect, Vec2};
use orvale_core::theme::{self, Rgb};
use std::cell::RefCell;
use std::rc::Rc;
use terrane_core::chat::{alpha, Kind, Line, Log, Typing};
use terrane_core::command::{self, Suggestion};

/// The chat's state, held by the app.
#[derive(Default)]
pub struct Chat {
    /// The box is open and takes the keys.
    pub open: bool,
    pub log: Log,
    pub typing: Typing,
    /// The suggestions for the line last asked about. Rebuilt only when the line changes.
    cache: RefCell<SuggestCache>,
}

#[derive(Default)]
struct SuggestCache {
    line: Option<String>,
    list: Rc<Vec<Suggestion>>,
}

impl Chat {
    /// The suggestions for the line being typed: every match, not only the rows on screen. Empty while the box
    /// is closed. The list is built once per change to the line, so each frame and each key reads the same copy.
    pub fn suggestions(&self) -> Rc<Vec<Suggestion>> {
        if !self.open {
            return Rc::default();
        }
        let mut cache = self.cache.borrow_mut();
        if cache.line.as_deref() != Some(self.typing.text.as_str()) {
            cache.list = Rc::new(command::suggest(
                &self.typing.text,
                orvale_core::commands::SPECS,
            ));
            cache.line = Some(self.typing.text.clone());
        }
        Rc::clone(&cache.list)
    }
}

/// Sizes of the tag and the message, in points.
const TAG_SIZE: f32 = 14.0;
const BODY_SIZE: f32 = 16.0;
/// Gap between the tag and the message.
/// Room a line gives its inline icon (14 points and a gap).
const ICON_W: f32 = 20.0;
const TAG_GAP: f32 = 7.0;
/// Cap height of the body face as a share of its size. Used to centre the plate on the letters.
const CAP_RATIO: f32 = 0.66;
/// Padding above the cap band and below the baseline, in points.
const PAD_Y: f32 = 5.0;
/// Opacity of a line's plate over the world, as a fade (0 to 1).
const PLATE_FADE: f32 = 0.72;

/// Lines shown at most, newest at the bottom.
const MAX_LINES: usize = 8;
/// Height of the command box.
const BOX_H: f32 = 44.0;
/// Gap from the screen edge to the box and the lines.
const EDGE: f32 = 24.0;
/// Gap between stacked pieces.
const GAP: f32 = 8.0;
/// Widest the box and its lines get, in points.
const MAX_WIDTH: f32 = 600.0;
/// Narrowest the box may be beside the hotbar. Where the screen leaves less room than this, the box sits above the bar.
const MIN_BESIDE: f32 = 300.0;
/// Clear space between the box and the hotbar, in points. The Pack's glass frame reaches 8 points past the bar.
const CLEAR: f32 = 12.0;

/// The width of the lines and the suggestions: the full chat width, however narrow the box is beside the hotbar.
fn stack_width(screen: Rect) -> f32 {
    (screen.width() - 2.0 * EDGE).clamp(160.0, MAX_WIDTH)
}

/// Top edge of the vitals row (health, stamina, armour) that sits above the hotbar, in points.
fn status_top(screen: Rect) -> f32 {
    hud::hotbar_rect(screen).top() - hud::health::GAP - hud::health::PANEL_H
}

/// Where the lines' stack may rest its foot. When a full-width line could reach into the vitals row's side (the
/// screen is too narrow to leave the room beside the hotbar), the whole stack stands on top of the row, so the
/// lines keep one steady edge and never overlap it. `foot` is the wanted foot.
fn line_foot(screen: Rect, foot: f32) -> f32 {
    let bar = hud::hotbar_rect(screen);
    let widest = (stack_width(screen) - 24.0).min(560.0) + 20.0;
    let top = status_top(screen) - GAP;
    if EDGE + widest > bar.left() - CLEAR && foot > top {
        top
    } else {
        foot
    }
}

/// Where the box rests. Beside the hotbar on the left when the screen has the room, so the two never share a point.
/// On a narrow window, above the hotbar instead.
fn rest_rect(screen: Rect) -> Rect {
    let bar = hud::hotbar_rect(screen);
    let room = bar.left() - CLEAR - EDGE;
    if room >= MIN_BESIDE {
        Rect::from_min_size(
            // Raised by the bar's lift, so its stack clears the hotbar's glass panel.
            Pos2::new(EDGE, screen.bottom() - EDGE - BOX_H - hud::BAR_LIFT),
            Vec2::new(room.min(MAX_WIDTH), BOX_H),
        )
    } else {
        Rect::from_min_size(
            // Above the vitals row, which sits between the box and the hotbar.
            Pos2::new(EDGE, status_top(screen) - CLEAR - BOX_H),
            Vec2::new(stack_width(screen), BOX_H),
        )
    }
}

/// Lines stop this far from the top of the screen, under the coordinate and frame-rate boxes.
const TOP_CLEAR: f32 = 64.0;

/// The colour of a line that points to a file: aqua, which no other chat line uses.
const LINK_COLOUR: Rgb = orvale_core::chat_palette::Chat::Aqua.rgb();

/// Draw the chat for this frame. `now` is the app's clock, the same one the lines were written on.
/// `instant` skips the open and close motion, so a capture shows the settled state.
/// Returns the link of a line that was clicked this frame (only while the box is open, when the pointer is free).
/// `keep_left` is how far right the lines may reach while something sits in the middle of the screen (a level card).
pub fn show(
    ctx: &Context,
    chat: &Chat,
    now: f32,
    instant: bool,
    keep_left: Option<f32>,
) -> Option<String> {
    let mut clicked = None;
    let target = chat.open;
    let secs = if instant {
        0.0
    } else if target {
        0.16
    } else {
        0.12
    };
    // Eased from 0 (closed) to 1 (open): ease-out, cubic.
    let t = ctx.animate_bool_with_time(Id::unique("chat-box"), target, secs);
    let e = 1.0 - (1.0 - t).powi(3);

    let screen = ctx.content_rect();
    let painter = ctx.layer_painter(LayerId::new(Order::Foreground, Id::unique("chat")));
    // The box rests beside the hotbar, never over it. It slides up into place as it opens.
    let rest = rest_rect(screen);
    // The lines and the suggestions stack above the box, and above the hotbar's row too, so they keep the full
    // width. A suggestion's label and hint share one row and need it.
    let width = stack_width(screen);
    let box_rect = rest.translate(Vec2::new(0.0, (1.0 - e) * GAP));

    let suggestions = chat.suggestions();
    let mut above = rest.top() - GAP;
    if !suggestions.is_empty() && e > 0.0 {
        let rows = suggestions.len().min(plate::LIST_ROWS);
        let h = rows as f32 * plate::ROW + plate::FOOTER;
        let panel = Rect::from_min_size(Pos2::new(EDGE, above - h), Vec2::new(width, h));
        draw_suggestions(&painter, panel, &suggestions, chat.typing.selected, e);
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
        let mut max_w = (width - 24.0).min(560.0);
        if let Some(edge) = keep_left.filter(|_| !chat.open) {
            max_w = max_w.min(edge - EDGE - 20.0).max(220.0);
        }
        // The tag and the message are two galleys, so each keeps its own font size. Both are placed by
        // their first baseline, so the small caps tag and the message sit on one line.
        let tag = painter.layout_no_wrap(
            tag_text(line.kind).to_string(),
            display_font(TAG_SIZE),
            Color32::WHITE,
        );
        // A System line may carry inline glyphs and pixel-font numbers (`orvale_core::chat_rich`). Each glyph is a
        // spacer run in the text; the glyph is drawn into the gap after the galley is laid out.
        let mut icons: Vec<(&'static orvale_core::glyphs::Glyph, Rgb)> = Vec::new();
        // The link of each drawn character, in order, so a click on a link span can be found afterwards.
        let mut char_links: Vec<Option<String>> = Vec::new();
        let body_text = line.text.as_str();
        let icon_w = 0.0;
        let text_w = (max_w - tag.size().x - TAG_GAP).max(120.0);
        let text = if line.kind == Kind::System {
            let mut job = egui::text::LayoutJob::default();
            job.wrap.max_width = text_w;
            use orvale_core::chat_rich::Piece;
            let pieces = orvale_core::chat_rich::pieces(body_text);
            let font_of = |pixel: bool| {
                if pixel {
                    crate::menu::look::number_font(BODY_SIZE)
                } else {
                    body_font(BODY_SIZE)
                }
            };
            let width_of = |t: &str, pixel: bool| {
                painter
                    .layout_no_wrap(t.to_string(), font_of(pixel), Color32::WHITE)
                    .size()
                    .x
            };
            let nbsp = width_of("\u{00A0}", false);
            // Pass 1: the natural width of each row's left and right halves, so every dotted row ends in one column.
            let mut rows: Vec<(f32, f32, bool)> = vec![(0.0, 0.0, false)];
            for piece in &pieces {
                let row = rows.last_mut().unwrap();
                match piece {
                    Piece::Fill => row.2 = true,
                    Piece::Icon(..) => {
                        if row.2 {
                            row.1 += ICON_W - 4.0 + nbsp
                        } else {
                            row.0 += ICON_W - 4.0 + nbsp
                        }
                    }
                    Piece::Text { text, pixel, .. } => {
                        for (i, part) in text.split('\n').enumerate() {
                            if i > 0 {
                                rows.push((0.0, 0.0, false));
                            }
                            let row = rows.last_mut().unwrap();
                            let w = width_of(part, *pixel);
                            if row.2 {
                                row.1 += w
                            } else {
                                row.0 += w
                            }
                        }
                    }
                }
            }
            let column = rows
                .iter()
                .filter(|r| r.2)
                .map(|r| r.0 + r.1)
                .fold(0.0_f32, f32::max)
                + 28.0;
            let mut row_no = 0usize;
            let mut left_so_far = 0.0_f32;
            for piece in pieces {
                match piece {
                    Piece::Fill => {
                        let (l, r, _) = rows[row_no];
                        let gap = (column - l - r).max(8.0);
                        let dot = width_of(".", false);
                        let n = (gap / (dot + 4.0)).floor().max(1.0);
                        let extra = gap / n - dot;
                        char_links.extend((0..n as usize).map(|_| None));
                        job.append(
                            &".".repeat(n as usize),
                            0.0,
                            egui::text::TextFormat {
                                font_id: body_font(BODY_SIZE),
                                color: col([110, 110, 128], a * 0.8),
                                extra_letter_spacing: extra,
                                line_height: Some(BODY_SIZE * 1.5),
                                ..Default::default()
                            },
                        );
                        let _ = left_so_far;
                    }
                    Piece::Icon(g, rgb) => {
                        icons.push((g, rgb));
                        char_links.push(None);
                        job.append(
                            "\u{00A0}",
                            ICON_W - 4.0,
                            egui::text::TextFormat {
                                font_id: body_font(BODY_SIZE),
                                color: Color32::TRANSPARENT,
                                line_height: Some(BODY_SIZE * 1.5),
                                ..Default::default()
                            },
                        );
                    }
                    Piece::Text {
                        text,
                        colour,
                        pixel,
                        rgb: tinted,
                        link,
                        ..
                    } => {
                        let linked = line.link.is_some() || link.is_some();
                        char_links
                            .extend(text.chars().filter(|c| *c != '\n').map(|_| link.clone()));
                        row_no += text.matches('\n').count();
                        let rgb = if linked {
                            LINK_COLOUR
                        } else {
                            tinted.unwrap_or_else(|| colour.map_or(theme::CREAM, |k| k.rgb()))
                        };
                        job.append(
                            &text,
                            0.0,
                            egui::text::TextFormat {
                                font_id: font_of(pixel),
                                color: col(rgb, a),
                                line_height: Some(BODY_SIZE * 1.5),
                                underline: if linked {
                                    egui::Stroke::new(1.0, col(LINK_COLOUR, a))
                                } else {
                                    egui::Stroke::NONE
                                },
                                ..Default::default()
                            },
                        );
                    }
                }
            }
            painter.layout_job(job)
        } else {
            painter.layout(
                line.text.clone(),
                body_font(BODY_SIZE),
                Color32::WHITE,
                text_w,
            )
        };
        // The plate is centred on the cap band of the message, not on the line box, so the padding above and
        // below the letters is the same. Descenders hang into the bottom padding.
        let cap = CAP_RATIO * BODY_SIZE;
        let first = baseline(&text);
        let last = last_baseline(&text);
        let top_rel = first - cap - PAD_Y;
        let bottom_rel = last + PAD_Y;
        let plate_h = bottom_rel - top_rel;
        let plate_w = 10.0 + tag.size().x + TAG_GAP + icon_w + text.size().x + 10.0;
        let foot = line_foot(screen, y);
        let plate_rect =
            Rect::from_min_size(Pos2::new(EDGE, foot - plate_h), Vec2::new(plate_w, plate_h));
        if plate_rect.top() < screen.top() + TOP_CLEAR {
            break;
        }
        plate::fill_bevel(
            &painter,
            plate_rect,
            plate::BEVEL_SMALL,
            col(theme::NIGHT, PLATE_FADE * a),
        );
        if line.kind == Kind::Error {
            painter.rect_filled(
                Rect::from_min_size(plate_rect.min, Vec2::new(plate::BAR, plate_rect.height())),
                0.0,
                col(theme::ROSE, a),
            );
        }
        if let (Some(link), true) = (&line.link, chat.open) {
            let hover = ctx.input(|i| i.pointer.hover_pos());
            if hover.is_some_and(|p| plate_rect.contains(p)) {
                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                if ctx.input(|i| i.pointer.primary_clicked()) {
                    clicked = Some(link.clone());
                }
            }
        }
        let text_pos = Pos2::new(
            plate_rect.left() + 10.0 + tag.size().x + TAG_GAP + icon_w,
            plate_rect.top() - top_rel,
        );
        let baseline_y = text_pos.y + first;
        let tag_pos = Pos2::new(plate_rect.left() + 10.0, baseline_y - baseline(&tag));
        painter.galley_with_override_text_color(tag_pos, tag, col(tag_color(line.kind), a));
        if char_links.iter().any(Option::is_some) && chat.open {
            let hover = ctx.input(|i| i.pointer.hover_pos());
            let glyphs = text.rows.iter().flat_map(|r| {
                let (top, bottom) = (r.rect().min.y, r.rect().max.y);
                r.glyphs.iter().map(move |g| (g, top, bottom))
            });
            for ((gl, top, bottom), link) in glyphs.zip(char_links.iter()) {
                let Some(link) = link else { continue };
                let rect = Rect::from_min_max(
                    Pos2::new(text_pos.x + gl.pos.x, text_pos.y + top),
                    Pos2::new(
                        text_pos.x + gl.pos.x + gl.advance_width,
                        text_pos.y + bottom,
                    ),
                );
                if hover.is_some_and(|p| rect.contains(p)) {
                    ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                    if ctx.input(|i| i.pointer.primary_clicked()) {
                        clicked = Some(link.clone());
                    }
                }
            }
        }
        if !icons.is_empty() {
            // The spacer characters, in order, mark where each glyph goes.
            let slots = text
                .rows
                .iter()
                .flat_map(|r| r.glyphs.iter().map(move |g| (g, r.rect().min.y)))
                .filter(|(g, _)| g.chr == '\u{00A0}');
            for ((gl, row_top), (glyph, rgb)) in slots.zip(icons.iter()) {
                let c = Pos2::new(
                    text_pos.x + gl.pos.x - ICON_W + 7.0 + 4.0,
                    text_pos.y + row_top + gl.pos.y - CAP_RATIO * BODY_SIZE / 2.0,
                );
                crate::menu::sprite::draw_mono_centred(&painter, &glyph[..], *rgb, c, 1.0);
            }
        }
        if line.kind == Kind::System {
            painter.galley(text_pos, text, Color32::WHITE);
        } else {
            painter.galley_with_override_text_color(text_pos, text, col(theme::CREAM, a));
        }
        y = plate_rect.top() - 4.0;
    }

    if e > 0.0 {
        draw_box(&painter, box_rect, &chat.typing, &suggestions, e);
    }
    clicked
}

/// The tag shown before a line, in Marcellus capitals.
fn tag_text(kind: Kind) -> &'static str {
    match kind {
        Kind::System => "SYSTEM",
        Kind::Command => "COMMAND",
        Kind::Error => "ERROR",
        Kind::Player => "YOU",
    }
}

fn tag_color(kind: Kind) -> Rgb {
    match kind {
        Kind::System => theme::GLOW,
        Kind::Command => theme::FAINT,
        Kind::Error => theme::CREAM,
        Kind::Player => theme::MUTED,
    }
}

/// Height from the top of a galley to the baseline of its first line, in points. egui places each glyph
/// on its baseline, so this is exact for the font it was laid out in.
fn baseline(g: &egui::Galley) -> f32 {
    g.rows
        .first()
        .and_then(|r| r.glyphs.first())
        .map_or(g.size().y, |gl| gl.pos.y)
}

/// Height from the top of a galley to the baseline of its last line.
fn last_baseline(g: &egui::Galley) -> f32 {
    g.rows
        .last()
        .and_then(|r| r.glyphs.first().map(|gl| r.rect().min.y + gl.pos.y))
        .map_or(g.size().y, |y| y)
}

/// The command box: the typed text, a caret, the autofill in faint text after it, and the Tab key badge.
fn draw_box(
    painter: &egui::Painter,
    rect: Rect,
    typing: &Typing,
    suggestions: &[Suggestion],
    e: f32,
) {
    plate::well(painter, rect, e);

    let mid_y = rect.center().y;
    let x0 = rect.left() + 14.0;
    let font = body_font(18.0);
    if typing.text.is_empty() {
        plate::text(
            painter,
            Pos2::new(x0, mid_y),
            Align2::LEFT_CENTER,
            "Say something, or type / for commands",
            font,
            theme::FAINT,
            e,
        );
        plate::caret(painter, Pos2::new(x0, mid_y), e);
        return;
    }
    let typed = plate::text(
        painter,
        Pos2::new(x0, mid_y),
        Align2::LEFT_CENTER,
        &typing.text,
        font.clone(),
        theme::CREAM,
        e,
    );
    let caret_x = typed.right() + 2.0;
    plate::caret(painter, Pos2::new(caret_x, mid_y), e);

    // Autofill: the selected suggestion, past what is typed, in faint text. Tab takes it.
    if let Some(sel) = suggestions.get(typing.selected.min(suggestions.len().saturating_sub(1))) {
        let typed_len = typing.text.len();
        let starts = sel
            .insert
            .get(..typed_len)
            .is_some_and(|p| p.eq_ignore_ascii_case(&typing.text));
        if starts {
            if let Some(rest) = sel.insert.get(typed_len..).filter(|r| !r.is_empty()) {
                plate::text(
                    painter,
                    Pos2::new(caret_x + 2.0, mid_y),
                    Align2::LEFT_CENTER,
                    rest,
                    font,
                    theme::STONE,
                    e,
                );
            }
        }
        // The Tab key badge, on the right, while a suggestion is there to take.
        plate::key_badge(painter, Pos2::new(rect.right() - 36.0, mid_y), "TAB", e);
    }
}

/// The suggestion list above the box: one row per visible suggestion, the chosen row in Haze with the gold bar,
/// a scroll bar when the list is longer than the window, then the key hints and the chosen row's place.
/// The list scrolls to keep the chosen row in view. Only the window's rows are laid out.
fn draw_suggestions(
    painter: &egui::Painter,
    rect: Rect,
    suggestions: &[Suggestion],
    selected: usize,
    e: f32,
) {
    let len = suggestions.len();
    let selected = selected.min(len - 1);
    let shown = len.min(plate::LIST_ROWS);
    let start = plate::window_start(selected, len, plate::LIST_ROWS);
    let items: Vec<Item> = suggestions[start..start + shown]
        .iter()
        .map(|s| Item {
            label: &s.label,
            // An item whose id is what the row already says needs no second copy of it.
            hint: if s.label.ends_with(&s.hint) {
                ""
            } else {
                &s.hint
            },
            accent: orvale_core::cheats::row_accent(&s.label),
        })
        .collect();

    plate::panel(painter, rect, e);
    plate::rows(painter, rect, &items, selected - start, e);
    plate::scrollbar(painter, rect, start, shown, len, e);
    let footer = Rect::from_min_size(
        Pos2::new(rect.left(), rect.top() + shown as f32 * plate::ROW),
        Vec2::new(rect.width(), plate::FOOTER),
    );
    let hints = format!(
        "Tab complete · ↑ ↓ choose · Enter run · Esc close · {} of {}",
        selected + 1,
        len
    );
    plate::footer(painter, footer, &hints, e);
}

#[cfg(test)]
mod bench {
    use super::*;
    use egui::{Pos2 as P, RawInput, Vec2 as V};
    use std::time::Instant;

    /// Window sizes in points, from small desktops to the logical sizes of Mac screens. Layout works in points,
    /// so a Retina Mac's screen is covered by its logical size (1440 x 900 is drawn with twice the pixels).
    const SIZES: [(f32, f32); 11] = [
        (960.0, 640.0),
        (1024.0, 768.0),
        (1280.0, 720.0),
        (1280.0, 800.0),
        (1366.0, 768.0),
        (1440.0, 900.0),
        (1470.0, 956.0),
        (1512.0, 982.0),
        (1728.0, 1117.0),
        (1920.0, 1080.0),
        (2560.0, 1440.0),
    ];

    fn screen(w: f32, h: f32) -> Rect {
        Rect::from_min_size(Pos2::new(0.0, 0.0), Vec2::new(w, h))
    }

    #[test]
    fn the_box_never_touches_the_hotbar_at_common_sizes() {
        for (w, h) in SIZES {
            let s = screen(w, h);
            let bar = hud::hotbar_rect(s);
            let rest = rest_rect(s);
            let beside = rest.right() <= bar.left() - CLEAR;
            let above = rest.bottom() <= bar.top() - CLEAR;
            assert!(
                beside || above,
                "{w}x{h}: the box {rest:?} comes within {CLEAR} points of the hotbar {bar:?}"
            );
            // The lines and suggestions stack above the box and end at or above the bar's top edge.
            assert!(
                rest.top() - GAP <= bar.top(),
                "{w}x{h}: the stack above the box reaches the hotbar"
            );
            assert!(
                rest.width() >= 160.0 && rest.bottom() <= s.bottom(),
                "{w}x{h}: the box {rest:?} is too small or off the screen"
            );
        }
    }

    #[test]
    fn lines_and_box_clear_the_vitals_row_at_common_sizes() {
        for (w, h) in SIZES {
            let s = screen(w, h);
            let top = status_top(s);
            let bar = hud::hotbar_rect(s);
            let rest = rest_rect(s);
            // The box is beside the hotbar or above the vitals row.
            assert!(
                rest.right() <= bar.left() - CLEAR || rest.bottom() <= top - CLEAR,
                "{w}x{h}: the box {rest:?} overlaps the vitals row"
            );
            // The stack lands clear of the row, or the screen leaves room beside the hotbar for the widest line.
            let foot = line_foot(s, rest.top() - GAP);
            let widest = (stack_width(s) - 24.0).min(560.0) + 20.0;
            assert!(
                EDGE + widest <= bar.left() - CLEAR || foot <= top - GAP + 0.01,
                "{w}x{h}: the lines at foot {foot} overlap the vitals row (top {top})"
            );
        }
    }

    #[test]
    fn a_wide_window_keeps_the_box_at_full_width_beside_the_hotbar() {
        let s = screen(1920.0, 1080.0);
        let rest = rest_rect(s);
        assert_eq!(rest.width(), MAX_WIDTH);
        assert!(rest.right() <= hud::hotbar_rect(s).left() - CLEAR);
    }

    #[test]
    fn a_mac_laptop_screen_gets_a_box_that_stops_short_of_slot_one() {
        // The 1440 x 900 case from the screenshot: the old 600 point box ran into slot 1.
        let s = screen(1440.0, 900.0);
        let rest = rest_rect(s);
        assert!(rest.width() < MAX_WIDTH);
        assert!(rest.right() <= hud::hotbar_rect(s).left() - CLEAR);
    }

    #[test]
    fn a_narrow_window_puts_the_box_above_the_hotbar() {
        let s = screen(960.0, 640.0);
        let rest = rest_rect(s);
        assert!(rest.bottom() <= hud::hotbar_rect(s).top() - CLEAR);
    }

    /// Headless draw cost of the chat: each frame runs through egui and is tessellated, as the window does.
    /// The clock moves on every frame so lines fade as they do in play. Prints the average per frame.
    /// Run: `cargo test --release -p terrane_app chat_draw_cost -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn chat_draw_cost() {
        let ctx = Context::default();
        crate::menu::look::apply(&ctx);
        let mut chat = Chat::default();
        let lines = [
            (
                Kind::System,
                "Welcome to the world. T chats, / starts a command.",
            ),
            (Kind::Command, "/seed 2026"),
            (Kind::System, "Seed set to 2026. Nearby chunks reload."),
            (Kind::System, "Teleported to 0 47 0."),
            (
                Kind::Error,
                "Unknown command /gamemod. Did you mean /gamemode?",
            ),
            (Kind::System, "Game mode set to Survival."),
            (Kind::Player, "anyone up for a walk to the mill?"),
            (Kind::System, "Game mode set to Creative."),
        ];
        for (i, (kind, text)) in lines.iter().enumerate() {
            chat.log.push(*kind, *text, i as f32);
        }
        let scenes: [(&str, bool, &str); 3] = [
            ("lines fading", false, ""),
            ("box open with suggestions", true, "/tp ~"),
            ("box open, the full item list", true, "/give "),
        ];
        for (name, open, typed) in scenes {
            chat.open = open;
            chat.typing.open(typed);
            let frames = 300;
            let (mut run, mut tess) = (0.0f64, 0.0f64);
            for f in 0..frames + 10 {
                let now = 6.0 + f as f32 * (1.0 / 60.0);
                let input = RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(P::ZERO, V::new(1280.0, 720.0))),
                    ..Default::default()
                };
                let t0 = Instant::now();
                let out = ctx.run_ui(input, |ui| {
                    show(ui.ctx(), &chat, now, true, None);
                });
                let t1 = Instant::now();
                let _ = ctx.tessellate(out.shapes, out.pixels_per_point);
                let t2 = Instant::now();
                if f >= 10 {
                    run += (t1 - t0).as_secs_f64();
                    tess += (t2 - t1).as_secs_f64();
                }
            }
            println!(
                "chat_draw_cost {name}: run {:.3} ms, tessellate {:.3} ms per frame",
                run * 1000.0 / frames as f64,
                tess * 1000.0 / frames as f64
            );
        }
    }
}
