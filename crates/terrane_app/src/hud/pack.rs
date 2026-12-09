//! The Pack (E): one panel of liquid glass, centred above the hotbar. Down the left, the gear slots stand one above
//! another, and beside them a cutout shows the dwarf. The 2 by 2 crafting grid sits top right with its output beside
//! it. Below, the bag and the hotbar are one grid of nine columns: three bag rows, a gap, then the hotbar row.
//! While the Pack is open the world behind it is blurred the way the Hearthbook blurs it, and the hotbar on the screen
//! stays visible below the Pack.
//!
//! The crafting button at the top right opens the crafting window (`craft.rs`). Clicks select a bag slot and bind it
//! to the selected hotbar key; a right click equips gear; a click on a hotbar cell selects that key.

use super::craft;
use super::{colour, display, paint_slot, Hud};
use crate::menu::liquid;
use egui::{
    pos2, vec2, Align2, Context, Id, Order, Painter, Pos2, Rect, Sense, Shape, Stroke, StrokeKind,
};
use orvale_core::gameplay::inventory::{Stack, HOTBAR_SIZE};
use orvale_core::gameplay::item::Gear;
use orvale_core::gameplay::profile::Profile;
use orvale_core::gameplay::recipe;
use orvale_core::gameplay::slots::Slot;
use orvale_core::profile_page;
use orvale_core::theme;
use terrane_ui::motion;
use terrane_ui::reveal;

/// The panel's size in egui points.
const W: f32 = 546.0;
/// The panel's bottom padding. A little under MARGIN so the Pack clears the hotbar's glass panel at 1280 by 720.
const BOTTOM_PAD: f32 = 20.0;
const H: f32 = BAG_Y + 3.0 * (SLOT + GAP) + HOTBAR_GAP + SLOT + BOTTOM_PAD;
const SLOT: f32 = 50.0;
const GAP: f32 = 6.0;
/// The most of one kind a crafting cell can hold, one stack's worth.
const GRID_MAX: u32 = 64;
/// How far the Pack rises into place as it opens, and how far each bag row sits low before its turn, in points.
pub const PACK_RISE: f32 = 28.0;
const ROW_RISE: f32 = 10.0;
/// The gap between the bag's last row and the hotbar row, so the hotbar reads as its own row.
const HOTBAR_GAP: f32 = 14.0;
/// The bag is three rows of nine; the hotbar is a fourth row of nine below it.
const BAG_COLS: usize = 9;
const BAG_ROWS: usize = 3;
/// The first bag slot the storage rows show: the hotbar's own nine slots come before them.
const BAG_BASE: usize = HOTBAR_SIZE;
/// The crafting button's square, at the top right of the panel.
const CRAFT_BUTTON: f32 = 44.0;
/// The side margin, and the top of the gear column, the preview and the crafting grid.
const MARGIN: f32 = 24.0;
const TOP_Y: f32 = 90.0;
/// The gear column: four slots down the left.
const GEAR_X: f32 = MARGIN;
/// The armour and equipment slot. Smaller than the bag slot, to match the Hearthbook slot size.
const GEAR_SLOT: f32 = 40.0;
/// The dwarf's cutout: as tall as the gear column, between the gear and the crafting grid.
/// The preview is wider than before (about 2.5 slots) and sits `PREVIEW_GAP` right of the armour column. The trinket
/// column stands right of the preview and touches it. The gutters share what is left, between trinkets, crafting
/// grid, arrow zone and output (the output slot takes one slot of the width).
const PREVIEW_W: f32 = 128.0;
const PREVIEW_GAP: f32 = 12.0;
const GUTTER: f32 = (W
    - 2.0 * MARGIN
    - (2.0 * GEAR_SLOT + SLOT)
    - 2.0 * PREVIEW_GAP
    - PREVIEW_W
    - CRAFT_W
    - ARROW_W)
    / 3.0;
const PREVIEW_X: f32 = GEAR_X + GEAR_SLOT + PREVIEW_GAP;
/// The equipment column (the Pack calls the trinket slots Equipment): four slots down, with the same gap to the
/// preview as the gear column has on the other side, so the dwarf sits centred between the two columns.
const TRINKET_X: f32 = PREVIEW_X + PREVIEW_W + PREVIEW_GAP;
const PREVIEW_H: f32 = 4.0 * GEAR_SLOT + 3.0 * GAP;
/// The crafting grid, its arrow and the output, to the right.
const CRAFT_W: f32 = 2.0 * SLOT + GAP;
const ARROW_W: f32 = 34.0;
const CRAFT_X: f32 = TRINKET_X + GEAR_SLOT + GUTTER;
const ARROW_X: f32 = CRAFT_X + CRAFT_W + GUTTER;
const OUT_X: f32 = ARROW_X + ARROW_W + GUTTER;
/// The crafting block sits level with the middle of the dwarf's frame, so the gear column, the frame and the grid read as one band.
const CRAFT_Y: f32 = TOP_Y + (PREVIEW_H - CRAFT_W) / 2.0;
/// The top of the bag grid.
/// The Hearthbook's Your Profile page needs room for four gear rows at the inventory slot size. The book area above
/// the bag grows by that room, and the bag and hotbar move down with it.
pub const PROFILE_ROOM: f32 = 40.0;
const BAG_Y: f32 = TOP_Y + PREVIEW_H + 16.0 + PROFILE_ROOM;
/// The space kept clear under the Pack for the hotbar on the screen (its height and its margin).
pub const HOTBAR_RESERVE: f32 = 96.0;
/// The space kept clear at the top for the time chip, which sits centred above the Pack.
pub const TOP_CLEAR: f32 = 54.0;

