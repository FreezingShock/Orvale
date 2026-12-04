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
    pos2, vec2, Align2, Context, Id, LayerId, Order, Painter, Pos2, Rect, Sense, Shape, Stroke,
    StrokeKind,
};
use orvale::gameplay::data;
use orvale::gameplay::inventory::{Stack, HOTBAR_SIZE};
use orvale::gameplay::item::{self, Gear, Layer};
use orvale::gameplay::profile::Profile;
use orvale::gameplay::rarity;
use orvale::theme;

use super::body;

/// The panel's size in egui points.
const W: f32 = 546.0;
const H: f32 = 570.0;
const SLOT: f32 = 50.0;
const GAP: f32 = 6.0;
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
const TOP_Y: f32 = 92.0;
/// The gear column: four slots down the left.
const GEAR_X: f32 = MARGIN;
/// The dwarf's cutout: as tall as the gear column, between the gear and the crafting grid.
const PREVIEW_X: f32 = GEAR_X + SLOT + 14.0;
const PREVIEW_W: f32 = 172.0;
const PREVIEW_H: f32 = 4.0 * SLOT + 3.0 * GAP;
/// The crafting grid, its arrow and the output, to the right.
const CRAFT_X: f32 = 292.0;
const ARROW_X: f32 = 412.0;
const OUT_X: f32 = 470.0;
/// The top of the bag grid.
const BAG_Y: f32 = TOP_Y + PREVIEW_H + 16.0;
/// The space kept clear under the Pack for the hotbar on the screen (its height and its margin).
const HOTBAR_RESERVE: f32 = 96.0;
/// The space kept clear at the top for the time chip, which sits centred above the Pack.
const TOP_CLEAR: f32 = 54.0;

/// How a bag grid is laid out: the size of a slot, the gap between slots, and the extra gap above the hotbar row.
#[derive(Clone, Copy)]
pub struct Grid {
    pub slot: f32,
    pub gap: f32,
    pub hotbar_gap: f32,
    /// Whether each hotbar cell shows its key number.
    pub key_numbers: bool,
}

/// The grid the Hearthbook's Storage page draws. Kept as it was, so the Storage page does not move.
pub const STORAGE_GRID: Grid = Grid {
    slot: 56.0,
    gap: 6.0,
    hotbar_gap: 0.0,
    key_numbers: true,
};

/// The grid the Pack draws.
const PACK_GRID: Grid = Grid {
    slot: SLOT,
    gap: GAP,
    hotbar_gap: HOTBAR_GAP,
    key_numbers: false,
};

/// The Pack's rectangle on a screen (egui points): centred across, and centred in the room above the hotbar.
pub fn panel_rect(screen: Rect) -> Rect {
    let area_top = screen.top() + TOP_CLEAR;
    let area_bottom = screen.bottom() - HOTBAR_RESERVE;
    let top = (area_top + (area_bottom - area_top - H) * 0.5).max(area_top);
    let left = screen.center().x - W * 0.5;
    Rect::from_min_size(pos2(left, top), vec2(W, H))
}

/// The dwarf's cutout inside the Pack, on a screen (egui points).
pub fn preview_rect(screen: Rect) -> Rect {
    let o = panel_rect(screen).min;
    Rect::from_min_size(o + vec2(PREVIEW_X, TOP_Y), vec2(PREVIEW_W, PREVIEW_H))
}

