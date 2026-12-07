//! The Your Profile page. Worn gear sits in two columns of four, the armour column first and the trinket column
//! beside it, with no gap. The player's preview sits in the space between the gear and the skills. Each skill is one
//! slot with its icon. Hovering a skill lists its attributes at the cursor, and clicking opens that skill's page.
//! It draws with the Hearthbook's own header, slots, label panels and footer.

use super::*;
use orvale_core::buttons::Skill;
use orvale_core::gameplay::item::Gear;
use orvale_core::profile_page::{self, Attribute};

/// The vertical gap between gear slots.
const GEAR_ROW_GAP: f32 = 8.0;
/// The gap between skill slots.
const SKILL_GAP: f32 = 8.0;
/// A sharp label panel's height.
const LABEL_H: f32 = 24.0;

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

/// Draws the Your Profile page and returns nothing; a click on a skill or Back moves the book through `nav`.
pub(super) fn view(
    ui: &mut Ui,
    inner: Rect,
    book: &Book,
    profile: &Profile,
    rp: f32,
    nav: &mut Nav,
) {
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
    let top = inner.top() + HEAD_H + 14.0;
    let bottom = inner.bottom() - FOOT_H - 8.0;
    let body_h = bottom - top - LABEL_H - 10.0;

    // Gear block at the left: the armour column, then the trinket column flush against it. Each slot is sized so
    // four rows fit the body.
    let gear_s = ((body_h - 3.0 * GEAR_ROW_GAP) / 4.0).clamp(24.0, 52.0);
    let gear_x = inner.left() + 16.0;
    let gear_w = gear_s * 2.0;
    label_panel(
        &p,
        Rect::from_min_size(Pos2::new(gear_x, top), Vec2::new(gear_w, LABEL_H)),
        "GEAR",
    );
    let gear_top = top + LABEL_H + 10.0;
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

    // Skills block at the right: one row of six slots under an ATTRIBUTES panel, sized to the width left over.
    let skills_x = gear_x + gear_w + 56.0;
    let skills_right = inner.right() - 16.0;
    let skill_s = ((skills_right - skills_x - 5.0 * SKILL_GAP) / 6.0).clamp(36.0, 72.0);
    let skills_w = skill_s * 6.0 + SKILL_GAP * 5.0;
    label_panel(
        &p,
        Rect::from_min_size(Pos2::new(skills_x, top), Vec2::new(skills_w, LABEL_H)),
        "ATTRIBUTES",
    );
    let skills_top = top + LABEL_H + 10.0;
    for (i, (skill, key, name)) in SKILLS.iter().enumerate() {
        let at = Pos2::new(skills_x + i as f32 * (skill_s + SKILL_GAP), skills_top);
        let level = profile_page::level(profile, *skill);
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

    // The preview space: a sharp frame between the two blocks, where the player's figure is drawn.
    let pv_left = gear_x + gear_w + 12.0;
    let pv_right = skills_x - 12.0;
    if pv_right > pv_left + 20.0 {
        let frame = Rect::from_min_max(Pos2::new(pv_left, top), Pos2::new(pv_right, bottom));
        p.rect_stroke(
            frame,
            0.0,
            Stroke::new(1.0_f32, col(theme::RULE, 1.0)),
            egui::StrokeKind::Inside,
        );
    }

    footer(ui, inner, BookPage::Main, nav, Beat::SHOWN);
}

/// A sharp label panel with a caption, in the Hearthbook's shade and rule colours.
fn label_panel(p: &Painter, rect: Rect, caption: &str) {
    p.rect_filled(rect, 0.0, col(theme::SHADE, 0.95));
    p.rect_stroke(
        rect,
        0.0,
        Stroke::new(1.0_f32, col(theme::RULE, 1.0)),
        egui::StrokeKind::Inside,
    );
    plate::text(
        p,
        rect.center(),
        Align2::CENTER_CENTER,
        caption,
        display_font(13.0),
        theme::EMBER,
        1.0,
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
            small: true,
            big: false,
            accent: None,
        },
    );
    let s = sprite_size(PX_BANNER);
    sprite(
        p,
        icon,
        Pos2::new(face.center().x - s / 2.0, face.center().y - s / 2.0),
        PX_BANNER,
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
    // The icon sits centred in the upper part of the slot; the level sits along the bottom. The name is in the
    // hover list, since a slot this narrow cannot hold a name.
    let s = sprite_size(PX_BANNER);
    sprite(
        p,
        icon,
        Pos2::new(
            face.center().x - s / 2.0,
            face.top() + (face.height() - 14.0 - s) / 2.0,
        ),
        PX_BANNER,
        level == 0,
    );
    plate::text(
        p,
        Pos2::new(face.center().x, face.bottom() - 7.0),
        Align2::CENTER_CENTER,
        &format!("Lv {level}"),
        body_font(11.0),
        if hot > 0.0 { theme::GLOW } else { theme::FAINT },
        1.0,
    );
    let attrs = profile_page::lines(skill);
    if resp.clicked() {
        nav.to = Some(BookPage::Tile(Tile::Skills));
    }
    resp.on_hover_ui_at_pointer(|ui| attribute_tip(ui, name, level, attrs));
}

/// The hover list for a skill: its name and level, then each attribute with its value at that level.
fn attribute_tip(ui: &mut Ui, name: &str, level: u32, attrs: &[Attribute]) {
    ui.set_min_width(240.0);
    ui.label(
        egui::RichText::new(format!("{name} Attributes"))
            .font(display_font(15.0))
            .color(col(theme::GLOW, 1.0)),
    );
    ui.separator();
    for a in attrs {
        ui.horizontal(|ui| {
            ui.label(a.name);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(profile_page::text(*a, level));
            });
        });
    }
    ui.add_space(4.0);
    ui.label(egui::RichText::new("Click to open this skill's page.").italics());
}
