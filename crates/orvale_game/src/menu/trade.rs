//! The trade menu. A right-click on a villager who has a trade opens it in the Pack's shared well, above the bag and
//! hotbar, so what the player holds is always in view and updates as they trade.
//!
//! The head shows the villager's portrait, their trade as the title, their name, how well the player knows them (six
//! trades make them Familiar and open their deeper offers), and the player's Hearth Marks. Under it is the catalogue,
//! a scrolling grid of offer cards. Each card shows what you get, with its price below.
//!
//! Clicking a card slides a detail panel in from the right while the catalogue narrows to three columns. Cards glide
//! to their new places rather than jumping. The panel shows the item large, with its name in its rarity colour, its
//! kind, the attributes it gives (the tooltip's own stat rows), its description, what you give against what you hold,
//! the stock left, and the Trade button. Clicking the picked card again, or the panel's close mark, slides it away.
//!
//! The rules are `orvale_core::villagers::trade`. The app makes each trade (`Hud::trade_request`) and refreshes the
//! view every frame.
use egui::{pos2, vec2, Align2, Color32, Context, Id, Painter, Rect, Sense, Stroke, Ui};
use orvale_core::gameplay::inventory::Stack;
use orvale_core::gameplay::item::Gear;
use orvale_core::gameplay::profile::Profile;
use orvale_core::gameplay::{data, rarity, tip};
use orvale_core::sound::Event;
use orvale_core::theme;
use orvale_core::villagers::look::{portrait, Portrait, VillagerKey};
use orvale_core::villagers::sim::TradeView;
use orvale_core::villagers::trade::{Shown, FAMILIAR, MARK, STOCK};
use terrane_app::game::BookFrame;
use terrane_app::hud::{body, colour, display, paint_slot, Hud};
use terrane_app::menu::plate;
use terrane_app::menu::tooltip::stat_row;
use terrane_app::targets;

/// The well's inner margin, as the other faces have it.
const PAD: f32 = 12.0;
/// The head strip: portrait size and strip height.
const PORTRAIT: f32 = 58.0;
const HEAD_H: f32 = 70.0;
/// An offer card, and the gap between cards.
const CARD_W: f32 = 76.0;
const CARD_H: f32 = 98.0;
/// The shortest a card gets, so that whole rows fit a short Pack.
const CARD_MIN_H: f32 = 68.0;
const CARD_GAP: f32 = 8.0;
const SLOT: f32 = 50.0;
/// Columns the catalogue keeps while the detail panel is out.
const NARROW_COLS: usize = 3;
/// Gap between the catalogue and the detail panel.
const SPLIT_GAP: f32 = 14.0;
/// The slide's length in seconds, and the cards' glide.
const SLIDE_SECS: f32 = 0.24;
/// The docked detail panel: width, the least width worth docking, its height cap, and the gap from the Pack.
const DOCK_W: f32 = 280.0;
const DOCK_MIN_H: f32 = 200.0;
const DOCK_MIN: f32 = 240.0;
const DOCK_H: f32 = 480.0;
const DOCK_GAP: f32 = 14.0;
const GLIDE_SECS: f32 = 0.18;
const CUT: f32 = 5.0;
const GREEN: [u8; 3] = [0x7B, 0xD3, 0x88];
const RED: [u8; 3] = [0xD9, 0x5F, 0x4F];
const GOLD: [u8; 3] = [0xF0, 0xC8, 0x60];
const NOTE_SECS: f32 = 3.0;

/// What a card or the panel shows for an item key: gear as gear, the rest as a stack of `n`.
fn stack_of(key: &'static str, n: u32) -> Stack {
    if data::item(key).is_some() {
        Stack::Gear(Gear::new(key))
    } else {
        Stack::Material { key, count: n }
    }
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    std::array::from_fn(|i| {
        (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t.clamp(0.0, 1.0)).round() as u8
    })
}

