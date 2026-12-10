//! The Recipe Book, opened by the crafting button in the Pack. It sits left of the Pack, so the two never cover each
//! other, and lists the recipes the player has unlocked as a grid of slots: each shows the item it makes, and the number
//! of times the bag (and the crafting cells) can make it. A Craftable / All toggle and a search bar narrow the grid.
//! A click on a recipe fills the Pack's 2 by 2 grid from the bag (shift-click fills as many batches as the bag has);
//! the output slot then crafts it. Hovering a slot shows the item's own tooltip, and the footer lists what the recipe
//! takes against what the bag holds. Typing goes to the search bar: while this window is open, the app sends no keys
//! to the game (see `App::on_key`).

use super::pack::panel;
use super::{body, colour, display, Hud};
use crate::menu::{liquid, look};
use egui::{
    pos2, vec2, Align2, Color32, Context, Id, Order, Painter, Pos2, Rect, Sense, Stroke, TextEdit,
};
use orvale_core::gameplay::inventory::Stack;
use orvale_core::gameplay::profile::Profile;
use orvale_core::gameplay::recipe::{self, Recipe};
use orvale_core::theme;
use terrane_core::color::mix_rgb;
use terrane_ui::motion;

/// Slots across, the slot's side and the gap between slots (points).
const COLS: usize = 5;
const SLOT: f32 = 52.0;
const GAP: f32 = 6.0;
const PAD: f32 = 20.0;
const W: f32 = PAD * 2.0 + COLS as f32 * SLOT + (COLS - 1) as f32 * GAP;
const H: f32 = 470.0;
/// The gap between the Pack's right edge and the window.
const GAP_TO_PACK: f32 = 24.0;
/// How far the window starts to the right of its resting place, in pixels, before it slides in. Its time and ease
/// come from `motion` (the shared open time, out-cubic).
const SLIDE_PX: f32 = 56.0;
/// The toggle chips' top, and the slot grid's top, measured from the window's top.
const TOGGLE_TOP: f32 = 110.0;
const GRID_TOP: f32 = 148.0;
/// The room kept under the grid for the footer (the recipe's needs and the hint).
const FOOTER_ROOM: f32 = 96.0;

/// The slots the grid shows for a list of recipes: the recipe, the stack drawn in its slot and how many times the
/// player can make it now. A gear recipe draws the piece; an item recipe draws one of what it makes (the number in the
/// corner is the craftable count, not the recipe's output count).
fn slot_stack(r: &Recipe) -> Stack {
    match r.output() {
        Stack::Material { key, .. } => Stack::Material { key, count: 1 },
        gear => gear,
    }
}

