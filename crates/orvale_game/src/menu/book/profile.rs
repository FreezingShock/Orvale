//! The Your Profile page. Worn gear sits in two columns of four, the armour column first and the trinket column
//! beside it, with no gap. The player's preview sits in the space between the gear and the skills. Each skill is one
//! slot with its icon. Hovering a skill lists its attributes at the cursor, and clicking opens that skill's page.
//! It draws with the Hearthbook's own header, slots, label panels and footer.

use super::*;
use orvale_core::buttons::Skill;
use orvale_core::gameplay::item::Gear;
use orvale_core::hub::accent;
use orvale_core::profile_page::{self, Attribute};

/// The vertical gap between gear slots.
const GEAR_ROW_GAP: f32 = 4.0;
/// Gear slots match the inventory's slot size.
const GEAR_S: f32 = 50.0;
/// The gap between skill slots.
const SKILL_GAP: f32 = 8.0;
/// A sharp label panel's height.
const LABEL_H: f32 = 14.0;

/// The armour column, top to bottom: helmet, chestplate, leggings, boots.
const ARMOUR_ICONS: [&str; 4] = [
    "gear_helmet",
    "gear_chestplate",
    "gear_leggings",
    "gear_boots",
];
/// The trinket column, top to bottom, after SkyBlock's accessory slots: necklace, cloak, belt, gloves.
const TRINKET_ICONS: [&str; 4] = [
    "trinket_necklace",
    "trinket_cloak",
    "trinket_belt",
    "trinket_gloves",
];
/// The six skill slots: General first, then the five skills.
const SKILLS: [(Skill, &str, &str); 6] = [
    (Skill::General, "skill_general", "General"),
    (Skill::Combat, "skill_combat", "Combat"),
    (Skill::Mining, "skill_mining", "Mining"),
    (Skill::Foraging, "skill_foraging", "Foraging"),
    (Skill::Farming, "skill_farming", "Farming"),
    (Skill::Fishing, "skill_fishing", "Fishing"),
];

/// The figure's cutout: its width, and the gap that separates it from the gear and from the skills.
const FIG_W: f32 = 112.0;
const FIG_GAP: f32 = 12.0;

