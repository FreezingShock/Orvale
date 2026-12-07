//! The creative menu (E in Creative mode): every item in the registry, ordered by id, under a row of category tabs
//! with a search box. A click takes a stack, and a drag drops one on an empty hotbar slot. The bottom Pack tab opens the
//! survival gear and crafting face. It is drawn by the game (it reads `orvale_core`) through `Game::creative`, and it is
//! laid out and animated as the Pack is: the same centring, lift, glass and motion curves.
use egui::{pos2, vec2, Align2, Context, FontId, Id, Painter, Rect, Sense, Stroke, TextEdit, Ui};
use orvale_core::gameplay::creative::{self, Category};
use orvale_core::gameplay::inventory::{Stack, HOTBAR_SIZE, STACK_LIMIT};
use orvale_core::gameplay::profile::Profile;
use orvale_core::gameplay::slots::Slot;
use orvale_core::theme;
use terrane_app::hud::icons::{self, pixel_icon};
use terrane_app::hud::pack::{self, HOTBAR_RESERVE, PACK_RISE, TOP_CLEAR};
use terrane_app::hud::{colour, paint_slot, shift_clear, show_tip, start as drag_start, Hud};
use terrane_app::menu::liquid;
use terrane_app::menu::plate::{self, tooltip_plate};
use terrane_ui::motion;

const SLOT: f32 = 50.0;
const GAP: f32 = 6.0;
const COLS: usize = 9;
const ROWS: usize = 5;
const MARGIN: f32 = 24.0;
const SCROLL_W: f32 = 8.0;
/// Wheel and trackpad distance, in egui points, that scrolls the item grid by one row. egui gives one wheel notch
/// about 50 points, so a notch moves one row.
const POINTS_PER_ROW: f32 = 50.0;
/// The most of a stack one click takes: the bag's stack limit, shared with every stack in the game.
const CLICK_STACK: u32 = STACK_LIMIT;
const TAB_ROW_Y: f32 = 16.0;
const SEARCH_Y: f32 = TAB_ROW_Y + SLOT + 14.0;
const SEARCH_H: f32 = 32.0;
const TITLE_Y: f32 = SEARCH_Y + SEARCH_H + 10.0;
const GRID_Y: f32 = TITLE_Y + 30.0;
const GRID_H: f32 = ROWS as f32 * SLOT + (ROWS as f32 - 1.0) * GAP;
/// The padding inside the grid's panel: equal on the left and right of the slots, and the same above and below them.
const PAD_X: f32 = 20.0;
const PAD_Y: f32 = 12.0;
/// The panel's full height: the visible rows plus the padding above and below.
const PANEL_H: f32 = GRID_H + 2.0 * PAD_Y;
const HOT_Y: f32 = GRID_Y + PANEL_H + 16.0;
const FOOT_Y: f32 = HOT_Y + SLOT + 14.0;
const FOOT_H: f32 = 36.0;
const PACK_TAB_W: f32 = 110.0;
/// The corner cut of the tabs and the Pack button, the same chamfer the Pack's own slots use.
const TAB_CUT: f32 = 5.0;
/// The red of the trash hint: a bag or hotbar stack released over the grid is thrown away.
const TRASH_RED: [u8; 3] = [0xD9, 0x5F, 0x4F];
const H: f32 = FOOT_Y + FOOT_H + 18.0;
/// The inner width of the grid: nine slots and their gaps.
const GRID_W: f32 = COLS as f32 * SLOT + (COLS as f32 - 1.0) * GAP;
/// The whole window's width: the grid with equal padding on each side, inside the margins. The scrollbar sits in the
/// right padding, so the slots stay centred whether or not it shows.
const W: f32 = 2.0 * MARGIN + GRID_W + 2.0 * PAD_X;
/// The room the mode toast needs at the top centre, below the time chip.
const TOAST_CLEAR: f32 = 50.0;
/// How far a new tab's grid rises in, in points, as it fades in.
const TURN_RISE: f32 = 14.0;

/// The tab order: All first (the id-ordered list), then the eight categories.
const TABS: [Option<Category>; 9] = [
    None,
    Some(Category::Blocks),
    Some(Category::Decor),
    Some(Category::Tools),
    Some(Category::Armour),
    Some(Category::Trinkets),
    Some(Category::Food),
    Some(Category::Materials),
    Some(Category::Special),
];