/// Draws the Recipe Book to the right of the Pack, whose rectangle is `pack`, sliding it in from the right when it
/// opens. Clicking a recipe fills the crafting grid. Does nothing while the window is closed.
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
    let screen = ctx.content_rect();
    let away = (1.0 - hud.craft_t.eased(motion::out_cubic)) * SLIDE_PX;
    let x = (pack.right() + GAP_TO_PACK + away).min(screen.right() - W - 12.0);
    let o = pos2(x, pack.center().y - H * 0.5);
    let rows = recipe::book(
        profile,
        hud.creative_mode,
        orvale_core::gameplay::slots::pack_cells(&hud.grid),
        &hud.craft_search,
        hud.craft_craftable,
    );
    let mut fill: Option<(Recipe, bool)> = None;
    let mut jump: Option<&'static str> = None;
    let mut hovered: Option<(Recipe, u32)> = None;

    egui::Area::new(Id::unique("hud_craft"))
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
                o + vec2(PAD, 18.0),
                Align2::LEFT_TOP,
                "Recipe Book",
                display(24.0),
                colour(theme::CREAM),
            );
            p.rect_filled(
                Rect::from_min_size(o + vec2(PAD, 52.0), vec2(40.0, 4.0)),
                0.0,
                colour(theme::EMBER),
            );

            // The search bar. It keeps the keyboard while the window is open.
            let bar = Rect::from_min_size(o + vec2(PAD, 68.0), vec2(W - 2.0 * PAD, 34.0));
            let search = ui.put(
                bar,
                TextEdit::singleline(&mut hud.craft_search)
                    .hint_text("Search recipes or materials")
                    .margin(vec2(8.0, 6.0)),
            );
            search.request_focus();

            // The toggle: Craftable shows only what can be made now, All shows every unlocked recipe.
            for (n, (label, all)) in [("Craftable", false), ("All", true)]
                .into_iter()
                .enumerate()
            {
                let chip = Rect::from_min_size(
                    o + vec2(PAD + n as f32 * 100.0, TOGGLE_TOP),
                    vec2(94.0, 28.0),
                );
                let resp = ui.interact(chip, Id::unique(("book_toggle", n)), Sense::click());
                let on = hud.craft_craftable != all;
                look::chamfer_fill(
                    &p,
                    chip,
                    5.0,
                    colour(if on {
                        theme::HAZE
                    } else if resp.hovered() {
                        theme::PANEL_HI
                    } else {
                        theme::DUSK
                    }),
                );
                look::bevel(
                    &p,
                    chip,
                    5.0,
                    colour(if on { theme::GLOW } else { theme::STROKE }),
                    if on { 0.5 } else { 0.18 },
                );
                p.text(
                    chip.center(),
                    Align2::CENTER_CENTER,
                    label,
                    display(15.0),
                    colour(if on {
                        theme::GLOW
                    } else if resp.hovered() {
                        theme::CREAM
                    } else {
                        theme::MUTED
                    }),
                );
                if resp.clicked() {
                    hud.craft_craftable = !all;
                    hud.craft_scroll = 0.0;
                }
            }

            // The grid of recipes. It scrolls with the wheel when it holds more rows than fit: slots are clipped to the
            // grid's box and only the visible ones are clickable.
            let list =
                Rect::from_min_max(o + vec2(PAD, GRID_TOP), o + vec2(W - PAD, H - FOOTER_ROOM));
            let line = rows.len().div_ceil(COLS) as f32 * (SLOT + GAP) - GAP;
            let max_scroll = (line - list.height()).max(0.0);
            let over = ctx
                .pointer_hover_pos()
                .is_some_and(|pos| Rect::from_min_size(o, vec2(W, H)).contains(pos));
            if over {
                hud.craft_scroll -= ctx.input(|i| i.smooth_scroll_delta.y);
            }
            hud.craft_scroll = hud.craft_scroll.clamp(0.0, max_scroll);
            let clipped = p.with_clip_rect(list);
            if rows.is_empty() {
                let note = if !hud.craft_search.trim().is_empty() {
                    "No recipe matches."
                } else if !hud.craft_craftable {
                    "No recipes yet. Gather materials to unlock them."
                } else {
                    "Nothing to craft right now."
                };
                p.text(
                    list.left_top() + vec2(0.0, 8.0),
                    Align2::LEFT_TOP,
                    note,
                    body(15.0),
                    colour(theme::FAINT),
                );
            }
            for (n, (r, can)) in rows.iter().enumerate() {
                let (col, row) = (n % COLS, n / COLS);
                let at = pos2(
                    list.left() + col as f32 * (SLOT + GAP),
                    list.top() + row as f32 * (SLOT + GAP) - hud.craft_scroll,
                );
                let cell = Rect::from_min_size(at, vec2(SLOT, SLOT));
                if !cell.intersects(list) {
                    continue;
                }
                let resp = ui.interact(
                    cell.intersect(list),
                    Id::unique(("book_slot", r.key)),
                    Sense::click(),
                );
                let stack = slot_stack(r);
                let lit = resp.hovered() || hud.craft_pick == Some(r.key);
                super::paint_slot(
                    &clipped,
                    cell,
                    Some(&stack),
                    hud.craft_pick == Some(r.key),
                    None,
                    resp.hovered(),
                );
                let _ = lit;
                if *can == 0 {
                    // Cannot be made now: the icon is dimmed, and there is no number.
                    clipped.rect_filled(
                        cell,
                        0.0,
                        Color32::from_rgba_unmultiplied(14, 16, 32, 140),
                    );
                } else {
                    look::paint_digits(
                        &clipped,
                        cell.right_bottom() + vec2(-4.0, -2.0),
                        Align2::RIGHT_BOTTOM,
                        &can.to_string(),
                        14.0,
                        colour(theme::CREAM),
                    );
                }
                if resp.hovered() {
                    hovered = Some((*r, *can));
                }
                if resp.clicked() {
                    let shift = hud.shift_held || ctx.input(|i| i.modifiers.shift);
                    fill = Some((*r, shift));
                }
                if resp.secondary_clicked() {
                    // Right-click: the recipe's item page in the Hearthbook (made, used in, raw cost).
                    jump = Some(item_key(r));
                }
            }

            // The footer: the hovered recipe, else the last one picked, with what it takes against what the bag holds.
            let shown = hovered.map(|(r, _)| r).or_else(|| {
                rows.iter()
                    .map(|&(r, _)| r)
                    .find(|r| hud.craft_pick == Some(r.key))
            });
            let foot = o + vec2(PAD, H - FOOTER_ROOM + 8.0);
            if shown.is_none() && !rows.is_empty() {
                p.text(
                    foot,
                    Align2::LEFT_TOP,
                    "Hover a recipe to see what it takes.",
                    body(14.0),
                    colour(theme::FAINT),
                );
            }
            if let Some(r) = shown {
                p.text(
                    foot,
                    Align2::LEFT_TOP,
                    r.name,
                    display(16.0),
                    colour(theme::CREAM),
                );
                for (i, &(key, need)) in r.ingredients.iter().enumerate() {
                    // What the player holds counts the crafting cells too: filling the grid moves the bag's items into them.
                    let have = profile.inventory.count(key)
                        + hud
                            .grid
                            .iter()
                            .flatten()
                            .filter(|(k, _)| *k == key)
                            .map(|(_, n)| *n)
                            .sum::<u32>();
                    let (cx, cy) = (i % 2, i / 2);
                    p.text(
                        foot + vec2(cx as f32 * 140.0, 24.0 + cy as f32 * 18.0),
                        Align2::LEFT_TOP,
                        format!("{have}/{need} {}", recipe::kind_name(key)),
                        body(14.0),
                        colour(if have >= need {
                            theme::MUTED
                        } else {
                            theme::EMBER
                        }),
                    );
                }
            }
            let (note, note_colour) = if hud.craft_failed {
                ("Not enough materials in the bag.", colour(theme::EMBER))
            } else {
                (
                    "Click: fill. Shift: most. Right-click: page.",
                    colour(theme::FAINT),
                )
            };
            p.text(
                o + vec2(PAD, H - 28.0),
                Align2::LEFT_TOP,
                note,
                body(13.0),
                note_colour,
            );
        });

    // The tooltip is the item's own, drawn by the shared tooltip.
    if let Some((r, _)) = hovered {
        if hud.drag.is_none() {
            hud.tip = Some(r.output());
        }
    }
    if let Some((r, max)) = fill {
        fill_pack(hud, profile, &r, max);
    }
    if let Some(key) = jump {
        hud.book_jump = Some(key);
        hud.set_book_open(true);
    }
}

