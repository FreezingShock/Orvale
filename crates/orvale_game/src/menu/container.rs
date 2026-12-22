//! Block menus for the chest and the furnace. A right-click on the block opens the Pack on this face, in the well the
//! creative grid and the anvil use (`terrane_app::hud::Face::Station`), so the bag and hotbar below never move.
//!
//! The slots, filters and shift-click rules are `orvale_core::containers`; this file only draws them. A click on a slot
//! takes its stack into the bag. Putting things in is the bag's shift-click (`terrane_app::hud::shift_click`), which
//! sends a material to the first slot of this block that accepts it, so a furnace sorts ore and fuel by itself.
//! The furnace shows its fire (fuel left in the burning item) and the smelt's progress as a flame and an arrow.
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
use terrane_app::menu::{look, plate};

const GAP: f32 = 6.0;
const PAD: f32 = 12.0;
const MAX_SLOT: f32 = 54.0;
/// The furnace's slots sit on a grid of this pitch, wider than the slots so the flame and the arrow fit between them.
const FURNACE_PITCH: (f32, f32) = (110.0, 35.0);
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
                Kind::Barrel => "Barrel",
                Kind::Furnace => "Smelting",
                Kind::Smoker => "Smoking",
            };
            section_title(&p, inner.min, inner.width(), heading, a);
            let body_rect = Rect::from_min_max(
                pos2(inner.left(), inner.top() + SECTION_TITLE_H + 10.0),
                inner.max,
            );
            let taken = match container.kind {
                Kind::Chest | Kind::Barrel => {
                    chest(ui, &p, body_rect, &container, profile, hud, a, frame.live)
                }
                Kind::Furnace | Kind::Smoker => {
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
        .min((room.height() - 2.0 * GAP) / 3.0)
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
                    theme::FAINT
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
    // The fire: a pixel flame between input and fuel that burns down as the burning item is used.
    let fire_frac = if state.burn_total > 0 {
        state.burn_left as f32 / state.burn_total as f32
    } else {
        0.0
    };
    let hearth = pos2(input.center().x, (input.bottom() + fuel.top()) / 2.0);
    flame(p, hearth, fire_frac, a);
    // The arrow: from the input's column to the output, filling with gold as the smelt goes on.
    let ticks = match c.slots[0].as_ref() {
        Some(Stack::Material { key, .. }) => smelting::smelt_for(key).map(|s| s.ticks),
        _ => None,
    };
    let frac = ticks.map_or(0.0, |t| (state.progress as f32 / t as f32).min(1.0));
    let lane = (input.right() + 26.0, output.left() - 26.0);
    progress_arrow(p, lane, output.center().y, frac, a);
    // Status under the grid: what is happening, in plain words.
    let line = if state.burn_left > 0 {
        format!(
            "Burning: {:.0} s of fuel left.",
            state.burn_left as f32 / TPS
        )
    } else if let Some(t) = ticks {
        format!("Out of fuel. Each item takes {:.0} s.", t as f32 / TPS)
    } else {
        "Add something to smelt, then fuel.".to_string()
    };
    plate::text(
        p,
        pos2((lane.0 + lane.1) / 2.0, fuel.center().y),
        Align2::CENTER_CENTER,
        &line,
        body(15.0),
        theme::FAINT,
        a,
    );
    taken
}

/// The furnace's fire, `X` a lit cell.
const FLAME: [&str; 10] = [
    "....X....",
    "...XX....",
    "...XXX.X.",
    ".X.XXXXX.",
    ".XXXXXXX.",
    "XXXX.XXXX",
    "XXX..XXXX",
    "XXX...XXX",
    ".XX...XX.",
    "..XX.XX..",
];
const FLAME_PX: f32 = 2.0;

/// A pixel flame centred on `at`. The lowest `frac` of it is lit, gold at the foot and paler at the top; the rest is
/// an unlit outline of itself, so an empty hearth still reads as a hearth.
fn flame(p: &Painter, at: egui::Pos2, frac: f32, a: f32) {
    let rows = FLAME.len();
    let size = vec2(FLAME[0].len() as f32, rows as f32) * FLAME_PX;
    let origin = (at - size * 0.5).round();
    let lit_rows = (frac.clamp(0.0, 1.0) * rows as f32).ceil() as usize;
    for (y, row) in FLAME.iter().enumerate() {
        let ink = if rows - y <= lit_rows {
            look::mix(
                theme::GLOW,
                theme::EMBER_PRESSED,
                y as f32 / (rows - 1) as f32,
            )
        } else {
            plate::col(theme::STROKE, 0.45)
        };
        for (x, _) in row.bytes().enumerate().filter(|(_, c)| *c == b'X') {
            let cell = Rect::from_min_size(
                origin + vec2(x as f32, y as f32) * FLAME_PX,
                vec2(FLAME_PX, FLAME_PX),
            );
            p.rect_filled(cell, 0.0, ink.gamma_multiply(a));
        }
    }
}

/// One cell of the progress arrow, the height of its head in cells, and its shaft's half height.
const ARROW_PX: f32 = 3.0;
const ARROW_ROWS: i32 = 9;
const SHAFT_HALF: i32 = 1;

/// A pixel arrow along `lane` (its left and right ends) at height `y`: a hard shadow, a dark body, and `frac` of its
/// length filled with gold, with a lit top edge like the crafting arrow's.
fn progress_arrow(p: &Painter, lane: (f32, f32), y: f32, frac: f32, a: f32) {
    let cols = ((lane.1 - lane.0) / ARROW_PX).floor() as i32;
    let mid = ARROW_ROWS / 2;
    let head = mid + 1;
    let top = (y - ARROW_ROWS as f32 * ARROW_PX / 2.0).round();
    let left = lane.0.round();
    // Each row of the arrow is one run of cells: where it starts and ends.
    let run = |r: i32| {
        let off = (r - mid).abs();
        let start = if off <= SHAFT_HALF { 0 } else { cols - head };
        (start, cols - off)
    };
    let bar = |r: i32, (from, to): (i32, i32), h: f32, shift: f32, ink: egui::Color32| {
        if to > from {
            p.rect_filled(
                Rect::from_min_max(
                    pos2(left + from as f32 * ARROW_PX, top + r as f32 * ARROW_PX),
                    pos2(left + to as f32 * ARROW_PX, top + r as f32 * ARROW_PX + h),
                )
                .translate(vec2(shift, shift)),
                0.0,
                ink.gamma_multiply(a),
            );
        }
    };
    let full = (frac.clamp(0.0, 1.0) * cols as f32).round() as i32;
    for r in 0..ARROW_ROWS {
        bar(r, run(r), ARROW_PX, ARROW_PX, plate::col(theme::NIGHT, 1.0));
    }
    for r in 0..ARROW_ROWS {
        let (from, to) = run(r);
        bar(r, (from, to), ARROW_PX, 0.0, plate::col(theme::RULE, 1.0));
        bar(
            r,
            (from, to.min(full)),
            ARROW_PX,
            0.0,
            plate::col(theme::EMBER, 1.0),
        );
        if r == mid - SHAFT_HALF {
            bar(
                r,
                (from, to.min(full)),
                1.0,
                0.0,
                plate::col(theme::FIRST_LIGHT, 1.0),
            );
        }
    }
}
