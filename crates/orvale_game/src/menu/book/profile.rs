//! The Your Profile page. Worn gear sits in two columns of four, the armour column first and the trinket column
//! beside it, with no gap. The player's preview sits in the space between the gear and the skills. Each skill is one
//! slot with its icon. Hovering a skill lists its attributes at the cursor, and clicking opens that skill's page.
//! It draws with the Hearthbook's own header, slots, label panels and footer.

use super::*;
use orvale_core::buttons::Skill;
use orvale_core::gameplay::item::Gear;
use orvale_core::profile_page;
use orvale_core::stats;
use terrane_app::hud::pack;
use terrane_app::menu::tooltip;

/// The gap between skill slots.
const SKILL_GAP: f32 = 8.0;
/// The wider gap between the Misc tile and the 3 by 2 grid.
const MISC_SEP: f32 = 20.0;
/// The attribute grid's slot size and gap, the Hearthbook's own slot size.
const ATTR_SLOT: f32 = 64.0;
const ATTR_GAP: f32 = 14.0;
/// The most columns the attribute grid shows, so a group reads as a block.
const ATTR_COLS: usize = 5;
/// The Misc page's columns: it lists eleven stats, so six across makes two full rows.
const MISC_COLS: usize = 6;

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
    // The page's parts rise in one after another, as every Hearthbook page does: the gear titles, the gear, the
    // frame, the skills title and skills, then the footer.
    let cas = Cascade::new(rp, 6, RISE);
    // The gear block is the Pack's, piece for piece (Nate, 10 Dec): its slot size, row gap and frame, a gutter each
    // side of the frame, the same blanks and titles, and the whole block centred top to bottom in the room.
    // Where the book's well is shorter than the Pack's gear well, the whole block shrinks by one factor, so it keeps
    // the Pack's proportions and stays clear of the footer.
    // The footer's two buttons sit centred, so the block may run down beside them as long as it ends left of them.
    let gear_x = inner.left() + 16.0;
    // On this page the footer sits under the attributes (see below), so the gear block may run down to the page's
    // foot and keeps the Pack's size wherever there is room.
    let bottom = inner.bottom() - 8.0;
    let k = ((bottom - top - pack::SECTION_TITLE_H) / pack::PREVIEW_H).clamp(0.6, 1.0);
    let slot = pack::GEAR_SLOT * k;
    let row_gap = pack::GAP * k;
    let group_h = pack::PREVIEW_H * k;
    let block_h = pack::SECTION_TITLE_H + group_h;
    let title_top = top + ((bottom - top) - block_h).max(0.0) / 2.0;
    let column_top = title_top + pack::SECTION_TITLE_H;
    let frame_w = pack::PREVIEW_W * k;
    let frame_x = gear_x + slot + pack::PREVIEW_GAP;
    let trinket_x = frame_x + frame_w + pack::PREVIEW_GAP;
    let titles = faded(&p, cas.at(0));
    pack::section_title(
        &titles,
        Pos2::new(gear_x, title_top),
        trinket_x - pack::PREVIEW_GAP - gear_x,
        "Gear",
        1.0,
    );
    pack::section_title(
        &titles,
        Pos2::new(trinket_x, title_top),
        slot,
        "Equipment",
        1.0,
    );
    let gear_p = faded(&p, cas.at(1));
    for i in 0..4 {
        let y = column_top + i as f32 * (slot + row_gap);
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

    // The dwarf's frame: the Pack's cutout, with clear glass inside it (the Pack's window) and the dwarf filling it.
    let frame = Rect::from_min_size(Pos2::new(frame_x, column_top), Vec2::new(frame_w, group_h));
    if terrane_app::menu::liquid::on(ui.ctx()) && rp > 0.5 {
        terrane_app::menu::liquid::window(ui.ctx(), frame);
    }
    terrane_app::hud::pack::cutout_frame(&faded(&p, cas.at(2)), frame);
    let figure = frame;
    let equipment_w = p
        .layout_no_wrap(
            "Equipment".to_string(),
            terrane_app::hud::display(17.0),
            egui::Color32::WHITE,
        )
        .size()
        .x;

    // The skills: a 3 by 2 grid under an ATTRIBUTES label, centred in the group's height. The Misc tile is not part of
    // that grid: it sits in a column of its own to the grid's left, centred on the seam between the two rows, with a
    // wider gap in between so it reads as a separate group (Nate, 11 Dec).
    let region_left = (trinket_x + slot).max(trinket_x + equipment_w) + 32.0;
    let region_right = inner.right() - 16.0;
    // The attributes stand above the footer, which is centred under them.
    let skills_room = inner.bottom() - FOOT_H - 6.0 - column_top;
    // Four slot columns in all: Misc, then the grid's three, with one separation gap between Misc and the grid.
    let block_room = region_right - region_left;
    let skill_s = ((block_room - MISC_SEP - 2.0 * SKILL_GAP) / 4.0)
        .min((skills_room - SKILL_GAP) / 2.0)
        .clamp(36.0, 64.0);
    let grid_w = skill_s * 3.0 + SKILL_GAP * 2.0;
    let block_w = skill_s + MISC_SEP + grid_w;
    let block_x = region_left + ((block_room - block_w) / 2.0).max(0.0);
    let misc_x = block_x;
    let skills_x = block_x + skill_s + MISC_SEP;
    pack::section_title(
        &faded(&p, cas.at(3)),
        Pos2::new(skills_x, title_top),
        grid_w,
        "Attributes",
        1.0,
    );
    let skills_p = faded(&p, cas.at(3));
    let grid_h = 2.0 * skill_s + SKILL_GAP;
    let skills_top = column_top + ((skills_room - grid_h) / 2.0).max(0.0);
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
                profile_page::skill_hue(*skill),
                name,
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
    // Misc sits on the seam between the two rows: its centre is the midpoint of the gap between them.
    let seam_y = skills_top + skill_s + SKILL_GAP / 2.0;
    let misc_rect = Rect::from_min_size(
        Pos2::new(misc_x, seam_y - skill_s / 2.0),
        Vec2::splat(skill_s),
    );
    misc_slot(ui, &skills_p, misc_rect, profile, nav);

    let foot = Rect::from_min_max(
        Pos2::new(region_left, inner.top()),
        Pos2::new(region_right, inner.bottom()),
    );
    footer(ui, foot, BookPage::Main, nav, cas.at(5));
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
    if stack.is_none() {
        pack::blank_slot(p, r, index);
    }
}

