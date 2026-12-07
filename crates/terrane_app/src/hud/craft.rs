//! The crafting window, opened by the crafting button in the Pack. A search bar sits over the recipes in the data,
//! and a click on a recipe crafts it from the bag. The window sits left of the Pack, so the two never cover each
//! other. Typing goes to the search bar: while this window is open, the app sends no keys to the game (see
//! `App::on_key`).

use super::pack::panel;
use super::{body, colour, display, Hud};
use crate::menu::{liquid, look};
use egui::{
    pos2, vec2, Align2, Color32, Context, Id, Order, Painter, Pos2, Rect, Sense, Stroke,
    StrokeKind, TextEdit,
};
use orvale_core::gameplay::profile::Profile;
use orvale_core::gameplay::recipe::{self, Recipe};
use orvale_core::theme;
use terrane_ui::motion;

const W: f32 = 300.0;
const H: f32 = 380.0;
const ROW: f32 = 60.0;
/// The gap between the Pack's right edge and the window.
const GAP: f32 = 24.0;
/// How far the window starts to the right of its resting place, in pixels, before it slides in. Its time and ease
/// come from `motion` (the shared open time, out-cubic).
const SLIDE_PX: f32 = 56.0;
/// The recipe list's top, measured from the window's top, and the room kept under it for the note.
const LIST_TOP: f32 = 116.0;
const NOTE_ROOM: f32 = 44.0;

