//! The Companions page: the pen on the left and the companion at your side on the right.
//!
//! The pen works like the Talismans pouch (it is the same pouch, switched with `Profile::pouch`): no slots, sorted
//! rarest first, companions go in by shift-click or a drop anywhere on it and fly to their place. A click on a
//! companion brings it to your side (or sends it back); a shift-click or a drag takes it out to the Pack.
//!
//! The right side shows the one at your side: its model on a raised plate edged in its rarity, its name, level and
//! skill, the XP bar to the next level, its stats at that level and its two perks, open in green or locked with the
//! level they open at. Data: `orvale_core::gameplay::companion`.

use super::*;
use orvale_core::gameplay::companion::{self, Companion, MAX_LEVEL};
use orvale_core::gameplay::profile::Pouch;
use orvale_core::gameplay::rarity;
use orvale_core::gameplay::slots::Slot as HudSlot;
use orvale_core::stats::Stat;
use terrane_app::menu::tooltip as tip;

/// Companions in a row, and the icon size and pitch inside the pen.
const PER_ROW: usize = 4;
const ICON: f32 = 42.0;
const STEP: f32 = 50.0;
const PEN_PAD: f32 = 12.0;
const HINT_H: f32 = 16.0;
const PEN_W: f32 = PER_ROW as f32 * STEP + 2.0 * PEN_PAD - (STEP - ICON);
/// The side column beside the pen.
const GAP_X: f32 = 18.0;
const SIDE_W: f32 = 276.0;
const BIG: f32 = 56.0;
const ROW_H: f32 = 17.0;
/// How fast a companion slides to its new place (seconds).
const SLIDE_TIME: f32 = 0.18;
/// The options block under the side column: a hairline, then one row per option.
const OPT_ROW: f32 = 16.0;
const OPTS_H: f32 = 7.0 + 2.0 * OPT_ROW;
/// The gold of the ring round the companion at your side.
const SIDE_GOLD: Rgb = [0xF6, 0xCB, 0x52];

/// Draws the Companions page: the header with the pen's capacity, the pen, the side column and the foot.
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
    profile.pouch = Pouch::Companions;
    let spec = tile_spec(Tile::Pets, profile);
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
    let pen = &profile.companions;
    talismans::capacity_pill(ui, inner, hud, "PEN", pen.len(), pen.capacity(), cas.at(0));
    let top = inner.top() + HEAD_H + HEAD_GAP;
    let bottom = inner.bottom() - FOOT_H;
    let x0 = inner.center().x - (PEN_W + GAP_X + SIDE_W) / 2.0;
    pen_view(ui, hud, profile, x0, top, bottom, cas.at(1));
    let side = Rect::from_min_max(
        Pos2::new(x0 + PEN_W + GAP_X, top),
        Pos2::new(x0 + PEN_W + GAP_X + SIDE_W, bottom - 6.0 - OPTS_H),
    );
    side_view(ui, profile, side, cas.at(2));
    let opts = Rect::from_min_max(
        Pos2::new(side.left(), side.bottom()),
        Pos2::new(side.right(), bottom - 6.0),
    );
    options_view(ui, profile, opts, cas.at(2));
    footer(ui, inner, BookPage::Main, nav, cas.at(3));
}

/// Which companion a dragged or held stack is, if one is coming from outside the pen.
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
        Stack::Gear(g) if companion::is_companion(g) => Some(g),
        _ => None,
    }
}

