//! The Workbench page: a 3 by 3 crafting grid, an arrow and the output, centred in the page, with the three recipes the
//! bag can make first beside it as bag-sized icon slots. Each recommended slot shows how many times the bag can craft
//! it in its bottom-right corner; its name and details are in the shared tooltip.
//!
//! The grid's cells are real slots, like the Pack's 2 by 2 grid (they are the HUD's crafting cells from
//! `slots::BENCH`): drag a stack from the bag onto a cell, click to pick up or put down, right-click for one item,
//! shift-click to send a cell back to the bag. What sits in a cell has left the bag, and it goes back when the Pack
//! closes. Clicking a recommendation lays its ingredients out from the bag. Clicking the output crafts once from the
//! cells; shift-clicking crafts as many as the cells hold. Recipes come from the item registry
//! (`orvale_core::gameplay::recipe`), the same list the Pack's grid uses.

use super::*;
use orvale_core::gameplay::inventory::Stack;
use orvale_core::gameplay::recipe;
use orvale_core::gameplay::slots::{self, Slot, BENCH, BENCH_CELLS};
use orvale_core::gameplay::workbench::{self as wb, SIDE};
use orvale_core::hub::workbench as view;
use terrane_app::hud::model::paint_icon;

// The Hearthbook well is short at 1280x720: the body is about 145 px between the one-line header and the foot. So the
// grid is 3 by 3 cells of 40 px with 4 px gaps. The recommendations are bag slots (`S`, 50 px), the same size as the
// bag's own slots at the bottom of the Pack.
const CELL: f32 = 40.0;
const CELL_GAP: f32 = 4.0;
const PITCH: f32 = CELL + CELL_GAP;
/// The grid's width and height.
const GRID_W: f32 = SIDE as f32 * CELL + (SIDE as f32 - 1.0) * CELL_GAP;
/// The room for the arrow between the grid and the output.
const ARROW_ROOM: f32 = 42.0;
/// The gap either side of the divider between the crafting block and the recommendations.
const DIVIDER_GAP: f32 = 26.0;
/// The recommendation slots: three bag-sized slots in a row.
const REC_GAP: f32 = GAP;
const REC_W: f32 = 3.0 * S + 2.0 * REC_GAP;
/// The label over the recommendations.
const LABEL_H: f32 = 14.0;
const LABEL_GAP: f32 = 6.0;
/// The whole composition's width: grid, arrow, output, divider room and the recommendations.
const COMPOSE_W: f32 = GRID_W + ARROW_ROOM + CELL + DIVIDER_GAP + REC_W;
/// The line of advice above the foot, and the room kept for it.
const NOTE_H: f32 = 12.0;
const NOTE_GAP: f32 = 8.0;
/// Tooltip indices: the cells, the output and the recommendations, apart from the slot indices of the other pages.
const OUT_TIP: usize = 200;
const ROW_TIP: usize = 300;

/// What the page's controls asked for this frame. Applied after the page is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    /// Lay this recipe's ingredients into the grid from the bag, by recipe key (shift lays out as many as fit).
    Fill(&'static str),
    /// Send every cell back to the bag.
    Clear,
    /// Craft from the grid: once, or as many times as the cells hold.
    Craft { max: bool },
}

/// The Workbench's own state: whether the last craft or fill failed, so the page says why. The cells themselves are
/// the HUD's (`hud.grid` from `slots::BENCH`), since they are real slots.
#[derive(Default)]
pub struct Bench {
    failed: bool,
}

impl Bench {
    /// Applies what the page asked for, on the HUD's Workbench cells and the profile's bag.
    pub fn apply(&mut self, act: Act, hud: &mut Hud, profile: &mut Profile) {
        self.failed = false;
        let cells = &mut hud.grid[BENCH..];
        match act {
            Act::Fill(key) => {
                if let Some(r) = recipe::all().into_iter().find(|r| r.key == key) {
                    let shift = hud.shift_held;
                    let cells = &mut hud.grid[BENCH..];
                    self.failed = recipe::fill_cells(&r, cells, &mut profile.inventory, shift) == 0;
                    if !self.failed {
                        hud.cues.push(orvale_core::sound::Event::SlotClick);
                    }
                }
            }
            Act::Clear => {
                slots::return_grid(cells, profile);
            }
            Act::Craft { max } => {
                match recipe::craft_cells(cells, &mut profile.inventory, max, None) {
                    Ok(made) => {
                        profile
                            .hearth
                            .record(orvale_core::gameplay::hearth::Find::Craft, made.recipe.key);
                        hud.pops.push((Slot::Craft(BENCH), 0.0));
                        hud.cues.push(orvale_core::sound::craft_event(&made.recipe));
                        let held: Vec<&str> = hud.grid.iter().flatten().map(|&(k, _)| k).collect();
                        recipe::sync_unlocks(profile, &held);
                    }
                    Err(_) => self.failed = true,
                }
            }
        }
    }
}

