//! The Workbench page: a 3 by 3 crafting grid with its output on the left, and the three recipes the bag can make
//! first on the right. Clicking a recommendation lays its ingredients into the grid. Clicking the output crafts once;
//! shift-clicking crafts as many times as the bag allows. Right-clicking the grid clears it. The Reforge tab keeps
//! the old gear list (the Smithy, the Kiln and the reforge rolls) one click away.
//!
//! The grid is a plan: nothing leaves the bag until a craft, and the output shows only when the bag holds the real
//! counts. Recipes and their results come from the item registry (`orvale_core::gameplay::recipe`).

use super::*;
use orvale_core::gameplay::inventory::Stack;
use orvale_core::gameplay::recipe;
use orvale_core::gameplay::workbench::{self as wb, Craft, Grid, SIDE, SIZE};
use orvale_core::hub::workbench as view;
use terrane_app::hud::model::paint_icon;

// The Hearthbook well is short at 1280x720: the page sits under a one-line header and above the foot, about 145 px
// of body. So the grid is 3 by 3 cells of 40 px with 4 px gaps, the output beside it, and three rows on the right.
const CELL: f32 = 40.0;
const CELL_GAP: f32 = 4.0;
const PITCH: f32 = CELL + CELL_GAP;
/// The grid's width and height.
const GRID_W: f32 = SIDE as f32 * CELL + (SIDE as f32 - 1.0) * CELL_GAP;
/// The space between the grid and the output, with the arrow in it.
const ARROW_ROOM: f32 = 42.0;
/// The left block: the grid, the arrow room and the output.
const LEFT_W: f32 = GRID_W + ARROW_ROOM + CELL;
/// Between the left block and the recommendations.
const COL_GAP: f32 = 18.0;
/// The recommendation rows and the label over them.
const ROW_H: f32 = 38.0;
const ROW_GAP: f32 = 4.0;
const LABEL_H: f32 = 16.0;
/// The line of advice above the foot, and the room kept for it.
const NOTE_H: f32 = 12.0;
const NOTE_GAP: f32 = 8.0;
/// The Craft/Reforge tab, to the right of Close in the foot.
const TAB_W: f32 = 132.0;
/// Tooltip indices: the cells, the output and the recommendations, apart from the slot indices of the other pages.
const CELL_TIP: usize = 100;
const OUT_TIP: usize = 200;
const ROW_TIP: usize = 300;

/// What the page's controls asked for this frame. Applied to the Workbench state after the page is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    /// Lay this recipe's ingredients into the grid, by recipe key.
    Fill(&'static str),
    /// Empty one cell.
    Cell(usize),
    /// Empty the whole grid.
    Clear,
    /// Craft from the grid: once, or as many times as the bag allows.
    Craft { max: bool },
    /// Switch between the Craft grid and the Reforge list.
    Tab,
}

/// The Workbench's own state: the grid the player has laid out, which tab shows, and whether the last craft failed.
#[derive(Default)]
pub struct Bench {
    grid: Grid,
    reforge: bool,
    failed: bool,
}

impl Bench {
    /// Applies what the page asked for. A craft takes from the profile's bag.
    pub fn apply(&mut self, act: Act, profile: &mut Profile) {
        self.failed = false;
        match act {
            Act::Fill(key) => {
                if let Some(r) = recipe::all().into_iter().find(|r| r.key == key) {
                    self.grid.fill(&r);
                }
            }
            Act::Cell(i) => self.grid.set(i, None),
            Act::Clear => self.grid.clear(),
            Act::Craft { max } => {
                self.failed = !matches!(
                    wb::craft(&self.grid, &mut profile.inventory, max),
                    Craft::Made(_)
                );
            }
            Act::Tab => self.reforge = !self.reforge,
        }
    }
}

/// Draws the Workbench page: the Craft grid, or the Reforge list when that tab is open.
pub fn view(
    ui: &mut Ui,
    inner: Rect,
    book: &Book,
    profile: &Profile,
    rp: f32,
    nav: &mut Nav,
    tips: &mut Tips,
) {
    let spec = tile_spec(Tile::Crafting, profile);
    let page = hub::page(Tile::Crafting, profile);
    let cas = Cascade::new(rp, 4, RISE);
    if book.bench.reforge {
        page_view(ui, inner, book, profile, spec, page, rp, nav, tips);
        toggle(ui, inner, true, cas.at(3), nav);
        return;
    }
    let h = head(
        ui,
        inner,
        book,
        &spec.title,
        false,
        &page.chips,
        spec.key,
        rp,
        spec.hue,
    );
    if h.icon_on {
        if let Some(t) = spec.icon_tip {
            *tips = Some((h.icon, HEAD_ICON, t));
        }
    }
    craft_body(ui, inner, book, profile, &cas, nav, tips);
    toggle(ui, inner, false, cas.at(3), nav);
    footer(ui, inner, BookPage::Main, nav, cas.at(3));
}

