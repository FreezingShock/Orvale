//! The Quests page (20 Dec 2026): an FTB-Quests-style board in three layers.
//!
//! - **Chapter list (left):** the Journal first, then one chapter per giver (Hearth, Woods, Smithy, Fields, Shore, Garden,
//!   Festival), each with its done count and a thin bar.
//! - **Canvas (right):** the Journal lists what is pinned and what is open, with a goal bar on each row and a wheel to
//!   scroll. A chapter shows its quests as a map: boxes joined by lines in the order they unlock, edged in the state's
//!   colour (open yellow, done green, locked red) with a flag on a pinned one. Chips filter by All, Open or Done.
//! - **Quest window:** a click opens a window over the board: who asks, what they say, each goal with a bar, the reward,
//!   what it waits on (a click jumps to that quest), and a Track button that pins it to the sidebar (three at most).
//!
//! The quests and their progress are `orvale_core::hub::quests`, read from the profile each frame. A goal is a lifetime
//! Collections count or a skill level, so nothing is handed in. Only the pins are saved (`qtrack` lines).

use super::viewer::chip;
use super::*;
use orvale_core::chat_palette::Chat;
use orvale_core::hub::quests::{self, Line, Node, QuestView, State, LINES, MAX_TRACKED};

/// The chapter list: row height, gap and width.
const RAIL_W: f32 = 124.0;
const ROW_H: f32 = 23.0;
const ROW_GAP: f32 = 2.0;
const GAP_X: f32 = 10.0;
/// A quest box on a chapter's map, and the most pitch between boxes.
const NODE: f32 = 34.0;
const PITCH_X: f32 = 96.0;
const PITCH_Y: f32 = 42.0;
/// A Journal row.
const JROW_H: f32 = 29.0;
const JROW_GAP: f32 = 3.0;
/// The quest window.
const WIN_W: f32 = 340.0;
const PAD: f32 = 10.0;
const GOAL_H: f32 = 21.0;
/// Tooltip indices: the boxes and Journal rows, then the chapters.
const QUEST_TIP: usize = 300;
const CHAPTER_TIP: usize = 400;

/// The filter chips' choices, kept in `book.quest_filter`.
const FILTERS: [&str; 3] = ["All", "Open", "Done"];

/// Whether a quest passes the page's filter (0 All, 1 Open, 2 Done).
fn passes(filter: u8, v: &QuestView) -> bool {
    match filter {
        1 => v.state == State::Active,
        2 => v.state == State::Done,
        _ => true,
    }
}

/// Draws the Quests page: the header with its counts, the chapter list, the canvas, the quest window and the foot.
#[allow(clippy::too_many_arguments)]
pub fn view(
    ui: &mut Ui,
    inner: Rect,
    book: &Book,
    profile: &Profile,
    rp: f32,
    nav: &mut Nav,
    tips: &mut Tips,
) {
    let spec = tile_spec(Tile::Quests, profile);
    let season = hub::season_now();
    let (open, done) = quests::counts(profile, season);
    let cas = Cascade::new(rp, 4, RISE);
    let h = head(
        ui,
        inner,
        book,
        &spec.title,
        false,
        &[
            ("Open", open.to_string()),
            ("Done", format!("{done} / {}", quests::ALL.len())),
        ],
        spec.key,
        rp,
        spec.hue,
    );
    if h.icon_on {
        if let Some(t) = spec.icon_tip {
            *tips = Some((h.icon, HEAD_ICON, t));
        }
    }
    let top = inner.top() + HEAD_H + HEAD_GAP + 2.0;
    let bottom = inner.bottom() - FOOT_H - 2.0;
    let width = inner.width().min(500.0);
    let x0 = inner.center().x - width / 2.0;
    let rail = Rect::from_min_max(Pos2::new(x0, top), Pos2::new(x0 + RAIL_W, bottom));
    let canvas = Rect::from_min_max(
        Pos2::new(x0 + RAIL_W + GAP_X, top),
        Pos2::new(x0 + width, bottom),
    );
    let window_open = book.quest_open.get() && book.quest.get().is_some();
    // The quest window sits over the board, so nothing under it answers the pointer or shows a tooltip.
    let mut under = Tips::None;
    rail_view(ui, book, profile, season, rail, cas.at(1), &mut under, nav);
    let chapter = book.quest_chap.get().min(LINES.len());
    if chapter == 0 {
        journal_view(ui, book, profile, season, canvas, cas.at(2), &mut under);
    } else {
        map_view(
            ui,
            book,
            profile,
            season,
            LINES[chapter - 1],
            canvas,
            cas.at(2),
            &mut under,
            nav,
        );
    }
    if !window_open && tips.is_none() {
        *tips = under;
    }
    footer(ui, inner, BookPage::Main, nav, cas.at(3));
    // Drawn last, over the whole page (the foot's buttons too), so it takes every click while it is open.
    if window_open {
        if let Some(key) = book.quest.get() {
            if let Some(q) = quests::ALL.iter().find(|q| q.key == key) {
                let v = quests::view(profile, q, season);
                let area = Rect::from_min_max(
                    Pos2::new(x0, top - 2.0),
                    Pos2::new(x0 + width, inner.bottom()),
                );
                window_view(ui, book, profile, &v, area, nav);
            }
        }
    }
}

/// A row-shaped raised plate (a chapter, a Journal row) with its hover and press, and the face it returns.
fn plate_row(
    ui: &Ui,
    p: &Painter,
    rect: Rect,
    id: Id,
    look: Look,
    forced: bool,
) -> (egui::Response, Rect, bool) {
    let (resp, hot, on) = hover(ui, id, rect, forced);
    let face = raised(
        p,
        rect,
        Look {
            hot,
            press: resp.is_pointer_button_down_on(),
            small: true,
            ..look
        },
    );
    (resp, face, on)
}