/// How a bag grid is laid out: the size of a slot, the gap between slots, and the extra gap above the hotbar row.
#[derive(Clone, Copy)]
pub struct Grid {
    pub slot: f32,
    pub gap: f32,
    pub hotbar_gap: f32,
    /// Whether each hotbar cell shows its key number.
    pub key_numbers: bool,
    /// Whether the slots can be dragged and dropped on, and show tooltips (the Pack does; the Storage page does not).
    pub drag: bool,
}

/// The grid the Hearthbook's Storage page draws. Kept as it was, so the Storage page does not move.
pub const STORAGE_GRID: Grid = Grid {
    slot: 56.0,
    gap: 6.0,
    hotbar_gap: 0.0,
    key_numbers: true,
    drag: false,
};

/// The grid the Pack draws.
const PACK_GRID: Grid = Grid {
    slot: SLOT,
    gap: GAP,
    hotbar_gap: HOTBAR_GAP,
    key_numbers: false,
    drag: true,
};

/// The Pack's rectangle on a screen (egui points): centred across, and centred in the room above the hotbar.
pub fn panel_rect(screen: Rect) -> Rect {
    let area_top = screen.top() + TOP_CLEAR;
    let area_bottom = screen.bottom() - HOTBAR_RESERVE;
    let top = (area_top + (area_bottom - area_top - H) * 0.5).max(area_top);
    let left = screen.center().x - W * 0.5;
    Rect::from_min_size(pos2(left, top), vec2(W, H))
}

/// The height of the creative tab strip in the Pack's gear face.
pub const TAB_STRIP_H: f32 = 25.0;

/// The strip of creative tabs in the Pack's gear face (Creative mode only): the room beside the crafting grid and
/// above the bag, from the crafting column to the panel's right margin. `panel` is the Pack's rectangle.
pub fn tab_strip(panel: Rect) -> Rect {
    let left = panel.left() + CRAFT_X;
    let right = panel.right() - MARGIN;
    let top = panel.top() + BAG_Y - 12.0 - TAB_STRIP_H;
    Rect::from_min_max(pos2(left, top), pos2(right, top + TAB_STRIP_H))
}

/// The centre of bag slot `i` (0 to 26) in the Pack, on a screen (egui points). Used by the capture demo.
pub fn bag_centre(screen: Rect, i: usize) -> egui::Pos2 {
    let pitch = SLOT + GAP;
    let (col, row) = (i % BAG_COLS, i / BAG_COLS);
    panel_rect(screen).min
        + vec2(MARGIN, BAG_Y)
        + vec2(
            col as f32 * pitch + SLOT * 0.5,
            row as f32 * pitch + SLOT * 0.5,
        )
}

/// The dwarf's cutout inside the Pack, on a screen (egui points).
pub fn preview_rect(screen: Rect) -> Rect {
    let o = panel_rect(screen).min;
    Rect::from_min_size(o + vec2(PREVIEW_X, TOP_Y), vec2(PREVIEW_W, PREVIEW_H))
}

/// Seconds for the Pack to turn from gear and crafting to the book, and back.
pub const BOOK_OPEN_SECS: f32 = 0.42;
pub const BOOK_CLOSE_SECS: f32 = 0.32;
/// The longest a book swap may run on the wall clock before it lands: its longer span plus a margin.
pub const BOOK_SWAP_MAX_SECS: f32 = 0.7;
/// How much taller the Pack grows for the book, at most. The bag and hotbar stay put; the top edge rises.
pub const BOOK_EXTRA: f32 = 44.0;
/// The wells: the two inset panels (gear and crafting, and the book) that share the room above the bag. The room
/// runs from `WELL_TOP` to `WELL_BOTTOM` down the sheet. Both are inset from the sheet's sides by `WELL_SIDE`.
const WELL_TOP: f32 = 58.0;
const WELL_BOTTOM: f32 = BAG_Y - 12.0;
const GEAR_H: f32 = WELL_BOTTOM - WELL_TOP;
const WELL_SIDE: f32 = 12.0;
/// How far the gear face sinks, as a share of the room it gives up, while it shrinks. Below 1, so it trails the edge.
const GEAR_SINK: f32 = 0.6;
/// The book's width in the Pack, which is also the width its layout uses. The book's height is `GEAR_H + BOOK_EXTRA`.
pub const BOOK_W: f32 = W - 2.0 * WELL_SIDE;

/// An inset panel: a dim fill and a lined edge, sharp-cornered like the plates.
fn well(p: &Painter, r: Rect, alpha: f32) {
    if r.height() < 1.0 {
        return;
    }
    p.rect_filled(r, 0.0, colour(theme::SHADE).gamma_multiply(0.34 * alpha));
    p.rect_stroke(
        r,
        0.0,
        Stroke::new(1.0_f32, colour(theme::RULE).gamma_multiply(alpha)),
        StrokeKind::Inside,
    );
}

/// The sheet and the two wells for a swap `swap` (0 gear to 1 book) of a Pack whose resting rectangle is `base`, which
/// may grow `extra` taller. The sheet grows upward, so the bag keeps its place. The gear well shrinks toward the bag
/// from its top edge while the book's well grows down from the sheet's top, and the two always fill the room between
/// the header and the bag with nothing between them.
fn faces(base: Rect, extra: f32, swap: f32) -> (Rect, Rect, Rect) {
    let rect = Rect::from_min_max(
        pos2(base.left(), base.top() - extra * swap),
        base.right_bottom(),
    );
    let x0 = base.left() + WELL_SIDE;
    let x1 = base.right() - WELL_SIDE;
    let bottom = base.top() + WELL_BOTTOM;
    let gear_h = GEAR_H * (1.0 - swap);
    let gear = Rect::from_min_max(pos2(x0, bottom - gear_h), pos2(x1, bottom));
    let top = rect.top() + WELL_TOP;
    let book = Rect::from_min_max(pos2(x0, top), pos2(x1, top + (bottom - top) - gear_h));
    (rect, gear, book)
}

