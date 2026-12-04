//! The crafting window, opened by the crafting button in the Pack. A search bar sits over the recipes in the data,
//! and a click on a recipe crafts it from the bag. The window sits left of the Pack, so the two never cover each
//! other. Typing goes to the search bar: while this window is open, the app sends no keys to the game (see
//! `App::on_key`).

use super::pack::panel;
use super::{body, colour, display, Hud};
use crate::menu::{liquid, look};
use egui::{
    pos2, vec2, Align2, Context, Id, Order, Painter, Rect, Sense, Stroke, StrokeKind, TextEdit,
};
use orvale::gameplay::data;
use orvale::gameplay::inventory::Inventory;
use orvale::gameplay::item::{self, ItemDef};
use orvale::gameplay::profile::Profile;
use orvale::theme;

const W: f32 = 300.0;
const H: f32 = 380.0;
const ROW: f32 = 60.0;
/// The gap between the Pack's right edge and the window.
const GAP: f32 = 24.0;
/// How far the window starts to the right of its resting place, in pixels, before it slides in.
const SLIDE_PX: f32 = 56.0;
/// How fast the slide eases in, per second (an exponential ease).
const SLIDE_RATE: f32 = 13.0;

/// The recipes whose name, or one of whose ingredients' names, contains `query` (any case). An empty query lists
/// them all.
pub fn matching(query: &str) -> Vec<&'static ItemDef> {
    let q = query.trim().to_lowercase();
    data::ITEMS
        .iter()
        .filter(|d| !d.recipe.is_empty())
        .filter(|d| {
            q.is_empty()
                || d.name.to_lowercase().contains(&q)
                || d.recipe.iter().any(|(key, _)| {
                    key.contains(q.as_str())
                        || data::material(key).is_some_and(|m| m.name.to_lowercase().contains(&q))
                })
        })
        .collect()
}

/// The recipe the 2 by 2 cells make. The cells must hold exactly the recipe's kinds (order does not matter), and the
/// bag must hold each count. `None` when no recipe matches.
pub fn match_grid(cells: &[&str], bag: &Inventory) -> Option<&'static ItemDef> {
    let mut kinds: Vec<&str> = cells.to_vec();
    kinds.sort_unstable();
    kinds.dedup();
    if kinds.is_empty() {
        return None;
    }
    data::ITEMS
        .iter()
        .filter(|d| !d.recipe.is_empty())
        .find(|d| {
            let mut want: Vec<&str> = d.recipe.iter().map(|(k, _)| *k).collect();
            want.sort_unstable();
            want == kinds && d.recipe.iter().all(|(k, n)| bag.count(k) >= *n)
        })
}