/// Draws the Your Profile page. A click on a skill or Back moves the book through `nav`. It returns the cutout the
/// player figure stands in, in screen points, for the Pack to draw the dwarf there.
pub(super) fn view(
    ui: &mut Ui,
    inner: Rect,
    book: &Book,
    profile: &Profile,
    rp: f32,
    nav: &mut Nav,
) -> Rect {
    let p = ui.painter().clone();
    // A one-line header keeps the body tall enough for four gear rows in the Hearthbook's frame.
    let _ = head(
        ui,
        inner,
        book,
        Tile::Profile.name(),
        false,
        &[],
        Tile::Profile.key(),
        rp,
        None,
    );
    let top = inner.top() + HEAD_H + 6.0;
    let bottom = inner.bottom() - FOOT_H - 8.0;
    let body_h = bottom - top - LABEL_H - 6.0;

    // Gear block at the left: the armour column, then the trinket column flush against it. Each slot is sized so
    // four rows fit the body.
    // Each gear slot is the inventory slot size (GEAR_S). The Pack has room for four rows (see PROFILE_ROOM).
    let gear_avail = bottom - (top + LABEL_H + 6.0) - 3.0 * GEAR_ROW_GAP;
    let gear_s = GEAR_S;
    debug_assert!(
        gear_avail >= 4.0 * gear_s,
        "the Pack is tall enough for four gear rows"
    );
    let _ = body_h;
    let gear_x = inner.left() + 16.0;
    let gear_w = gear_s * 2.0;
    label_panel(
        &p,
        Rect::from_min_size(Pos2::new(gear_x, top), Vec2::new(gear_w, LABEL_H)),
        "GEAR",
    );
    let gear_top = top + LABEL_H + 6.0;
    for (i, key) in ARMOUR_ICONS.iter().enumerate() {
        let at = Pos2::new(gear_x, gear_top + i as f32 * (gear_s + GEAR_ROW_GAP));
        let worn = profile.equipment.armour[i].as_ref();
        gear_slot(
            ui,
            &p,
            Rect::from_min_size(at, Vec2::splat(gear_s)),
            key,
            worn,
            Id::new(("pf_armour", i)),
        );
    }
    for (i, key) in TRINKET_ICONS.iter().enumerate() {
        let at = Pos2::new(
            gear_x + gear_s,
            gear_top + i as f32 * (gear_s + GEAR_ROW_GAP),
        );
        let worn = profile.equipment.accessories[i].as_ref();
        gear_slot(
            ui,
            &p,
            Rect::from_min_size(at, Vec2::splat(gear_s)),
            key,
            worn,
            Id::new(("pf_trinket", i)),
        );
    }

    // The figure's cutout: a sharp frame as tall as the gear, between the gear and the skills. The Pack draws the
    // dwarf inside it, so the frame stays clear.
    let gear_bottom = gear_top + 4.0 * gear_s + 3.0 * GEAR_ROW_GAP;
    let fig_x = gear_x + gear_w + FIG_GAP;
    let fig = Rect::from_min_max(Pos2::new(fig_x, top), Pos2::new(fig_x + FIG_W, gear_bottom));
    p.rect_stroke(
        fig,
        0.0,
        Stroke::new(1.0_f32, col(theme::RULE, 1.0)),
        egui::StrokeKind::Inside,
    );

    // Skills block at the right: a 3 by 2 grid of slots under an ATTRIBUTES panel, sized to the width left over.
    let region_left = fig.right() + FIG_GAP;
    let region_right = inner.right() - 16.0;
    let skill_s = ((region_right - region_left - 2.0 * SKILL_GAP) / 3.0).clamp(36.0, 72.0);
    let skills_w = skill_s * 3.0 + SKILL_GAP * 2.0;
    let skills_x = region_left + ((region_right - region_left) - skills_w) / 2.0;
    label_panel(
        &p,
        Rect::from_min_size(Pos2::new(skills_x, top), Vec2::new(skills_w, LABEL_H)),
        "ATTRIBUTES",
    );
    let skills_top = top + LABEL_H + 6.0;
    for (i, (skill, key, name)) in SKILLS.iter().enumerate() {
        let (col, row) = (i % 3, i / 3);
        let at = Pos2::new(
            skills_x + col as f32 * (skill_s + SKILL_GAP),
            skills_top + row as f32 * (skill_s + SKILL_GAP),
        );
        let level = profile_page::level(profile, *skill);
        // A capture preset with `tip<n>` opens that skill's card without a pointer, so the look can be checked headless.
        if book.tip == Some(i) {
            let r = Rect::from_min_size(at, Vec2::splat(skill_s));
            attribute_tip(
                ui.ctx(),
                r.right_top(),
                *skill,
                name,
                level,
                profile_page::lines(*skill),
            );
        }
        skill_slot(
            ui,
            &p,
            Rect::from_min_size(at, Vec2::splat(skill_s)),
            key,
            name,
            *skill,
            level,
            nav,
        );
    }

    // Stat totals under the skills, on one line so it fits the panel: the base plus every worn and held piece.
    let totals = orvale_core::stats::totals(profile);
    let tot_y = skills_top + 2.0 * (skill_s + SKILL_GAP) + 6.0;
    let cells = [
        (
            Some(orvale_core::stats::Stat::Health),
            orvale_core::stats::line_text(
                orvale_core::stats::Stat::Health,
                totals.get(orvale_core::stats::Stat::Health),
            ),
        ),
        (
            Some(orvale_core::stats::Stat::Defense),
            orvale_core::stats::line_text(
                orvale_core::stats::Stat::Defense,
                totals.get(orvale_core::stats::Stat::Defense),
            ),
        ),
        (None, format!("EHP {:.0}", totals.effective_health())),
    ];
    // The Back and Close buttons sit on the same line at the figure's foot, so the row starts after them.
    let row_x = skills_x + 46.0;
    let cell_w = (skills_w - 46.0) / cells.len() as f32;
    for (c, (stat, text)) in cells.iter().enumerate() {
        let x = row_x + c as f32 * cell_w;
        // Each total takes its attribute's colour, so Health reads red and Defense green on the row too.
        let hue = match stat {
            Some(stat) => profile_page::tint(stat.name()),
            None => theme::CREAM,
        };
        p.text(
            Pos2::new(x, tot_y + 7.0),
            Align2::LEFT_CENTER,
            text,
            egui::FontId::proportional(11.0),
            col(hue, 1.0),
        );
    }
    // Every total, not only the three on the row: hover the row for the full list, with the set attributes.
    let row_rect = Rect::from_min_size(Pos2::new(row_x, tot_y), Vec2::new(skills_w - 46.0, 16.0));
    ui.interact(row_rect, Id::new("pf_totals"), egui::Sense::hover())
        .on_hover_ui(|ui| {
            ui.label(egui::RichText::new("All totals").strong());
            for row in orvale_core::stats::REGISTRY {
                let value = totals.get(row.stat);
                if value == 0.0 && row.stat.base() == 0.0 {
                    continue;
                }
                ui.horizontal(|ui| {
                    ui.label(row.name);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(orvale_core::stats::total_text(row.stat, value));
                    });
                });
            }
        });

    footer(ui, inner, BookPage::Main, nav, Beat::SHOWN);
    fig
}

