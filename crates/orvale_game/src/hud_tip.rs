//! The game's item tooltips for the hotbar and empty gear slots. The engine HUD (`terrane_app::hud`) draws no item
//! tooltip itself: it asks the `TipSource` this crate registers in `Builtin::new`, so the names, rarities, sets and
//! stat rows of the game are drawn here, using the toolkit pieces in `terrane_app::menu::tooltip`.

use crate::hud_tip_motion::{self as motion, Anim};
use egui::{pos2, vec2, Align2, Color32, Context, Id, LayerId, Order, Painter, Pos2, Rect, Stroke};
use orvale_core::gameplay::inventory::Stack;
use orvale_core::gameplay::profile::Profile;
use orvale_core::gameplay::rarity::{self, Rarity};
use orvale_core::gameplay::tip;
use orvale_core::theme;
use terrane_app::hud::{colour, display, tip_body as body, TipSource};
use terrane_app::menu::tooltip::{follow_pos, mix, pill, pill_width, sparkle, stat_row};

/// The game's item tooltips, as the engine HUD's source.
pub struct ItemTips;

impl TipSource for ItemTips {
    fn item(&self, ctx: &Context, stack: &Stack, pointer: Pos2, profile: Option<&Profile>) {
        item_tip(ctx, stack, pointer, profile);
    }

    fn sample(&self, ctx: &Context, stack: &Stack, pointer: Pos2, profile: Option<&Profile>) {
        draw_tip(ctx, stack, &tip::sample_content(), pointer, profile);
    }

    fn empty(&self, ctx: &Context, name: &str, pointer: Pos2) {
        empty_tip(ctx, name, pointer);
    }
}

/// The source the game hands the HUD at start.
pub static ITEM_TIPS: ItemTips = ItemTips;

/// The tooltip's layout, in egui points: a sharp panel of this width, with these paddings, lines and tags.
const TIP_WIDTH: f32 = 264.0;
/// The width of a tooltip that holds rich sections (level plate, tiers, chips).
const BLOCKS_WIDTH: f32 = 312.0;
const TIP_PAD: f32 = 14.0;
const TIP_NAME_SIZE: f32 = 22.0;
const TIP_LINE_SIZE: f32 = terrane_app::menu::tooltip::LINE_SIZE;
const TIP_LINE_H: f32 = 20.0;
/// A stat row: tall enough for its icon (14 cells at 1 point, with the outline) and its text.
const STAT_ROW_H: f32 = terrane_app::menu::tooltip::ROW_H;
/// The tooltip header: the preview square, the name's size, and the pills' height and text size.
const TIP_HEAD_ICON: f32 = 48.0;
const TIP_HEAD_H: f32 = TIP_HEAD_ICON;
/// The set bonus label's column (centred "2 PIECES" / "4 PIECES") and the set labels' text size.
const TIP_HEAD_NAME: f32 = 16.0;
const TIP_HEAD_CUT: f32 = 6.0;
/// How far the tooltip sits from the pointer.
const TIP_OFFSET: f32 = 18.0;

/// The tooltip for an empty gear slot: the slot's name, and a line saying nothing is worn there. It uses the same
/// plate and placement as `show_tip`, so a blank slot and an item read as one kind of hover.
pub fn empty_tip(ctx: &Context, name: &str, pointer: Pos2) {
    let height = TIP_PAD + TIP_NAME_SIZE + 8.0 + TIP_LINE_H + TIP_PAD;
    let at = follow_pos(
        ctx,
        Id::unique("hud_tip_pos"),
        pointer,
        vec2(TIP_WIDTH, height),
        vec2(TIP_OFFSET, TIP_OFFSET),
    );
    let r = Rect::from_min_size(at, vec2(TIP_WIDTH, height));
    let p = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::unique("hud_tip")));
    terrane_app::menu::plate::tooltip_plate(&p, r, 1.0, theme::STROKE, theme::STROKE);
    let x = r.left() + TIP_PAD;
    let y = r.top() + TIP_PAD;
    p.text(
        pos2(x, y),
        Align2::LEFT_TOP,
        name,
        display(TIP_NAME_SIZE),
        colour(theme::MUTED),
    );
    paint_tagged(
        &p,
        pos2(x, y + TIP_NAME_SIZE + 8.0),
        "&7Empty",
        TIP_LINE_SIZE,
    );
}

/// Lays out tagged text (`"&a+5 &7Defense"`, see `orvale_core::chat_palette`): colour tags pick one of the 16 chat
/// colours, `&l` is bold, text with no tag is `base`. It wraps at `wrap_w` (use `f32::INFINITY` for one line).
pub fn tagged_galley(
    p: &Painter,
    src: &str,
    size: f32,
    wrap_w: f32,
    base: [u8; 3],
) -> std::sync::Arc<egui::Galley> {
    use egui::text::{LayoutJob, TextFormat};
    let mut job = LayoutJob::default();
    job.wrap.max_width = wrap_w;
    for run in orvale_core::chat_palette::parse(src) {
        let c = run.colour.map_or(base, |k| k.rgb());
        let font = if run.bold {
            terrane_app::hud::tip_bold(size)
        } else {
            body(size)
        };
        job.append(
            &run.text,
            0.0,
            TextFormat {
                font_id: font,
                color: colour(c),
                ..Default::default()
            },
        );
    }
    p.layout_job(job)
}

/// Draws tagged text from `at` on one line, in the faint grey where no tag colours it. Returns the width drawn.
pub fn paint_tagged(p: &Painter, at: Pos2, src: &str, size: f32) -> f32 {
    let galley = tagged_galley(p, src, size, f32::INFINITY, theme::FAINT);
    let w = galley.size().x;
    p.galley(at, galley, Color32::WHITE);
    w
}