/// Draws the trade menu into the well. `frame.rect` is the face at full size, clipped to `frame.clip` while the well
/// grows; it takes clicks only while `frame.live`.
pub fn show(ctx: &Context, frame: BookFrame, hud: &mut Hud, profile: &mut Profile) {
    let Some(view) = hud.trade.clone() else {
        return;
    };
    let dt = ctx.input(|i| i.stable_dt).min(0.1);
    hud.trade_flash += dt;
    if let Some(n) = hud.trade_note.as_mut() {
        n.2 += dt;
    }
    if hud.trade_note.as_ref().is_some_and(|n| n.2 > NOTE_SECS) {
        hud.trade_note = None;
    }
    if hud.trade_pick.is_some_and(|i| i >= view.offers.len()) {
        hud.trade_pick = None;
    }
    let r = frame.rect;
    // Room to the Pack's right for a tall detail panel? Then it docks there (the well is too short for it).
    let screen = ctx.content_rect();
    let dock_w = DOCK_W.min(screen.right() - r.right() - 2.0 * DOCK_GAP);
    let docked = dock_w >= DOCK_MIN;
    ctx.data_mut(|d| d.insert_temp(Id::new("trade_docked"), docked));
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
            head(&p, inner, &view, profile, a, hud.trade_flash);
            let body_r =
                Rect::from_min_max(pos2(inner.left(), inner.top() + HEAD_H + 8.0), inner.max);
            // The slide: 0 with no pick, 1 with the panel fully out.
            let open = ease(ctx.animate_bool_with_time(
                Id::new("trade_panel_open"),
                hud.trade_pick.is_some(),
                SLIDE_SECS,
            ));
            // The panel keeps showing the last pick while it slides away.
            let shown_pick = ctx.data_mut(|d| {
                let last = d.get_temp_mut_or(Id::new("trade_last_pick"), 0usize);
                if let Some(i) = hud.trade_pick {
                    *last = i;
                }
                *last
            });
            let full_cols = (((body_r.width() - 10.0) + CARD_GAP) / (CARD_W + CARD_GAP))
                .floor()
                .max(1.0) as usize;
            let narrow_w = NARROW_COLS as f32 * (CARD_W + CARD_GAP) - CARD_GAP + 10.0;
            // Docked: the detail is a tall panel beside the Pack, so the catalogue keeps its width.
            let cat_w = if docked {
                body_r.width()
            } else {
                body_r.width() + (narrow_w - body_r.width()) * open
            };
            let cat_r = Rect::from_min_size(body_r.min, vec2(cat_w, body_r.height()));
            let cols = if hud.trade_pick.is_some() && !docked {
                NARROW_COLS
            } else {
                full_cols
            };
            catalogue(ui, &p, cat_r, cols, &view, hud, profile, a, frame.live);
            if open > 0.01 && !docked {
                let left = body_r.left() + narrow_w + SPLIT_GAP;
                let pr = Rect::from_min_max(pos2(left, body_r.top()), body_r.max)
                    .translate(vec2((1.0 - open) * 60.0, 0.0));
                if let Some(s) = view.offers.get(shown_pick) {
                    detail(
                        ui,
                        &p,
                        pr,
                        shown_pick,
                        s,
                        &view,
                        hud,
                        profile,
                        a * open,
                        frame.live && open > 0.6,
                    );
                }
            }
        });
    if docked {
        let open = ease(ctx.animate_bool_with_time(
            Id::new("trade_panel_open"),
            hud.trade_pick.is_some(),
            SLIDE_SECS,
        ));
        if open > 0.01 {
            let shown_pick = ctx
                .data(|d| d.get_temp::<usize>(Id::new("trade_last_pick")))
                .unwrap_or(0);
            let need = ctx
                .data(|d| d.get_temp::<f32>(Id::new("trade_need_h")))
                .unwrap_or(DOCK_H);
            let h = need
                .clamp(DOCK_MIN_H, DOCK_H)
                .min(screen.bottom() - r.top() - DOCK_GAP);
            let pr = Rect::from_min_size(pos2(r.right() + DOCK_GAP, r.top()), vec2(dock_w, h))
                .translate(vec2(-(1.0 - open) * 40.0, 0.0));
            let a = frame.alpha.clamp(0.0, 1.0) * open;
            egui::Area::new(Id::new("trade_dock"))
                .fixed_pos(pr.min)
                .order(egui::Order::Middle)
                .fade_in(false)
                .show(ctx, |ui| {
                    ui.set_min_size(pr.size());
                    let p = ui.painter().clone();
                    if let Some(s) = view.offers.get(shown_pick) {
                        detail(
                            ui,
                            &p,
                            pr,
                            shown_pick,
                            s,
                            &view,
                            hud,
                            profile,
                            a,
                            frame.live && open > 0.6,
                        );
                    }
                });
        }
    }
}

