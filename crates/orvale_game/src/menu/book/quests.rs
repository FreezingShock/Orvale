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
const PITCH_X: f32 = 76.0;
const PITCH_Y: f32 = 42.0;
/// A Journal row.
const JROW_H: f32 = 29.0;
const JROW_GAP: f32 = 3.0;
/// The quest window.
const WIN_W: f32 = 330.0;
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
    plate::text(
        &p,
        Pos2::new(canvas.left() + 2.0, canvas.top() + 10.0 + b.rise),
        Align2::LEFT_CENTER,
        "Journal",
        display_font(15.0),
        theme::CREAM,
        1.0,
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
    let area = Rect::from_min_max(Pos2::new(canvas.left(), canvas.top() + 26.0), canvas.max);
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
        plate::text(
            &p,
            area.center_top() + Vec2::new(0.0, 40.0 + b.rise),
            Align2::CENTER_CENTER,
            if filter == 2 {
                "Nothing finished yet."
            } else {
                "Nothing open. Check the chapters."
            },
            body_font(13.0),
            theme::FAINT,
            1.0,
        );
    }
    for (n, v) in rows.iter().skip(first).take(shown).enumerate() {
        let rect = Rect::from_min_size(
            Pos2::new(
                area.left(),
                area.top() + b.rise + n as f32 * (JROW_H + JROW_GAP),
            ),
            Vec2::new(area.width() - 8.0, JROW_H),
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
                Pos2::new(face.left() + 16.0, face.center().y),
                Vec2::splat(22.0),
            ),
        );
        plate::text(
            &q,
            Pos2::new(face.left() + 34.0, face.top() + 8.0),
            Align2::LEFT_CENTER,
            v.quest.name,
            display_font(12.5),
            if hovered { theme::GLOW } else { theme::CREAM },
            1.0,
        );
        let (have, need) = journal_goal(v);
        let track = Rect::from_min_max(
            Pos2::new(face.left() + 34.0, face.bottom() - 9.0),
            Pos2::new(face.left() + 34.0 + 118.0, face.bottom() - 5.0),
        );
        bar(&q, track, have as f32 / need.max(1) as f32);
        plate::text(
            &q,
            Pos2::new(track.right() + 6.0, track.center().y),
            Align2::LEFT_CENTER,
            &format!("{have} / {need}"),
            body_font(11.0),
            theme::FAINT,
            1.0,
        );
        let line = v.quest.line;
        let pw = plate::measure(&q, &line.name().to_uppercase(), body_font(9.5)) + 10.0;
        let pill = Rect::from_min_size(
            Pos2::new(
                face.right() - 8.0 - pw - if pinned(v) { 14.0 } else { 0.0 },
                face.center().y - 7.0,
            ),
            Vec2::new(pw, 14.0),
        );
        plate::fill_bevel(&q, pill, SHARP_CUT, col(theme::NIGHT, 0.8));
        plate::stroke_bevel(&q, pill, SHARP_CUT, col(line.colour(), 0.9));
        plate::text(
            &q,
            pill.center(),
            Align2::CENTER_CENTER,
            &line.name().to_uppercase(),
            body_font(9.5),
            line.colour(),
            1.0,
        );
        if pinned(v) {
            flag(&p, Pos2::new(face.right() - 14.0, face.center().y));
        } else if v.state == State::Done {
            tick(&p, Pos2::new(face.right() - 14.0, face.center().y));
        }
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