/// The chapter list: the Journal, then each chapter with its done count and a thin progress bar.
#[allow(clippy::too_many_arguments)]
fn rail_view(
    ui: &mut Ui,
    book: &Book,
    profile: &Profile,
    season: u32,
    rail: Rect,
    b: Beat,
    tips: &mut Tips,
    _nav: &mut Nav,
) {
    let p = faded(ui.painter(), b);
    let chosen = book.quest_chap.get().min(LINES.len());
    for i in 0..=LINES.len() {
        let rect = Rect::from_min_size(
            Pos2::new(
                rail.left(),
                rail.top() + b.rise + i as f32 * (ROW_H + ROW_GAP),
            ),
            Vec2::new(rail.width(), ROW_H),
        );
        let (name, sprite_key, rgb, have, all) = if i == 0 {
            let (open, _) = quests::counts(profile, season);
            ("Journal", "quests", theme::GLOW, open, 0usize)
        } else {
            let line = LINES[i - 1];
            let (d, a) = quests::line_progress(profile, line);
            (line.name(), line.sprite(), line.colour(), d, a)
        };
        let on = chosen == i;
        let (resp, face, hovered) = plate_row(
            ui,
            &p,
            rect,
            Id::unique(("quest_chapter", i)),
            Look {
                gold: on,
                warm: on,
                status: (!on).then_some(lerp(theme::STROKE, rgb, 0.6)),
                ..Look::default()
            },
            book.tip == Some(CHAPTER_TIP + i),
        );
        let s = sprite_size(1.15);
        sprite(
            &p,
            sprite_key,
            Pos2::new(face.left() + 5.0, face.center().y - s / 2.0),
            1.15,
            false,
        );
        plate::text(
            &p,
            Pos2::new(face.left() + 8.0 + s, face.center().y - 1.0),
            Align2::LEFT_CENTER,
            name,
            display_font(12.5),
            if on || hovered {
                theme::GLOW
            } else {
                theme::CREAM
            },
            1.0,
        );
        let tail = if i == 0 {
            have.to_string()
        } else {
            format!("{have}/{all}")
        };
        plate::text(
            &p,
            Pos2::new(face.right() - 6.0, face.center().y - 1.0),
            Align2::RIGHT_CENTER,
            &tail,
            body_font(11.5),
            if i > 0 && have == all {
                Chat::Green.rgb()
            } else {
                theme::FAINT
            },
            1.0,
        );
        if i > 0 && all > 0 {
            // A thin bar along the row's foot, in the chapter's colour.
            let track = Rect::from_min_max(
                Pos2::new(face.left() + 8.0 + s, face.bottom() - 4.5),
                Pos2::new(face.right() - 6.0, face.bottom() - 3.0),
            );
            p.rect_filled(track, 0.0, col(theme::SHADE, 0.8));
            p.rect_filled(
                Rect::from_min_size(
                    track.min,
                    Vec2::new(track.width() * have as f32 / all as f32, track.height()),
                ),
                0.0,
                col(rgb, 0.9),
            );
        }
        if hovered {
            *tips = Some((rect, CHAPTER_TIP + i, chapter_tip(profile, season, i)));
        }
        if resp.clicked() {
            book.quest_chap.set(i);
            book.quest_scroll.set(0);
        }
    }
}

/// A chapter's tooltip: who gives it, its progress, and what it is about.
fn chapter_tip(profile: &Profile, season: u32, i: usize) -> Tip {
    if i == 0 {
        let (open, done) = quests::counts(profile, season);
        return Tip {
            sprite: "quests",
            name: "Journal".into(),
            tag: "Quests".into(),
            blurb: "What you pinned and what is open, from every chapter.".into(),
            lines: vec![
                ("Open".into(), open.to_string()),
                ("Done".into(), format!("{done} / {}", quests::ALL.len())),
                (
                    "Pinned".into(),
                    format!("{} / {MAX_TRACKED}", profile.quest_tracks.len()),
                ),
            ],
            hint: "Click to open".into(),
            accent: Some(theme::GLOW),
            ..blank_tip()
        };
    }
    let line = LINES[i - 1];
    let (d, a) = quests::line_progress(profile, line);
    Tip {
        sprite: line.sprite(),
        name: line.name().into(),
        tag: "Chapter".into(),
        blurb: line.blurb().into(),
        lines: vec![
            ("From".into(), line.giver().into()),
            ("Done".into(), format!("{d} / {a}")),
        ],
        hint: "Click to open".into(),
        accent: Some(line.colour()),
        ..blank_tip()
    }
}

fn blank_tip() -> Tip {
    Tip {
        sprite: "quests",
        name: String::new(),
        tag: String::new(),
        blurb: String::new(),
        lines: Vec::new(),
        hint: String::new(),
        accent: None,
        item: None,
        bar: None,
        rewards: Vec::new(),
        tag2: None,
        counts: Vec::new(),
        bar2: None,
        bar_rgb: None,
    }
}

/// The filter chips at the top right of the canvas (All, Open, Done). Returns the chosen filter.
fn filter_chips(ui: &Ui, book: &Book, p: &Painter, canvas: Rect, rise: f32) -> u8 {
    let cur = book.quest_filter.get().min(2);
    let mut x = canvas.right();
    for i in (0..FILTERS.len()).rev() {
        let w = plate::measure(p, FILTERS[i], display_font(12.0)) + 18.0;
        x -= w;
        let rect = Rect::from_min_size(Pos2::new(x, canvas.top() + 1.0 + rise), Vec2::new(w, 18.0));
        let (resp, _) = chip(
            ui,
            p,
            rect,
            Id::unique(("quest_filter", i)),
            FILTERS[i],
            "",
            cur as usize == i,
            display_font(12.0),
            false,
        );
        if resp.clicked() {
            book.quest_filter.set(i as u8);
        }
        x -= 4.0;
    }
    cur
}

