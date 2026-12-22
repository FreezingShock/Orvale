//! The Pack (E): one panel of liquid glass, centred above the hotbar. Down the left, the gear slots stand one above
//! another, and beside them a cutout shows the dwarf. The 2 by 2 crafting grid sits top right with its output beside
//! it. Below, the bag and the hotbar are one grid of nine columns: three bag rows, a gap, then the hotbar row.
//! While the Pack is open the world behind it is blurred the way the Hearthbook blurs it, and the hotbar on the screen
//! stays visible below the Pack.
//!
//! The crafting button at the top right opens the crafting window (`craft.rs`). Clicks select a bag slot and bind it
//! to the selected hotbar key; a right click equips gear; a click on a hotbar cell selects that key.

use super::craft;
use super::{colour, display, paint_slot, Face, Hud};
use crate::menu::liquid;
use egui::{
    pos2, vec2, Align2, Context, Id, Order, Painter, Pos2, Rect, Sense, Shape, Stroke, StrokeKind,
};
use orvale_core::gameplay::inventory::{Stack, HOTBAR_SIZE};
use orvale_core::gameplay::item::Gear;
use orvale_core::gameplay::profile::Profile;
use orvale_core::gameplay::recipe;
use orvale_core::gameplay::slots::{self, Slot};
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
pub const GAP: f32 = 6.0;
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
const CRAFT_BUTTON: f32 = 52.0;
/// The side margin, and the top of the gear column, the preview and the crafting grid.
const MARGIN: f32 = 24.0;
const TOP_Y: f32 = 90.0;
/// The gear column: four slots down the left.
const GEAR_X: f32 = MARGIN;
/// The armour and equipment slot. Smaller than the bag slot, to match the Hearthbook slot size.
pub const GEAR_SLOT: f32 = 40.0;
/// The dwarf's cutout: as tall as the gear column, between the gear and the crafting grid.
/// The preview is wider than before (about 2.5 slots) and sits `PREVIEW_GAP` right of the armour column. The trinket
/// column stands right of the preview and touches it. The gutters share what is left, between trinkets, crafting
/// grid, arrow zone and output (the output slot takes one slot of the width).
pub const PREVIEW_W: f32 = 128.0;
pub const PREVIEW_GAP: f32 = 12.0;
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
pub const PREVIEW_H: f32 = 4.0 * GEAR_SLOT + 3.0 * GAP;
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
pub const BOOK_OPEN_SECS: f32 = 0.30;
pub const BOOK_CLOSE_SECS: f32 = 0.22;
/// The longest a book swap may run on the wall clock before it lands: its longer span plus a margin.
pub const BOOK_SWAP_MAX_SECS: f32 = 0.5;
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

/// The sheet and the three wells for the face weights `w` (gear, book, creative; they sum to 1) of a Pack whose
/// resting rectangle is `base`. Each face may make the sheet taller by its own `extra` (gear's is 0). The sheet grows
/// upward, so the bag keeps its place. From the top the wells are the book, the creative grid and gear, and they
/// always fill the room between the header and the bag with nothing between them: a switch shrinks one toward its
/// edge while the next grows.
fn faces(base: Rect, extra: [f32; 3], w: [f32; 3]) -> (Rect, [Rect; 3]) {
    let grow: f32 = (0..3).map(|i| w[i] * extra[i]).sum();
    let rect = Rect::from_min_max(pos2(base.left(), base.top() - grow), base.right_bottom());
    let x0 = base.left() + WELL_SIDE;
    let x1 = base.right() - WELL_SIDE;
    let h = |i: usize| w[i] * (GEAR_H + extra[i]);
    let bottom = base.top() + WELL_BOTTOM;
    let gear = Rect::from_min_max(pos2(x0, bottom - h(0)), pos2(x1, bottom));
    let creative = Rect::from_min_max(pos2(x0, gear.top() - h(2)), pos2(x1, gear.top()));
    let book = Rect::from_min_max(pos2(x0, creative.top() - h(1)), pos2(x1, creative.top()));
    (rect, [gear, book, creative])
}

/// Each face's share of the Pack's room this frame (gear, book, creative), eased, summing to 1. The three tweens
/// play on their own, so a switch that is turned round mid-way can leave them summing to a little more or less than
/// 1; sharing them out keeps the wells filling the room exactly.
pub fn weights(hud: &Hud) -> [f32; 3] {
    let raw = [
        hud.gear_t.eased(motion::smooth),
        hud.book_t.eased(motion::smooth),
        hud.creative_t.eased(motion::smooth),
    ];
    let sum: f32 = raw.iter().sum();
    if sum < 1e-4 {
        let mut w = [0.0; 3];
        w[face_index(hud.face)] = 1.0;
        return w;
    }
    raw.map(|x| x / sum)
}

fn face_index(face: Face) -> usize {
    match face {
        Face::Gear => 0,
        Face::Book => 1,
        // A block's menu shares the creative face's well.
        Face::Creative | Face::Station => 2,
    }
}