/// The key of the item a recipe makes: the page the Hearthbook's recipe viewer shows for it.
pub fn item_key(r: &Recipe) -> &'static str {
    match r.makes {
        recipe::Makes::Gear(key) | recipe::Makes::Items { key, .. } => key,
    }
}

/// Fills the Pack's 2 by 2 grid for `r` from the bag (`max`: as many batches as it holds) and marks it picked, so the
/// window shows its needs and the output crafts it. Shared by a click here and the Hearthbook's "Fill the Pack grid".
/// Returns the batches the grid now holds; 0 leaves the grid as it was and shows the window's short-of note.
pub fn fill_pack(hud: &mut Hud, profile: &mut Profile, r: &Recipe, max: bool) -> u32 {
    hud.craft_pick = Some(r.key);
    let times = recipe::fill_cells(
        r,
        orvale_core::gameplay::slots::pack_cells_mut(&mut hud.grid),
        &mut profile.inventory,
        max,
    );
    hud.craft_failed = times == 0;
    if times > 0 {
        hud.grid_prefer = Some(r.key);
        hud.cues.push(orvale_core::sound::Event::SlotClick);
    }
    times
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
                mix_rgb(base, [255, 250, 220], 0.28)
            } else if !on(x, y + 1) || !on(x + 1, y) {
                mix_rgb(base, [20, 18, 40], 0.32)
            } else {
                base
            };
            p.rect_filled(cell(x, y), 0.0, colour(c));
        }
    }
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
