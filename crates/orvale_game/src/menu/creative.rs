//! The creative grid (E in Creative mode): every item in the registry, ordered by id, under a row of category tabs
//! and a search box. It is one face of the Pack, as the Hearthbook is: it grows in its own well above the bag while
//! the face it replaces shrinks, and the bag and hotbar below stay where they are. A click takes a stack into the
//! hand, a drag drops one on an empty bag or hotbar slot, and a stack released over the grid is thrown away. It is
//! drawn by the game (it reads `orvale_core`) through `Game::creative`, into the well the Pack gives it.
use egui::{pos2, vec2, Align2, Context, FontId, Id, Painter, Rect, Sense, Stroke, TextEdit, Ui};
use orvale_core::gameplay::creative::{self, Category};
use orvale_core::gameplay::inventory::{Stack, STACK_LIMIT};
use orvale_core::gameplay::profile::Profile;
use orvale_core::gameplay::slots::{self, Slot};
use orvale_core::theme;
use terrane_app::game::BookFrame;
use terrane_app::hud::{colour, paint_held_stack, paint_slot, show_tip, Hud, HALO_REACH};
use terrane_app::menu::plate;
use terrane_app::menu::scroll;
use terrane_ui::motion;
use terrane_ui::reveal::{self, Cascade};

const SLOT: f32 = 50.0;
const GAP: f32 = 6.0;
const COLS: usize = 9;
/// A click takes a full stack.
const CLICK_STACK: u32 = STACK_LIMIT;
/// The face's inner margin: the grid lines up with the bag below it.
const PAD: f32 = 12.0;
/// The tab row: square tabs with an icon each (the tooltip names them), and the search box beside them.
const TAB: f32 = 36.0;
const TAB_GAP: f32 = 4.0;
const SEARCH_GAP: f32 = 10.0;
/// How many category tabs show whole at once; the next and the previous show half.
const SHOWN: usize = 5;
/// The distance between two category tabs in the strip.
const TAB_PITCH: f32 = TAB + TAB_GAP;
/// How much of a half-shown neighbour tab shows, with the gap before it.
const HALF: f32 = TAB_GAP + 18.0;
/// The strip's width with five whole tabs and nothing at either end.
const STRIP_CORE: f32 = SHOWN as f32 * TAB_PITCH - TAB_GAP;
/// The search text's inset from the box's left edge, for the typed text and the hint alike.
const SEARCH_INSET: f32 = 16.0;
/// The gap between the tab row and the grid.
const ROW_GAP: f32 = 12.0;
/// The grid's top, from the face's top.
const GRID_Y: f32 = PAD + TAB + ROW_GAP;
const GRID_W: f32 = COLS as f32 * SLOT + (COLS as f32 - 1.0) * GAP;
/// The bevel cut of the tabs and the search box.
const TAB_CUT: f32 = 5.0;
const TRASH_RED: [u8; 3] = [0xD9, 0x5F, 0x4F];
/// How far a new tab's grid rises in, in points, as it fades in.
const TURN_RISE: f32 = 14.0;

/// The tab order: All first (the id-ordered list), then the categories.
const TABS: [Option<Category>; 10] = [
    None,
    Some(Category::Blocks),
    Some(Category::Decor),
    Some(Category::Tools),
    Some(Category::Armor),
    Some(Category::Equipment),
    Some(Category::Food),
    Some(Category::Materials),
    Some(Category::Creatures),
];

/// A tab's icon is one of Nate's glyphs (14 by 14, flat, one colour with the hard shadow), drawn with a 2 point cell
/// so it is 28 points across in the 36 point tab, as the Pack's face buttons do in theirs.
const ICON_PX: f32 = 2.0;

/// The glyph of a tab: existing glyphs where one fits (pickaxe `E053`, chestplate `E033`, necklace `E036`, the
/// wheat `E051`), and the four drawn for this menu (`E04B` to `E04E`).
fn tab_code(tab: Option<Category>) -> &'static str {
    match tab {
        None => "E04B",
        Some(Category::Blocks) => "E04C",
        Some(Category::Decor) => "E04D",
        Some(Category::Tools) => "E053",
        Some(Category::Armor) => "E033",
        Some(Category::Equipment) => "E036",
        Some(Category::Food) => "E04F",
        Some(Category::Materials) => "E04E",
        Some(Category::Creatures) => "E071",
    }
}