fn tab_label(tab: Option<Category>) -> &'static str {
    tab.map_or("All", Category::label)
}

/// What a tab's tooltip says about it, in one line.
fn tab_blurb(tab: Option<Category>) -> &'static str {
    match tab {
        None => "Every item, ordered by id.",
        Some(Category::Blocks) => "Blocks you can place.",
        Some(Category::Decor) => "Flowers, plants and fittings.",
        Some(Category::Tools) => "Pickaxes, axes and shovels.",
        Some(Category::Armour) => "Pieces you wear.",
        Some(Category::Trinkets) => "Charms for the four trinket slots.",
        Some(Category::Food) => "Crops and things you can eat.",
        Some(Category::Materials) => "Gathered things for crafting.",
        Some(Category::Special) => "Rare and one-off items.",
    }
}

/// The colour of a tab's outline and tooltip edge: one muted hue per category.
fn tab_colour(tab: Option<Category>) -> [u8; 3] {
    match tab {
        None => theme::CREAM,
        Some(Category::Blocks) => theme::STONE_LIGHT,
        Some(Category::Decor) => theme::ROSE,
        Some(Category::Tools) => theme::STONE,
        Some(Category::Armour) => theme::STROKE,
        Some(Category::Trinkets) => theme::GLOW,
        Some(Category::Food) => theme::EMBER_SOFT,
        Some(Category::Materials) => theme::SLATE,
        Some(Category::Special) => theme::EMBER,
    }
}

/// The window's rectangle on the screen. It is centred across and in the room above the hotbar, exactly as the Pack
/// is, and `open` (0 shut to 1 open) lifts it into place from below.
pub fn rect(screen: Rect, open: f32) -> Rect {
    let area_top = screen.top() + TOP_CLEAR;
    let area_bottom = screen.bottom() - HOTBAR_RESERVE;
    // Below the mode toast, which drops in at the top centre for a moment after a mode change.
    let top = (area_top + (area_bottom - area_top - H) * 0.5).max(area_top + TOAST_CLEAR);
    let left = screen.center().x - W * 0.5;
    let lift = (1.0 - open) * PACK_RISE;
    Rect::from_min_size(pos2(left, top + lift), vec2(W, H))
}

/// Draws the creative window. `open` is its visibility, 0 hidden to 1 shown, eased.
pub fn show(ctx: &Context, hud: &mut Hud, profile: &mut Profile, open: f32) {
    let r = rect(ctx.screen_rect(), open);
    let glass = liquid::on(ctx);
    if glass {
        liquid::set_layer(ctx, open, 1.0);
        liquid::scrim(ctx, liquid::DIM_TOP, liquid::DIM_BOTTOM);
        liquid::sheet(ctx, r);
        liquid::clear_layer(ctx);
    }
    egui::Area::new(Id::new("hud_creative"))
        .fixed_pos(r.min)
        .order(egui::Order::Middle)
        .fade_in(false)
        .show(ctx, |ui| {
            ui.set_min_size(r.size());
            let mut p = ui.painter().clone();
            p.set_opacity(open);
            if !glass {
                pack::panel(&p, r.min, W, H);
            }
            tabs(ui, &p, r.min, hud);
            search(ui, &p, r.min, hud);
            title(&p, r.min, hud);
            grid(ui, &p, r.min, hud, profile);
            trash_hint(ui.ctx(), hud);
            hotbar(ui, &p, r.min, hud, profile);
            footer(ui, &p, r.min, hud);
            held(ui.ctx(), &p, hud);
        });
}

/// The pointer's position this frame, if it is over the app.
fn pointer(ctx: &Context) -> Option<egui::Pos2> {
    ctx.input(|i| i.pointer.latest_pos())
}

