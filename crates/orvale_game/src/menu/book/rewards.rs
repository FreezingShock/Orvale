//! The reward page: the last page down a Collections or Skills trail. A milestone slot (Coal III) or a level slot
//! (Mining 10) opens it.
//!
//! On the left, the step's big icon edged in its status colour (reached green, next yellow, later red), arrows either
//! side that step to the one before or after, and the progress bar under it. On the right, under a section title,
//! every reward on its own row: stat boosts with their icons, recipes (a click opens the recipe in the viewer),
//! Hearth XP, a named unlock and the skill's per-level bonus. Data: `orvale_core::hub::rewards`.

use super::*;
use orvale_core::hub::rewards::{self, Of, Row};
use terrane_app::hud::pack;
use terrane_app::menu::tooltip as tip;

const BIG: f32 = 64.0;
const ARROW_W: f32 = 22.0;
const ARROW_H: f32 = 40.0;
const LEFT_W: f32 = 176.0;
const GAP_X: f32 = 20.0;
const ROW_H: f32 = 21.0;
/// Tooltip indices for the recipe rows.
const RECIPE_TIP: usize = 400;

/// Where Back goes from a reward page: the material's milestones, or the skill's levels on the right half.
pub fn parent(of: Of) -> BookPage {
    match of {
        Of::Milestone(key, _) => BookPage::Material(key),
        Of::Level(s, n) => BookPage::Track(s, u8::from(n > skills::PAGE_LEVELS as u8)),
        Of::Tier(k, _) => BookPage::Mob(k),
        Of::Bestiary(_) => BookPage::BeastMilestones,
    }
}

#[allow(clippy::too_many_arguments)]
pub fn view(
    ui: &mut Ui,
    inner: Rect,
    book: &Book,
    profile: &Profile,
    of: Of,
    rp: f32,
    nav: &mut Nav,
    tips: &mut Tips,
) {
    let Some(v) = rewards::view(of, profile) else {
        nav.to = Some(BookPage::Main);
        return;
    };
    let cas = Cascade::new(rp, 4, RISE);
    let (chip_k, chip_v) = match of {
        Of::Milestone(..) => ("Milestone", format!("{} / {}", v.index + 1, v.count)),
        Of::Level(..) => ("Level", format!("{} / {}", v.index + 1, v.count)),
        Of::Tier(..) => ("Tier", format!("{} / {}", v.index + 1, v.count)),
        Of::Bestiary(..) => ("Milestone", format!("{} / {}", v.index + 1, v.count)),
    };
    let h = head(
        ui,
        inner,
        book,
        &v.title,
        false,
        &[(chip_k, chip_v)],
        v.sprite,
        rp,
        Some(v.status.colour()),
    );
    if h.icon_on {
        *tips = Some((
            h.icon,
            HEAD_ICON,
            Tip {
                tag2: None,
                counts: Vec::new(),
                bar2: None,
                bar_rgb: None,
                sprite: v.sprite,
                name: v.title.clone(),
                tag: v.status.label().into(),
                blurb: v.blurb.clone(),
                lines: Vec::new(),
                hint: "You are on this page".into(),
                accent: Some(v.status.colour()),
                item: v.item.clone(),
                bar: None,
                rewards: Vec::new(),
            },
        ));
    }
    let top = inner.top() + HEAD_H + HEAD_GAP + 6.0;
    let bottom = inner.bottom() - FOOT_H - 4.0;
    let right_w = (inner.width() - LEFT_W - GAP_X).min(280.0);
    let x0 = inner.center().x - (LEFT_W + GAP_X + right_w) / 2.0;
    step_column(
        ui,
        of,
        &v,
        Rect::from_min_max(Pos2::new(x0, top), Pos2::new(x0 + LEFT_W, bottom)),
        cas.at(1),
        nav,
    );
    let list = Rect::from_min_max(
        Pos2::new(x0 + LEFT_W + GAP_X, top),
        Pos2::new(x0 + LEFT_W + GAP_X + right_w, bottom),
    );
    reward_list(ui, book, &v, list, cas.at(2), nav, tips);
    footer(ui, inner, parent(of), nav, cas.at(3));
}