/// The colour a tab's glyph takes: the thing it stands for, in the chat palette like every other glyph.
fn tab_glyph_rgb(tab: Option<Category>) -> [u8; 3] {
    use orvale_core::chat_palette::Chat;
    match tab {
        None => Chat::White,
        Some(Category::Blocks) => Chat::Gray,
        Some(Category::Decor) => Chat::Green,
        Some(Category::Tools) => Chat::Gold,
        Some(Category::Armor) => Chat::Blue,
        Some(Category::Equipment) => Chat::LightPurple,
        Some(Category::Food) => Chat::Red,
        Some(Category::Materials) => Chat::Aqua,
        Some(Category::Creatures) => Chat::Gold,
    }
    .rgb()
}

fn tab_label(tab: Option<Category>) -> &'static str {
    tab.map_or("All", Category::label)
}

/// What a tab's tooltip says about it, in one line.
fn tab_blurb(tab: Option<Category>) -> &'static str {
    match tab {
        None => "Every item, grouped by tab.",
        Some(Category::Blocks) => "Blocks you can place.",
        Some(Category::Decor) => "Flowers, plants and fittings.",
        Some(Category::Tools) => "Swords, bows, arrows, digging tools and buckets.",
        Some(Category::Armor) => "Helmets, chestplates, leggings and boots.",
        Some(Category::Equipment) => {
            "Necklaces, cloaks, belts, gloves, talismans, companions and books."
        }
        Some(Category::Food) => "Crops, meat and fish.",
        Some(Category::Materials) => "Ingots, gems, dyes and drops for crafting.",
        Some(Category::Creatures) => "Spawn eggs: right-click a block to put the creature there.",
    }
}

/// The colour of a tab's outline and tooltip edge: one muted hue per category.
fn tab_colour(tab: Option<Category>) -> [u8; 3] {
    match tab {
        None => theme::CREAM,
        Some(Category::Blocks) => theme::STONE_LIGHT,
        Some(Category::Decor) => theme::ROSE,
        Some(Category::Tools) => theme::STONE,
        Some(Category::Armor) => theme::SLATE,
        Some(Category::Equipment) => theme::STROKE,
        Some(Category::Food) => theme::EMBER_SOFT,
        Some(Category::Materials) => theme::EMBER,
        Some(Category::Creatures) => theme::GLOW,
    }
}

/// How many grid rows fit a face room `h` points tall.
fn rows_for(h: f32) -> usize {
    (((h - GRID_Y - PAD + GAP) / (SLOT + GAP)).floor() as usize).max(1)
}

/// Draws the creative face into its well. `frame.rect` is the face at full size and in place; it is clipped to
/// `frame.clip` while the well grows, and takes clicks only while `frame.live`. Each element comes in on the shared
/// reveal rule as the well opens: the tabs one after another, then the search box, then the grid row by row.
pub fn show(ctx: &Context, frame: BookFrame, hud: &mut Hud, profile: &mut Profile) {
    // The search box takes the keyboard while the face is open (Nate, 9 Dec): typing goes straight in. Focus did not
    // stick from one request on the opening frame (the headless run lost it the next frame), so the request is made
    // each frame the face has no focus.
    if frame.live && ctx.memory(|m| m.focused().is_none()) {
        ctx.memory_mut(|m| m.request_focus(Id::unique("creative_search")));
    }
    let r = frame.rect;
    let rows = rows_for(r.height());
    let cas = Cascade::new(frame.alpha, TABS.len() + 1 + rows, reveal::RISE);
    egui::Area::new(Id::unique("hud_creative"))
        .fixed_pos(r.min)
        .order(egui::Order::Middle)
        .fade_in(false)
        .show(ctx, |ui| {
            ui.set_clip_rect(frame.clip.intersect(ui.clip_rect()));
            ui.set_min_size(r.size());
            let p = ui.painter().clone();
            let tabs_end = tabs(ui, &p, r.min, hud, &cas, frame.live);
            search(ui, &p, r.min, tabs_end, hud, &cas, frame.live);
            grid(ui, &p, r, rows, hud, &cas, frame.live);
            if frame.live {
                trash_hint(ui.ctx(), hud);
                drop_held(ui.ctx(), hud, profile);
            }
            held(ui.ctx(), hud);
        });
}

/// `p` with `beat`'s fade applied, and the rise it still has to make.
fn beat_painter(p: &Painter, cas: &Cascade, i: usize) -> (Painter, egui::Vec2) {
    let b = cas.at(i);
    let mut q = p.clone();
    q.multiply_opacity(b.alpha);
    (q, vec2(0.0, b.rise))
}