/// The head strip: portrait, trade as title, name and familiarity, and the Marks held.
fn head(p: &Painter, r: Rect, view: &TradeView, profile: &Profile, a: f32, flash: f32) {
    let pr = Rect::from_min_size(r.min, vec2(PORTRAIT, PORTRAIT));
    portrait_frame(p, pr, view.key, a);
    let x = pr.right() + 14.0;
    plate::text(
        p,
        pos2(x, r.top() + 2.0),
        Align2::LEFT_TOP,
        if view.stall {
            "Market stall"
        } else {
            view.key.job.name()
        },
        display(26.0),
        theme::GLOW,
        a,
    );
    let familiar = view.trades_done >= FAMILIAR;
    let standing = if familiar { "Familiar" } else { "Stranger" };
    let line = plate::text(
        p,
        pos2(x, r.top() + 36.0),
        Align2::LEFT_TOP,
        &format!("{}  ·  {standing}", view.name),
        body(15.0),
        theme::MUTED,
        a,
    );
    // Familiarity pips: one per trade up to Familiar, lit as they fill.
    let mut px = line.right() + 12.0;
    let py = line.center().y;
    for i in 0..FAMILIAR {
        let lit = familiar || i < view.trades_done;
        let c = pos2(px, py);
        let rgb = if lit { theme::EMBER } else { theme::RULE };
        diamond(p, c, 4.0, plate::col(rgb, a));
        px += 12.0;
    }
    // The Marks held, top right, with a little pop when a trade has just gone through.
    let marks = profile.inventory.count(MARK);
    let pop = if flash < 0.4 {
        1.0 + 0.25 * (1.0 - flash / 0.4)
    } else {
        1.0
    };
    let slot = Rect::from_center_size(
        pos2(r.right() - 22.0, r.top() + 22.0),
        vec2(40.0, 40.0) * pop,
    );
    let mut sp = p.clone();
    sp.multiply_opacity(a);
    paint_slot(
        &sp,
        slot,
        Some(&Stack::Material {
            key: MARK,
            count: 1,
        }),
        false,
        None,
        false,
    );
    plate::text(
        p,
        pos2(slot.left() - 8.0, slot.center().y - 6.0),
        Align2::RIGHT_CENTER,
        &marks.to_string(),
        display(24.0),
        GOLD,
        a,
    );
    plate::text(
        p,
        pos2(slot.left() - 8.0, slot.center().y + 14.0),
        Align2::RIGHT_CENTER,
        "Hearth Marks",
        body(13.0),
        theme::FAINT,
        a,
    );
    p.line_segment(
        [
            pos2(r.left(), r.top() + HEAD_H),
            pos2(r.right(), r.top() + HEAD_H),
        ],
        Stroke::new(1.0, plate::col(theme::RULE, a)),
    );
}

/// The villager's face in a bevelled frame tinted by their trade's cloth.
fn portrait_frame(p: &Painter, r: Rect, key: VillagerKey, a: f32) {
    let tint = orvale_core::villagers::look::tunic(key.job);
    plate::fill_bevel(p, r, CUT, plate::col(mix(theme::NIGHT, tint, 0.25), a));
    plate::stroke_bevel(p, r, CUT, plate::col(mix(theme::EMBER_SOFT, tint, 0.3), a));
    let pic: Portrait = portrait(key);
    let inner = r.shrink(5.0);
    let cell = (inner.width() / pic.w as f32)
        .min(inner.height() / pic.h as f32)
        .floor()
        .max(1.0);
    let size = vec2(cell * pic.w as f32, cell * pic.h as f32);
    let o = pos2(inner.center().x - size.x / 2.0, inner.bottom() - size.y).round();
    for row in 0..pic.h {
        for col in 0..pic.w {
            if let Some(rgb) = pic.px[row * pic.w + col] {
                let c = Rect::from_min_size(
                    o + vec2(col as f32 * cell, row as f32 * cell),
                    vec2(cell, cell),
                );
                p.rect_filled(c, 0.0, plate::col(rgb, a));
            }
        }
    }
}

fn diamond(p: &Painter, c: egui::Pos2, r: f32, col: Color32) {
    p.add(egui::Shape::convex_polygon(
        vec![
            pos2(c.x, c.y - r),
            pos2(c.x + r, c.y),
            pos2(c.x, c.y + r),
            pos2(c.x - r, c.y),
        ],
        col,
        Stroke::NONE,
    ));
}

