//! The creative menu (drawn by the game): the Pack's face in Creative mode (E). Every item in the registry, ordered by id, under a row of
//! category tabs, with a search box. A click puts a full stack in the bag. The Pack tab at the bottom opens the survival
//! gear and crafting face. The window is laid out like the book face: one glass sheet, bevelled slots, gold accents.
use egui::{pos2, vec2, Context, FontId, Id, Painter, Rect, Sense, Stroke, TextEdit, Ui};
use orvale_core::gameplay::creative::{self, Category};
use orvale_core::gameplay::inventory::{Stack, HOTBAR_SIZE};
use orvale_core::gameplay::profile::Profile;
use orvale_core::theme;
use terrane_app::hud::{colour, paint_slot, Hud};
use terrane_app::menu::liquid;

const SLOT: f32 = 50.0;
const GAP: f32 = 6.0;
const COLS: usize = 9;
const ROWS: usize = 5;
const MARGIN: f32 = 24.0;
const SCROLL_W: f32 = 8.0;
/// The most of a block or material one click takes (the bag's stack size).
const CLICK_STACK: u32 = 64;
const TAB_ROW_Y: f32 = 16.0;
const SEARCH_Y: f32 = TAB_ROW_Y + SLOT + 14.0;
const SEARCH_H: f32 = 32.0;
const TITLE_Y: f32 = SEARCH_Y + SEARCH_H + 10.0;
const GRID_Y: f32 = TITLE_Y + 30.0;
const GRID_H: f32 = ROWS as f32 * SLOT + (ROWS as f32 - 1.0) * GAP;
const HOT_Y: f32 = GRID_Y + GRID_H + 16.0;
const FOOT_Y: f32 = HOT_Y + SLOT + 14.0;
const FOOT_H: f32 = 36.0;
const PACK_TAB_W: f32 = 110.0;
const H: f32 = FOOT_Y + FOOT_H + 18.0;

/// The inner width of the grid: nine slots and their gaps.
const GRID_W: f32 = COLS as f32 * SLOT + (COLS as f32 - 1.0) * GAP;
/// The whole window's width: the grid, a gap and the scrollbar, inside the margins.
const W: f32 = MARGIN + GRID_W + 12.0 + SCROLL_W + MARGIN;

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

/// The colour a tab's swatch takes. Each category has one muted hue from the theme, so the row reads at a glance.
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

/// Where the window sits: centred, below the time chip, and as tall as its content.
pub fn rect(screen: Rect) -> Rect {
    let x = screen.center().x - W / 2.0;
    let top = screen.top() + terrane_app::hud::pack::TOP_CLEAR;
    Rect::from_min_size(pos2(x, top), vec2(W, H))
}

/// Draws the creative window in its place. `open` is the Pack's open motion (0 shut to 1 open), used as its alpha.
pub fn show(ctx: &Context, hud: &mut Hud, profile: &mut Profile, open: f32) {
    let screen = ctx.screen_rect();
    let r = rect(screen);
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
                terrane_app::hud::pack::panel(&p, r.min, W, H);
            }
            tabs(ui, &p, r.min, hud);
            search(ui, r.min, hud);
            title(&p, r.min, hud);
            grid(ui, &p, r.min, hud, profile);
            hotbar(ui, &p, r.min, hud, profile);
            footer(ui, &p, r.min, hud);
            held(ui.ctx(), &p, hud);
        });
}

/// The category tabs along the top: nine slots, the selected one lit in ember.
fn tabs(ui: &mut Ui, p: &Painter, o: egui::Pos2, hud: &mut Hud) {
    for (i, tab) in TABS.iter().enumerate() {
        let x = o.x + MARGIN + i as f32 * (SLOT + GAP);
        let r = Rect::from_min_size(pos2(x, o.y + TAB_ROW_Y), vec2(SLOT, SLOT));
        let resp = ui.interact(r, Id::new(("creative_tab", i)), Sense::click());
        if resp.clicked() {
            hud.creative_tab = i;
            hud.creative_scroll = 0;
        }
        let selected = hud.creative_tab == i;
        let empty = creative::shown(*tab, "").is_empty();
        let fill = if resp.hovered() {
            theme::PANEL_HI
        } else {
            theme::PANEL
        };
        let edge = if selected {
            theme::EMBER
        } else {
            theme::STROKE
        };
        p.rect_filled(r, 0.0, colour(fill));
        p.rect_stroke(
            r,
            0.0,
            Stroke::new(1.0_f32, colour(edge)),
            egui::StrokeKind::Inside,
        );
        // The swatch: a small square in the category's hue, dimmed when the category has nothing in it yet.
        let swatch_alpha = if empty { 0.35 } else { 1.0 };
        let sw = Rect::from_center_size(r.center() - vec2(0.0, 6.0), vec2(16.0, 16.0));
        p.rect_filled(
            sw,
            0.0,
            colour(tab_colour(*tab)).gamma_multiply(swatch_alpha),
        );
        p.text(
            r.center() + vec2(0.0, 13.0),
            egui::Align2::CENTER_CENTER,
            tab_label(*tab),
            FontId::proportional(11.0),
            colour(if selected { theme::GLOW } else { theme::FAINT }),
        );
    }
}