/// The big icon with its arrows, the status line and the bar.
fn step_column(ui: &Ui, of: Of, v: &rewards::View, r: Rect, b: Beat, nav: &mut Nav) {
    let p = faded(ui.painter(), b);
    let r = r.translate(Vec2::new(0.0, b.rise));
    let big = Rect::from_center_size(
        Pos2::new(r.center().x, r.top() + BIG / 2.0 + 2.0),
        Vec2::splat(BIG),
    );
    let face = raised(
        &p,
        big,
        Look {
            status: Some(v.status.colour()),
            warm: v.status == rewards::Status::Reached,
            ..Look::default()
        },
    );
    match &v.item {
        Some(stack) => paint_icon(
            &p,
            Rect::from_center_size(face.center(), Vec2::splat(42.0)),
            stack,
        ),
        None => {
            let s = sprite_size(3.2);
            sprite(
                &p,
                v.sprite,
                face.center() - Vec2::splat(s / 2.0),
                3.2,
                false,
            );
        }
    }
    // The arrows either side step to the milestone or level before and after; an end has none.
    for (dir, x) in [(-1, big.left() - 10.0 - ARROW_W), (1, big.right() + 10.0)] {
        let Some(to) = rewards::step(of, dir) else {
            continue;
        };
        let rect = Rect::from_min_size(
            Pos2::new(x, big.center().y - ARROW_H / 2.0),
            Vec2::new(ARROW_W, ARROW_H),
        );
        let (resp, hot, on) = hover(ui, Id::unique(("reward_step", dir)), rect, false);
        let f = raised(
            &p,
            rect,
            Look {
                hot,
                press: resp.is_pointer_button_down_on(),
                small: true,
                ..Look::default()
            },
        );
        let c = f.center();
        let ink = col(if on { theme::GLOW } else { theme::CREAM }, 1.0);
        let s = Stroke::new(2.5_f32, ink);
        let d = dir as f32;
        p.line_segment(
            [c + Vec2::new(-3.0 * d, -6.0), c + Vec2::new(3.0 * d, 0.0)],
            s,
        );
        p.line_segment(
            [c + Vec2::new(3.0 * d, 0.0), c + Vec2::new(-3.0 * d, 6.0)],
            s,
        );
        if resp.clicked() {
            nav.to = Some(BookPage::Reward(to));
        }
    }
    let mut y = big.bottom() + DROP + 9.0;
    plate::text(
        &p,
        Pos2::new(r.center().x, y + 6.0),
        Align2::CENTER_CENTER,
        v.status.label(),
        display_font(14.0),
        v.status.colour(),
        1.0,
    );
    y += 18.0;
    let (label, have, need) = &v.bar;
    let bar_r = Rect::from_min_size(
        Pos2::new(r.left() + 10.0, y),
        Vec2::new(r.width() - 20.0, 8.0),
    );
    bar(&p, bar_r, *have as f32 / (*need).max(1) as f32);
    y += 16.0;
    plate::text(
        &p,
        Pos2::new(r.center().x, y),
        Align2::CENTER_CENTER,
        &format!("{label}: {have} / {need}"),
        body_font(11.5),
        theme::FAINT,
        1.0,
    );
}