/// Draws the tooltip for `stack` beside `pointer`, kept on the screen.
pub fn item_tip(ctx: &Context, stack: &Stack, pointer: Pos2, profile: Option<&Profile>) {
    let Some(mut c) = tip::content_for(stack, profile) else {
        return;
    };
    if std::env::var_os("TERRANE_TIP_DEMO").is_some() {
        demo_sections(&mut c);
    }
    draw_tip(ctx, stack, &c, pointer, profile);
}

/// An item's tooltip with `extra` lines (chat colour codes) added under its description, such as a price and what a
/// click does.
pub fn item_tip_with(
    ctx: &Context,
    stack: &Stack,
    pointer: Pos2,
    profile: Option<&Profile>,
    extra: &[String],
) {
    let Some(mut c) = tip::content_for(stack, profile) else {
        return;
    };
    c.lines.extend(extra.iter().cloned());
    draw_tip(ctx, stack, &c, pointer, profile);
}

/// Capture only (`TERRANE_TIP_DEMO=1`): fills the optional sections with stand-in text so a screenshot can show how
/// gem sockets, an ability and lore will look. No item has any of this; nothing here is game data.
fn demo_sections(c: &mut orvale_core::gameplay::tip::Content) {
    c.gems = vec![Some([0x55, 0xFF, 0xFF]), Some([0xFF, 0x55, 0x55]), None];
    // TERRANE_TIP_DEMO=2/3/4 show the description colour mockups; 1 keeps the plain stand-in.
    let pick = std::env::var("TERRANE_TIP_DEMO").unwrap_or_default();
    let (name, text, cd, mana, dmg, icon): (&str, &str, f32, u32, f32, (&str, [u8; 3])) = match pick.as_str() {
        "2" => ("Arclight Cleave", "Cleave the air and throw a crescent of &elightning &b9 blocks &7ahead that strikes &6everything &7it passes through.", 5.0, 40, 180.0, ("E029", [0xFF, 0xFF, 0x55])),
        "3" => ("Frostfall", "Drive the blade into the ground: &bthree rings of ice &7burst up within &b4 blocks&7, striking everything they reach and &dslowing &7it by &e40% &7for &a3s&7.", 8.0, 70, 240.0, ("E006", [0x55, 0xFF, 0xFF])),
        "4" => ("Wildstep", "Dash &b6 blocks &7forward on the &2wind &7and finish with a &crising cut &7that strikes everything in your path. The dash passes &dthrough enemies&7.", 6.0, 50, 150.0, ("E022", [0x55, 0xFF, 0x55])),
        _ => ("Demo Ability", "Does something to every enemy within &b4 blocks &7for &c30% &7of your &cStrength&7.", 8.0, 20, 1200.0, ("E002", [0xFF, 0xAA, 0x00])),
    };
    c.ability = Some(orvale_core::gameplay::tip::Ability {
        name: name.into(),
        trigger: if pick == "1" {
            "RIGHT CLICK"
        } else {
            "ABILITY KEY"
        }
        .into(),
        text: text.into(),
        cooldown_s: Some(cd),
        mana: Some(mana),
        damage: Some(dmg),
        icon: Some((icon.0.into(), icon.1)),
    });
    c.lore = Some("Stand-in lore line for a capture.".into());
}