/// A small tooltip for a tab or the footer: the shared tooltip plate with a title and a line beneath it.
fn label_tip(ctx: &Context, title: &str, line: &str, edge: [u8; 3], at: egui::Pos2) {
    let screen = ctx.screen_rect();
    let width = 240.0;
    let height = 60.0;
    let mut o = at + vec2(16.0, 16.0);
    if o.x + width > screen.right() {
        o.x = at.x - 16.0 - width;
    }
    if o.y + height > screen.bottom() {
        o.y = at.y - 16.0 - height;
    }
    let r = Rect::from_min_size(o, vec2(width, height));
    let p = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Tooltip,
        Id::new("creative_label_tip"),
    ));
    tooltip_plate(&p, r, 1.0, edge, edge);
    p.text(
        r.left_top() + vec2(14.0, 10.0),
        Align2::LEFT_TOP,
        title,
        terrane_app::hud::display(18.0),
        colour(theme::CREAM),
    );
    p.text(
        r.left_top() + vec2(14.0, 34.0),
        Align2::LEFT_TOP,
        line,
        terrane_app::hud::body(14.0),
        colour(theme::MUTED),
    );
}

/// The category tabs along the top: nine slots, each with its code-drawn icon. The selected one is lit in ember, and
/// a tab's tooltip names it. A click switches the grid with a short turn.
fn tabs(ui: &mut Ui, p: &Painter, o: egui::Pos2, hud: &mut Hud) {
    let ctx = ui.ctx().clone();
    for (i, tab) in TABS.iter().enumerate() {
        let x = o.x + MARGIN + i as f32 * (SLOT + GAP);
        let r = Rect::from_min_size(pos2(x, o.y + TAB_ROW_Y), vec2(SLOT, SLOT));
        let resp = ui.interact(r, Id::new(("creative_tab", i)), Sense::click());
        if resp.clicked() && hud.creative_tab != i {
            switch_tab(hud, i);
        }
        let selected = hud.creative_tab == i;
        let fill = if resp.hovered() || selected {
            theme::PANEL_HI
        } else {
            theme::PANEL
        };
        let edge = if selected {
            theme::EMBER
        } else {
            theme::STROKE
        };
        plate::fill_bevel(p, r, TAB_CUT, colour(fill));
        plate::stroke_bevel(p, r, TAB_CUT, colour(edge));
        let empty = creative::shown(*tab, "").is_empty();
        let ink = if empty {
            theme::FAINT.map(|c| c / 2)
        } else {
            tab_colour(*tab)
        };
        draw_tab_icon(p, r.center() - vec2(0.0, 6.0), *tab, ink, 3.0);
        p.text(
            r.center() + vec2(0.0, 14.0),
            Align2::CENTER_CENTER,
            tab_label(*tab),
            FontId::proportional(11.0),
            colour(if selected { theme::GLOW } else { theme::FAINT }),
        );
        if resp.hovered() {
            let count = creative::shown(*tab, "").len();
            let title = format!("{} · {count} items", tab_label(*tab));
            label_tip(
                &ctx,
                &title,
                tab_blurb(*tab),
                tab_colour(*tab),
                r.right_top(),
            );
        }
    }
}

/// Starts a turn to a new tab: the grid rises and fades in over the next moments, and scrolls back to its top.
fn switch_tab(hud: &mut Hud, tab: usize) {
    hud.creative_tab = tab;
    hud.creative_scroll = 0;
    hud.creative_scroll_pos = 0.0;
    hud.creative_turn.pose(0.0);
    hud.creative_turn.go(true);
}