pub fn show(ctx: &Context, hud: &mut Hud, profile: &mut Profile, book: super::BookDraw) {
    let screen = ctx.content_rect();
    // The Pack's open motion, 0 shut to 1 open, eased. It rises into place and its glass and rows fade in.
    let open = hud.pack_motion.eased(motion::out_cubic);
    let lift = vec2(0.0, (1.0 - open) * PACK_RISE);
    let base = panel_rect(screen).translate(lift);
    // The book swap, 0 gear to 1 book. The sheet grows upward by `extra`, so the bag and hotbar keep their place; the
    // gear well shrinks toward the bag while the book's well grows from the top, and the two always fill the room.
    let swap = hud.book_t.eased(motion::smooth);
    let extra = BOOK_EXTRA.min((panel_rect(screen).top() - screen.top() - TOP_CLEAR).max(0.0));
    let (rect, gear_well, book_well) = faces(base, extra, swap);
    let o = base.min;
    let top_o = rect.min;
    let book_h = book_well.height();
    let gear_h = gear_well.height();
    let gear_alpha = (1.0 - swap).powi(2);
    let book_alpha = ((swap - 0.2) / 0.8).clamp(0.0, 1.0);
    let live_gear = swap <= 0.001;
    let live_book = swap >= 0.999;
    // Gear sinks with the shrinking well, at `GEAR_SINK` of its speed; its face is laid out as at rest, from `g`.
    let sink = GEAR_H * swap * GEAR_SINK;
    let g = o + vec2(0.0, sink);
    let glass = liquid::on(ctx);
    // The dwarf's cutout shrinks about its centre as the gear face leaves, and is gone before the well is.
    let cut_rest = Rect::from_min_size(
        o + vec2(PREVIEW_X, TOP_Y + sink),
        vec2(PREVIEW_W, PREVIEW_H),
    );
    let cut_k = 1.0 - swap;
    let cut = Rect::from_center_size(cut_rest.center(), cut_rest.size() * cut_k);
    let cut_on = cut_k > 0.35;
    // Without glass the dwarf has no cutout to stand in: the solid panel would cover it. So it is left out.
    hud.preview_rect = (glass && cut_on).then_some(cut);

    // The glass, in the order it is drawn: the world blurred and dimmed behind the Pack, the sheet, and the clear
    // cutout on top of the sheet. The hotbar and the Pack's own shapes are drawn over it. The layer opacity fades the
    // glass with the open motion; it is cleared again so nothing after the Pack inherits it.
    if glass {
        liquid::set_layer(ctx, open, 1.0);
        liquid::scrim(ctx, liquid::DIM_TOP, liquid::DIM_BOTTOM);
        liquid::sheet(ctx, rect);
        if cut_on {
            liquid::window(ctx, cut);
        }
        liquid::clear_layer(ctx);
    }

    // The Area's background senses hover only. A click sensed by the background would bring the whole Pack to the front,
    // over the Hearthbook, which then stops taking clicks (#635). Making the Area non-interactable instead (#635's first
    // fix) also made the bag rows ignore clicks, so the slots and buttons (widgets of their own) keep their clicks here.
    egui::Area::new(Id::new("hud_pack"))
        .fixed_pos(top_o)
        .order(Order::Middle)
        .fade_in(false)
        .sense(Sense::hover())
        .show(ctx, |ui| {
            ui.set_min_size(rect.size());
            let mut p = ui.painter().clone();
            p.set_opacity(open);
            if !glass {
                panel(&p, top_o, W, rect.height());
            }
            header(ui, &p, top_o, swap, open, hud);
            if glass && cut_on {
                let mut fp = p.clone();
                fp.multiply_opacity(gear_alpha);
                super::hotbar::paint_window_frame(&fp, cut, &super::hotbar_look());
            }

            // The crafting button: opens or closes the crafting window beside the Pack. It goes with the gear face.
            if swap < 0.5 {
                let mut bp = p.clone();
                bp.multiply_opacity((1.0 - swap * 2.0).powi(2));
                let craft_r = Rect::from_min_size(
                    top_o + vec2(W - CRAFT_BUTTON - MARGIN, 12.0),
                    vec2(CRAFT_BUTTON, CRAFT_BUTTON),
                );
                let sense = if live_gear {
                    Sense::click()
                } else {
                    Sense::hover()
                };
                let resp = ui.interact(craft_r, Id::new("pack_craft"), sense);
                if resp.clicked() {
                    hud.craft_open = !hud.craft_open;
                }
                craft::paint_button(&bp, craft_r, resp.hovered() && live_gear, hud.craft_open);
                if live_gear {
                    resp.on_hover_text("Crafting");
                }
            }

            // The two wells. Gear and crafting sit in the first; the book is drawn into the second by the game.
            well(&p, gear_well, open * gear_alpha.max(0.25));
            well(&p, book_well, open * book_alpha.max(0.25));

            if gear_h > 1.0 {
                let gp = p.with_clip_rect(gear_well.intersect(p.clip_rect()));
                let mut gp = gp;
                gp.multiply_opacity(gear_alpha);
                gear_face(ui, &gp, g, hud, profile, open, cut, live_gear);
            }

            bag_grid_with(ui, o + vec2(MARGIN, BAG_Y), hud, profile, PACK_GRID, open);
        });

    // The book, in its own well. It is laid out at full size, glued to the well's bottom edge, and clipped to the well,
    // so it slides down into view as the well grows. It takes clicks only once the swap has finished.
    if swap > 0.001 && book_h > 1.0 {
        let full = Rect::from_min_max(
            pos2(book_well.left(), book_well.bottom() - (GEAR_H + extra)),
            book_well.right_bottom(),
        );
        let frame = crate::game::BookFrame {
            rect: full,
            clip: book_well,
            alpha: open * book_alpha,
            live: live_book && hud.pack_open,
        };
        let act = book(ctx, frame, hud, profile);
        if act != crate::game::BookAct::None {
            hud.book_act = Some(act);
        }
    }

    // The crafting window is always asked: it slides in when open, and sits still while the Pack is open. It is
    // centred on the Pack, beside it.
    craft::show(ctx, hud, profile, rect);
}