/// Draws the tooltip for `c`, the content of `stack`, beside `pointer`. The stack gives the header's rarity and kind.
fn draw_tip(
    ctx: &Context,
    stack: &Stack,
    c: &orvale_core::gameplay::tip::Content,
    pointer: Pos2,
    profile: Option<&Profile>,
) {
    let rar = rarity::of(stack).colour();
    let screen = ctx.content_rect();
    let mut p = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::unique("hud_tip")));
    let anim = motion::tick(ctx, hover_key(c));
    // Live compare: what this piece changes against the one held, worn or carried (`tip_compare`).
    let cmp = match (stack, profile) {
        (Stack::Gear(g), Some(pr)) => orvale_core::gameplay::tip_compare::compare(g, pr),
        _ => None,
    };
    let lost: Vec<orvale_core::gameplay::tip_compare::Delta> =
        cmp.as_ref().map_or(Vec::new(), |k| {
            k.deltas
                .iter()
                .filter(|d| !c.stat_lines.iter().any(|(s, _)| *s == d.stat))
                .copied()
                .collect()
        });
    // The panel grows to hold the header row (the name, and the rarity and kind pills beside each other) and any
    // set row that runs wider than the standard width, so nothing spills past the plate's right edge.
    let delta_w = cmp
        .as_ref()
        .map_or(0.0, |k| crate::hud_tip_compare::column_w(&p, k));
    let width = cached_tip_width(ctx, &p, stack, c) + delta_w;
    let vs_h = if cmp.is_some() { TIP_LINE_H } else { 0.0 };
    let rows = c.stat_lines.len() + lost.len() + usize::from(c.duration.is_some());

    let stats_h = if rows == 0 {
        0.0
    } else {
        8.0 + rows as f32 * STAT_ROW_H
    };
    let text_w = width - 2.0 * TIP_PAD;
    let top = crate::hud_tip_blocks::Layout::new(&p, &c.top, text_w);
    let mid = crate::hud_tip_blocks::Layout::new(&p, &c.blocks, text_w);
    let set_l = crate::hud_tip_blocks::Layout::new(&p, &c.set_blocks, text_w);
    let set_h = set_l.height;
    let expand = ability_expand(c, &anim);
    let sections = Sections::new(&p, c, text_w, expand);
    // The enchant block: centred caps names with rarity level badges; each effect follows while Shift is held.
    let shift = anim.shift;
    let enchants =
        crate::hud_tip_enchants::Block::new(&p, &c.enchants, text_w, TIP_LINE_SIZE, shift);
    let enchants_h = enchants.height;
    let lines_h = vs_h
        + top.height
        + stats_h
        + enchants_h
        + c.lines.len() as f32 * TIP_LINE_H
        + mid.height
        + set_h
        + sections.height();
    // The header's gap is only needed when lines follow it; a header-only tooltip ends at its pills, not below them.
    let head_gap = if lines_h > 0.0 { 10.0 } else { 0.0 };
    let height = TIP_PAD + TIP_HEAD_H + head_gap + lines_h + TIP_PAD;

    let mut at = pointer + vec2(TIP_OFFSET, TIP_OFFSET);
    if at.x + width > screen.right() {
        at.x = pointer.x - TIP_OFFSET - width;
    }
    if at.y + height > screen.bottom() {
        at.y = pointer.y - TIP_OFFSET - height;
    }
    // A tall tooltip (a companion, a set) never starts above the screen.
    at.y = at.y.max(screen.top() + 4.0);
    // The entrance: the tooltip fades in and rises into place.
    at.y += (1.0 - anim.enter) * 10.0;
    p.set_opacity(anim.enter);
    let r = Rect::from_min_size(at, vec2(width, height));
    let stat_w = width - 2.0 * TIP_PAD;

    // The shared tooltip plate (the shrine tooltip's style), with the outline and inner border in the rarity colour.
    motion::glow(&p, r, rarity::of(stack), &anim);
    terrane_app::menu::plate::tooltip_plate(&p, r, 1.0, rar, rar);
    terrane_app::menu::plate::stroke_bevel(&p, r, terrane_app::menu::plate::BEVEL, colour(rar));
    crate::hud_tip_frame::ornaments(&p, r, rarity::of(stack));
    motion::shimmer(&p, r, rarity::of(stack), &anim);

    let x = r.left() + TIP_PAD;
    let mut y = r.top() + TIP_PAD;
    header(&p, x, y, stack, &c.name, rarity::of(stack));
    y += TIP_HEAD_H + if lines_h > 0.0 { 10.0 } else { 0.0 };
    if let Some(k) = &cmp {
        crate::hud_tip_compare::vs_line(&p, pos2(x, y), k);
        y += vs_h;
    }
    top.paint(&p, x, y, stat_w);
    y += top.height;
    if rows > 0 {
        p.line_segment(
            [pos2(x, y + 2.0), pos2(x + stat_w, y + 2.0)],
            Stroke::new(1.0_f32, colour(theme::RULE)),
        );
        y += 8.0;
    }
    // A food's length: the hourglass icon, "Duration" and the time, all in green, as the first stat row.
    if let Some(minutes) = c.duration {
        let k = anim.row(0, rows);
        let mut rp = p.clone();
        rp.multiply_opacity(k);
        let rx = x - (1.0 - k) * 8.0;
        let green = orvale_core::chat_palette::Chat::Green.rgb();
        stat_row(
            &rp,
            rx,
            y,
            orvale_core::glyphs::glyph("E020"),
            rx + 22.0,
            "Duration",
            colour(green),
            &[(orvale_core::food::minutes_text(minutes), colour(green))],
            x + stat_w - delta_w,
        );
        y += STAT_ROW_H;
    }
    // The stats section: one row per stat, its pixel icon, its name in its colour, a dotted leader, and the amount.
    for (i, (stat, value)) in c.stat_lines.iter().enumerate() {
        let info = stat.info();
        let parts: Vec<_> = c
            .stat_parts
            .iter()
            .filter(|part| part.stat == *stat)
            .collect();
        let max = c.stat_max.iter().find(|(s, _)| s == stat).map(|(_, v)| *v);
        let amount = amount_segments(*stat, *value, &parts, max);
        // Each row slides in from the left and fades up, one after another.
        let k = anim.row(i + usize::from(c.duration.is_some()), rows);
        let mut rp = p.clone();
        rp.multiply_opacity(k);
        let rx = x - (1.0 - k) * 8.0;
        stat_row(
            &rp,
            rx,
            y,
            stat.icon(),
            rx + 22.0,
            info.name,
            colour(orvale_core::profile_page::tint(info.name)),
            &amount,
            x + stat_w - delta_w,
        );
        if let Some(d) = cmp.as_ref().and_then(|k| k.delta(*stat)) {
            crate::hud_tip_compare::paint_delta(
                &rp,
                x + stat_w - delta_w,
                y,
                d,
                (anim.t - 0.35 - i as f32 * 0.05).max(0.0),
            );
        }
        y += STAT_ROW_H;
    }
    // A stat the compared piece has and this one lacks: shown at nothing, with the loss.
    for (j, d) in lost.iter().enumerate() {
        let info = d.stat.info();
        let k = anim.row(
            c.stat_lines.len() + j + usize::from(c.duration.is_some()),
            rows,
        );
        let mut rp = p.clone();
        rp.multiply_opacity(k);
        let rx = x - (1.0 - k) * 8.0;
        stat_row(
            &rp,
            rx,
            y,
            d.stat.icon(),
            rx + 22.0,
            info.name,
            colour(orvale_core::profile_page::tint(info.name)),
            &[("+0".to_string(), colour([0x6B, 0x6F, 0x93]))],
            x + stat_w - delta_w,
        );
        crate::hud_tip_compare::paint_delta(
            &rp,
            x + stat_w - delta_w,
            y,
            d,
            (anim.t - 0.35).max(0.0),
        );
        y += STAT_ROW_H;
    }
    enchants.paint(&p, x, y, stat_w, rar);
    y += enchants_h;
    for line in &c.lines {
        if let Some(cta) = crate::hud_tip_bar::marked_cta(line) {
            crate::hud_tip_bar::draw_cta(&p, x + stat_w / 2.0, y + TIP_LINE_H / 2.0, cta, 1.0);
            y += TIP_LINE_H;
            continue;
        }
        // Lines carry chat colour codes (`&7`, `&f`): draw them tagged, never as raw text.
        let g = tagged_galley(&p, line, TIP_LINE_SIZE, f32::INFINITY, theme::MUTED);
        p.galley(pos2(x, y), g, egui::Color32::WHITE);
        y += TIP_LINE_H;
    }
    // Reforge, perks, family, book, station and bedding sections, then the set's tiers.
    mid.paint(&p, x, y, stat_w);
    y += mid.height;
    set_l.paint(&p, x, y, stat_w);
    y += set_l.height;
    sections.paint(&p, x, y, stat_w, rarity::of(stack));
}