/// The search box under the tabs. Typing goes to it while it has focus (the key guard in the input path lets
/// letters through to it while the creative window is open).
fn search(ui: &mut Ui, o: egui::Pos2, hud: &mut Hud) {
    let r = Rect::from_min_size(
        pos2(o.x + MARGIN, o.y + SEARCH_Y),
        vec2(W - 2.0 * MARGIN, SEARCH_H),
    );
    let before = hud.creative_search.clone();
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r));
    let edit = TextEdit::singleline(&mut hud.creative_search)
        .hint_text("Search items")
        .font(FontId::proportional(15.0))
        .text_color(colour(theme::CREAM))
        .frame(false)
        .margin(egui::Margin::symmetric(10, 6))
        .desired_width(r.width());
    let response = child.add_sized(r.size(), edit);
    let p = ui.painter();
    p.rect_filled(r, 0.0, colour(theme::SHADE));
    let edge = if response.has_focus() {
        theme::EMBER
    } else {
        theme::RULE
    };
    p.rect_stroke(
        r,
        0.0,
        Stroke::new(1.0_f32, colour(edge)),
        egui::StrokeKind::Inside,
    );
    if hud.creative_search != before {
        hud.creative_scroll = 0;
    }
}

/// The category name and the count under the search box.
fn title(p: &Painter, o: egui::Pos2, hud: &Hud) {
    let tab = TABS[hud.creative_tab.min(TABS.len() - 1)];
    let n = creative::shown(tab, &hud.creative_search).len();
    let at = pos2(o.x + MARGIN, o.y + TITLE_Y);
    p.text(
        at,
        egui::Align2::LEFT_TOP,
        tab.map_or("All items", Category::label),
        FontId::proportional(20.0),
        colour(theme::CREAM),
    );
    p.text(
        pos2(o.x + W - MARGIN, o.y + TITLE_Y + 4.0),
        egui::Align2::RIGHT_TOP,
        format!("{n} items, ordered by id"),
        FontId::proportional(13.0),
        colour(theme::FAINT),
    );
}