/// The size of an offer card: the row is filled edge to edge, and when the rows do not all fit, cards shorten so that
/// the last row in view is whole rather than cut.
fn card_size(width: f32, height: f32, cols: usize, rows: usize) -> egui::Vec2 {
    let w = ((width + CARD_GAP) / cols.max(1) as f32 - CARD_GAP).max(CARD_W);
    let shown =
        (((height + CARD_GAP) / (CARD_MIN_H + CARD_GAP)).floor()).clamp(1.0, rows.max(1) as f32);
    let h = ((height + CARD_GAP) / shown - CARD_GAP).clamp(CARD_MIN_H, CARD_H);
    vec2(w, h)
}

/// The scrolling grid of offer cards. Cards glide to their places when the column count changes.
#[allow(clippy::too_many_arguments)]
fn catalogue(
    ui: &mut Ui,
    p: &Painter,
    r: Rect,
    cols: usize,
    view: &TradeView,
    hud: &mut Hud,
    profile: &Profile,
    a: f32,
    live: bool,
) {
    let ctx = ui.ctx().clone();
    let rows = view.offers.len().div_ceil(cols);
    let size = card_size(r.width() - 10.0, r.height(), cols, rows);
    let content_h = rows as f32 * (size.y + CARD_GAP) - CARD_GAP;
    let max_scroll = (content_h - r.height()).max(0.0);
    // Wheel over the catalogue scrolls it, eased.
    let hover = ui.interact(r, Id::new("trade_catalogue"), Sense::hover());
    if live && hover.hovered() {
        let wheel = ctx.input(|i| i.smooth_scroll_delta.y);
        hud.trade_scroll = (hud.trade_scroll - wheel).clamp(0.0, max_scroll);
    }
    hud.trade_scroll = hud.trade_scroll.clamp(0.0, max_scroll);
    let scroll = ctx.animate_value_with_time(Id::new("trade_scroll_eased"), hud.trade_scroll, 0.12);
    let clip = r.intersect(p.clip_rect());
    let cp = p.with_clip_rect(clip);
    for (i, s) in view.offers.iter().enumerate() {
        let (row, col) = (i / cols, i % cols);
        let tx = r.left() + col as f32 * (size.x + CARD_GAP);
        let ty = r.top() + row as f32 * (size.y + CARD_GAP);
        let id = Id::new(("trade_card", view.id, i));
        let x = ctx.animate_value_with_time(id.with("x"), tx, GLIDE_SECS);
        let y = ctx.animate_value_with_time(id.with("y"), ty, GLIDE_SECS) - scroll;
        let cr = Rect::from_min_size(pos2(x, y), size);
        if !cr.intersects(clip) {
            continue;
        }
        let resp = ui.interact(
            cr.intersect(clip),
            id,
            if live { Sense::click() } else { Sense::hover() },
        );
        targets::note(&ctx, cr.intersect(clip), || format!("offer/{i}"));
        let picked = hud.trade_pick == Some(i);
        let hot = ctx.animate_bool_with_time(id.with("hot"), resp.hovered() || picked, 0.12);
        // Cards fade up one after another when the menu opens.
        let born = ctx.animate_bool_with_time(id.with("born"), true, 0.18 + i as f32 * 0.035);
        card(
            &cp,
            cr.translate(vec2(0.0, -2.0 * hot + (1.0 - born) * 10.0)),
            s,
            picked,
            hot,
            a * born,
        );
        if resp.clicked() {
            hud.trade_pick = if picked { None } else { Some(i) };
            hud.cues.push(if picked {
                Event::PageTurn
            } else {
                Event::SlotClick
            });
        }
        // Right-click trades one; shift right-click trades as many as stock, purse and bag allow.
        if resp.secondary_clicked() {
            let all = ctx.input(|i| i.modifiers.shift);
            hud.trade_request = Some((i, all));
        }
        if resp.hovered() {
            if let Some(pos) = resp.hover_pos() {
                let give = stack_of(s.offer.give.0, s.offer.give.1);
                let name = orvale_core::gameplay::tip::content(&give)
                    .map_or_else(|| s.offer.give.0.to_string(), |c| c.name);
                let held = profile.inventory.count(s.offer.give.0);
                let ok = if held >= s.offer.give.1 { "&a" } else { "&c" };
                let extra = [
                    String::new(),
                    format!(
                        "&7Cost: &f{} × {name} {ok}({held}/{})",
                        s.offer.give.1, s.offer.give.1
                    ),
                    "&^Right-click to trade one!".to_string(),
                    "&^Shift right-click to trade all!".to_string(),
                ];
                crate::hud_tip::item_tip_with(
                    &ctx,
                    &stack_of(s.offer.get.0, s.offer.get.1),
                    pos,
                    Some(profile),
                    &extra,
                );
            }
        }
    }
    // A thin scroll bar when the list runs past the bottom.
    if max_scroll > 0.0 {
        let track = Rect::from_min_max(
            pos2(r.right() - 4.0, r.top()),
            pos2(r.right() - 1.0, r.bottom()),
        );
        p.rect_filled(track, 1.5, plate::col(theme::SHADE, a * 0.8));
        let k = r.height() / content_h;
        let h = (track.height() * k).max(24.0);
        let t = scroll / max_scroll;
        let thumb = Rect::from_min_size(
            pos2(track.left(), track.top() + (track.height() - h) * t),
            vec2(3.0, h),
        );
        p.rect_filled(thumb, 1.5, plate::col(theme::EMBER_SOFT, a));
    }
}