/// Draws the window to the right of the Pack, whose rectangle is `pack`, sliding it in from the right
/// when it opens. Clicking a recipe crafts it. Does nothing while the window is closed.
pub fn show(ctx: &Context, hud: &mut Hud, profile: &mut Profile, pack: Rect) {
    // The slide: `craft_t` eases from 0 to 1 while the window is open. Closed, it rests at 0, so the next open slides in.
    if !hud.craft_open {
        hud.craft_t = 0.0;
        return;
    }
    let dt = ctx.input(|i| i.stable_dt).min(0.1);
    hud.craft_t =
        (hud.craft_t + (1.0 - hud.craft_t) * (1.0 - (-SLIDE_RATE * dt).exp())).clamp(0.0, 1.0);
    if hud.craft_t < 1.0 {
        ctx.request_repaint();
    }
    let screen = ctx.screen_rect();
    let away = (1.0 - hud.craft_t).powi(3) * SLIDE_PX;
    let x = (pack.right() + GAP + away).min(screen.right() - W - 12.0);
    let o = pos2(x, pack.center().y - H * 0.5);
    let mut craft: Option<&'static str> = None;

    egui::Area::new(Id::new("hud_craft"))
        .fixed_pos(o)
        .order(Order::Middle)
        .fade_in(false)
        .show(ctx, |ui| {
            ui.set_min_size(vec2(W, H));
            let p = ui.painter().clone();
            if liquid::on(ctx) {
                liquid::sheet(ctx, Rect::from_min_size(o, vec2(W, H)));
            } else {
                panel(&p, o, W, H);
            }
            p.text(
                o + vec2(20.0, 18.0),
                Align2::LEFT_TOP,
                "Crafting",
                display(24.0),
                colour(theme::CREAM),
            );
            p.rect_filled(
                Rect::from_min_size(o + vec2(20.0, 52.0), vec2(40.0, 4.0)),
                0.0,
                colour(theme::EMBER),
            );

            // The search bar. It keeps the keyboard while the window is open.
            let bar = Rect::from_min_size(o + vec2(20.0, 68.0), vec2(W - 40.0, 34.0));
            let search = ui.put(
                bar,
                TextEdit::singleline(&mut hud.craft_search)
                    .hint_text("Search recipes or materials")
                    .margin(vec2(8.0, 6.0)),
            );
            search.request_focus();

            // The recipes that match, filtered as the search changes.
            let list = matching(&hud.craft_search);
            if list.is_empty() {
                p.text(
                    o + vec2(20.0, 116.0),
                    Align2::LEFT_TOP,
                    "No recipe matches.",
                    body(15.0),
                    colour(theme::FAINT),
                );
            }
            for (n, def) in list.iter().enumerate() {
                let r = Rect::from_min_size(
                    o + vec2(20.0, 116.0 + n as f32 * ROW),
                    vec2(W - 40.0, ROW - 6.0),
                );
                let resp = ui.interact(r, Id::new(("craft_row", def.key)), Sense::click());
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

            let note = if hud.craft_failed {
                "Missing materials, or no room in the bag."
            } else {
                "Click a recipe to craft it from the bag."
            };
            let note_colour = if hud.craft_failed {
                colour(theme::EMBER)
            } else {
                colour(theme::FAINT)
            };
            p.text(
                o + vec2(20.0, H - 34.0),
                Align2::LEFT_TOP,
                note,
                body(14.0),
                note_colour,
            );
        });

    if let Some(key) = craft {
        hud.craft_failed = item::craft(key, &mut profile.inventory).is_err();
    }
}

/// The crafting button: an anvil in ember on a well. It is lit while hovered or while the window is open.
pub fn paint_button(p: &Painter, r: Rect, hovered: bool, open: bool) {
    // The same sharp, chamfered stone face as the Hearthbook's raised tiles: cut corners, a lit top edge, a
    // shaded foot, and a double frame (outer line, inner rule).
    let fill = if hovered || open {
        theme::HAZE
    } else {
        theme::PANEL
    };
    let cut = 6.0;
    look::chamfer_fill(p, r, cut, colour(fill));
    look::bevel(
        p,
        r,
        cut,
        colour(theme::STROKE),
        if open { 0.4 } else { 0.22 },
    );
    look::chamfer_line(
        p,
        r.shrink(theme::PANEL_FRAME_INSET),
        (cut - theme::PANEL_FRAME_INSET).max(1.0),
        Stroke::new(1.0_f32, colour(theme::RULE)),
    );
    let ink = colour(if open { theme::CREAM } else { theme::EMBER });
    let at = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(r.min + vec2(x, y), vec2(w, h));
    p.rect_filled(at(9.0, 12.0, 26.0, 7.0), 0.0, ink); // the face
    p.rect_filled(at(16.0, 19.0, 12.0, 7.0), 0.0, ink); // the waist
    p.rect_filled(at(11.0, 26.0, 22.0, 6.0), 0.0, ink); // the base
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_search_lists_every_recipe() {
        let all = data::ITEMS.iter().filter(|d| !d.recipe.is_empty()).count();
        assert_eq!(matching("").len(), all);
        assert_eq!(matching("   ").len(), all);
    }

    #[test]
    fn the_grid_makes_the_axe_from_its_two_kinds_in_any_order() {
        let mut bag = Inventory::new(orvale::gameplay::inventory::DEFAULT_SLOTS);
        bag.add_material("oak_log", 8).unwrap();
        bag.add_material("sap", 2).unwrap();
        let made = match_grid(&["sap", "oak_log", "oak_log", "oak_log"], &bag).map(|d| d.key);
        assert_eq!(made, Some("oak_axe"));
        // One log is not enough for the axe's eight, so the grid makes nothing.
        let mut short = Inventory::new(orvale::gameplay::inventory::DEFAULT_SLOTS);
        short.add_material("oak_log", 1).unwrap();
        short.add_material("sap", 2).unwrap();
        assert!(match_grid(&["oak_log", "sap"], &short).is_none());
        assert!(match_grid(&[], &bag).is_none());
    }

    #[test]
    fn a_search_matches_a_recipe_name_or_an_ingredient() {
        assert!(matching("axe").iter().any(|d| d.key == "oak_axe"));
        // Sap is an ingredient of the axe, so searching for it finds the axe too.
        assert!(matching("sap").iter().any(|d| d.key == "oak_axe"));
        assert!(matching("no such thing").is_empty());
    }
}
