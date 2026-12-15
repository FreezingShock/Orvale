//! The Quests page: the village's board of errands on the left, and the chosen quest's card on the right.
//!
//! Every quest is a small slot on the board, edged in its state's colour (open yellow, done green, locked red, the
//! Collections milestone colours) and showing the item it asks for. A click puts it on the card: who asks, what they
//! say, each goal with its count and bar, and the Hearth XP it gives. The card starts on the first open quest.
//!
//! The quests and their progress are `orvale_core::hub::quests`, read from the profile each frame: a goal is a
//! lifetime Collections count or a skill level, so there is nothing to hand in and nothing saved.

use super::*;
use orvale_core::hub::quests::{self, QuestView, State};

/// The board: quests in a row, and their slot size and pitch.
const PER_ROW: usize = 5;
const CELL: f32 = 40.0;
const STEP: f32 = 46.0;
const BOARD_W: f32 = PER_ROW as f32 * STEP - (STEP - CELL);
const GAP_X: f32 = 16.0;
/// The card's padding, and its goal rows.
const PAD: f32 = 10.0;
const GOAL_H: f32 = 22.0;
/// Tooltip indices for the board's slots.
const QUEST_TIP: usize = 300;

/// Draws the Quests page: the header with its counts, the board, the card and the foot.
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
    let board = quests::board(profile, season);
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
    // The card shows the chosen quest, or the first open one, or the first of all.
    let chosen = book
        .quest
        .get()
        .and_then(|k| board.iter().position(|v| v.quest.key == k))
        .or_else(|| board.iter().position(|v| v.state == State::Active))
        .unwrap_or(0);
    let top = inner.top() + HEAD_H + HEAD_GAP + 4.0;
    let bottom = inner.bottom() - FOOT_H - 2.0;
    let card_w = (inner.width() - BOARD_W - GAP_X).min(280.0);
    let x0 = inner.center().x - (BOARD_W + GAP_X + card_w) / 2.0;
    board_view(
        ui,
        book,
        &board,
        chosen,
        Pos2::new(x0, top),
        cas.at(1),
        tips,
    );
    if let Some(v) = board.get(chosen) {
        let card = Rect::from_min_max(
            Pos2::new(x0 + BOARD_W + GAP_X, top),
            Pos2::new(x0 + BOARD_W + GAP_X + card_w, bottom),
        );
        card_view(ui, v, card, cas.at(2));
    }
    footer(ui, inner, BookPage::Main, nav, cas.at(3));
}

/// The board: one small slot a quest, five to a row, in the page's order (open, done, locked).
fn board_view(
    ui: &mut Ui,
    book: &Book,
    board: &[QuestView],
    chosen: usize,
    at: Pos2,
    b: Beat,
    tips: &mut Tips,
) {
    let p = faded(ui.painter(), b);
    for (i, v) in board.iter().enumerate() {
        let rect = Rect::from_min_size(
            Pos2::new(
                at.x + (i % PER_ROW) as f32 * STEP,
                at.y + b.rise + (i / PER_ROW) as f32 * STEP,
            ),
            Vec2::splat(CELL),
        );
        let (resp, hot, on) = hover(
            ui,
            Id::unique(("quest_slot", v.quest.key)),
            rect,
            book.tip == Some(QUEST_TIP + i),
        );
        let locked = v.state == State::Locked;
        let face = raised(
            &p,
            rect,
            Look {
                hot,
                press: resp.is_pointer_button_down_on(),
                locked,
                ghost: true,
                status: Some(v.state.colour()),
                small: true,
                ..Look::default()
            },
        );
        let mut q = p.clone();
        if locked {
            q.multiply_opacity(0.4);
        }
        match v.item() {
            Some(stack) => paint_icon(
                &q,
                Rect::from_center_size(face.center(), Vec2::splat(26.0)),
                stack,
            ),
            None => {
                let s = sprite_size(1.8);
                sprite(
                    &q,
                    v.sprite(),
                    face.center() - Vec2::splat(s / 2.0),
                    1.8,
                    locked,
                );
            }
        }
        if locked {
            lock(&p, Pos2::new(face.right() - 8.0, face.top() + 8.0));
        } else if v.state == State::Done {
            tick(&p, Pos2::new(face.right() - 8.0, face.top() + 8.0));
        }
        if i == chosen {
            // The quest on the card: a cream bevel around its slot and a short ember bar under it.
            plate::stroke_bevel(&p, face.expand(2.5), 6.0, col(theme::CREAM, 0.9));
            p.rect_filled(
                Rect::from_center_size(
                    Pos2::new(face.center().x, rect.bottom() + 4.0),
                    Vec2::new(14.0, 2.0),
                ),
                0.0,
                col(theme::EMBER, 1.0),
            );
        }
        if on {
            *tips = Some((rect, QUEST_TIP + i, quest_tip(v)));
        }
        if resp.clicked() {
            book.quest.set(Some(v.quest.key));
        }
    }
}

