//! The Your Profile page. Worn gear sits in two columns of four, the armour column first and the trinket column
//! beside it, with no gap. The player's preview sits in the space between the gear and the skills. Each skill is one
//! slot with its icon. Hovering a skill lists its attributes at the cursor, and clicking opens that skill's page.
//! It draws with the Hearthbook's own header, slots, label panels and footer.

use super::*;
use orvale_core::buttons::Skill;
use orvale_core::gameplay::item::Gear;
use orvale_core::profile_page;
use orvale_core::stats;
use terrane_app::menu::tooltip;

/// The vertical gap between gear slots.
const GEAR_ROW_GAP: f32 = 6.0;
/// Gear slots are the Pack's slot size.
const GEAR_S: f32 = 50.0;
/// The Pack's gutter between the armour and the dwarf's frame; the equipment column touches the frame.
const FRAME_GAP: f32 = 12.0;
/// The dwarf's frame, the Pack's preview width.
const FRAME_W: f32 = 112.0;
/// How far the figure's cutout is inset from the frame, so the dwarf reads smaller than the frame.
const FIGURE_INSET_X: f32 = 10.0;
const FIGURE_INSET_Y: f32 = 30.0;
/// The gap between skill slots.
const SKILL_GAP: f32 = 8.0;
/// The attribute grid's slot size and gap, the Hearthbook's own slot size.
const ATTR_SLOT: f32 = 64.0;
const ATTR_GAP: f32 = 14.0;
/// The most columns the attribute grid shows, so a group reads as a block.
const ATTR_COLS: usize = 5;
/// A sharp label panel's height.
const LABEL_H: f32 = 14.0;

/// The armour column, top to bottom: helmet, chestplate, leggings, boots.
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

