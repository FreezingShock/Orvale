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

/// The sprite keys of the emblems' glyphs, in `rules::EMBLEMS` order.
const EMBLEM_KEYS: [&str; 10] = [
    "glyph_E029",
    "glyph_E02B",
    "glyph_E021",
    "glyph_E053",
    "glyph_E020",
    "glyph_E01C",
    "glyph_E012",
    "glyph_E067",
    "glyph_E01A",
    "glyph_E030",
];
const SLOT: f32 = 38.0;
const STEP_X: f32 = 76.0;
const TIP_BASE: usize = 400;
const KINDS: [(&str, &str, &str); 5] = [
    (
        "Stat Boosts",
        "glyph_E010",
        "A steady lift to your stats at every level.",
    ),
    (
        "Titles",
        "level",
        "A new title and its colour every ten levels.",
    ),
    (
        "Emblems",
        "glyph_E044",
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

/// The top of content `h` tall, centred between the page's header and its Back and Close slots.
fn mid(inner: Rect, h: f32) -> f32 {
    let (a, b) = (inner.top() + HEAD_H + HEAD_GAP, inner.bottom() - FOOT_H);
    a + ((b - a - h) / 2.0).max(2.0)
}

fn tip(
    sprite: &'static str,
    name: &str,
    tag: String,
    blurb: &str,
    lines: Vec<(String, String)>,
) -> Tip {
    Tip {
            tag2: None,
            counts: Vec::new(),
            bar2: None,
            bar_rgb: None,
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
    let top = mid(inner, 84.0 + 8.0 + SLOT + 16.0);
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
    // The emblem worn, to the right of the title (chosen on Level Rewards, Emblems).
    if let Some(e) = rules::worn_emblem(profile.hearth.emblem, h.level) {
        emblem(
            &p,
            Pos2::new(right - 9.0, card.top() + 15.0),
            e,
            title.rgb,
            true,
        );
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
            "glyph_E068",
            BookPage::Level(Lv::Rewards),
            tip(
                "glyph_E068",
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
    let top = mid(inner, 2.0 * SLOT + 64.0 + 6.0);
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
    let rows_h = g.tasks.len() as f32 * 34.0 + 34.0;
    let top = mid(inner, rows_h);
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
        "glyph_E068",
        rp,
        None,
    );
    let top = mid(inner, SLOT + 26.0);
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
            .map(|(i, (n, l, _))| Row {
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
    tips: &mut Tips,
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
    if index == 2 {
        emblem_grid(ui, inner, book, profile, level, blurb, &cas, nav, tips);
        return;
    }
    let rows = rows_of(index);
    let b = cas.at(1);
    let p = faded(ui.painter(), b);
    let w = (inner.width() - 40.0).min(400.0);
    let x = inner.center().x - w / 2.0;
    // Long lists (titles) run in two columns so they fit above the Back and Close slots.
    let cols = if rows.len() > 7 { 2 } else { 1 };
    let per_col = rows.len().div_ceil(cols);
    let row_h = 17.0;
    let top = mid(inner, 30.0 + per_col as f32 * row_h + 4.0);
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
                Pos2::new(tx + 7.0, y),
                e,
                r.ink.unwrap_or(theme::CREAM),
                r.level <= level,
            );
            tx += 20.0;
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

/// An emblem: its glyph (`rules::EMBLEMS`) in the title's colour, drawn at the glyph's own 14 pixel size and centred on
/// `c`. Locked ones are dimmed.
pub fn emblem(p: &Painter, c: Pos2, kind: usize, ink: Rgb, on: bool) {
    let code = rules::EMBLEMS[kind.min(rules::EMBLEMS.len() - 1)].2;
    let tint = if on {
        ink
    } else {
        lerp(ink, theme::SHADE, 0.6)
    };
    terrane_app::menu::sprite::draw_mono_centred(p, orvale_core::glyphs::glyph(code), tint, c, 1.0);
}

/// The Emblems page: the ten emblems as slots. A click on an open one wears it (it shows beside your title); the
/// worn one has a cream edge.
#[allow(clippy::too_many_arguments)]
fn emblem_grid(
    ui: &mut Ui,
    inner: Rect,
    book: &Book,
    profile: &Profile,
    level: u32,
    blurb: &str,
    cas: &Cascade,
    nav: &mut Nav,
    tips: &mut Tips,
) {
    let worn = rules::worn_emblem(profile.hearth.emblem, level);
    let ink = rules::title_of(level).rgb;
    let (s, pitch_x, pitch_y) = (36.0, 66.0, 62.0);
    let top = mid(inner, 2.0 * pitch_y - 8.0 + 16.0);
    let x0 = inner.center().x - (5.0 * pitch_x - (pitch_x - s)) / 2.0;
    let p0 = ui.painter().clone();
    plate::text(
        &p0,
        Pos2::new(inner.center().x, top - 6.0),
        Align2::CENTER_CENTER,
        blurb,
        body_font(11.5),
        theme::FAINT,
        1.0,
    );
    for (i, (name, at_level, _)) in rules::EMBLEMS.iter().enumerate() {
        let b = cas.at(1 + i.min(3));
        let p = faded(ui.painter(), b);
        let open = level >= *at_level;
        let rect = Rect::from_min_size(
            Pos2::new(
                x0 + (i % 5) as f32 * pitch_x,
                top + 6.0 + (i / 5) as f32 * pitch_y + b.rise,
            ),
            Vec2::splat(s),
        );
        let (resp, hot, on) = hover(
            ui,
            Id::unique(("hearth_emblem", i)),
            rect,
            book.tip == Some(TIP_BASE + i),
        );
        let state = if open { LEVEL_DONE } else { LEVEL_LOCKED };
        let face = raised(
            &p,
            rect,
            Look {
                hot,
                press: resp.is_pointer_button_down_on(),
                gold: open,
                warm: open,
                locked: !open,
                status: Some(state),
                small: true,
                ..Look::default()
            },
        );
        emblem(&p, face.center(), i, ink, open);
        if !open {
            lock(&p, Pos2::new(face.right() - 6.0, face.top() + 6.0));
        }
        if worn == Some(i) {
            plate::stroke_bevel(&p, face.expand(2.5), 6.0, col(theme::CREAM, 0.9));
        }
        plate::text(
            &p,
            Pos2::new(rect.center().x, rect.bottom() + 12.0),
            Align2::CENTER_CENTER,
            name,
            body_font(11.0),
            if open { theme::CREAM } else { theme::FAINT },
            1.0,
        );
        if on {
            let mut t = tip(
                EMBLEM_KEYS[i],
                name,
                if worn == Some(i) {
                    "Worn".into()
                } else if open {
                    "Open".into()
                } else {
                    "Locked".into()
                },
                "Shown beside your title.",
                vec![("Opens at".into(), format!("Level {at_level}"))],
            );
            t.accent = Some(state);
            t.hint = if open {
                "Click to wear!".into()
            } else {
                String::new()
            };
            *tips = Some((rect, TIP_BASE + i, t));
        }
        if resp.clicked() && open {
            nav.emblem = Some(i);
        }
    }
    footer(ui, inner, BookPage::Level(Lv::Rewards), nav, cas.at(4));
}
