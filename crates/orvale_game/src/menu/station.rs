//! Block menus: the anvil and the enchanting table. A right-click on the block opens the Pack on this face, in the same
//! well the creative grid uses (`terrane_app::hud::Face::Station`), so the sheet morphs to it as it does between the
//! other faces and the bag and hotbar below never move. The crafting table has no face here: it turns the Hearthbook to
//! its Workbench page (`Hud::use_block`).
//!
//! Both menus work on one piece of gear taken from the bag: a grid of the gear the bag holds sits on the left, and the
//! piece picked shows on the right with what the block can do to it. The rules are `orvale_core::gameplay::station`;
//! this file only draws them and passes the player's clicks on. The enchanting table lists what
//! `station::enchant_offers` returns and shows an empty state until the enchants rules fill it.
use egui::{pos2, vec2, Align2, Context, Id, Painter, Rect, Sense, Stroke, Ui};
use orvale_core::gameplay::data;
use orvale_core::gameplay::inventory::Stack;
use orvale_core::gameplay::profile::Profile;
use orvale_core::gameplay::rng::Rng;
use orvale_core::gameplay::station::{self, AnvilError, Station};
use orvale_core::sound::Event;
use orvale_core::theme;
use terrane_app::game::BookFrame;
use terrane_app::hud::pack::{section_title, SECTION_TITLE_H};
use terrane_app::hud::{body, colour, display, paint_slot, show_tip, Hud};
use terrane_app::menu::plate;

const SLOT: f32 = 50.0;
const GAP: f32 = 6.0;
/// The face's inner margin, as the creative face has it.
const PAD: f32 = 12.0;
/// The gear grid's columns, and the room between it and the action column.
const COLS: usize = 5;
const COLUMN_GAP: f32 = 24.0;
const BUTTON_H: f32 = 38.0;
/// The cost row's slots.
const MINI: f32 = 38.0;
const BUTTON_CUT: f32 = 5.0;
const GREEN: [u8; 3] = [0x7B, 0xD3, 0x88];
const RED: [u8; 3] = [0xD9, 0x5F, 0x4F];
/// How long a note stays up, in seconds.
const NOTE_SECS: f32 = 6.0;

/// The width of the gear grid.
const GRID_W: f32 = COLS as f32 * SLOT + (COLS as f32 - 1.0) * GAP;

/// Draws the block menu into the well. `frame.rect` is the face at full size, clipped to `frame.clip` while the well
/// grows; it takes clicks only while `frame.live`.
pub fn show(ctx: &Context, frame: BookFrame, hud: &mut Hud, profile: &mut Profile) {
    let Some(station) = hud.station else {
        return;
    };
    // The piece picked may have left the bag (thrown, equipped, reforged away): the pick lapses.
    if let Some(slot) = hud.station_slot {
        if station::gear_in(&profile.inventory, slot).is_none() {
            hud.station_slot = None;
        }
    }
    if hud.station_slot.is_none()
        || hud
            .station_other
            .is_some_and(|s| station::gear_in(&profile.inventory, s).is_none())
    {
        hud.station_other = None;
    }
    let dt = ctx.input(|i| i.stable_dt).min(0.1);
    if let Some((_, _, t)) = hud.station_note.as_mut() {
        *t += dt;
    }
    if hud.station_note.as_ref().is_some_and(|n| n.2 > NOTE_SECS) {
        hud.station_note = None;
    }
    let r = frame.rect;
    // The same layer id the creative face uses, so the Pack's raise-to-top keeps this face above the sheet.
    egui::Area::new(Id::unique("hud_creative"))
        .fixed_pos(r.min)
        .order(egui::Order::Middle)
        .fade_in(false)
        .show(ctx, |ui| {
            ui.set_clip_rect(frame.clip.intersect(ui.clip_rect()));
            ui.set_min_size(r.size());
            let p = ui.painter().clone();
            let a = frame.alpha.clamp(0.0, 1.0);
            gear_grid(ui, &p, r, hud, profile, a, frame.live);
            let x = r.left() + PAD + GRID_W + COLUMN_GAP;
            let col = Rect::from_min_max(
                pos2(x, r.top() + PAD),
                pos2(r.right() - PAD, r.bottom() - PAD),
            );
            match station {
                Station::Anvil => anvil(ui, &p, col, hud, profile, a, frame.live),
                Station::EnchantingTable => table(ui, &p, col, hud, profile, a, frame.live),
                Station::CraftingTable => {}
            }
        });
}