/// Draws the Your Profile page. A click on a skill or Back moves the book through `nav`. It returns the cutout the
/// player figure stands in, in screen points, for the Pack to draw the dwarf there.
pub(super) fn view(
    ui: &mut Ui,
    inner: Rect,
    book: &Book,
    hud: &mut Hud,
    profile: &Profile,
    rp: f32,
    nav: &mut Nav,
) -> Rect {
    let p = ui.painter().clone();
    let head_geo = head(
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
    // The header icon's card lists every attribute, in every category.
    // A capture preset with `tiphead` holds the card open without a pointer, as `tipN` does for the skills.
    if book.tip == Some(HEAD_ICON) || ui.rect_contains_pointer(head_geo.icon) {
        let cats = category_rows(ui.ctx(), profile);
        all_tip(ui.ctx(), head_geo.icon.right_bottom(), &cats);
    }
    let top = inner.top() + HEAD_H + 6.0;
    let bottom = inner.bottom() - FOOT_H - 8.0;
    let column_top = top + LABEL_H + 6.0;
    // The page's parts rise in one after another, as every Hearthbook page does: the gear label, the gear, the frame,
    // the skills label and skills, then the footer.
    let cas = Cascade::new(rp, 6, RISE);
    // One row, balanced: armour, the dwarf's frame, then equipment, with the skills to the right. The Pack's own
    // proportions: slots of its size, a gutter before the frame, and the equipment column touching the frame.
    let slot = GEAR_S.min((bottom - column_top - 3.0 * GEAR_ROW_GAP) / 4.0);
    let group_h = 4.0 * slot + 3.0 * GEAR_ROW_GAP;
    let gear_x = inner.left() + 16.0;
    let frame_x = gear_x + slot + FRAME_GAP;
    let trinket_x = frame_x + FRAME_W;
    let group_w = trinket_x + slot - gear_x;
    label_panel(
        &faded(&p, cas.at(0)),
        Rect::from_min_size(Pos2::new(gear_x, top), Vec2::new(group_w, LABEL_H)),
        "GEAR",
    );
    let gear_p = faded(&p, cas.at(1));
    for i in 0..4 {
        let y = column_top + i as f32 * (slot + GEAR_ROW_GAP);
        gear_slot(
            ui,
            &gear_p,
            hud,
            profile,
            Pos2::new(gear_x, y),
            slot,
            i,
            profile.equipment.armour[i].clone(),
        );
        gear_slot(
            ui,
            &gear_p,
            hud,
            profile,
            Pos2::new(trinket_x, y),
            slot,
            4 + i,
            profile.equipment.accessories[i].clone(),
        );
    }

    // The dwarf's frame: the same sharp frame as the Pack's cutout. The figure stands in a smaller cutout inside it,
    // so the dwarf reads smaller than the frame.
    let frame = Rect::from_min_size(Pos2::new(frame_x, column_top), Vec2::new(FRAME_W, group_h));
    terrane_app::hud::pack::cutout_frame(&faded(&p, cas.at(2)), frame);
    let figure = frame.shrink2(Vec2::new(FIGURE_INSET_X, FIGURE_INSET_Y));

    // The skills: a 3 by 2 grid to the right of the equipment, under an ATTRIBUTES label, centred in the group's height.
    let region_left = trinket_x + slot + 16.0;
    let region_right = inner.right() - 16.0;
    let skill_s = ((region_right - region_left - 2.0 * SKILL_GAP) / 3.0).clamp(36.0, 64.0);
    let skills_w = skill_s * 3.0 + SKILL_GAP * 2.0;
    let skills_x = region_left + ((region_right - region_left) - skills_w) / 2.0;
    label_panel(
        &faded(&p, cas.at(3)),
        Rect::from_min_size(Pos2::new(skills_x, top), Vec2::new(skills_w, LABEL_H)),
        "ATTRIBUTES",
    );
    let skills_p = faded(&p, cas.at(3));
    let grid_h = 2.0 * skill_s + SKILL_GAP;
    let skills_top = column_top + (group_h - grid_h) / 2.0;
    for (i, (skill, key, name)) in SKILLS.iter().enumerate() {
        let (col, row) = (i % 3, i / 3);
        let at = Pos2::new(
            skills_x + col as f32 * (skill_s + SKILL_GAP),
            skills_top + row as f32 * (skill_s + SKILL_GAP),
        );
        let level = orvale_core::buttons::shown_level(profile_page::level(profile, *skill));
        // A capture preset with `tip<n>` opens that skill's card without a pointer, so the look can be checked headless.
        if book.tip == Some(i) {
            let r = Rect::from_min_size(at, Vec2::splat(skill_s));
            attribute_tip(
                ui.ctx(),
                r.right_top(),
                *skill,
                name,
                level,
                &tip_rows(*skill, profile),
            );
        }
        skill_slot(
            ui,
            &skills_p,
            Rect::from_min_size(at, Vec2::splat(skill_s)),
            key,
            name,
            *skill,
            level,
            profile,
            nav,
        );
    }

    footer(ui, inner, BookPage::Main, nav, cas.at(5));
    figure
}

/// One worn-gear slot, drawn with the Pack's own slot painter so it matches the inventory's Gear and Equipment slots.
#[allow(clippy::too_many_arguments)]
fn gear_slot(
    ui: &mut Ui,
    p: &Painter,
    hud: &mut Hud,
    profile: &Profile,
    at: Pos2,
    s: f32,
    index: usize,
    worn: Option<Gear>,
) {
    let r = Rect::from_min_size(at, Vec2::splat(s));
    let (resp, _, _) = hover(ui, Id::unique(("pf_gear", index)), r, false);
    let stack = worn.map(orvale_core::gameplay::inventory::Stack::Gear);
    terrane_app::hud::paint(
        hud,
        profile,
        p,
        r,
        orvale_core::gameplay::slots::Slot::Gear(index),
        stack.as_ref(),
        false,
        None,
        resp.hovered(),
    );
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
fn skill_slot(
    ui: &mut Ui,
    p: &Painter,
    rect: Rect,
    icon: &str,
    name: &str,
    skill: Skill,
    level: u32,
    profile: &Profile,
    nav: &mut Nav,
) {
    let id = Id::unique(("pf_skill", name));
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
            accent: Some(profile_page::skill_hue(skill)),
        },
    );
    // Bevel and shine: a bright gloss over the top half, a light inner edge and a dark inner edge. The gloss and the
    // edges follow the slot's chamfered corners, so no square corner pokes past the bevel.
    let inner = face.shrink(3.0);
    let c = (CUT_BIG - 3.0).max(1.0);
    let top_half = Rect::from_min_max(inner.left_top(), Pos2::new(inner.right(), inner.center().y));
    let hp = p.with_clip_rect(top_half.intersect(p.clip_rect()));
    plate::fill_bevel(&hp, inner, c, col([255, 250, 230], 0.10));
    let band = Rect::from_min_size(inner.left_top(), Vec2::new(inner.width(), 3.0));
    let bp = p.with_clip_rect(band.intersect(p.clip_rect()));
    plate::fill_bevel(&bp, inner, c, col([20, 18, 40], 0.35));
    plate::stroke_bevel(p, inner, c, col([255, 250, 230], 0.45));
    p.line_segment(
        [
            inner.left_bottom() + Vec2::new(c, -1.0),
            inner.right_bottom() + Vec2::new(-c, -1.0),
        ],
        Stroke::new(2.0_f32, col([20, 18, 40], 0.7)),
    );
    p.line_segment(
        [
            inner.right_top() + Vec2::new(-1.0, c),
            inner.right_bottom() + Vec2::new(-1.0, -c),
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
        false,
    );
    if resp.clicked() {
        // Each attribute slot opens its own subpage, listing that group's stats.
        nav.to = Some(BookPage::Attrs(skill));
    }
    if resp.hovered() {
        // The card sits beside the tile, not over it, so a click on the card cannot reach the tile and open Skills.
        let at = Pos2::new(rect.right() + 8.0, rect.top());
        attribute_tip(ui.ctx(), at, skill, name, level, &tip_rows(skill, profile));
    }
}

/// One category's rows for its hover card: every stat it lists, with the total the profile shows.
fn tip_rows(skill: Skill, profile: &Profile) -> Vec<(stats::Stat, String)> {
    let totals = stats::totals(profile);
    stats::page_stats(skill)
        .into_iter()
        .map(|stat| (stat, stats::total_text(stat, totals.get(stat))))
        .collect()
}

/// The header card's cache: the rows as built, and the totals' fingerprint they were built from.
#[derive(Clone)]
struct CategoryRows {
    key: u64,
    categories: Vec<(Skill, Vec<(stats::Stat, String)>)>,
}

/// Every category's rows for the header card. They are rebuilt only when a total changes: the cache lives in egui's
/// memory, keyed by the totals' fingerprint, so hovering the header costs a lookup, not a rebuild.
fn category_rows(ctx: &Context, profile: &Profile) -> Vec<(Skill, Vec<(stats::Stat, String)>)> {
    let totals = stats::totals(profile);
    let key = totals.fingerprint();
    let id = Id::unique("profile_category_rows");
    if let Some(cached) = ctx.data(|d| d.get_temp::<CategoryRows>(id)) {
        if cached.key == key {
            return cached.categories;
        }
    }
    let categories: Vec<(Skill, Vec<(stats::Stat, String)>)> = stats::all_categories()
        .into_iter()
        .map(|(skill, list)| {
            let rows = list
                .into_iter()
                .map(|stat| (stat, stats::total_text(stat, totals.get(stat))))
                .collect();
            (skill, rows)
        })
        .collect();
    ctx.data_mut(|d| {
        d.insert_temp(
            id,
            CategoryRows {
                key,
                categories: categories.clone(),
            },
        )
    });
    categories
}

/// The header's hover card: every category and its stats, in two balanced columns, so the whole list fits on screen.
fn all_tip(ctx: &Context, at: Pos2, cats: &[(Skill, Vec<(stats::Stat, String)>)]) {
    const W: f32 = 560.0;
    const PAD: f32 = 14.0;
    const GAP: f32 = 22.0;
    const LABEL_H: f32 = 24.0;
    const SECTION_GAP: f32 = 10.0;
    const HEAD_H: f32 = 40.0;
    let inner_w = W - 2.0 * PAD;
    let col_w = (inner_w - GAP) / 2.0;
    // Each category goes to the shorter column, in order, so the two columns end at about the same height.
    let mut heights = [0.0_f32; 2];
    let mut cols: [Vec<usize>; 2] = [Vec::new(), Vec::new()];
    for (i, (_, rows)) in cats.iter().enumerate() {
        let c = if heights[0] <= heights[1] { 0 } else { 1 };
        cols[c].push(i);
        heights[c] += LABEL_H + rows.len() as f32 * tooltip::ROW_H + SECTION_GAP;
    }
    let h = PAD + HEAD_H + heights[0].max(heights[1]) + PAD;
    let hue = profile_page::skill_hue(Skill::General);
    let pointer = ctx.input(|i| i.pointer.latest_pos()).unwrap_or(at);
    let origin = tooltip::follow_pos(
        ctx,
        Id::unique("profile_all_tip"),
        pointer,
        Vec2::new(W, h),
        Vec2::new(16.0, 16.0),
    );
    let rect = Rect::from_min_size(origin, Vec2::new(W, h));
    let p = ctx.layer_painter(egui::LayerId::new(
        Order::Tooltip,
        Id::unique("profile_all_tip"),
    ));
    plate::tooltip_plate(&p, rect, 1.0, hue, hue);
    let left = rect.left() + PAD;
    tooltip::header(
        &p,
        left,
        rect.top() + PAD,
        inner_w,
        None,
        plate::col(hue, 1.0),
        "Your Attributes",
        plate::col(hue, 1.0),
        None,
    );
    let top = rect.top() + PAD + HEAD_H;
    for (c, col) in cols.iter().enumerate() {
        let x0 = left + c as f32 * (col_w + GAP);
        let mut y = top;
        for &i in col {
            let (skill, rows) = &cats[i];
            let sh = profile_page::skill_hue(*skill);
            let label = SKILLS
                .iter()
                .find(|(s, _, _)| s == skill)
                .map_or("General", |(_, _, name)| *name);
            plate::text(
                &p,
                Pos2::new(x0, y + LABEL_H / 2.0),
                Align2::LEFT_CENTER,
                label,
                display_font(11.0),
                sh,
                1.0,
            );
            tooltip::rule(&p, x0, y + LABEL_H, col_w, plate::col(sh, 0.5));
            y += LABEL_H;
            for (stat, value) in rows {
                let c = stats::colour(*stat);
                let amount = vec![(value.clone(), plate::col(c, 1.0))];
                tooltip::stat_row(
                    &p,
                    x0,
                    y,
                    stat.icon(),
                    x0 + 26.0,
                    stat.name(),
                    plate::col(c, 1.0),
                    &amount,
                    x0 + col_w,
                );
                y += tooltip::ROW_H;
            }
            y += SECTION_GAP;
        }
    }
}

/// The hover card for a skill: a header with the skill's mark, the level, then each attribute as a stat row (its
/// icon, its name in its colour, the value with a `+`), and a footer hint. It uses the shared tooltip toolkit and
/// follows the pointer.
fn attribute_tip(
    ctx: &Context,
    at: Pos2,
    skill: Skill,
    name: &str,
    level: u32,
    rows: &[(stats::Stat, String)],
) {
    const W: f32 = 268.0;
    const PAD: f32 = 14.0;
    let hue = profile_page::skill_hue(skill);
    let inner_w = W - 2.0 * PAD;
    let rows_top = PAD + 62.0;
    let rows_end = rows_top + rows.len() as f32 * tooltip::ROW_H;
    let hint_rule = rows_end + 6.0;
    let h = hint_rule + 34.0;
    let pointer = ctx.input(|i| i.pointer.latest_pos()).unwrap_or(at);
    let origin = tooltip::follow_pos(
        ctx,
        Id::unique("profile_attr_tip"),
        pointer,
        Vec2::new(W, h),
        Vec2::new(16.0, 16.0),
    );
    let rect = Rect::from_min_size(origin, Vec2::new(W, h));
    let p = ctx.layer_painter(egui::LayerId::new(
        Order::Tooltip,
        Id::unique("profile_tip"),
    ));
    plate::tooltip_plate(&p, rect, 1.0, hue, hue);
    let left = rect.left() + PAD;
    let right = rect.right() - PAD;
    tooltip::header(
        &p,
        left,
        rect.top() + PAD,
        inner_w,
        None,
        plate::col(hue, 1.0),
        &format!("{name} Attributes"),
        plate::col(hue, 1.0),
        None,
    );
    plate::text(
        &p,
        Pos2::new(left, rect.top() + PAD + 36.0),
        Align2::LEFT_CENTER,
        &format!("LEVEL {level}"),
        display_font(10.5),
        theme::STONE_LIGHT,
        1.0,
    );
    tooltip::rule(
        &p,
        left,
        rect.top() + PAD + 52.0,
        inner_w,
        plate::col(hue, 0.5),
    );

    // Every stat the category lists, in the shared order, each with its icon, colour and total.
    for (i, (stat, value)) in rows.iter().enumerate() {
        let y = rect.top() + rows_top + i as f32 * tooltip::ROW_H;
        let c = stats::colour(*stat);
        let amount = vec![(value.clone(), plate::col(c, 1.0))];
        tooltip::stat_row(
            &p,
            left,
            y,
            stat.icon(),
            left + 26.0,
            stat.name(),
            plate::col(c, 1.0),
            &amount,
            right,
        );
    }

    // The footer hint, under a rule, in the skill's hue.
    tooltip::rule(
        &p,
        left,
        rect.top() + hint_rule,
        inner_w,
        plate::col(theme::RULE, 1.0),
    );
    plate::text(
        &p,
        Pos2::new(rect.center().x, rect.top() + hint_rule + 17.0),
        Align2::CENTER_CENTER,
        "CLICK TO OPEN THIS SKILL'S PAGE",
        display_font(10.5),
        hue,
        1.0,
    );
}

/// One attribute subpage: the group's header, an ordered grid with one icon slot per stat, then Back and Close. The
/// slot's hover card explains the stat: what it does, where its total comes from, and the total.
pub(super) fn attrs_view(
    ui: &mut Ui,
    inner: Rect,
    book: &Book,
    profile: &Profile,
    skill: Skill,
    rp: f32,
    nav: &mut Nav,
) {
    let p = ui.painter().clone();
    let (name, key) = SKILLS
        .iter()
        .find(|(s, _, _)| *s == skill)
        .map(|(_, key, name)| (*name, *key))
        .unwrap_or(("General", "skill_general"));
    let title = format!("{name} Attributes");
    let _ = head(ui, inner, book, &title, false, &[], key, rp, None);

    let top = inner.top() + HEAD_H + 6.0;
    let bottom = inner.bottom() - FOOT_H - 8.0;
    let list = stats::page_stats(skill);
    let totals = stats::totals(profile);
    let _ = skill;

    // The grid: up to four columns, in the registry's order, centred in the body.
    let width = inner.width() - 32.0;
    let fit = (((width + ATTR_GAP) / (ATTR_SLOT + ATTR_GAP)).floor() as usize).max(1);
    let cols = fit.min(ATTR_COLS).min(list.len().max(1));
    let rows = list.len().div_ceil(cols).max(1);
    let grid_w = cols as f32 * ATTR_SLOT + (cols as f32 - 1.0) * ATTR_GAP;
    let grid_h = rows as f32 * ATTR_SLOT + (rows as f32 - 1.0) * ATTR_GAP;
    // Centred on both axes in the body, between the header and the footer.
    let x0 = inner.center().x - grid_w / 2.0;
    let y0 = top + ((bottom - top) - grid_h) / 2.0;
    // Each stat slot rises in turn, then the footer, as on the other Hearthbook pages.
    let cas = Cascade::new(rp, list.len() + 1, RISE);
    for (i, stat) in list.iter().enumerate() {
        let slot_p = faded(&p, cas.at(i));
        let (c, r) = (i % cols, i / cols);
        // A short last row is centred under the full ones, so the whole grid stays centred.
        let in_row = (list.len() - r * cols).min(cols);
        let row_x =
            x0 + (grid_w - (in_row as f32 * ATTR_SLOT + (in_row as f32 - 1.0) * ATTR_GAP)) / 2.0;
        let rect = Rect::from_min_size(
            Pos2::new(
                row_x + c as f32 * (ATTR_SLOT + ATTR_GAP),
                y0 + r as f32 * (ATTR_SLOT + ATTR_GAP),
            ),
            Vec2::splat(ATTR_SLOT),
        );
        if rect.bottom() > bottom {
            break;
        }
        let (resp, hot, _) = hover(ui, Id::unique(("attr_slot", i)), rect, false);
        let face = raised(
            &slot_p,
            rect,
            Look {
                hot,
                press: resp.is_pointer_button_down_on(),
                gold: hot > 0.0,
                warm: false,
                locked: false,
                small: false,
                big: false,
                accent: Some(stats::colour(*stat)),
            },
        );
        // The stat's own 28 pixel icon, one and a half points a pixel, centred in the slot.
        let px = 1.5;
        let s = stat.icon_hi().len() as f32 * px;
        terrane_app::menu::sprite::draw_mono(
            &slot_p,
            stat.icon_hi(),
            stats::colour(*stat),
            face.center() - Vec2::new(s / 2.0, s / 2.0),
            px,
        );
        if resp.hovered() {
            stat_tip(ui.ctx(), rect.right_top(), *stat, profile, &totals);
        }
    }

    footer(
        ui,
        inner,
        BookPage::Tile(Tile::Profile),
        nav,
        cas.at(list.len()),
    );
}

/// The hover card for one stat: its header with the stat's icon and total, what it does, then each source of the
/// total as a stat row in that source's colour. It uses the shared tooltip toolkit and follows the pointer.
fn stat_tip(ctx: &Context, at: Pos2, stat: stats::Stat, profile: &Profile, totals: &stats::Totals) {
    const W: f32 = 268.0;
    const PAD: f32 = 14.0;
    let info = stat.info();
    let tint = stats::colour(stat);
    let parts = stats::breakdown(profile, stat);
    let inner_w = W - 2.0 * PAD;
    let desc = ctx.fonts_mut(|f| {
        f.layout(
            info.text.to_string(),
            body_font(11.0),
            plate::col(theme::MUTED, 1.0),
            inner_w,
        )
    });
    let desc_h = desc.size().y;
    let parts_h = if parts.is_empty() {
        tooltip::ROW_H
    } else {
        parts.len() as f32 * tooltip::ROW_H
    };
    let h = PAD + 30.0 + 8.0 + desc_h + 10.0 + 4.0 + parts_h + PAD;
    let pointer = ctx.input(|i| i.pointer.latest_pos()).unwrap_or(at);
    let origin = tooltip::follow_pos(
        ctx,
        Id::unique("stat_attr_tip"),
        pointer,
        Vec2::new(W, h),
        Vec2::new(16.0, 16.0),
    );
    let rect = Rect::from_min_size(origin, Vec2::new(W, h));
    let p = ctx.layer_painter(egui::LayerId::new(
        Order::Tooltip,
        Id::unique("stat_tip_layer"),
    ));
    plate::tooltip_plate(&p, rect, 1.0, tint, tint);
    let left = rect.left() + PAD;
    let right = rect.right() - PAD;
    let total = stats::total_text(stat, totals.get(stat));
    tooltip::header(
        &p,
        left,
        rect.top() + PAD,
        inner_w,
        Some(stat.icon()),
        plate::col(tint, 1.0),
        info.name,
        plate::col(theme::CREAM, 1.0),
        Some((total.as_str(), plate::col(tint, 1.0))),
    );
    tooltip::rule(
        &p,
        left,
        rect.top() + PAD + 30.0,
        inner_w,
        plate::col(tint, 0.5),
    );

    // What it does.
    p.galley(
        Pos2::new(left, rect.top() + PAD + 38.0),
        desc,
        plate::col(theme::MUTED, 1.0),
    );

    // Where the total comes from: each source a stat row in its colour, or a note when nothing feeds it yet.
    let mut y = rect.top() + PAD + 38.0 + desc_h + 10.0;
    tooltip::rule(&p, left, y, inner_w, plate::col(theme::RULE, 1.0));
    y += 4.0;
    if parts.is_empty() {
        plate::text(
            &p,
            Pos2::new(left, y + tooltip::ROW_H / 2.0),
            Align2::LEFT_CENTER,
            "No sources yet",
            body_font(11.0),
            theme::STONE_LIGHT,
            1.0,
        );
    }
    for (source, value) in parts {
        let label = match source {
            stats::Source::Base => "Base",
            stats::Source::Item => "Gear",
            stats::Source::Reforge => "Reforge",
            stats::Source::Set => "Set bonus",
        };
        let c = plate::col(stats::source_colour(source), 1.0);
        let amount = vec![(stats::amount_text(stat, value), c)];
        tooltip::stat_row(
            &p,
            left,
            y,
            stat.icon(),
            left + 26.0,
            label,
            c,
            &amount,
            right,
        );
        y += tooltip::ROW_H;
    }
}