/// "Rewards" and its rows.
#[allow(clippy::too_many_arguments)]
fn reward_list(
    ui: &Ui,
    book: &Book,
    v: &rewards::View,
    r: Rect,
    b: Beat,
    nav: &mut Nav,
    tips: &mut Tips,
) {
    let p = faded(ui.painter(), b);
    let r = r.translate(Vec2::new(0.0, b.rise));
    crate::hud_tip_bar::heading_divider(
        &p,
        r.left(),
        r.right(),
        r.top(),
        "&6Rewards",
        orvale_core::chat_palette::Chat::Gold.rgb(),
        1.0,
    );
    let mut y = r.top() + 26.0;
    for (i, row) in v.rows.iter().enumerate() {
        if y + ROW_H > r.bottom() + 2.0 {
            break;
        }
        match row {
            Row::Stat { stat, name, amount } => {
                let rgb = orvale_core::profile_page::tint(stat.info().name);
                let c = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                tip::stat_row(
                    &p,
                    r.left(),
                    y,
                    stat.icon(),
                    r.left() + tip::ICON_BOX + tip::ICON_GAP,
                    name,
                    c,
                    &[(
                        format!("+{}", crate::hud_tip_bar::commas(u64::from(*amount))),
                        c,
                    )],
                    r.right(),
                );
            }
            Row::StatGain { stat, name, amount } => {
                let rgb = orvale_core::profile_page::tint(stat.info().name);
                let c = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                tip::stat_row(
                    &p,
                    r.left(),
                    y,
                    stat.icon(),
                    r.left() + tip::ICON_BOX + tip::ICON_GAP,
                    name,
                    c,
                    &[(
                        format!("+{}", crate::hud_tip_bar::commas(u64::from(*amount))),
                        c,
                    )],
                    r.right(),
                );
            }
            Row::StatStep {
                stat,
                name,
                from,
                to,
            } => {
                let rgb = orvale_core::profile_page::tint(stat.info().name);
                crate::hud_tip_compare::paint_step_row(
                    &p,
                    r.left(),
                    y,
                    stat.icon(),
                    r.left() + tip::ICON_BOX + tip::ICON_GAP,
                    name,
                    Color32::from_rgb(rgb[0], rgb[1], rgb[2]),
                    *from,
                    *to,
                    r.right(),
                );
            }
            Row::HearthXpStep { from, to } => {
                crate::hud_tip_compare::paint_hearth_xp_step_row(
                    &p,
                    r.left(),
                    y,
                    r.left() + tip::ICON_BOX + tip::ICON_GAP,
                    *from,
                    *to,
                    r.right(),
                );
            }
            Row::HearthXpRow(n) => {
                crate::hud_tip_compare::paint_hearth_xp_row(
                    &p,
                    r.left(),
                    y,
                    r.left() + tip::ICON_BOX + tip::ICON_GAP,
                    *n,
                    r.right(),
                );
            }
            Row::Recipe { key, name } => {
                let line = Rect::from_min_size(
                    Pos2::new(r.left() - 3.0, y - 1.0),
                    Vec2::new(r.width() + 6.0, ROW_H - 1.0),
                );
                let (resp, hot, on) = hover(
                    ui,
                    Id::unique(("reward_recipe", *key)),
                    line,
                    book.tip == Some(RECIPE_TIP + i),
                );
                if hot > 0.01 {
                    plate::fill_bevel(&p, line, SHARP_CUT, col(theme::GLOW, 0.08 * hot));
                }
                if let Some(stack) =
                    orvale_core::hub::viewer::resolve(key).map(orvale_core::hub::viewer::stack_of)
                {
                    paint_icon(
                        &p,
                        Rect::from_min_size(Pos2::new(r.left() - 1.0, y - 1.0), Vec2::splat(18.0)),
                        &stack,
                    );
                }
                let g = crate::hud_tip::tagged_galley(
                    &p,
                    &format!("&9{name} &7Recipe"),
                    tip::LINE_SIZE,
                    f32::INFINITY,
                    theme::CREAM,
                );
                p.galley(
                    Pos2::new(r.left() + tip::ICON_BOX + tip::ICON_GAP, y + 1.0),
                    g,
                    Color32::WHITE,
                );
                plate::text(
                    &p,
                    Pos2::new(r.right(), y + 8.0),
                    Align2::RIGHT_CENTER,
                    "View \u{203A}",
                    body_font(11.5),
                    if on { theme::GLOW } else { theme::FAINT },
                    1.0,
                );
                if on {
                    *tips = Some((
                        line,
                        RECIPE_TIP + i,
                        Tip {
                            tag2: None,
                            counts: Vec::new(),
                            bar2: None,
                            bar_rgb: None,
                            sprite: "recipes",
                            name: name.clone(),
                            tag: "Recipe".into(),
                            blurb: "Unlocked by this step.".into(),
                            lines: Vec::new(),
                            hint: "Click to open it in the Recipe Book".into(),
                            accent: None,
                            item: orvale_core::hub::viewer::resolve(key)
                                .map(orvale_core::hub::viewer::stack_of),
                            bar: None,
                            rewards: Vec::new(),
                        },
                    ));
                }
                if resp.clicked() {
                    if let Some(k) = orvale_core::hub::viewer::resolve(key) {
                        nav.to = Some(BookPage::Item(k));
                    }
                }
            }
            Row::HearthXp(n) => {
                sprite(&p, "level", Pos2::new(r.left(), y), 1.15, false);
                let g = crate::hud_tip::tagged_galley(
                    &p,
                    &format!("&8+&b{n} Hearth XP"),
                    tip::LINE_SIZE,
                    f32::INFINITY,
                    theme::CREAM,
                );
                p.galley(
                    Pos2::new(r.left() + tip::ICON_BOX + tip::ICON_GAP, y + 1.0),
                    g,
                    Color32::WHITE,
                );
            }
            Row::Unlock(text) => {
                sprite(&p, "talismans", Pos2::new(r.left(), y), 1.15, false);
                let g = crate::hud_tip::tagged_galley(
                    &p,
                    &format!("&7Milestone: &6{text}"),
                    tip::LINE_SIZE,
                    r.right() - r.left() - 24.0,
                    theme::CREAM,
                );
                p.galley(
                    Pos2::new(r.left() + tip::ICON_BOX + tip::ICON_GAP, y + 1.0),
                    g,
                    Color32::WHITE,
                );
            }
            Row::Line { sprite: icon, text } => {
                sprite(&p, icon, Pos2::new(r.left(), y), 1.15, false);
                let g = crate::hud_tip::tagged_galley(
                    &p,
                    text,
                    tip::LINE_SIZE,
                    r.right() - r.left() - 24.0,
                    theme::CREAM,
                );
                p.galley(
                    Pos2::new(r.left() + tip::ICON_BOX + tip::ICON_GAP, y + 1.0),
                    g,
                    Color32::WHITE,
                );
            }
            Row::Bonus(text) => {
                sprite(&p, "skills", Pos2::new(r.left(), y), 1.15, false);
                let g = crate::hud_tip::tagged_galley(
                    &p,
                    &format!("&a{text} &7each level"),
                    tip::LINE_SIZE,
                    r.right() - r.left() - 24.0,
                    theme::CREAM,
                );
                p.galley(
                    Pos2::new(r.left() + tip::ICON_BOX + tip::ICON_GAP, y + 1.0),
                    g,
                    Color32::WHITE,
                );
            }
        }
        y += ROW_H;
    }
    // What the step asks, under the rewards when there is room.
    if y + 30.0 < r.bottom() {
        let g = crate::hud_tip::tagged_galley(&p, &v.blurb, 11.5, r.width(), theme::FAINT);
        p.galley(Pos2::new(r.left(), y + 8.0), g, Color32::WHITE);
    }
}