/// The Journal: pinned quests first, then the open ones, then (under All or Done) the finished ones. Wheel scrolls.
#[allow(clippy::too_many_arguments)]
fn journal_view(
    ui: &mut Ui,
    book: &Book,
    profile: &Profile,
    season: u32,
    canvas: Rect,
    b: Beat,
    tips: &mut Tips,
) {
    let p = faded(ui.painter(), b);
    let filter = filter_chips(ui, book, &p, canvas, b.rise);
    let (open, done) = quests::counts(profile, season);
    let pins = profile.quest_tracks.len();
    title_line(
        &p,
        canvas,
        b.rise,
        "Journal",
        theme::CREAM,
        &format!("{open} open \u{00B7} {done} done \u{00B7} {pins} pinned"),
    );
    let board = quests::board(profile, season);
    let pinned = |v: &QuestView| quests::is_tracked(profile, v.quest.key);
    let mut rows: Vec<&QuestView> = Vec::new();
    rows.extend(
        board
            .iter()
            .filter(|v| v.state == State::Active && pinned(v)),
    );
    rows.extend(
        board
            .iter()
            .filter(|v| v.state == State::Active && !pinned(v)),
    );
    rows.extend(board.iter().filter(|v| v.state == State::Done));
    rows.retain(|v| passes(filter, v));
    let area = Rect::from_min_max(Pos2::new(canvas.left(), canvas.top() + 28.0), canvas.max);
    let shown = (((area.height() + JROW_GAP) / (JROW_H + JROW_GAP)).floor() as usize).max(1);
    let max_scroll = rows.len().saturating_sub(shown);
    if ui.rect_contains_pointer(area) && live(ui) {
        let dy = ui.input(|i| i.smooth_scroll_delta.y);
        let acc = book.scroll_acc.get() + dy;
        let steps = (acc / SCROLL_STEP).trunc();
        book.scroll_acc.set(acc - steps * SCROLL_STEP);
        if steps != 0.0 {
            let next = (book.quest_scroll.get() as i64 - steps as i64).clamp(0, max_scroll as i64);
            book.quest_scroll.set(next as usize);
        }
    }
    let first = book.quest_scroll.get().min(max_scroll);
    if rows.is_empty() {
        let (head, sub) = if filter == 2 {
            ("Nothing finished yet", "Quests you complete are kept here.")
        } else {
            (
                "All caught up",
                "New errands open as you finish the ones before them.",
            )
        };
        let c = area.center_top() + Vec2::new(0.0, 46.0 + b.rise);
        let s = sprite_size(2.2);
        sprite(
            &p,
            "quests",
            c - Vec2::new(s / 2.0, s / 2.0 + 18.0),
            2.2,
            true,
        );
        plate::text(
            &p,
            c + Vec2::new(0.0, 8.0),
            Align2::CENTER_CENTER,
            head,
            display_font(14.0),
            theme::CREAM,
            1.0,
        );
        plate::text(
            &p,
            c + Vec2::new(0.0, 24.0),
            Align2::CENTER_CENTER,
            sub,
            body_font(11.5),
            theme::FAINT,
            1.0,
        );
    }
    let row_w = area.width() - if max_scroll > 0 { 9.0 } else { 0.0 };
    for (n, v) in rows.iter().skip(first).take(shown).enumerate() {
        let rect = Rect::from_min_size(
            Pos2::new(
                area.left(),
                area.top() + b.rise + n as f32 * (JROW_H + JROW_GAP),
            ),
            Vec2::new(row_w, JROW_H),
        );
        let (resp, face, hovered) = plate_row(
            ui,
            &p,
            rect,
            Id::unique(("quest_row", v.quest.key)),
            Look {
                status: Some(v.state.colour()),
                ..Look::default()
            },
            book.tip == Some(QUEST_TIP + n),
        );
        let mut q = p.clone();
        if v.state == State::Done {
            q.multiply_opacity(0.6);
        }
        quest_icon(
            &q,
            v,
            Rect::from_center_size(
                Pos2::new(face.left() + 17.0, face.center().y),
                Vec2::splat(22.0),
            ),
        );
        plate::text(
            &q,
            Pos2::new(face.left() + 36.0, face.top() + 8.5),
            Align2::LEFT_CENTER,
            v.quest.name,
            display_font(13.0),
            if hovered { theme::GLOW } else { theme::CREAM },
            1.0,
        );
        // The goal the bar follows: its bar, then "have / need" and what it counts.
        let (have, need, what) = journal_goal(v);
        let track = Rect::from_min_max(
            Pos2::new(face.left() + 36.0, face.bottom() - 9.5),
            Pos2::new(face.left() + 36.0 + 84.0, face.bottom() - 5.5),
        );
        bar(&q, track, have as f32 / need.max(1) as f32);
        plate::text(
            &q,
            Pos2::new(track.right() + 7.0, track.center().y),
            Align2::LEFT_CENTER,
            &format!("{have} / {need}  {what}"),
            body_font(10.5),
            theme::FAINT,
            1.0,
        );
        // The right edge, from the right: the mark (flag or tick), then the chapter pill.
        let mut right = face.right() - 8.0;
        if pinned(v) {
            flag(&p, Pos2::new(right - 4.0, face.center().y));
            right -= 16.0;
        } else if v.state == State::Done {
            tick(&p, Pos2::new(right - 4.0, face.center().y));
            right -= 16.0;
        }
        let line = v.quest.line;
        pill_right(
            &q,
            right,
            face.center().y,
            &line.name().to_uppercase(),
            line.colour(),
        );
        if hovered {
            *tips = Some((rect, QUEST_TIP + n, quest_tip(v)));
        }
        if resp.clicked() {
            book.show_quest(v.quest.key, false);
        }
    }
    // A scroll bar when there is more than fits.
    if max_scroll > 0 {
        let track = Rect::from_min_max(
            Pos2::new(canvas.right() - 4.0, area.top() + b.rise),
            Pos2::new(canvas.right() - 1.0, area.bottom() + b.rise),
        );
        p.rect_filled(track, 0.0, col(theme::SHADE, 0.8));
        let frac = shown as f32 / rows.len() as f32;
        let h = (track.height() * frac).max(10.0);
        let y = track.top() + (track.height() - h) * first as f32 / max_scroll as f32;
        p.rect_filled(
            Rect::from_min_size(Pos2::new(track.left(), y), Vec2::new(3.0, h)),
            0.0,
            col(theme::EMBER, 1.0),
        );
    }
}