/// One offer card: what you get in a slot, its price under it, and its state (locked, sold out, too dear).
fn card(p: &Painter, r: Rect, s: &Shown, picked: bool, hot: f32, a: f32) {
    let o = &s.offer;
    let dim = if s.locked || s.left == 0 { 0.45 } else { 1.0 };
    let face = mix(theme::PANEL, theme::PANEL_HI, hot);
    plate::fill_bevel(p, r, CUT, plate::col(face, a));
    let edge = if picked {
        theme::GLOW
    } else if o.deep {
        mix(theme::EMBER_PRESSED, theme::EMBER, hot)
    } else {
        mix(theme::RULE, theme::STROKE, hot)
    };
    plate::stroke_bevel(p, r, CUT, plate::col(edge, a));
    if picked {
        plate::stroke_bevel(
            p,
            r.expand(2.0),
            CUT + 1.0,
            plate::col(theme::EMBER, a * 0.5),
        );
    }
    let mut sp = p.clone();
    sp.multiply_opacity(a * dim);
    let side = (r.height() - 36.0).min(SLOT);
    let slot = Rect::from_min_size(
        pos2(
            r.center().x - side / 2.0,
            r.top() + (r.height() - side - 24.0) / 3.0,
        ),
        vec2(side, side),
    );
    paint_slot(
        &sp,
        slot,
        Some(&stack_of(o.get.0, o.get.1)),
        false,
        None,
        false,
    );
    // The price: the item paid with, small, and how many.
    let mini = Rect::from_min_size(
        pos2(
            r.center().x - 30.0,
            r.bottom() - 24.0 - (r.height() - side - 24.0) / 3.0,
        ),
        vec2(24.0, 24.0),
    );
    paint_slot(&sp, mini, Some(&stack_of(o.give.0, 1)), false, None, false);
    let ink = if s.affordable { theme::CREAM } else { RED };
    plate::text(
        p,
        pos2(mini.right() + 5.0, mini.center().y),
        Align2::LEFT_CENTER,
        &format!("×{}", o.give.1),
        body(15.0),
        ink,
        a * dim.max(0.7),
    );
    if s.locked {
        ribbon(p, r, slot.bottom(), "FAMILIAR", theme::EMBER, a);
    } else if s.left == 0 {
        ribbon(p, r, slot.bottom(), "SOLD OUT", RED, a);
    }
}

/// A band across a card, over the foot of its slot, with a short word on it.
fn ribbon(p: &Painter, r: Rect, y: f32, word: &str, rgb: [u8; 3], a: f32) {
    let band = Rect::from_center_size(pos2(r.center().x, y - 3.0), vec2(r.width() - 4.0, 12.0));
    p.rect_filled(band, 0.0, plate::col(theme::NIGHT, a * 0.85));
    plate::text(
        p,
        band.center(),
        Align2::CENTER_CENTER,
        word,
        body(10.0),
        rgb,
        a,
    );
}