/// The grid, the arrow, the output and the recommendations, centred in the room under the header, with a line of
/// advice above the foot.
fn craft_body(
    ui: &mut Ui,
    inner: Rect,
    book: &Book,
    profile: &Profile,
    cas: &Cascade,
    nav: &mut Nav,
    tips: &mut Tips,
) {
    let bench = &book.bench;
    let grid = &bench.grid;
    let bag = &profile.inventory;
    let top0 = inner.top() + HEAD_H + HEAD_GAP;
    let bottom = inner.bottom() - FOOT_H;
    let body_bottom = bottom - NOTE_H - NOTE_GAP;
    let room = body_bottom - top0;
    let suggestions = wb::suggest(bag);
    let right_w = (inner.width() - LEFT_W - COL_GAP).clamp(160.0, 240.0);
    let total_w = LEFT_W + COL_GAP + right_w;
    let x0 = inner.center().x - total_w / 2.0;
    // The grid and the recommendations share one band, both centred in the room under the header.
    let col_h = LABEL_H + 3.0 * ROW_H + 2.0 * ROW_GAP;
    let block_h = GRID_W.max(col_h);
    let block_top = top0 + ((room - block_h) * 0.5).max(0.0);
    let y0 = block_top + (block_h - GRID_W) / 2.0;

    // The grid: nine cells, each one kind and a count. A click on a filled cell empties it; a right-click empties all.
    let b = cas.at(0);
    let p = faded(ui.painter(), b);
    for i in 0..SIZE {
        let at = Pos2::new(
            x0 + (i % SIDE) as f32 * PITCH,
            y0 + (i / SIDE) as f32 * PITCH + b.rise,
        );
        let rect = Rect::from_min_size(at, Vec2::splat(CELL));
        let cell = grid.cells()[i];
        let (resp, hot, on) = hover(
            ui,
            Id::new(("bench_cell", i)),
            rect,
            book.tip == Some(CELL_TIP + i),
        );
        let face = raised(
            &p,
            rect,
            Look {
                hot,
                press: resp.is_pointer_button_down_on(),
                ..Look::default()
            },
        );
        if let Some(c) = cell {
            paint_icon(
                &p,
                Rect::from_center_size(face.center(), Vec2::splat(26.0)),
                &Stack::Material {
                    key: c.key,
                    count: 1,
                },
            );
            if c.count > 1 {
                count_label(&p, face, c.count);
            }
            if on {
                let t = view::cell_slot(c, bag);
                *tips = Some((rect, CELL_TIP + i, slot_tip(&t)));
            }
            if resp.clicked() {
                nav.bench = Some(Act::Cell(i));
            }
            if resp.secondary_clicked() {
                nav.bench = Some(Act::Clear);
            }
        }
    }

    // The output, with an arrow from the grid. Lit when the grid makes something from the bag now.
    let out_x = x0 + GRID_W + ARROW_ROOM;
    let arrow_y = y0 + GRID_W / 2.0 + b.rise;
    let stroke = Stroke::new(2.5_f32, col(theme::GLOW, 1.0));
    p.line_segment(
        [
            Pos2::new(x0 + GRID_W + 10.0, arrow_y),
            Pos2::new(out_x - 10.0, arrow_y),
        ],
        stroke,
    );
    p.line_segment(
        [
            Pos2::new(out_x - 17.0, arrow_y - 6.0),
            Pos2::new(out_x - 10.0, arrow_y),
        ],
        stroke,
    );
    p.line_segment(
        [
            Pos2::new(out_x - 17.0, arrow_y + 6.0),
            Pos2::new(out_x - 10.0, arrow_y),
        ],
        stroke,
    );
    let out_rect = Rect::from_min_size(
        Pos2::new(out_x, y0 + (GRID_W - CELL) / 2.0 + b.rise),
        Vec2::splat(CELL),
    );
    let made = grid.recipe(bag);
    let max = if made.is_some() {
        wb::max_crafts(grid, bag)
    } else {
        0
    };
    let (out_resp, out_hot, out_on) = hover(
        ui,
        Id::new("bench_out"),
        out_rect,
        book.tip == Some(OUT_TIP),
    );
    let out_face = raised(
        &p,
        out_rect,
        Look {
            hot: out_hot,
            press: out_resp.is_pointer_button_down_on(),
            gold: made.is_some(),
            ..Look::default()
        },
    );
    match &made {
        Some(r) => {
            let stack = r.output();
            paint_icon(
                &p,
                Rect::from_center_size(out_face.center(), Vec2::splat(26.0)),
                &stack,
            );
            if let Stack::Material { count, .. } = stack {
                if count > 1 {
                    count_label(&p, out_face, count);
                }
            }
            if out_on {
                let t = view::output_slot(r, profile, max);
                *tips = Some((out_rect, OUT_TIP, slot_tip(&t)));
            }
        }
        None => {
            plate::text(
                &p,
                out_face.center(),
                Align2::CENTER_CENTER,
                "?",
                display_font(16.0),
                theme::FAINT,
                1.0,
            );
        }
    }
    if out_resp.clicked() {
        // Shift-click crafts as many as the bag allows; a plain click crafts once.
        let shift = ui.input(|i| i.modifiers.shift);
        nav.bench = Some(Act::Craft { max: shift });
    }

    // The recommendations: a label, then three rows down the right.
    let right_x = x0 + LEFT_W + COL_GAP;
    let rows_top = block_top + LABEL_H + b.rise;
    plate::text(
        &p,
        Pos2::new(right_x, block_top + b.rise),
        Align2::LEFT_TOP,
        "Recommended",
        display_font(13.0),
        theme::CREAM,
        1.0,
    );
    if suggestions.is_empty() {
        plate::text(
            &p,
            Pos2::new(right_x, rows_top),
            Align2::LEFT_TOP,
            "Put materials in your bag to see recipes here.",
            body_font(11.0),
            theme::FAINT,
            1.0,
        );
    }
    for (i, s) in suggestions.iter().enumerate() {
        let rect = Rect::from_min_size(
            Pos2::new(right_x, rows_top + i as f32 * (ROW_H + ROW_GAP)),
            Vec2::new(right_w, ROW_H),
        );
        let (resp, hot, on) = hover(
            ui,
            Id::new(("bench_rec", i)),
            rect,
            book.tip == Some(ROW_TIP + i),
        );
        let face = raised(
            &p,
            rect,
            Look {
                hot,
                press: resp.is_pointer_button_down_on(),
                gold: s.ready,
                ..Look::default()
            },
        );
        let clip = p.with_clip_rect(face.shrink(2.0));
        let icon_c = Pos2::new(face.left() + 6.0 + 12.0, face.center().y);
        paint_icon(
            &clip,
            Rect::from_center_size(icon_c, Vec2::splat(24.0)),
            &s.recipe.output(),
        );
        let text_x = face.left() + 6.0 + 24.0 + 7.0;
        plate::text(
            &clip,
            Pos2::new(text_x, face.top() + ROW_H * 0.32),
            Align2::LEFT_CENTER,
            s.recipe.name,
            display_font(13.5),
            theme::CREAM,
            1.0,
        );
        let (status, ink) = if s.ready {
            ("Ready to craft".to_string(), theme::GLOW)
        } else {
            let short: Vec<String> = s
                .missing
                .iter()
                .map(|&(key, n)| format!("{n} {}", recipe::kind_name(key)))
                .collect();
            (format!("Needs {}", short.join(", ")), theme::FAINT)
        };
        plate::text(
            &clip,
            Pos2::new(text_x, face.top() + ROW_H * 0.74),
            Align2::LEFT_CENTER,
            &status,
            body_font(10.5),
            ink,
            1.0,
        );
        if on {
            let t = view::suggestion_slot(s, profile);
            *tips = Some((rect, ROW_TIP + i, slot_tip(&t)));
        }
        if resp.clicked() {
            nav.bench = Some(Act::Fill(s.recipe.key));
        }
    }

    // One line of advice, or what went wrong, just above the foot.
    let (note, ink) = if bench.failed {
        ("Missing materials, or no room in the bag.", theme::EMBER)
    } else if grid.is_empty() {
        (
            "Click a recommendation to lay it out from your bag.",
            theme::FAINT,
        )
    } else if made.is_some() {
        (
            "Click the output to craft once. Shift-click for the most. Right-click the grid to clear it.",
            theme::FAINT,
        )
    } else {
        (
            "Nothing matches this grid yet. Click a cell to clear it, or right-click to clear all.",
            theme::FAINT,
        )
    };
    plate::text(
        &p,
        Pos2::new(inner.center().x, bottom - NOTE_H / 2.0 - 2.0),
        Align2::CENTER_CENTER,
        note,
        body_font(11.0),
        ink,
        1.0,
    );
}