/// The icon's size in cells of 3 points (12 cells, so 36 points), and the room the header gives the title.
const HEAD_ICON_PX: f32 = 3.0;
/// How far a title and its icon travel as they slide out and in, in points.
const HEAD_SLIDE: f32 = 18.0;

/// The Pack's header: one title and one icon for the face showing, "Inventory" (the bag) or "Hearthbook" (the flame).
/// On a swap the old pair slides up and fades while the new pair rises into its place from below (and the reverse
/// back), on the same `swap` as the wells. The pair is a button, and a chip at the right names the other face and its
/// key, so there is always one clear place to click to switch.
fn header(ui: &mut egui::Ui, p: &Painter, o: Pos2, swap: f32, open: f32, hud: &mut Hud) {
    let faces: [(&str, fn(&Painter, Pos2, f32), f32, f32); 2] = [
        (
            "Inventory",
            super::icons::bag,
            1.0 - swap,
            -swap * HEAD_SLIDE,
        ),
        (
            "Hearthbook",
            super::icons::flame,
            swap,
            (1.0 - swap) * HEAD_SLIDE,
        ),
    ];
    let title_font = display(26.0);
    for (name, icon, weight, dy) in faces {
        // Each pair is gone by the middle of the swap, so the two never overlap.
        let a = ((weight - 0.5) / 0.5).clamp(0.0, 1.0);
        if a <= 0.0 {
            continue;
        }
        let mut q = p.clone();
        q.multiply_opacity(a * open);
        let y = o.y + 32.0 + dy;
        let icon_c = pos2(o.x + MARGIN + 18.0, y);
        icon(&q, icon_c, HEAD_ICON_PX);
        let tx = o.x + MARGIN + 36.0 + 12.0;
        q.text(
            pos2(tx, y),
            Align2::LEFT_CENTER,
            name,
            title_font.clone(),
            colour(theme::CREAM),
        );
        let w = p
            .layout_no_wrap(name.to_string(), title_font.clone(), egui::Color32::WHITE)
            .size()
            .x;
        q.rect_filled(
            Rect::from_min_size(pos2(tx, y + 18.0), vec2(40.0_f32.min(w), 3.0)),
            0.0,
            colour(theme::EMBER),
        );
    }
    // The switch: a chip left of the crafting button's place, naming the other face and the key that goes there.
    // The key is the player's own bind (Settings), so a rebind shows here at once.
    let (label, key) = if hud.book_open {
        ("Inventory", hud.pack_key.clone())
    } else {
        ("Hearthbook", hud.hub_key.clone())
    };
    let cap = display(15.0);
    let lw = p
        .layout_no_wrap(label.to_string(), cap.clone(), egui::Color32::WHITE)
        .size()
        .x;
    // The key box is at least 26 wide, and grows for a longer label such as "Ctrl + Z" or "no key".
    let kw = (p
        .layout_no_wrap(key.clone(), display(14.0), egui::Color32::WHITE)
        .size()
        .x
        + 12.0)
        .max(26.0);
    // Chip: 6 pt margin, key box, 8 pt, label, 10 pt margin (the same margins as before a longer key was allowed).
    let w = 6.0 + kw + 8.0 + lw + 10.0;
    // Beside the crafting button on the gear face; at the far right once that button has gone with the swap.
    let right = o.x + W - MARGIN - (CRAFT_BUTTON + 12.0) * (1.0 - swap);
    let chip = Rect::from_min_size(pos2(right - w, o.y + 14.0), vec2(w, 36.0));
    let resp = ui.interact(chip, Id::new("pack_switch"), Sense::click());
    if resp.clicked() {
        hud.set_book_open(!hud.book_open);
    }
    let hot = ui
        .ctx()
        .animate_bool_with_time(Id::new("pack_switch_hot"), resp.hovered(), 0.12);
    let mut q = p.clone();
    q.multiply_opacity(open);
    q.rect_filled(
        chip,
        2.0,
        colour(theme::SHADE).gamma_multiply(0.5 + 0.2 * hot),
    );
    q.rect_stroke(
        chip,
        2.0,
        Stroke::new(
            1.0_f32,
            colour(if hot > 0.5 { theme::EMBER } else { theme::RULE }),
        ),
        StrokeKind::Inside,
    );
    let keybox = Rect::from_min_size(chip.min + vec2(6.0, 6.0), vec2(kw, 24.0));
    q.rect_filled(keybox, 3.0, colour(theme::NIGHT));
    q.rect_stroke(
        keybox,
        3.0,
        Stroke::new(1.0_f32, colour(theme::STROKE)),
        StrokeKind::Inside,
    );
    q.text(
        keybox.center(),
        Align2::CENTER_CENTER,
        key,
        display(14.0),
        colour(theme::CREAM),
    );
    q.text(
        pos2(keybox.right() + 8.0, chip.center().y),
        Align2::LEFT_CENTER,
        label,
        cap,
        colour(if hot > 0.5 { theme::GLOW } else { theme::FAINT }),
    );
}

