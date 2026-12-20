//! The Calendar page: the year as a ribbon of four seasons, the chosen season's days as a grid, and the chosen day's
//! card beside it. A strip along the bottom reads the clock, the moon and the crops.
//!
//! - **Ribbon:** Spring, Summer, Autumn and Winter, each in its colour, with a mark at today. A click shows that season
//!   (the one in progress, or the next one of that name).
//! - **Grid:** the season's 24 days. Today is lit, past days are dimmed, a festival day has a gold edge, and each event
//!   is a coloured mark along the foot of its day; the legend under the grid names the colours. A click picks a day.
//! - **Day card:** the date and how far away it is, its events with what they are, and for a festival the quest that
//!   goes with it (a click opens it on the Quests page). A quiet day names the next event instead.
//!
//! The days and events come from `orvale_core::calendar`, which reads the world clock the window sets each frame
//! (`hub::now`). Hovering a season, a day or the quest link shows the shared tooltip.

use super::*;
use orvale_core::calendar::{self as data, Day, Event, Kind};
use orvale_core::hub::quests;
use orvale_core::seasons;

const COLS_DAYS: usize = 8;
const CELL_W: f32 = 30.0;
const CELL_H: f32 = 24.0;
const CELL_GAP: f32 = 3.0;
const GRID_W: f32 = COLS_DAYS as f32 * CELL_W + (COLS_DAYS as f32 - 1.0) * CELL_GAP;
const GRID_ROWS: usize = 3;
const GRID_H: f32 = GRID_ROWS as f32 * CELL_H + (GRID_ROWS as f32 - 1.0) * CELL_GAP;
const RIBBON_H: f32 = 18.0;
const RIBBON_GAP: f32 = 7.0;
const LEGEND_H: f32 = 12.0;
const LEGEND_GAP: f32 = 6.0;
/// The day card beside the grid.
const CARD_W: f32 = 206.0;
const GAP_X: f32 = 14.0;
const STRIP_H: f32 = 14.0;
/// Tooltip indices: the days, the seasons, the quest link.
const DAY_TIP: usize = 100;
const SEASON_TIP: usize = 140;
const QUEST_TIP: usize = 150;
/// The kinds in the legend's order.
const KINDS: [Kind; 4] = [
    Kind::Festival,
    Kind::Market,
    Kind::FullMoon,
    Kind::NewSeason,
];

fn day_name(day: u64) -> String {
    let (season, d) = data::locate(day);
    format!("{}, Day {}", seasons::NAMES[season as usize], d + 1)
}

fn day_tip(day: &Day) -> Tip {
    let (season, _) = data::locate(day.day);
    let mut lines: Vec<(String, String)> = day
        .events
        .iter()
        .map(|e| (e.kind.label().to_string(), e.name.clone()))
        .collect();
    if lines.is_empty() {
        lines.push(("Events".into(), "None".into()));
    }
    Tip {
        tag2: None,
        counts: Vec::new(),
        bar2: None,
        bar_rgb: None,
        sprite: day
            .events
            .first()
            .map_or("calendar", |e| e.kind.sprite(season)),
        name: day_name(day.day),
        tag: tag_of(day),
        blurb: day
            .events
            .first()
            .map_or("A quiet day.", |e| e.blurb)
            .into(),
        lines,
        hint: "Click to show the day".into(),
        accent: day.events.first().map(|e| e.kind.colour()),
        item: None,
        bar: None,
        rewards: Vec::new(),
    }
}

/// "Today", "Past" or "In 5 days" for a day.
fn tag_of(day: &Day) -> String {
    if day.today {
        "Today".into()
    } else if day.past {
        "Past".into()
    } else {
        data::when(day.day - hub::now().day_count())
    }
}

/// The festival quest that goes with a season's festival, if one is written.
fn festival_quest(season: u32) -> Option<&'static quests::Quest> {
    quests::ALL.iter().find(|q| q.season == Some(season))
}

