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
use terrane_app::hud::{
    colour, creative_click, paint_held_stack, paint_slot, shift_clear, show_tip,
    start as drag_start, Hud, HALO_REACH,
};
use terrane_app::menu::liquid;
use terrane_app::menu::plate::{self, tooltip_plate};
use terrane_app::menu::scroll;
use terrane_ui::motion;

const SLOT: f32 = 50.0;
const GAP: f32 = 6.0;
const COLS: usize = 9;
const ROWS: usize = 5;
const MARGIN: f32 = 24.0;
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
/// The panel that holds the tabs, search, grid, hotbar and footer: the grid with its even padding.
const PANEL_W: f32 = GRID_W + 2.0 * PAD_X;
/// The scrollbar's gap from the panel, and the width it takes: a gutter of its own outside the panel, so the panel
/// and its slots stay centred in the window.
const BAR_GAP: f32 = 10.0;
const SIDE: f32 = BAR_GAP + scroll::BAR_W;
/// Where the panel starts in the window, and the window's width: the panel centred, with the same gutter each side.
const PANEL_X: f32 = MARGIN + SIDE;
const W: f32 = 2.0 * PANEL_X + PANEL_W;
/// The room the mode toast needs at the top centre, below the time chip.
const TOAST_CLEAR: f32 = 50.0;
/// How far a new tab's grid rises in, in points, as it fades in.
const TURN_RISE: f32 = 14.0;

/// The tab order: All first (the id-ordered list), then the seven categories.
const TABS: [Option<Category>; 8] = [
    None,
    Some(Category::Blocks),
    Some(Category::Decor),
    Some(Category::Tools),
    Some(Category::Equipment),
    Some(Category::Food),
    Some(Category::Materials),
    Some(Category::Special),
];

/// A tab is wider than a slot, so the longest label ("Equipment") fits inside its bevel.
const TAB_W: f32 = 56.0;
/// The tab row's width: every tab and the gaps between them.
const TAB_ROW_W: f32 = TABS.len() as f32 * TAB_W + (TABS.len() as f32 - 1.0) * GAP;
/// The tab icons' pixel grid, and the size of one cell on the window's tabs and on the Pack's strip.
const ICON_N: i32 = 16;
const ICON_PX: f32 = 2.25;
const STRIP_ICON_PX: f32 = 1.5;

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
        Some(Category::Equipment) => "Pieces you wear and charms for the trinket slots.",
        Some(Category::Food) => "Crops and things you can eat.",
        Some(Category::Materials) => "Gathered things for crafting.",
        Some(Category::Special) => "Rare and one-off items.",
    }
}

/// The ink of a tab's icon: its category colour, or dimmed grey when the category holds nothing.
fn tab_ink(tab: Option<Category>) -> [u8; 3] {
    if creative::shown(tab, "").is_empty() {
        theme::FAINT.map(|c| c / 2)
    } else {
        tab_colour(tab)
    }
}