/// A stack dragged off the grid, or held by click and carried with the button down, lands in the bag or hotbar slot of
/// the Pack it is released over. An empty slot takes it; the same material tops up to its stack limit; anything else
/// is swapped, so the old stack is held by click instead (creative is an endless source, so nothing is lost).
fn drop_held(ctx: &Context, hud: &mut Hud, profile: &mut Profile) {
    if !ctx.input(|i| i.pointer.any_released()) {
        return;
    }
    // A plain click on a slot already placed the click-held stack (the Pack's slots run first); only a drag is left.
    // A release that could still be a click is that click; the slot handled it.
    let dragged = ctx.input(|i| !i.pointer.could_any_button_be_click());
    let carried = hud.creative_held.is_none() && hud.creative_hand.is_some() && dragged;
    if hud.creative_held.is_none() && !carried {
        return;
    }
    let Some(at) = pointer(ctx) else { return };
    let Some(a) = hud
        .slots
        .iter()
        .find(|(slot, r)| matches!(slot, Slot::Bag(_) | Slot::Hotbar(_)) && r.contains(at))
        .and_then(|(slot, _)| slots::bag_of(*slot, profile))
    else {
        return;
    };
    let stack = if carried {
        hud.creative_hand.take()
    } else {
        hud.creative_held.take()
    };
    let Some(stack) = stack else { return };
    let placed = match (profile.inventory.get(a).cloned(), stack) {
        (None, stack) => {
            profile.inventory.set_slot(a, Some(stack));
            None
        }
        (Some(Stack::Material { key, count }), Stack::Material { key: k2, count: c2 })
            if key == k2 =>
        {
            let room = CLICK_STACK.saturating_sub(count);
            let moved = room.min(c2);
            profile.inventory.set_slot(
                a,
                Some(Stack::Material {
                    key,
                    count: count + moved,
                }),
            );
            (c2 > moved).then(|| Stack::Material {
                key: k2,
                count: c2 - moved,
            })
        }
        (Some(old), stack) => {
            profile.inventory.set_slot(a, Some(stack));
            Some(old)
        }
    };
    if carried || placed.is_some() {
        hud.creative_hand = placed;
    }
    hud.cues.push(orvale_core::sound::Event::SlotClick);
}

/// The pointer's position this frame, if it is over the app.
fn pointer(ctx: &Context) -> Option<egui::Pos2> {
    ctx.input(|i| i.pointer.latest_pos())
}