/// How much taller than the gear face the creative face may grow, room allowing: enough that its grid shows six rows
/// (the game's creative face lays out its tab row, then as many rows as fit; three fit the gear face's height).
pub const CREATIVE_EXTRA: f32 = 148.0;

/// The room a face's content is laid out in: the well at full size, glued to the well's bottom edge, so it slides
/// down into view as the well grows. `extra` is the face's growth over the gear face.
/// How far the gear face moves down from its laid-out place so its groups (section labels down to the last gear row)
/// sit centred in the gear well at rest, with even room above and below (Nate, 10 Dec).
fn gear_drop(base: Rect, extra: [f32; 3]) -> f32 {
    let (_, [rest, _, _]) = faces(base, extra, [1.0, 0.0, 0.0]);
    let o = base.min;
    let top = o.y + TOP_Y - SECTION_TITLE_H;
    let bottom = o.y + TOP_Y + 4.0 * GEAR_SLOT + 3.0 * GAP;
    (rest.center().y - (top + bottom) / 2.0).max(0.0)
}

fn face_room(well: Rect, extra: f32) -> Rect {
    Rect::from_min_max(
        pos2(well.left(), well.bottom() - (GEAR_H + extra)),
        well.right_bottom(),
    )
}

/// How far a face's content has faded in for its weight `w`: nothing until a fifth of the way, then in step.
fn face_alpha(w: f32) -> f32 {
    ((w - 0.2) / 0.8).clamp(0.0, 1.0)
}

/// The height a block's menu needs in the shared well (Nate, 13 Dec: the menus were far too big and empty). The chest's
/// three rows of slots, the furnace's two rows, the anvil's and the enchanting table's gear grid beside a column.
fn menu_height(hud: &Hud) -> f32 {
    use orvale_core::containers::Kind;
    use orvale_core::gameplay::station::Station;
    if let Some(c) = hud.container_at.and_then(|at| hud.containers.get(&at)) {
        return match c.kind {
            Kind::Chest | Kind::Barrel => 240.0,
            Kind::Furnace | Kind::Smoker => 198.0,
        };
    }
    match hud.station {
        Some(Station::EnchantingTable) => 320.0,
        _ => 264.0,
    }
}

/// How much taller than the gear face the shared well should be now: the creative grid's size, or the open block
/// menu's own.
fn well_target(hud: &Hud) -> f32 {
    // `TERRANE_MENU_FIT=off` keeps the old full-size well, for a before and after.
    static FIT: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let fit = *FIT.get_or_init(|| std::env::var("TERRANE_MENU_FIT").map_or(true, |v| v != "off"));
    if hud.station_shown && fit {
        menu_height(hud) - GEAR_H
    } else {
        CREATIVE_EXTRA
    }
}