pub fn view(
    ui: &mut Ui,
    inner: Rect,
    book: &Book,
    profile: &Profile,
    rp: f32,
    nav: &mut Nav,
    tips: &mut Tips,
) {
    let spec = tile_spec(Tile::Calendar, profile);
    let now = hub::now();
    let (clock, ampm) = seasons::clock(now.hour());
    let cas = Cascade::new(rp, 6, RISE);
    let h = head(
        ui,
        inner,
        book,
        &spec.title,
        false,
        &[("Time", format!("{clock} {ampm}"))],
        spec.key,
        rp,
        spec.hue,
    );
    if h.icon_on {
        if let Some(t) = spec.icon_tip {
            *tips = Some((h.icon, HEAD_ICON, t));
        }
    }
    let today_season = now.season(&seasons::calendar());
    let shown = book.cal_season.get().unwrap_or(today_season) % 4;
    let grid = data::grid_for(&now, shown);
    let chosen = book
        .cal_day
        .get()
        .and_then(|d| grid.iter().position(|g| g.day == d))
        .or_else(|| grid.iter().position(|g| g.today))
        .unwrap_or(0);

    let top0 = inner.top() + HEAD_H + HEAD_GAP + 2.0;
    let bottom = inner.bottom() - FOOT_H - STRIP_H - 4.0;
    let used = RIBBON_H + RIBBON_GAP + GRID_H + LEGEND_GAP + LEGEND_H;
    let top = top0 + ((bottom - top0 - used) * 0.35).max(0.0);
    let total_w = GRID_W + GAP_X + CARD_W;
    let x0 = inner.center().x - total_w / 2.0;

    ribbon(
        ui,
        book,
        Rect::from_min_size(Pos2::new(x0, top), Vec2::new(total_w, RIBBON_H)),
        shown,
        cas.at(0),
        tips,
    );
    let grid_top = top + RIBBON_H + RIBBON_GAP;
    days(
        ui,
        book,
        &grid,
        chosen,
        Pos2::new(x0, grid_top),
        cas.at(1),
        tips,
    );
    legend(ui, Pos2::new(x0, grid_top + GRID_H + LEGEND_GAP), cas.at(2));
    if let Some(day) = grid.get(chosen) {
        let card = Rect::from_min_size(
            Pos2::new(x0 + GRID_W + GAP_X, grid_top),
            Vec2::new(CARD_W, GRID_H + LEGEND_GAP + LEGEND_H),
        );
        day_card(ui, book, day, card, cas.at(3), nav, tips);
    }
    strip(
        ui,
        inner,
        Pos2::new(
            inner.center().x,
            inner.bottom() - FOOT_H - STRIP_H / 2.0 - 1.0,
        ),
        cas.at(4),
    );
    footer(ui, inner, BookPage::Main, nav, cas.at(5));
}

/// The year: four seasons side by side in their colours, the shown one bright, with a mark at today's place.
fn ribbon(ui: &Ui, book: &Book, r: Rect, shown: u32, b: Beat, tips: &mut Tips) {
    let p = faded(ui.painter(), b);
    let r = r.translate(Vec2::new(0.0, b.rise));
    let now = hub::now();
    let cal = seasons::calendar();
    let today = now.season(&cal);
    let gap = 4.0;
    let w = (r.width() - 3.0 * gap) / 4.0;
    for s in 0..4u32 {
        let seg = Rect::from_min_size(
            Pos2::new(r.left() + s as f32 * (w + gap), r.top()),
            Vec2::new(w, r.height()),
        );
        let (resp, hot, on) = hover(
            ui,
            Id::unique(("cal_season", s)),
            seg,
            book.tip == Some(SEASON_TIP + s as usize),
        );
        let tint = seasons::COLOURS[s as usize];
        let lit = s == shown;
        plate::fill_bevel(
            &p,
            seg,
            SHARP_CUT,
            col(tint, if lit { 0.42 } else { 0.14 + 0.12 * hot }),
        );
        plate::stroke_bevel(
            &p,
            seg,
            SHARP_CUT,
            col(
                lerp(tint, theme::GLOW, hot * 0.5),
                if lit { 1.0 } else { 0.55 },
            ),
        );
        plate::text(
            &p,
            seg.center(),
            Align2::CENTER_CENTER,
            seasons::NAMES[s as usize],
            body_font(12.0),
            if lit {
                theme::CREAM
            } else {
                lerp(theme::FAINT, theme::CREAM, hot)
            },
            1.0,
        );
        if s == today {
            // Today's place in its season: a small cream notch on the segment's foot.
            let f = (now.day_of_season(&cal) as f32 + now.hour() as f32 / 24.0)
                / cal.season_days as f32;
            let x = seg.left() + 3.0 + (seg.width() - 6.0) * f;
            let tri = vec![
                Pos2::new(x, seg.bottom() - 4.0),
                Pos2::new(x - 4.0, seg.bottom() + 2.0),
                Pos2::new(x + 4.0, seg.bottom() + 2.0),
            ];
            p.add(egui::Shape::convex_polygon(
                tri,
                col(theme::CREAM, 1.0),
                Stroke::NONE,
            ));
        }
        if on {
            let ahead = (s + 4 - today) % 4;
            let starts = if ahead == 0 {
                "Now".to_string()
            } else {
                data::when(
                    (cal.season_days - now.day_of_season(&cal)) as u64
                        + (ahead as u64 - 1) * cal.season_days as u64,
                )
            };
            *tips = Some((
                seg,
                SEASON_TIP + s as usize,
                Tip {
                    tag2: None,
                    counts: Vec::new(),
                    bar2: None,
                    bar_rgb: None,
                    sprite: Kind::Festival.sprite(s),
                    name: seasons::NAMES[s as usize].into(),
                    tag: starts.clone(),
                    blurb: "Click to show its days.".into(),
                    lines: vec![
                        ("Starts".into(), starts),
                        ("Ends with".into(), data::FESTIVALS[s as usize].into()),
                        ("Days".into(), cal.season_days.to_string()),
                    ],
                    hint: String::new(),
                    accent: Some(tint),
                    item: None,
                    bar: None,
                    rewards: Vec::new(),
                },
            ));
        }
        if resp.clicked() && !lit {
            book.cal_season.set(Some(s));
            book.cal_day.set(None);
        }
    }
}