/// Gear, the dwarf's frame and the crafting grid: the Pack's first face. `g` is the sheet's origin as the face is laid
/// out (the face is moved down as it leaves), `cut` the dwarf's cutout, and `live` whether it takes clicks.
#[allow(clippy::too_many_arguments)]
fn gear_face(
    ui: &mut egui::Ui,
    p: &Painter,
    g: Pos2,
    hud: &mut Hud,
    profile: &mut Profile,
    open: f32,
    cut: Rect,
    live: bool,
) {
    let o = g;
    let click = |s: Sense| if live { s } else { Sense::hover() };
    // Gear: two columns of four. The left column is the armour (gear slots 0 to 3), the right one the trinkets
    // (gear slots 4 to 7, in `Trinket::ALL` order). Both use the same slot size and gap.
    section_label(p, o + vec2(GEAR_X, TOP_Y - 28.0), "Gear", open);
    section_label(p, o + vec2(TRINKET_X, TOP_Y - 28.0), "Equipment", open);
    let armour: [Option<Gear>; 4] = profile.equipment.armour.clone();
    let trinkets: [Option<Gear>; 4] = profile.equipment.accessories.clone();
    let columns = [(GEAR_X, 0usize, armour), (TRINKET_X, 4usize, trinkets)];
    for (x, base, pieces) in columns {
        for (row, piece) in pieces.into_iter().enumerate() {
            let slot = base + row;
            let r = Rect::from_min_size(
                o + vec2(x, TOP_Y + row as f32 * (GEAR_SLOT + GAP)),
                vec2(GEAR_SLOT, GEAR_SLOT),
            );
            let resp = ui.interact(r, Id::new(("gear", slot)), click(Sense::click_and_drag()));
            if resp.drag_started() {
                super::start(ui.ctx(), hud, profile, Slot::Gear(slot), r);
            } else if resp.clicked() {
                if !super::shift_click(ui.ctx(), hud, profile, Slot::Gear(slot)) {
                    super::hand_click(ui.ctx(), hud, profile, Slot::Gear(slot), r, false);
                }
            } else if resp.secondary_clicked() {
                super::hand_click(ui.ctx(), hud, profile, Slot::Gear(slot), r, true);
            }
            // A slot reads as empty when nothing is worn there, or when the piece worn there is being carried out of
            // it: the silhouette then shows under the lifted piece, as it does in an empty slot.
            let empty = piece.is_none() || super::hides(hud, profile, Slot::Gear(slot));
            let stack = piece.map(Stack::Gear);
            super::paint(
                hud,
                profile,
                p,
                r,
                Slot::Gear(slot),
                stack.as_ref(),
                false,
                None,
                resp.hovered() && live,
            );
            if empty {
                blank_slot(p, r, slot);
                if resp.hovered() && hud.drag.is_none() {
                    if let Some(at) = ui.ctx().input(|i| i.pointer.hover_pos()) {
                        super::show_empty_tip(ui.ctx(), GEAR_NAMES[slot], at);
                    }
                }
            }
        }
    }

    // The dwarf's cutout: a sharp frame. The glass inside it is clear, and the dwarf is drawn over it.
    cutout_frame(p, cut);

    // The 2 by 2 crafting grid. Pick a bag material, then click a cell to place its kind there; a right
    // click clears the cell. The output shows the recipe the cells make from the bag, and a click crafts it.
    section_label(p, o + vec2(CRAFT_X, CRAFT_Y - 28.0), "Crafting", open);
    for i in 0..4 {
        let (col, row) = (i % 2, i / 2);
        let r = Rect::from_min_size(
            o + vec2(
                CRAFT_X + col as f32 * (SLOT + GAP),
                CRAFT_Y + row as f32 * (SLOT + GAP),
            ),
            vec2(SLOT, SLOT),
        );
        let resp = ui.interact(
            r,
            Id::new(("craft_cell", i)),
            click(Sense::click_and_drag()),
        );
        // A cell is a real slot: a click picks its stack up or puts the held one down (a right click moves one item),
        // and shift-click sends it back to the bag. Nothing is copied: what is in a cell has left the bag.
        if resp.clicked() && !super::shift_click(ui.ctx(), hud, profile, Slot::Craft(i)) {
            super::hand_click(ui.ctx(), hud, profile, Slot::Craft(i), r, false);
        }
        if resp.secondary_clicked() {
            super::hand_click(ui.ctx(), hud, profile, Slot::Craft(i), r, true);
        }
        if resp.drag_started() {
            super::start(ui.ctx(), hud, profile, Slot::Craft(i), r);
        }
        let stack = hud.grid[i].map(|(key, count)| Stack::Material { key, count });
        super::paint(
            hud,
            profile,
            p,
            r,
            Slot::Craft(i),
            stack.as_ref(),
            false,
            None,
            resp.hovered() && live,
        );
    }
    let made = recipe::match_cells(&hud.grid, hud.grid_prefer);
    // The arrow from the grid to the output, centred on the grid.
    let mid = CRAFT_Y + (SLOT + GAP + SLOT) * 0.5;
    arrow(p, o + vec2(ARROW_X + ARROW_W / 2.0, mid));
    let out = Rect::from_min_size(o + vec2(OUT_X, mid - SLOT * 0.5), vec2(SLOT, SLOT));
    let out_resp = ui.interact(out, Id::new("craft_out"), click(Sense::click()));
    // The output shows what one click makes: the recipe's items, or one piece of gear.
    let out_stack = made.map(|r| r.output());
    paint_slot(
        p,
        out,
        out_stack.as_ref(),
        made.is_some(),
        None,
        out_resp.hovered() && live,
    );
    if out_resp.clicked() && made.is_some() {
        // A click crafts once; shift-click crafts as many as the cells hold and the bag has room for. The output goes
        // to the bag, exactly the recipe's count per craft, and each craft takes exactly the recipe's counts from the
        // cells, so the leftovers stay where they are.
        let shift = hud.shift_held || ui.ctx().input(|i| i.modifiers.shift);
        let result = recipe::craft_cells(
            &mut hud.grid,
            &mut profile.inventory,
            shift,
            hud.grid_prefer,
        );
        hud.craft_failed = result.is_err();
        if let Ok(done) = result {
            hud.pops.push((Slot::Craft(0), 0.0));
            hud.cues.push(orvale_core::sound::Event::SlotClick);
            // What was made can open more recipes (planks open sticks).
            let held: Vec<&str> = hud.grid.iter().flatten().map(|&(k, _)| k).collect();
            recipe::sync_unlocks(profile, &held);
            let _ = done;
        }
    }
    if out_resp.hovered() && live && hud.drag.is_none() {
        hud.tip = out_stack;
    }
}