pub fn show(
    ctx: &Context,
    hud: &mut Hud,
    profile: &mut Profile,
    book: super::BookDraw,
    creative: super::CreativeDraw,
) {
    let screen = ctx.content_rect();
    // The Pack's open motion, 0 shut to 1 open, eased. It rises into place and its glass and rows fade in.
    let open = hud.pack_motion.eased(motion::out_cubic);
    let lift = vec2(0.0, (1.0 - open) * PACK_RISE);
    let base = panel_rect(screen).translate(lift);
    // The faces' shares of the room. The sheet grows upward for a taller face, so the bag and hotbar keep their place.
    let w = weights(hud);
    let room = (panel_rect(screen).top() - screen.top() - TOP_CLEAR).max(0.0);
    // The shared well eases to its content's size (snapping while the Pack is shut, so it opens at the right size).
    let target = well_target(hud);
    if hud.pack_motion.hidden() {
        hud.well_extra = target;
    } else {
        let k = 1.0 - (-ctx.input(|i| i.stable_dt).min(0.1) * 14.0).exp();
        hud.well_extra += (target - hud.well_extra) * k;
    }
    let extra = [0.0, BOOK_EXTRA.min(room), hud.well_extra.min(room)];
    let (rect, wells) = faces(base, extra, w);
    let [gear_well, book_well, creative_well] = wells;
    let o = base.min;
    let top_o = rect.min;
    // Gear: how far it has gone (0 shown, 1 gone), its fade, and whether it takes clicks.
    let swap = 1.0 - w[0];
    let gear_alpha = w[0].powi(2);
    let pack_open = hud.pack_open;
    let live = move |i: usize| w[i] >= 0.999 && pack_open;
    let live_gear = live(0);
    // Gear sinks with the shrinking well, at `GEAR_SINK` of its speed; its face is laid out as at rest, from `g`.
    let sink = GEAR_H * swap * GEAR_SINK + gear_drop(base, extra);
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
    egui::Area::new(Id::unique("hud_pack"))
        .fixed_pos(top_o)
        .order(Order::Middle)
        .fade_in(false)
        .sense(Sense::hover())
        .show(ctx, |ui| {
            ui.set_min_size(rect.size());
            let mut p = ui.painter().clone();
            p.set_opacity(open);
            if glass {
                p.extend(crate::menu::look::trim_shapes(ctx, rect));
            } else {
                panel(&p, top_o, W, rect.height());
            }
            header(ui, &p, top_o, w, open, hud);
            if glass && cut_on {
                let mut fp = p.clone();
                fp.multiply_opacity(gear_alpha);
                super::hotbar::paint_window_frame(&fp, cut, &super::hotbar_look());
            }

            // The three wells. Gear and crafting sit in the first; the book and the creative grid are drawn into
            // theirs by the game.
            for (i, r) in wells.iter().enumerate() {
                well(&p, *r, open * face_alpha(w[i]).max(0.25));
            }

            if gear_well.height() > 1.0 {
                let gp = p.with_clip_rect(gear_well.intersect(p.clip_rect()));
                let mut gp = gp;
                gp.multiply_opacity(gear_alpha);
                // Gear's groups come in one after another as its well grows.
                let reveal_p = w[0].min(open);
                gear_face(ui, &gp, g, hud, profile, open, cut, live_gear, reveal_p);
            }

            bag_grid_with(ui, o + vec2(MARGIN, BAG_Y), hud, profile, PACK_GRID, open);
        });

    // The book and the creative grid, each in its own well. Each is laid out at full size, glued to its well's bottom
    // edge, and clipped to the well, so it slides down into view as the well grows. Each takes clicks only once the
    // switch has finished. Their layers go on top of the Pack's every frame: a click on a bag slot lifts the Pack's
    // layer (egui moves a pressed layer to the top), and the wells' dim fill then sat over the face, grey and dead to
    // clicks, until the Pack was opened again.
    if w[1] > 0.001 && book_well.height() > 1.0 {
        let frame = crate::game::BookFrame {
            rect: face_room(book_well, extra[1]),
            clip: book_well,
            alpha: open * face_alpha(w[1]),
            live: live(1),
        };
        let act = book(ctx, frame, hud, profile);
        if act != crate::game::BookAct::None {
            hud.book_act = Some(act);
        }
        ctx.move_to_top(egui::LayerId::new(Order::Middle, Id::unique("hud_book")));
    }
    if w[2] > 0.001 && creative_well.height() > 1.0 {
        let frame = crate::game::BookFrame {
            rect: face_room(creative_well, extra[2]),
            clip: creative_well,
            alpha: open * face_alpha(w[2]),
            live: live(2),
        };
        // The well is shared: a block's menu draws in it (the game's creative hook shows it) until the creative face is
        // chosen.
        creative(ctx, frame, hud, profile);
        ctx.move_to_top(egui::LayerId::new(
            Order::Middle,
            Id::unique("hud_creative"),
        ));
    }
    if !live(2) || hud.station_shown {
        hud.creative_trash = None;
    }

    // The crafting window is always asked: it slides in when open, and sits still while the Pack is open. It is
    // centred on the Pack, beside it.
    craft::show(ctx, hud, profile, rect);
}

/// The icon's size in cells of 3 points (12 cells, so 36 points), and the room the header gives the title.
const HEAD_ICON_PX: f32 = 3.0;
/// How far a title and its icon travel as they slide out and in, in points.
const HEAD_SLIDE: f32 = 18.0;
/// The face buttons at the top right: square slots, the crafting button's size, with a gap between them.
const FACE_BUTTON: f32 = CRAFT_BUTTON;
const FACE_GAP: f32 = 8.0;
/// The gap between the crafting button and the face buttons.
const CRAFT_GAP: f32 = 16.0;

/// What a face is called, its icon, and the line its button's tooltip gives.
/// A Pack face's glyph in the colour it stands for (`glyphs::face_hue`), centred on `at`. The cell is 2 points (28
/// across) for both the face buttons and the header, so a glyph never crowds its square or the title beside it.
fn face_glyph(p: &Painter, at: Pos2, code: &str) {
    let hue = orvale_core::glyphs::face_hue(code);
    crate::menu::sprite::draw_mono_centred(p, orvale_core::glyphs::glyph(code), hue, at, 2.0);
}

/// The Hearthbook face's icon: the open book (E05C), gold.
fn book_face_icon(p: &Painter, at: Pos2, _px: f32) {
    face_glyph(p, at, "E05C");
}

/// The Inventory face's icon: the bag (E05E).
fn bag_face_icon(p: &Painter, at: Pos2, _px: f32) {
    face_glyph(p, at, "E05E");
}

/// The Creative face's icon: the sparkle (E064).
fn creative_face_icon(p: &Painter, at: Pos2, _px: f32) {
    face_glyph(p, at, "E064");
}