/// The count in a cell's corner.
fn count_label(p: &Painter, face: Rect, n: u32) {
    plate::text(
        p,
        Pos2::new(face.right() - 3.0, face.bottom() - 2.0),
        Align2::RIGHT_BOTTOM,
        &n.to_string(),
        body_font(12.0),
        theme::CREAM,
        1.0,
    );
}

/// The Craft/Reforge tab, to the right of Close in the foot. It keeps the Reforge list reachable from the grid, and
/// the grid reachable from the Reforge list.
fn toggle(ui: &mut Ui, inner: Rect, reforge: bool, beat: Beat, nav: &mut Nav) {
    let p = faded(ui.painter(), beat);
    let top = inner.bottom() - FOOT_H + (FOOT_H - FOOT_SLOT) / 2.0 + beat.rise;
    let left = inner.center().x + FOOT_SLOT / 2.0 + FOOT_GAP;
    let rect = Rect::from_min_size(Pos2::new(left, top), Vec2::new(TAB_W, FOOT_SLOT));
    let (resp, hot, on) = hover(ui, Id::new("bench_tab"), rect, false);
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
    let label = if reforge { "< Craft" } else { "Reforge >" };
    plate::text(
        &p,
        face.center(),
        Align2::CENTER_CENTER,
        label,
        display_font(15.0),
        if on { theme::GLOW } else { theme::CREAM },
        1.0,
    );
    if resp.clicked() {
        nav.bench = Some(Act::Tab);
    }
}