/// The item grid: nine columns, five rows at a time, scrolled by the wheel over it. Each slot is the item's model and
/// a click puts a stack of it in the bag. An empty category says so instead of showing nothing.
fn grid(ui: &mut Ui, p: &Painter, o: egui::Pos2, hud: &mut Hud, profile: &mut Profile) {
    let tab = TABS[hud.creative_tab.min(TABS.len() - 1)];
    let items = creative::shown(tab, &hud.creative_search);
    let well = Rect::from_min_size(pos2(o.x + MARGIN, o.y + GRID_Y), vec2(GRID_W, GRID_H));
    let whole = Rect::from_min_size(
        pos2(o.x + MARGIN, o.y + GRID_Y),
        vec2(W - 2.0 * MARGIN, GRID_H),
    );
    let rows = items.len().div_ceil(COLS);
    let max_scroll = rows.saturating_sub(ROWS);

    let hovering = ui.rect_contains_pointer(whole);
    if hovering {
        let dy = ui.ctx().input(|i| i.smooth_scroll_delta.y);
        if dy < -1.0 {
            hud.creative_scroll = (hud.creative_scroll + 1).min(max_scroll);
        } else if dy > 1.0 {
            hud.creative_scroll = hud.creative_scroll.saturating_sub(1);
        }
    }
    hud.creative_scroll = hud.creative_scroll.min(max_scroll);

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
            egui::Align2::CENTER_CENTER,
            label,
            FontId::proportional(15.0),
            colour(theme::FAINT),
        );
        return;
    }

    let first = hud.creative_scroll * COLS;
    for (vis, item) in items.iter().enumerate().skip(first).take(ROWS * COLS) {
        let (row, col) = ((vis - first) / COLS, (vis - first) % COLS);
        let r = Rect::from_min_size(
            well.min + vec2(col as f32 * (SLOT + GAP), row as f32 * (SLOT + GAP)),
            vec2(SLOT, SLOT),
        );
        let resp = ui.interact(r, Id::new(("creative_item", vis)), Sense::click_and_drag());
        let stack: Option<Stack> = creative::stack_for(&item.id, CLICK_STACK);
        paint_slot(p, r, stack.as_ref(), false, None, resp.hovered());
        if resp.drag_started() {
            // A drag holds one stack under the pointer; dropping it on an empty hotbar slot puts it there.
            hud.creative_held = creative::stack_for(&item.id, CLICK_STACK);
        } else if resp.clicked() {
            if let Some(stack) = creative::stack_for(&item.id, CLICK_STACK) {
                // A full bag refuses the stack and nothing changes.
                let _ = profile.inventory.add_stack(stack);
            }
        }
        resp.on_hover_text(format!("{}\n{}", item.name, item.id));
    }

    // The scrollbar: a thumb sized by how much of the list shows, moved by the scroll offset.
    if rows > ROWS {
        let track = Rect::from_min_size(
            pos2(whole.right() - SCROLL_W - 4.0, whole.top() + 4.0),
            vec2(SCROLL_W, whole.height() - 8.0),
        );
        p.rect_filled(track, 0.0, colour(theme::SHADE));
        let thumb_h = (track.height() * ROWS as f32 / rows as f32).max(20.0);
        let travel = track.height() - thumb_h;
        let t = if max_scroll == 0 {
            0.0
        } else {
            hud.creative_scroll as f32 / max_scroll as f32
        };
        let thumb = Rect::from_min_size(
            pos2(track.left(), track.top() + travel * t),
            vec2(SCROLL_W, thumb_h),
        );
        p.rect_filled(thumb, 0.0, colour(theme::STROKE));
    }
}

/// The hotbar row: the bag's first nine slots, the selected one lit. A click selects it.
fn hotbar(ui: &mut Ui, p: &Painter, o: egui::Pos2, hud: &mut Hud, profile: &mut Profile) {
    for i in 0..HOTBAR_SIZE {
        let r = Rect::from_min_size(
            pos2(o.x + MARGIN + i as f32 * (SLOT + GAP), o.y + HOT_Y),
            vec2(SLOT, SLOT),
        );
        let resp = ui.interact(r, Id::new(("creative_hot", i)), Sense::click());
        if resp.clicked() {
            hud.selected = i;
            profile.hotbar.select(i);
        }
        // A release over an empty hotbar slot drops the held stack there. A release over a full slot does nothing.
        let released = ui.ctx().input(|input| input.pointer.any_released());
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
    }
}

/// The stack held under the pointer while a drag from the grid is in flight, drawn as a ghost. A release anywhere
/// that is not an empty hotbar slot drops it.
fn held(ctx: &Context, p: &Painter, hud: &mut Hud) {
    let released = ctx.input(|i| i.pointer.any_released());
    if released {
        hud.creative_held = None;
        return;
    }
    let (Some(stack), Some(at)) = (
        hud.creative_held.as_ref(),
        ctx.input(|i| i.pointer.latest_pos()),
    ) else {
        return;
    };
    let r = Rect::from_center_size(at, vec2(SLOT, SLOT));
    paint_slot(
        &p.clone().with_layer_id(egui::LayerId::new(
            egui::Order::Tooltip,
            Id::new("creative_ghost"),
        )),
        r,
        Some(stack),
        false,
        None,
        false,
    );
}

/// The footer: the hint on the left and the Pack tab on the right, which opens the survival gear and crafting face.
fn footer(ui: &mut Ui, p: &Painter, o: egui::Pos2, hud: &mut Hud) {
    p.text(
        pos2(o.x + MARGIN, o.y + FOOT_Y + FOOT_H / 2.0),
        egui::Align2::LEFT_CENTER,
        "Click an item to take a stack. Esc closes.",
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
    p.rect_filled(r, 0.0, colour(fill));
    p.rect_stroke(
        r,
        0.0,
        Stroke::new(1.0_f32, colour(theme::EMBER)),
        egui::StrokeKind::Inside,
    );
    p.text(
        r.center(),
        egui::Align2::CENTER_CENTER,
        "Pack",
        FontId::proportional(15.0),
        colour(theme::GLOW),
    );
}