/// What a face is called, its icon, and the line its button's tooltip gives.
fn face_info(face: Face) -> (&'static str, fn(&Painter, Pos2, f32), &'static str) {
    match face {
        Face::Gear => (
            "Inventory",
            bag_face_icon,
            "&7Your &egear&7, &ecrafting &7and &ebag&7.",
        ),
        Face::Book => (
            "Hearthbook",
            book_face_icon,
            "&7Skills, recipes, the &eWorkbench &7and more.",
        ),
        Face::Creative => (
            "Creative",
            creative_face_icon,
            "&7Every item, by category. &aTake as many as you like&7.",
        ),
        Face::Station => (
            "Workshop",
            craft::anvil_icon,
            "&7A block's menu, opened with a &eright-click&7.",
        ),
    }
}

/// The title, icon and line for the face in the shared well: the block menu while one is showing, else the creative grid.
fn well_info(hud: &Hud) -> (&'static str, fn(&Painter, Pos2, f32), &'static str) {
    use orvale_core::gameplay::station::Station;
    if let (true, Some(c)) = (
        hud.station_shown,
        hud.container_at.and_then(|at| hud.containers.get(&at)),
    ) {
        use orvale_core::containers::Kind;
        return match c.kind {
            Kind::Chest => (
                "Chest",
                super::icons::bag,
                "&7Keep your &ematerials &7here. Gear stays in the bag.",
            ),
            Kind::Barrel => (
                "Barrel",
                super::icons::bag,
                "&7Keep your &ematerials &7in the barrel. Gear stays in the bag.",
            ),
            Kind::Smoker => (
                "Smoker",
                super::icons::flame,
                "&7Cook &emeat&7 and mill &eflour&7 fast, burning &efuel&7.",
            ),
            Kind::Furnace => (
                "Furnace",
                super::icons::flame,
                "&7Smelt ores into &eingots&7, burning &efuel&7.",
            ),
        };
    }
    if hud.station_shown && hud.trade.is_some() {
        return (
            "Trade",
            super::icons::bag,
            "&7Buy and sell with the one you spoke to.",
        );
    }
    if hud.station_shown && hud.banner_at.is_some() {
        return (
            "Banner",
            super::icons::spark,
            "&7Paint any &eglyph &7in any &ecolour&7, and dye the cloth.",
        );
    }
    match (hud.station_shown, hud.station) {
        (true, Some(st)) => (
            st.title(),
            match st {
                Station::EnchantingTable => super::icons::spark,
                _ => craft::anvil_icon,
            },
            st.blurb(),
        ),
        _ => face_info(Face::Creative),
    }
}

/// The faces the switcher offers: gear and the book always, the creative grid in Creative mode.
fn face_list(hud: &Hud) -> Vec<Face> {
    let mut v = vec![Face::Gear, Face::Book];
    if hud.creative_mode {
        v.push(Face::Creative);
    }
    v
}

/// The key that opens a face, as the player bound it. In Creative mode the Pack key opens the creative grid, so the
/// gear face has no key of its own there.
fn face_key(hud: &Hud, face: Face) -> String {
    match face {
        Face::Gear if hud.creative_mode => String::new(),
        Face::Gear | Face::Creative => hud.pack_key.clone(),
        Face::Book => hud.hub_key.clone(),
        Face::Station => String::new(),
    }
}

/// The face buttons' squares, left to right, for a header whose sheet starts at `o`.
fn face_buttons(o: Pos2, n: usize) -> Vec<Rect> {
    let right = o.x + W - MARGIN;
    let left = right - n as f32 * FACE_BUTTON - (n as f32 - 1.0) * FACE_GAP;
    (0..n)
        .map(|i| {
            Rect::from_min_size(
                pos2(left + i as f32 * (FACE_BUTTON + FACE_GAP), o.y + 5.0),
                vec2(FACE_BUTTON, FACE_BUTTON),
            )
        })
        .collect()
}