/// The season's days: eight to a row, each with its number and a mark per event.
fn days(ui: &Ui, book: &Book, grid: &[Day], chosen: usize, at: Pos2, b: Beat, tips: &mut Tips) {
    let p = faded(ui.painter(), b);
    for (i, day) in grid.iter().enumerate() {
        let pos = Pos2::new(
            at.x + (i % COLS_DAYS) as f32 * (CELL_W + CELL_GAP),
            at.y + b.rise + (i / COLS_DAYS) as f32 * (CELL_H + CELL_GAP),
        );
        let rect = Rect::from_min_size(pos, Vec2::new(CELL_W, CELL_H));
        let (resp, hot, on) = hover(
            ui,
            Id::unique(("cal_day", i)),
            rect,
            book.tip == Some(DAY_TIP + i),
        );
        let q = if day.past {
            let mut q = p.clone();
            q.multiply_opacity(0.5);
            q
        } else {
            p.clone()
        };
        let festival = day.events.iter().any(|e| e.kind == Kind::Festival);
        let face = raised(
            &q,
            rect,
            Look {
                hot,
                press: resp.is_pointer_button_down_on(),
                gold: day.today,
                warm: day.today,
                status: festival.then_some(Kind::Festival.colour()),
                small: true,
                ..Look::default()
            },
        );
        plate::text(
            &q,
            Pos2::new(face.center().x, face.center().y - 2.5),
            Align2::CENTER_CENTER,
            &day.number.to_string(),
            body_font(12.5),
            if day.today || i == chosen {
                theme::CREAM
            } else {
                theme::FAINT
            },
            1.0,
        );
        // One mark per event along the foot, in the kind's colour: a small diamond.
        let n = day.events.len().min(3);
        for (k, e) in day.events.iter().take(n).enumerate() {
            let c = Pos2::new(
                face.center().x + (k as f32 - (n as f32 - 1.0) / 2.0) * 7.0,
                face.bottom() - 4.5,
            );
            diamond(&q, c, 2.6, e.kind.colour());
        }
        if i == chosen {
            plate::stroke_bevel(&p, face.expand(2.0), 5.0, col(theme::CREAM, 0.9));
        }
        if on {
            *tips = Some((rect, DAY_TIP + i, day_tip(day)));
        }
        if resp.clicked() {
            book.cal_day.set(Some(day.day));
        }
    }
}

/// A filled diamond of half-size `r` at `c`.
fn diamond(p: &Painter, c: Pos2, r: f32, rgb: Rgb) {
    let pts = vec![
        c + Vec2::new(0.0, -r),
        c + Vec2::new(r, 0.0),
        c + Vec2::new(0.0, r),
        c + Vec2::new(-r, 0.0),
    ];
    p.add(egui::Shape::convex_polygon(
        pts,
        col(rgb, 1.0),
        Stroke::NONE,
    ));
}

/// What the marks mean, in one line under the grid.
fn legend(ui: &Ui, at: Pos2, b: Beat) {
    let p = faded(ui.painter(), b);
    let mut x = at.x + 4.0;
    let y = at.y + b.rise + LEGEND_H / 2.0;
    for k in KINDS {
        diamond(&p, Pos2::new(x, y), 3.0, k.colour());
        let r = plate::text(
            &p,
            Pos2::new(x + 7.0, y),
            Align2::LEFT_CENTER,
            match k {
                Kind::FullMoon => "Full moon",
                Kind::NewSeason => "New season",
                _ => k.label(),
            },
            body_font(11.0),
            theme::FAINT,
            1.0,
        );
        x = r.right() + 13.0;
    }
}

