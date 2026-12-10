//! The Calendar page: the season's days as a grid (today lit, past days dimmed, a dot for each event), the next
//! events in a list beside it with how far away each is, and one line about crops under both.
//!
//! The days and events come from `orvale_core::calendar`, which reads the world clock the window sets each frame
//! (`hub::now`). Hovering a day or a listed event shows the shared tooltip.

use super::*;
use orvale_core::calendar::{self as data, Event};
use orvale_core::seasons;

const COLS_DAYS: usize = 8;
const CELL_W: f32 = 30.0;
const CELL_H: f32 = 26.0;
const CELL_GAP: f32 = 3.0;
const GRID_W: f32 = COLS_DAYS as f32 * CELL_W + (COLS_DAYS as f32 - 1.0) * CELL_GAP;
const GRID_ROWS: usize = 3;
const GRID_H: f32 = GRID_ROWS as f32 * CELL_H + (GRID_ROWS as f32 - 1.0) * CELL_GAP;
/// The list of coming events.
const LIST_W: f32 = 200.0;
const ROW_H: f32 = 18.0;
const ROW_GAP: f32 = 4.0;
const LIST_ROWS: usize = 4;
const GAP_X: f32 = 22.0;
const LABEL_H: f32 = 14.0;
const NOTE_H: f32 = 12.0;
const NOTE_GAP: f32 = 6.0;
/// Tooltip indices: the days, then the list rows.
const DAY_TIP: usize = 100;
const ROW_TIP: usize = 200;

fn event_tip(e: &Event, ahead: Option<u64>) -> Tip {
    let (season, d) = data::locate(e.day);
    Tip {
        sprite: e.kind.sprite(season),
        name: e.name.clone(),
        tag: ahead.map(data::when).unwrap_or_default(),
        blurb: e.blurb.into(),
        lines: vec![
            (
                "Date".into(),
                format!("{}, Day {}", seasons::NAMES[season as usize], d + 1),
            ),
            ("Kind".into(), e.kind.label().into()),
        ],
        hint: String::new(),
        accent: Some(e.kind.colour()),
        item: None,
        bar: None,
        rewards: Vec::new(),
    }
}

fn day_tip(day: &data::Day) -> Tip {
    let (season, d) = data::locate(day.day);
    let name = format!("{}, Day {}", seasons::NAMES[season as usize], d + 1);
    let mut lines: Vec<(String, String)> = day
        .events
        .iter()
        .map(|e| (e.kind.label().to_string(), e.name.clone()))
        .collect();
    if lines.is_empty() {
        lines.push(("Events".into(), "None".into()));
    }
    Tip {
        sprite: day
            .events
            .first()
            .map_or("level", |e| e.kind.sprite(season)),
        name,
        tag: if day.today {
            "Today".into()
        } else if day.past {
            "Past".into()
        } else {
            data::when(day.day - hub::now().day_count())
        },
        blurb: day
            .events
            .first()
            .map_or("A quiet day.", |e| e.blurb)
            .into(),
        lines,
        hint: String::new(),
        accent: day.events.first().map(|e| e.kind.colour()),
        item: None,
        bar: None,
        rewards: Vec::new(),
    }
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
    let page = hub::page(Tile::Calendar, profile);
    let cas = Cascade::new(rp, 4, RISE);
    let h = head(
        ui,
        inner,
        book,
        &spec.title,
        true,
        // The season is in the grid's label, so only the time of day sits in the header.
        &page.chips[1..],
        spec.key,
        rp,
        spec.hue,
    );
    if h.icon_on {
        if let Some(t) = spec.icon_tip {
            *tips = Some((h.icon, HEAD_ICON, t));
        }
    }
    body(ui, inner, book, &cas, tips);
    footer(ui, inner, BookPage::Main, nav, cas.at(3));
}