/// What identifies the item the tooltip shows, so its clock restarts when the hover moves to another.
fn hover_key(c: &orvale_core::gameplay::tip::Content) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    c.name.hash(&mut h);
    for (stat, value) in &c.stat_lines {
        (*stat as u8, value.to_bits()).hash(&mut h);
    }
    c.enchants.len().hash(&mut h);
    h.finish()
}

/// The optional sections under the stats: gem sockets, the ability, and the lore line. Each exists only when the
/// item has the data, so an item with none of them draws nothing here. The text is laid out first so the plate's
/// height is known before anything is drawn.
struct Sections {
    gems: Vec<Option<[u8; 3]>>,
    ability: Option<AbilityLayout>,
    /// How many abilities the item has, for the header's "Ability" or "Abilities".
    ability_count: usize,
    lore: Option<crate::hud_tip_rich::Rich>,
}

struct AbilityLayout {
    /// The ability's icon before its name: glyph code and colour.
    icon: (String, [u8; 3]),
    title: std::sync::Arc<egui::Galley>,
    /// The trigger shown as a key cap after the name: the bound key ("X") or a word ("PASSIVE").
    key: String,
    open: bool,
    /// The expanded body (cost line, damage line, description), laid out in full even while collapsed is not drawn.
    body: Option<crate::hud_tip_rich::Rich>,
    reveal: Option<usize>,
}

/// The ability's Shift state: expanded or not, and how many body characters are typed in so far.
#[derive(Clone, Copy)]
pub struct Expand {
    pub open: bool,
    pub reveal: Option<usize>,
}

/// Typing speed of the ability body, in characters a second.
const TYPE_RATE: f64 = 420.0;

/// The ability body is open only while Shift is physically held on the item shown (Nate, 12 Dec): letting go, or
/// moving to another item, collapses it. Opening types the body in fast.
fn ability_expand(c: &orvale_core::gameplay::tip::Content, a: &Anim) -> Expand {
    if c.ability.is_none() || !a.shift {
        return Expand {
            open: false,
            reveal: None,
        };
    }
    let typed = (f64::from(a.shift_t) * TYPE_RATE) as usize;
    // Capture only: freeze the typing at a character count to show the mid-type state.
    let typed = std::env::var("TERRANE_TIP_REVEAL")
        .ok()
        .and_then(|v| v.parse().ok())
        .map_or(typed, |n: usize| typed.min(n));
    Expand {
        open: true,
        reveal: Some(typed),
    }
}

/// The expanded ability body as tagged text: cooldown and mana on one line, the damage line, then the description.
pub fn ability_body(a: &orvale_core::gameplay::tip::Ability) -> String {
    let mut out = String::new();
    let mut costs = Vec::new();
    if let Some(cd) = a.cooldown_s {
        costs.push(format!("&aCooldown: {cd:.0}s"));
    }
    if let Some(m) = a.mana {
        costs.push(format!("&bMana: {m}"));
    }
    if !costs.is_empty() {
        out.push_str(&costs.join("    "));
        out.push('\n');
    }
    if let Some(d) = a.damage {
        out.push_str(&format!("&cDamage: {}\n", thousands(d.round() as u64)));
    }
    out.push_str("&7");
    out.push_str(&a.text);
    out
}

fn thousands(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

const SOCKET: f32 = 28.0;
const SOCKET_GAP: f32 = 10.0;
pub(crate) const SECTION_RULE_H: f32 = 22.0;
/// The ability name's gold (chat `&6`), shared by the name and its icon.
const ABILITY_GOLD: [u8; 3] = [0xFF, 0xAA, 0x00];
/// Key cap height, and the pixel font size inside it.
pub(crate) const CAP_H: f32 = 18.0;
const CAP_FONT: f32 = 22.0;

/// The trigger's key cap text: the key bound to the sword ability right now (rebinding updates it), or the trigger
/// word for any other ability.
fn trigger_label(a: &orvale_core::gameplay::tip::Ability) -> String {
    if a.trigger == orvale_core::sword_ability::TRIGGER {
        if let Some(k) = terrane_app::keys::live_label(terrane_app::keys::Action::SwordAbility) {
            return format!("PRESS {}", k.to_uppercase());
        }
    }
    a.trigger.to_uppercase()
}

/// Width of a key cap holding `text`.
pub(crate) fn cap_w(p: &Painter, text: &str) -> f32 {
    let g = p.layout_no_wrap(
        text.to_string(),
        terrane_app::menu::look::number_font(CAP_FONT),
        Color32::WHITE,
    );
    g.size().x + 10.0
}

/// A key cap: a dark plate with a lit top edge and a darker base, its label in the pixel font. Returns its width.
pub(crate) fn keycap(p: &Painter, left: Pos2, text: &str, ink: [u8; 3], edge: [u8; 3]) -> f32 {
    let w = cap_w(p, text);
    let r = Rect::from_min_size(left, vec2(w, CAP_H));
    p.rect_filled(r, 2.0, colour(mix(edge, [16, 16, 26], 0.8)));
    p.rect_stroke(
        r,
        2.0,
        Stroke::new(1.0_f32, colour(mix(edge, [16, 16, 26], 0.35))),
        egui::StrokeKind::Inside,
    );
    p.line_segment(
        [
            pos2(r.left() + 2.0, r.bottom() - 1.5),
            pos2(r.right() - 2.0, r.bottom() - 1.5),
        ],
        Stroke::new(2.0_f32, colour(mix(edge, [0, 0, 0], 0.55))),
    );
    p.text(
        pos2(r.center().x, r.center().y),
        Align2::CENTER_CENTER,
        text,
        terrane_app::menu::look::number_font(CAP_FONT),
        colour(ink),
    );
    w
}

/// The Shift cap's label: `HOLD SHIFT` while collapsed, `SHIFT` while it is held and the body is open.
fn shift_label(open: bool) -> &'static str {
    if open {
        "SHIFT"
    } else {
        "HOLD SHIFT"
    }
}