/// The category tabs along the top: square bevelled tabs, each with its code-drawn icon. The selected one is lit in
/// ember with a gold bar under it that glides from tab to tab; a tab's tooltip names it and counts its items. A click
/// switches the grid with a short turn.
fn tabs(ui: &mut Ui, p: &Painter, o: egui::Pos2, hud: &mut Hud, cas: &Cascade, live: bool) -> f32 {
    let ctx = ui.ctx().clone();
    // All is pinned at the row's left. The categories scroll in a strip beside it that ends where the old row ended,
    // so the search box and every other element stay where they were: five tabs show whole, and the next and the
    // previous show half when there are more.
    let top = o.y + PAD;
    let all_left = o.x + PAD;
    let strip_left = all_left + TAB + TAB_GAP;
    // The widest the strip gets: a half tab at each end.
    let widest = Rect::from_min_size(pos2(strip_left, top), vec2(STRIP_CORE + 2.0 * HALF, TAB));
    let sel = hud.creative_tab.min(TABS.len() - 1);
    // The offset (in tabs) the strip is scrolled to. A new selection brings its tab fully into view; the wheel over
    // the strip moves it one tab a notch. The shown offset eases to it.
    let target_id = Id::unique("creative_tab_offset");
    let seen_id = Id::unique("creative_tab_seen");
    let mut target: i32 = ctx.data(|d| d.get_temp::<i32>(target_id)).unwrap_or(0);
    let seen: usize = ctx
        .data(|d| d.get_temp::<usize>(seen_id))
        .unwrap_or(usize::MAX);
    if seen != sel {
        if sel >= 1 {
            let k = sel as i32 - 1;
            target = target.clamp(k - (SHOWN as i32 - 1), k);
        } else {
            // Back on All, the strip returns to its start.
            target = 0;
        }
        ctx.data_mut(|d| d.insert_temp(seen_id, sel));
    }
    let max_off = (TABS.len() - 1 - SHOWN) as i32;
    if live {
        target += scroll::wheel_rows(
            &ctx,
            Id::unique("creative_tab_wheel"),
            ui.rect_contains_pointer(widest),
        );
    }
    let target = target.clamp(0, max_off);
    ctx.data_mut(|d| d.insert_temp(target_id, target));
    let off = ctx.animate_value_with_time(
        Id::unique("creative_tab_shown"),
        target as f32,
        motion::BASE,
    );
    // The left edge of category `k` (0 is the first after All), and the tab's centre.
    // A half tab shows at an end only while there is another tab past it, so the strip never has a gap at its start or
    // its end: it is five whole tabs plus half a tab on each side that has more. The search box takes the rest.
    let has_l = off.clamp(0.0, 1.0);
    let has_r = (max_off as f32 - off).clamp(0.0, 1.0);
    let first = strip_left + HALF * has_l;
    let strip = Rect::from_min_max(
        pos2(strip_left, top),
        pos2(first + STRIP_CORE + HALF * has_r, top + TAB),
    );
    let cat_left = |k: f32| first + (k - off) * TAB_PITCH;
    let rect_of = |i: usize| -> Rect {
        if i == 0 {
            Rect::from_min_size(pos2(all_left, top), vec2(TAB, TAB))
        } else {
            Rect::from_min_size(pos2(cat_left((i - 1) as f32), top), vec2(TAB, TAB))
        }
    };
    let rects: Vec<Rect> = (0..TABS.len()).map(rect_of).collect();
    // What of each tab shows: All always whole; a category is cut to the strip.
    let visible: Vec<Rect> = rects
        .iter()
        .enumerate()
        .map(|(i, r)| if i == 0 { *r } else { r.intersect(strip) })
        .collect();
    let clicked_tab = if live {
        tab_click(&ctx, &visible)
    } else {
        None
    };
    for (i, tab) in TABS.iter().enumerate() {
        let vis = visible[i];
        if vis.width() <= 0.5 {
            continue;
        }
        let (mut q, rise) = beat_painter(p, cas, i);
        if i != 0 {
            q = q.with_clip_rect(strip.intersect(q.clip_rect()));
            // A tab only half in view is dimmer, so the whole ones read first.
            q.multiply_opacity(0.45 + 0.55 * (vis.width() / TAB).clamp(0.0, 1.0));
        }
        let r = rects[i];
        let sense = if live { Sense::click() } else { Sense::hover() };
        let resp = ui.interact(vis, Id::unique(("creative_tab", i)), sense);
        if live && (resp.clicked() || clicked_tab == Some(i)) && hud.creative_tab != i {
            switch_tab(hud, i);
        }
        let selected = hud.creative_tab == i;
        let face = bevel_button(
            &q,
            r.translate(rise),
            feel(ui, resp.id, &resp),
            selected,
            if selected {
                theme::EMBER
            } else {
                theme::STROKE
            },
        );
        draw_tab_icon(&q, face.center(), *tab, ICON_PX);
        if resp.hovered() && live {
            // The shared label tip at the pointer, in the tab's own colour, as the item tooltips are drawn.
            let count = creative::shown(*tab, "").len();
            let blurb = format!("&7{}", tab_blurb(*tab));
            let items = format!("&e{count} &7items");
            if let Some(at) = pointer(&ctx) {
                terrane_app::hud::show_label_tip(
                    &ctx,
                    &terrane_app::hud::LabelTip {
                        title: tab_label(*tab),
                        title_rgb: tab_colour(*tab),
                        key: None,
                        lines: &[&blurb, &items],
                        accent: tab_colour(*tab),
                        bar: None,
                    },
                    at,
                );
            }
        }
    }
    // The gold bar under the selected tab is the strip's scroll mark: it glides from tab to tab, through the pinned
    // All and into the strip, moving with the strip as it scrolls.
    let s =
        ctx.animate_value_with_time(Id::unique("creative_tab_bar_pos"), sel as f32, motion::BASE);
    let centre = |f: f32| -> f32 {
        let all_c = all_left + TAB / 2.0;
        let cat_c = |k: f32| cat_left(k) + TAB / 2.0;
        if f <= 0.0 {
            all_c
        } else if f < 1.0 {
            all_c + (cat_c(0.0) - all_c) * f
        } else {
            cat_c(f - 1.0)
        }
    };
    let (q, rise) = beat_painter(p, cas, sel);
    let q = q.with_clip_rect(
        Rect::from_min_max(
            pos2(all_left - 2.0, top),
            pos2(strip.right() + 2.0, top + TAB + 12.0),
        )
        .intersect(q.clip_rect()),
    );
    q.rect_filled(
        Rect::from_center_size(
            pos2(centre(s), top + TAB + 5.0) + rise,
            vec2(TAB - 12.0, 3.0),
        ),
        0.0,
        colour(theme::GLOW),
    );
    strip.right()
}