/// The chosen day: its date and distance, each event with a line about it, and a festival's quest; a quiet day names
/// what comes next.
#[allow(clippy::too_many_arguments)]
fn day_card(ui: &Ui, book: &Book, day: &Day, card: Rect, b: Beat, nav: &mut Nav, tips: &mut Tips) {
    let p = faded(ui.painter(), b);
    let card = card.translate(Vec2::new(0.0, b.rise));
    let (season, _) = data::locate(day.day);
    let tint = seasons::COLOURS[season as usize];
    plate::fill_bevel(&p, card, CUT, col(theme::SHADE, 0.9));
    plate::stroke_bevel(&p, card, CUT, col(theme::RULE, 1.0));
    p.rect_filled(
        Rect::from_min_size(
            card.min + Vec2::new(1.5, CUT + 2.0),
            Vec2::new(2.0, card.height() - 2.0 * CUT - 4.0),
        ),
        0.0,
        col(tint, 0.9),
    );
    let x = card.left() + 11.0;
    let right = card.right() - 9.0;
    let mut y = card.top() + 8.0;
    // The season in the title face and the day in the body face: the title face draws 1 as I and 0 as O.
    let name = plate::text(
        &p,
        Pos2::new(x, y + 8.0),
        Align2::LEFT_CENTER,
        seasons::NAMES[season as usize],
        display_font(15.0),
        theme::CREAM,
        1.0,
    );
    plate::text(
        &p,
        Pos2::new(name.right() + 6.0, y + 8.5),
        Align2::LEFT_CENTER,
        &format!("Day {}", data::locate(day.day).1 + 1),
        body_font(14.0),
        theme::CREAM,
        1.0,
    );
    plate::text(
        &p,
        Pos2::new(right, y + 8.0),
        Align2::RIGHT_CENTER,
        &tag_of(day),
        body_font(12.0),
        if day.today { theme::GLOW } else { theme::FAINT },
        1.0,
    );
    y += 22.0;
    if day.events.is_empty() {
        plate::text(
            &p,
            Pos2::new(x, y + 6.0),
            Align2::LEFT_CENTER,
            "A quiet day.",
            body_font(12.5),
            theme::FAINT,
            1.0,
        );
        y += 18.0;
        let from = terrane_core::sky::WorldTime {
            days: day.day as f64 + 0.01,
        };
        if let Some((ahead, e)) = data::upcoming(&from, 1).first() {
            let g = crate::hud_tip::tagged_galley(
                &p,
                &format!(
                    "&7Next: &f{}&7, {}",
                    e.name,
                    data::when(*ahead).to_lowercase()
                ),
                11.5,
                right - x,
                theme::FAINT,
            );
            p.galley(Pos2::new(x, y), g, Color32::WHITE);
        }
        return;
    }
    let single = day.events.len() == 1;
    for e in day.events.iter().take(3) {
        event_row(&p, e, x, right, y);
        y += 17.0;
        if single {
            // One event has room for its line.
            let g = crate::hud_tip::tagged_galley(&p, e.blurb, 11.5, right - x, theme::FAINT);
            let gh = g.size().y.min(30.0);
            p.galley(Pos2::new(x, y), g, Color32::WHITE);
            y += gh + 2.0;
        }
    }
    // A festival day leads to its quest.
    let fest = day
        .events
        .iter()
        .find(|e| e.kind == Kind::Festival)
        .and_then(|e| festival_quest(e.season));
    if let Some(qst) = fest {
        let link = Rect::from_min_size(
            Pos2::new(x - 2.0, (card.bottom() - 24.0).max(y + 2.0)),
            Vec2::new(right - x + 4.0, 18.0),
        );
        let (resp, hot, on) = hover(
            ui,
            Id::unique(("cal_quest", qst.key)),
            link,
            book.tip == Some(QUEST_TIP),
        );
        let face = raised(
            &p,
            link,
            Look {
                hot,
                press: resp.is_pointer_button_down_on(),
                small: true,
                status: Some(qst.line.colour()),
                ..Look::default()
            },
        );
        sprite(
            &p,
            "quests",
            Pos2::new(face.left() + 3.0, face.center().y - sprite_size(1.15) / 2.0),
            1.15,
            false,
        );
        plate::text(
            &p,
            Pos2::new(face.left() + 22.0, face.center().y),
            Align2::LEFT_CENTER,
            &format!("Quest: {}", qst.name),
            body_font(12.0),
            if on { theme::GLOW } else { theme::CREAM },
            1.0,
        );
        plate::text(
            &p,
            Pos2::new(face.right() - 6.0, face.center().y),
            Align2::RIGHT_CENTER,
            "\u{203A}",
            body_font(14.0),
            theme::FAINT,
            1.0,
        );
        if on {
            *tips = Some((
                link,
                QUEST_TIP,
                Tip {
                    tag2: None,
                    counts: Vec::new(),
                    bar2: None,
                    bar_rgb: None,
                    sprite: "quests",
                    name: qst.name.into(),
                    tag: "Festival quest".into(),
                    blurb: qst.blurb.into(),
                    lines: vec![("Reward".into(), format!("{} Hearth XP", qst.reward))],
                    hint: "Click to open it in Quests".into(),
                    accent: Some(qst.line.colour()),
                    item: None,
                    bar: None,
                    rewards: Vec::new(),
                },
            ));
        }
        if resp.clicked() {
            book.show_quest(qst.key, true);
            nav.to = Some(BookPage::Tile(Tile::Quests));
        }
    }
}