/// A small green tick, centred on `at` (a done quest's corner).
fn tick(p: &Painter, at: Pos2) {
    let c = col(orvale_core::chat_palette::Chat::Green.rgb(), 1.0);
    let s = Stroke::new(2.0_f32, c);
    p.line_segment([at + Vec2::new(-3.5, 0.0), at + Vec2::new(-1.0, 2.5)], s);
    p.line_segment([at + Vec2::new(-1.0, 2.5), at + Vec2::new(4.0, -3.0)], s);
}

/// A quest's tooltip on the board: who asks, its goals as counts, its reward, and that a click shows the card.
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
            tag2: None,
            counts: Vec::new(),
            bar2: None,
            bar_rgb: None,
        sprite: v.sprite(),
        name: v.quest.name.into(),
        tag: v.state.label().into(),
        blurb: v.quest.blurb.into(),
        lines,
        hint: "Click to show it on the card".into(),
        accent: Some(v.state.colour()),
        item: v.item().cloned(),
        bar: None,
        rewards: Vec::new(),
    }
}

/// The card: the quest's name and line, who asks and what they say, the goals with their bars, and the reward with
/// the quest's state.
fn card_view(ui: &Ui, v: &QuestView, card: Rect, b: Beat) {
    let p = faded(ui.painter(), b);
    let card = card.translate(Vec2::new(0.0, b.rise));
    let line = v.quest.line;
    plate::fill_bevel(&p, card, CUT, col(theme::SHADE, 0.9));
    plate::stroke_bevel(&p, card, CUT, col(theme::RULE, 1.0));
    // A thin bar of the line's colour down the card's left edge.
    p.rect_filled(
        Rect::from_min_size(
            card.min + Vec2::new(1.5, CUT + 2.0),
            Vec2::new(2.0, card.height() - 2.0 * CUT - 4.0),
        ),
        0.0,
        col(line.colour(), 0.9),
    );
    let x = card.left() + PAD + 2.0;
    let right = card.right() - PAD;
    let mut y = card.top() + PAD - 1.0;

    // The line pill at the top right, then the name beside it, shrunk to fit what is left.
    let pill_font = body_font(10.5);
    let pill_text = line.name().to_uppercase();
    let pill_w = plate::measure(&p, &pill_text, pill_font.clone()) + 12.0;
    let pill = Rect::from_min_size(Pos2::new(right - pill_w, y + 1.0), Vec2::new(pill_w, 16.0));
    plate::fill_bevel(&p, pill, SHARP_CUT, col(theme::NIGHT, 0.8));
    plate::stroke_bevel(&p, pill, SHARP_CUT, col(line.colour(), 0.9));
    plate::text(
        &p,
        pill.center(),
        Align2::CENTER_CENTER,
        &pill_text,
        pill_font,
        line.colour(),
        1.0,
    );
    let name_room = pill.left() - 8.0 - x;
    let name_w = plate::measure(&p, v.quest.name, display_font(16.0));
    let size = 16.0 * (name_room / name_w).min(1.0);
    plate::text(
        &p,
        Pos2::new(x, y + 9.0),
        Align2::LEFT_CENTER,
        v.quest.name,
        display_font(size),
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
    // What they say, wrapped to the card; a locked quest says what opens it instead.
    let (say, ink) = if v.why.is_empty() {
        (format!("\u{201C}{}\u{201D}", v.quest.blurb), theme::CREAM)
    } else {
        (v.why.clone(), State::Locked.colour())
    };
    let g = crate::hud_tip::tagged_galley(&p, &say, 12.0, right - x, ink);
    let said_h = g.size().y;
    p.galley(Pos2::new(x, y), g, Color32::WHITE);
    y += said_h.min(32.0) + 6.0;

    // The goals: the item or skill, its name, the count, and a bar under it.
    for gv in &v.goals {
        let icon = Rect::from_min_size(Pos2::new(x, y), Vec2::splat(16.0));
        match &gv.item {
            Some(stack) => paint_icon(&p, icon.expand(2.0), stack),
            None => sprite(&p, gv.sprite, icon.min, 1.15, false),
        }
        let ok = gv.done();
        let count_c = if ok {
            orvale_core::chat_palette::Chat::Green.rgb()
        } else {
            theme::CREAM
        };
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
            count_c,
            1.0,
        );
        bar(
            &p,
            Rect::from_min_max(Pos2::new(x + 22.0, y + 13.0), Pos2::new(right, y + 18.0)),
            gv.have as f32 / gv.need.max(1) as f32,
        );
        y += GOAL_H;
    }

    // The foot of the card: the reward on the left, the state on the right.
    let fy = card.bottom() - PAD - 6.0;
    p.line_segment(
        [Pos2::new(x, fy - 11.0), Pos2::new(right, fy - 11.0)],
        Stroke::new(1.0_f32, col(theme::RULE, 0.8)),
    );
    plate::text(
        &p,
        Pos2::new(x, fy),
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
    p.galley(Pos2::new(x + 46.0, fy - rh / 2.0), reward, Color32::WHITE);
    let (met, all) = v.met();
    let state = match v.state {
        State::Active => format!("{met} of {all} done"),
        s => s.label().to_string(),
    };
    plate::text(
        &p,
        Pos2::new(right, fy),
        Align2::RIGHT_CENTER,
        &state,
        body_font(12.0),
        v.state.colour(),
        1.0,
    );
}