/// The goal a Journal row's bar follows: the first goal still open, or the last when all are met.
fn journal_goal(v: &QuestView) -> (u32, u32) {
    v.goals
        .iter()
        .find(|g| !g.done())
        .or(v.goals.last())
        .map_or((0, 1), |g| (g.have, g.need))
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
) {
    let p = faded(ui.painter(), b);
    let filter = filter_chips(ui, book, &p, canvas, b.rise);
    let (d, a) = quests::line_progress(profile, line);
    plate::text(
        &p,
        Pos2::new(canvas.left() + 2.0, canvas.top() + 10.0 + b.rise),
        Align2::LEFT_CENTER,
        line.name(),
        display_font(15.0),
        line.colour(),
        1.0,
    );
    plate::text(
        &p,
        Pos2::new(
            canvas.left() + 4.0 + plate::measure(&p, line.name(), display_font(15.0)) + 8.0,
            canvas.top() + 10.0 + b.rise,
        ),
        Align2::LEFT_CENTER,
        &format!("{d} / {a}"),
        body_font(12.0),
        theme::FAINT,
        1.0,
    );
    let blurb = crate::hud_tip::tagged_galley(&p, line.blurb(), 11.5, canvas.width(), theme::FAINT);
    p.galley(
        Pos2::new(canvas.left() + 2.0, canvas.top() + 24.0 + b.rise),
        blurb,
        Color32::WHITE,
    );

    let nodes = quests::layout(line);
    let cols = nodes.iter().map(|n| n.col).max().unwrap_or(0) + 1;
    let rows = nodes.iter().map(|n| n.row).max().unwrap_or(0) + 1;
    let area = Rect::from_min_max(Pos2::new(canvas.left(), canvas.top() + 44.0), canvas.max);
    let px = if cols > 1 {
        ((area.width() - NODE - 12.0) / (cols - 1) as f32).min(PITCH_X)
    } else {
        PITCH_X
    };
    let py = (area.height() / rows as f32).min(PITCH_Y);
    let at = |n: &Node| {
        Pos2::new(
            area.left() + 6.0 + n.col as f32 * px,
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
        errands_strip(profile, &p, area, b.rise);
    }
}

/// The Garden's crop errands under its map: one card each for the three growers, with what they want, the pay, and
/// whether it is taken or how many times it has been handed in. Taken from the talk box; handed in there too.
fn errands_strip(profile: &Profile, p: &Painter, area: Rect, rise: f32) {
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
        Pos2::new(area.right() - 2.0, y),
        Align2::RIGHT_CENTER,
        "Ask the growers in the Garden",
        body_font(10.5),
        theme::FAINT,
        1.0,
    );
    let w = (area.width() - 2.0 * 6.0) / list.len() as f32;
    for (i, e) in list.iter().enumerate() {
        let rect = Rect::from_min_size(
            Pos2::new(area.left() + i as f32 * (w + 6.0), y + 8.0),
            Vec2::new(w, 30.0),
        );
        let (tone, state) = if e.taken {
            (State::Active.colour(), "Taken".to_string())
        } else if e.done > 0 {
            (State::Done.colour(), format!("Handed in x{}", e.done))
        } else {
            (theme::STROKE, "Not asked yet".to_string())
        };
        plate::fill_bevel(p, rect, 4.0, col(theme::SHADE, 0.85));
        plate::stroke_bevel(p, rect, 4.0, col(tone, 0.9));
        plate::text(
            p,
            Pos2::new(rect.left() + 7.0, rect.top() + 9.0),
            Align2::LEFT_CENTER,
            &format!("{}: {} {}", e.giver, e.count, e.crop_name),
            body_font(11.5),
            theme::CREAM,
            1.0,
        );
        plate::text(
            p,
            Pos2::new(rect.left() + 7.0, rect.top() + 21.0),
            Align2::LEFT_CENTER,
            &format!("{} Marks \u{00B7} {state}", e.reward),
            body_font(10.5),
            tone,
            1.0,
        );
    }
}