/// Width of the Shift toggle, one key cap.
fn shift_w(p: &Painter, open: bool) -> f32 {
    cap_w(p, shift_label(open))
}

/// The Shift toggle at the right of the title row, one cap `+ SHIFT` (minus when open), its right edge at `right`.
fn shift_caps(p: &Painter, right: f32, top: f32, open: bool, rgb: [u8; 3]) {
    let left = right - shift_w(p, open);
    keycap(
        p,
        pos2(left, top),
        shift_label(open),
        [0xDD, 0xDD, 0xE6],
        rgb,
    );
}

/// The ability title row's height: tall enough for a key cap, with everything centred on its middle.
const ABILITY_ROW_H: f32 = CAP_H + 4.0;

impl Sections {
    fn new(p: &Painter, c: &orvale_core::gameplay::tip::Content, wrap_w: f32, ex: Expand) -> Self {
        let ability = c.ability.as_ref().map(|a| AbilityLayout {
            icon: a
                .icon
                .clone()
                .unwrap_or_else(|| ("E002".into(), ABILITY_GOLD)),
            title: tagged_galley(
                p,
                &format!("&6&l{}", a.name),
                TIP_LINE_SIZE,
                f32::INFINITY,
                theme::MUTED,
            ),
            key: trigger_label(a),
            open: ex.open,
            body: ex.open.then(|| {
                crate::hud_tip_rich::rich(
                    p,
                    &ability_body(a),
                    TIP_LINE_SIZE,
                    wrap_w,
                    theme::MUTED,
                    ex.reveal,
                )
            }),
            reveal: ex.reveal,
        });
        let lore = c.lore.as_ref().map(|l| {
            crate::hud_tip_rich::rich_aligned(p, l, TIP_LINE_SIZE, wrap_w, theme::FAINT, None, true)
        });
        Self {
            gems: c.gems.clone(),
            ability_count: ability.is_some() as usize,
            ability,
            lore,
        }
    }

    fn height(&self) -> f32 {
        let mut h = 0.0;
        if !self.gems.is_empty() {
            h += SECTION_RULE_H + SOCKET + 8.0;
        }
        if let Some(a) = &self.ability {
            h += SECTION_RULE_H + ABILITY_ROW_H + 2.0;
            if let Some(b) = &a.body {
                h += b.height() + 2.0;
            }
        }
        if let Some(l) = &self.lore {
            h += 6.0 + l.height();
        }
        h
    }

    fn paint(&self, p: &Painter, x: f32, mut y: f32, w: f32, rar: Rarity) {
        let rgb = rar.colour();
        if !self.gems.is_empty() {
            labelled_rule(p, x, y + 4.0, w, "Gemstones", rgb);
            y += SECTION_RULE_H;
            let n = self.gems.len() as f32;
            let total = n * SOCKET + (n - 1.0) * SOCKET_GAP;
            let mut sx = x + (w - total) / 2.0;
            for gem in &self.gems {
                socket(
                    p,
                    Rect::from_min_size(pos2(sx, y), vec2(SOCKET, SOCKET)),
                    *gem,
                    rgb,
                );
                sx += SOCKET + SOCKET_GAP;
            }
            y += SOCKET + 8.0;
        }
        if let Some(a) = &self.ability {
            let label = if self.ability_count > 1 {
                "Abilities"
            } else {
                "Ability"
            };
            labelled_rule(p, x, y + 4.0, w, label, rgb);
            y += SECTION_RULE_H;
            // Icon, name and key caps share one middle line.
            let mid = y + ABILITY_ROW_H / 2.0;
            terrane_app::menu::sprite::draw_mono(
                p,
                orvale_core::glyphs::glyph(&a.icon.0),
                ABILITY_GOLD,
                pos2(x, mid - 7.0),
                1.0,
            );
            let title = a.title.clone();
            let tw = title.size().x;
            let th = title.size().y;
            p.galley(
                pos2(x + crate::hud_tip_rich::ICON_ROOM, mid - th / 2.0),
                title,
                Color32::WHITE,
            );
            keycap(
                p,
                pos2(
                    x + crate::hud_tip_rich::ICON_ROOM + tw + 8.0,
                    mid - CAP_H / 2.0,
                ),
                &a.key,
                [0xFF, 0xFF, 0x55],
                [0xFF, 0xFF, 0x55],
            );
            shift_caps(p, x + w, mid - CAP_H / 2.0, a.open, rgb);
            y += ABILITY_ROW_H + 2.0;
            if let Some(b) = &a.body {
                crate::hud_tip_rich::paint(p, pos2(x, y), b, a.reveal);
                y += b.height() + 2.0;
            }
        }
        if let Some(l) = &self.lore {
            crate::hud_tip_rich::paint(p, pos2(x, y + 6.0), l, None);
        }
    }
}

/// A divider with a label between two diamonds: `-- * Gemstones * --`.
pub fn labelled_rule(p: &Painter, x: f32, y: f32, w: f32, label: &str, rgb: [u8; 3]) {
    let rc = colour(mix(rgb, theme::RULE, 0.65));
    let galley = p.layout_no_wrap(
        label.to_string(),
        terrane_app::hud::tip_bold(TIP_LINE_SIZE),
        colour(mix(rgb, [255, 255, 255], 0.35)),
    );
    let cx = x + w / 2.0;
    let tw = galley.size().x;
    let gap = 10.0 + 6.0;
    p.line_segment(
        [pos2(x, y + 6.0), pos2(cx - tw / 2.0 - gap, y + 6.0)],
        Stroke::new(1.0_f32, rc),
    );
    p.line_segment(
        [pos2(cx + tw / 2.0 + gap, y + 6.0), pos2(x + w, y + 6.0)],
        Stroke::new(1.0_f32, rc),
    );
    for sx in [cx - tw / 2.0 - 10.0, cx + tw / 2.0 + 10.0] {
        diamond(p, pos2(sx, y + 6.0), 3.0, colour(rgb));
    }
    p.galley(pos2(cx - tw / 2.0, y - 4.0), galley, Color32::WHITE);
}