/// The art of each gear slot's empty silhouette, in gear-slot order (0 to 7): the armour pieces, then the equipment
/// column top to bottom. These are the Your Profile page's own sprites (`profile_page::icon`), so the two match.
const GEAR_ART: [&str; 8] = [
    "gear_helmet",
    "gear_chestplate",
    "gear_leggings",
    "gear_boots",
    "trinket_necklace",
    "trinket_cloak",
    "trinket_belt",
    "trinket_gloves",
];

/// The name each gear slot is called in its empty tooltip, in gear-slot order (0 to 7).
const GEAR_NAMES: [&str; 8] = [
    "Helmet",
    "Chestplate",
    "Leggings",
    "Boots",
    "Necklace",
    "Cloak",
    "Belt",
    "Gloves",
];

/// Draws the empty silhouette of gear slot `slot` (0 to 7), with the same shared sprite drawing the Your Profile page
/// uses. The sprite fills 80 percent of the slot, as it does on the profile page. The Pack's own fade already sits on
/// the painter, so it is not passed here.
fn blank_slot(p: &Painter, r: Rect, slot: usize) {
    let Some(art) = profile_page::icon(GEAR_ART[slot]) else {
        return;
    };
    let px = r.width() * 0.8 / 12.0;
    let size = crate::menu::sprite::size(px);
    let at = pos2(r.center().x - size / 2.0, r.center().y - size / 2.0);
    crate::menu::sprite::draw(p, art, orvale_core::hub::sprites::color, at, px, true);
}

/// A small faint heading above a group, in Spectral's display face.
/// Its words come in one after another as the Pack opens (`open`, 0 to 1).
fn section_label(p: &Painter, at: Pos2, text: &str, open: f32) {
    reveal::words(
        p,
        at,
        Align2::LEFT_TOP,
        text,
        display(18.0),
        colour(theme::FAINT),
        open,
    );
}

/// The arrow from the crafting grid to its output, drawn as a pixel arrow on a 3 point grid, in the Hearthbook's
/// sprite style: ember body, a cream top edge, and a hard shadow down and to the right. `#` is a filled pixel.
const ARROW: [&str; 9] = [
    "......#....",
    "......##...",
    "......###..",
    "##########.",
    "###########",
    "##########.",
    "......###..",
    "......##...",
    "......#....",
];
const ARROW_PX: f32 = 3.0;

fn arrow(p: &Painter, centre: Pos2) {
    let cols = ARROW[0].len() as f32;
    let rows = ARROW.len() as f32;
    let origin = centre - vec2(cols, rows) * ARROW_PX * 0.5;
    let filled = |r: usize, x: usize| ARROW[r].as_bytes()[x] == b'#';
    let px = |x: usize, r: usize, dx: f32, dy: f32| {
        Rect::from_min_size(
            origin + vec2(x as f32 * ARROW_PX + dx, r as f32 * ARROW_PX + dy),
            vec2(ARROW_PX, ARROW_PX),
        )
    };
    // The hard shadow first, then the body and its lit top edge.
    for r in 0..ARROW.len() {
        for x in 0..ARROW[r].len() {
            if filled(r, x) {
                p.rect_filled(px(x, r, ARROW_PX, ARROW_PX), 0.0, colour(theme::NIGHT));
            }
        }
    }
    for r in 0..ARROW.len() {
        for x in 0..ARROW[r].len() {
            if !filled(r, x) {
                continue;
            }
            let lit = r == 0 || !filled(r - 1, x);
            let ink = if lit {
                theme::FIRST_LIGHT
            } else {
                theme::EMBER
            };
            p.rect_filled(px(x, r, 0.0, 0.0), 0.0, colour(ink));
        }
    }
}

/// The sharp frame round the dwarf's cutout: an outer line, an inner rule, and an ember tick at the top left.
/// The sharp frame round a cutout. The profile's figure frame uses the same one.
pub fn cutout_frame(p: &Painter, cut: Rect) {
    p.rect_stroke(
        cut,
        0.0,
        Stroke::new(1.0_f32, colour(theme::STROKE)),
        StrokeKind::Outside,
    );
    p.rect_stroke(
        cut.shrink(4.0),
        0.0,
        Stroke::new(1.0_f32, colour(theme::RULE)),
        StrokeKind::Inside,
    );
    p.rect_filled(
        Rect::from_min_size(cut.min + vec2(4.0, 4.0), vec2(18.0, 3.0)),
        0.0,
        colour(theme::EMBER),
    );
}

