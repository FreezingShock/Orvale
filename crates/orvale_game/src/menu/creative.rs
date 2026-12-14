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
/// The tab row shows this many tabs at a time: All and the last tab are pinned, the rest slide through the middle.
const SLOTS: usize = 6;
const MID_SLOTS: usize = SLOTS - 2;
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

/// The tab order: All first (the id-ordered list), then the eight categories.
const TABS: [Option<Category>; 9] = [
    None,
    Some(Category::Blocks),
    Some(Category::Decor),
    Some(Category::Tools),
    Some(Category::Armor),
    Some(Category::Equipment),
    Some(Category::Creatures),
    Some(Category::Food),
    Some(Category::Materials),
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
        Some(Category::Creatures) => "E071",
        Some(Category::Food) => "E04F",
        Some(Category::Materials) => "E04E",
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
        Some(Category::Creatures) => Chat::Gold,
        Some(Category::Food) => Chat::Red,
        Some(Category::Materials) => Chat::Aqua,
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
        Some(Category::Equipment) => "Necklaces, cloaks, belts, gloves, talismans, companions and books.",
        Some(Category::Creatures) => "Spawn eggs: right-click a block to put the creature there.",
        Some(Category::Food) => "Crops, meat and fish.",
        Some(Category::Materials) => "Ingots, gems, dyes and drops for crafting.",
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
        Some(Category::Creatures) => theme::GLOW,
        Some(Category::Food) => theme::EMBER_SOFT,
        Some(Category::Materials) => theme::EMBER,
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
            tabs(ui, &p, r.min, hud, &cas, frame.live);
            search(ui, &p, r.min, hud, &cas, frame.live);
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
fn tabs(ui: &mut Ui, p: &Painter, o: egui::Pos2, hud: &mut Hud, cas: &Cascade, live: bool) {
    let ctx = ui.ctx().clone();
    let n = TABS.len();
    let last = n - 1;
    let pitch = TAB + TAB_GAP;
    let left = o.x + PAD;
    let top = o.y + PAD;
    // The window: tab 0 (All) and the last tab stay put; the tabs between slide through the middle slots, one step
    // at a time, so the tab that comes in expands in at one end while the one it pushes out shrinks away at the other.
    let mid = n - 2;
    let max_off = mid.saturating_sub(MID_SLOTS);
    let sel = hud.creative_tab.min(last);
    let state_id = Id::unique("creative_tab_window");
    let (mut off, mut seen) = ctx
        .data(|d| d.get_temp::<(usize, usize)>(state_id))
        .unwrap_or((0, usize::MAX));
    let strip = Rect::from_min_size(pos2(left, top), vec2(SLOTS as f32 * pitch - TAB_GAP, TAB));
    if live {
        // The wheel over the tab row steps the window.
        let over = pointer(&ctx).is_some_and(|at| strip.contains(at));
        let wheel = if over {
            ctx.input(|i| i.smooth_scroll_delta.y)
        } else {
            0.0
        };
        if wheel > 0.5 {
            off = off.saturating_sub(1);
        } else if wheel < -0.5 {
            off = (off + 1).min(max_off);
        }
    }
    // A new selection (a click, a key, a script) brings itself into the window, and one more tab beyond it on the
    // side it came from, so a walk along the row keeps revealing the next tab.
    if seen != sel {
        if (1..last).contains(&sel) {
            let m = sel - 1;
            if m < off {
                off = m;
            } else if m + 1 > off + MID_SLOTS {
                off = m + 1 - MID_SLOTS;
            }
            if m == off && off > 0 {
                off -= 1;
            } else if m + 1 == off + MID_SLOTS && off < max_off {
                off += 1;
            }
        }
        seen = sel;
    }
    off = off.min(max_off);
    ctx.data_mut(|d| d.insert_temp(state_id, (off, seen)));
    let off_f = ctx.animate_value_with_time(Id::unique("creative_tab_off"), off as f32, motion::BASE);
    // Each tab's slot (a float while it slides) and how visible it is.
    let slot_of = |i: usize| -> f32 {
        if i == 0 {
            0.0
        } else if i == last {
            (SLOTS - 1) as f32
        } else {
            i as f32 - off_f
        }
    };
    let fade_of = |i: usize| -> f32 {
        if i == 0 || i == last {
            return 1.0;
        }
        let s = slot_of(i);
        let hi = MID_SLOTS as f32;
        if s < 1.0 {
            s.clamp(0.0, 1.0)
        } else if s > hi {
            (hi + 1.0 - s).clamp(0.0, 1.0)
        } else {
            1.0
        }
    };
    let rects: Vec<Rect> = (0..n)
        .map(|i| {
            // A tab shrinks toward the edge it leaves by, so it reads as folding away, not just fading.
            let s = slot_of(i);
            let f = fade_of(i);
            let w = TAB * (0.35 + 0.65 * f);
            let x = left + s * pitch + if s < 1.0 { TAB - w } else { 0.0 };
            Rect::from_min_size(pos2(x, top), vec2(w, TAB))
        })
        .collect();
    let hit_rects: Vec<Rect> = (0..n)
        .map(|i| {
            if fade_of(i) < 0.5 {
                Rect::NOTHING
            } else {
                rects[i]
            }
        })
        .collect();
    let clicked_tab = if live { tab_click(&ctx, &hit_rects) } else { None };
    // The middle tabs are clipped to the middle slots so they slide under the pinned two, never over them.
    let mid_clip = Rect::from_min_max(
        pos2(left + pitch - TAB_GAP * 0.5, top - 4.0),
        pos2(left + (MID_SLOTS as f32 + 1.0) * pitch - TAB_GAP * 0.5, top + TAB + 12.0),
    );
    for (i, tab) in TABS.iter().enumerate() {
        let f = fade_of(i);
        if f <= 0.01 {
            continue;
        }
        let (mut q, rise) = beat_painter(p, cas, i.min(SLOTS - 1));
        if i != 0 && i != last {
            q = q.with_clip_rect(q.clip_rect().intersect(mid_clip));
        }
        q.multiply_opacity(f);
        let r = rects[i];
        let sense = if live && f >= 0.5 {
            Sense::click()
        } else {
            Sense::hover()
        };
        let resp = ui.interact(hit_rects[i], Id::unique(("creative_tab", i)), sense);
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
        if f > 0.6 {
            draw_tab_icon(&q, face.center(), *tab, ICON_PX * f);
        }
        if resp.hovered() && live && f >= 0.99 {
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
    // A small notch at an end of the window says there are more tabs that way.
    let (qn, _) = beat_painter(p, cas, 0);
    let notch = |x: f32, dir: f32| {
        let c = pos2(x, top + TAB * 0.5);
        qn.add(egui::Shape::convex_polygon(
            vec![
                c + vec2(-2.0 * dir, -4.0),
                c + vec2(2.0 * dir, 0.0),
                c + vec2(-2.0 * dir, 4.0),
            ],
            colour(theme::GLOW),
            egui::Stroke::NONE,
        ));
    };
    if off_f > 0.05 {
        notch(left + pitch - TAB_GAP * 0.5 + 1.0, -1.0);
    }
    if off_f < max_off as f32 - 0.05 {
        notch(left + (MID_SLOTS as f32 + 1.0) * pitch - TAB_GAP * 0.5 - 1.0, 1.0);
    }
    // The gold bar under the selected tab eases to each new tab, riding the slide; it hides while that tab is out.
    let target = rects[sel].center().x;
    let x = ctx.animate_value_with_time(Id::unique("creative_tab_bar"), target, motion::BASE);
    let (mut q, rise) = beat_painter(p, cas, sel.min(SLOTS - 1));
    q.multiply_opacity(fade_of(sel));
    let bar = Rect::from_center_size(pos2(x, o.y + PAD + TAB + 5.0) + rise, vec2(TAB - 12.0, 3.0));
    q.rect_filled(bar, 0.0, colour(theme::GLOW));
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
fn search(ui: &mut Ui, p: &Painter, o: egui::Pos2, hud: &mut Hud, cas: &Cascade, live: bool) {
    let left = o.x + PAD + SLOTS as f32 * (TAB + TAB_GAP) - TAB_GAP + SEARCH_GAP;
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
