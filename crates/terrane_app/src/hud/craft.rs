//! The crafting window, opened by the crafting button in the Pack. A search bar sits over the recipes in the data,
//! and a click on a recipe crafts it from the bag. The window sits left of the Pack, so the two never cover each
//! other. Typing goes to the search bar: while this window is open, the app sends no keys to the game (see
//! `App::on_key`).

use super::pack::panel;
use super::{body, colour, display, Hud};
use egui::{
    pos2, vec2, Align2, Context, Id, Order, Painter, Rect, Sense, Stroke, StrokeKind, TextEdit,
};
use orvale::gameplay::data;
use orvale::gameplay::item::{self, ItemDef};
use orvale::gameplay::profile::Profile;
use orvale::theme;

const W: f32 = 320.0;
const H: f32 = 380.0;
const ROW: f32 = 60.0;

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

/// Draws the window beside the Pack, whose left edge is at `pack_left`. Clicking a recipe crafts it.
pub fn show(ctx: &Context, hud: &mut Hud, profile: &mut Profile, pack_left: f32) {
    let screen = ctx.screen_rect();
    let x = (pack_left - 24.0 - W).max(12.0);
    let o = pos2(x, screen.center().y - H * 0.5);
    let mut craft: Option<&'static str> = None;

    egui::Area::new(Id::new("hud_craft"))
        .fixed_pos(o)
        .order(Order::Middle)
        .show(ctx, |ui| {
            ui.set_min_size(vec2(W, H));
            let p = ui.painter().clone();
            panel(&p, o, W, H);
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
    let fill = if hovered || open {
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
    fn a_search_matches_a_recipe_name_or_an_ingredient() {
        assert!(matching("axe").iter().any(|d| d.key == "oak_axe"));
        // Sap is an ingredient of the axe, so searching for it finds the axe too.
        assert!(matching("sap").iter().any(|d| d.key == "oak_axe"));
        assert!(matching("no such thing").is_empty());
    }
}
