//! The Talismans page: a pouch with no slots. Talismans go in by shift-click or by a drop anywhere on it, land in their
//! sorted place (rarity, then family, then rank) and fly there from the bag; the others slide aside to make room. A
//! click or a drag takes one out again. Beside the pouch, the Bonuses list sums what the talismans that count give.
//!
//! What counts is `orvale_core::gameplay::talisman`: the pouch, the Pack's bag and the hand, one per family (the best
//! rank), a duplicate once. A talisman that is carried but outranked is drawn dimmed, and its hint names the one that
//! beats it. The moves are `slots::to_pouch`, `slots::from_pouch` and `slots::apply` on `Slot::Pouch`; the flight is
//! the HUD's drag ghost (`hud::pouch_aim` keeps it aimed at the talisman's place while the others slide).

use super::*;
use orvale_core::gameplay::profile::Pouch;
use orvale_core::gameplay::rarity;
use orvale_core::gameplay::slots::Slot as HudSlot;
use orvale_core::gameplay::talisman;
use orvale_core::stats::{self, Stat};
use terrane_app::menu::tooltip as tip;

/// Talismans in a row, and the icon size and pitch inside the pouch.
const PER_ROW: usize = 6;
const ICON: f32 = 40.0;
const STEP: f32 = 46.0;
/// The pouch's padding around its icons, and the room under them for the hint.
const POUCH_PAD: f32 = 12.0;
const HINT_H: f32 = 16.0;
const POUCH_W: f32 = PER_ROW as f32 * STEP + 2.0 * POUCH_PAD - (STEP - ICON);
/// The Bonuses column beside the pouch.
const GAP_X: f32 = 18.0;
const BONUS_W: f32 = 196.0;
const BONUS_ROW: f32 = 17.0;
const LABEL_H: f32 = 16.0;
/// The capacity pill in the header row: its size and the segments of its gauge.
const PILL_W: f32 = 150.0;
const PILL_H: f32 = 20.0;
/// How long the pill flashes red after the pouch refuses a talisman.
const REFUSED_TIME: f64 = 0.6;
/// How fast a talisman slides to its new place (seconds).
const SLIDE_TIME: f32 = 0.18;

/// Draws the Talismans page: the header with the capacity pill, the pouch, the Bonuses list and the foot.
#[allow(clippy::too_many_arguments)]
pub fn view(
    ui: &mut Ui,
    inner: Rect,
    book: &Book,
    hud: &mut Hud,
    profile: &mut Profile,
    rp: f32,
    nav: &mut Nav,
    tips: &mut Tips,
) {
    let mut spec = tile_spec(Tile::Talismans, profile);
    spec.title = "Talismans".into();
    let cas = Cascade::new(rp, 4, RISE);
    let h = head(
        ui,
        inner,
        book,
        &spec.title,
        false,
        &[],
        spec.key,
        rp,
        spec.hue,
    );
    if h.icon_on {
        if let Some(t) = spec.icon_tip {
            *tips = Some((h.icon, HEAD_ICON, t));
        }
    }
    profile.pouch = Pouch::Talismans;
    profile.sync_talisman_room();
    let bag = &profile.talismans;
    capacity_pill(ui, inner, hud, "BAG", bag.len(), bag.capacity(), cas.at(0));
    body(ui, inner, hud, profile, &cas);
    footer(ui, inner, BookPage::Tile(Tile::Talismans), nav, cas.at(3));
}

