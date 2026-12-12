//! Block menus for the chest and the furnace. A right-click on the block opens the Pack on this face, in the well the
//! creative grid and the anvil use (`terrane_app::hud::Face::Station`), so the bag and hotbar below never move.
//!
//! The slots, filters and shift-click rules are `orvale_core::containers`; this file only draws them. A click on a slot
//! takes its stack into the bag. Putting things in is the bag's shift-click (`terrane_app::hud::shift_click`), which
//! sends a material to the first slot of this block that accepts it, so a furnace sorts ore and fuel by itself.
//! The furnace shows its fire (fuel left in the burning item) and the smelt's progress as two bars.
use egui::{pos2, vec2, Align2, Context, Id, Painter, Rect, Sense, Ui};
use orvale_core::containers::{Container, Filter, Kind};
use orvale_core::gameplay::inventory::Stack;
use orvale_core::gameplay::profile::Profile;
use orvale_core::gameplay::smelting;
use orvale_core::sound::Event;
use orvale_core::theme;
use terrane_app::game::BookFrame;
use terrane_app::hud::pack::{section_title, SECTION_TITLE_H};
use terrane_app::hud::{body, paint_slot, show_tip, Hud};
use terrane_app::menu::plate;

const GAP: f32 = 6.0;
const PAD: f32 = 12.0;
const MAX_SLOT: f32 = 54.0;
/// The furnace's slots sit on a grid of this pitch, wider than the slots so the bars fit between them.
const FURNACE_PITCH: (f32, f32) = (110.0, 35.0);
const BAR_H: f32 = 8.0;
/// Ticks a second, to turn the furnace's ticks into seconds for the text.
const TPS: f32 = orvale_core::containers::furnace::TICKS_PER_SECOND;

/// Draws the chest or furnace the Pack is open on into the well. Takes clicks only while `frame.live`.
pub fn show(ctx: &Context, frame: BookFrame, hud: &mut Hud, profile: &mut Profile) {
    let Some(at) = hud.container_at else {
        return;
    };
    // The block may be gone (broken while the menu was open): nothing to draw.
    let Some(container) = hud.containers.get(&at).cloned() else {
        return;
    };
    let r = frame.rect;
    egui::Area::new(Id::unique("hud_creative"))
        .fixed_pos(r.min)
        .order(egui::Order::Middle)
        .fade_in(false)
        .show(ctx, |ui| {
            ui.set_clip_rect(frame.clip.intersect(ui.clip_rect()));
            ui.set_min_size(r.size());
            let p = ui.painter().clone();
            let a = frame.alpha.clamp(0.0, 1.0);
            let inner = r.shrink(PAD);
            let heading = match container.kind {
                Kind::Chest => "Storage",
                Kind::Furnace => "Smelting",
            };
            section_title(&p, inner.min, inner.width(), heading, a);
            let body_rect = Rect::from_min_max(
                pos2(inner.left(), inner.top() + SECTION_TITLE_H + 10.0),
                inner.max,
            );
            let taken = match container.kind {
                Kind::Chest => chest(ui, &p, body_rect, &container, profile, hud, a, frame.live),
                Kind::Furnace => {
                    furnace(ui, &p, body_rect, &container, profile, hud, a, frame.live)
                }
            };
            if let Some(slot) = taken {
                let moved = hud
                    .containers
                    .get_mut(&at)
                    .map_or(0, |c| c.shift_to_bag(slot, &mut profile.inventory));
                if moved > 0 {
                    hud.cues.push(Event::SlotClick);
                }
            }
            plate::text(
                &p,
                pos2(inner.center().x, inner.bottom() - 2.0),
                Align2::CENTER_BOTTOM,
                "Click a slot to take it. Shift-click an item in your bag to put it in.",
                body(14.0),
                theme::STONE,
                a,
            );
        });
}

/// One container slot: a click takes it. Returns whether it was clicked, and shows the tooltip while hovered.
fn slot_cell(
    ui: &mut Ui,
    p: &Painter,
    rect: Rect,
    index: usize,
    stack: Option<&Stack>,
    profile: &Profile,
    a: f32,
    live: bool,
) -> bool {
    let resp = ui.interact(
        rect,
        Id::unique(("container_slot", index)),
        if live { Sense::click() } else { Sense::hover() },
    );
    let mut sp = p.clone();
    sp.multiply_opacity(a);
    paint_slot(&sp, rect, stack, false, None, resp.hovered() && live);
    if let (true, Some(stack), Some(at)) = (
        resp.hovered(),
        stack,
        ui.ctx().input(|i| i.pointer.hover_pos()),
    ) {
        show_tip(ui.ctx(), stack, at, Some(profile));
    }
    resp.clicked() && stack.is_some()
}