/// The bag and the hotbar as one grid, drawn from `origin` (its top left): three bag rows of nine, then the hotbar
/// row with its key numbers. A click on a bag cell selects it and binds it to the selected hotbar key; a right click
/// equips it; a click on a hotbar cell selects that key. Returns the bag slot under the pointer, so the caller can
/// show its tooltip. The Hearthbook's Storage page draws the bag this way too, with its own grid numbers.
pub fn bag_grid(
    ui: &mut egui::Ui,
    origin: egui::Pos2,
    hud: &mut Hud,
    profile: &mut Profile,
) -> Option<usize> {
    // The Hearthbook's storage page is always open, so its rows sit still.
    bag_grid_with(ui, origin, hud, profile, STORAGE_GRID, 1.0)
}

/// `bag_grid`, laid out with `g`. `open` is the grid's open motion (0 to 1): its rows come in one after another and
/// fade in with it. A grid that is always open passes 1.
fn bag_grid_with(
    ui: &mut egui::Ui,
    origin: egui::Pos2,
    hud: &mut Hud,
    profile: &mut Profile,
    g: Grid,
    open: f32,
) -> Option<usize> {
    let mut p = ui.painter().clone();
    p.set_opacity(open);
    let pitch = g.slot + g.gap;
    let mut hovered_bag = None;
    for row in 0..BAG_ROWS + 1 {
        // Each row starts a little after the one above it, and sits ROW_RISE lower until its turn.
        let rise = (1.0 - motion::stagger(row, BAG_ROWS + 1, open)) * ROW_RISE;
        let y = row as f32 * pitch + if row == BAG_ROWS { g.hotbar_gap } else { 0.0 } + rise;
        for col in 0..BAG_COLS {
            let r = Rect::from_min_size(origin + vec2(col as f32 * pitch, y), vec2(g.slot, g.slot));
            if row < BAG_ROWS {
                let i = BAG_BASE + row * BAG_COLS + col;
                let sense = if g.drag {
                    Sense::click_and_drag()
                } else {
                    Sense::click()
                };
                let resp = ui.interact(r, Id::new(("bag", i)), sense);
                // Shift-click puts gear on; a right click does the same. A click picks the stack up (or puts the
                // held one down); an empty slot just selects.
                if resp.clicked() && super::shift_click(ui.ctx(), hud, profile, Slot::Bag(i)) {
                    // Shift-click: gear went on, or the stack moved between the hotbar and the storage rows.
                } else if resp.clicked()
                    && !super::shift_clear(ui.ctx(), hud, profile, Slot::Bag(i))
                    && !(g.drag
                        && super::hand_click(ui.ctx(), hud, profile, Slot::Bag(i), r, false))
                {
                    hud.selected = i;
                    hud.cues.push(orvale_core::sound::Event::SlotClick);
                }
                if resp.secondary_clicked() {
                    // Right click places one held item, else puts gear on, else picks one item up.
                    if super::hand_held(hud) {
                        super::hand_click(ui.ctx(), hud, profile, Slot::Bag(i), r, true);
                    } else if profile.equip(i).is_ok() {
                        hud.cues.push(orvale_core::sound::Event::Equip);
                    } else if g.drag {
                        super::hand_click(ui.ctx(), hud, profile, Slot::Bag(i), r, true);
                    }
                }
                if resp.hovered() {
                    hovered_bag = Some(i);
                }
                if g.drag {
                    if resp.drag_started() {
                        super::start(ui.ctx(), hud, profile, Slot::Bag(i), r);
                    }
                    super::paint(
                        hud,
                        profile,
                        &p,
                        r,
                        Slot::Bag(i),
                        profile.inventory.get(i),
                        i == hud.selected,
                        None,
                        resp.hovered(),
                    );
                } else {
                    paint_slot(
                        &p,
                        r,
                        profile.inventory.get(i),
                        i == hud.selected,
                        None,
                        resp.hovered(),
                    );
                }
            } else if col < HOTBAR_SIZE {
                let sense = if g.drag {
                    Sense::click_and_drag()
                } else {
                    Sense::click()
                };
                let resp = ui.interact(r, Id::new(("hot", col)), sense);
                // A hotbar cell is a bag slot, so shift-click and right click put its gear on, as in the bag.
                let bag = profile.hotbar.binding(col);
                let worn = resp.clicked()
                    && bag.is_some()
                    && super::shift_click(ui.ctx(), hud, profile, Slot::Hotbar(col));
                if resp.secondary_clicked() {
                    if super::hand_held(hud) {
                        super::hand_click(ui.ctx(), hud, profile, Slot::Hotbar(col), r, true);
                    } else if bag.is_some_and(|a| profile.equip(a).is_ok()) {
                        hud.cues.push(orvale_core::sound::Event::Equip);
                    } else if g.drag {
                        super::hand_click(ui.ctx(), hud, profile, Slot::Hotbar(col), r, true);
                    }
                }
                if resp.clicked()
                    && !worn
                    && !super::shift_clear(ui.ctx(), hud, profile, Slot::Hotbar(col))
                    && (!g.drag
                        || !super::hand_click(ui.ctx(), hud, profile, Slot::Hotbar(col), r, false))
                {
                    profile.hotbar.select(col);
                }
                if g.drag && resp.drag_started() {
                    super::start(ui.ctx(), hud, profile, Slot::Hotbar(col), r);
                }
                let stack = profile
                    .hotbar
                    .binding(col)
                    .and_then(|s| profile.inventory.get(s));
                let selected = col == profile.hotbar.selected();
                let num = g.key_numbers.then_some(col + 1);
                if g.drag {
                    super::paint(
                        hud,
                        profile,
                        &p,
                        r,
                        Slot::Hotbar(col),
                        stack,
                        selected,
                        num,
                        resp.hovered(),
                    );
                } else {
                    paint_slot(&p, r, stack, selected, num, resp.hovered());
                }
            }
        }
    }
    hovered_bag
}