/// The pen: a plate with the companions in sorted order, the one at your side ringed in gold, and a hint along the
/// bottom.
#[allow(clippy::too_many_arguments)]
fn pen_view(
    ui: &mut Ui,
    hud: &mut Hud,
    profile: &mut Profile,
    x0: f32,
    top: f32,
    bottom: f32,
    b: Beat,
) {
    let live = live(ui);
    let ctx = ui.ctx().clone();
    let rows = profile.companions.capacity().div_ceil(PER_ROW).max(2);
    let grid_h = rows as f32 * STEP - (STEP - ICON);
    let pen_h = (bottom - top - 6.0).max(PEN_PAD + grid_h + 6.0 + HINT_H);
    let p = faded(ui.painter(), b);
    let pen = Rect::from_min_size(Pos2::new(x0, top + b.rise), Vec2::new(PEN_W, pen_h));
    let want = incoming(hud).cloned();
    let room = !profile.companions.is_full();
    let edge = match (&want, room) {
        (Some(_), true) => theme::EMBER,
        (Some(_), false) => [0xD9, 0x5F, 0x5A],
        _ => theme::RULE,
    };
    plate::fill_bevel(&p, pen, CUT, col(theme::SHADE, 0.9));
    plate::stroke_bevel(&p, pen, CUT, col(edge, 1.0));
    let resp = ui.interact(pen, Id::unique("companion_pen"), sense(ui));
    if live {
        hud.pouch_now = Some(pen);
        if resp.clicked() && terrane_app::hud::hand_held(hud) {
            terrane_app::hud::hand_click(&ctx, hud, profile, HudSlot::Pouch, pen, false);
        }
    }

    let items: Vec<_> = profile.companions.items().to_vec();
    let mut hint: Option<&str> = None;
    let mut rects: Vec<(HudSlot, Rect)> = Vec::new();
    for (i, gear) in items.iter().enumerate() {
        let nth = items[..i].iter().filter(|g| g.item == gear.item).count();
        let goal = Pos2::new(
            pen.left() + PEN_PAD + (i % PER_ROW) as f32 * STEP,
            pen.top() + PEN_PAD + (i / PER_ROW) as f32 * STEP,
        );
        let id = Id::unique(("pen_item", gear.item, nth));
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
            if r.clicked() {
                let shift = ctx.input(|i| i.modifiers.shift);
                if terrane_app::hud::hand_held(hud) {
                    terrane_app::hud::hand_click(&ctx, hud, profile, slot, rect, false);
                } else if shift {
                    terrane_app::hud::shift_click(&ctx, hud, profile, slot);
                } else {
                    // A plain click brings it to your side, or sends it back to the pen.
                    profile.companions.toggle(i);
                    hud.cues.push(orvale_core::sound::Event::SlotClick);
                }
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
        let at_side = profile.companions.items().get(i) == Some(gear)
            && profile.companions.active_key() == Some(gear.item);
        let hot = live && r.hovered() && hud.drag.is_none();
        if at_side {
            // A gold bevel round the one at your side, under its glow.
            let ring = rect.expand(3.0);
            plate::fill_bevel(&p, ring, SHARP_CUT, col(SIDE_GOLD, 0.10));
            plate::stroke_bevel(&p, ring, SHARP_CUT, col(SIDE_GOLD, 0.95));
        }
        talismans::draw_piece(&p, hud, rect, slot, gear, false, hot);
        // Its level in the corner, in the number font.
        let level = profile.companions.level_of(gear.item);
        p.text(
            Pos2::new(rect.right() + 1.0, rect.bottom() + 1.0),
            Align2::RIGHT_BOTTOM,
            level.to_string(),
            super::super::look::number_font(15.0),
            col(if at_side { SIDE_GOLD } else { theme::CREAM }, 1.0),
        );
        if hot {
            hud.tip = Some(Stack::Gear(gear.clone()));
            hint = Some(if at_side {
                "Click to send it back to the pen"
            } else {
                "Click to bring it to your side"
            });
        }
    }
    // Empty places as faint dots.
    for k in items.len()..profile.companions.capacity() {
        let c = Pos2::new(
            pen.left() + PEN_PAD + (k % PER_ROW) as f32 * STEP + ICON / 2.0,
            pen.top() + PEN_PAD + (k / PER_ROW) as f32 * STEP + ICON / 2.0,
        );
        p.rect_filled(
            Rect::from_center_size(c, Vec2::splat(3.0)),
            0.0,
            col(theme::RULE, 0.8),
        );
    }
    if live {
        hud.slots.extend(rects);
        hud.slots.push((HudSlot::Pouch, pen));
    }
    let hint = hint.unwrap_or(match (&want, room) {
        (Some(_), true) => "Drop to add",
        (Some(_), false) => "The pen is full",
        (None, _) if items.is_empty() => "Shift-click or drag companions in",
        (None, _) => "Shift-click or drag to take one out",
    });
    plate::text(
        &p,
        Pos2::new(pen.center().x, pen.bottom() - HINT_H / 2.0 - 4.0),
        Align2::CENTER_CENTER,
        hint,
        body_font(12.0),
        if want.is_some() && !room {
            [0xD9, 0x5F, 0x5A]
        } else {
            theme::FAINT
        },
        1.0,
    );
}

/// The companion at your side: model, name, level, XP bar, stats and perks. With nobody there, a line saying how to
/// pick one.
fn side_view(ui: &Ui, profile: &Profile, r: Rect, b: Beat) {
    let p = faded(ui.painter(), b);
    let r = r.translate(Vec2::new(0.0, b.rise));
    // No section title here: the page is short, and the gold ring in the pen already says who is at your side.
    let top = r.top() + 2.0;
    let pen = &profile.companions;
    let found = pen
        .active()
        .and_then(|g| companion::of(g.item).map(|c| (g.clone(), c)));
    let Some((gear, c)) = found else {
        let line = if pen.is_empty() {
            "Nobody yet. Befriend a companion at the Workbench with its favourite treats, then put it in the pen."
        } else {
            "Nobody at your side. Click a companion in the pen to bring it along: its stats count while it is here."
        };
        let g = crate::hud_tip::tagged_galley(
            &p,
            &format!("&7{line}"),
            tip::LINE_SIZE,
            r.width(),
            theme::CREAM,
        );
        p.galley(Pos2::new(r.left(), top + 4.0), g, Color32::WHITE);
        return;
    };
    let rar = rarity::of_gear(&gear);
    let big = Rect::from_min_size(Pos2::new(r.left(), top), Vec2::splat(BIG));
    let face = raised(
        &p,
        big,
        Look {
            status: Some(rar.colour()),
            warm: true,
            ..Look::default()
        },
    );
    paint_icon(
        &p,
        Rect::from_center_size(face.center(), Vec2::splat(BIG * 0.86)),
        &Stack::Gear(gear.clone()),
    );
    // Name, then the rarity and skill line, then the level and the XP bar.
    let tx = big.right() + 12.0;
    let tw = r.right() - tx;
    plate::text(
        &p,
        Pos2::new(tx, top + 9.0),
        Align2::LEFT_CENTER,
        companion::name(c),
        display_font(17.0),
        rar.colour(),
        1.0,
    );
    let g = crate::hud_tip::tagged_galley(
        &p,
        &format!("&7{} &8\u{00B7} &7{} XP", rar.name(), c.skill.name()),
        11.5,
        tw,
        theme::CREAM,
    );
    p.galley(Pos2::new(tx, top + 19.0), g, Color32::WHITE);
    let (level, into, need) = companion::progress(pen.xp_of(c.key), c.rarity);
    plate::text(
        &p,
        Pos2::new(tx, top + 41.0),
        Align2::LEFT_CENTER,
        "Lv",
        body_font(12.0),
        theme::FAINT,
        1.0,
    );
    p.text(
        Pos2::new(tx + 18.0, top + 41.0),
        Align2::LEFT_CENTER,
        level.to_string(),
        super::super::look::number_font(20.0),
        col(theme::CREAM, 1.0),
    );
    let bar_r = Rect::from_min_size(Pos2::new(tx + 44.0, top + 37.0), Vec2::new(tw - 44.0, 8.0));
    let label = if need == 0 {
        bar(&p, bar_r, 1.0);
        format!("Max level {MAX_LEVEL}")
    } else {
        bar(&p, bar_r, into as f32 / need as f32);
        format!("{into} / {need} XP to Lv {}", level + 1)
    };
    plate::text(
        &p,
        Pos2::new(tx + 44.0, top + 53.0),
        Align2::LEFT_CENTER,
        &label,
        body_font(11.0),
        theme::FAINT,
        1.0,
    );
    // Stats at this level (perks added in), one to a row, then the perks on one line.
    let mut y = big.bottom() + 6.0;
    let rows = summed(c, level);
    for (stat, value) in &rows {
        // Room is kept for the perks line, which can wrap to two lines on a short window.
        if y + ROW_H > r.bottom() - 2.0 * ROW_H {
            break;
        }
        let rgb = orvale_core::profile_page::tint(stat.info().name);
        let cl = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
        tip::stat_row(
            &p,
            r.left(),
            y,
            stat.icon(),
            r.left() + tip::ICON_BOX + tip::ICON_GAP,
            stat.info().name,
            cl,
            &[(orvale_core::stats::amount_text(*stat, *value), cl)],
            r.right(),
        );
        y += ROW_H;
    }
    y += 2.0;
    let perks: Vec<String> = c
        .perks
        .iter()
        .map(|perk| {
            if level >= perk.level {
                format!("&a{}", perk.name)
            } else {
                format!("&8{} &7Lv {}", perk.name, perk.level)
            }
        })
        .collect();
    let g = crate::hud_tip::tagged_galley(
        &p,
        &format!("&7Perks: {}", perks.join(" &8\u{00B7} ")),
        tip::LINE_SIZE,
        r.width(),
        theme::CREAM,
    );
    p.galley(
        Pos2::new(r.left(), y.min(r.bottom() - g.size().y) + 1.0),
        g,
        Color32::WHITE,
    );
}

/// A companion's stat rows at `level`, perks added into their stat.
fn summed(c: &Companion, level: u32) -> Vec<(Stat, f32)> {
    let mut rows: Vec<(Stat, f32)> = Vec::new();
    for (stat, value, _) in companion::lines_at(c, level) {
        match rows.iter_mut().find(|(s, _)| *s == stat) {
            Some((_, v)) => *v += value,
            None => rows.push((stat, value)),
        }
    }
    rows
}

/// The world options for the companion at your side, one row each: label on the left, choices on the right, the
/// picked one gold, a hovered one lighter gold, the rest gray (the Options rows' rule). They change at once and are
/// saved with the pen (`companion::Show`).
fn options_view(ui: &mut Ui, profile: &mut Profile, r: Rect, b: Beat) {
    let p = faded(ui.painter(), b);
    let r = r.translate(Vec2::new(0.0, b.rise));
    p.line_segment(
        [
            Pos2::new(r.left(), r.top() + 3.0),
            Pos2::new(r.right(), r.top() + 3.0),
        ],
        Stroke::new(1.0, col(theme::RULE, 0.8)),
    );
    let show = &mut profile.companions.show;
    // (label, choices, the value, whether the first choice means true). Size stores `small`, so its first is false.
    let rows: [(&str, [&str; 2], &mut bool, bool); 4] = [
        ("World", ["Shown", "Hidden"], &mut show.visible, true),
        ("Side", ["Right", "Left"], &mut show.right, true),
        ("Size", ["Normal", "Small"], &mut show.small, false),
        ("Motion", ["Bob", "Still"], &mut show.bob, true),
    ];
    // Two options to a row, each in half the column, so the block costs two rows of the side column, not four.
    let half = (r.width() - 16.0) / 2.0;
    let font = body_font(11.5);
    for (i, (label, choices, value, first_is_true)) in rows.into_iter().enumerate() {
        let left = r.left() + (i % 2) as f32 * (half + 16.0);
        let y = r.top() + 7.0 + OPT_ROW * ((i / 2) as f32 + 0.5);
        plate::text(
            &p,
            Pos2::new(left, y),
            Align2::LEFT_CENTER,
            label,
            font.clone(),
            theme::FAINT,
            1.0,
        );
        let mut x = left + half;
        for (ci, text) in choices.iter().enumerate().rev() {
            let means = (ci == 0) == first_is_true;
            let w = p
                .layout_no_wrap(text.to_string(), font.clone(), Color32::WHITE)
                .size()
                .x;
            let hit =
                Rect::from_min_max(Pos2::new(x - w - 3.0, y - 7.0), Pos2::new(x + 2.0, y + 7.0));
            let resp = ui.interact(
                hit,
                ui.id().with(("companion_opt", i, ci)),
                egui::Sense::click(),
            );
            if resp.clicked() {
                *value = means;
            }
            let ink = if *value == means {
                theme::EMBER
            } else if resp.hovered() {
                theme::GLOW
            } else {
                theme::STONE
            };
            plate::text(
                &p,
                Pos2::new(x, y),
                Align2::RIGHT_CENTER,
                text,
                font.clone(),
                ink,
                1.0,
            );
            x -= w + 8.0;
        }
    }
}