/// The gear in the bag, as a grid of slots: a click picks one.
fn gear_grid(
    ui: &mut Ui,
    p: &Painter,
    r: Rect,
    hud: &mut Hud,
    profile: &Profile,
    a: f32,
    live: bool,
) {
    let top = r.top() + PAD;
    section_title(p, pos2(r.left() + PAD, top), GRID_W, "Your gear", a);
    let y0 = top + SECTION_TITLE_H + 6.0;
    let rows = (((r.bottom() - PAD - y0 + GAP) / (SLOT + GAP)).floor() as usize).max(1);
    let gear = station::gear_slots(&profile.inventory);
    if gear.is_empty() {
        plate::text(
            p,
            pos2(r.left() + PAD, y0 + 6.0),
            Align2::LEFT_TOP,
            "No gear in your bag.",
            body(16.0),
            theme::FAINT,
            a,
        );
        plate::text(
            p,
            pos2(r.left() + PAD, y0 + 30.0),
            Align2::LEFT_TOP,
            "Carry a tool or a piece of armour here.",
            body(14.0),
            theme::STONE,
            a * 0.9,
        );
        return;
    }
    let pointer = ui.ctx().input(|i| i.pointer.hover_pos());
    for (n, &slot) in gear.iter().take(rows * COLS).enumerate() {
        let (col, row) = (n % COLS, n / COLS);
        let sr = Rect::from_min_size(
            pos2(
                r.left() + PAD + col as f32 * (SLOT + GAP),
                y0 + row as f32 * (SLOT + GAP),
            ),
            vec2(SLOT, SLOT),
        );
        let resp = ui.interact(
            sr,
            Id::unique(("station_gear", slot)),
            if live { Sense::click() } else { Sense::hover() },
        );
        let picked = hud.station_slot == Some(slot);
        let other = hud.station_other == Some(slot);
        if resp.clicked() {
            // At the anvil, a second piece that can merge onto the first (a book, or the same item) becomes the
            // piece given up; anything else picks afresh.
            let merges = hud.station == Some(Station::Anvil)
                && hud.station_slot.is_some_and(|t| {
                    t != slot && station::merge_quote(&profile.inventory, t, slot).is_some()
                });
            if other {
                hud.station_other = None;
            } else if merges {
                hud.station_other = Some(slot);
            } else {
                hud.station_slot = if picked { None } else { Some(slot) };
                hud.station_other = None;
                hud.station_row = 0;
                hud.station_level = 1;
            }
            hud.station_note = None;
            hud.cues.push(Event::SlotClick);
        }
        let mut sp = p.clone();
        sp.multiply_opacity(a);
        let stack = profile.inventory.get(slot).cloned();
        paint_slot(
            &sp,
            sr,
            stack.as_ref(),
            picked || other,
            None,
            resp.hovered() && live,
        );
        if other {
            // The piece given up wears a small ember plus in its corner.
            plate::text(
                p,
                sr.right_top() + vec2(-6.0, 4.0),
                Align2::RIGHT_TOP,
                "+",
                display(16.0),
                theme::EMBER,
                a,
            );
        }
        if let (true, Some(stack), Some(at)) = (resp.hovered(), stack, pointer) {
            show_tip(ui.ctx(), &stack, at, Some(profile));
        }
    }
    if gear.len() > rows * COLS {
        plate::text(
            p,
            pos2(r.left() + PAD, y0 + rows as f32 * (SLOT + GAP)),
            Align2::LEFT_TOP,
            &format!("+{} more in your bag", gear.len() - rows * COLS),
            body(13.0),
            theme::STONE,
            a,
        );
    }
}