/// One gear slot: a beveled face with the worn piece's art, or the slot's silhouette greyed when empty. Hovering a
/// worn piece shows its name at the cursor.
/// One attribute slot's face: the raised tile in `accent`, its bevel and shine. The skill slots and the Misc slot both
/// draw through it, so the two never drift apart. Returns the face the icon is centred in.
fn slot_face(p: &Painter, rect: Rect, hot: f32, pressed: bool, gold: bool, accent: Rgb) -> Rect {
    let face = raised(
        p,
        rect,
        Look {
            hot,
            press: pressed,
            gold,
            warm: false,
            locked: false,
            ghost: false,
            badge: None,
            status: None,
            small: false,
            big: true,
            accent: Some(accent),
            rarity: None,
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
    face
}

/// The Misc tile: the same slot as a skill, with Speed's glyph in the centre. It opens the Misc subpage.
fn misc_slot(ui: &mut Ui, p: &Painter, rect: Rect, profile: &Profile, nav: &mut Nav) {
    let (resp, hot, _on) = hover(ui, Id::unique("pf_misc"), rect, false);
    let face = slot_face(
        p,
        rect,
        hot,
        resp.is_pointer_button_down_on(),
        hot > 0.0,
        profile_page::misc_hue(),
    );
    // The glyph is 14 pixels; it fills about 60 percent of the slot, in whole pixels so its edges stay crisp.
    let px = (rect.width() * 0.6 / 14.0).round().max(1.0);
    let side = 14.0 * px;
    terrane_app::menu::sprite::draw_mono(
        p,
        stats::Stat::Speed.icon(),
        profile_page::misc_hue(),
        face.center() - Vec2::splat(side / 2.0),
        px,
    );
    if resp.clicked() {
        nav.to = Some(BookPage::Misc);
    }
    if resp.hovered() {
        let totals = stats::totals(profile);
        let rows: Vec<(stats::Stat, String)> = stats::misc_stats()
            .into_iter()
            .map(|stat| (stat, stats::total_text(stat, totals.get(stat))))
            .collect();
        let at = Pos2::new(rect.right() + 8.0, rect.top());
        attribute_tip(ui.ctx(), at, profile_page::misc_hue(), "Misc", &rows);
    }
}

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
    let face = slot_face(
        p,
        rect,
        hot,
        resp.is_pointer_button_down_on(),
        hot > 0.0 || level > 0,
        profile_page::skill_hue(skill),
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
        attribute_tip(
            ui.ctx(),
            at,
            profile_page::skill_hue(skill),
            name,
            &tip_rows(skill, profile),
        );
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

/// The hover card for a skill: a header with the skill's mark, then each attribute as a stat row (its
/// icon, its name in its colour, the value with a `+`), and a footer hint. It uses the shared tooltip toolkit and
/// follows the pointer.
fn attribute_tip(ctx: &Context, at: Pos2, hue: Rgb, name: &str, rows: &[(stats::Stat, String)]) {
    const W: f32 = 268.0;
    const PAD: f32 = 14.0;
    let inner_w = W - 2.0 * PAD;
    let rows_top = PAD + 50.0;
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
    tooltip::rule(
        &p,
        left,
        rect.top() + PAD + 40.0,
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
    let (name, key) = SKILLS
        .iter()
        .find(|(s, _, _)| *s == skill)
        .map(|(_, key, name)| (*name, *key))
        .unwrap_or(("General", "skill_general"));
    let title = format!("{name} Attributes");
    attrs_page(
        ui,
        inner,
        book,
        profile,
        &title,
        key,
        &stats::page_stats(skill),
        ATTR_COLS,
        rp,
        nav,
    );
}

/// The Misc subpage: the same grid as a skill's attribute page, listing the Misc tile's stats.
pub(super) fn misc_view(
    ui: &mut Ui,
    inner: Rect,
    book: &Book,
    profile: &Profile,
    rp: f32,
    nav: &mut Nav,
) {
    attrs_page(
        ui,
        inner,
        book,
        profile,
        "Misc Attributes",
        "skill_misc",
        &stats::misc_stats(),
        // Eleven stats: six across makes two rows, where five would make three and crowd the title.
        MISC_COLS,
        rp,
        nav,
    );
}

/// One attribute page: a header with `title` and the `key` icon, then the stats as a grid, then Back and Close.
fn attrs_page(
    ui: &mut Ui,
    inner: Rect,
    book: &Book,
    profile: &Profile,
    title: &str,
    key: &str,
    list: &[stats::Stat],
    max_cols: usize,
    rp: f32,
    nav: &mut Nav,
) {
    let p = ui.painter().clone();
    let _ = head(ui, inner, book, title, false, &[], key, rp, None);

    let top = inner.top() + HEAD_H + 6.0;
    let bottom = inner.bottom() - FOOT_H - 8.0;
    let totals = stats::totals(profile);

    // The grid: up to four columns, in the registry's order, centred in the body.
    let width = inner.width() - 32.0;
    let fit = (((width + ATTR_GAP) / (ATTR_SLOT + ATTR_GAP)).floor() as usize).max(1);
    let cols = fit.min(max_cols).min(list.len().max(1));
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
                ghost: false,
                badge: None,
                status: None,
                small: false,
                big: false,
                accent: Some(stats::colour(*stat)),
                rarity: None,
            },
        );
        // The stat's own 14 pixel icon, two points a pixel, centred in the slot.
        let px = 2.0;
        let s = stat.icon().len() as f32 * px;
        terrane_app::menu::sprite::draw_mono(
            &slot_p,
            stat.icon(),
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
    // Magic Find also lists what it comes to against each creature at Tier I or higher.
    let per_mob = if stat == stats::Stat::MagicFind {
        orvale_core::hub::bestiary::magic_find_rows(profile)
    } else {
        Vec::new()
    };
    let mob_h = if per_mob.is_empty() {
        0.0
    } else {
        12.0 + 6.0 + (per_mob.len() as f32 + 1.0) * tooltip::ROW_H
    };
    // MOCKUP: TERRANE_CAP_STYLE = 1 line under the description, 2 row after the breakdown, 3 pill in the header.
    let style: u8 = std::env::var("TERRANE_CAP_STYLE").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    let cap_text = stats::cap(stat).map(|m| stats::plain_text(stat, m));
    let style = if cap_text.is_some() { style } else { 0 };
    let extra = match style {
        1 => tooltip::ROW_H,
        2 => 10.0 + tooltip::ROW_H,
        _ => 0.0,
    };
    let h = PAD + 30.0 + 8.0 + desc_h + 10.0 + 4.0 + parts_h + mob_h + extra + PAD;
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
    let total = if style == 0 {
        stats::total_text(stat, totals.get(stat))
    } else {
        stats::plain_text(stat, totals.get(stat))
    };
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
    if let (1, Some(c)) = (style, cap_text.as_ref()) {
        let col = plate::col(tint, 1.0);
        tooltip::stat_row(&p, left, y - 4.0, stat.icon(), left + 26.0, "Maximum", plate::col(theme::MUTED, 1.0), &[(c.clone(), col)], right);
        y += tooltip::ROW_H;
    }
    if let (3, Some(c)) = (style, cap_text.as_ref()) {
        let text = format!("MAX {c}");
        let w = tooltip::pill_width(&p, &text, false);
        let tw = tooltip::pill_width(&p, &total, false) - 18.0 + 4.0;
        let r = Rect::from_min_size(Pos2::new(right - tw - 10.0 - w, rect.top() + PAD + 3.0), Vec2::new(w, 18.0));
        tooltip::pill(&p, r, &text, tint, [255, 255, 255], tooltip::mix(tint, [0, 0, 0], 0.6));
    }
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
            stats::Source::Set => "Set bonus",
            stats::Source::Talisman => "Talismans",
            stats::Source::Companion => "Companion",
            stats::Source::Bestiary => "Bestiary",
            stats::Source::Reforge => "Reforge",
            stats::Source::Enchant => "Enchants",
            stats::Source::Hearth => "Hearth Level",
            stats::Source::Collections => "Collections",
            stats::Source::Cheat => "Cheat",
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

    if let (2, Some(c)) = (style, cap_text.as_ref()) {
        y += 4.0;
        tooltip::rule(&p, left, y, inner_w, plate::col(theme::RULE, 1.0));
        y += 4.0;
        let col = plate::col(tint, 1.0);
        tooltip::stat_row(&p, left, y, stat.icon(), left + 26.0, "Maximum", plate::col(theme::MUTED, 1.0), &[(c.clone(), col)], right);
        y += tooltip::ROW_H;
    }
    if !per_mob.is_empty() {
        y += 12.0;
        tooltip::rule(&p, left, y, inner_w, plate::col(theme::RULE, 1.0));
        y += 6.0;
        plate::text(
            &p,
            Pos2::new(left, y + tooltip::ROW_H / 2.0),
            Align2::LEFT_CENTER,
            "PER CREATURE (YOURS + BESTIARY)",
            display_font(10.0),
            tint,
            1.0,
        );
        y += tooltip::ROW_H;
        for (name, mf) in per_mob {
            let c = plate::col(tint, 1.0);
            let amount = vec![(stats::amount_text(stat, mf), c)];
            tooltip::stat_row(
                &p,
                left,
                y,
                stat.icon(),
                left + 26.0,
                &name,
                c,
                &amount,
                right,
            );
            y += tooltip::ROW_H;
        }
    }
}