/// Draws the Workbench page: a one-line header, the crafting block and the recommendations, and the foot.
#[allow(clippy::too_many_arguments)]
pub fn view(
    ui: &mut Ui,
    inner: Rect,
    book: &Book,
    hud: &mut Hud,
    profile: &mut Profile,
    rp: f32,
    nav: &mut Nav,
    tips: &mut Tips,
) {
    let spec = tile_spec(Tile::Crafting, profile);
    let page = hub::page(Tile::Crafting, profile);
    let cas = Cascade::new(rp, 3, RISE);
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
    craft_body(ui, inner, book, hud, profile, &cas, nav, tips);
    footer(ui, inner, BookPage::Main, nav, cas.at(2));
}

/// The crafting block (grid, arrow, output) and the recommendations, centred side by side in the room under the header,
/// with a line of advice above the foot.
#[allow(clippy::too_many_arguments)]
fn craft_body(
    ui: &mut Ui,
    inner: Rect,
    book: &Book,
    hud: &mut Hud,
    profile: &mut Profile,
    cas: &Cascade,
    nav: &mut Nav,
    tips: &mut Tips,
) {
    let bench = &book.bench;
    let live = live(ui);
    let top0 = inner.top() + HEAD_H + HEAD_GAP;
    let bottom = inner.bottom() - FOOT_H;
    let body_bottom = bottom - NOTE_H - NOTE_GAP;
    // The recommendations count what the bag holds with what already sits in the cells, so laying a recipe out does
    // not make it drop off the list.
    let mut bag = profile.inventory.clone();
    for &(k, n) in hud.grid[BENCH..].iter().flatten() {
        let _ = bag.add_material(k, n);
    }
    let suggestions = wb::suggest(&bag);
    let grid_empty = hud.grid[BENCH..].iter().all(Option::is_none);

    // One horizontal composition, centred in the page; its vertical centre sits in the room under the header.
    let x0 = inner.center().x - COMPOSE_W / 2.0;
    let cy = (top0 + body_bottom) / 2.0;
    let b = cas.at(0);
    let p = faded(ui.painter(), b);

    // The grid: nine real slots. A drag from the bag drops a stack in a cell; a click picks a cell up or puts the
    // held stack down (a right click moves one item); shift-click sends a cell back to the bag.
    let grid_top = cy - GRID_W / 2.0 + b.rise;
    let ctx = ui.ctx().clone();
    for i in 0..BENCH_CELLS {
        let at = Pos2::new(
            x0 + (i % SIDE) as f32 * PITCH,
            grid_top + (i / SIDE) as f32 * PITCH,
        );
        let rect = Rect::from_min_size(at, Vec2::splat(CELL));
        let slot = Slot::Craft(BENCH + i);
        let sense = if live {
            Sense::click_and_drag()
        } else {
            Sense::hover()
        };
        let resp = ui.interact(rect, Id::unique(("bench_cell", i)), sense);
        if live {
            if resp.clicked() && !terrane_app::hud::shift_click(&ctx, hud, profile, slot) {
                terrane_app::hud::hand_click(&ctx, hud, profile, slot, rect, false);
            }
            if resp.secondary_clicked() {
                terrane_app::hud::hand_click(&ctx, hud, profile, slot, rect, true);
            }
            if resp.drag_started() {
                terrane_app::hud::start(&ctx, hud, profile, slot, rect);
            }
        }
        let stack = hud.grid[BENCH + i].map(|(key, count)| Stack::Material { key, count });
        let hot = live && resp.hovered();
        terrane_app::hud::paint(
            hud,
            profile,
            &p,
            rect,
            slot,
            stack.as_ref(),
            false,
            None,
            hot,
        );
        if hot && hud.drag.is_none() {
            hud.tip = stack;
        }
    }

    // The output, with an arrow from the grid. Lit when the grid makes something from the bag now.
    let out_x = x0 + GRID_W + ARROW_ROOM;
    let arrow_y = cy + b.rise;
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
        Pos2::new(out_x, cy - CELL / 2.0 + b.rise),
        Vec2::splat(CELL),
    );
    let made = recipe::match_cells(&hud.grid[BENCH..], None);
    let (out_resp, out_hot, out_on) = hover(
        ui,
        Id::unique("bench_out"),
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
                    count_label(&p, out_face, count, 13.0);
                }
            }
            // The output's tooltip is the item's own, as the Pack's output shows it.
            if out_on && hud.drag.is_none() {
                hud.tip = Some(stack.clone());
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
    if live && out_resp.clicked() && made.is_some() {
        // Shift-click crafts as many as the cells hold; a plain click crafts once.
        let shift = hud.shift_held || ui.input(|i| i.modifiers.shift);
        nav.bench = Some(Act::Craft { max: shift });
    }
    // A right click on the output sends the whole grid back to the bag.
    if live && out_resp.secondary_clicked() && !grid_empty {
        nav.bench = Some(Act::Clear);
    }

    // A thin divider, then the recommendations: three bag-sized slots under a label.
    let div_x = out_x + CELL + DIVIDER_GAP / 2.0;
    p.line_segment(
        [
            Pos2::new(div_x, cy - GRID_W / 2.0 + b.rise),
            Pos2::new(div_x, cy + GRID_W / 2.0 + b.rise),
        ],
        Stroke::new(1.0_f32, col(theme::RULE, 1.0)),
    );
    let rec_x = out_x + CELL + DIVIDER_GAP;
    let rec_top = cy - S / 2.0 + LABEL_H / 2.0 + b.rise;
    plate::text(
        &p,
        Pos2::new(rec_x + REC_W / 2.0, rec_top - LABEL_GAP - LABEL_H / 2.0),
        Align2::CENTER_CENTER,
        "Recommended",
        display_font(12.5),
        theme::CREAM,
        1.0,
    );
    for i in 0..3 {
        let rect = Rect::from_min_size(
            Pos2::new(rec_x + i as f32 * (S + REC_GAP), rec_top),
            Vec2::splat(S),
        );
        let Some(s) = suggestions.get(i) else {
            // An empty bag slot keeps the three places.
            raised(&p, rect, Look::default());
            continue;
        };
        let (resp, hot, on) = hover(
            ui,
            Id::unique(("bench_rec", i)),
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
        paint_icon(
            &p,
            Rect::from_center_size(face.center(), Vec2::splat(32.0)),
            &s.recipe.output(),
        );
        if s.craftable > 0 {
            count_label(&p, face, s.craftable, 14.0);
        }
        if on {
            let t = view::suggestion_slot(s, &*profile);
            *tips = Some((rect, ROW_TIP + i, slot_tip(&t)));
        }
        if live && resp.clicked() {
            nav.bench = Some(Act::Fill(s.recipe.key));
        }
    }

    // One line of advice, or what went wrong, just above the foot.
    let (note, ink) = if bench.failed {
        ("Missing materials, or no room in the bag.", theme::EMBER)
    } else if suggestions.is_empty() && grid_empty {
        (
            "Put materials in your bag to see recipes here.",
            theme::FAINT,
        )
    } else if grid_empty {
        (
            "Drag materials into the grid, or click a recommendation to lay it out.",
            theme::FAINT,
        )
    } else if made.is_some() {
        (
            "Click the output to craft once. Shift-click for the most. Right-click it to clear the grid.",
            theme::FAINT,
        )
    } else {
        (
            "Nothing matches this grid yet. Right-click the output to clear it.",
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

/// A count in a slot's bottom-right corner, read like a bag stack's count.
fn count_label(p: &Painter, face: Rect, n: u32, size: f32) {
    plate::text(
        p,
        Pos2::new(face.right() - 4.0, face.bottom() - 3.0),
        Align2::RIGHT_BOTTOM,
        &n.to_string(),
        body_font(size),
        theme::CREAM,
        1.0,
    );
}