/// The anvil's column: the piece picked, what it carries, what a reforge costs, and the button.
fn anvil(
    ui: &mut Ui,
    p: &Painter,
    col: Rect,
    hud: &mut Hud,
    profile: &mut Profile,
    a: f32,
    live: bool,
) {
    if let (Some(t), Some(o)) = (hud.station_slot, hud.station_other) {
        merge_column(ui, p, col, hud, profile, t, o, a, live);
        return;
    }
    section_title(p, col.min, col.width(), "Reforge", a);
    let y = col.top() + SECTION_TITLE_H + 6.0;
    let quote = hud
        .station_slot
        .and_then(|s| station::quote(&profile.inventory, s));
    let Some(q) = quote else {
        empty_state(
            p,
            col,
            y,
            "Pick a piece of gear.",
            "Or add a book or its twin to merge.",
            a,
        );
        action_button(ui, p, button_rect(col), "Reforge", false, a, live);
        return;
    };
    // The piece, its name and the prefix it carries.
    let sr = Rect::from_min_size(pos2(col.left(), y), vec2(SLOT, SLOT));
    let mut sp = p.clone();
    sp.multiply_opacity(a);
    paint_slot(
        &sp,
        sr,
        Some(&Stack::Gear(q.gear.clone())),
        false,
        None,
        false,
    );
    let name = q.gear.def().map_or("Gear", |d| d.name);
    let tx = sr.right() + 12.0;
    plate::text(
        p,
        pos2(tx, y + 4.0),
        Align2::LEFT_TOP,
        name,
        display(17.0),
        theme::CREAM,
        a,
    );
    let (line, ink) = match q.prefix {
        Some(prefix) => (format!("Prefix: {prefix}"), theme::EMBER),
        None => ("No prefix yet".to_owned(), theme::FAINT),
    };
    plate::text(
        p,
        pos2(tx, y + 28.0),
        Align2::LEFT_TOP,
        &line,
        body(15.0),
        ink,
        a,
    );

    // The cost, then what can roll (or, after a click, what happened). The room is short, so each is one compact row.
    let mut y = sr.bottom() + 10.0;
    cost_row(p, pos2(col.left(), y), &q.cost, a);
    y += MINI + 8.0;
    let can = q.can_pay;
    let (text, ink) = match hud.station_note.clone() {
        Some((text, rgb, _)) => (text, rgb),
        None if !can => ("You are short of materials.".to_owned(), RED),
        None => (format!("Can roll: {}", q.rolls.join(", ")), theme::FAINT),
    };
    let galley = p.layout(text, body(13.0), colour(ink), col.width());
    p.galley(pos2(col.left(), y), galley, colour(ink).gamma_multiply(a));
    if action_button(ui, p, button_rect(col), "Reforge", can, a, live) {
        reforge(hud, profile);
    }
}