/// One event on the day card: its sprite, its name and its kind.
fn event_row(p: &Painter, e: &Event, x: f32, right: f32, y: f32) {
    sprite(
        p,
        e.kind.sprite(e.season),
        Pos2::new(x - 1.0, y - 1.0),
        1.15,
        false,
    );
    plate::text(
        p,
        Pos2::new(x + 20.0, y + 7.0),
        Align2::LEFT_CENTER,
        &e.name,
        body_font(12.5),
        theme::CREAM,
        1.0,
    );
    plate::text(
        p,
        Pos2::new(right, y + 7.0),
        Align2::RIGHT_CENTER,
        e.kind.label(),
        body_font(11.0),
        e.kind.colour(),
        1.0,
    );
}

/// The strip under everything: the part of the day, the moon with its phase drawn, and the crops.
fn strip(ui: &Ui, inner: Rect, at: Pos2, b: Beat) {
    let p = faded(ui.painter(), b);
    let at = at + Vec2::new(0.0, b.rise);
    let now = hub::now();
    let (phase, lit) = data::moon(&now);
    let text = format!(
        "{}   \u{00B7}   {}   \u{00B7}   Wheat ripens {} minutes after sowing",
        seasons::period(now.hour()),
        data::MOON_PHASES[phase],
        data::wheat_minutes()
    );
    let font = body_font(11.5);
    let w = plate::measure(&p, &text, font.clone()) + 18.0;
    let x0 = (at.x - w / 2.0).max(inner.left());
    moon_disc(&p, Pos2::new(x0 + 6.0, at.y), 5.5, lit);
    plate::text(
        &p,
        Pos2::new(x0 + 18.0, at.y),
        Align2::LEFT_CENTER,
        &text,
        font,
        theme::FAINT,
        1.0,
    );
}

/// The moon as a small disc lit to its phase: `phase` 0 new, 0.5 full. The dark part is the blue-purple shade.
fn moon_disc(p: &Painter, c: Pos2, r: f32, phase: f64) {
    let lit_c = col([0xE6, 0xE2, 0xF6], 1.0);
    let dark_c = col(theme::SHADE, 1.0);
    p.circle_filled(c, r, dark_c);
    // Draw the lit part column by column: each column is lit where it is past the terminator.
    let k = (phase * 2.0 * std::f64::consts::PI).cos() as f32; // 1 new, -1 full
    let waxing = phase < 0.5;
    let n = (r * 2.0).ceil() as i32;
    for i in 0..n {
        let x = -r + i as f32 + 0.5;
        let h = (r * r - x * x).max(0.0).sqrt();
        // The terminator at this height sits at k * h from the centre; the lit side is right while waxing.
        let edge = k * h;
        let lit_here = if waxing { x > edge } else { x < -edge };
        if lit_here {
            p.rect_filled(
                Rect::from_min_max(
                    Pos2::new(c.x + x - 0.5, c.y - h),
                    Pos2::new(c.x + x + 0.5, c.y + h),
                ),
                0.0,
                lit_c,
            );
        }
    }
    p.circle_stroke(c, r, Stroke::new(1.0_f32, col(theme::RULE, 1.0)));
}