/// The canvas's title line: the name big on the left, a faint summary after it.
fn title_line(p: &Painter, canvas: Rect, rise: f32, title: &str, rgb: Rgb, sub: &str) {
    let y = canvas.top() + 10.0 + rise;
    plate::text(
        p,
        Pos2::new(canvas.left() + 2.0, y),
        Align2::LEFT_CENTER,
        title,
        display_font(15.5),
        rgb,
        1.0,
    );
    let w = plate::measure(p, title, display_font(15.5));
    plate::text(
        p,
        Pos2::new(canvas.left() + 2.0 + w + 9.0, y + 1.0),
        Align2::LEFT_CENTER,
        sub,
        body_font(11.0),
        theme::FAINT,
        1.0,
    );
}

/// A small tag pill whose right edge is at `right`, centred on `cy`: dark plate, the colour's edge and text. Returns
/// its left edge, so the next one can sit beside it.
fn pill_right(p: &Painter, right: f32, cy: f32, text: &str, rgb: Rgb) -> f32 {
    let w = plate::measure(p, text, body_font(9.5)) + 11.0;
    let r = Rect::from_min_size(Pos2::new(right - w, cy - 7.0), Vec2::new(w, 14.0));
    plate::fill_bevel(p, r, SHARP_CUT, col(theme::NIGHT, 0.85));
    plate::stroke_bevel(p, r, SHARP_CUT, col(rgb, 0.9));
    plate::text(
        p,
        r.center() + Vec2::new(0.0, 0.5),
        Align2::CENTER_CENTER,
        text,
        body_font(9.5),
        rgb,
        1.0,
    );
    r.left()
}

/// The goal a Journal row's bar follows: the first goal still open, or the last when all are met. Its count and what
/// it counts.
fn journal_goal(v: &QuestView) -> (u32, u32, String) {
    v.goals
        .iter()
        .find(|g| !g.done())
        .or(v.goals.last())
        .map_or((0, 1, String::new()), |g| (g.have, g.need, g.label.clone()))
}

/// A quest's icon: the item it asks for, or the sprite of its first goal.
fn quest_icon(p: &Painter, v: &QuestView, r: Rect) {
    match v.item() {
        Some(stack) => paint_icon(p, r, stack),
        None => {
            let s = sprite_size(1.5);
            sprite(p, v.sprite(), r.center() - Vec2::splat(s / 2.0), 1.5, false);
        }
    }
}