/// The Pack's header: one title and one icon for the face showing ("Inventory", "Hearthbook" or "Creative"). On a
/// switch the old pair slides up and fades while the new pair rises into its place from below, on the same weights
/// as the wells. At the right, one square button per face (the crafting button's shape, with the face's icon and its
/// key in the corner) switches the Pack to that face; the face showing is lit gold, and a gold bar under the row
/// glides to it as the faces change. The crafting button sits left of them on the gear face.
fn header(ui: &mut egui::Ui, p: &Painter, o: Pos2, w: [f32; 3], open: f32, hud: &mut Hud) {
    let title_font = display(26.0);
    for face in [Face::Gear, Face::Book, Face::Creative] {
        let (name, icon, _) = if face == Face::Creative {
            well_info(hud)
        } else {
            face_info(face)
        };
        let weight = w[face_index(face)];
        // Each pair is gone by the middle of the switch, so two never overlap.
        let a = ((weight - 0.5) / 0.5).clamp(0.0, 1.0);
        if a <= 0.0 {
            continue;
        }
        // The face coming in rises from below; the one leaving slides up.
        let dy = if face == hud.face {
            (1.0 - weight) * HEAD_SLIDE
        } else {
            -(1.0 - weight) * HEAD_SLIDE
        };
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
        let tw = p
            .layout_no_wrap(name.to_string(), title_font.clone(), egui::Color32::WHITE)
            .size()
            .x;
        q.rect_filled(
            Rect::from_min_size(pos2(tx, y + 18.0), vec2(40.0_f32.min(tw), 3.0)),
            0.0,
            colour(theme::EMBER),
        );
    }

    // The face buttons. They take clicks only while the Pack is open; a click on the face showing does nothing.
    let list = face_list(hud);
    let rects = face_buttons(o, list.len());
    let mut q = p.clone();
    q.multiply_opacity(open);
    let mut tip: Option<(Face, Rect)> = None;
    for (face, r) in list.iter().zip(&rects) {
        crate::targets::note(ui.ctx(), *r, || format!("face/{face:?}").to_lowercase());
        let resp = ui.interact(
            *r,
            Id::unique(("pack_face", face_index(*face))),
            Sense::click(),
        );
        if resp.clicked() && hud.pack_open && *face != hud.face {
            hud.set_face(*face);
        }
        let hot = ui.ctx().animate_bool_with_time(
            Id::unique(("pack_face_hot", face_index(*face))),
            resp.hovered(),
            theme::MOTION_HOVER_MS as f32 / 1000.0,
        );
        // A block's menu is no button's face: while it shows, the creative button is not lit.
        let active = if *face == Face::Creative && hud.station_shown {
            0.0
        } else {
            w[face_index(*face)]
        };
        let (_, icon, _) = face_info(*face);
        let key = face_key(hud, *face);
        face_button(&q, *r, hot, active, icon, &key);
        if resp.hovered() {
            tip = Some((*face, *r));
        }
    }
    // The gold bar under the row glides to the face showing, carried by the same weights as the wells.
    let (mut bx, mut sum) = (0.0, 0.0);
    for (face, r) in list.iter().zip(&rects) {
        let k = if *face == Face::Creative && hud.station_shown {
            0.0
        } else {
            w[face_index(*face)]
        };
        bx += k * r.center().x;
        sum += k;
    }
    if sum > 1e-3 {
        let bx = bx / sum;
        q.rect_filled(
            Rect::from_center_size(
                pos2(bx, rects[0].bottom() + 3.0),
                vec2(FACE_BUTTON - 16.0, 3.0),
            ),
            0.0,
            colour(theme::GLOW),
        );
    }
    if let Some((face, _)) = tip {
        face_tip(ui.ctx(), face, &face_key(hud, face));
    }

    // The crafting button: the face buttons' square with an anvil, left of them. It opens or closes the crafting
    // window beside the Pack and goes with the gear face: as the gear face comes in it slides out from behind the
    // face buttons and fades up; it warms on hover like they do, and turns gold with a gold bar under it while the
    // window is open.
    let gear = w[0];
    let ctx = ui.ctx().clone();
    let shown = motion::smooth(((gear - 0.35) / 0.65).clamp(0.0, 1.0));
    if shown > 0.0 {
        let slide = (1.0 - shown) * (CRAFT_GAP + CRAFT_BUTTON * 0.5);
        let craft_r = Rect::from_min_size(
            pos2(
                rects[0].left() - CRAFT_GAP - CRAFT_BUTTON + slide,
                o.y + 5.0,
            ),
            vec2(CRAFT_BUTTON, CRAFT_BUTTON),
        );
        let live = gear >= 0.999 && hud.pack_open;
        let resp = ui.interact(
            craft_r,
            Id::unique("pack_craft"),
            if live { Sense::click() } else { Sense::hover() },
        );
        if resp.clicked() {
            hud.craft_open = !hud.craft_open;
            hud.cues.push(orvale_core::sound::Event::SlotClick);
        }
        let hot = ctx.animate_bool_with_time(
            Id::unique("pack_craft_hot"),
            live && resp.hovered(),
            theme::MOTION_HOVER_MS as f32 / 1000.0,
        );
        let on = ctx.animate_bool_with_time(
            Id::unique("pack_craft_on"),
            hud.craft_open,
            BOOK_OPEN_SECS * 0.5,
        );
        let mut bp = p.clone();
        bp.multiply_opacity(open * shown);
        face_button(&bp, craft_r, hot, on, craft::anvil_icon, "");
        if on > 0.01 {
            // The open window's bar: it grows from the middle, as the face bar sits under the face showing.
            bp.rect_filled(
                Rect::from_center_size(
                    pos2(craft_r.center().x, craft_r.bottom() + 3.0),
                    vec2((FACE_BUTTON - 16.0) * motion::out_cubic(on), 3.0),
                ),
                0.0,
                colour(theme::GLOW),
            );
        }
        if live && resp.hovered() {
            let line = if hud.craft_open {
                "&7Close the crafting window."
            } else {
                "&7Every recipe you know. &eClick &7one to fill the grid."
            };
            label_tip(&ctx, "Crafting", line, "", theme::EMBER);
        }
    }
}

