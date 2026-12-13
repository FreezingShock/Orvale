//! The Hearth Level pages: the home page (ring, title, emblems, next reward), Ways to Climb (every task group and its
//! tasks), Level Rewards (stat boosts, titles, emblems, the Hearth Mark and perks) and the Journey (all 100 levels).
//! Data: `orvale_core::hub::hearth` and `orvale_core::gameplay::hearth`; this file only draws.

use super::*;
use orvale_core::gameplay::hearth::{self as rules, Reward};
use orvale_core::hub::hearth as tasks;

/// A page under the Hearth Level tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lv {
    /// Every task group.
    Climb,
    /// One task group's tasks (index into `tasks::groups`).
    Group(u8),
    /// The reward categories.
    Rewards,
    /// One reward category (0 stats, 1 titles, 2 emblems, 3 the Hearth Mark, 4 perks).
    Kind(u8),
    /// The levels, 50 to a page (0 or 1).
    Journey(u8),
}

impl Lv {
    /// The page Back goes to.
    pub fn parent(self) -> BookPage {
        match self {
            Lv::Climb | Lv::Rewards | Lv::Journey(_) => BookPage::Tile(Tile::Level),
            Lv::Group(_) => BookPage::Level(Lv::Climb),
            Lv::Kind(_) => BookPage::Level(Lv::Rewards),
        }
    }
}

const SLOT: f32 = 38.0;
const STEP_X: f32 = 76.0;
const TIP_BASE: usize = 400;
const KINDS: [(&str, &str, &str); 5] = [
    (
        "Stat Boosts",
        "diamond",
        "A steady lift to your stats at every level.",
    ),
    (
        "Titles",
        "level",
        "A new title and its colour every ten levels.",
    ),
    (
        "Emblems",
        "charm",
        "A small mark beside your title every ten levels.",
    ),
    (
        "Hearth Mark",
        "talismans",
        "A talisman handed over at set levels. It grows with you.",
    ),
    (
        "Perks",
        "storage",
        "Talismans bag room and Experience Bottles.",
    ),
];

fn tip(
    sprite: &'static str,
    name: &str,
    tag: String,
    blurb: &str,
    lines: Vec<(String, String)>,
) -> Tip {
    Tip {
        sprite,
        name: name.into(),
        tag,
        blurb: blurb.into(),
        lines,
        hint: "Click to view!".into(),
        accent: None,
        item: None,
        bar: None,
        rewards: Vec::new(),
    }
}

fn rgb_chip(level: u32) -> Rgb {
    rules::title_of(level).rgb
}