/// The pill at the right of the header: "BAG 10/12" and a gauge of one segment per place. It flashes red for a moment
/// after the pouch refuses a piece (full, or the bag had no room for one taken out). The Companions pen uses it too.
#[allow(clippy::too_many_arguments)]
pub(super) fn capacity_pill(
    ui: &Ui,
    inner: Rect,
    hud: &Hud,
    label: &str,
    len: usize,
    capacity: usize,
    b: Beat,
) {
    let p = faded(ui.painter(), b);
    let r = Rect::from_min_size(
        Pos2::new(
            inner.right() - PAD_X - PILL_W,
            inner.top() + (HEAD_H - PILL_H) / 2.0 + b.rise,
        ),
        Vec2::new(PILL_W, PILL_H),
    );
    let now = ui.ctx().input(|i| i.time);
    let flash = hud
        .pouch_refused
        .map(|t| now - t)
        .filter(|age| (0.0..REFUSED_TIME).contains(age))
        .map(|age| 1.0 - (age / REFUSED_TIME) as f32);
    if flash.is_some() {
        ui.ctx().request_repaint();
    }
    let edge = match flash {
        Some(f) => lerp(theme::RULE, [0xD9, 0x5F, 0x5A], f),
        None => theme::RULE,
    };
    plate::fill_bevel(&p, r, SHARP_CUT, col(theme::NIGHT, 0.78));
    plate::stroke_bevel(&p, r, SHARP_CUT, col(edge, 1.0));
    let full = len >= capacity;
    plate::text(
        &p,
        Pos2::new(r.left() + 8.0, r.center().y),
        Align2::LEFT_CENTER,
        label,
        body_font(11.0),
        theme::FAINT,
        1.0,
    );
    let count = format!("{len}/{capacity}");
    let count_colour = if full {
        [0xF6, 0xCB, 0x52]
    } else {
        theme::CREAM
    };
    p.text(
        Pos2::new(r.left() + 36.0, r.center().y),
        Align2::LEFT_CENTER,
        &count,
        super::super::look::number_font(22.0),
        col(count_colour, 1.0),
    );
    // One segment per place: lit for each talisman in the pouch, gold when the pouch is full.
    let cap = capacity.max(1);
    let gx0 = r.left() + 78.0;
    let gw = r.right() - 8.0 - gx0;
    let seg = gw / cap as f32;
    for k in 0..cap {
        let s = Rect::from_min_size(
            Pos2::new(gx0 + k as f32 * seg, r.center().y - 4.0),
            Vec2::new((seg - 1.5).max(1.0), 8.0),
        );
        let lit = k < len;
        let c = match (lit, full) {
            (true, true) => col([0xF6, 0xCB, 0x52], 1.0),
            (true, false) => col(theme::EMBER, 1.0),
            (false, _) => col(theme::RULE, 0.55),
        };
        p.rect_filled(s, 0.0, c);
    }
}

/// Which talisman a dragged or held stack is, if it is one coming from outside the pouch.
fn incoming(hud: &Hud) -> Option<&orvale_core::gameplay::item::Gear> {
    let d = hud.drag.as_ref()?;
    if matches!(d.from, HudSlot::PouchItem(_) | HudSlot::Pouch) {
        return None;
    }
    if !(d.held
        || matches!(
            d.phase,
            terrane_app::hud::Phase::Lift | terrane_app::hud::Phase::Carry
        ))
    {
        return None;
    }
    match &d.stack {
        Stack::Gear(g) if talisman::is_talisman(g) => Some(g),
        _ => None,
    }
}