/// The tab a click lands on this frame, if any. egui's own click needs its press and release to pair up on one
/// widget, and in the headless run a press on a tab sometimes went nowhere (9 Dec: `creative_tabs_all.input`). So the
/// press is armed on the tab under the pointer and the release decides, from the pointer's own positions.
fn tab_click(ctx: &Context, rects: &[Rect]) -> Option<usize> {
    let (pressed, released, at) = ctx.input(|i| {
        (
            i.pointer.primary_pressed(),
            i.pointer.primary_released(),
            i.pointer.latest_pos(),
        )
    });
    let id = Id::unique("creative_tab_press");
    let mut armed = ctx.data(|d| d.get_temp::<Option<usize>>(id)).flatten();
    let under = |at: Option<egui::Pos2>| at.and_then(|p| rects.iter().position(|r| r.contains(p)));
    if pressed {
        armed = under(at);
    }
    let mut hit = None;
    if released {
        if armed.is_some() && under(at) == armed {
            hit = armed;
        }
        armed = None;
    }
    ctx.data_mut(|d| d.insert_temp(id, armed));
    hit
}

/// Starts a turn to a new tab: the grid rises and fades in over the next moments, and scrolls back to its top.
fn switch_tab(hud: &mut Hud, tab: usize) {
    hud.creative_tab = tab;
    hud.creative_scroll = 0;
    hud.creative_scroll_pos = 0.0;
    hud.creative_turn.pose(0.0);
    hud.creative_turn.go(true);
}

/// The search box beside the tabs, as tall as a tab, with the count of what it shows at its right. Letters go to it
/// while the face is open (the input path lets them through).
fn search(
    ui: &mut Ui,
    p: &Painter,
    o: egui::Pos2,
    tabs_end: f32,
    hud: &mut Hud,
    cas: &Cascade,
    live: bool,
) {
    // The box starts where the tab strip ends and runs to the grid's right edge, so it grows into any room the strip frees.
    let left = tabs_end + SEARCH_GAP;
    let r = Rect::from_min_max(
        pos2(left, o.y + PAD),
        pos2(o.x + PAD + GRID_W, o.y + PAD + TAB),
    );
    let (q, rise) = beat_painter(p, cas, TABS.len());
    let before = hud.creative_search.clone();
    let id = Id::unique("creative_search");
    // The box's fill and edge go down first: the text is drawn over them. (Painting the fill after the field hid
    // the typed text and the caret.)
    let focused = ui.ctx().memory(|m| m.has_focus(id));
    let hover = ui.ctx().animate_bool_with_time(
        id.with("hover"),
        ui.rect_contains_pointer(r),
        theme::MOTION_HOVER_MS as f32 / 1000.0,
    );
    let edge = lerp3(
        theme::RULE,
        theme::EMBER,
        if focused { 1.0 } else { 0.4 * hover },
    );
    let shown = r.translate(rise);
    // The same chamfered plate and outline as the tabs (Nate, 9 Dec): the shared bevel helpers, no rounded corners.
    plate::fill_bevel(&q, shown, TAB_CUT, colour(theme::SHADE));
    plate::stroke_bevel(&q, shown, TAB_CUT, colour(edge));
    let tab = TABS[hud.creative_tab.min(TABS.len() - 1)];
    let n = creative::shown(tab, &hud.creative_search).len();
    let count = format!("{n}");
    let count_w = 34.0;
    q.text(
        shown.right_center() - vec2(10.0, 0.0),
        Align2::RIGHT_CENTER,
        &count,
        FontId::proportional(theme::MIN_TEXT),
        colour(theme::FAINT),
    );
    if live {
        // The field is one text row tall and centred in the box, so the typed text sits on the box's middle line
        // (Nate, 10 Dec: it sat at the top); the hint and the text share the same left inset.
        let font = FontId::proportional(theme::SIZE_CAPTION);
        let row_h = q
            .layout_no_wrap("Ag".to_string(), font.clone(), colour(theme::CREAM))
            .size()
            .y;
        let field = Rect::from_min_max(
            pos2(r.left() + SEARCH_INSET, r.center().y - row_h / 2.0),
            pos2(r.right() - count_w, r.center().y + row_h / 2.0),
        );
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(field));
        let edit = TextEdit::singleline(&mut hud.creative_search)
            .id(id)
            .font(font)
            .text_color(colour(theme::CREAM))
            .frame(egui::Frame::NONE)
            .margin(egui::Margin::ZERO)
            .desired_width(field.width());
        child.add_sized(field.size(), edit);
    } else if !hud.creative_search.is_empty() {
        q.text(
            shown.left_center() + vec2(SEARCH_INSET, 0.0),
            Align2::LEFT_CENTER,
            &hud.creative_search,
            FontId::proportional(theme::SIZE_CAPTION),
            colour(theme::CREAM),
        );
    }
    // The hint is drawn by hand: the field's own hint colour is too dark to read on the shade. It names the tab.
    if hud.creative_search.is_empty() {
        let hint = match tab {
            Some(c) => format!("Search {}", c.label()),
            None => "Search all items".to_string(),
        };
        q.text(
            shown.left_center() + vec2(SEARCH_INSET, 0.0),
            Align2::LEFT_CENTER,
            hint,
            FontId::proportional(theme::SIZE_CAPTION),
            colour(theme::FAINT),
        );
    }
    if hud.creative_search != before {
        hud.creative_scroll = 0;
        hud.creative_scroll_pos = 0.0;
        hud.creative_turn.pose(0.0);
        hud.creative_turn.go(true);
    }
}