/// Draws the window to the right of the Pack, whose rectangle is `pack`, sliding it in from the right
/// when it opens. Clicking a recipe crafts it. Does nothing while the window is closed.
pub fn show(ctx: &Context, hud: &mut Hud, profile: &mut Profile, pack: Rect) {
    // The slide: `craft_t` plays from 0 to 1 while the window is open. Closed, it rests at 0, so the next open slides in.
    if !hud.craft_open {
        hud.craft_t.pose(0.0);
        hud.craft_scroll = 0.0;
        return;
    }
    let dt = ctx.input(|i| i.stable_dt).min(0.1);
    hud.craft_t.go(true);
    if hud.craft_t.step(dt) {
        ctx.request_repaint();
    }
    let screen = ctx.screen_rect();
    let away = (1.0 - hud.craft_t.eased(motion::out_cubic)) * SLIDE_PX;
    let x = (pack.right() + GAP + away).min(screen.right() - W - 12.0);
    let o = pos2(x, pack.center().y - H * 0.5);
    let mut craft: Option<Recipe> = None;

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

            // The recipes that match, filtered as the search changes. The list scrolls with the wheel when it is
            // longer than the window: the rows are clipped to the list's box, and only the ones in it are clickable.
            let list = recipe::matching(&hud.craft_search);
            let list_rect =
                Rect::from_min_max(o + vec2(20.0, LIST_TOP), o + vec2(W - 20.0, H - NOTE_ROOM));
            let content = list.len() as f32 * ROW;
            let max_scroll = (content - list_rect.height()).max(0.0);
            let over = ctx
                .pointer_hover_pos()
                .is_some_and(|pos| Rect::from_min_size(o, vec2(W, H)).contains(pos));
            if over {
                let wheel = ctx.input(|i| i.raw_scroll_delta.y);
                hud.craft_scroll -= wheel;
            }
            hud.craft_scroll = hud.craft_scroll.clamp(0.0, max_scroll);
            let clipped = p.with_clip_rect(list_rect);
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
                let top = list_rect.top() + n as f32 * ROW - hud.craft_scroll;
                let r = Rect::from_min_size(pos2(list_rect.left(), top), vec2(W - 40.0, ROW - 6.0));
                if !r.intersects(list_rect) {
                    continue;
                }
                let seen = r.intersect(list_rect);
                let resp = ui.interact(seen, Id::new(("craft_row", def.key)), Sense::click());
                let fill = if resp.hovered() {
                    theme::HAZE
                } else {
                    theme::DUSK
                };
                clipped.rect_filled(r, 0.0, colour(fill));
                clipped.rect_stroke(
                    r,
                    0.0,
                    Stroke::new(1.0_f32, colour(theme::STROKE)),
                    StrokeKind::Inside,
                );
                clipped.text(
                    r.left_top() + vec2(10.0, 6.0),
                    Align2::LEFT_TOP,
                    def.name,
                    display(16.0),
                    colour(theme::CREAM),
                );
                let cost: Vec<String> = def
                    .ingredients
                    .iter()
                    .map(|(key, n)| format!("{n} {}", recipe::kind_name(key)))
                    .collect();
                clipped.text(
                    r.left_top() + vec2(10.0, 30.0),
                    Align2::LEFT_TOP,
                    cost.join(" · "),
                    body(14.0),
                    colour(theme::MUTED),
                );
                if resp.clicked() {
                    craft = Some(*def);
                }
            }

            let note = if hud.craft_failed {
                "Missing materials, or no room in the bag."
            } else if max_scroll > 0.0 {
                "Click a recipe to craft it. Scroll for more."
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

    if let Some(r) = craft {
        hud.craft_failed = recipe::craft(&r, &mut profile.inventory).is_err();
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
    // The anvil: a 12 by 12 sprite drawn like the Hearthbook's icons. Each pixel is a palette colour, with a dark
    // outline and light from the top left, so the anvil has the same edges and depth as the book's sprites.
    let (ox, oy) = (r.left() + 1.0, r.top() + 1.0);
    let px = (r.width() - 2.0) / 14.0;
    draw_anvil(p, pos2(ox, oy), px);
}

/// The anvil sprite: 12 by 12, `.` is clear. `G` and `g` are the ember top, `S` and `s` the iron body.
const ANVIL: [&str; 12] = [
    "............",
    "..GGGGGGGG..",
    ".gggggggggg.",
    "SSSSSSSSSSSS",
    "SSSSSSSSSSss",
    ".SSSSSSSSss.",
    "..sSSSSSss..",
    "...sSSSss...",
    "...sSSSss...",
    "..sSSSSSSs..",
    ".sSSSSSSSSs.",
    "..ssssssss..",
];

/// Draws `ANVIL` at `at` (top-left of the sprite's outline), `px` points a pixel, with the Hearthbook's outline and
/// top-left light.
fn draw_anvil(p: &Painter, at: Pos2, px: f32) {
    let on = |x: i32, y: i32| {
        (0..12).contains(&x)
            && (0..12).contains(&y)
            && ANVIL[y as usize].as_bytes()[x as usize] != b'.'
    };
    let cell = |x: i32, y: i32| {
        Rect::from_min_size(
            at + vec2((x + 1) as f32 * px, (y + 1) as f32 * px),
            vec2(px, px),
        )
    };
    let outline = Color32::from_rgba_unmultiplied(12, 14, 26, 235);
    for y in -1..13 {
        for x in -1..13 {
            if !on(x, y) && (on(x - 1, y) || on(x + 1, y) || on(x, y - 1) || on(x, y + 1)) {
                p.rect_filled(cell(x, y), 0.0, outline);
            }
        }
    }
    for y in 0..12 {
        for x in 0..12 {
            let base = match ANVIL[y as usize].as_bytes()[x as usize] {
                b'G' => theme::GLOW,
                b'g' => theme::EMBER,
                b'S' => theme::STONE_LIGHT,
                b's' => theme::STONE,
                _ => continue,
            };
            // Lit where the top or the left is open, shaded where the bottom or the right is.
            let c = if !on(x, y - 1) || !on(x - 1, y) {
                lerp_rgb(base, [255, 250, 220], 0.28)
            } else if !on(x, y + 1) || !on(x + 1, y) {
                lerp_rgb(base, [20, 18, 40], 0.32)
            } else {
                base
            };
            p.rect_filled(cell(x, y), 0.0, colour(c));
        }
    }
}

/// A straight blend of two colours: `t` of the way from `a` to `b`.
fn lerp_rgb(a: theme::Rgb, b: theme::Rgb, t: f32) -> theme::Rgb {
    let mix = |i: usize| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t).round() as u8;
    [mix(0), mix(1), mix(2)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_lists_every_recipe_when_the_search_is_empty() {
        assert_eq!(recipe::matching("").len(), recipe::all().len());
        assert_eq!(recipe::matching("   ").len(), recipe::all().len());
    }

    #[test]
    fn a_search_matches_a_recipe_name_or_an_ingredient() {
        assert!(recipe::matching("axe")
            .iter()
            .any(|r| r.key == "orvale:oak_axe"));
        // Sap is an ingredient of the axe, so searching for it finds the axe too.
        assert!(recipe::matching("orvale:sap")
            .iter()
            .any(|r| r.key == "orvale:oak_axe"));
        assert!(recipe::matching("no such thing").is_empty());
    }
}