/// A quest's name cut to what fits under a box (about 12 letters), with an ellipsis.
fn short_name(name: &str) -> String {
    const MAX: usize = 15;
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

/// A raised button in the window: a label (and a glyph-free face). Returns whether it was clicked.
fn button(ui: &Ui, p: &Painter, rect: Rect, id: Id, label: &str, on: bool) -> bool {
    chip(ui, p, rect, id, label, "", on, display_font(12.5), false)
        .0
        .clicked()
}

/// The quest window over the board: a dim backdrop, then the quest's card with its goals, reward and Track button.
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
    let need_h = 112.0 + v.goals.len() as f32 * GOAL_H + 8.0;
    let win = Rect::from_center_size(
        area.center() + Vec2::new(0.0, (1.0 - t) * 6.0),
        Vec2::new(
            WIN_W.min(area.width() - 8.0),
            need_h.min(area.height() - 4.0),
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
    let x = win.left() + PAD + 2.0;
    let right = win.right() - PAD;
    let mut y = win.top() + PAD;

    // The close X at the top right, then the chapter pill, and the name on the left.
    let close = Rect::from_min_size(Pos2::new(right - 18.0, y - 2.0), Vec2::splat(18.0));
    if button(ui, &p, close, Id::unique("quest_close"), "\u{00D7}", false) {
        book.quest_open.set(false);
    }
    let pill_text = line.name().to_uppercase();
    let pw = plate::measure(&p, &pill_text, body_font(10.5)) + 12.0;
    let pill = Rect::from_min_size(Pos2::new(close.left() - 6.0 - pw, y), Vec2::new(pw, 16.0));
    plate::fill_bevel(&p, pill, SHARP_CUT, col(theme::NIGHT, 0.8));
    plate::stroke_bevel(&p, pill, SHARP_CUT, col(line.colour(), 0.9));
    plate::text(
        &p,
        pill.center(),
        Align2::CENTER_CENTER,
        &pill_text,
        body_font(10.5),
        line.colour(),
        1.0,
    );
    let room = pill.left() - 8.0 - x;
    let nw = plate::measure(&p, v.quest.name, display_font(16.0));
    plate::text(
        &p,
        Pos2::new(x, y + 8.0),
        Align2::LEFT_CENTER,
        v.quest.name,
        display_font(16.0 * (room / nw).min(1.0)),
        theme::CREAM,
        1.0,
    );
    y += 22.0;
    plate::text(
        &p,
        Pos2::new(x, y + 6.0),
        Align2::LEFT_CENTER,
        &format!("From {}", line.giver()),
        body_font(11.5),
        theme::FAINT,
        1.0,
    );
    y += 16.0;
    let (say, ink) = if v.why.is_empty() {
        (format!("\u{201C}{}\u{201D}", v.quest.blurb), theme::CREAM)
    } else {
        (v.why.clone(), State::Locked.colour())
    };
    let g = crate::hud_tip::tagged_galley(&p, &say, 12.0, right - x, ink);
    let said = g.size().y;
    p.galley(Pos2::new(x, y), g, Color32::WHITE);
    y += said.min(30.0) + 6.0;

    for gv in &v.goals {
        let icon = Rect::from_min_size(Pos2::new(x, y), Vec2::splat(16.0));
        match &gv.item {
            Some(stack) => paint_icon(&p, icon.expand(2.0), stack),
            None => sprite(&p, gv.sprite, icon.min, 1.15, false),
        }
        let ok = gv.done();
        plate::text(
            &p,
            Pos2::new(x + 22.0, y + 6.0),
            Align2::LEFT_CENTER,
            &gv.label,
            body_font(12.5),
            theme::CREAM,
            1.0,
        );
        plate::text(
            &p,
            Pos2::new(right, y + 6.0),
            Align2::RIGHT_CENTER,
            &format!("{} / {}", gv.have, gv.need),
            body_font(12.5),
            if ok { Chat::Green.rgb() } else { theme::CREAM },
            1.0,
        );
        bar(
            &p,
            Rect::from_min_max(Pos2::new(x + 22.0, y + 13.0), Pos2::new(right, y + 18.0)),
            gv.have as f32 / gv.need.max(1) as f32,
        );
        y += GOAL_H;
    }

    // The foot: a rule, the reward and the state, then the buttons.
    let fy = win.bottom() - PAD - 12.0;
    p.line_segment(
        [Pos2::new(x, fy - 14.0), Pos2::new(right, fy - 14.0)],
        Stroke::new(1.0_f32, col(theme::RULE, 0.8)),
    );
    plate::text(
        &p,
        Pos2::new(x, fy - 8.0),
        Align2::LEFT_CENTER,
        "Reward",
        body_font(11.5),
        theme::FAINT,
        1.0,
    );
    let reward = crate::hud_tip::tagged_galley(
        &p,
        &format!("&8+&b{} Hearth XP", v.quest.reward),
        12.5,
        f32::INFINITY,
        theme::CREAM,
    );
    let rh = reward.size().y;
    p.galley(
        Pos2::new(x + 46.0, fy - 8.0 - rh / 2.0),
        reward,
        Color32::WHITE,
    );
    let (met, all) = v.met();
    let state = match v.state {
        State::Active => format!("{met} of {all} done"),
        s => s.label().to_string(),
    };
    plate::text(
        &p,
        Pos2::new(right, fy - 8.0),
        Align2::RIGHT_CENTER,
        &state,
        body_font(12.0),
        v.state.colour(),
        1.0,
    );

    let key = v.quest.key;
    let pinned = quests::is_tracked(profile, key);
    let mut bx = x;
    if v.state != State::Done {
        let label = if pinned { "Untrack" } else { "Track" };
        let w = plate::measure(&p, label, display_font(12.5)) + 24.0;
        if button(
            ui,
            &p,
            Rect::from_min_size(Pos2::new(bx, fy), Vec2::new(w, 20.0)),
            Id::unique("quest_track"),
            label,
            pinned,
        ) {
            nav.quest_track = Some(key);
        }
        bx += w + 6.0;
    }
    // The quest this one waits on: a click jumps to it.
    if let Some(a) = v
        .quest
        .after
        .and_then(|a| quests::ALL.iter().find(|q| q.key == a))
    {
        let label = format!("After: {}", short_name(a.name));
        let w = plate::measure(&p, &label, display_font(12.5)) + 24.0;
        if button(
            ui,
            &p,
            Rect::from_min_size(Pos2::new(bx, fy), Vec2::new(w, 20.0)),
            Id::unique("quest_after"),
            &label,
            false,
        ) {
            book.show_quest(a.key, true);
        }
        bx += w + 6.0;
    }
    // Show it in its chapter (from the Journal).
    if book.quest_chap.get() == 0 {
        let label = "Open chapter";
        let w = plate::measure(&p, label, display_font(12.5)) + 24.0;
        if bx + w <= right
            && button(
                ui,
                &p,
                Rect::from_min_size(Pos2::new(bx, fy), Vec2::new(w, 20.0)),
                Id::unique("quest_chapter_jump"),
                label,
                false,
            )
        {
            book.show_quest(key, true);
        }
    }
    let _ = (back.clicked() && !ui.rect_contains_pointer(win)).then(|| book.quest_open.set(false));
}