fn body(ui: &mut Ui, inner: Rect, book: &Book, cas: &Cascade, tips: &mut Tips) {
    let now = hub::now();
    let grid = data::season_grid(&now);
    let season = now.season(&seasons::calendar()) as usize;
    let tint = seasons::COLOURS[season];
    let top0 = inner.top() + HEAD_STACK_H + HEAD_GAP;
    let bottom = inner.bottom() - FOOT_H;
    let room = bottom - top0;
    let used = LABEL_H + 4.0 + GRID_H + NOTE_GAP + NOTE_H;
    let top = top0 + ((room - used) * 0.4).max(0.0);
    let total_w = GRID_W + GAP_X + LIST_W;
    let x0 = inner.center().x - total_w / 2.0;

    // Left: the season's days.
    let b = cas.at(0);
    let p = faded(ui.painter(), b);
    plate::text(
        &p,
        Pos2::new(x0, top + b.rise + LABEL_H / 2.0),
        Align2::LEFT_CENTER,
        &format!(
            "{}, day {} of {}",
            seasons::NAMES[season],
            now.day_of_season(&seasons::calendar()) + 1,
            grid.len()
        ),
        display_font(13.0),
        tint,
        1.0,
    );
    let grid_top = top + LABEL_H + 4.0 + b.rise;
    for (i, day) in grid.iter().enumerate() {
        let at = Pos2::new(
            x0 + (i % COLS_DAYS) as f32 * (CELL_W + CELL_GAP),
            grid_top + (i / COLS_DAYS) as f32 * (CELL_H + CELL_GAP),
        );
        let rect = Rect::from_min_size(at, Vec2::new(CELL_W, CELL_H));
        let (resp, hot, on) = hover(
            ui,
            Id::unique(("cal_day", i)),
            rect,
            book.tip == Some(DAY_TIP + i),
        );
        let _ = resp;
        let q = if day.past {
            let mut q = p.clone();
            q.multiply_opacity(0.55);
            q
        } else {
            p.clone()
        };
        let face = raised(
            &q,
            rect,
            Look {
                hot,
                gold: day.today,
                warm: day.today,
                small: true,
                ..Look::default()
            },
        );
        plate::text(
            &q,
            Pos2::new(face.center().x, face.center().y - 3.0),
            Align2::CENTER_CENTER,
            &day.number.to_string(),
            body_font(13.0),
            if day.today {
                theme::CREAM
            } else {
                theme::FAINT
            },
            1.0,
        );
        // One dot per event kind along the bottom edge.
        let n = day.events.len().min(3);
        for (k, e) in day.events.iter().take(n).enumerate() {
            let cx = face.center().x + (k as f32 - (n as f32 - 1.0) / 2.0) * 6.0;
            q.rect_filled(
                Rect::from_center_size(Pos2::new(cx, face.bottom() - 5.0), Vec2::splat(4.0)),
                0.0,
                col(e.kind.colour(), 1.0),
            );
        }
        if on {
            *tips = Some((rect, DAY_TIP + i, day_tip(day)));
        }
    }

    // Right: what is coming up.
    let b = cas.at(1);
    let p = faded(ui.painter(), b);
    let lx = x0 + GRID_W + GAP_X;
    p.line_segment(
        [
            Pos2::new(lx - GAP_X / 2.0, grid_top + b.rise),
            Pos2::new(lx - GAP_X / 2.0, grid_top + GRID_H + b.rise),
        ],
        Stroke::new(1.0_f32, col(theme::RULE, 1.0)),
    );
    plate::text(
        &p,
        Pos2::new(lx, top + b.rise + LABEL_H / 2.0),
        Align2::LEFT_CENTER,
        "Coming up",
        display_font(13.0),
        theme::CREAM,
        1.0,
    );
    let row_pitch = ((GRID_H - ROW_H) / (LIST_ROWS as f32 - 1.0)).max(ROW_H + ROW_GAP);
    for (i, (ahead, e)) in data::upcoming(&now, LIST_ROWS).iter().enumerate() {
        let rect = Rect::from_min_size(
            Pos2::new(lx, grid_top + b.rise + i as f32 * row_pitch),
            Vec2::new(LIST_W, ROW_H),
        );
        let (_, hot, on) = hover(
            ui,
            Id::unique(("cal_row", i)),
            rect,
            book.tip == Some(ROW_TIP + i),
        );
        let face = raised(
            &p,
            rect,
            Look {
                hot,
                gold: *ahead == 0,
                small: true,
                ..Look::default()
            },
        );
        let season = e.season;
        sprite(
            &p,
            e.kind.sprite(season),
            Pos2::new(face.left() + 5.0, face.center().y - sprite_size(0.9) / 2.0),
            0.9,
            false,
        );
        let clip = p.with_clip_rect(face.intersect(p.clip_rect()));
        plate::text(
            &clip,
            Pos2::new(face.left() + 24.0, face.center().y),
            Align2::LEFT_CENTER,
            &e.name,
            body_font(12.5),
            theme::CREAM,
            1.0,
        );
        plate::text(
            &clip,
            Pos2::new(face.right() - 7.0, face.center().y),
            Align2::RIGHT_CENTER,
            &data::when(*ahead),
            body_font(12.0),
            e.kind.colour(),
            1.0,
        );
        if on {
            *tips = Some((rect, ROW_TIP + i, event_tip(e, Some(*ahead))));
        }
    }

    // Under both: crops.
    let b = cas.at(2);
    plate::text(
        &faded(ui.painter(), b),
        Pos2::new(
            inner.center().x,
            top + LABEL_H + 4.0 + GRID_H + NOTE_GAP + NOTE_H / 2.0 + b.rise,
        ),
        Align2::CENTER_CENTER,
        &data::crop_note(),
        body_font(12.0),
        theme::FAINT,
        1.0,
    );
}