/// A chapter's map: its quests as boxes, joined by lines in the order they unlock.
#[allow(clippy::too_many_arguments)]
fn map_view(
    ui: &mut Ui,
    book: &Book,
    profile: &Profile,
    season: u32,
    line: Line,
    canvas: Rect,
    b: Beat,
    tips: &mut Tips,
    nav: &mut Nav,
) {
    let p = faded(ui.painter(), b);
    let filter = filter_chips(ui, book, &p, canvas, b.rise);
    let (d, a) = quests::line_progress(profile, line);
    title_line(
        &p,
        canvas,
        b.rise,
        line.name(),
        line.colour(),
        &format!("{d} of {a} done"),
    );
    let blurb = crate::hud_tip::tagged_galley(&p, line.blurb(), 11.5, canvas.width(), theme::FAINT);
    p.galley(
        Pos2::new(canvas.left() + 2.0, canvas.top() + 25.0 + b.rise),
        blurb,
        Color32::WHITE,
    );

    let nodes = quests::layout(line);
    let cols = nodes.iter().map(|n| n.col).max().unwrap_or(0) + 1;
    let rows = nodes.iter().map(|n| n.row).max().unwrap_or(0) + 1;
    let area = Rect::from_min_max(Pos2::new(canvas.left(), canvas.top() + 44.0), canvas.max);
    let px = if cols > 1 {
        ((area.width() - NODE - 36.0) / (cols - 1) as f32).min(PITCH_X)
    } else {
        PITCH_X
    };
    let py = (area.height() / rows as f32).min(PITCH_Y);
    let at = |n: &Node| {
        Pos2::new(
            area.left() + 24.0 + n.col as f32 * px,
            area.top() + 2.0 + n.row as f32 * py + b.rise,
        )
    };
    let views: Vec<QuestView> = nodes
        .iter()
        .map(|n| quests::view(profile, n.quest, season))
        .collect();
    // The lines first, so the boxes sit over them.
    for (n, v) in nodes.iter().zip(&views) {
        let Some(parent) = n.parent else { continue };
        let Some(pn) = nodes.iter().find(|m| m.quest.key == parent.key) else {
            continue;
        };
        let from = at(pn) + Vec2::new(NODE, NODE / 2.0);
        let to = at(n) + Vec2::new(0.0, NODE / 2.0);
        let lit = quests::is_done(profile, parent.key);
        let c = if lit {
            Chat::Green.rgb()
        } else {
            theme::STROKE
        };
        let mut q = p.clone();
        if !passes(filter, v) {
            q.multiply_opacity(0.35);
        }
        let s = Stroke::new(2.0_f32, col(c, if lit { 0.9 } else { 0.8 }));
        let mid = (from.x + to.x) / 2.0;
        q.line_segment([from, Pos2::new(mid, from.y)], s);
        q.line_segment([Pos2::new(mid, from.y), Pos2::new(mid, to.y)], s);
        q.line_segment([Pos2::new(mid, to.y), to], s);
    }
    let pick = book.quest.get();
    for (i, (n, v)) in nodes.iter().zip(&views).enumerate() {
        let rect = Rect::from_min_size(at(n), Vec2::splat(NODE));
        let locked = v.state == State::Locked;
        let (resp, face, hovered) = plate_row(
            ui,
            &p,
            rect,
            Id::unique(("quest_node", v.quest.key)),
            Look {
                locked,
                ghost: true,
                status: Some(v.state.colour()),
                ..Look::default()
            },
            book.tip == Some(QUEST_TIP + i),
        );
        let mut q = p.clone();
        if locked {
            q.multiply_opacity(0.45);
        }
        if !passes(filter, v) {
            q.multiply_opacity(0.35);
        }
        quest_icon(
            &q,
            v,
            Rect::from_center_size(face.center(), Vec2::splat(22.0)),
        );
        if locked {
            lock(&q, Pos2::new(face.right() - 6.0, face.top() + 7.0));
        } else if v.state == State::Done {
            tick(&q, Pos2::new(face.right() - 6.0, face.top() + 7.0));
        }
        if quests::is_tracked(profile, v.quest.key) {
            flag(&q, Pos2::new(face.left() + 6.0, face.top() + 7.0));
        }
        if pick == Some(v.quest.key) {
            plate::stroke_bevel(&q, face.expand(2.5), 6.0, col(theme::CREAM, 0.9));
        }
        // The name under the box, short, in the state's tone.
        let name_c = if hovered { theme::GLOW } else { theme::CREAM };
        let label = short_name(v.quest.name);
        plate::text(
            &q,
            Pos2::new(rect.center().x, rect.bottom() + 6.0),
            Align2::CENTER_CENTER,
            &label,
            body_font(9.5),
            name_c,
            0.85,
        );
        if hovered {
            *tips = Some((rect, QUEST_TIP + i, quest_tip(v)));
        }
        if resp.clicked() {
            book.show_quest(v.quest.key, false);
        }
    }
    if line == Line::Garden {
        errands_strip(ui, profile, &p, area, b.rise, nav);
    } else {
        chapter_foot(profile, &p, line, canvas, b.rise);
    }
}

/// A chapter's foot plate: who asks, a bar of how much of the chapter's Hearth XP is earned, and the figures.
fn chapter_foot(profile: &Profile, p: &Painter, line: Line, canvas: Rect, rise: f32) {
    let total: u32 = quests::of_line(line).map(|q| q.reward).sum();
    let earned: u32 = quests::of_line(line)
        .filter(|q| quests::is_done(profile, q.key))
        .map(|q| q.reward)
        .sum();
    let r = Rect::from_min_max(
        Pos2::new(canvas.left(), canvas.bottom() - 28.0 + rise),
        Pos2::new(canvas.right(), canvas.bottom() - 2.0 + rise),
    );
    plate::fill_bevel(p, r, 4.0, col(theme::SHADE, 0.7));
    plate::stroke_bevel(p, r, 4.0, col(theme::RULE, 0.9));
    plate::text(
        p,
        Pos2::new(r.left() + 9.0, r.center().y),
        Align2::LEFT_CENTER,
        &format!("From {}", line.giver()),
        body_font(11.0),
        theme::FAINT,
        1.0,
    );
    let figures = format!("{earned} / {total} Hearth XP");
    let fw = plate::measure(p, &figures, body_font(11.0));
    plate::text(
        p,
        Pos2::new(r.right() - 9.0, r.center().y),
        Align2::RIGHT_CENTER,
        &figures,
        body_font(11.0),
        Chat::Aqua.rgb(),
        1.0,
    );
    let track = Rect::from_min_max(
        Pos2::new(r.right() - 9.0 - fw - 66.0, r.center().y - 2.5),
        Pos2::new(r.right() - 9.0 - fw - 8.0, r.center().y + 2.5),
    );
    bar(p, track, earned as f32 / total.max(1) as f32);
}

