//! The Pack (E): one panel with the gear column on the left, the bag in the middle, the craft list on the right,
//! and the hotbar row along the bottom. Clicks select a bag slot and bind it to the selected hotbar key; a right
//! click equips gear; a click on a recipe crafts it from the bag. The panel sits left of centre, so the dwarf
//! preview has the right side of the screen.

use super::{body, colour, display, paint_slot, Hud};
use egui::{
    pos2, vec2, Align2, Context, Id, LayerId, Order, Painter, Rect, Sense, Shape, Stroke,
    StrokeKind,
};
use orvale::gameplay::data;
use orvale::gameplay::inventory::{Stack, HOTBAR_SIZE};
use orvale::gameplay::item::ItemDef;
use orvale::gameplay::item::{self, Gear, Layer};
use orvale::gameplay::profile::Profile;
use orvale::gameplay::rarity;
use orvale::theme;

const W: f32 = 720.0;
const H: f32 = 520.0;
const SLOT: f32 = 56.0;
const GAP: f32 = 6.0;
const BAG_COLS: usize = 6;

pub fn show(ctx: &Context, hud: &mut Hud, profile: &mut Profile) {
    let screen = ctx.screen_rect();
    let o = pos2(screen.center().x - 470.0, screen.center().y - H * 0.5);
    let mut hovered_bag: Option<usize> = None;
    let mut craft: Option<&'static str> = None;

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
            p.text(
                o + vec2(W - 24.0, 22.0),
                Align2::RIGHT_TOP,
                "E closes · Q drops",
                body(15.0),
                colour(theme::FAINT),
            );
            for (x, label) in [(24.0, "Gear"), (104.0, "Bag · 24 slots"), (500.0, "Craft")] {
                p.text(
                    o + vec2(x, 84.0),
                    Align2::LEFT_TOP,
                    label,
                    display(14.0),
                    colour(theme::FAINT),
                );
            }

            // Gear: three armour pieces and the first accessory. The second accessory is not shown yet.
            let gear: [Option<Gear>; 4] = [
                profile.equipment.armour[0].clone(),
                profile.equipment.armour[1].clone(),
                profile.equipment.armour[2].clone(),
                profile.equipment.accessories[0].clone(),
            ];
            for (i, piece) in gear.into_iter().enumerate() {
                let r = Rect::from_min_size(
                    o + vec2(24.0, 108.0 + i as f32 * (SLOT + 6.0)),
                    vec2(SLOT, SLOT),
                );
                let resp = ui.interact(r, Id::new(("gear", i)), Sense::hover());
                let stack = piece.map(Stack::Gear);
                paint_slot(&p, r, stack.as_ref(), false, None, resp.hovered());
            }

            // The bag: 24 slots, six across and four down.
            for i in 0..orvale::gameplay::inventory::DEFAULT_SLOTS {
                let (col, row) = (i % BAG_COLS, i / BAG_COLS);
                let r = Rect::from_min_size(
                    o + vec2(
                        104.0 + col as f32 * (SLOT + GAP),
                        108.0 + row as f32 * (SLOT + GAP),
                    ),
                    vec2(SLOT, SLOT),
                );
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
            }

            // The hotbar row: nine keys bound to bag slots.
            p.text(
                o + vec2(24.0, 368.0),
                Align2::LEFT_TOP,
                "Hotbar",
                display(14.0),
                colour(theme::FAINT),
            );
            for k in 0..HOTBAR_SIZE {
                let r = Rect::from_min_size(
                    o + vec2(24.0 + k as f32 * (SLOT + GAP), 392.0),
                    vec2(SLOT, SLOT),
                );
                let resp = ui.interact(r, Id::new(("hot", k)), Sense::click());
                if resp.clicked() {
                    profile.hotbar.select(k);
                }
                let stack = profile
                    .hotbar
                    .binding(k)
                    .and_then(|s| profile.inventory.get(s));
                paint_slot(
                    &p,
                    r,
                    stack,
                    k == profile.hotbar.selected(),
                    Some(k + 1),
                    resp.hovered(),
                );
            }

            // Craft: each recipe in the data, taken from the bag when clicked.
            let recipes: Vec<&'static ItemDef> = data::ITEMS
                .iter()
                .filter(|d| !d.recipe.is_empty())
                .collect();
            for (n, def) in recipes.iter().enumerate() {
                let r = Rect::from_min_size(
                    o + vec2(500.0, 108.0 + n as f32 * 64.0),
                    vec2(196.0, 56.0),
                );
                let resp = ui.interact(r, Id::new(("craft", n)), Sense::click());
                let fill = if resp.hovered() {
                    theme::HAZE
                } else {
                    theme::DUSK
                };
                p.rect_filled(r, 0.0, colour(fill));
                p.rect_stroke(
                    r,
                    0.0,
                    Stroke::new(1.0_f32, colour(theme::STROKE)),
                    StrokeKind::Inside,
                );
                p.text(
                    r.left_top() + vec2(10.0, 6.0),
                    Align2::LEFT_TOP,
                    def.name,
                    display(16.0),
                    colour(theme::CREAM),
                );
                let cost: Vec<String> = def
                    .recipe
                    .iter()
                    .map(|(key, n)| {
                        let name = data::material(key).map_or(*key, |m| m.name);
                        format!("{n} {name}")
                    })
                    .collect();
                p.text(
                    r.left_top() + vec2(10.0, 30.0),
                    Align2::LEFT_TOP,
                    cost.join(" · "),
                    body(14.0),
                    colour(theme::MUTED),
                );
                if resp.clicked() {
                    craft = Some(def.key);
                }
            }
            p.text(
                o + vec2(500.0, 108.0 + 3.0 * 64.0 + 4.0),
                Align2::LEFT_TOP,
                "Click a recipe to craft it from the bag.",
                body(14.0),
                colour(theme::FAINT),
            );
            p.text(
                o + vec2(24.0, 486.0),
                Align2::LEFT_TOP,
                "Click a bag slot to bind it to the selected key. Right click equips gear.",
                body(14.0),
                colour(theme::FAINT),
            );
        });

    if let Some(key) = craft {
        let _ = item::craft(key, &mut profile.inventory);
    }
    if let Some(slot) = hovered_bag {
        if let Some(stack) = profile.inventory.get(slot) {
            tooltip(ctx, stack);
        }
    }
}

/// The panel: a chamfered fill in the panel colour, a stroke outline, a hard shadow underneath, and an inner rule.
fn panel(p: &Painter, o: egui::Pos2, w: f32, h: f32) {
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