/// The Hearth Level home page.
#[allow(clippy::too_many_arguments)]
pub fn home(
    ui: &mut Ui,
    inner: Rect,
    book: &Book,
    profile: &Profile,
    rp: f32,
    nav: &mut Nav,
    tips: &mut Tips,
) {
    let spec = tile_spec(Tile::Level, profile);
    let h = hub::hearth_level(profile);
    let cas = Cascade::new(rp, 6, RISE);
    let head_ = head(
        ui,
        inner,
        book,
        &spec.title,
        false,
        &[("Total XP", h.xp.to_string())],
        spec.key,
        rp,
        spec.hue,
    );
    if head_.icon_on {
        if let Some(t) = spec.icon_tip {
            *tips = Some((head_.icon, HEAD_ICON, t));
        }
    }
    let top = inner.top() + HEAD_H + HEAD_GAP + 4.0;
    let w = (inner.width() - 40.0).min(380.0);
    let x = inner.center().x - w / 2.0;
    // The card: ring and level on the left; title, bar and next reward on the right.
    let b = cas.at(1);
    let p = faded(ui.painter(), b);
    let card = Rect::from_min_size(Pos2::new(x, top + b.rise), Vec2::new(w, 84.0));
    plate::fill_bevel(&p, card, CUT, col(theme::SHADE, 0.9));
    plate::stroke_bevel(&p, card, CUT, col(theme::RULE, 1.0));
    let title = rules::title_of(h.level);
    let c = Pos2::new(card.left() + 40.0, card.center().y);
    let fill = h.fill() * motion::out_cubic(book.ring.linear());
    let r = 23.0;
    p.circle_stroke(c, r, Stroke::new(5.0_f32, col(theme::NIGHT, 1.0)));
    if fill > 0.002 {
        let steps = ((fill * 90.0).ceil() as usize).max(2);
        let pts: Vec<Pos2> = (0..=steps)
            .map(|i| {
                let a = -std::f32::consts::FRAC_PI_2
                    + std::f32::consts::TAU * fill * i as f32 / steps as f32;
                c + Vec2::new(a.cos(), a.sin()) * r
            })
            .collect();
        p.add(egui::Shape::line(
            pts,
            Stroke::new(5.0_f32, col(title.rgb, 1.0)),
        ));
    }
    plate::text(
        &p,
        c + Vec2::new(0.0, 0.5),
        Align2::CENTER_CENTER,
        &h.level.to_string(),
        display_font(20.0),
        theme::CREAM,
        1.0,
    );
    let tx = card.left() + 80.0;
    let right = card.right() - 12.0;
    plate::text(
        &p,
        Pos2::new(tx, card.top() + 15.0),
        Align2::LEFT_CENTER,
        title.name,
        display_font(18.0),
        title.rgb,
        1.0,
    );
    // The emblems opened so far, small, to the right of the title.
    let n = rules::emblems_at(h.level);
    for i in 0..rules::EMBLEMS.len() {
        let at = Pos2::new(
            right - 9.0 - (rules::EMBLEMS.len() - 1 - i) as f32 * 14.0,
            card.top() + 15.0,
        );
        let on = i < n;
        emblem(&p, at, 5.0, i, if on { title.rgb } else { theme::RULE }, on);
    }
    let bar_rect = Rect::from_min_max(
        Pos2::new(tx, card.top() + 28.0),
        Pos2::new(right, card.top() + 34.0),
    );
    bar(&p, bar_rect, h.fill());
    let xp_line = if h.level >= rules::LEVEL_CAP {
        "Top level reached".to_string()
    } else {
        format!("{} / {} XP to Level {}", h.into, h.need, h.level + 1)
    };
    plate::text(
        &p,
        Pos2::new(tx, card.top() + 44.0),
        Align2::LEFT_CENTER,
        &xp_line,
        body_font(11.5),
        theme::FAINT,
        1.0,
    );
    // The next milestone: a title, a talisman, bag room.
    if let Some(next) = rules::next_milestone(h.level + 1) {
        let lines: Vec<String> = rules::rewards_at(next)
            .iter()
            .filter(|r| !matches!(r, Reward::Stat(..)))
            .map(Reward::line)
            .collect();
        p.line_segment(
            [
                Pos2::new(tx, card.top() + 54.0),
                Pos2::new(right, card.top() + 54.0),
            ],
            Stroke::new(1.0_f32, col(theme::RULE, 0.8)),
        );
        plate::text(
            &p,
            Pos2::new(tx, card.top() + 64.0),
            Align2::LEFT_CENTER,
            &format!("Level {next}"),
            body_font(11.5),
            theme::CREAM,
            1.0,
        );
        plate::text(
            &p,
            Pos2::new(tx, card.top() + 76.0),
            Align2::LEFT_CENTER,
            &lines.join(", "),
            body_font(11.0),
            theme::FAINT,
            1.0,
        );
    }
    // The three doors.
    let doors: [(&str, &'static str, BookPage, Tip); 3] = [
        (
            "Ways to Climb",
            "quests",
            BookPage::Level(Lv::Climb),
            tip(
                "quests",
                "Ways to Climb",
                format!("{} XP", h.xp),
                "Every task that gives Hearth XP, and how much of each you have.",
                tasks::groups(profile)
                    .iter()
                    .map(|g| (g.name.to_string(), tasks::group_line(g)))
                    .collect(),
            ),
        ),
        (
            "Level Rewards",
            "star",
            BookPage::Level(Lv::Rewards),
            tip(
                "star",
                "Level Rewards",
                format!("Level {}", h.level),
                "What each level gives: stat boosts, titles, emblems, the Hearth Mark and perks.",
                Vec::new(),
            ),
        ),
        (
            "Journey",
            "map",
            BookPage::Level(Lv::Journey((h.level.saturating_sub(1) / 50).min(1) as u8)),
            tip(
                "map",
                "Journey",
                "100 levels".into(),
                "Every level from 1 to 100, and what is waiting at each.",
                Vec::new(),
            ),
        ),
    ];
    let door_step = 108.0;
    let row_w = 3.0 * door_step;
    let dx = inner.center().x - row_w / 2.0;
    let dy = card.bottom() + 8.0;
    for (i, (name, sprite_key, to, t)) in doors.into_iter().enumerate() {
        let b = cas.at(2 + i);
        let p = faded(ui.painter(), b);
        let rect = Rect::from_min_size(
            Pos2::new(
                dx + i as f32 * door_step + (door_step - SLOT) / 2.0,
                dy + b.rise,
            ),
            Vec2::splat(SLOT),
        );
        let (resp, hot, on) = hover(
            ui,
            Id::unique(("hearth_door", i)),
            rect,
            book.tip == Some(TIP_BASE + i),
        );
        let face = raised(
            &p,
            rect,
            Look {
                hot,
                press: resp.is_pointer_button_down_on(),
                gold: true,
                ..Look::default()
            },
        );
        let s = sprite_size(PX);
        sprite(
            &p,
            sprite_key,
            face.center() - Vec2::splat(s / 2.0),
            PX,
            false,
        );
        plate::text(
            &p,
            Pos2::new(rect.center().x, rect.bottom() + 12.0),
            Align2::CENTER_CENTER,
            name,
            body_font(11.5),
            if on { theme::GLOW } else { theme::CREAM },
            1.0,
        );
        if on {
            *tips = Some((rect, TIP_BASE + i, t));
        }
        if resp.clicked() {
            nav.to = Some(to);
        }
    }
    footer(ui, inner, BookPage::Main, nav, cas.at(5));
}

/// Ways to Climb: one slot per task group, with its XP bar.
#[allow(clippy::too_many_arguments)]
pub fn climb(
    ui: &mut Ui,
    inner: Rect,
    book: &Book,
    profile: &Profile,
    rp: f32,
    nav: &mut Nav,
    tips: &mut Tips,
) {
    let groups = tasks::groups(profile);
    let h = hub::hearth_level(profile);
    let cas = Cascade::new(rp, 3 + groups.len(), RISE);
    head(
        ui,
        inner,
        book,
        "Ways to Climb",
        false,
        &[("Total XP", h.xp.to_string())],
        "quests",
        rp,
        None,
    );
    let per_row = 4usize;
    let top = inner.top() + HEAD_H + HEAD_GAP + 4.0;
    let row_w = per_row as f32 * STEP_X;
    let x0 = inner.center().x - row_w / 2.0;
    for (i, g) in groups.iter().enumerate() {
        let b = cas.at(1 + i);
        let p = faded(ui.painter(), b);
        let (r, c) = (i / per_row, i % per_row);
        let rect = Rect::from_min_size(
            Pos2::new(
                x0 + c as f32 * STEP_X + (STEP_X - SLOT) / 2.0,
                top + r as f32 * (SLOT + 32.0) + b.rise,
            ),
            Vec2::splat(SLOT),
        );
        let (resp, hot, on) = hover(
            ui,
            Id::unique(("hearth_group", i)),
            rect,
            book.tip == Some(TIP_BASE + i),
        );
        let face = raised(
            &p,
            rect,
            Look {
                hot,
                press: resp.is_pointer_button_down_on(),
                gold: g.xp() > 0,
                ..Look::default()
            },
        );
        let s = sprite_size(PX);
        sprite(
            &p,
            g.sprite,
            face.center() - Vec2::splat(s / 2.0),
            PX,
            false,
        );
        plate::text(
            &p,
            Pos2::new(rect.center().x, rect.bottom() + 11.0),
            Align2::CENTER_CENTER,
            g.name,
            body_font(11.0),
            if on { theme::GLOW } else { theme::CREAM },
            1.0,
        );
        let fillf = match g.max() {
            0 => 0.0,
            m => g.xp() as f32 / m as f32,
        };
        bar(
            &p,
            Rect::from_center_size(
                Pos2::new(rect.center().x, rect.bottom() + 22.0),
                Vec2::new(SLOT + 8.0, 5.0),
            ),
            fillf,
        );
        if on {
            let lines = g
                .tasks
                .iter()
                .map(|t| (t.name.to_string(), format!("{} XP", t.xp)))
                .collect();
            *tips = Some((
                rect,
                TIP_BASE + i,
                tip(g.sprite, g.name, tasks::group_line(g), g.blurb, lines),
            ));
        }
        if resp.clicked() {
            nav.to = Some(BookPage::Level(Lv::Group(i as u8)));
        }
    }
    footer(
        ui,
        inner,
        BookPage::Tile(Tile::Level),
        nav,
        cas.at(2 + groups.len()),
    );
}

/// One task group's page: each task with its rule, what it has given and the most it can give.
#[allow(clippy::too_many_arguments)]
pub fn group(
    ui: &mut Ui,
    inner: Rect,
    book: &Book,
    profile: &Profile,
    index: u8,
    rp: f32,
    nav: &mut Nav,
) {
    let groups = tasks::groups(profile);
    let Some(g) = groups.get(index as usize) else {
        nav.to = Some(BookPage::Level(Lv::Climb));
        return;
    };
    let cas = Cascade::new(rp, 4, RISE);
    head(
        ui,
        inner,
        book,
        g.name,
        false,
        &[("Earned", format!("{} XP", g.xp()))],
        g.sprite,
        rp,
        None,
    );
    let b = cas.at(1);
    let p = faded(ui.painter(), b);
    let w = (inner.width() - 40.0).min(380.0);
    let x = inner.center().x - w / 2.0;
    let top = inner.top() + HEAD_H + HEAD_GAP + 6.0;
    let rows_h = g.tasks.len() as f32 * 34.0 + 34.0;
    let card = Rect::from_min_size(Pos2::new(x, top + b.rise), Vec2::new(w, rows_h));
    plate::fill_bevel(&p, card, CUT, col(theme::SHADE, 0.9));
    plate::stroke_bevel(&p, card, CUT, col(theme::RULE, 1.0));
    plate::text(
        &p,
        Pos2::new(card.left() + 12.0, card.top() + 16.0),
        Align2::LEFT_CENTER,
        g.blurb,
        body_font(12.0),
        theme::FAINT,
        1.0,
    );
    let mut y = card.top() + 30.0;
    for t in &g.tasks {
        plate::text(
            &p,
            Pos2::new(card.left() + 12.0, y + 6.0),
            Align2::LEFT_CENTER,
            t.name,
            body_font(13.0),
            theme::CREAM,
            1.0,
        );
        let amount = if t.max > 0 {
            format!("{} / {} XP", t.xp.min(t.max), t.max)
        } else {
            format!("{} XP", t.xp)
        };
        plate::text(
            &p,
            Pos2::new(card.right() - 12.0, y + 6.0),
            Align2::RIGHT_CENTER,
            &amount,
            body_font(12.0),
            theme::CREAM,
            1.0,
        );
        plate::text(
            &p,
            Pos2::new(card.left() + 12.0, y + 17.0),
            Align2::LEFT_CENTER,
            &t.rule,
            body_font(10.5),
            theme::FAINT,
            1.0,
        );
        let f = if t.max > 0 {
            t.xp as f32 / t.max as f32
        } else {
            0.0
        };
        bar(
            &p,
            Rect::from_min_max(
                Pos2::new(card.left() + 12.0, y + 25.0),
                Pos2::new(card.right() - 12.0, y + 29.0),
            ),
            f,
        );
        y += 34.0;
    }
    footer(ui, inner, BookPage::Level(Lv::Climb), nav, cas.at(2));
}

/// Level Rewards: the five categories.
#[allow(clippy::too_many_arguments)]
pub fn rewards_home(
    ui: &mut Ui,
    inner: Rect,
    book: &Book,
    profile: &Profile,
    rp: f32,
    nav: &mut Nav,
    tips: &mut Tips,
) {
    let level = profile.hearth.level.max(hub::hearth_level(profile).level);
    let cas = Cascade::new(rp, 3 + KINDS.len(), RISE);
    head(
        ui,
        inner,
        book,
        "Level Rewards",
        false,
        &[("Level", level.to_string())],
        "star",
        rp,
        None,
    );
    let top = inner.top() + HEAD_H + HEAD_GAP + 14.0;
    let row_w = KINDS.len() as f32 * STEP_X;
    let x0 = inner.center().x - row_w / 2.0;
    for (i, (name, sprite_key, blurb)) in KINDS.iter().enumerate() {
        let b = cas.at(1 + i);
        let p = faded(ui.painter(), b);
        let rect = Rect::from_min_size(
            Pos2::new(x0 + i as f32 * STEP_X + (STEP_X - SLOT) / 2.0, top + b.rise),
            Vec2::splat(SLOT),
        );
        let (resp, hot, on) = hover(
            ui,
            Id::unique(("hearth_kind", i)),
            rect,
            book.tip == Some(TIP_BASE + i),
        );
        let face = raised(
            &p,
            rect,
            Look {
                hot,
                press: resp.is_pointer_button_down_on(),
                gold: true,
                ..Look::default()
            },
        );
        let s = sprite_size(PX);
        sprite(
            &p,
            sprite_key,
            face.center() - Vec2::splat(s / 2.0),
            PX,
            false,
        );
        plate::text(
            &p,
            Pos2::new(rect.center().x, rect.bottom() + 12.0),
            Align2::CENTER_CENTER,
            name,
            body_font(11.0),
            if on { theme::GLOW } else { theme::CREAM },
            1.0,
        );
        if on {
            *tips = Some((
                rect,
                TIP_BASE + i,
                tip(
                    sprite_key,
                    name,
                    format!("Level {level}"),
                    blurb,
                    Vec::new(),
                ),
            ));
        }
        if resp.clicked() {
            nav.to = Some(BookPage::Level(Lv::Kind(i as u8)));
        }
    }
    footer(
        ui,
        inner,
        BookPage::Tile(Tile::Level),
        nav,
        cas.at(2 + KINDS.len()),
    );
}

/// One row of a reward list: the level it comes at, and its words.
struct Row {
    level: u32,
    text: String,
    ink: Option<Rgb>,
    emblem: Option<usize>,
}

fn rows_of(kind: u8) -> Vec<Row> {
    match kind {
        0 => {
            // Each stat boost, with every level it comes at.
            let mut by: Vec<(orvale_core::stats::Stat, f32, Vec<u32>)> = Vec::new();
            for n in 1..=rules::LEVEL_CAP {
                for r in rules::rewards_at(n) {
                    if let Reward::Stat(s, v) = r {
                        match by.iter_mut().find(|e| e.0 == s && e.1 == v) {
                            Some(e) => e.2.push(n),
                            None => by.push((s, v, vec![n])),
                        }
                    }
                }
            }
            by.into_iter()
                .map(|(s, v, at)| Row {
                    level: at[0],
                    text: if at.len() == rules::LEVEL_CAP as usize {
                        format!("{} at every level", orvale_core::stats::line_text(s, v))
                    } else {
                        let list: Vec<String> = at.iter().take(6).map(|n| n.to_string()).collect();
                        format!(
                            "{} at {}{}",
                            orvale_core::stats::line_text(s, v),
                            list.join(", "),
                            if at.len() > 6 { " and on" } else { "" }
                        )
                    },
                    ink: None,
                    emblem: None,
                })
                .collect()
        }
        1 => rules::TITLES
            .iter()
            .map(|t| Row {
                level: t.from,
                text: t.name.to_string(),
                ink: Some(t.rgb),
                emblem: None,
            })
            .collect(),
        2 => rules::EMBLEMS
            .iter()
            .enumerate()
            .map(|(i, (n, l))| Row {
                level: *l,
                text: n.to_string(),
                ink: Some(rules::title_of(*l).rgb),
                emblem: Some(i),
            })
            .collect(),
        3 => rules::MARK_AT
            .iter()
            .enumerate()
            .map(|(i, l)| {
                let name = orvale_core::gameplay::data::item(rules::MARK_KEYS[i])
                    .map_or("Hearth Mark", |d| d.name);
                let per: Vec<String> = rules::mark_per_level(i as u8 + 1)
                    .iter()
                    .map(|(s, v)| format!("{v} {}", s.name()))
                    .collect();
                Row {
                    level: *l,
                    text: format!("{name}: {} per level", per.join(", ")),
                    ink: None,
                    emblem: None,
                }
            })
            .collect(),
        _ => {
            let mut v: Vec<Row> = rules::ROOM_AT
                .iter()
                .map(|l| Row {
                    level: *l,
                    text: format!("+{} Talismans bag room", rules::ROOM_STEP),
                    ink: None,
                    emblem: None,
                })
                .collect();
            v.push(Row {
                level: 5,
                text: "An Experience Bottle at 5, 15, 25 and on".into(),
                ink: None,
                emblem: None,
            });
            v.sort_by_key(|r| r.level);
            v
        }
    }
}

/// One reward category's page: its rows in a card, reached ones green, the next yellow, the rest red.
#[allow(clippy::too_many_arguments)]
pub fn kind(
    ui: &mut Ui,
    inner: Rect,
    book: &Book,
    profile: &Profile,
    index: u8,
    rp: f32,
    nav: &mut Nav,
) {
    let level = profile.hearth.level.max(hub::hearth_level(profile).level);
    let (name, sprite_key, blurb) = KINDS[(index as usize).min(KINDS.len() - 1)];
    let cas = Cascade::new(rp, 4, RISE);
    head(
        ui,
        inner,
        book,
        name,
        false,
        &[("Level", level.to_string())],
        sprite_key,
        rp,
        None,
    );
    let rows = rows_of(index);
    let b = cas.at(1);
    let p = faded(ui.painter(), b);
    let w = (inner.width() - 40.0).min(400.0);
    let x = inner.center().x - w / 2.0;
    let top = inner.top() + HEAD_H + HEAD_GAP + 6.0;
    // Long lists (titles, emblems) run in two columns so they fit above the Back and Close slots.
    let cols = if rows.len() > 7 { 2 } else { 1 };
    let per_col = rows.len().div_ceil(cols);
    let row_h = 17.0;
    let card = Rect::from_min_size(
        Pos2::new(x, top + b.rise),
        Vec2::new(w, 30.0 + per_col as f32 * row_h + 4.0),
    );
    plate::fill_bevel(&p, card, CUT, col(theme::SHADE, 0.9));
    plate::stroke_bevel(&p, card, CUT, col(theme::RULE, 1.0));
    plate::text(
        &p,
        Pos2::new(card.left() + 12.0, card.top() + 15.0),
        Align2::LEFT_CENTER,
        blurb,
        body_font(11.5),
        theme::FAINT,
        1.0,
    );
    let next = rows.iter().position(|r| r.level > level);
    for (i, r) in rows.iter().enumerate() {
        let (cx, ci) = (i / per_col, i % per_col);
        let y = card.top() + 36.0 + ci as f32 * row_h;
        let left = card.left() + cx as f32 * (w / cols as f32);
        let state = if r.level <= level {
            LEVEL_DONE
        } else if Some(i) == next {
            LEVEL_NOW
        } else {
            LEVEL_LOCKED
        };
        plate::text(
            &p,
            Pos2::new(left + 12.0, y),
            Align2::LEFT_CENTER,
            &format!("Lv {}", r.level),
            body_font(12.0),
            state,
            1.0,
        );
        let mut tx = left + 56.0;
        if let Some(e) = r.emblem {
            emblem(
                &p,
                Pos2::new(tx + 5.0, y),
                5.0,
                e,
                r.ink.unwrap_or(theme::CREAM),
                r.level <= level,
            );
            tx += 18.0;
        }
        let ink = if r.level <= level {
            r.ink.unwrap_or(theme::CREAM)
        } else {
            theme::FAINT
        };
        plate::text(
            &p,
            Pos2::new(tx, y),
            Align2::LEFT_CENTER,
            &r.text,
            body_font(12.0),
            ink,
            1.0,
        );
    }
    footer(ui, inner, BookPage::Level(Lv::Rewards), nav, cas.at(2));
}

/// The Journey: levels 1 to 100 in four pages of 25, as a 5 by 5 grid of slots.
#[allow(clippy::too_many_arguments)]
pub fn journey(
    ui: &mut Ui,
    inner: Rect,
    book: &Book,
    profile: &Profile,
    page: u8,
    rp: f32,
    nav: &mut Nav,
    tips: &mut Tips,
) {
    let page = page.min(1);
    let level = profile.hearth.level.max(hub::hearth_level(profile).level);
    let cas = Cascade::new(rp, 4 + 50, RISE);
    head(
        ui,
        inner,
        book,
        "Journey",
        false,
        &[
            ("Level", level.to_string()),
            (
                "Levels",
                format!("{} to {}", page as u32 * 50 + 1, page as u32 * 50 + 50),
            ),
        ],
        "map",
        rp,
        None,
    );
    let (s, pitch) = (27.0, 31.0);
    let row_w = 10.0 * pitch - (pitch - s);
    let x0 = inner.center().x - row_w / 2.0;
    let top = inner.top() + HEAD_H + HEAD_GAP + 6.0;
    for i in 0..50usize {
        let n = page as u32 * 50 + i as u32 + 1;
        let b = cas.at(1 + i);
        let p = faded(ui.painter(), b);
        let rect = Rect::from_min_size(
            Pos2::new(
                x0 + (i % 10) as f32 * pitch,
                top + (i / 10) as f32 * pitch + b.rise,
            ),
            Vec2::splat(s),
        );
        let (resp, hot, on) = hover(
            ui,
            Id::unique(("hearth_lv", n)),
            rect,
            book.tip == Some(TIP_BASE + i),
        );
        let reached = n <= level;
        let current = n == level + 1;
        let state = if reached {
            LEVEL_DONE
        } else if current {
            LEVEL_NOW
        } else {
            LEVEL_LOCKED
        };
        let big = rules::rewards_at(n)
            .iter()
            .any(|r| !matches!(r, Reward::Stat(..)));
        let face = raised(
            &p,
            rect,
            Look {
                hot,
                press: resp.is_pointer_button_down_on(),
                gold: reached || current,
                warm: reached,
                locked: !reached && !current,
                status: Some(state),
                small: true,
                ..Look::default()
            },
        );
        let ink = if big { rgb_chip(n) } else { theme::CREAM };
        plate::text(
            &p,
            face.center(),
            Align2::CENTER_CENTER,
            &n.to_string(),
            body_font(11.0),
            if reached || current {
                theme::CREAM
            } else {
                theme::FAINT
            },
            1.0,
        );
        if big {
            emblem(
                &p,
                Pos2::new(face.right() - 4.0, face.top() + 4.0),
                2.2,
                (n / 10).clamp(1, 10) as usize - 1,
                ink,
                reached,
            );
        }
        if on {
            let lines: Vec<(String, String)> = rules::rewards_at(n)
                .iter()
                .map(|r| ("Reward".to_string(), r.line()))
                .collect();
            let tag = if reached {
                "Reached"
            } else if current {
                "Next"
            } else {
                "Locked"
            };
            let mut t = tip(
                "level",
                &format!("Level {n}"),
                tag.into(),
                rules::title_of(n).name,
                lines,
            );
            t.accent = Some(state);
            t.hint = String::new();
            *tips = Some((rect, TIP_BASE + i, t));
        }
    }
    let next = BookPage::Level(Lv::Journey((page + 1) % 2));
    footer_slots(
        ui,
        inner,
        &[
            FootSlot::Back(BookPage::Tile(Tile::Level)),
            FootSlot::Switch(next, "Next levels"),
            FootSlot::Close,
        ],
        nav,
        cas.at(2 + 50),
    );
}

/// An emblem, drawn in code in a box of half-size `r` centred on `c`: a spark, a leaf, a wave, a peak, a moon, a
/// star, a flame, a cairn, a crown, a sun. Locked ones are an outline only.
pub fn emblem(p: &Painter, c: Pos2, r: f32, kind: usize, ink: Rgb, on: bool) {
    let colr = col(ink, if on { 1.0 } else { 0.55 });
    let s = Stroke::new(1.2_f32, colr);
    let at = |x: f32, y: f32| c + Vec2::new(x, y) * r;
    let poly = |pts: Vec<Pos2>| {
        if on {
            p.add(egui::Shape::convex_polygon(pts, colr, s));
        } else {
            p.add(egui::Shape::closed_line(pts, s));
        }
    };
    match kind {
        0 => poly(vec![
            at(0.0, -1.0),
            at(0.3, -0.3),
            at(1.0, 0.0),
            at(0.3, 0.3),
            at(0.0, 1.0),
            at(-0.3, 0.3),
            at(-1.0, 0.0),
            at(-0.3, -0.3),
        ]),
        1 => poly(vec![
            at(0.0, -1.0),
            at(0.8, 0.0),
            at(0.0, 1.0),
            at(-0.8, 0.0),
        ]),
        2 => {
            let pts = vec![
                at(-1.0, 0.3),
                at(-0.5, -0.4),
                at(0.0, 0.3),
                at(0.5, -0.4),
                at(1.0, 0.3),
            ];
            p.add(egui::Shape::line(pts, Stroke::new(1.6_f32, colr)));
        }
        3 => poly(vec![at(0.0, -1.0), at(1.0, 0.9), at(-1.0, 0.9)]),
        4 => {
            p.circle_stroke(c, r, s);
            if on {
                p.circle_filled(c, r * 0.8, colr);
                p.circle_filled(
                    c + Vec2::new(r * 0.45, -r * 0.2),
                    r * 0.7,
                    col(theme::SHADE, 1.0),
                );
            }
        }
        5 => {
            let pts: Vec<Pos2> = (0..10)
                .map(|i| {
                    let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::TAU / 10.0;
                    let rr = if i % 2 == 0 { 1.0 } else { 0.45 };
                    at(a.cos() * rr, a.sin() * rr)
                })
                .collect();
            poly(pts);
        }
        6 => poly(vec![
            at(0.1, -1.0),
            at(0.8, 0.1),
            at(0.5, 0.9),
            at(-0.5, 0.9),
            at(-0.8, 0.1),
            at(-0.2, -0.3),
        ]),
        7 => {
            for (i, w) in [1.0_f32, 0.7, 0.4].iter().enumerate() {
                let rect = Rect::from_center_size(
                    at(0.0, 0.7 - i as f32 * 0.7),
                    Vec2::new(w * r * 2.0, r * 0.6),
                );
                if on {
                    p.rect_filled(rect, 0.0, colr);
                } else {
                    p.rect_stroke(rect, 0.0, s, egui::StrokeKind::Middle);
                }
            }
        }
        8 => poly(vec![
            at(-1.0, 0.8),
            at(-1.0, -0.6),
            at(-0.4, 0.0),
            at(0.0, -0.9),
            at(0.4, 0.0),
            at(1.0, -0.6),
            at(1.0, 0.8),
        ]),
        _ => {
            p.circle_stroke(c, r * 0.55, s);
            if on {
                p.circle_filled(c, r * 0.55, colr);
            }
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0;
                let d = Vec2::new(a.cos(), a.sin());
                p.line_segment([c + d * r * 0.8, c + d * r * 1.15], s);
            }
        }
    }
}