/// The Garden's crop errands under its map: one card each for the three growers, with the crop's icon, what they
/// want and pay, and a tag for whether it is open, taken or handed in. Taken and handed in at the talk box.
fn errands_strip(ui: &Ui, profile: &Profile, p: &Painter, area: Rect, rise: f32, nav: &mut Nav) {
    let list = quests::errands(profile);
    if list.is_empty() {
        return;
    }
    let y = area.top() + 58.0 + rise;
    plate::text(
        p,
        Pos2::new(area.left() + 2.0, y),
        Align2::LEFT_CENTER,
        "Errands",
        display_font(12.5),
        theme::CREAM,
        1.0,
    );
    plate::text(
        p,
        Pos2::new(area.right() - 2.0, y + 1.0),
        Align2::RIGHT_CENTER,
        "Repeatable. Click one to pin it.",
        body_font(10.0),
        theme::FAINT,
        1.0,
    );
    let w = (area.width() - 2.0 * 6.0) / list.len() as f32;
    for (i, e) in list.iter().enumerate() {
        let rect = Rect::from_min_size(
            Pos2::new(area.left() + i as f32 * (w + 6.0), y + 9.0),
            Vec2::new(w, 32.0),
        );
        let (tone, tag) = if e.taken {
            (State::Active.colour(), "TAKEN".to_string())
        } else if e.done > 0 {
            (State::Done.colour(), format!("DONE \u{00D7}{}", e.done))
        } else {
            (theme::STROKE, "OPEN".to_string())
        };
        let (resp, hot, _) = hover(ui, Id::unique(("quest_errand", e.key)), rect, false);
        plate::fill_bevel(p, rect, 4.0, col(theme::SHADE, 0.85));
        plate::stroke_bevel(p, rect, 4.0, col(lerp(tone, theme::GLOW, hot), 0.9));
        if quests::is_tracked(profile, e.key) {
            flag(p, Pos2::new(rect.right() - 9.0, rect.bottom() - 8.0));
        }
        if resp.clicked() {
            nav.quest_track = Some(e.key);
        }
        if let Some(stack) = orvale_core::hub::collections::stack_of(e.crop) {
            paint_icon(
                p,
                Rect::from_center_size(
                    Pos2::new(rect.left() + 15.0, rect.center().y),
                    Vec2::splat(18.0),
                ),
                &stack,
            );
        }
        plate::text(
            p,
            Pos2::new(rect.left() + 29.0, rect.top() + 10.0),
            Align2::LEFT_CENTER,
            e.giver,
            display_font(12.0),
            theme::CREAM,
            1.0,
        );
        plate::text(
            p,
            Pos2::new(rect.left() + 29.0, rect.top() + 23.0),
            Align2::LEFT_CENTER,
            &format!("{} {}, {} Marks", e.count, e.crop_name, e.reward),
            body_font(10.0),
            theme::FAINT,
            1.0,
        );
        if e.taken || e.done > 0 {
            pill_right(p, rect.right() - 5.0, rect.top() + 10.0, &tag, tone);
        }
    }
}

/// A quest's name cut to what fits under a box (about 12 letters), with an ellipsis.
fn short_name(name: &str) -> String {
    const MAX: usize = 18;
    if name.chars().count() <= MAX {
        name.to_string()
    } else {
        let cut: String = name.chars().take(MAX - 1).collect();
        format!("{}\u{2026}", cut.trim_end())
    }
}

/// A small green tick, centred on `at` (a done quest's corner).
fn tick(p: &Painter, at: Pos2) {
    let c = col(Chat::Green.rgb(), 1.0);
    let s = Stroke::new(2.0_f32, c);
    p.line_segment([at + Vec2::new(-3.5, 0.0), at + Vec2::new(-1.0, 2.5)], s);
    p.line_segment([at + Vec2::new(-1.0, 2.5), at + Vec2::new(4.0, -3.0)], s);
}

/// A small ember pennant on a pole, centred on `at` (a pinned quest).
fn flag(p: &Painter, at: Pos2) {
    let pole = col(theme::CREAM, 1.0);
    p.line_segment(
        [at + Vec2::new(-2.0, -5.0), at + Vec2::new(-2.0, 5.0)],
        Stroke::new(1.5_f32, pole),
    );
    p.add(egui::Shape::convex_polygon(
        vec![
            at + Vec2::new(-1.5, -5.0),
            at + Vec2::new(5.0, -2.5),
            at + Vec2::new(-1.5, 0.0),
        ],
        col(theme::EMBER, 1.0),
        Stroke::NONE,
    ));
}

/// A quest's tooltip: who asks, its goals as counts, its reward, and that a click opens it.
fn quest_tip(v: &QuestView) -> Tip {
    let mut lines: Vec<(String, String)> = vec![("From".into(), v.quest.line.giver().into())];
    for g in &v.goals {
        lines.push((g.label.clone(), format!("{} / {}", g.have, g.need)));
    }
    lines.push(("Reward".into(), format!("{} Hearth XP", v.quest.reward)));
    if !v.why.is_empty() {
        lines.push(("Opens".into(), v.why.clone()));
    }
    Tip {
        sprite: v.sprite(),
        name: v.quest.name.into(),
        tag: v.state.label().into(),
        blurb: v.quest.blurb.into(),
        lines,
        hint: "Click to open".into(),
        accent: Some(v.state.colour()),
        item: v.item().cloned(),
        ..blank_tip()
    }
}

/// What a window button looks like.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// The one thing to do here: gold face.
    Primary,
    /// Another way on: the plain raised face.
    Plain,
}