/// The item grid: nine columns, as many rows as the face has room for, lined up with the bag below. The wheel
/// scrolls it a row a notch, and a new tab or search turns in. Hovering a slot shows the shared item tooltip; a click
/// takes a stack, and a drag holds one.
fn grid(
    ui: &mut Ui,
    p: &Painter,
    face: Rect,
    rows: usize,
    hud: &mut Hud,
    cas: &Cascade,
    live: bool,
) {
    let ctx = ui.ctx().clone();
    let tab = TABS[hud.creative_tab.min(TABS.len() - 1)];
    let items = creative::shown(tab, &hud.creative_search);
    let grid_h = rows as f32 * SLOT + (rows as f32 - 1.0) * GAP;
    let whole = Rect::from_min_size(face.min + vec2(PAD, GRID_Y), vec2(GRID_W, grid_h));
    // The clip is the grid plus HALO_REACH on each side, so a rarity halo on an edge cell stays inside it.
    let well = whole.expand(HALO_REACH);
    // A bag or hotbar stack released over the grid is thrown away (see `hud::update`).
    hud.creative_trash = live.then_some(whole);
    let total_rows = items.len().div_ceil(COLS);
    let max_scroll = total_rows.saturating_sub(rows);

    // The wheel moves the grid one row a notch, through the shared scroll module, and the grid snaps to the row.
    let hovering = live && ui.rect_contains_pointer(whole);
    let steps = scroll::wheel_rows(&ctx, Id::unique("creative_grid"), hovering);
    hud.creative_scroll = (hud.creative_scroll as i32 + steps).clamp(0, max_scroll as i32) as usize;
    hud.creative_scroll_pos = hud.creative_scroll as f32;
    let first_row = hud.creative_scroll.min(max_scroll);
    let turn = hud.creative_turn.eased(motion::out_cubic);

    // A click anywhere on the grid throws away the stack held by click (from the bag, the hotbar or this grid), as
    // Minecraft's creative trash does: a left click throws the whole stack, a right click one item. The tabs and the
    // scrollbar sit outside `whole`, so they never throw it. A click that throws does not also take an item.
    let (left, right) = ctx.input(|i| (i.pointer.primary_clicked(), i.pointer.secondary_clicked()));
    let threw = live
        && (left || right)
        && pointer(&ctx).is_some_and(|at| whole.contains(at))
        && throw_held(hud, right && !left);

    if items.is_empty() {
        let (q, rise) = beat_painter(p, cas, TABS.len() + 1);
        let label = match tab {
            Some(c) if hud.creative_search.is_empty() => format!("Nothing in {} yet.", c.label()),
            _ => "No items match that search.".to_string(),
        };
        q.text(
            whole.center() + rise,
            Align2::CENTER_CENTER,
            label,
            FontId::proportional(theme::SIZE_CAPTION),
            colour(theme::FAINT),
        );
        return;
    }

    // Each row comes in on its own beat as the face opens, and the whole grid rises and fades in on a tab turn.
    let clip = well.intersect(p.clip_rect());
    let pointer_in_well = live && pointer(&ctx).is_some_and(|at| whole.contains(at));
    let turn_rise = (1.0 - turn) * TURN_RISE;
    for vis in 0..rows {
        let row = first_row + vis;
        let (rq, rise) = beat_painter(p, cas, TABS.len() + 1 + vis);
        let mut gp = rq.with_clip_rect(clip);
        gp.multiply_opacity(turn);
        for col in 0..COLS {
            let idx = row * COLS + col;
            let Some(item) = items.get(idx) else {
                break;
            };
            let r = Rect::from_min_size(
                whole.min + vec2(col as f32 * (SLOT + GAP), vis as f32 * (SLOT + GAP)),
                vec2(SLOT, SLOT),
            );
            let sense = if live {
                Sense::click_and_drag()
            } else {
                Sense::hover()
            };
            let resp = ui.interact(r, Id::unique(("creative_item", idx)), sense);
            let hot = pointer_in_well && resp.hovered();
            // Each grid item shows as one item, with no count. A click still takes a full stack.
            let stack: Option<Stack> = creative::stack_for(&item.id, 1);
            let sink = feel(ui, resp.id, &resp).down * PRESS_DROP * 0.75;
            paint_slot(
                &gp,
                r.translate(vec2(0.0, sink + turn_rise) + rise),
                stack.as_ref(),
                false,
                None,
                hot,
            );
            if hot && hud.creative_held.is_none() {
                if let (Some(st), Some(at)) = (stack.as_ref(), pointer(&ctx)) {
                    show_tip(&ctx, st, at, None);
                }
            }
            if !live {
                continue;
            }
            if resp.drag_started() && hud.creative_hand.is_none() {
                // A drag holds one stack under the pointer; dropping it on a bag or hotbar slot puts it there. While a
                // stack is already held by click, a press here only carries that one.
                hud.creative_held = creative::stack_for(&item.id, CLICK_STACK);
            } else if !threw && pointer_in_well && (resp.clicked() || resp.secondary_clicked()) {
                // Creative is its own source: a click takes a stack into the hand (all of it on a left click, one on a
                // right click), to be placed in a bag or hotbar slot. Nothing is taken while the hand is already full.
                let count = if resp.clicked() { CLICK_STACK } else { 1 };
                if hud.creative_hand.is_none() && hud.drag.is_none() {
                    hud.creative_hand = creative::stack_for(&item.id, count);
                }
            }
        }
    }

    // The scrollbar sits in the well's right margin, beside the grid, and can be dragged or clicked.
    if live {
        let track = Rect::from_min_size(
            pos2(face.right() - scroll::BAR_W - 1.0, whole.top()),
            vec2(scroll::BAR_W, grid_h),
        );
        if scroll::bar(
            ui,
            p,
            Id::unique("creative_bar"),
            track,
            total_rows,
            rows,
            &mut hud.creative_scroll,
            &super::scroll_look(),
        ) {
            hud.creative_scroll_pos = hud.creative_scroll as f32;
        }
    }
}