/// The pouch on the left, the Bonuses on the right, centred together under the header.
fn body(ui: &mut Ui, inner: Rect, hud: &mut Hud, profile: &mut Profile, cas: &Cascade) {
    let live = live(ui);
    let ctx = ui.ctx().clone();
    let top = inner.top() + HEAD_H + HEAD_GAP;
    let bottom = inner.bottom() - FOOT_H;
    let total_w = POUCH_W + GAP_X + BONUS_W;
    let x0 = inner.center().x - total_w / 2.0;
    let rows = profile.talismans.capacity().div_ceil(PER_ROW).max(2);
    let grid_h = rows as f32 * STEP - (STEP - ICON);
    // The pouch fills the body's height, so the Bonuses beside it have the same room; its icons sit at the top and
    // the hint along the bottom.
    let pouch_h = (bottom - top - 6.0).max(POUCH_PAD + grid_h + 6.0 + HINT_H);

    // The pouch.
    let b = cas.at(1);
    let p = faded(ui.painter(), b);
    let pouch = Rect::from_min_size(Pos2::new(x0, top + b.rise), Vec2::new(POUCH_W, pouch_h));
    let want = incoming(hud).cloned();
    let room = !profile.talismans.is_full();
    let edge = match (&want, room) {
        (Some(_), true) => theme::EMBER,
        (Some(_), false) => [0xD9, 0x5F, 0x5A],
        _ => theme::RULE,
    };
    plate::fill_bevel(&p, pouch, CUT, col(theme::SHADE, 0.9));
    plate::stroke_bevel(&p, pouch, CUT, col(edge, 1.0));
    let resp = ui.interact(pouch, Id::unique("talisman_pouch"), sense(ui));
    if live {
        hud.pouch_now = Some(pouch);
        // A talisman held on the pointer goes in with a click anywhere on the pouch.
        if resp.clicked() && terrane_app::hud::hand_held(hud) {
            let r = pouch;
            terrane_app::hud::hand_click(&ctx, hud, profile, HudSlot::Pouch, r, false);
        }
    }

    // The talismans, in the pouch's order. Each slides to its place when one lands or leaves before it.
    let items: Vec<_> = profile.talismans.items().to_vec();
    let mut hint: Option<String> = None;
    let mut rects: Vec<(HudSlot, Rect)> = Vec::new();
    for (i, gear) in items.iter().enumerate() {
        let nth = items[..i].iter().filter(|g| g.item == gear.item).count();
        let goal = Pos2::new(
            pouch.left() + POUCH_PAD + (i % PER_ROW) as f32 * STEP,
            pouch.top() + POUCH_PAD + (i / PER_ROW) as f32 * STEP,
        );
        let id = Id::unique(("pouch_item", gear.item, nth));
        let x = ctx.animate_value_with_time(id.with("x"), goal.x, SLIDE_TIME);
        let y = ctx.animate_value_with_time(id.with("y"), goal.y, SLIDE_TIME);
        let rect = Rect::from_min_size(Pos2::new(x, y), Vec2::splat(ICON));
        let slot = HudSlot::PouchItem(i);
        rects.push((slot, rect));
        terrane_app::hud::pouch_aim(hud, i, rect);
        let r = ui.interact(
            rect,
            id.with("hit"),
            if live {
                Sense::click_and_drag()
            } else {
                Sense::hover()
            },
        );
        if live {
            if r.clicked() && !terrane_app::hud::shift_click(&ctx, hud, profile, slot) {
                terrane_app::hud::hand_click(&ctx, hud, profile, slot, rect, false);
            }
            if r.secondary_clicked() {
                terrane_app::hud::hand_click(&ctx, hud, profile, slot, rect, true);
            }
            if r.drag_started() {
                terrane_app::hud::start(&ctx, hud, profile, slot, rect);
            }
        }
        if terrane_app::hud::hides(hud, profile, slot) {
            continue;
        }
        // The pouch may have changed under a click above; draw from this frame's copy, and judge what counts from the
        // profile as it is now (the same talisman, found by its place).
        let counts = profile
            .talismans
            .items()
            .get(i)
            .is_some_and(|g| g == gear && talisman::counts(profile, g));
        let beaten = if counts {
            None
        } else {
            talisman::outranked_by(profile, gear)
        };
        let hot = live && r.hovered() && hud.drag.is_none();
        draw_piece(&p, hud, rect, slot, gear, !counts, hot);
        if hot {
            hud.tip = Some(Stack::Gear(gear.clone()));
            if let Some(t) = beaten {
                let name = orvale_core::gameplay::data::item(t.key).map_or(t.key, |d| d.name);
                hint = Some(format!("Outranked by {name}"));
            }
        }
    }
    // Empty places as faint dots, so the room left reads at a glance.
    for k in items.len()..profile.talismans.capacity() {
        let c = Pos2::new(
            pouch.left() + POUCH_PAD + (k % PER_ROW) as f32 * STEP + ICON / 2.0,
            pouch.top() + POUCH_PAD + (k / PER_ROW) as f32 * STEP + ICON / 2.0,
        );
        p.rect_filled(
            Rect::from_center_size(c, Vec2::splat(3.0)),
            0.0,
            col(theme::RULE, 0.8),
        );
    }
    if live {
        // The talismans first, so a drop on one is found before the pouch around it; either lands in sorted order.
        hud.slots.extend(rects);
        hud.slots.push((HudSlot::Pouch, pouch));
    }
    let hint = hint.unwrap_or_else(|| match (&want, room) {
        (Some(_), true) => "Drop to add".into(),
        (Some(_), false) => "The bag is full".into(),
        (None, _) if items.is_empty() => "Shift-click or drag talismans in".into(),
        (None, _) => "Shift-click or drag to take one out".into(),
    });
    plate::text(
        &p,
        Pos2::new(pouch.center().x, pouch.bottom() - HINT_H / 2.0 - 4.0),
        Align2::CENTER_CENTER,
        &hint,
        body_font(12.0),
        if want.is_some() && !room {
            [0xD9, 0x5F, 0x5A]
        } else {
            theme::FAINT
        },
        1.0,
    );

    // The Bonuses: what the talismans that count give, one row a stat.
    let b = cas.at(2);
    let p = faded(ui.painter(), b);
    let bx = pouch.right() + GAP_X;
    let by = top + b.rise;
    plate::text(
        &p,
        Pos2::new(bx, by + LABEL_H / 2.0),
        Align2::LEFT_CENTER,
        "Bonuses",
        display_font(15.0),
        theme::CREAM,
        1.0,
    );
    p.rect_filled(
        Rect::from_min_size(Pos2::new(bx, by + LABEL_H + 2.0), Vec2::new(22.0, 2.0)),
        0.0,
        col(theme::EMBER, 1.0),
    );
    let rows = bonuses(profile);
    let (counted, outranked) = talisman::tally(profile);
    let list_top = by + LABEL_H + 8.0;
    let foot_y = pouch.bottom() - 4.0;
    let fit = (((foot_y - 14.0) - list_top) / BONUS_ROW).floor().max(0.0) as usize;
    let more = rows.len().saturating_sub(fit);
    let shown = if more > 0 {
        fit.saturating_sub(1)
    } else {
        rows.len()
    };
    let clip = p.with_clip_rect(
        Rect::from_min_max(
            Pos2::new(bx - 2.0, list_top - 2.0),
            Pos2::new(bx + BONUS_W + 2.0, foot_y),
        )
        .intersect(p.clip_rect()),
    );
    for (k, (stat, value)) in rows.iter().take(shown).enumerate() {
        let y = list_top + k as f32 * BONUS_ROW - 3.0;
        let tint = profile_page::tint(stat.info().name);
        let c = Color32::from_rgb(tint[0], tint[1], tint[2]);
        tip::stat_row(
            &clip,
            bx,
            y,
            stat.icon(),
            bx + tip::ICON_BOX + tip::ICON_GAP,
            stat.info().name,
            c,
            &[(stats::amount_text(*stat, *value), c)],
            bx + BONUS_W,
        );
    }
    if more > 0 {
        plate::text(
            &p,
            Pos2::new(
                bx,
                list_top + shown as f32 * BONUS_ROW + BONUS_ROW / 2.0 - 2.0,
            ),
            Align2::LEFT_CENTER,
            &format!("and {} more", rows.len() - shown),
            body_font(12.0),
            theme::FAINT,
            1.0,
        );
    }
    if rows.is_empty() {
        plate::text(
            &p,
            Pos2::new(bx, list_top + BONUS_ROW / 2.0),
            Align2::LEFT_CENTER,
            "None yet",
            body_font(12.5),
            theme::FAINT,
            1.0,
        );
    }
    let tally = if outranked > 0 {
        format!("{counted} counted, {outranked} outranked")
    } else {
        format!("{counted} counted")
    };
    plate::text(
        &p,
        Pos2::new(bx, foot_y - 6.0),
        Align2::LEFT_CENTER,
        &tally,
        body_font(12.0),
        theme::FAINT,
        1.0,
    );
}