pub fn show(ctx: &Context, hud: &mut Hud, profile: &mut Profile) {
    let screen = ctx.screen_rect();
    let rect = panel_rect(screen);
    let o = rect.min;
    let glass = liquid::on(ctx);
    let cut = preview_rect(screen);
    // Without glass the dwarf has no cutout to stand in: the solid panel would cover it. So it is left out.
    hud.preview_rect = glass.then_some(cut);
    let mut hovered_bag: Option<usize> = None;

    // The glass, in the order it is drawn: the world blurred and dimmed behind the Pack, the sheet, and the clear
    // cutout on top of the sheet. The hotbar and the Pack's own shapes are drawn over it.
    if glass {
        liquid::scrim(ctx, liquid::DIM_TOP, liquid::DIM_BOTTOM);
        liquid::sheet(ctx, rect);
        liquid::window(ctx, cut);
    }

    egui::Area::new(Id::new("hud_pack"))
        .fixed_pos(o)
        .order(Order::Middle)
        .fade_in(false)
        .show(ctx, |ui| {
            ui.set_min_size(vec2(W, H));
            let p = ui.painter().clone();
            if !glass {
                panel(&p, o, W, H);
            }
            p.text(
                o + vec2(MARGIN, 14.0),
                Align2::LEFT_TOP,
                "Pack",
                display(24.0),
                colour(theme::CREAM),
            );
            p.rect_filled(
                Rect::from_min_size(o + vec2(MARGIN, 46.0), vec2(40.0, 4.0)),
                0.0,
                colour(theme::EMBER),
            );

            // The crafting button: opens or closes the crafting window beside the Pack.
            let craft_r = Rect::from_min_size(
                o + vec2(W - CRAFT_BUTTON - MARGIN, 12.0),
                vec2(CRAFT_BUTTON, CRAFT_BUTTON),
            );
            let resp = ui.interact(craft_r, Id::new("pack_craft"), Sense::click());
            if resp.clicked() {
                hud.craft_open = !hud.craft_open;
            }
            craft::paint_button(&p, craft_r, resp.hovered(), hud.craft_open);
            resp.on_hover_text("Crafting");

            // Gear: one column of four. Three armour pieces and the first accessory; the second accessory is not
            // shown yet.
            section_label(&p, o + vec2(GEAR_X, TOP_Y - 28.0), "Gear");
            let gear: [Option<Gear>; 4] = [
                profile.equipment.armour[0].clone(),
                profile.equipment.armour[1].clone(),
                profile.equipment.armour[2].clone(),
                profile.equipment.accessories[0].clone(),
            ];
            for (i, piece) in gear.into_iter().enumerate() {
                let r = Rect::from_min_size(
                    o + vec2(GEAR_X, TOP_Y + i as f32 * (SLOT + GAP)),
                    vec2(SLOT, SLOT),
                );
                let resp = ui.interact(r, Id::new(("gear", i)), Sense::hover());
                let stack = piece.map(Stack::Gear);
                paint_slot(&p, r, stack.as_ref(), false, None, resp.hovered());
            }

            // The dwarf's cutout: a sharp frame. The glass inside it is clear, and the dwarf is drawn over it.
            cutout_frame(&p, cut);

            // The 2 by 2 crafting grid. Pick a bag material, then click a cell to place its kind there; a right
            // click clears the cell. The output shows the recipe the cells make from the bag, and a click crafts it.
            section_label(&p, o + vec2(CRAFT_X, TOP_Y - 28.0), "Crafting");
            for i in 0..4 {
                let (col, row) = (i % 2, i / 2);
                let r = Rect::from_min_size(
                    o + vec2(
                        CRAFT_X + col as f32 * (SLOT + GAP),
                        TOP_Y + row as f32 * (SLOT + GAP),
                    ),
                    vec2(SLOT, SLOT),
                );
                let resp = ui.interact(r, Id::new(("craft_cell", i)), Sense::click());
                if resp.clicked() {
                    if let Some(Stack::Material { key, .. }) = profile.inventory.get(hud.selected) {
                        hud.grid[i] = Some(*key);
                    }
                }
                if resp.secondary_clicked() {
                    hud.grid[i] = None;
                }
                let stack = hud.grid[i].map(|key| Stack::Material { key, count: 1 });
                paint_slot(&p, r, stack.as_ref(), false, None, resp.hovered());
            }
            let cells: Vec<&str> = hud.grid.iter().flatten().copied().collect();
            let made = craft::match_grid(&cells, &profile.inventory);
            // The arrow from the grid to the output, centred on the grid.
            let mid = TOP_Y + (SLOT + GAP + SLOT) * 0.5;
            arrow(&p, o + vec2(ARROW_X + 16.0, mid));
            let out = Rect::from_min_size(o + vec2(OUT_X, mid - SLOT * 0.5), vec2(SLOT, SLOT));
            let out_resp = ui.interact(out, Id::new("craft_out"), Sense::click());
            let out_stack = made.map(|d| Stack::Gear(Gear::new(d.key)));
            paint_slot(
                &p,
                out,
                out_stack.as_ref(),
                made.is_some(),
                None,
                out_resp.hovered(),
            );
            if out_resp.clicked() {
                if let Some(def) = made {
                    hud.craft_failed = item::craft(def.key, &mut profile.inventory).is_err();
                }
            }

            hovered_bag = bag_grid_with(ui, o + vec2(MARGIN, BAG_Y), hud, profile, PACK_GRID);
        });

    // The crafting window is always asked: it slides in when open, and sits still while the Pack is open. It is
    // centred on the Pack, beside it.
    craft::show(ctx, hud, profile, rect);
    bag_tooltip(ctx, profile, hovered_bag);
}