/// A divider with one diamond in the middle and a small one either side.
pub fn diamond_rule(p: &Painter, x: f32, y: f32, w: f32, rgb: [u8; 3], rule: [u8; 3]) {
    let rc = colour(rule);
    let cx = x + w / 2.0;
    p.line_segment(
        [pos2(x, y + 6.0), pos2(cx - 10.0, y + 6.0)],
        Stroke::new(1.0_f32, rc),
    );
    p.line_segment(
        [pos2(cx + 10.0, y + 6.0), pos2(x + w, y + 6.0)],
        Stroke::new(1.0_f32, rc),
    );
    diamond(p, pos2(cx, y + 6.0), 4.0, colour(rgb));
    diamond(p, pos2(cx - 9.0, y + 6.0), 2.0, rc);
    diamond(p, pos2(cx + 9.0, y + 6.0), 2.0, rc);
}

fn diamond(p: &Painter, c: Pos2, r: f32, col: Color32) {
    p.add(egui::Shape::convex_polygon(
        vec![
            c + vec2(0.0, -r),
            c + vec2(r, 0.0),
            c + vec2(0.0, r),
            c + vec2(-r, 0.0),
        ],
        col,
        Stroke::NONE,
    ));
}

/// One gem socket: a dark bevelled slot with the gem (a lit and shaded diamond) when filled, a dim diamond when empty.
pub fn socket(p: &Painter, r: Rect, gem: Option<[u8; 3]>, rgb: [u8; 3]) {
    terrane_app::menu::plate::fill_bevel(p, r, 8.0, colour([14, 16, 26]));
    terrane_app::menu::plate::stroke_bevel(p, r, 8.0, colour(mix(rgb, [0, 0, 0], 0.5)));
    terrane_app::menu::plate::stroke_bevel(
        p,
        r.shrink(3.0),
        6.0,
        colour(mix(rgb, theme::NIGHT, 0.7)),
    );
    let c = r.center();
    match gem {
        Some(g) => {
            let lite = mix(g, [255, 255, 255], 0.55);
            let dk = mix(g, [0, 0, 0], 0.5);
            let rr = 8.0;
            diamond(p, c, rr, colour(g));
            p.add(egui::Shape::convex_polygon(
                vec![c + vec2(0.0, -rr), c + vec2(rr, 0.0), c],
                colour(lite),
                Stroke::NONE,
            ));
            p.add(egui::Shape::convex_polygon(
                vec![c + vec2(0.0, rr), c + vec2(rr, 0.0), c],
                colour(dk),
                Stroke::NONE,
            ));
        }
        None => diamond(p, c, 3.0, colour(mix(rgb, theme::NIGHT, 0.6))),
    }
}