/// A sharp label panel with a caption, in the Hearthbook's shade and rule colours.
fn label_panel(p: &Painter, rect: Rect, caption: &str) {
    // A small caption over a thin rule: a heading, not a box, so it does not compete with the slots.
    plate::text(
        p,
        Pos2::new(rect.left() + 2.0, rect.center().y),
        Align2::LEFT_CENTER,
        caption,
        display_font(10.0),
        theme::EMBER,
        1.0,
    );
    p.line_segment(
        [
            Pos2::new(rect.left(), rect.bottom()),
            Pos2::new(rect.right(), rect.bottom()),
        ],
        Stroke::new(1.0_f32, col(theme::RULE, 1.0)),
    );
}

/// One gear slot: a beveled face with the worn piece's art, or the slot's silhouette greyed when empty. Hovering a
/// worn piece shows its name at the cursor.
fn gear_slot(ui: &mut Ui, p: &Painter, rect: Rect, icon: &str, worn: Option<&Gear>, id: Id) {
    let (resp, hot, _on) = hover(ui, id, rect, false);
    let face = raised(
        p,
        rect,
        Look {
            hot,
            press: resp.is_pointer_button_down_on(),
            gold: worn.is_some(),
            warm: false,
            locked: false,
            small: false,
            big: false,
            accent: None,
        },
    );
    // The art fills most of the slot, so the gear reads at a glance.
    let px = face.width() * 0.8 / 12.0;
    let s = sprite_size(px);
    sprite(
        p,
        icon,
        Pos2::new(face.center().x - s / 2.0, face.center().y - s / 2.0),
        px,
        worn.is_none(),
    );
    if let Some(gear) = worn {
        if let Some(def) = gear.def() {
            resp.on_hover_ui_at_pointer(|ui| {
                ui.label(def.name);
            });
        }
    }
}

/// One skill slot: its icon, its name and level under it, and its attribute list at the cursor on hover. A click
/// opens that skill's page.
#[allow(clippy::too_many_arguments)]
fn skill_slot(
    ui: &mut Ui,
    p: &Painter,
    rect: Rect,
    icon: &str,
    name: &str,
    skill: Skill,
    level: u32,
    nav: &mut Nav,
) {
    let id = Id::new(("pf_skill", name));
    let (resp, hot, _on) = hover(ui, id, rect, false);
    let face = raised(
        p,
        rect,
        Look {
            hot,
            press: resp.is_pointer_button_down_on(),
            gold: hot > 0.0 || level > 0,
            warm: false,
            locked: false,
            small: false,
            big: true,
            accent: accent::of_button(skill),
        },
    );
    // Bevel and shine: a bright gloss over the top half, a light inner edge on the top and left, a dark inner edge on
    // the bottom and right, and a shadow pressed in along the top, so the tile reads as a raised, pressed button.
    let inner = face.shrink(3.0);
    let gloss = Rect::from_min_max(inner.left_top(), Pos2::new(inner.right(), inner.center().y));
    p.rect_filled(gloss, 0.0, col([255, 250, 230], 0.10));
    p.rect_filled(
        Rect::from_min_size(inner.left_top(), Vec2::new(inner.width(), 3.0)),
        0.0,
        col([20, 18, 40], 0.35),
    );
    p.line_segment(
        [
            inner.left_top() + Vec2::new(1.0, 1.0),
            inner.right_top() + Vec2::new(-1.0, 1.0),
        ],
        Stroke::new(1.0_f32, col([255, 250, 230], 0.55)),
    );
    p.line_segment(
        [
            inner.left_top() + Vec2::new(1.0, 1.0),
            inner.left_bottom() + Vec2::new(1.0, -1.0),
        ],
        Stroke::new(1.0_f32, col([255, 250, 230], 0.35)),
    );
    p.line_segment(
        [
            inner.left_bottom() + Vec2::new(1.0, -1.0),
            inner.right_bottom() + Vec2::new(-1.0, -1.0),
        ],
        Stroke::new(2.0_f32, col([20, 18, 40], 0.7)),
    );
    p.line_segment(
        [
            inner.right_top() + Vec2::new(-1.0, 1.0),
            inner.right_bottom() + Vec2::new(-1.0, -1.0),
        ],
        Stroke::new(2.0_f32, col([20, 18, 40], 0.55)),
    );
    // The icon is centred in the slot, with no level label.
    let s = sprite_size(PX_BANNER);
    sprite(
        p,
        icon,
        Pos2::new(face.center().x - s / 2.0, face.center().y - s / 2.0),
        PX_BANNER,
        level == 0,
    );
    let attrs = profile_page::lines(skill);
    if resp.clicked() {
        nav.to = Some(BookPage::Tile(Tile::Skills));
    }
    if resp.hovered() {
        // The card sits beside the tile, not over it, so a click on the card cannot reach the tile and open Skills.
        let at = Pos2::new(rect.right() + 8.0, rect.top());
        attribute_tip(ui.ctx(), at, skill, name, level, attrs);
    }
}