/// A small faint heading above a group, in Spectral's display face.
fn section_label(p: &Painter, at: Pos2, text: &str) {
    p.text(
        at,
        Align2::LEFT_TOP,
        text,
        display(18.0),
        colour(theme::FAINT),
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
fn cutout_frame(p: &Painter, cut: Rect) {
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
    bag_grid_with(ui, origin, hud, profile, STORAGE_GRID)
}

/// `bag_grid`, laid out with `g`.
fn bag_grid_with(
    ui: &mut egui::Ui,
    origin: egui::Pos2,
    hud: &mut Hud,
    profile: &mut Profile,
    g: Grid,
) -> Option<usize> {
    let p = ui.painter().clone();
    let pitch = g.slot + g.gap;
    let mut hovered_bag = None;
    for row in 0..BAG_ROWS + 1 {
        let y = row as f32 * pitch + if row == BAG_ROWS { g.hotbar_gap } else { 0.0 };
        for col in 0..BAG_COLS {
            let r = Rect::from_min_size(origin + vec2(col as f32 * pitch, y), vec2(g.slot, g.slot));
            if row < BAG_ROWS {
                let i = BAG_BASE + row * BAG_COLS + col;
                let resp = ui.interact(r, Id::new(("bag", i)), Sense::click());
                if resp.clicked() {
                    hud.selected = i;
                    profile.hotbar.bind(profile.hotbar.selected(), i);
                }
                if resp.secondary_clicked() {
                    let _ = profile.equip(i);
                }
                if resp.hovered() {
                    hovered_bag = Some(i);
                }
                paint_slot(
                    &p,
                    r,
                    profile.inventory.get(i),
                    i == hud.selected,
                    None,
                    resp.hovered(),
                );
            } else if col < HOTBAR_SIZE {
                let resp = ui.interact(r, Id::new(("hot", col)), Sense::click());
                if resp.clicked() {
                    profile.hotbar.select(col);
                }
                let stack = profile
                    .hotbar
                    .binding(col)
                    .and_then(|s| profile.inventory.get(s));
                paint_slot(
                    &p,
                    r,
                    stack,
                    col == profile.hotbar.selected(),
                    g.key_numbers.then_some(col + 1),
                    resp.hovered(),
                );
            }
        }
    }
    hovered_bag
}

/// The bag's tooltip for the slot under the pointer, drawn where the pointer is. Public so a page that draws
/// `bag_grid` can show the same tooltip.
pub fn bag_tooltip(ctx: &Context, profile: &Profile, slot: Option<usize>) {
    if let Some(stack) = slot.and_then(|s| profile.inventory.get(s)) {
        tooltip(ctx, stack);
    }
}

/// The panel drawn solid, for when there is no glass: a chamfered fill in the panel colour, a stroke outline, a hard
/// shadow underneath, and an inner rule. The glass sheet replaces it when the glass is on.
pub(super) fn panel(p: &Painter, o: egui::Pos2, w: f32, h: f32) {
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

/// A tooltip beside the pointer: the item's name in its rarity colour, its kind and tier, and its power or prefix.
fn tooltip(ctx: &Context, stack: &Stack) {
    let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) else {
        return;
    };
    let p = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::new("hud_tip")));
    let rar = rarity::of(stack);
    let (name, lines): (String, Vec<String>) = match stack {
        Stack::Material { key, count } => {
            let m = data::material(key);
            (
                m.map_or(key.to_string(), |m| m.name.to_string()),
                vec![format!(
                    "Material · stack {count} of {}",
                    orvale::gameplay::inventory::STACK_LIMIT
                )],
            )
        }
        Stack::Gear(gear) => {
            let Some(def) = gear.def() else { return };
            let kind = match def.layer {
                Layer::Tool(a) => format!("Tool · {}", a.name()),
                Layer::Armour(_) => "Armour".to_string(),
                Layer::Accessory => "Accessory".to_string(),
            };
            let mut lines = vec![format!("{kind} · Tier {}", def.tier)];
            if def.power > 0.0 {
                lines.push(format!("Power {:.1}", def.power));
            }
            if let Some(prefix) = gear.prefix {
                let name = data::PREFIXES
                    .iter()
                    .find(|x| x.key == prefix)
                    .map_or(prefix, |x| x.name);
                lines.push(format!("Prefix: {name}"));
            }
            (def.name.to_string(), lines)
        }
    };
    let width = 240.0;
    let height = 30.0 + 22.0 * lines.len() as f32 + 14.0;
    let r = Rect::from_min_size(pos + vec2(18.0, 18.0), vec2(width, height));
    p.rect_filled(r, 0.0, colour(theme::NIGHT));
    p.rect_stroke(
        r,
        0.0,
        Stroke::new(2.0_f32, colour(rar.colour())),
        StrokeKind::Inside,
    );
    p.text(
        r.left_top() + vec2(12.0, 10.0),
        Align2::LEFT_TOP,
        name,
        display(20.0),
        colour(rar.colour()),
    );
    for (i, line) in lines.iter().enumerate() {
        p.text(
            r.left_top() + vec2(12.0, 38.0 + 22.0 * i as f32),
            Align2::LEFT_TOP,
            line,
            body(15.0),
            colour(theme::MUTED),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use orvale::gameplay::inventory::DEFAULT_SLOTS;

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
        // The hotbar sits 12 points above the screen's foot and is 64 points tall, so the Pack must end above it.
        for (w, h) in [
            (1024.0, 768.0),
            (1280.0, 720.0),
            (1366.0, 768.0),
            (1920.0, 1080.0),
        ] {
            let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(w, h));
            let panel = panel_rect(screen);
            let hotbar_top = h - 12.0 - 64.0;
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