/// The anvil's merge: the piece, the one given up beside it, the enchants it raises, the cost in items and XP
/// levels, and the button.
#[allow(clippy::too_many_arguments)]
fn merge_column(
    ui: &mut Ui,
    p: &Painter,
    col: Rect,
    hud: &mut Hud,
    profile: &mut Profile,
    target: usize,
    other: usize,
    a: f32,
    live: bool,
) {
    let Some(q) = station::merge_quote(&profile.inventory, target, other) else {
        hud.station_other = None;
        return;
    };
    let verb = if q.book { "Apply" } else { "Combine" };
    section_title(p, col.min, col.width(), verb, a);
    let y = col.top() + SECTION_TITLE_H + 6.0;
    let mut sp = p.clone();
    sp.multiply_opacity(a);
    let first = Rect::from_min_size(pos2(col.left(), y), vec2(SLOT, SLOT));
    let second = first.translate(vec2(SLOT + 30.0, 0.0));
    paint_slot(
        &sp,
        first,
        profile.inventory.get(target),
        false,
        None,
        false,
    );
    paint_slot(
        &sp,
        second,
        profile.inventory.get(other),
        false,
        None,
        false,
    );
    plate::text(
        p,
        pos2((first.right() + second.left()) / 2.0, first.center().y),
        Align2::CENTER_CENTER,
        "+",
        display(20.0),
        theme::EMBER,
        a,
    );
    // What the merge raises, as "Keenedge III" lines in the enchant colour.
    let mut ly = first.bottom() + 10.0;
    for e in q.merge.raised.iter().take(4) {
        if let Some(d) = orvale_core::gameplay::enchant::def(e.key) {
            plate::text(
                p,
                pos2(col.left(), ly),
                Align2::LEFT_TOP,
                &format!(
                    "{} {}",
                    d.name,
                    orvale_core::gameplay::enchant::numeral(e.level)
                ),
                body(14.0),
                orvale_core::gameplay::enchant::name_rgb(d.kind),
                a,
            );
            ly += 18.0;
        }
    }
    if q.merge.raised.len() > 4 {
        plate::text(
            p,
            pos2(col.left(), ly),
            Align2::LEFT_TOP,
            &format!("and {} more", q.merge.raised.len() - 4),
            body(13.0),
            theme::FAINT,
            a,
        );
        ly += 18.0;
    }
    ly += 4.0;
    let cost: Vec<(&'static str, u32, u32)> = q
        .cost
        .iter()
        .map(|&(k, n)| (k, n, profile.inventory.count(k)))
        .collect();
    cost_row(p, pos2(col.left(), ly), &cost, a);
    let have = profile.xp.level();
    plate::text(
        p,
        pos2(col.right(), ly + 4.0),
        Align2::RIGHT_TOP,
        &format!("{} XP levels  ({have})", q.levels),
        display(14.0),
        if have >= q.levels { XP_GREEN } else { RED },
        a,
    );
    skill_bar(p, col, profile, a);
    if let Some((text, rgb, _)) = hud.station_note.clone() {
        plate::text(
            p,
            pos2(col.left(), button_rect(col).top() - 30.0),
            Align2::LEFT_BOTTOM,
            &text,
            body(14.0),
            rgb,
            a,
        );
    }
    let can = have >= q.levels && cost.iter().all(|&(_, need, held)| held >= need);
    if action_button(ui, p, button_rect(col), verb, can, a, live) {
        match station::merge(profile, target, other) {
            Ok((_, glint)) => {
                hud.station_other = None;
                let done = if q.book {
                    "The book is bound in."
                } else {
                    "Merged into one."
                };
                hud.station_note = Some((done.to_owned(), theme::GLOW, 0.0));
                hud.enchant_bursts.push((glint, false));
                hud.cues.push(Event::AnvilUse);
                hud.cues.push(Event::EnchantApply);
            }
            Err(e) => {
                let why = match e {
                    station::MergeError::Levels { needs } => format!("You need {needs} XP levels."),
                    station::MergeError::Cost => "You are short of materials.".to_owned(),
                    _ => "These two cannot be merged.".to_owned(),
                };
                hud.station_note = Some((why, RED, 0.0));
                hud.cues.push(Event::CommandError);
            }
        }
    }
}

/// Rolls the reforge for the picked piece and tells the player what happened.
fn reforge(hud: &mut Hud, profile: &mut Profile) {
    let Some(slot) = hud.station_slot else {
        return;
    };
    hud.station_rolls = hud.station_rolls.wrapping_add(1);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos() as u64);
    let mut rng = Rng::new(nanos ^ hud.station_rolls.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    match station::reforge(&mut profile.inventory, slot, &mut rng) {
        Ok(key) => {
            let name = data::prefix(key).map_or("a new prefix", |p| p.name);
            hud.station_note = Some((format!("Reforged: {name}"), theme::GLOW, 0.0));
            hud.cues.push(Event::AnvilUse);
        }
        Err(e) => {
            let why = match e {
                AnvilError::NoGear => "Nothing to reforge.",
                AnvilError::NoPrefix => "No prefix can roll on this piece.",
                AnvilError::Cost => "You are short of materials.",
            };
            hud.station_note = Some((why.to_owned(), RED, 0.0));
            hud.cues.push(Event::CommandError);
        }
    }
}

/// The enchanting table's column: the enchantments that fit the piece, a level, the cost and the button.
fn table(
    ui: &mut Ui,
    p: &Painter,
    col: Rect,
    hud: &mut Hud,
    profile: &mut Profile,
    a: f32,
    live: bool,
) {
    section_title(p, col.min, col.width(), "Enchantments", a);
    let chips_y = col.top() + SECTION_TITLE_H + 6.0;
    mode_chips(ui, p, col, chips_y, hud, a, live);
    let y = chips_y + 32.0;
    let book = hud.station_book;
    let label = if book { "Bind book" } else { "Enchant" };
    let offers = if book {
        station::book_offers(profile.enchanting.level())
    } else {
        let gear = hud
            .station_slot
            .and_then(|s| station::gear_in(&profile.inventory, s))
            .cloned();
        let Some(gear) = gear else {
            ghost_rows(p, col, y, a * 0.6);
            empty_state(
                p,
                col,
                y,
                "Pick a piece of gear.",
                "The table lists what fits it, or switch to Book.",
                a,
            );
            action_button(ui, p, button_rect(col), label, false, a, live);
            return;
        };
        let offers = station::enchant_offers(&gear, profile.enchanting.level());
        if offers.is_empty() {
            ghost_rows(p, col, y, a * 0.6);
            let name = gear.def().map_or("This piece", |d| d.name);
            empty_state(
                p,
                col,
                y,
                &format!("Nothing fits {name} yet."),
                "No enchantment can be set on it.",
                a,
            );
            action_button(ui, p, button_rect(col), label, false, a, live);
            return;
        }
        offers
    };
    hud.station_row = hud.station_row.min(offers.len() - 1);
    let row_h = 32.0;
    let rows_room = ((button_rect(col).top() - 120.0 - y) / (row_h + 4.0))
        .floor()
        .max(1.0) as usize;
    for (i, offer) in offers.iter().take(rows_room).enumerate() {
        let rr = Rect::from_min_size(
            pos2(col.left(), y + i as f32 * (row_h + 4.0)),
            vec2(col.width(), row_h),
        );
        let resp = ui.interact(
            rr,
            Id::unique(("station_offer", i)),
            if live { Sense::click() } else { Sense::hover() },
        );
        if resp.clicked() {
            hud.station_row = i;
            hud.station_level = hud.station_level.clamp(1, offer.unlocked_level.max(1));
            hud.cues.push(Event::SlotClick);
        }
        let on = hud.station_row == i;
        let face = if on { theme::PANEL_HI } else { theme::PANEL };
        plate::fill_bevel(p, rr, BUTTON_CUT, plate::col(face, a));
        plate::stroke_bevel(
            p,
            rr,
            BUTTON_CUT,
            plate::col(if on { theme::GLOW } else { theme::RULE }, a),
        );
        let ink = if offer.locked.is_some() {
            theme::STONE
        } else {
            theme::CREAM
        };
        plate::text(
            p,
            pos2(rr.left() + 10.0, rr.center().y),
            Align2::LEFT_CENTER,
            &offer.name,
            display(15.0),
            ink,
            a,
        );
        let tag = match &offer.locked {
            Some(why) => why.clone(),
            None => format!("{} / {}", offer.level, offer.max_level),
        };
        plate::text(
            p,
            pos2(rr.right() - 10.0, rr.center().y),
            Align2::RIGHT_CENTER,
            &tag,
            body(14.0),
            theme::EMBER,
            a,
        );
    }
    let offer = &offers[hud.station_row];
    let mut y = y + rows_room.min(offers.len()) as f32 * (row_h + 4.0) + 6.0;
    let galley = crate::hud_tip::tagged_galley(p, &offer.desc, 14.0, col.width(), theme::FAINT);
    let h = galley.size().y.min(48.0);
    p.galley(
        pos2(col.left(), y),
        galley,
        colour(theme::FAINT).gamma_multiply(a),
    );
    y += h + 8.0;
    let top = offer.unlocked_level.max(1).min(offer.max_level.max(1));
    hud.station_level = hud.station_level.clamp(1, top);
    plate::text(
        p,
        pos2(col.left(), y),
        Align2::LEFT_TOP,
        &format!("Level {}", hud.station_level),
        display(14.0),
        theme::CREAM,
        a,
    );
    for (dx, step, label) in [(80.0, -1_i32, "-"), (112.0, 1, "+")] {
        let br = Rect::from_min_size(pos2(col.left() + dx, y - 3.0), vec2(26.0, 24.0));
        let resp = ui.interact(
            br,
            Id::unique(("station_level", dx as i32)),
            if live { Sense::click() } else { Sense::hover() },
        );
        if resp.clicked() {
            hud.station_level = (hud.station_level as i32 + step).clamp(1, top as i32) as u32;
            hud.cues.push(Event::SlotClick);
        }
        plate::fill_bevel(
            p,
            br,
            3.0,
            plate::col(
                if resp.hovered() {
                    theme::PANEL_HI
                } else {
                    theme::PANEL
                },
                a,
            ),
        );
        plate::stroke_bevel(p, br, 3.0, plate::col(theme::RULE, a));
        plate::text(
            p,
            br.center(),
            Align2::CENTER_CENTER,
            label,
            display(15.0),
            theme::CREAM,
            a,
        );
    }
    y += 26.0;
    let cost_list = if book {
        station::book_cost(offer.id, hud.station_level)
    } else {
        station::enchant_cost(offer.id, hud.station_level)
    };
    let cost: Vec<(&'static str, u32, u32)> = cost_list
        .into_iter()
        .map(|(k, n)| (k, n, profile.inventory.count(k)))
        .collect();
    cost_row(p, pos2(col.left(), y), &cost, a);
    let need_lv = station::enchant_levels(offer.id, hud.station_level);
    let have_lv = profile.xp.level();
    plate::text(
        p,
        pos2(col.right(), y + 4.0),
        Align2::RIGHT_TOP,
        &format!("{need_lv} XP levels  ({have_lv})"),
        display(14.0),
        if have_lv >= need_lv { XP_GREEN } else { RED },
        a,
    );
    let can = offer.locked.is_none()
        && have_lv >= need_lv
        && cost.iter().all(|&(_, need, held)| held >= need);
    if let Some((text, rgb, _)) = hud.station_note.clone() {
        plate::text(
            p,
            pos2(col.left(), button_rect(col).top() - 10.0),
            Align2::LEFT_BOTTOM,
            &text,
            body(14.0),
            rgb,
            a,
        );
    }
    if action_button(ui, p, button_rect(col), label, can, a, live) {
        let slot = hud.station_slot.unwrap_or(0);
        hud.station_rolls = hud.station_rolls.wrapping_add(1);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos() as u64);
        let roll =
            Rng::new(nanos ^ hud.station_rolls.wrapping_mul(0x9E37_79B9_7F4A_7C15)).below(100);
        let result = if book {
            station::bind_book(profile, offer.id, hud.station_level, roll)
                .map(|b| (b.applied, b.glint))
        } else {
            station::enchant(profile, slot, offer.id, hud.station_level, roll).map(|done| {
                let rgb = station::gear_in(&profile.inventory, slot)
                    .and_then(orvale_core::gameplay::enchant::glint)
                    .unwrap_or([110, 150, 255]);
                (done, rgb)
            })
        };
        match result {
            Ok((done, rgb)) => {
                let numeral = orvale_core::gameplay::enchant::numeral(done.level);
                let verb = if book { "Bound" } else { "Set" };
                let head = if done.surged {
                    format!("Surge! {} {numeral}", offer.name)
                } else {
                    format!("{verb} {} {numeral}", offer.name)
                };
                let text = if done.level_up {
                    format!(
                        "{head}   +{} Enchanting XP   Enchanting Lv {}!",
                        done.xp,
                        profile.enchanting.level()
                    )
                } else {
                    format!("{head}   +{} Enchanting XP", done.xp)
                };
                if done.level_up {
                    hud.cues.push(Event::LevelUp);
                }
                hud.station_note = Some((text, theme::GLOW, 0.0));
                hud.enchant_bursts.push((rgb, done.surged));
                hud.cues.push(if book {
                    Event::BookBind
                } else {
                    Event::EnchantApply
                });
            }
            Err(e) => {
                let why = match e {
                    station::EnchantError::Levels { needs } => {
                        format!("You need {needs} XP levels.")
                    }
                    station::EnchantError::Cost => "You are short of materials.".to_owned(),
                    _ => "It cannot be set right now.".to_owned(),
                };
                hud.station_note = Some((why, RED, 0.0));
                hud.cues.push(Event::CommandError);
            }
        }
    }
}

/// The Piece / Book switch under the title: enchant the picked piece, or bind the enchant to a new book.
fn mode_chips(ui: &mut Ui, p: &Painter, col: Rect, y: f32, hud: &mut Hud, a: f32, live: bool) {
    for (i, (label, book)) in [("Piece", false), ("Book", true)].into_iter().enumerate() {
        let r = Rect::from_min_size(pos2(col.left() + i as f32 * 88.0, y), vec2(82.0, 26.0));
        let resp = ui.interact(
            r,
            Id::unique(("station_mode", i)),
            if live { Sense::click() } else { Sense::hover() },
        );
        if resp.clicked() && hud.station_book != book {
            hud.station_book = book;
            hud.station_row = 0;
            hud.station_level = 1;
            hud.station_note = None;
            hud.cues.push(Event::SlotClick);
        }
        let on = hud.station_book == book;
        plate::fill_bevel(
            p,
            r,
            BUTTON_CUT,
            plate::col(if on { theme::PANEL_HI } else { theme::PANEL }, a),
        );
        plate::stroke_bevel(
            p,
            r,
            BUTTON_CUT,
            plate::col(if on { theme::GLOW } else { theme::RULE }, a),
        );
        plate::text(
            p,
            r.center(),
            Align2::CENTER_CENTER,
            label,
            display(14.0),
            if on { theme::CREAM } else { theme::STONE },
            a,
        );
    }
}

/// The Enchanting skill under the list: its level and a bar to the next, so every enchant visibly trains it.
fn skill_bar(p: &Painter, col: Rect, profile: &Profile, a: f32) {
    let (lv, have, need) = profile.enchanting.progress();
    let top = button_rect(col).top() - 12.0;
    plate::text(
        p,
        pos2(col.left(), top),
        Align2::LEFT_BOTTOM,
        &format!("Enchanting {lv}"),
        display(12.0),
        theme::CREAM,
        a,
    );
    let bar = Rect::from_min_size(
        pos2(col.left() + 100.0, top - 9.0),
        vec2(col.width() - 100.0, 6.0),
    );
    p.rect_filled(bar, 0.0, plate::col(theme::PANEL, a));
    let f = if need > 0 {
        (have as f32 / need as f32).clamp(0.0, 1.0)
    } else {
        0.0
    };
    p.rect_filled(
        Rect::from_min_size(bar.min, vec2(bar.width() * f, bar.height())),
        0.0,
        plate::col(theme::GLOW, a),
    );
}

/// The XP colour (mint), shared with the XP bar.
const XP_GREEN: [u8; 3] = [127, 227, 160];

/// Three dim rows where the enchantments will list, so an empty table still reads as a table.
fn ghost_rows(p: &Painter, col: Rect, y: f32, a: f32) {
    for i in 0..3 {
        let rr = Rect::from_min_size(
            pos2(col.left(), y + i as f32 * 36.0),
            vec2(col.width(), 32.0),
        );
        plate::fill_bevel(p, rr, BUTTON_CUT, plate::col(theme::PANEL, a * 0.5));
        plate::stroke_bevel(p, rr, BUTTON_CUT, plate::col(theme::RULE, a * 0.6));
        p.rect_filled(
            Rect::from_min_size(
                pos2(rr.left() + 10.0, rr.center().y - 3.0),
                vec2(60.0 + 28.0 * i as f32, 6.0),
            ),
            0.0,
            plate::col(theme::RULE, a * 0.7),
        );
    }
}

/// A two-line message in the middle of a column's room.
fn empty_state(p: &Painter, col: Rect, y: f32, head: &str, line: &str, a: f32) {
    // Centred between the title and the button.
    let c = pos2(col.center().x, (y + button_rect(col).top()) / 2.0 - 12.0);
    plate::text(
        p,
        c,
        Align2::CENTER_CENTER,
        head,
        display(16.0),
        theme::CREAM,
        a,
    );
    plate::text(
        p,
        c + vec2(0.0, 24.0),
        Align2::CENTER_CENTER,
        line,
        body(14.0),
        theme::FAINT,
        a,
    );
}

/// The cost lines as small slots with `held / need` beside each, green when covered and red when not.
fn cost_row(p: &Painter, at: egui::Pos2, cost: &[(&'static str, u32, u32)], a: f32) {
    if cost.is_empty() {
        plate::text(
            p,
            at + vec2(0.0, 10.0),
            Align2::LEFT_TOP,
            "Free",
            body(15.0),
            GREEN,
            a,
        );
        return;
    }
    let mut sp = p.clone();
    sp.multiply_opacity(a);
    let mut x = at.x;
    for &(key, need, held) in cost {
        let sr = Rect::from_min_size(pos2(x, at.y), vec2(MINI, MINI));
        let stack = Stack::Material { key, count: need };
        paint_slot(&sp, sr, Some(&stack), false, None, false);
        let label = format!("{held}/{need}");
        let ink = if held >= need { GREEN } else { RED };
        let w = plate::text(
            p,
            pos2(sr.right() + 6.0, sr.center().y),
            Align2::LEFT_CENTER,
            &label,
            body(14.0),
            ink,
            a,
        )
        .width();
        x += MINI + 6.0 + w + 14.0;
    }
}

/// Where the column's action button sits: along its bottom edge.
fn button_rect(col: Rect) -> Rect {
    Rect::from_min_size(
        pos2(col.left(), col.bottom() - BUTTON_H),
        vec2(col.width(), BUTTON_H),
    )
}

/// A bevelled button. Returns whether it was clicked while it was `enabled` and the face `live`.
fn action_button(
    ui: &mut Ui,
    p: &Painter,
    r: Rect,
    label: &str,
    enabled: bool,
    a: f32,
    live: bool,
) -> bool {
    let id = Id::unique(("station_button", label));
    let resp = ui.interact(
        r,
        id,
        if live && enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let hover = ui.ctx().animate_bool_with_time(
        id.with("hover"),
        enabled && resp.hovered(),
        theme::MOTION_HOVER_MS as f32 / 1000.0,
    );
    let down = ui.ctx().animate_bool_with_time(
        id.with("down"),
        enabled && resp.is_pointer_button_down_on(),
        theme::MOTION_PRESS_MS as f32 / 1000.0,
    );
    let r = r.translate(vec2(0.0, theme::BUTTON_PRESS_DROP * down));
    let mix = |x: [u8; 3], y: [u8; 3], t: f32| -> [u8; 3] {
        std::array::from_fn(|i| (x[i] as f32 + (y[i] as f32 - x[i] as f32) * t).round() as u8)
    };
    let face = if enabled {
        mix(theme::PANEL, theme::PANEL_HI, hover)
    } else {
        theme::PANEL
    };
    plate::fill_bevel(p, r, BUTTON_CUT, plate::col(face, a));
    let edge = if enabled {
        mix(theme::EMBER_SOFT, theme::GLOW, hover)
    } else {
        theme::RULE
    };
    plate::stroke_bevel(p, r, BUTTON_CUT, plate::col(edge, a));
    p.rect_stroke(
        r.shrink(theme::PANEL_FRAME_INSET),
        0.0,
        Stroke::new(
            1.0_f32,
            plate::col(if enabled { theme::RULE } else { theme::DUSK }, a),
        ),
        egui::StrokeKind::Inside,
    );
    plate::text(
        p,
        r.center(),
        Align2::CENTER_CENTER,
        label,
        display(17.0),
        if enabled {
            mix(theme::CREAM, theme::GLOW, hover)
        } else {
            theme::STONE
        },
        a,
    );
    live && enabled && resp.clicked()
}