/// Throws away the stack held by click: the stack from the creative grid, or the one picked from a bag or hotbar slot.
/// `one` throws a single item and keeps the rest in hand. Returns false when nothing is held by click.
fn throw_held(hud: &mut Hud, one: bool) -> bool {
    if let Some(stack) = hud.creative_hand.take() {
        hud.creative_hand = if one { rest_after_one(stack) } else { None };
        return true;
    }
    if !hud.drag.as_ref().is_some_and(|d| d.held) {
        return false;
    }
    let rest = if one {
        hud.drag
            .as_ref()
            .and_then(|d| rest_after_one(d.stack.clone()))
    } else {
        None
    };
    match rest {
        Some(rest) => {
            if let Some(d) = hud.drag.as_mut() {
                d.stack = rest;
            }
        }
        None => hud.drag = None,
    }
    true
}

/// What a stack is left as once one item is thrown from it: a material with more than one loses one, and anything
/// else (a single material, or a piece of gear) is gone.
fn rest_after_one(stack: Stack) -> Option<Stack> {
    match stack {
        Stack::Material { key, count } if count > 1 => Some(Stack::Material {
            key,
            count: count - 1,
        }),
        _ => None,
    }
}

/// While a stack is dragged, or held by click, from the hotbar, the bag or the grid, the grid it would be thrown on
/// lights up red when the pointer is over it, so the player sees the drop will delete.
fn trash_hint(ctx: &Context, hud: &Hud) {
    let holding = hud.drag.is_some() || hud.creative_hand.is_some();
    if !holding || !hud.creative_open {
        return;
    }
    let (Some(r), Some(at)) = (hud.creative_trash, pointer(ctx)) else {
        return;
    };
    if !r.contains(at) {
        return;
    }
    let p = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        Id::unique("creative_trash_hint"),
    ));
    p.rect_filled(r, 0.0, colour(TRASH_RED).gamma_multiply(0.12));
    p.rect_stroke(
        r.shrink(1.0),
        0.0,
        Stroke::new(2.0_f32, colour(TRASH_RED)),
        egui::StrokeKind::Inside,
    );
}