/// The detail panel for offer `i`: the item large, its attributes and words, the exchange, stock and Trade.
#[allow(clippy::too_many_arguments)]
fn detail(
    ui: &mut Ui,
    p: &Painter,
    r: Rect,
    i: usize,
    s: &Shown,
    view: &TradeView,
    hud: &mut Hud,
    profile: &Profile,
    a: f32,
    live: bool,
) {
    let o = &s.offer;
    let get = stack_of(o.get.0, o.get.1);
    let rar = rarity::of(&get);
    // Everything stays inside the panel; a short Pack gets the compact layout.
    let p = &p.with_clip_rect(r.intersect(p.clip_rect()));
    let compact = r.height() < 330.0
        && !ui
            .ctx()
            .data(|d| d.get_temp::<bool>(Id::new("trade_docked")))
            .unwrap_or(false);
    plate::fill_bevel(p, r, CUT, plate::col(theme::NIGHT, a * 0.92));
    plate::stroke_bevel(
        p,
        r,
        CUT,
        plate::col(mix(theme::RULE, rar.colour(), 0.35), a),
    );
    // Close mark, top right.
    let close = Rect::from_center_size(pos2(r.right() - 16.0, r.top() + 16.0), vec2(22.0, 22.0));
    let cresp = ui.interact(
        close,
        Id::new("trade_close"),
        if live { Sense::click() } else { Sense::hover() },
    );
    let cx = if cresp.hovered() {
        theme::GLOW
    } else {
        theme::FAINT
    };
    let k = 5.0;
    let s1 = Stroke::new(1.5, plate::col(cx, a));
    p.line_segment(
        [close.center() + vec2(-k, -k), close.center() + vec2(k, k)],
        s1,
    );
    p.line_segment(
        [close.center() + vec2(-k, k), close.center() + vec2(k, -k)],
        s1,
    );
    if cresp.clicked() {
        hud.trade_pick = None;
        hud.cues.push(Event::PageTurn);
    }
    let mut y = r.top() + if compact { 10.0 } else { 14.0 };
    let x = r.left() + if compact { 12.0 } else { 16.0 };
    let w = r.width() - if compact { 24.0 } else { 32.0 };
    let bs = if compact { 48.0 } else { 84.0 };
    // The item, large, with a soft pulse right after a trade.
    let pulse = if hud.trade_flash < 0.5 {
        (1.0 - hud.trade_flash / 0.5) * 0.12
    } else {
        0.0
    };
    let big = Rect::from_min_size(pos2(x, y), vec2(bs, bs));
    let mut sp = p.clone();
    sp.multiply_opacity(a);
    paint_slot(
        &sp,
        big.expand(bs * pulse * 0.5),
        Some(&get),
        false,
        None,
        false,
    );
    let c = tip::content_for(&get, Some(profile));
    let name = c
        .as_ref()
        .map_or_else(|| o.get.0.to_string(), |c| c.name.clone());
    let tx = big.right() + 12.0;
    // The name shrinks to fit the room left of the close mark.
    let room = r.right() - 30.0 - tx;
    let mut size = if compact { 18.0 } else { 22.0 };
    while size > 12.0
        && p.layout_no_wrap(name.clone(), display(size), Color32::WHITE)
            .size()
            .x
            > room
    {
        size -= 1.0;
    }
    plate::text(
        p,
        pos2(tx, y + 2.0),
        Align2::LEFT_TOP,
        &name,
        display(size),
        rar.colour(),
        a,
    );
    let kind = c.as_ref().map_or(String::new(), |c| c.footer.clone());
    let ky = y + size + 8.0;
    plate::text(
        p,
        pos2(tx, ky),
        Align2::LEFT_TOP,
        &kind,
        body(12.0),
        theme::FAINT,
        a,
    );
    if o.get.1 > 1 {
        plate::text(
            p,
            pos2(tx, ky + 16.0),
            Align2::LEFT_TOP,
            &format!("{} in the bundle", o.get.1),
            body(13.0),
            theme::MUTED,
            a,
        );
    }
    y = big.bottom().max(ky + 32.0) + if compact { 8.0 } else { 14.0 };
    // The exchange block is pinned to the bottom; attributes and words fill what is left above it.
    let row_h = if compact { 34.0 } else { 40.0 };
    let btn_h = if compact { 30.0 } else { 38.0 };
    let bottom_block = btn_h + 12.0 + 22.0 + 24.0 + row_h * 2.0;
    let limit = r.bottom() - bottom_block;
    // The height this offer needs, so a docked panel can fit its content with no blank space (read next frame).
    {
        let mut need = y - r.top() + bottom_block;
        if let Some(c) = c.as_ref() {
            if !c.stat_lines.is_empty() {
                need += 22.0 + 20.0 * c.stat_lines.len() as f32 + 6.0;
            }
            let words: Vec<&String> = c
                .lines
                .iter()
                .filter(|l| !l.trim().is_empty())
                .take(3)
                .collect();
            if !words.is_empty() {
                for l in words {
                    need += p
                        .layout(strip_codes(l), body(14.0), Color32::WHITE, w)
                        .size()
                        .y
                        + 2.0;
                }
                need += 6.0;
            }
        }
        ui.ctx()
            .data_mut(|d| d.insert_temp(Id::new("trade_need_h"), need));
    }
    // Attributes: the tooltip's stat rows.
    if let Some(c) = c.as_ref() {
        if !c.stat_lines.is_empty() {
            section(p, x, y, w, "Attributes", a);
            y += 22.0;
            let mut rp = p.clone();
            rp.multiply_opacity(a);
            for (n, (stat, value)) in c.stat_lines.iter().enumerate() {
                if y + 20.0 > limit {
                    break;
                }
                let k = ease(ui.ctx().animate_bool_with_time(
                    Id::new(("trade_stat", i, n)),
                    true,
                    0.2 + n as f32 * 0.05,
                ));
                let info = stat.info();
                let amount = vec![(
                    orvale_core::stats::amount_text(*stat, *value),
                    colour(orvale_core::stats::colour(*stat)),
                )];
                stat_row(
                    &rp,
                    x - (1.0 - k) * 8.0,
                    y,
                    stat.icon(),
                    x + 22.0,
                    info.name,
                    colour(orvale_core::profile_page::tint(info.name)),
                    &amount,
                    x + w,
                );
                y += 20.0;
            }
            y += 6.0;
        }
        let words: Vec<&String> = c
            .lines
            .iter()
            .filter(|l| !l.trim().is_empty())
            .take(3)
            .collect();
        if !words.is_empty() {
            for l in words {
                let g = p.layout(strip_codes(l), body(14.0), plate::col(theme::MUTED, a), w);
                let h = g.size().y;
                if y + h > limit {
                    break;
                }
                p.galley(pos2(x, y), g, Color32::WHITE);
                y += h + 2.0;
            }
            y += 6.0;
        }
    }
    // The exchange: what you give (with what you hold) and what you get.
    y = limit;
    section(p, x, y, w, "The trade", a);
    y += 24.0;
    let held = profile.inventory.count(o.give.0);
    exchange_row(
        p,
        x,
        y,
        w,
        "You give",
        &stack_of(o.give.0, o.give.1),
        Some((held, o.give.1)),
        a,
    );
    y += row_h;
    exchange_row(p, x, y, w, "You get", &get, None, a);
    // Stock pips and the note, above the button.
    let by = r.bottom() - 12.0 - btn_h;
    let mut px = x;
    plate::text(
        p,
        pos2(px, by - 18.0),
        Align2::LEFT_CENTER,
        "Stock",
        body(13.0),
        theme::FAINT,
        a,
    );
    px += 44.0;
    for n in 0..STOCK {
        let lit = n < s.left;
        diamond(
            p,
            pos2(px, by - 18.0),
            4.0,
            plate::col(if lit { GREEN } else { theme::RULE }, a),
        );
        px += 11.0;
    }
    if let Some((text, ok, t)) = hud.trade_note.as_ref() {
        let k = (1.0 - (t - NOTE_SECS + 0.6).max(0.0) / 0.6).clamp(0.0, 1.0);
        plate::text(
            p,
            pos2(x + w, by - 18.0 - (t * 6.0).min(4.0)),
            Align2::RIGHT_CENTER,
            text,
            body(14.0),
            if *ok { GREEN } else { RED },
            a * k,
        );
    }
    let can = !s.locked && s.left > 0 && s.affordable;
    let label = if s.locked {
        format!("Familiar after {} trades", FAMILIAR)
    } else if s.left == 0 {
        "Sold out".to_string()
    } else if !s.affordable {
        "Not enough".to_string()
    } else {
        "Trade".to_string()
    };
    let br = Rect::from_min_size(pos2(x, by), vec2(w, btn_h));
    if button(ui, p, br, &label, can, a, live) {
        hud.trade_request = Some((i, false));
    }
    let _ = view;
}