/// A button's glyph: Nate's glyph code, and whether it follows the label (an arrow forward) or leads it.
type Icon = Option<(&'static str, bool)>;

/// The glyph cell is 14 wide, and the gap beside the label.
const ICON_W: f32 = 14.0;
const ICON_GAP: f32 = 5.0;

/// A raised button for the quest window, with an optional glyph before or after the label. Returns whether it was
/// clicked.
fn action(ui: &Ui, p: &Painter, rect: Rect, id: Id, label: &str, icon: Icon, kind: Kind) -> bool {
    let primary = kind == Kind::Primary;
    let (resp, hot, hovered) = hover(ui, id, rect, false);
    let face = raised(
        p,
        rect,
        Look {
            hot,
            press: resp.is_pointer_button_down_on(),
            gold: primary,
            warm: primary,
            small: true,
            ..Look::default()
        },
    );
    let ink = if primary || hovered {
        theme::GLOW
    } else {
        theme::CREAM
    };
    let tw = plate::measure(p, label, display_font(12.5));
    let extra = if icon.is_some() {
        ICON_W + ICON_GAP
    } else {
        0.0
    };
    let left = face.center().x - (tw + extra) / 2.0;
    let cy = face.center().y;
    let (text_x, glyph_x) = match icon {
        Some((_, false)) => (left + extra, left + ICON_W / 2.0),
        Some((_, true)) => (left, left + tw + ICON_GAP + ICON_W / 2.0),
        None => (left, 0.0),
    };
    if let Some((code, _)) = icon {
        terrane_app::menu::sprite::draw_mono_centred(
            p,
            orvale_core::glyphs::glyph(code),
            ink,
            Pos2::new(glyph_x, cy),
            1.0,
        );
    }
    plate::text(
        p,
        Pos2::new(text_x, cy - 0.5),
        Align2::LEFT_CENTER,
        label,
        display_font(12.5),
        ink,
        1.0,
    );
    resp.clicked()
}

/// The width a window button needs for its label.
fn action_w(p: &Painter, label: &str, icon: Icon) -> f32 {
    plate::measure(p, label, display_font(12.5))
        + 26.0
        + if icon.is_some() {
            ICON_W + ICON_GAP
        } else {
            0.0
        }
}

/// The close button: a small raised square with the cross glyph. Returns whether it was clicked.
fn close_button(ui: &Ui, p: &Painter, rect: Rect) -> bool {
    let (resp, hot, hovered) = hover(ui, Id::unique("quest_close"), rect, false);
    let face = raised(
        p,
        rect,
        Look {
            hot,
            press: resp.is_pointer_button_down_on(),
            small: true,
            ..Look::default()
        },
    );
    terrane_app::menu::sprite::draw_mono_centred(
        p,
        orvale_core::glyphs::glyph("2716"),
        if hovered { theme::GLOW } else { theme::CREAM },
        face.center(),
        1.0,
    );
    resp.clicked()
}

/// The quest window over the board: a dim backdrop, then the quest's card with its goals, reward and buttons.
fn window_view(
    ui: &mut Ui,
    book: &Book,
    profile: &Profile,
    v: &QuestView,
    area: Rect,
    nav: &mut Nav,
) {
    let t = ui
        .ctx()
        .animate_bool_with_time(Id::unique("quest_window"), true, 0.14);
    let mut p = ui.painter().clone();
    p.multiply_opacity(t);
    // The backdrop: dims the board, and a click on it closes the window.
    p.rect_filled(area.expand(2.0), 0.0, col(theme::NIGHT, 0.62));
    let back = ui.interact(area, Id::unique("quest_backdrop"), sense(ui));
    let line = v.quest.line;
    let locked = !v.why.is_empty();
    // Header 30, giver 18, words or lock banner 36, goals, rule and reward row 28, buttons 28, padding.
    let words_h = if locked || v.quest.blurb.len() > 52 {
        36.0
    } else {
        28.0
    };
    let need_h = 30.0 + 18.0 + words_h + v.goals.len() as f32 * GOAL_H + 28.0 + 22.0 + 2.0 * PAD;
    let win = Rect::from_center_size(
        area.center() + Vec2::new(0.0, (1.0 - t) * 6.0),
        Vec2::new(
            WIN_W.min(area.width() - 8.0),
            need_h.min(area.height() - 2.0),
        ),
    );
    // Swallows clicks on the card, so only the backdrop outside it closes the window.
    let _ = ui.interact(win, Id::unique("quest_window_body"), sense(ui));
    plate::fill_bevel(
        &p,
        win.translate(Vec2::new(0.0, 3.0)),
        CUT,
        col(theme::SHADE, 0.9),
    );
    plate::fill_bevel(&p, win, CUT, col(theme::PANEL, 0.98));
    plate::stroke_bevel(&p, win, CUT, col(line.colour(), 0.9));
    // A band of the chapter's colour along the top edge.
    p.rect_filled(
        Rect::from_min_size(
            win.min + Vec2::new(CUT, 1.5),
            Vec2::new(win.width() - 2.0 * CUT, 2.0),
        ),
        0.0,
        col(line.colour(), 0.8),
    );
    let x = win.left() + PAD + 2.0;
    let right = win.right() - PAD - 2.0;
    let mut y = win.top() + PAD + 2.0;

    // The close button, the chapter pill beside it, and the name on the left (shrunk to fit).
    let close = Rect::from_min_size(Pos2::new(right - 20.0, y - 3.0), Vec2::splat(20.0));
    if close_button(ui, &p, close) {
        book.quest_open.set(false);
    }
    let left = pill_right(
        &p,
        close.left() - 7.0,
        y + 7.0,
        &line.name().to_uppercase(),
        line.colour(),
    );
    let room = left - 10.0 - x;
    let nw = plate::measure(&p, v.quest.name, display_font(17.0));
    plate::text(
        &p,
        Pos2::new(x, y + 7.0),
        Align2::LEFT_CENTER,
        v.quest.name,
        display_font(17.0 * (room / nw).min(1.0)),
        theme::CREAM,
        1.0,
    );
    y += 22.0;
    plate::text(
        &p,
        Pos2::new(x, y + 5.0),
        Align2::LEFT_CENTER,
        &format!("From {}", line.giver()),
        body_font(11.0),
        theme::FAINT,
        1.0,
    );
    y += 20.0;
    if locked {
        // A banner when the quest waits on something: a padlock and what opens it.
        let r = Rect::from_min_size(Pos2::new(x - 2.0, y), Vec2::new(right - x + 4.0, 22.0));
        let red = State::Locked.colour();
        plate::fill_bevel(&p, r, 3.0, col(red, 0.14));
        plate::stroke_bevel(&p, r, 3.0, col(red, 0.7));
        lock(&p, Pos2::new(r.left() + 12.0, r.center().y));
        plate::text(
            &p,
            Pos2::new(r.left() + 24.0, r.center().y),
            Align2::LEFT_CENTER,
            &v.why,
            body_font(12.0),
            red,
            1.0,
        );
        y += 30.0;
    } else {
        let g = crate::hud_tip::tagged_galley(
            &p,
            &format!("\u{201C}{}\u{201D}", v.quest.blurb),
            12.0,
            right - x,
            theme::CREAM,
        );
        let said = g.size().y;
        p.galley(Pos2::new(x, y), g, Color32::WHITE);
        y += said.min(30.0) + 8.0;
    }

    for gv in &v.goals {
        let icon = Rect::from_min_size(Pos2::new(x, y), Vec2::splat(16.0));
        match &gv.item {
            Some(stack) => paint_icon(&p, icon.expand(2.0), stack),
            None => sprite(&p, gv.sprite, icon.min, 1.15, false),
        }
        let ok = gv.done();
        plate::text(
            &p,
            Pos2::new(x + 24.0, y + 6.0),
            Align2::LEFT_CENTER,
            &gv.label,
            body_font(12.5),
            if ok { theme::FAINT } else { theme::CREAM },
            1.0,
        );
        let count = format!("{} / {}", gv.have, gv.need);
        let cw = plate::measure(&p, &count, body_font(12.5));
        plate::text(
            &p,
            Pos2::new(right, y + 6.0),
            Align2::RIGHT_CENTER,
            &count,
            body_font(12.5),
            if ok { Chat::Green.rgb() } else { theme::CREAM },
            1.0,
        );
        if ok {
            tick(&p, Pos2::new(right - cw - 9.0, y + 6.0));
        }
        bar(
            &p,
            Rect::from_min_max(Pos2::new(x + 24.0, y + 13.0), Pos2::new(right, y + 18.0)),
            gv.have as f32 / gv.need.max(1) as f32,
        );
        y += GOAL_H;
    }

    // The reward and the state, under a rule.
    y += 3.0;
    p.line_segment(
        [Pos2::new(x, y), Pos2::new(right, y)],
        Stroke::new(1.0_f32, col(theme::RULE, 0.8)),
    );
    y += 14.0;
    plate::text(
        &p,
        Pos2::new(x, y),
        Align2::LEFT_CENTER,
        "Reward",
        body_font(11.5),
        theme::FAINT,
        1.0,
    );
    let reward = format!("+{} Hearth XP", v.quest.reward);
    let rw = plate::measure(&p, &reward, body_font(11.5)) + 14.0;
    let rr = Rect::from_min_size(Pos2::new(x + 48.0, y - 8.0), Vec2::new(rw, 16.0));
    plate::fill_bevel(&p, rr, SHARP_CUT, col(theme::NIGHT, 0.85));
    plate::stroke_bevel(&p, rr, SHARP_CUT, col(Chat::Aqua.rgb(), 0.7));
    plate::text(
        &p,
        rr.center() + Vec2::new(0.0, 0.5),
        Align2::CENTER_CENTER,
        &reward,
        body_font(11.5),
        Chat::Aqua.rgb(),
        1.0,
    );
    let (met, all) = v.met();
    let state = match v.state {
        State::Active => format!("{met} OF {all} DONE"),
        s => s.label().to_uppercase(),
    };
    pill_right(&p, right, y, &state, v.state.colour());
    y += 14.0;

    // The buttons, centred in the window: Track (the primary) or Untrack, the quest this one waits on, and a jump to
    // its chapter. Each carries a glyph from Nate's set (pin, back arrow, forward arrow).
    let key = v.quest.key;
    let pinned = quests::is_tracked(profile, key);
    let h = 22.0;
    let after = v
        .quest
        .after
        .and_then(|a| quests::ALL.iter().find(|q| q.key == a));
    let mut buttons: Vec<(String, Icon, Kind, Id)> = Vec::new();
    if v.state != State::Done {
        let (label, kind) = if pinned {
            ("Untrack", Kind::Plain)
        } else {
            ("Track", Kind::Primary)
        };
        buttons.push((
            label.to_string(),
            Some(("E067", false)),
            kind,
            Id::unique("quest_track"),
        ));
    }
    if let Some(a) = after {
        buttons.push((
            short_name(a.name),
            Some(("E060", false)),
            Kind::Plain,
            Id::unique("quest_after"),
        ));
    }
    if book.quest_chap.get() == 0 {
        buttons.push((
            "Chapter".to_string(),
            Some(("E061", true)),
            Kind::Plain,
            Id::unique("quest_chapter_jump"),
        ));
    }
    let widths: Vec<f32> = buttons
        .iter()
        .map(|(l, i, _, _)| action_w(&p, l, *i))
        .collect();
    let total: f32 = widths.iter().sum::<f32>() + 6.0 * buttons.len().saturating_sub(1) as f32;
    let mut bx = win.center().x - total / 2.0;
    for ((label, icon, kind, id), w) in buttons.iter().zip(&widths) {
        let r = Rect::from_min_size(Pos2::new(bx, y), Vec2::new(*w, h));
        if action(ui, &p, r, *id, label, *icon, *kind) {
            match (label.as_str(), after) {
                ("Track" | "Untrack", _) => nav.quest_track = Some(key),
                ("Chapter", _) => book.show_quest(key, true),
                (_, Some(a)) => book.show_quest(a.key, true),
                _ => {}
            }
        }
        bx += w + 6.0;
    }
    if back.clicked() && !ui.rect_contains_pointer(win) {
        book.quest_open.set(false);
    }
}