/// The panel drawn solid, for when there is no glass: a chamfered fill in the panel colour, a stroke outline, a hard
/// shadow underneath, and an inner rule. The glass sheet replaces it when the glass is on.
pub fn panel(p: &Painter, o: egui::Pos2, w: f32, h: f32) {
    let c = 6.0;
    let outline = |dy: f32| {
        vec![
            pos2(o.x + c, o.y + dy),
            pos2(o.x + w - c, o.y + dy),
            pos2(o.x + w, o.y + c + dy),
            pos2(o.x + w, o.y + h - c + dy),
            pos2(o.x + w - c, o.y + h + dy),
            pos2(o.x + c, o.y + h + dy),
            pos2(o.x, o.y + h - c + dy),
            pos2(o.x, o.y + c + dy),
        ]
    };
    p.add(Shape::convex_polygon(
        outline(6.0),
        colour(theme::NIGHT),
        Stroke::NONE,
    ));
    p.add(Shape::convex_polygon(
        outline(0.0),
        colour(theme::PANEL),
        Stroke::new(1.0_f32, colour(theme::STROKE)),
    ));
    p.rect_stroke(
        Rect::from_min_size(o + vec2(4.0, 4.0), vec2(w - 8.0, h - 8.0)),
        0.0,
        Stroke::new(1.0_f32, colour(theme::RULE)),
        StrokeKind::Inside,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_two_wells_always_fill_the_room_and_meet_without_a_gap() {
        let base = Rect::from_min_size(pos2(100.0, 200.0), vec2(W, H));
        for extra in [0.0, 24.0, BOOK_EXTRA] {
            for i in 0..=20 {
                let swap = i as f32 / 20.0;
                let (sheet, gear, book) = faces(base, extra, swap);
                assert!((book.bottom() - gear.top()).abs() < 1e-3, "{extra} {swap}");
                assert!((book.top() - (sheet.top() + WELL_TOP)).abs() < 1e-3);
                assert!((gear.bottom() - (base.top() + WELL_BOTTOM)).abs() < 1e-3);
                assert!(gear.height() >= -1e-3 && book.height() >= -1e-3);
                // The bag and hotbar never move, so the sheet's bottom is fixed.
                assert_eq!(sheet.bottom(), base.bottom());
            }
            let (_, gear, book) = faces(base, extra, 0.0);
            assert!(book.height().abs() < 1e-3 && (gear.height() - GEAR_H).abs() < 1e-3);
            let (_, gear, book) = faces(base, extra, 1.0);
            assert!(gear.height().abs() < 1e-3 && (book.height() - (GEAR_H + extra)).abs() < 1e-3);
        }
    }

    use orvale_core::gameplay::inventory::DEFAULT_SLOTS;

    #[test]
    fn every_gear_slot_has_its_profile_page_silhouette() {
        for (slot, key) in GEAR_ART.iter().enumerate() {
            assert!(
                profile_page::icon(key).is_some(),
                "{} has no art: {key}",
                GEAR_NAMES[slot]
            );
        }
    }

    #[test]
    fn the_preview_has_the_same_gap_on_both_sides() {
        // The gear column ends at GEAR_X + SLOT; the equipment column starts at TRINKET_X.
        let left = PREVIEW_X - (GEAR_X + GEAR_SLOT);
        let right = TRINKET_X - (PREVIEW_X + PREVIEW_W);
        assert!((left - right).abs() < 1e-3, "left {left} right {right}");
    }

    #[test]
    fn the_bag_is_three_rows_of_nine_and_matches_the_inventory() {
        assert_eq!(BAG_COLS * BAG_ROWS + HOTBAR_SIZE, DEFAULT_SLOTS);
    }

    #[test]
    fn the_hotbar_row_is_as_wide_as_the_bag_rows() {
        assert_eq!(HOTBAR_SIZE, BAG_COLS);
    }

    #[test]
    fn the_hotbar_row_sits_clear_of_the_bag() {
        // The gap above the hotbar row is larger than the gap between bag rows.
        assert!(PACK_GRID.hotbar_gap > PACK_GRID.gap * 2.0);
    }

    #[test]
    fn the_gear_column_and_the_cutout_end_above_the_bag() {
        assert!(TOP_Y + PREVIEW_H + 16.0 <= BAG_Y);
        assert!(MARGIN + BAG_COLS as f32 * (SLOT + GAP) - GAP + MARGIN <= W + 0.5);
    }

    #[test]
    fn the_pack_clears_the_hotbar_at_common_sizes() {
        // The Pack must end above the hotbar's glass panel, the real rectangle the hotbar draws.
        for (w, h) in [
            (1024.0, 768.0),
            (1280.0, 720.0),
            (1366.0, 768.0),
            (1920.0, 1080.0),
        ] {
            let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(w, h));
            let panel = panel_rect(screen);
            let hotbar_top = crate::hud::hotbar_rect(screen).top();
            assert!(
                panel.top() >= TOP_CLEAR,
                "{w}x{h}: the panel starts below the time chip"
            );
            assert!(
                panel.bottom() <= hotbar_top,
                "{w}x{h}: the panel ends at {} and the hotbar starts at {hotbar_top}",
                panel.bottom()
            );
        }
    }

    #[test]
    fn the_cutout_sits_inside_the_panel() {
        let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 720.0));
        let panel = panel_rect(screen);
        let cut = preview_rect(screen);
        assert!(panel.contains(cut.min) && panel.contains(cut.max));
        assert!(cut.left() >= panel.left() + MARGIN);
    }
}