fn section(p: &Painter, x: f32, y: f32, w: f32, label: &str, a: f32) {
    let t = plate::text(
        p,
        pos2(x, y),
        Align2::LEFT_TOP,
        label,
        display(15.0),
        theme::EMBER_SOFT,
        a,
    );
    p.line_segment(
        [
            pos2(t.right() + 8.0, t.center().y),
            pos2(x + w, t.center().y),
        ],
        Stroke::new(1.0, plate::col(theme::RULE, a)),
    );
}

/// A row: a label, the item in a small slot, its name, and (for what you give) held / needed in green or red.
#[allow(clippy::too_many_arguments)]
fn exchange_row(
    p: &Painter,
    x: f32,
    y: f32,
    w: f32,
    label: &str,
    stack: &Stack,
    held: Option<(u32, u32)>,
    a: f32,
) {
    plate::text(
        p,
        pos2(x, y + 16.0),
        Align2::LEFT_CENTER,
        label,
        body(13.0),
        theme::FAINT,
        a,
    );
    let slot = Rect::from_min_size(pos2(x + 62.0, y), vec2(32.0, 32.0));
    let mut sp = p.clone();
    sp.multiply_opacity(a);
    paint_slot(&sp, slot, Some(stack), false, None, false);
    let name = tip::content(stack).map_or(String::new(), |c| c.name);
    let n = match stack {
        Stack::Material { count, .. } => *count,
        Stack::Gear(_) => 1,
    };
    // The held count sits at the right edge; the name gets the room between and is cut with an ellipsis.
    let count = held.map(|(have, need)| format!("{have}/{need}"));
    let count_w = count.as_ref().map_or(0.0, |c| {
        p.layout_no_wrap(c.clone(), body(13.0), Color32::WHITE)
            .size()
            .x
            + 8.0
    });
    let room = (x + w - count_w - (slot.right() + 8.0)).max(10.0);
    let mut words = format!("{n} × {name}");
    while words.chars().count() > 3
        && p.layout_no_wrap(words.clone(), body(14.0), Color32::WHITE)
            .size()
            .x
            > room
    {
        words.pop();
        while words.ends_with('…') || words.ends_with(' ') {
            words.pop();
        }
        words.push('…');
    }
    plate::text(
        p,
        pos2(slot.right() + 8.0, y + 16.0),
        Align2::LEFT_CENTER,
        &words,
        body(14.0),
        theme::CREAM,
        a,
    );
    if let Some((have, need)) = held {
        plate::text(
            p,
            pos2(x + w, y + 16.0),
            Align2::RIGHT_CENTER,
            &format!("{have}/{need}"),
            body(13.0),
            if have >= need { GREEN } else { RED },
            a,
        );
    }
}