/// The chest: 27 slots on a nine by three grid, centred in the room.
#[allow(clippy::too_many_arguments)]
fn chest(
    ui: &mut Ui,
    p: &Painter,
    room: Rect,
    c: &Container,
    profile: &Profile,
    hud: &mut Hud,
    a: f32,
    live: bool,
) -> Option<usize> {
    let _ = hud;
    let slot = MAX_SLOT
        .min((room.width() - 8.0 * GAP) / 9.0)
        .min((room.height() - 28.0 - 2.0 * GAP) / 3.0)
        .max(30.0);
    let w = 9.0 * slot + 8.0 * GAP;
    let x0 = room.center().x - w / 2.0;
    let y0 = room.top() + 4.0;
    let mut taken = None;
    for (i, def) in c.layout().slots.iter().enumerate() {
        let (col, row) = (def.at.0 as f32, def.at.1 as f32);
        let rect = Rect::from_min_size(
            pos2(x0 + col * (slot + GAP), y0 + row * (slot + GAP)),
            vec2(slot, slot),
        );
        if slot_cell(ui, p, rect, i, c.slots[i].as_ref(), profile, a, live) {
            taken = Some(i);
        }
    }
    // How full it is, on the title's row.
    let used = c.slots.iter().filter(|s| s.is_some()).count();
    plate::text(
        p,
        pos2(room.right(), room.top() - SECTION_TITLE_H - 8.0),
        Align2::RIGHT_TOP,
        &format!("{used} of {} slots in use", c.slots.len()),
        body(14.0),
        theme::FAINT,
        a * 0.9,
    );
    taken
}

/// The furnace: input above the fuel, the fire between them, the arrow of progress to the output.
#[allow(clippy::too_many_arguments)]
fn furnace(
    ui: &mut Ui,
    p: &Painter,
    room: Rect,
    c: &Container,
    profile: &Profile,
    hud: &mut Hud,
    a: f32,
    live: bool,
) -> Option<usize> {
    let _ = hud;
    // Compact: the well is short, so the grid's rows sit closer than a slot and the labels go beside the slots.
    let slot = 44.0;
    let width = FURNACE_PITCH.0 * 3.0 + slot;
    let x0 = room.center().x - width / 2.0;
    let y0 = room.top() + 18.0;
    let cell = |at: (u8, u8)| {
        Rect::from_min_size(
            pos2(
                x0 + at.0 as f32 * FURNACE_PITCH.0,
                y0 + at.1 as f32 * FURNACE_PITCH.1,
            ),
            vec2(slot, slot),
        )
    };
    let state = c.smelting.unwrap_or_default();
    let mut taken = None;
    for (i, def) in c.layout().slots.iter().enumerate() {
        let rect = cell(def.at);
        // The label sits above its slot.
        if !def.label.is_empty() {
            let beside = def.at.0 == 0;
            plate::text(
                p,
                if beside {
                    pos2(rect.left() - 10.0, rect.center().y)
                } else {
                    pos2(rect.center().x, rect.top() - 4.0)
                },
                if beside {
                    Align2::RIGHT_CENTER
                } else {
                    Align2::CENTER_BOTTOM
                },
                def.label,
                body(13.0),
                if def.filter == Filter::TakeOnly {
                    theme::GLOW
                } else {
                    theme::STONE
                },
                a,
            );
        }
        if slot_cell(ui, p, rect, i, c.slots[i].as_ref(), profile, a, live) {
            taken = Some(i);
        }
    }
    let input = cell((0, 0));
    let fuel = cell((0, 2));
    let output = cell((3, 1));
    // The fire: a vertical bar between input and fuel that drains as the burning item is used.
    let fire_frac = if state.burn_total > 0 {
        state.burn_left as f32 / state.burn_total as f32
    } else {
        0.0
    };
    let bar = Rect::from_center_size(
        pos2(input.center().x, (input.bottom() + fuel.top()) / 2.0),
        vec2(slot, BAR_H),
    );
    bar_fill(p, bar, fire_frac, theme::EMBER, a);
    // The arrow: a bar from the input's column to the output, filled by the smelt's progress.
    let ticks = match c.slots[0].as_ref() {
        Some(Stack::Material { key, .. }) => smelting::smelt_for(key).map(|s| s.ticks),
        _ => None,
    };
    let frac = ticks.map_or(0.0, |t| (state.progress as f32 / t as f32).min(1.0));
    let arrow = Rect::from_min_max(
        pos2(input.right() + 14.0, output.center().y - BAR_H / 2.0),
        pos2(output.left() - 14.0, output.center().y + BAR_H / 2.0),
    );
    bar_fill(p, arrow, frac, theme::GLOW, a);
    // Status under the grid: what is happening, in plain words.
    let line = if state.burn_left > 0 {
        format!(
            "Burning: {:.0} s of fuel left.",
            state.burn_left as f32 / TPS
        )
    } else if let Some(t) = ticks {
        format!("Out of fuel. Each item takes {:.0} s.", t as f32 / TPS)
    } else {
        "Put something to smelt in the top slot, and fuel below it.".to_string()
    };
    plate::text(
        p,
        pos2(input.right() + 18.0, fuel.center().y),
        Align2::LEFT_CENTER,
        &line,
        body(15.0),
        theme::FAINT,
        a,
    );
    taken
}

/// A bar well with a fill from the left.
fn bar_fill(p: &Painter, r: Rect, frac: f32, rgb: theme::Rgb, a: f32) {
    p.rect_filled(r, 2.0, plate::col(theme::SHADE, a));
    let fill = Rect::from_min_max(
        r.min,
        pos2(r.left() + r.width() * frac.clamp(0.0, 1.0), r.max.y),
    );
    if frac > 0.0 {
        p.rect_filled(fill, 2.0, plate::col(rgb, a));
    }
    p.rect_stroke(
        r,
        2.0,
        egui::Stroke::new(1.0, plate::col(theme::RULE, a)),
        egui::StrokeKind::Inside,
    );
}