/// The tooltip header: a square preview on the left (its background a dark shade of the rarity colour, its border a
/// light shade), and the item's name beside it in the light shade. Under the name, the rarity pill (dark fill, light
/// ink and border, a sparkle on each side for Legendary) and a grey pill with the kind: sword, drill, chestplate.
fn header(p: &Painter, x: f32, y: f32, stack: &Stack, name: &str, rar: Rarity) {
    let base_rgb = rar.colour();
    let dark = mix(base_rgb, [0, 0, 0], 0.62);
    let light = mix(base_rgb, [255, 255, 255], 0.38);
    // A coloured item tints its preview tile (fill, outline, inner line) in its own colour; the name and pills keep
    // the rarity colour, and the plate's outer outline stays the rarity's.
    let tile = orvale_core::gameplay::kind::dye_colour(stack);
    let (tile_dark, tile_light, tile_base) = tile.map_or((dark, light, base_rgb), |c| {
        (mix(c, [0, 0, 0], 0.55), mix(c, [255, 255, 255], 0.3), c)
    });
    // The preview is a bevelled frame: a dark fill, a gloss on its top half, a rarity outline and an inner rarity
    // line that follows the bevel.
    let icon = Rect::from_min_size(pos2(x, y), vec2(TIP_HEAD_ICON, TIP_HEAD_ICON));
    terrane_app::menu::plate::fill_bevel(p, icon, TIP_HEAD_CUT, colour(tile_dark));
    let gloss = Rect::from_min_max(
        icon.min + vec2(3.0, 3.0),
        pos2(icon.right() - 3.0, icon.center().y),
    );
    p.rect_filled(gloss, 0.0, Color32::from_white_alpha(20));
    terrane_app::menu::plate::stroke_bevel(p, icon, TIP_HEAD_CUT, colour(tile_light));
    terrane_app::menu::plate::stroke_bevel(
        p,
        icon.shrink(3.0),
        TIP_HEAD_CUT - 2.0,
        colour(tile_base),
    );
    terrane_app::hud::model::paint_icon(p, icon.shrink(7.0), stack);

    let tx = x + TIP_HEAD_ICON + 10.0;
    p.text(
        pos2(tx, y - 1.0),
        Align2::LEFT_TOP,
        name,
        display(TIP_HEAD_NAME),
        colour(light),
    );
    // The pills sit under the title and run down to the preview's bottom edge, so the two labels and the preview read
    // as one block.
    let py = y + TIP_HEAD_NAME + 9.0;
    let pill_h = (y + TIP_HEAD_ICON) - py;
    let label = rar.name().to_uppercase();
    let stars = rar >= Rarity::Legendary;
    let rarity_w = pill_width(p, &label, stars);
    let rarity_rect = Rect::from_min_size(pos2(tx, py), vec2(rarity_w, pill_h));
    // Rarity ink is near-white with a dark drop shadow, so it stays legible on every rarity fill.
    let ink = mix(base_rgb, [255, 255, 255], 0.9);
    pill(p, rarity_rect, &label, base_rgb, ink, dark);
    if stars {
        sparkle(
            p,
            pos2(rarity_rect.left() + 8.0, rarity_rect.center().y),
            colour(light),
        );
        sparkle(
            p,
            pos2(rarity_rect.right() - 8.0, rarity_rect.center().y),
            colour(light),
        );
    }

    let kind = orvale_core::gameplay::kind::kind(stack);
    let kind_w = pill_width(p, kind, false);
    let kind_rect = Rect::from_min_size(pos2(rarity_rect.right() + 6.0, py), vec2(kind_w, pill_h));
    // An ingredient reads MATERIAL in chat Yellow. A stack whose own kind is MATERIAL turns that pill yellow; any
    // other kind (BLOCK, FOOD) gets a second yellow pill beside it.
    let ingredient = orvale_core::gameplay::kind::is_ingredient(stack);
    // A kind that already reads MATERIAL (seeds, dust, ingots) is yellow whether or not a recipe uses it yet, so the
    // word is never gray.
    if kind == "MATERIAL" {
        pill(
            p,
            kind_rect,
            kind,
            MATERIAL_BASE,
            MATERIAL_INK,
            MATERIAL_DARK,
        );
    } else if kind == "CONSUMABLE" {
        pill(
            p,
            kind_rect,
            kind,
            CONSUMABLE_BASE,
            CONSUMABLE_INK,
            CONSUMABLE_DARK,
        );
    } else {
        pill(
            p,
            kind_rect,
            kind,
            [44, 46, 58],
            [232, 234, 242],
            [58, 61, 76],
        );
    }
    let mut after = kind_rect.right();
    if tile.is_some() {
        let w = crate::hud_tip_colourful::width(p);
        let r = Rect::from_min_size(pos2(after + 6.0, py), vec2(w, pill_h));
        crate::hud_tip_colourful::pill(p, r, p.ctx().input(|i| i.time));
        // The rainbow moves every frame; ask for the next one so it keeps moving on a still screen.
        p.ctx().request_repaint();
        after = r.right();
    }
    if ingredient && kind != "MATERIAL" {
        let w = pill_width(p, "MATERIAL", false);
        let r = Rect::from_min_size(pos2(after + 6.0, py), vec2(w, pill_h));
        pill(p, r, "MATERIAL", MATERIAL_BASE, MATERIAL_INK, MATERIAL_DARK);
        after = r.right();
    }
    // Living-world items (seeds, saplings, flowers) get a green NATURE pill.
    if orvale_core::gameplay::kind::is_nature(stack) {
        let w = pill_width(p, "NATURE", false);
        let r = Rect::from_min_size(pos2(after + 6.0, py), vec2(w, pill_h));
        pill(p, r, "NATURE", NATURE_BASE, NATURE_INK, NATURE_DARK);
        after = r.right();
    }
    // Armour in a set gets a third pill, themed to the set: the set's own colour for border, fill and ink.
    if let Some((set_label, set_rgb)) = set_pill(stack) {
        let set_w = pill_width(p, &set_label, false);
        let set_rect = Rect::from_min_size(pos2(after + 6.0, py), vec2(set_w, pill_h));
        pill(
            p,
            set_rect,
            &set_label,
            set_rgb,
            mix(set_rgb, [255, 255, 255], 0.8),
            mix(set_rgb, [0, 0, 0], 0.62),
        );
    }
}

/// The MATERIAL pill: chat Yellow (`&e`, FF FF 55) for the label and border on a dark yellow-brown fill.
/// CONSUMABLE: chat Light Purple (`&d`, FF 55 FF), same recipe as MATERIAL.
const CONSUMABLE_BASE: [u8; 3] = [0xFF, 0x55, 0xFF];
const CONSUMABLE_INK: [u8; 3] = [0xFF, 0x55, 0xFF];
const CONSUMABLE_DARK: [u8; 3] = [0x4A, 0x14, 0x4A];
/// NATURE: chat Green (`&a`, 55 FF 55), same recipe as MATERIAL.
const NATURE_BASE: [u8; 3] = [0x55, 0xFF, 0x55];
const NATURE_INK: [u8; 3] = [0x55, 0xFF, 0x55];
const NATURE_DARK: [u8; 3] = [0x0C, 0x44, 0x0C];
const MATERIAL_BASE: [u8; 3] = [0xFF, 0xFF, 0x55];
const MATERIAL_INK: [u8; 3] = [0xFF, 0xFF, 0x55];
const MATERIAL_DARK: [u8; 3] = [0x4A, 0x42, 0x08];

/// The set pill's label ("GLOW STEEL SET") and colour for a piece of armour, or None for anything outside a set.
fn set_pill(stack: &Stack) -> Option<(String, [u8; 3])> {
    let Stack::Gear(gear) = stack else {
        return None;
    };
    let set = orvale_core::gameplay::sets::set_of(gear.item)?;
    Some((
        format!("{} SET", set.name.to_uppercase()),
        orvale_core::stats::set_colour(set.key),
    ))
}