/// The colour codes (`&a`, `&l`) a tooltip line may carry, dropped for plain text.
fn strip_codes(s: &str) -> String {
    let mut out = String::new();
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        if (c == '&' || c == '§') && it.peek().is_some_and(|n| n.is_ascii_alphanumeric()) {
            it.next();
            continue;
        }
        out.push(c);
    }
    out
}

/// A bevelled button in the menus' style. Returns whether it was clicked while `enabled` and `live`.
fn button(
    ui: &mut Ui,
    p: &Painter,
    r: Rect,
    label: &str,
    enabled: bool,
    a: f32,
    live: bool,
) -> bool {
    let id = Id::new("trade_button");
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
    let face = if enabled {
        mix(theme::EMBER_PRESSED, theme::EMBER, hover)
    } else {
        theme::PANEL
    };
    plate::fill_bevel(p, r, CUT, plate::col(face, a));
    plate::stroke_bevel(
        p,
        r,
        CUT,
        plate::col(if enabled { theme::GLOW } else { theme::RULE }, a),
    );
    let ink = if enabled { theme::NIGHT } else { theme::FAINT };
    plate::text(
        p,
        r.center(),
        Align2::CENTER_CENTER,
        label,
        display(18.0),
        ink,
        a,
    );
    resp.clicked()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_pack_shows_whole_rows() {
        // Two rows in the height a 720p Pack leaves: both whole, edge to edge.
        let c = card_size(486.0, 152.0, 5, 2);
        assert!(2.0 * c.y + CARD_GAP <= 152.01, "{c:?}");
        assert!((5.0 * c.x + 4.0 * CARD_GAP - 486.0).abs() < 0.01, "{c:?}");
        // Room to spare keeps the full card.
        assert_eq!(card_size(486.0, 400.0, 5, 2).y, CARD_H);
        assert_eq!(card_size(486.0, 20.0, 5, 0).y, CARD_MIN_H);
    }
}