/// The search box under the tabs. Letters go to it while the window is open (the input path lets them through).
fn search(ui: &mut Ui, p: &Painter, o: egui::Pos2, hud: &mut Hud) {
    let r = Rect::from_min_size(
        pos2(o.x + MARGIN, o.y + SEARCH_Y),
        vec2(W - 2.0 * MARGIN, SEARCH_H),
    );
    let before = hud.creative_search.clone();
    let id = Id::new("creative_search");
    // The box's fill and edge go down first: the text is drawn over them. (Painting the fill after the field hid
    // the typed text and the caret.)
    let focused = ui.ctx().memory(|m| m.has_focus(id));
    let edge = if focused { theme::EMBER } else { theme::RULE };
    p.rect_filled(r, 0.0, colour(theme::SHADE));
    p.rect_stroke(
        r,
        0.0,
        Stroke::new(1.0_f32, colour(edge)),
        egui::StrokeKind::Inside,
    );
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r));
    let edit = TextEdit::singleline(&mut hud.creative_search)
        .id(id)
        .font(FontId::proportional(15.0))
        .text_color(colour(theme::CREAM))
        .frame(false)
        .margin(egui::Margin::symmetric(10, 6))
        .desired_width(r.width());
    child.add_sized(r.size(), edit);
    // The hint is drawn by hand: the field's own hint colour is too dark to read on the shade.
    if hud.creative_search.is_empty() {
        p.text(
            r.left_center() + vec2(10.0, 0.0),
            Align2::LEFT_CENTER,
            "Search items",
            FontId::proportional(15.0),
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

/// The category name and the count under the search box.
fn title(p: &Painter, o: egui::Pos2, hud: &Hud) {
    let tab = TABS[hud.creative_tab.min(TABS.len() - 1)];
    let n = creative::shown(tab, &hud.creative_search).len();
    let at = pos2(o.x + MARGIN, o.y + TITLE_Y);
    p.text(
        at,
        Align2::LEFT_TOP,
        tab.map_or("All items", Category::label),
        FontId::proportional(20.0),
        colour(theme::CREAM),
    );
    p.text(
        pos2(o.x + W - MARGIN, o.y + TITLE_Y + 4.0),
        Align2::RIGHT_TOP,
        format!("{n} items, ordered by id"),
        FontId::proportional(13.0),
        colour(theme::FAINT),
    );
}

/// Turns wheel distance into whole rows. `dy` is egui's raw scroll delta (negative scrolls down); `carry` is the
/// distance left over from earlier frames. Returns the rows to move (positive is down) and the new leftover.
fn wheel_step(carry: f32, dy: f32) -> (i32, f32) {
    let total = carry - dy;
    let rows = (total / POINTS_PER_ROW).trunc();
    (rows as i32, total - rows * POINTS_PER_ROW)
}

/// The item grid: nine columns, five rows at a time. The wheel scrolls it, easing toward each new row, and a new tab
/// turns in. Hovering a slot shows the shared item tooltip; a click takes a stack, and a drag holds one.
fn grid(ui: &mut Ui, p: &Painter, o: egui::Pos2, hud: &mut Hud, profile: &mut Profile) {
    let ctx = ui.ctx().clone();
    let tab = TABS[hud.creative_tab.min(TABS.len() - 1)];
    let items = creative::shown(tab, &hud.creative_search);
    let whole = Rect::from_min_size(
        pos2(o.x + MARGIN, o.y + GRID_Y),
        vec2(W - 2.0 * MARGIN, PANEL_H),
    );
    let well = Rect::from_min_size(whole.min + vec2(PAD_X, PAD_Y), vec2(GRID_W, GRID_H));
    // A bag or hotbar stack released over the grid is thrown away (see `hud::update`).
    hud.creative_trash = Some(whole);
    let rows = items.len().div_ceil(COLS);
    let max_scroll = rows.saturating_sub(ROWS);

    // One row per wheel notch. egui's `raw_scroll_delta` is the unsmoothed wheel or trackpad input for this frame: a
    // notch is `POINTS_PER_ROW` points, and a trackpad swipe gives pixel deltas that add up to rows at the same rate.
    // The leftover fraction is kept between frames, so a slow swipe still moves the grid.
    let wheel_id = ui.id().with("creative_wheel");
    let hovering = ui.rect_contains_pointer(whole);
    let mut carry: f32 = ctx.data(|d| d.get_temp(wheel_id)).unwrap_or(0.0);
    if hovering {
        let dy = ctx.input(|i| i.raw_scroll_delta.y);
        let (rows, left) = wheel_step(carry, dy);
        carry = left;
        if rows != 0 {
            let moved = hud.creative_scroll as i32 + rows;
            hud.creative_scroll = moved.clamp(0, max_scroll as i32) as usize;
        }
        // At either end there is nothing to scroll into, so the leftover does not build up.
        if hud.creative_scroll == 0 || hud.creative_scroll >= max_scroll {
            carry = 0.0;
        }
    } else {
        carry = 0.0;
    }
    ctx.data_mut(|d| d.insert_temp(wheel_id, carry));
    hud.creative_scroll = hud.creative_scroll.min(max_scroll);
    let pos = hud.creative_scroll_pos.clamp(0.0, max_scroll as f32);
    let turn = hud.creative_turn.eased(motion::out_cubic);

    p.rect_filled(whole, 0.0, colour(theme::SHADE).gamma_multiply(0.34));
    p.rect_stroke(
        whole,
        0.0,
        Stroke::new(1.0_f32, colour(theme::RULE)),
        egui::StrokeKind::Inside,
    );

    if items.is_empty() {
        let label = match tab {
            Some(c) => format!("Nothing in {} yet.", c.label()),
            None => "No items match that search.".to_string(),
        };
        p.text(
            well.center(),
            Align2::CENTER_CENTER,
            label,
            FontId::proportional(15.0),
            colour(theme::FAINT),
        );
        return;
    }

    // The grid is drawn from the first visible row, offset by the fraction of a row it has scrolled, clipped to the
    // well and faded in with the turn.
    let first_row = pos.floor() as usize;
    let frac = pos - first_row as f32;
    let clip = well.intersect(p.clip_rect());
    let gp = p.with_clip_rect(clip);
    let mut gp2 = gp.clone();
    gp2.multiply_opacity(turn);
    let pointer_in_well = pointer(&ctx).is_some_and(|at| well.contains(at));
    let rise = (1.0 - turn) * TURN_RISE;
    for row in first_row..=first_row + ROWS {
        for col in 0..COLS {
            let idx = row * COLS + col;
            let Some(item) = items.get(idx) else {
                break;
            };
            let vis_row = row as f32 - pos;
            let r = Rect::from_min_size(
                well.min
                    + vec2(
                        col as f32 * (SLOT + GAP),
                        (vis_row - frac + frac) * (SLOT + GAP) + rise,
                    ),
                vec2(SLOT, SLOT),
            );
            if !clip.intersects(r) {
                continue;
            }
            let resp = ui.interact(
                r.intersect(clip),
                Id::new(("creative_item", idx)),
                Sense::click_and_drag(),
            );
            let live = pointer_in_well && resp.hovered();
            let stack: Option<Stack> = creative::stack_for(&item.id, CLICK_STACK);
            paint_slot(&gp2, r, stack.as_ref(), false, None, live);
            if live && hud.creative_held.is_none() {
                if let (Some(st), Some(at)) = (stack.as_ref(), pointer(&ctx)) {
                    show_tip(&ctx, st, at);
                }
            }
            if resp.drag_started() {
                // A drag holds one stack under the pointer; dropping it on an empty hotbar slot puts it there.
                hud.creative_held = creative::stack_for(&item.id, CLICK_STACK);
            } else if resp.clicked() && pointer_in_well {
                if let Some(stack) = creative::stack_for(&item.id, CLICK_STACK) {
                    // A full bag refuses the stack and nothing changes.
                    let _ = profile.inventory.add_stack(stack);
                }
            } else if resp.secondary_clicked() && pointer_in_well {
                // Creative is its own source: a right click takes one item.
                if let Some(stack) = creative::stack_for(&item.id, 1) {
                    let _ = profile.inventory.add_stack(stack);
                }
            }
        }
    }

    // The scrollbar: a thumb sized by how much of the list shows, placed by the eased scroll.
    if rows > ROWS {
        let track = Rect::from_min_size(
            pos2(whole.right() - SCROLL_W - 6.0, well.top()),
            vec2(SCROLL_W, GRID_H),
        );
        p.rect_filled(track, 0.0, colour(theme::SHADE));
        let thumb_h = (track.height() * ROWS as f32 / rows as f32).max(20.0);
        let travel = track.height() - thumb_h;
        let t = if max_scroll == 0 {
            0.0
        } else {
            pos / max_scroll as f32
        };
        let thumb = Rect::from_min_size(
            pos2(track.left(), track.top() + travel * t),
            vec2(SCROLL_W, thumb_h),
        );
        p.rect_filled(thumb, 0.0, colour(theme::STROKE));
    }
}

/// The hotbar row: the bag's first nine slots, the selected one lit. A click selects it. A held drag drops onto an empty
/// slot.
fn hotbar(ui: &mut Ui, p: &Painter, o: egui::Pos2, hud: &mut Hud, profile: &mut Profile) {
    let ctx = ui.ctx().clone();
    let released = ctx.input(|input| input.pointer.any_released());
    for i in 0..HOTBAR_SIZE {
        let r = Rect::from_min_size(
            pos2(o.x + MARGIN + i as f32 * (SLOT + GAP), o.y + HOT_Y),
            vec2(SLOT, SLOT),
        );
        let resp = ui.interact(r, Id::new(("creative_hot", i)), Sense::click_and_drag());
        hud.slots.push((Slot::Hotbar(i), r));
        // A drag lifts the slot's stack: dropped on the grid it is thrown away, on an empty hotbar slot it moves.
        if resp.drag_started() {
            drag_start(&ctx, hud, profile, Slot::Hotbar(i), r);
        }
        // Shift-click clears the slot (Creative only); a plain click selects it.
        if resp.clicked() && !shift_clear(&ctx, hud, profile, Slot::Hotbar(i)) {
            hud.selected = i;
            profile.hotbar.select(i);
        }
        // A release over an empty hotbar slot drops the held stack there. A release over a full slot does nothing.
        if released && resp.hovered() && profile.inventory.get(i).is_none() {
            if let Some(stack) = hud.creative_held.take() {
                profile.inventory.set_slot(i, Some(stack));
            }
        }
        paint_slot(
            p,
            r,
            profile.inventory.get(i),
            i == hud.selected,
            None,
            resp.hovered(),
        );
        if resp.hovered() && hud.creative_held.is_none() {
            if let (Some(st), Some(at)) = (profile.inventory.get(i), pointer(&ctx)) {
                show_tip(&ctx, st, at);
            }
        }
    }
}

/// While a stack is dragged from the hotbar or bag, the grid it would be thrown on lights up red when the pointer is
/// over it, so the player sees the drop will delete.
fn trash_hint(ctx: &Context, hud: &Hud) {
    if hud.drag.is_none() || !hud.creative_open {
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
        Id::new("creative_trash_hint"),
    ));
    p.rect_stroke(
        r.shrink(1.0),
        0.0,
        Stroke::new(2.0_f32, colour(TRASH_RED)),
        egui::StrokeKind::Inside,
    );
}

/// The stack held under the pointer while a drag from the grid is in flight, drawn as a ghost. A release anywhere
/// that is not an empty hotbar slot drops it.
fn held(ctx: &Context, p: &Painter, hud: &mut Hud) {
    let released = ctx.input(|i| i.pointer.any_released());
    if released {
        hud.creative_held = None;
        return;
    }
    let (Some(stack), Some(at)) = (hud.creative_held.as_ref(), pointer(ctx)) else {
        return;
    };
    let r = Rect::from_center_size(at, vec2(SLOT, SLOT));
    let layer = egui::LayerId::new(egui::Order::Tooltip, Id::new("creative_ghost"));
    paint_slot(
        &p.clone().with_layer_id(layer),
        r,
        Some(stack),
        false,
        None,
        false,
    );
}

/// The footer: the hint on the left and the Pack tab on the right, which opens the survival gear and crafting face.
fn footer(ui: &mut Ui, p: &Painter, o: egui::Pos2, hud: &mut Hud) {
    let ctx = ui.ctx().clone();
    p.text(
        pos2(o.x + MARGIN, o.y + FOOT_Y + FOOT_H / 2.0),
        Align2::LEFT_CENTER,
        "Click an item to take a stack, right-click for one. Esc closes.",
        FontId::proportional(13.0),
        colour(theme::FAINT),
    );
    let r = Rect::from_min_size(
        pos2(o.x + W - MARGIN - PACK_TAB_W, o.y + FOOT_Y),
        vec2(PACK_TAB_W, FOOT_H),
    );
    let resp = ui.interact(r, Id::new("creative_pack_tab"), Sense::click());
    if resp.clicked() {
        hud.show_pack(false);
    }
    let fill = if resp.hovered() {
        theme::PANEL_HI
    } else {
        theme::PANEL
    };
    plate::fill_bevel(p, r, TAB_CUT, colour(fill));
    plate::stroke_bevel(p, r, TAB_CUT, colour(theme::EMBER));
    // The bag icon sits left of the word, and the pair is centred on the button.
    let cx = r.center().x;
    icons::bag(p, pos2(cx - 22.0, r.center().y), 2.0);
    p.text(
        pos2(cx - 4.0, r.center().y),
        Align2::LEFT_CENTER,
        "Pack",
        FontId::proportional(15.0),
        colour(theme::GLOW),
    );
    if resp.hovered() {
        if let Some(at) = pointer(&ctx) {
            label_tip(
                &ctx,
                "Pack",
                "Your gear, crafting and bag.",
                theme::EMBER,
                at,
            );
        }
    }
}

/// The code-drawn icon of a tab on a 12 by 12 grid, in `ink`. The All tab is four squares, and each category has its own
/// shape, so each tab reads at a glance without any artwork.
fn draw_tab_icon(p: &Painter, at: egui::Pos2, tab: Option<Category>, ink: [u8; 3], px: f32) {
    let rim = [
        ink[0].saturating_sub(60),
        ink[1].saturating_sub(60),
        ink[2].saturating_sub(60),
    ];
    let inside_disc =
        |x: f32, y: f32, cx: f32, cy: f32, r: f32| (x - cx).powi(2) + (y - cy).powi(2) <= r * r;
    let seg = |x: f32, y: f32, ax: f32, ay: f32, bx: f32, by: f32, w: f32| {
        let (dx, dy) = (bx - ax, by - ay);
        let t = (((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
        let (px, py) = (ax + t * dx, ay + t * dy);
        (x - px).powi(2) + (y - py).powi(2) <= w * w
    };
    match tab {
        None => pixel_icon(
            p,
            at,
            12,
            px,
            |x, y| {
                let a = |v: f32| (1.0..5.0).contains(&v) || (7.0..11.0).contains(&v);
                a(x) && a(y)
            },
            |x, _| if x < 6.0 { ink } else { theme::GLOW },
            rim,
        ),
        Some(Category::Blocks) => pixel_icon(
            p,
            at,
            12,
            px,
            |x, y| (1.5..10.5).contains(&x) && (1.5..10.5).contains(&y),
            |_, y| if y < 4.5 { theme::FIRST_LIGHT } else { ink },
            rim,
        ),
        Some(Category::Decor) => pixel_icon(
            p,
            at,
            12,
            px,
            |x, y| {
                inside_disc(x, y, 6.0, 6.0, 1.8)
                    || inside_disc(x, y, 6.0, 2.8, 1.7)
                    || inside_disc(x, y, 6.0, 9.2, 1.7)
                    || inside_disc(x, y, 2.8, 6.0, 1.7)
                    || inside_disc(x, y, 9.2, 6.0, 1.7)
            },
            |x, y| {
                if inside_disc(x, y, 6.0, 6.0, 1.8) {
                    theme::GLOW
                } else {
                    ink
                }
            },
            rim,
        ),
        Some(Category::Tools) => pixel_icon(
            p,
            at,
            12,
            px,
            |x, y| seg(x, y, 2.5, 9.5, 8.5, 3.5, 0.9) || seg(x, y, 2.5, 3.0, 9.5, 3.0, 1.1),
            |x, y| {
                if seg(x, y, 2.5, 9.5, 8.5, 3.5, 0.9) {
                    [0x8A, 0x5A, 0x3C]
                } else {
                    ink
                }
            },
            rim,
        ),
        Some(Category::Armour) => pixel_icon(
            p,
            at,
            12,
            px,
            |x, y| {
                (1.5..10.5).contains(&x) && (2.0..10.5).contains(&y) && !(5.0..7.0).contains(&x)
                    || (5.0..7.0).contains(&x) && (4.0..10.5).contains(&y)
            },
            |_, _| ink,
            rim,
        ),
        Some(Category::Trinkets) => pixel_icon(
            p,
            at,
            12,
            px,
            |x, y| {
                let d = ((x - 6.0).powi(2) + (y - 6.5).powi(2)).sqrt();
                (2.8..4.2).contains(&d) || inside_disc(x, y, 6.0, 1.8, 1.2)
            },
            |x, y| {
                if inside_disc(x, y, 6.0, 1.8, 1.2) {
                    theme::EMBER
                } else {
                    ink
                }
            },
            rim,
        ),
        Some(Category::Food) => pixel_icon(
            p,
            at,
            12,
            px,
            |x, y| inside_disc(x, y, 6.0, 7.0, 3.8) || inside_disc(x, y, 8.5, 2.5, 1.6),
            |x, y| {
                if inside_disc(x, y, 8.5, 2.5, 1.6) && !inside_disc(x, y, 6.0, 7.0, 3.8) {
                    [0x9C, 0xC2, 0x7E]
                } else {
                    ink
                }
            },
            rim,
        ),
        Some(Category::Materials) => pixel_icon(
            p,
            at,
            12,
            px,
            |x, y| (1.5..10.5).contains(&x) && (3.5..8.5).contains(&y),
            |x, _| if (5.5..6.5).contains(&x) { rim } else { ink },
            rim,
        ),
        Some(Category::Special) => pixel_icon(
            p,
            at,
            12,
            px,
            |x, y| {
                let (dx, dy) = ((x - 6.0).abs(), (y - 6.0).abs());
                dx + dy < 2.2 || (dx < 1.0 && dy < 5.0) || (dy < 1.0 && dx < 5.0)
            },
            |_, _| theme::EMBER,
            rim,
        ),
    }
}

/// The creative tab strip in the Pack's gear face: nine small tabs in `rect`. A click opens the creative window on that
/// tab, with the same turn as a tab in the window itself.
pub fn strip(ctx: &Context, rect: Rect, hud: &mut Hud, _profile: &mut Profile) {
    let n = TABS.len() as f32;
    let gap = 4.0;
    let tile = (rect.width() - gap * (n - 1.0)) / n;
    egui::Area::new(Id::new("creative_strip"))
        .fixed_pos(rect.min)
        .order(egui::Order::Middle)
        .fade_in(false)
        .show(ctx, |ui| {
            let p = ui.painter().clone();
            for (i, tab) in TABS.iter().enumerate() {
                let r = Rect::from_min_size(
                    pos2(rect.left() + i as f32 * (tile + gap), rect.top()),
                    vec2(tile, rect.height()),
                );
                let resp = ui.interact(r, Id::new(("creative_strip_tab", i)), Sense::click());
                if resp.clicked() {
                    hud.open_creative();
                    switch_tab(hud, i);
                }
                let fill = if resp.hovered() {
                    theme::PANEL_HI
                } else {
                    theme::PANEL
                };
                p.rect_filled(r, 0.0, colour(fill));
                p.rect_stroke(
                    r,
                    0.0,
                    Stroke::new(1.0_f32, colour(theme::STROKE)),
                    egui::StrokeKind::Inside,
                );
                let ink = if creative::shown(*tab, "").is_empty() {
                    theme::FAINT.map(|c| c / 2)
                } else {
                    tab_colour(*tab)
                };
                draw_tab_icon(&p, r.center(), *tab, ink, 2.0);
                if resp.hovered() {
                    let count = creative::shown(*tab, "").len();
                    let title = format!("{} · {count} items", tab_label(*tab));
                    label_tip(
                        ctx,
                        &title,
                        tab_blurb(*tab),
                        tab_colour(*tab),
                        r.right_top(),
                    );
                }
            }
        });
}

#[cfg(test)]
mod tests {
    use super::{wheel_step, POINTS_PER_ROW};

    #[test]
    fn one_wheel_notch_moves_one_row() {
        // egui gives a notch about 50 points: one row down (negative dy) and one row up.
        assert_eq!(wheel_step(0.0, -POINTS_PER_ROW), (1, 0.0));
        assert_eq!(wheel_step(0.0, POINTS_PER_ROW), (-1, 0.0));
    }

    #[test]
    fn a_single_frame_never_jumps_several_rows() {
        // A smoothed or large one-frame delta still moves at most the rows it covers, not a row per frame.
        assert_eq!(wheel_step(0.0, -49.0), (0, 49.0));
        assert_eq!(wheel_step(49.0, -2.0), (1, 1.0));
    }

    #[test]
    fn a_trackpad_swipe_adds_up_over_frames() {
        // Small pixel deltas over several frames add to one row, and the leftover carries on.
        let mut carry = 0.0;
        let mut rows = 0;
        for _ in 0..10 {
            let (r, c) = wheel_step(carry, -12.0);
            rows += r;
            carry = c;
        }
        assert_eq!(rows, 2);
        assert!(carry >= 0.0 && carry < POINTS_PER_ROW);
    }
}