/// One piece in a pouch (a talisman, or a companion in the pen): a soft glow in its rarity's colour under it, the icon (popping in when it has just
/// landed), and a short rarity bar under it. An outranked one is dimmed.
pub(super) fn draw_piece(
    p: &Painter,
    hud: &Hud,
    rect: Rect,
    slot: HudSlot,
    gear: &orvale_core::gameplay::item::Gear,
    dim: bool,
    hot: bool,
) {
    let rgb = rarity::of_gear(gear).colour();
    let alpha = if dim { 0.38 } else { 1.0 };
    let base = Pos2::new(rect.center().x, rect.bottom() - 6.0);
    // The glow: a few flat ellipses, wide and faint to small and stronger.
    for (w, h, a) in [(34.0, 12.0, 0.10), (26.0, 9.0, 0.16), (18.0, 6.0, 0.24)] {
        let a = if hot { a * 1.6 } else { a };
        p.add(egui::Shape::ellipse_filled(
            base,
            Vec2::new(w / 2.0, h / 2.0),
            col(rgb, a * alpha),
        ));
    }
    let scale = terrane_app::hud::pop_scale(hud, slot) * if hot { 1.08 } else { 1.0 };
    let icon = Rect::from_center_size(
        rect.center() - Vec2::new(0.0, 2.0),
        Vec2::splat(ICON * 1.12 * scale),
    );
    let mut q = p.clone();
    q.multiply_opacity(alpha);
    paint_icon(&q, icon, &Stack::Gear(gear.clone()));
    q.rect_filled(
        Rect::from_center_size(
            Pos2::new(rect.center().x, rect.bottom() + 1.0),
            Vec2::new(12.0, 2.0),
        ),
        0.0,
        col(rgb, 1.0),
    );
}

/// The Bonuses rows: each stat the counting talismans give, summed, in the stats' own order.
fn bonuses(profile: &Profile) -> Vec<(Stat, f32)> {
    let mut rows: Vec<(Stat, f32)> = Vec::new();
    for part in stats::talisman_parts(profile) {
        match rows.iter_mut().find(|(s, _)| *s == part.stat) {
            Some((_, v)) => *v += part.value,
            None => rows.push((part.stat, part.value)),
        }
    }
    rows.retain(|(_, v)| v.abs() > f32::EPSILON);
    rows.sort_by_key(|(s, _)| *s as u8);
    rows
}