/// The hover card for a skill: a header in the skill's accent hue, the level, then each attribute with its own
/// colour and its value at this level, and a hint. It draws with the universal tooltip plate and sits at the cursor.
fn attribute_tip(
    ctx: &Context,
    at: Pos2,
    skill: Skill,
    name: &str,
    level: u32,
    attrs: &[Attribute],
) {
    const W: f32 = 268.0;
    const PAD: f32 = 14.0;
    const ROW_H: f32 = 22.0;
    let hue = accent::of_button(skill).unwrap_or(theme::EMBER);
    let rows_top = PAD + 60.0;
    let rows_end = rows_top + attrs.len() as f32 * ROW_H;
    let hint_rule = rows_end + 6.0;
    let h = hint_rule + 34.0;

    let screen = ctx.screen_rect();
    let x = (at.x + 16.0).clamp(
        screen.left() + 8.0,
        (screen.right() - W - 8.0).max(screen.left() + 8.0),
    );
    let y = (at.y + 16.0).clamp(
        screen.top() + 8.0,
        (screen.bottom() - h - 8.0).max(screen.top() + 8.0),
    );
    let rect = Rect::from_min_size(Pos2::new(x, y), Vec2::new(W, h));

    let p = ctx.layer_painter(egui::LayerId::new(Order::Tooltip, Id::new("profile_tip")));
    terrane_app::menu::plate::tooltip_plate(&p, rect, 1.0, hue, hue);

    let left = rect.left() + PAD;
    let right = rect.right() - PAD;
    // Header: the skill's name in its hue, and its level beneath.
    plate::text(
        &p,
        Pos2::new(left, rect.top() + PAD + 10.0),
        Align2::LEFT_CENTER,
        &format!("{name} Attributes"),
        display_font(17.0),
        hue,
        1.0,
    );
    plate::text(
        &p,
        Pos2::new(left, rect.top() + PAD + 34.0),
        Align2::LEFT_CENTER,
        &format!("LEVEL {level}"),
        display_font(10.5),
        theme::STONE_LIGHT,
        1.0,
    );
    p.line_segment(
        [
            Pos2::new(left, rect.top() + PAD + 50.0),
            Pos2::new(right, rect.top() + PAD + 50.0),
        ],
        Stroke::new(1.0_f32, col(hue, 0.5)),
    );

    // One row per attribute: a diamond in its colour, the name in that colour, the value on the right.
    for (i, a) in attrs.iter().enumerate() {
        let y = rect.top() + rows_top + i as f32 * ROW_H + ROW_H / 2.0;
        let tint = profile_page::tint(a.name);
        plate::diamond(&p, Pos2::new(left + 4.0, y), 3.5, col(tint, 1.0));
        plate::text(
            &p,
            Pos2::new(left + 16.0, y),
            Align2::LEFT_CENTER,
            a.name,
            body_font(14.0),
            tint,
            1.0,
        );
        plate::text(
            &p,
            Pos2::new(right, y),
            Align2::RIGHT_CENTER,
            &profile_page::text(*a, level),
            body_font(14.0),
            theme::CREAM,
            1.0,
        );
    }

    // The hint, styled as a footer in the skill's hue.
    p.line_segment(
        [
            Pos2::new(left, rect.top() + hint_rule),
            Pos2::new(right, rect.top() + hint_rule),
        ],
        Stroke::new(1.0_f32, col(theme::RULE, 1.0)),
    );
    plate::text(
        &p,
        Pos2::new(rect.center().x, rect.top() + hint_rule + 16.0),
        Align2::CENTER_CENTER,
        "CLICK TO OPEN THIS SKILL'S PAGE",
        display_font(10.5),
        hue,
        1.0,
    );
}