/// The colour of a tab's outline and tooltip edge: one muted hue per category.
fn tab_colour(tab: Option<Category>) -> [u8; 3] {
    match tab {
        None => theme::CREAM,
        Some(Category::Blocks) => theme::STONE_LIGHT,
        Some(Category::Decor) => theme::ROSE,
        Some(Category::Tools) => theme::STONE,
        Some(Category::Equipment) => theme::STROKE,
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
    // The search box takes the keyboard while the window is open (Nate, 9 Dec): typing goes straight in. Focus did not
    // stick from one request on the opening frame (the headless run lost it the next frame), so the request is made
    // each frame the window has no focus. The window has no other text field, so nothing else loses it.
    if hud.creative_open && ctx.memory(|m| m.focused().is_none()) {
        ctx.memory_mut(|m| m.request_focus(Id::unique("creative_search")));
    }
    let r = rect(ctx.content_rect(), open);
    let glass = liquid::on(ctx);
    if glass {
        liquid::set_layer(ctx, open, 1.0);
        liquid::scrim(ctx, liquid::DIM_TOP, liquid::DIM_BOTTOM);
        liquid::sheet(ctx, r);
        liquid::clear_layer(ctx);
    }
    egui::Area::new(Id::unique("hud_creative"))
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
    let screen = ctx.content_rect();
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
        Id::unique("creative_label_tip"),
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
    let row_x = o.x + PANEL_X + (PANEL_W - TAB_ROW_W) / 2.0;
    let rects: Vec<Rect> = (0..TABS.len())
        .map(|i| {
            let x = row_x + i as f32 * (TAB_W + GAP);
            Rect::from_min_size(pos2(x, o.y + TAB_ROW_Y), vec2(TAB_W, SLOT))
        })
        .collect();
    let clicked_tab = tab_click(&ctx, &rects);
    for (i, tab) in TABS.iter().enumerate() {
        let r = rects[i];
        let resp = ui.interact(r, Id::unique(("creative_tab", i)), Sense::click());
        if (resp.clicked() || clicked_tab == Some(i)) && hud.creative_tab != i {
            switch_tab(hud, i);
        }
        let selected = hud.creative_tab == i;
        let r = bevel_button(
            p,
            r,
            feel(ui, resp.id, &resp),
            selected,
            if selected {
                theme::EMBER
            } else {
                theme::STROKE
            },
        );
        draw_tab_icon(p, r.center() - vec2(0.0, 6.0), *tab, tab_ink(*tab), ICON_PX);
        p.text(
            r.center() + vec2(0.0, 14.0),
            Align2::CENTER_CENTER,
            tab_label(*tab),
            FontId::proportional(fit_label(ui, tab_label(*tab), TAB_W - 6.0)),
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

/// The label size that fits `max_w`: 11 points, or smaller when the text is wider than that.
fn fit_label(ui: &Ui, text: &str, max_w: f32) -> f32 {
    const BASE: f32 = 11.0;
    let w = ui.fonts_mut(|f| {
        f.layout_no_wrap(
            text.to_string(),
            FontId::proportional(BASE),
            egui::Color32::WHITE,
        )
        .size()
        .x
    });
    if w <= max_w {
        BASE
    } else {
        (BASE * max_w / w).max(8.0)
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
    let r = Rect::from_min_size(pos2(o.x + PANEL_X, o.y + SEARCH_Y), vec2(PANEL_W, SEARCH_H));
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
    let edge = colour(edge);
    // The same chamfered plate and outline as the tabs (Nate, 9 Dec): the shared bevel helpers, no rounded corners.
    plate::fill_bevel(p, r, TAB_CUT, colour(theme::SHADE));
    plate::stroke_bevel(p, r, TAB_CUT, edge);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r));
    let edit = TextEdit::singleline(&mut hud.creative_search)
        .id(id)
        .font(FontId::proportional(theme::SIZE_CAPTION))
        .text_color(colour(theme::CREAM))
        .frame(egui::Frame::NONE)
        .margin(egui::Margin::symmetric(10, 6))
        .desired_width(r.width());
    child.add_sized(r.size(), edit);
    // The hint is drawn by hand: the field's own hint colour is too dark to read on the shade.
    if hud.creative_search.is_empty() {
        p.text(
            r.left_center() + vec2(10.0, 0.0),
            Align2::LEFT_CENTER,
            "Search items",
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

/// The category name and the count under the search box.
fn title(p: &Painter, o: egui::Pos2, hud: &Hud) {
    let tab = TABS[hud.creative_tab.min(TABS.len() - 1)];
    let n = creative::shown(tab, &hud.creative_search).len();
    let at = pos2(o.x + PANEL_X, o.y + TITLE_Y);
    p.text(
        at,
        Align2::LEFT_TOP,
        tab.map_or("All items", Category::label),
        FontId::proportional(theme::SIZE_BUTTON),
        colour(theme::CREAM),
    );
    p.text(
        pos2(o.x + PANEL_X + PANEL_W, o.y + TITLE_Y + 4.0),
        Align2::RIGHT_TOP,
        format!("{n} items, ordered by id"),
        FontId::proportional(theme::MIN_TEXT),
        colour(theme::FAINT),
    );
}

/// The item grid: nine columns, five rows at a time. The wheel scrolls it, easing toward each new row, and a new tab
/// turns in. Hovering a slot shows the shared item tooltip; a click takes a stack, and a drag holds one.
fn grid(ui: &mut Ui, p: &Painter, o: egui::Pos2, hud: &mut Hud, _profile: &mut Profile) {
    let ctx = ui.ctx().clone();
    let tab = TABS[hud.creative_tab.min(TABS.len() - 1)];
    let items = creative::shown(tab, &hud.creative_search);
    let whole = Rect::from_min_size(pos2(o.x + PANEL_X, o.y + GRID_Y), vec2(PANEL_W, PANEL_H));
    // The well is the grid plus HALO_REACH on each side, so a rarity halo on an edge cell stays inside the clip.
    let well = Rect::from_min_size(
        whole.min + vec2(PAD_X - HALO_REACH, PAD_Y - HALO_REACH),
        vec2(GRID_W + 2.0 * HALO_REACH, GRID_H + 2.0 * HALO_REACH),
    );
    // A bag or hotbar stack released over the grid is thrown away (see `hud::update`).
    hud.creative_trash = Some(whole);
    let rows = items.len().div_ceil(COLS);
    let max_scroll = rows.saturating_sub(ROWS);

    // The wheel moves the grid one row a notch, through the shared scroll module, and the grid snaps to the row.
    let hovering = ui.rect_contains_pointer(whole);
    let steps = scroll::wheel_rows(&ctx, Id::unique("creative_grid"), hovering);
    hud.creative_scroll = (hud.creative_scroll as i32 + steps).clamp(0, max_scroll as i32) as usize;
    // The grid is snapped to its row: the position follows the target at once, so a notch stops crisply.
    hud.creative_scroll_pos = hud.creative_scroll as f32;
    let pos = hud.creative_scroll_pos.clamp(0.0, max_scroll as f32);
    let turn = hud.creative_turn.eased(motion::out_cubic);

    p.rect_filled(whole, 0.0, colour(theme::SHADE).gamma_multiply(0.34));
    p.rect_stroke(
        whole,
        0.0,
        Stroke::new(1.0_f32, colour(theme::RULE)),
        egui::StrokeKind::Inside,
    );

    // A click anywhere on the grid throws away the stack held by click (from the bag, the hotbar or this grid), as
    // Minecraft's creative trash does: a left click throws the whole stack, a right click one item. The tabs and the
    // scrollbar sit outside `whole`, so they never throw it. A click that throws does not also take an item.
    let (left, right) = ctx.input(|i| (i.pointer.primary_clicked(), i.pointer.secondary_clicked()));
    let threw = (left || right)
        && pointer(&ctx).is_some_and(|at| whole.contains(at))
        && throw_held(hud, right && !left);

    if items.is_empty() {
        let label = match tab {
            Some(c) => format!("Nothing in {} yet.", c.label()),
            None => "No items match that search.".to_string(),
        };
        p.text(
            well.center(),
            Align2::CENTER_CENTER,
            label,
            FontId::proportional(theme::SIZE_CAPTION),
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
                        HALO_REACH + col as f32 * (SLOT + GAP),
                        HALO_REACH + (vis_row - frac + frac) * (SLOT + GAP) + rise,
                    ),
                vec2(SLOT, SLOT),
            );
            if !clip.intersects(r) {
                continue;
            }
            let resp = ui.interact(
                r.intersect(clip),
                Id::unique(("creative_item", idx)),
                Sense::click_and_drag(),
            );
            let live = pointer_in_well && resp.hovered();
            // Each grid item shows as one item, with no count. A click still takes a full stack.
            let stack: Option<Stack> = creative::stack_for(&item.id, 1);
            let sink = feel(ui, resp.id, &resp).down * PRESS_DROP * 0.75;
            paint_slot(
                &gp2,
                r.translate(vec2(0.0, sink)),
                stack.as_ref(),
                false,
                None,
                live,
            );
            if live && hud.creative_held.is_none() {
                if let (Some(st), Some(at)) = (stack.as_ref(), pointer(&ctx)) {
                    show_tip(&ctx, st, at, None);
                }
            }
            if resp.drag_started() {
                // A drag holds one stack under the pointer; dropping it on an empty hotbar slot puts it there.
                hud.creative_held = creative::stack_for(&item.id, CLICK_STACK);
            } else if !threw && pointer_in_well && (resp.clicked() || resp.secondary_clicked()) {
                // Creative is its own source: a click takes a stack into the hand (all of it on a left click, one on a
                // right click), to be placed in a hotbar cell. Nothing is taken while the hand is already full.
                let count = if resp.clicked() { CLICK_STACK } else { 1 };
                if hud.creative_hand.is_none() && hud.drag.is_none() {
                    hud.creative_hand = creative::stack_for(&item.id, count);
                }
            }
        }
    }

    // The scrollbar sits in the grid panel's right padding, inset from the frame, and can be dragged or clicked.
    let track = Rect::from_min_size(
        pos2(whole.right() + BAR_GAP, well.top()),
        vec2(scroll::BAR_W, GRID_H),
    );
    if scroll::bar(
        ui,
        p,
        Id::unique("creative_bar"),
        track,
        rows,
        ROWS,
        &mut hud.creative_scroll,
        &super::scroll_look(),
    ) {
        hud.creative_scroll_pos = hud.creative_scroll as f32;
    }
}

/// The hotbar row: the bag's first nine slots, the selected one lit. A click selects it. A held drag drops onto an empty
/// slot.
fn hotbar(ui: &mut Ui, p: &Painter, o: egui::Pos2, hud: &mut Hud, profile: &mut Profile) {
    let ctx = ui.ctx().clone();
    let released = ctx.input(|input| input.pointer.any_released());
    // The hotbar is the grid's width, centred in the panel the way the tabs are.
    let hot_x = o.x + PANEL_X + PAD_X;
    for i in 0..HOTBAR_SIZE {
        let r = Rect::from_min_size(
            pos2(hot_x + i as f32 * (SLOT + GAP), o.y + HOT_Y),
            vec2(SLOT, SLOT),
        );
        let resp = ui.interact(r, Id::unique(("creative_hot", i)), Sense::click_and_drag());
        hud.slots.push((Slot::Hotbar(i), r));
        // A drag lifts the slot's stack: dropped on the grid it is thrown away, on an empty hotbar slot it moves.
        if resp.drag_started() {
            drag_start(&ctx, hud, profile, Slot::Hotbar(i), r);
        }
        // Shift-click clears the slot (Creative only); a plain click selects it.
        let shift_cleared = resp.clicked() && shift_clear(&ctx, hud, profile, Slot::Hotbar(i));
        if resp.clicked() && !shift_cleared {
            hud.selected = i;
            profile.hotbar.select(i);
        }
        // A click takes a stack from the cell, or places the stack in hand there (one item on a right click).
        if resp.clicked() && !shift_cleared {
            creative_click(&ctx, hud, profile, Slot::Hotbar(i), r, false);
        } else if resp.secondary_clicked() {
            creative_click(&ctx, hud, profile, Slot::Hotbar(i), r, true);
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
                show_tip(&ctx, st, at, None);
            }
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
fn held(ctx: &Context, p: &Painter, hud: &mut Hud) {
    // A stack taken by click from the grid follows the pointer until a slot takes it.
    if let (Some(stack), Some(at)) = (hud.creative_hand.as_ref(), pointer(ctx)) {
        let layer = egui::LayerId::new(egui::Order::Tooltip, Id::unique("creative_hand_ghost"));
        paint_held_stack(&p.clone().with_layer_id(layer), at, stack);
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
        pos2(o.x + PANEL_X, o.y + FOOT_Y + FOOT_H / 2.0),
        Align2::LEFT_CENTER,
        "Click an item to take a stack, right-click for one. Esc closes.",
        FontId::proportional(theme::MIN_TEXT),
        colour(theme::FAINT),
    );
    let r = Rect::from_min_size(
        pos2(o.x + PANEL_X + PANEL_W - PACK_TAB_W, o.y + FOOT_Y),
        vec2(PACK_TAB_W, FOOT_H),
    );
    let resp = ui.interact(r, Id::unique("creative_pack_tab"), Sense::click());
    if resp.clicked() {
        hud.show_pack(false);
    }
    let r = bevel_button(p, r, feel(ui, resp.id, &resp), false, theme::EMBER);
    // The bag icon sits left of the word, and the pair is centred on the button.
    let cx = r.center().x;
    icons::bag(p, pos2(cx - 22.0, r.center().y), 2.0);
    p.text(
        pos2(cx - 4.0, r.center().y),
        Align2::LEFT_CENTER,
        "Pack",
        FontId::proportional(theme::SIZE_CAPTION),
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

/// The code-drawn icon of a tab on a 16 by 16 grid, in `ink`. Each shape has a lit side and a shaded side, and the rim
/// is the darker outline from `pixel_icon`, so the icons read as one set in the Orvale look. No artwork is loaded.
fn draw_tab_icon(p: &Painter, at: egui::Pos2, tab: Option<Category>, ink: [u8; 3], px: f32) {
    let rim = dim(ink, 60);
    let shade = dim(ink, 28);
    let wood = [0x8A, 0x5A, 0x3C];
    let leaf = [0x9C, 0xC2, 0x7E];
    let disc =
        |x: f32, y: f32, cx: f32, cy: f32, r: f32| (x - cx).powi(2) + (y - cy).powi(2) <= r * r;
    let rect = |x: f32, y: f32, x0: f32, y0: f32, x1: f32, y1: f32| {
        (x0..x1).contains(&x) && (y0..y1).contains(&y)
    };
    // A thick line from a to b, `w` cells across.
    let seg = |x: f32, y: f32, ax: f32, ay: f32, bx: f32, by: f32, w: f32| {
        let (dx, dy) = (bx - ax, by - ay);
        let t = (((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
        (x - (ax + t * dx)).powi(2) + (y - (ay + t * dy)).powi(2) <= w * w
    };
    match tab {
        None => pixel_icon(
            p,
            at,
            ICON_N,
            px,
            |x, y| {
                rect(x, y, 1.5, 1.5, 7.5, 7.5)
                    || rect(x, y, 8.5, 1.5, 14.5, 7.5)
                    || rect(x, y, 1.5, 8.5, 7.5, 14.5)
                    || rect(x, y, 8.5, 8.5, 14.5, 14.5)
            },
            |x, y| match (x < 8.0, y < 8.0) {
                (true, true) | (false, true) => ink,
                (true, false) => shade,
                (false, false) => theme::GLOW,
            },
            rim,
        ),
        // A cube: a lit top face and two shaded sides.
        Some(Category::Blocks) => {
            let top = |x: f32, y: f32| (x - 8.0).abs() / 6.6 + (y - 4.6).abs() / 3.7 <= 1.0;
            pixel_icon(
                p,
                at,
                ICON_N,
                px,
                |x, y| top(x, y) || rect(x, y, 1.5, 7.5, 14.5, 14.5),
                |x, y| {
                    if top(x, y) {
                        theme::FIRST_LIGHT
                    } else if x < 8.0 {
                        ink
                    } else {
                        shade
                    }
                },
                rim,
            )
        }
        // A flower: four petals round a gold centre, on a stem with a leaf.
        Some(Category::Decor) => {
            let petal = |x: f32, y: f32| {
                disc(x, y, 5.5, 5.5, 2.5)
                    || disc(x, y, 10.5, 5.5, 2.5)
                    || disc(x, y, 5.5, 10.5, 2.5)
                    || disc(x, y, 10.5, 10.5, 2.5)
            };
            pixel_icon(
                p,
                at,
                ICON_N,
                px,
                |x, y| {
                    disc(x, y, 8.0, 8.0, 2.0)
                        || petal(x, y)
                        || rect(x, y, 7.5, 10.5, 8.5, 15.5)
                        || disc(x, y, 11.0, 13.0, 2.0)
                },
                |x, y| {
                    if disc(x, y, 8.0, 8.0, 2.0) {
                        theme::GLOW
                    } else if rect(x, y, 7.5, 10.5, 8.5, 15.5) || disc(x, y, 11.0, 13.0, 2.0) {
                        leaf
                    } else if disc(x, y, 10.5, 10.5, 2.5) {
                        shade
                    } else {
                        ink
                    }
                },
                rim,
            )
        }
        // A pickaxe: a steel head in an arc across the top left, and a wooden handle through its middle.
        Some(Category::Tools) => {
            let head = |x: f32, y: f32| {
                let d = ((x - 14.5).powi(2) + (y - 14.5).powi(2)).sqrt();
                (9.4..=10.8).contains(&d) && x < 13.0 && y < 13.0
            };
            let handle = |x: f32, y: f32| seg(x, y, 3.5, 12.5, 10.0, 6.0, 0.9);
            pixel_icon(
                p,
                at,
                ICON_N,
                px,
                |x, y| head(x, y) || handle(x, y),
                |x, y| {
                    if handle(x, y) {
                        wood
                    } else if x + y < 17.0 {
                        theme::STONE_LIGHT
                    } else {
                        ink
                    }
                },
                rim,
            )
        }
        // A shield with a gem in its face: the armour and the trinkets together.
        Some(Category::Equipment) => {
            let shield = |x: f32, y: f32| {
                if (2.0..8.6).contains(&y) {
                    (x - 8.0).abs() < 5.2
                } else {
                    (8.6..14.6).contains(&y) && (x - 8.0).abs() < 5.2 * (14.6 - y) / 6.0
                }
            };
            pixel_icon(
                p,
                at,
                ICON_N,
                px,
                shield,
                |x, y| {
                    if disc(x, y, 8.0, 6.0, 1.8) {
                        theme::GLOW
                    } else if x < 8.0 {
                        ink
                    } else {
                        shade
                    }
                },
                rim,
            )
        }
        // An apple with a leaf and a stalk, lit at the top left.
        Some(Category::Food) => {
            let body = |x: f32, y: f32| {
                disc(x, y, 6.0, 9.4, 3.8)
                    || disc(x, y, 10.0, 9.4, 3.8)
                    || disc(x, y, 8.0, 10.8, 3.4)
            };
            pixel_icon(
                p,
                at,
                ICON_N,
                px,
                |x, y| body(x, y) || rect(x, y, 7.5, 2.5, 8.5, 4.8) || disc(x, y, 11.0, 3.4, 1.8),
                |x, y| {
                    if disc(x, y, 4.6, 7.4, 1.2) {
                        theme::GLOW
                    } else if disc(x, y, 11.0, 3.4, 1.8) {
                        leaf
                    } else if rect(x, y, 7.5, 2.5, 8.5, 4.8) {
                        wood
                    } else if x >= 8.0 && y >= 9.0 {
                        shade
                    } else {
                        ink
                    }
                },
                rim,
            )
        }
        // Two stacked ingots, each with a lit top edge.
        Some(Category::Materials) => {
            let ingot = |x: f32, y: f32| {
                rect(x, y, 4.5, 3.5, 11.5, 8.0) || rect(x, y, 1.5, 8.5, 14.5, 13.5)
            };
            pixel_icon(
                p,
                at,
                ICON_N,
                px,
                ingot,
                |_x, y| {
                    if (3.5..4.7).contains(&y) || (8.5..9.7).contains(&y) {
                        theme::FIRST_LIGHT
                    } else if y >= 12.0 {
                        shade
                    } else {
                        ink
                    }
                },
                rim,
            )
        }
        // A four-point star with a bright core.
        Some(Category::Special) => {
            let star = |x: f32, y: f32| {
                let (dx, dy) = ((x - 8.0).abs(), (y - 8.0).abs());
                dx.powf(2.0 / 3.0) + dy.powf(2.0 / 3.0) <= 6.5_f32.powf(2.0 / 3.0)
            };
            pixel_icon(
                p,
                at,
                ICON_N,
                px,
                star,
                |x, y| {
                    if disc(x, y, 8.0, 8.0, 1.6) {
                        theme::GLOW
                    } else {
                        theme::EMBER
                    }
                },
                rim,
            )
        }
    }
}

/// The creative tab strip in the Pack's gear face: nine small tabs in `rect`. A click opens the creative window on that
/// tab, with the same turn as a tab in the window itself.
pub fn strip(ctx: &Context, rect: Rect, hud: &mut Hud, _profile: &mut Profile) {
    let n = TABS.len() as f32;
    let gap = 4.0;
    let tile = (rect.width() - gap * (n - 1.0)) / n;
    egui::Area::new(Id::unique("creative_strip"))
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
                let resp = ui.interact(r, Id::unique(("creative_strip_tab", i)), Sense::click());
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
                draw_tab_icon(&p, r.center(), *tab, tab_ink(*tab), STRIP_ICON_PX);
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