/// One face button: the crafting button's chamfered stone face with the face's icon. `hot` is the hover (0 to 1) and
/// `active` how much the face is showing (0 to 1): the frame warms to orange on hover and turns gold as the face
/// comes in. The face's key sits small in the bottom-right corner, as a hotbar key's number does.
fn face_button(
    p: &Painter,
    r: Rect,
    hot: f32,
    active: f32,
    icon: fn(&Painter, Pos2, f32),
    key: &str,
) {
    let cut = 6.0;
    let fill = lerp3(theme::PANEL, theme::HAZE, hot.max(active * 0.6));
    crate::menu::look::chamfer_fill(p, r, cut, colour(fill));
    let edge = if active > 0.5 {
        theme::GLOW
    } else if hot > 0.01 {
        lerp3(theme::STROKE, theme::EMBER, hot)
    } else {
        theme::STROKE
    };
    crate::menu::look::bevel(p, r, cut, colour(edge), 0.22 + 0.2 * active.max(hot));
    crate::menu::look::chamfer_line(
        p,
        r.shrink(theme::PANEL_FRAME_INSET),
        (cut - theme::PANEL_FRAME_INSET).max(1.0),
        Stroke::new(
            1.0_f32,
            colour(lerp3(theme::RULE, theme::EMBER, active * 0.8)),
        ),
    );
    // The icon lifts a point on hover, as a pressed-in slot would rise to meet the pointer.
    // Every glyph sits 2 points above the centre (centred in x), so it clears the small key letter under its corner.
    icon(p, r.center() - vec2(0.0, 2.0 + hot * 1.5), 2.5);
    if !key.is_empty() && key.chars().count() <= 3 {
        p.text(
            r.right_bottom() - vec2(5.0, 3.0),
            Align2::RIGHT_BOTTOM,
            key,
            display(10.0),
            colour(if active > 0.5 {
                theme::GLOW
            } else {
                theme::FAINT
            }),
        );
    }
}

fn lerp3(a: theme::Rgb, b: theme::Rgb, t: f32) -> theme::Rgb {
    let t = t.clamp(0.0, 1.0);
    let m = |i: usize| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t).round() as u8;
    [m(0), m(1), m(2)]
}

/// A face button's tooltip: its name in the face's colour, its key, and what the face holds.
fn face_tip(ctx: &Context, face: Face, key: &str) {
    let (name, _, line) = face_info(face);
    let accent = match face {
        Face::Gear => theme::EMBER,
        Face::Book => theme::GLOW,
        Face::Creative => [0x55, 0xFF, 0xFF],
        Face::Station => theme::EMBER,
    };
    label_tip(ctx, name, line, key, accent);
}

