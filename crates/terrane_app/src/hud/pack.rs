//! The Pack (E): one panel centred on the screen. The gear row and the 2 by 2 crafting grid sit at the top; below
//! them the bag and the hotbar are one grid of nine columns: three bag rows, then the hotbar row, with no labels.
//! The crafting button at the top right opens the crafting window (`craft.rs`). Clicks select a bag slot and bind
//! it to the selected hotbar key; a right click equips gear; a click on a hotbar cell selects that key.

use super::craft;
use super::{colour, display, paint_slot, Hud};
use egui::{
    pos2, vec2, Align2, Context, Id, LayerId, Order, Painter, Rect, Sense, Shape, Stroke,
    StrokeKind,
};
use orvale::gameplay::data;
use orvale::gameplay::inventory::{Stack, HOTBAR_SIZE};
use orvale::gameplay::item::{self, Gear, Layer};
use orvale::gameplay::profile::Profile;
use orvale::gameplay::rarity;
use orvale::theme;

use super::body;

const W: f32 = 600.0;
const H: f32 = 508.0;
const SLOT: f32 = 56.0;
const GAP: f32 = 6.0;
/// The bag is three rows of nine; the hotbar is a fourth row of nine below it.
const BAG_COLS: usize = 9;
const BAG_ROWS: usize = 3;
/// The crafting button's square, at the top right of the panel.
const CRAFT_BUTTON: f32 = 44.0;
/// Where the grid starts: the gear row is at the top left, the 2 by 2 crafting grid sits beside it.
const GRID_X: f32 = 372.0;
const GRID_Y: f32 = 96.0;
/// The crafting output, to the right of the 2 by 2 grid.
const OUT_X: f32 = 520.0;
const OUT_Y: f32 = 127.0;
/// The top of the bag and hotbar grid.
const BAG_Y: f32 = 236.0;

pub fn show(ctx: &Context, hud: &mut Hud, profile: &mut Profile) {
    let screen = ctx.screen_rect();
    let o = pos2(screen.center().x - W * 0.5, screen.center().y - H * 0.5);
    let mut hovered_bag: Option<usize> = None;

    egui::Area::new(Id::new("hud_pack"))
        .fixed_pos(o)
        .order(Order::Middle)
        .show(ctx, |ui| {
            ui.set_min_size(vec2(W, H));
            let p = ui.painter().clone();
            panel(&p, o, W, H);
            p.text(
                o + vec2(24.0, 18.0),
                Align2::LEFT_TOP,
                "Pack",
                display(24.0),
                colour(theme::CREAM),
            );
            p.rect_filled(
                Rect::from_min_size(o + vec2(24.0, 52.0), vec2(40.0, 4.0)),
                0.0,
                colour(theme::EMBER),
            );

            // The crafting button: opens or closes the crafting window beside the Pack.
            let craft_r = Rect::from_min_size(
                o + vec2(W - CRAFT_BUTTON - 24.0, 16.0),
                vec2(CRAFT_BUTTON, CRAFT_BUTTON),
            );
            let resp = ui.interact(craft_r, Id::new("pack_craft"), Sense::click());
            if resp.clicked() {
                hud.craft_open = !hud.craft_open;
            }
            craft::paint_button(&p, craft_r, resp.hovered(), hud.craft_open);
            resp.on_hover_text("Crafting");

            // Gear: one row of four. Three armour pieces and the first accessory; the second accessory is not
            // shown yet.
            p.text(
                o + vec2(24.0, 76.0),
                Align2::LEFT_TOP,
                "Gear",
                display(14.0),
                colour(theme::FAINT),
            );
            let gear: [Option<Gear>; 4] = [
                profile.equipment.armour[0].clone(),
                profile.equipment.armour[1].clone(),
                profile.equipment.armour[2].clone(),
                profile.equipment.accessories[0].clone(),
            ];
            for (i, piece) in gear.into_iter().enumerate() {
                let r = Rect::from_min_size(
                    o + vec2(24.0 + i as f32 * (SLOT + GAP), GRID_Y),
                    vec2(SLOT, SLOT),
                );
                let resp = ui.interact(r, Id::new(("gear", i)), Sense::hover());
                let stack = piece.map(Stack::Gear);
                paint_slot(&p, r, stack.as_ref(), false, None, resp.hovered());
            }

            // The 2 by 2 crafting grid. Pick a bag material, then click a cell to place its kind there; a right
            // click clears the cell. The output shows the recipe the cells make from the bag, and a click crafts it.
            for i in 0..4 {
                let (col, row) = (i % 2, i / 2);
                let r = Rect::from_min_size(
                    o + vec2(
                        GRID_X + col as f32 * (SLOT + GAP),
                        GRID_Y + row as f32 * (SLOT + GAP),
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
            // An arrow from the grid to the output.
            let arrow = |dy: f32| o + vec2(488.0, dy);
            p.add(Shape::convex_polygon(
                vec![
                    arrow(OUT_Y + 22.0),
                    arrow(OUT_Y + 34.0),
                    o + vec2(506.0, OUT_Y + 28.0),
                ],
                colour(theme::FAINT),
                Stroke::NONE,
            ));
            let out = Rect::from_min_size(o + vec2(OUT_X, OUT_Y), vec2(SLOT, SLOT));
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

            hovered_bag = bag_grid(ui, o + vec2(24.0, BAG_Y), hud, profile);
        });

    // The crafting window is always asked: it slides in when open, and sits still while the Pack is open.
    craft::show(ctx, hud, profile, screen.center().x + W * 0.5);
    bag_tooltip(ctx, profile, hovered_bag);
}

/// The bag and the hotbar as one grid, drawn from `origin` (its top left): three bag rows of nine, then the
/// hotbar row with its key numbers. A click on a bag cell selects it and binds it to the selected hotbar key; a
/// right click equips it; a click on a hotbar cell selects that key. Returns the bag slot under the pointer, so the
/// caller can show its tooltip. The Pack panel and the Hearthbook's Storage page both draw the bag this way.
pub fn bag_grid(
    ui: &mut egui::Ui,
    origin: egui::Pos2,
    hud: &mut Hud,
    profile: &mut Profile,
) -> Option<usize> {
    let p = ui.painter().clone();
    let mut hovered_bag = None;
    for row in 0..BAG_ROWS + 1 {
        for col in 0..BAG_COLS {
            let r = Rect::from_min_size(
                origin + vec2(col as f32 * (SLOT + GAP), row as f32 * (SLOT + GAP)),
                vec2(SLOT, SLOT),
            );
            if row < BAG_ROWS {
                let i = row * BAG_COLS + col;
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
                    Some(col + 1),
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

/// The panel: a chamfered fill in the panel colour, a stroke outline, a hard shadow underneath, and an inner rule.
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
        assert_eq!(BAG_COLS * BAG_ROWS, DEFAULT_SLOTS);
    }

    #[test]
    fn the_hotbar_row_is_as_wide_as_the_bag_rows() {
        assert_eq!(HOTBAR_SIZE, BAG_COLS);
    }
}