/// The stack held under the pointer while a drag from the grid is in flight, drawn as a ghost. A release anywhere
/// that is not an empty hotbar slot drops it.
fn held(ctx: &Context, hud: &mut Hud) {
    // A stack taken by click from the grid follows the pointer until a slot takes it.
    if let (Some(stack), Some(at)) = (hud.creative_hand.as_ref(), pointer(ctx)) {
        // Its own top layer with the whole screen as its clip: a painter cloned from the face would keep the well's
        // clip and cut the stack off as it leaves the grid (Nate, 10 Dec).
        let layer = egui::LayerId::new(egui::Order::Tooltip, Id::unique("creative_hand_ghost"));
        paint_held_stack(&ctx.layer_painter(layer), at, stack);
    }
    let released = ctx.input(|i| i.pointer.any_released());
    if released {
        hud.creative_held = None;
        return;
    }
    let (Some(stack), Some(at)) = (hud.creative_held.as_ref(), pointer(ctx)) else {
        return;
    };
    let r = Rect::from_center_size(at, vec2(SLOT, SLOT));
    let layer = egui::LayerId::new(egui::Order::Tooltip, Id::unique("creative_ghost"));
    paint_slot(
        &ctx.layer_painter(layer),
        r,
        Some(stack),
        false,
        None,
        false,
    );
}

/// How far a bevelled control drops when it is pressed, in points.
const PRESS_DROP: f32 = 2.0;

/// The hover and press amounts of a bevelled control, each 0 to 1. The press eases out on the shared curve the title
/// and pause buttons use (`motion::out_cubic`), so a click reads the same in every menu.
#[derive(Clone, Copy)]
struct Feel {
    hover: f32,
    down: f32,
}

fn feel(ui: &Ui, id: Id, resp: &egui::Response) -> Feel {
    let ctx = ui.ctx();
    let hover = ctx.animate_bool_with_time(
        id.with("hover"),
        resp.hovered(),
        theme::MOTION_HOVER_MS as f32 / 1000.0,
    );
    let down = ctx.animate_bool_with_time(
        id.with("down"),
        resp.is_pointer_button_down_on(),
        theme::MOTION_PRESS_MS as f32 / 1000.0,
    );
    Feel {
        hover,
        down: motion::out_cubic(down),
    }
}

/// A colour `t` of the way from `a` to `b`, per channel.
fn lerp3(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t).round() as u8)
}

/// Paints a bevelled control and returns the rectangle its content sits in. Hover lifts the face and warms the edge.
/// A press sinks the control by `PRESS_DROP`, darkens the face a step and fades the top highlight, so the bevel
/// seems to shift down under the pointer.
fn bevel_button(p: &Painter, r: Rect, feel: Feel, lit: bool, edge: [u8; 3]) -> Rect {
    let r = r.translate(vec2(0.0, PRESS_DROP * feel.down));
    let lift = if lit { 1.0 } else { feel.hover };
    let face = lerp3(theme::PANEL, theme::PANEL_HI, lift);
    let face = lerp3(face, dim(face, 10), feel.down);
    plate::fill_bevel(p, r, TAB_CUT, colour(face));
    plate::stroke_bevel(
        p,
        r,
        TAB_CUT,
        colour(lerp3(edge, theme::GLOW, 0.35 * feel.hover)),
    );
    let highlight = lerp3(theme::PANEL_HI, theme::GLOW, 0.5 * lift);
    let fade = (1.0 - feel.down).max(0.0);
    p.line_segment(
        [
            r.left_top() + vec2(TAB_CUT, 1.5),
            r.right_top() + vec2(-TAB_CUT, 1.5),
        ],
        Stroke::new(1.0_f32, colour(lerp3(face, highlight, fade))),
    );
    r
}

/// Darkens a colour by `by` in each channel, never below zero.
fn dim(c: [u8; 3], by: u8) -> [u8; 3] {
    c.map(|v| v.saturating_sub(by))
}

/// The tab's glyph, centred on the tab, in its own colour; dimmed when the tab holds nothing.
fn draw_tab_icon(p: &Painter, at: egui::Pos2, tab: Option<Category>, px: f32) {
    let rgb = if creative::shown(tab, "").is_empty() {
        theme::FAINT.map(|c| c / 2)
    } else {
        tab_glyph_rgb(tab)
    };
    terrane_app::menu::sprite::draw_mono_centred(
        p,
        orvale_core::glyphs::glyph(tab_code(tab)),
        rgb,
        at,
        px,
    );
}