/// A header button's tooltip, drawn at the pointer by the game's label tips (the item tooltips' look).
fn label_tip(ctx: &Context, title: &str, line: &str, key: &str, accent: theme::Rgb) {
    let Some(at) = ctx.input(|i| i.pointer.hover_pos()) else {
        return;
    };
    super::show_label_tip(
        ctx,
        &super::LabelTip {
            title,
            title_rgb: accent,
            key: (!key.is_empty()).then_some(key),
            lines: &[line],
            accent,
            bar: None,
        },
        at,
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
    reveal_p: f32,
) {
    let click = |s: Sense| if live { s } else { Sense::hover() };
    // The face's four groups (gear, equipment, the dwarf's frame, crafting) come in one after another as its well
    // grows: each fades in and rises a few points into place on the shared reveal rule.
    let cas = reveal::Cascade::new(reveal_p, 4, reveal::RISE);
    let group = |i: usize| {
        let b = cas.at(i);
        let mut q = p.clone();
        q.multiply_opacity(b.alpha);
        (q, g + vec2(0.0, b.rise))
    };
    // Gear: two columns of four. The left column is the armour (gear slots 0 to 3), the right one the trinkets
    // (gear slots 4 to 7, in `Trinket::ALL` order). Both use the same slot size and gap.
    let armour: [Option<Gear>; 4] = profile.equipment.armour.clone();
    let trinkets: [Option<Gear>; 4] = profile.equipment.accessories.clone();
    let columns = [
        // "Gear" spans the armour and the dwarf's frame; "Equipment" its own column up to the crafting group.
        (
            GEAR_X,
            0usize,
            armour,
            "Gear",
            TRINKET_X - PREVIEW_GAP - GEAR_X,
        ),
        (
            TRINKET_X,
            4usize,
            trinkets,
            "Equipment",
            CRAFT_X - GUTTER - TRINKET_X,
        ),
    ];
    for (ci, (x, base, pieces, label, width)) in columns.into_iter().enumerate() {
        let (q, o) = group(ci);
        let p = &q;
        section_title(p, o + vec2(x, TOP_Y - SECTION_TITLE_H), width, label, open);
        for (row, piece) in pieces.into_iter().enumerate() {
            let slot = base + row;
            let r = Rect::from_min_size(
                o + vec2(x, TOP_Y + row as f32 * (GEAR_SLOT + GAP)),
                vec2(GEAR_SLOT, GEAR_SLOT),
            );
            let resp = ui.interact(
                r,
                Id::unique(("gear", slot)),
                click(Sense::click_and_drag()),
            );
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
    cutout_frame(&group(2).0, cut);
    let (q, o) = group(3);
    let p = &q;

    // The 2 by 2 crafting grid. Pick a bag material, then click a cell to place its kind there; a right
    // click clears the cell. The output shows the recipe the cells make from the bag, and a click crafts it.
    section_title(
        p,
        o + vec2(CRAFT_X, CRAFT_Y - SECTION_TITLE_H),
        OUT_X + SLOT - CRAFT_X,
        "Crafting",
        open,
    );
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
            Id::unique(("craft_cell", i)),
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
    let made = recipe::match_cells(slots::pack_cells(&hud.grid), hud.grid_prefer);
    // The arrow from the grid to the output, centred on the grid.
    let mid = CRAFT_Y + (SLOT + GAP + SLOT) * 0.5;
    arrow(p, o + vec2(ARROW_X + ARROW_W / 2.0, mid));
    let out = Rect::from_min_size(o + vec2(OUT_X, mid - SLOT * 0.5), vec2(SLOT, SLOT));
    let out_resp = ui.interact(out, Id::unique("craft_out"), click(Sense::click()));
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
            slots::pack_cells_mut(&mut hud.grid),
            &mut profile.inventory,
            shift,
            hud.grid_prefer,
        );
        hud.craft_failed = result.is_err();
        if let Ok(done) = result {
            hud.pops.push((Slot::Craft(0), 0.0));
            hud.cues.push(orvale_core::sound::craft_event(&done.recipe));
            // What was made can open more recipes (planks open sticks).
            let held: Vec<&str> = hud.grid.iter().flatten().map(|&(k, _)| k).collect();
            recipe::sync_unlocks(profile, &held);
            profile
                .hearth
                .record(orvale_core::gameplay::hearth::Find::Craft, done.recipe.key);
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
/// An empty gear slot's silhouette (helmet, chestplate, ...), greyed: the Pack's and the Hearthbook profile's blanks.
pub fn blank_slot(p: &Painter, r: Rect, slot: usize) {
    // The gear slots have their own glyphs (`glyphs::slot_code`): drawn grey, in whole-number cells, centred.
    if let Some(glyph) = GEAR_NAMES
        .get(slot)
        .and_then(|n| orvale_core::glyphs::slot_code(&n.to_lowercase()))
        .map(orvale_core::glyphs::glyph)
    {
        let cell = (r.width() * 0.8 / 14.0).floor().max(1.0);
        crate::menu::sprite::draw_mono_centred(p, glyph, [110, 108, 120], r.center(), cell);
        return;
    }
    let Some(art) = profile_page::icon(GEAR_ART[slot]) else {
        return;
    };
    let px = r.width() * 0.8 / 12.0;
    let size = crate::menu::sprite::size(px);
    let at = pos2(r.center().x - size / 2.0, r.center().y - size / 2.0);
    crate::menu::sprite::draw(p, art, orvale_core::hub::sprites::color, at, px, true);
}

/// The section title used by the Pack and the Hearthbook's Your Profile page (Nate, 10 Dec: one style for both): the
/// name in the display face in cream, a short ember bar under its first letters (the header's underline, smaller),
/// and a hairline rule running on from the name to `width`, so the title spans its group. `at` is the top left; the
/// title takes `SECTION_TITLE_H` points. Its words come in one after another with `open` (0 to 1).
pub fn section_title(p: &Painter, at: Pos2, width: f32, text: &str, open: f32) {
    let font = display(17.0);
    reveal::words(
        p,
        at,
        Align2::LEFT_TOP,
        text,
        font.clone(),
        colour(theme::CREAM),
        open,
    );
    let tw = p
        .layout_no_wrap(text.to_string(), font, egui::Color32::WHITE)
        .size()
        .x;
    let mut q = p.clone();
    q.multiply_opacity(open.clamp(0.0, 1.0));
    q.rect_filled(
        Rect::from_min_size(at + vec2(0.0, 22.0), vec2(tw.min(18.0), 2.0)),
        0.0,
        colour(theme::EMBER),
    );
    let rule_x = at.x + tw + 10.0;
    if at.x + width - rule_x > 12.0 {
        q.line_segment(
            [pos2(rule_x, at.y + 12.0), pos2(at.x + width, at.y + 12.0)],
            Stroke::new(1.0_f32, colour(theme::RULE)),
        );
    }
}

/// The height a `section_title` takes above its group, gap included.
pub const SECTION_TITLE_H: f32 = 28.0;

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
                crate::targets::note(ui.ctx(), r, || format!("bag/{i}"));
                let resp = ui.interact(r, Id::unique(("bag", i)), sense);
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
                    } else if matches!(profile.inventory.get(i), Some(Stack::Material { key, .. }) if orvale_core::food::of(key).is_some())
                    {
                        hud.eat_request = Some(i);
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
                crate::targets::note(ui.ctx(), r, || format!("hot/{}", col + 1));
                let resp = ui.interact(r, Id::unique(("hot", col)), sense);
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
    fn the_three_wells_always_fill_the_room_and_meet_without_a_gap() {
        let base = Rect::from_min_size(pos2(100.0, 200.0), vec2(W, H));
        for extra in [
            [0.0, 0.0, 0.0],
            [0.0, 24.0, 60.0],
            [0.0, BOOK_EXTRA, CREATIVE_EXTRA],
        ] {
            // Every pair of faces swapping, and a three-way mix part-way through a turned-round switch.
            let mut mixes = Vec::new();
            for i in 0..=20 {
                let t = i as f32 / 20.0;
                mixes.push([1.0 - t, t, 0.0]);
                mixes.push([1.0 - t, 0.0, t]);
                mixes.push([0.0, t, 1.0 - t]);
            }
            mixes.push([0.2, 0.3, 0.5]);
            for w in mixes {
                let (sheet, [gear, book, creative]) = faces(base, extra, w);
                assert!((book.bottom() - creative.top()).abs() < 1e-3, "{w:?}");
                assert!((creative.bottom() - gear.top()).abs() < 1e-3, "{w:?}");
                assert!(
                    (book.top() - (sheet.top() + WELL_TOP)).abs() < 1e-3,
                    "{w:?}"
                );
                assert!((gear.bottom() - (base.top() + WELL_BOTTOM)).abs() < 1e-3);
                for r in [gear, book, creative] {
                    assert!(r.height() >= -1e-3);
                }
                // The bag and hotbar never move, so the sheet's bottom is fixed.
                assert_eq!(sheet.bottom(), base.bottom());
            }
            for (k, want) in [GEAR_H, GEAR_H + extra[1], GEAR_H + extra[2]]
                .iter()
                .enumerate()
            {
                let mut w = [0.0; 3];
                w[k] = 1.0;
                let (_, wells) = faces(base, extra, w);
                for (i, r) in wells.iter().enumerate() {
                    let h = if i == k { *want } else { 0.0 };
                    assert!((r.height() - h).abs() < 1e-3, "face {k}, well {i}");
                }
            }
        }
    }

    /// Any run of E, M and face-button presses, in or out of Creative mode, settles the Pack on one face with its
    /// weight whole, and the weights always share the room out exactly.
    #[test]
    fn the_faces_always_settle_whatever_the_presses() {
        let mut seed = 0x9E37_79B9_u32;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed
        };
        for run in 0..300 {
            let mut hud = Hud {
                creative_mode: run % 2 == 0,
                ..Hud::default()
            };
            for _ in 0..(next() % 12 + 1) {
                match next() % 5 {
                    0 => {
                        hud.press_pack();
                    }
                    1 => {
                        hud.press_book();
                    }
                    2 => {
                        hud.press_creative();
                    }
                    3 if hud.pack_open => hud.set_face(Face::Gear),
                    _ if hud.pack_open => hud.set_face(Face::Creative),
                    _ => {}
                }
                for _ in 0..(next() % 30) {
                    hud.step_pack_motion(1.0 / 60.0);
                    let w = weights(&hud);
                    assert!((w.iter().sum::<f32>() - 1.0).abs() < 1e-4);
                }
            }
            for _ in 0..120 {
                hud.step_pack_motion(1.0 / 60.0);
            }
            if hud.pack_open {
                let w = weights(&hud);
                assert!(
                    (w[face_index(hud.face)] - 1.0).abs() < 1e-4,
                    "{:?} {w:?}",
                    hud.face
                );
                assert_eq!(hud.book_open, hud.face == Face::Book);
                assert_eq!(hud.creative_open, hud.face == Face::Creative);
            } else {
                assert!(!hud.book_open && !hud.creative_open);
            }
        }
    }

    #[test]
    fn the_face_buttons_sit_in_the_header_clear_of_the_title() {
        let o = pos2(0.0, 0.0);
        for n in [2, 3] {
            let r = face_buttons(o, n);
            assert_eq!(r.len(), n);
            assert!((r[n - 1].right() - (W - MARGIN)).abs() < 1e-3);
            // Clear of the crafting button and the widest title ("Hearthbook" at 26 points is about 130 wide).
            assert!(r[0].left() - CRAFT_GAP - CRAFT_BUTTON > MARGIN + 48.0 + 140.0);
            assert!(r[0].bottom() < WELL_TOP);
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