/// `tip_width`, remembered per tooltip. Measuring the width lays out every stat row's text, and a tooltip redraws every
/// frame while it is open, so the width is kept in egui's temp memory under a hash of everything that sets it (the
/// item's rarity and kind, its name, stats, parts, set and ability, and the UI scale). The key changes when any of
/// that changes, so a reforge or a new stack measures again; an unchanged tooltip measures once.
fn cached_tip_width(
    ctx: &Context,
    p: &Painter,
    stack: &Stack,
    c: &orvale_core::gameplay::tip::Content,
) -> f32 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (rarity::of(stack) as u8).hash(&mut h);
    orvale_core::gameplay::kind::kind(stack).hash(&mut h);
    c.name.hash(&mut h);
    ctx.pixels_per_point().to_bits().hash(&mut h);
    for (stat, value) in &c.stat_lines {
        (*stat as u8, value.to_bits()).hash(&mut h);
    }
    for part in &c.stat_parts {
        (part.stat as u8, part.source as u8, part.value.to_bits()).hash(&mut h);
    }
    if let Some(set) = &c.set {
        set.key.hash(&mut h);
    }
    (c.top.len(), c.blocks.len(), c.set_blocks.len()).hash(&mut h);
    for chip in &c.enchants {
        (&chip.name, &chip.level).hash(&mut h);
    }
    if let Some(a) = &c.ability {
        (&a.name, &a.trigger).hash(&mut h);
    }
    let id = Id::unique(("hud_tip_width", h.finish()));
    if let Some(w) = ctx.data(|d| d.get_temp::<f32>(id)) {
        return w;
    }
    let w = tip_width(p, stack, c);
    ctx.data_mut(|d| d.insert_temp(id, w));
    w
}

/// The tooltip's width: the standard width, or wider when the header row or a set row needs more room. The header row
/// is the preview, the name, and the rarity and kind pills beside each other. A set row is its label column, its icon,
/// its name and its amount.
fn tip_width(p: &Painter, stack: &Stack, c: &orvale_core::gameplay::tip::Content) -> f32 {
    let rar = rarity::of(stack);
    let label = rar.name().to_uppercase();
    let stars = rar >= Rarity::Legendary;
    let kind = orvale_core::gameplay::kind::kind(stack);
    let name_w = p
        .layout_no_wrap(c.name.clone(), display(TIP_HEAD_NAME), Color32::WHITE)
        .size()
        .x;
    let set_w = set_pill(stack).map_or(0.0, |(l, _)| 6.0 + pill_width(p, &l, false));
    let mat_w = if orvale_core::gameplay::kind::is_ingredient(stack) && kind != "MATERIAL" {
        6.0 + pill_width(p, "MATERIAL", false)
    } else {
        0.0
    };
    let col_w = if orvale_core::gameplay::kind::dye_colour(stack).is_some() {
        6.0 + crate::hud_tip_colourful::width(p)
    } else {
        0.0
    };
    let nature_w = if orvale_core::gameplay::kind::is_nature(stack) {
        6.0 + pill_width(p, "NATURE", false)
    } else {
        0.0
    };
    let pills_w = pill_width(p, &label, stars)
        + 6.0
        + pill_width(p, kind, false)
        + col_w
        + mat_w
        + nature_w
        + set_w;
    let head_w = TIP_PAD + TIP_HEAD_ICON + 10.0 + name_w.max(pills_w) + TIP_PAD;
    let mut need = head_w;
    // Four or more enchants get a wider plate, so their chips sit about three to a row instead of one or two.
    if c.enchants.len() >= 4 {
        need = need.max(crate::hud_tip_enchants::WIDE);
    }
    if let Some(a) = &c.ability {
        let title = tagged_galley(
            p,
            &format!("&l{}", a.name),
            TIP_LINE_SIZE,
            f32::INFINITY,
            theme::MUTED,
        );
        need = need.max(
            title.size().x
                + crate::hud_tip_rich::ICON_ROOM
                + 8.0
                + cap_w(p, &trigger_label(a))
                + 12.0
                + shift_w(p, false)
                + 2.0 * TIP_PAD,
        );
    }
    // A stat row is its icon, its name, a short leader of dots, and its amount (the breakdown included).
    let text_w = |text: &str| {
        p.layout_no_wrap(text.to_string(), body(TIP_LINE_SIZE), Color32::WHITE)
            .size()
            .x
    };
    for (stat, value) in &c.stat_lines {
        let parts: Vec<_> = c
            .stat_parts
            .iter()
            .filter(|part| part.stat == *stat)
            .collect();
        let max = c.stat_max.iter().find(|(s, _)| s == stat).map(|(_, v)| *v);
        let amount_w: f32 = amount_segments(*stat, *value, &parts, max)
            .iter()
            .map(|(text, _)| text_w(text))
            .sum();
        let row_w = TIP_PAD + 22.0 + text_w(stat.info().name) + 36.0 + amount_w + TIP_PAD;
        need = need.max(row_w);
    }
    // Sections with plates, cells and chips read better a little wider than a bare stat tooltip.
    if !c.top.is_empty() || !c.blocks.is_empty() || !c.set_blocks.is_empty() {
        need = need.max(BLOCKS_WIDTH);
    }
    need.max(TIP_WIDTH).ceil()
}

/// The amount of a stat row as coloured segments: the total in the stat's colour, then the bracketed parts when a
/// reforge adds to the item's own line, e.g. `+7 (+6 base, +1 Swift)`. The base is blue, the reforge purple.
fn amount_segments(
    stat: orvale_core::stats::Stat,
    value: f32,
    parts: &[&orvale_core::stats::Part],
    max: Option<f32>,
) -> Vec<(String, Color32)> {
    use orvale_core::stats::{amount_text, source_colour, Source};
    let tint = colour(orvale_core::profile_page::tint(stat.info().name));
    let total = amount_text(stat, value);
    let mut out: Vec<(String, Color32)> = Vec::new();
    // A companion's stat shows its top value first, dim, so the player sees what levelling buys.
    if let Some(m) = max {
        out.push((
            format!("[max {}] ", amount_text(stat, m)),
            colour([0x6B, 0x6F, 0x93]),
        ));
    }
    // A stat with more than one part shows each part before the total, in its source's colour: a base or item line in
    // square brackets, a reforge bonus in round brackets. A stat with one part shows its total alone.
    if parts.len() > 1 {
        for part in parts {
            let rgb = source_colour(part.source);
            let c = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
            let text = match part.source {
                Source::Reforge => format!("({}) ", amount_text(stat, part.value)),
                _ => format!("[{}] ", amount_text(stat, part.value)),
            };
            out.push((text, c));
        }
    }
    out.push((total, tint));
    out
}
