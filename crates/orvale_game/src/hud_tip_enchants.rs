//! The tooltip's enchant block: a rule with a diamond, then every enchant as a chip (its name in caps, then a level
//! badge filled in the rarity colour of how far the level is toward its peak), laid out in centred rows that wrap.
//! While Shift is held, each enchant's effect follows under the block in the shared iconed text
//! (`hud_tip_rich`). Data comes from `orvale_core::gameplay::enchant::chips`; this file only lays out and draws.

use crate::hud_tip_rich::{self, Rich};
use egui::{pos2, vec2, Color32, Galley, Painter, Rect, Stroke};
use orvale_core::gameplay::enchant::{Chip, Kind};
use orvale_core::theme;
use std::sync::Arc;
use terrane_app::hud::{colour, tip_bold as body_bold};
use terrane_app::menu::look::number_font;
use terrane_app::menu::tooltip::mix;

/// Space between a name and its badge, and between two chips.
const NAME_GAP: f32 = 4.0;
const CHIP_GAP: f32 = 9.0;
/// A row of chips, and the room the rule takes above the block.
const ROW_H: f32 = 24.0;
const RULE_H: f32 = 18.0;
/// The "[SHIFT] enchant details" caption under the chips.
const HINT_H: f32 = 24.0;
/// The plate width a tooltip with four or more enchants asks for.
pub const WIDE: f32 = 344.0;
/// Room between the effect lines shown with Shift.
const NOTE_GAP: f32 = 3.0;

struct ChipLayout {
    name: Arc<Galley>,
    level: Arc<Galley>,
    shadow: Arc<Galley>,
    badge_w: f32,
    rgb: [u8; 3],
    width: f32,
}

/// The block, laid out: centred rows of chips, the Shift notes, and the whole height.
pub struct Block {
    rows: Vec<(f32, Vec<ChipLayout>)>,
    /// The Shift view: enchants grouped under Gilded, Pact and Enchants titles, each with pips and its effect.
    grouped: Vec<Group>,
    pub height: f32,
}

struct Group {
    title: &'static str,
    rgb: [u8; 3],
    items: Vec<Entry>,
}

struct Entry {
    chip: ChipLayout,
    on: u8,
    total: u8,
    effect: Rich,
}

/// The height of one enchant in the Shift view: its name row, then its effect lines.
const ENTRY_NAME_H: f32 = 24.0;
const PIP: f32 = 7.0;

impl Block {
    /// Lays out `chips` to fit `width`. `notes` adds each enchant's effect under the block.
    pub fn new(p: &Painter, chips: &[Chip], width: f32, size: f32, notes: bool) -> Block {
        if chips.is_empty() {
            return Block {
                rows: Vec::new(),
                grouped: Vec::new(),
                height: 0.0,
            };
        }
        let layout = |chip: &Chip| {
            let name = p.layout_no_wrap(chip.name.clone(), body_bold(size), colour(chip.name_rgb));
            let rgb = chip.rarity.colour();
            let level = p.layout_no_wrap(chip.level.clone(), number_font(size), Color32::WHITE);
            let shadow = p.layout_no_wrap(
                chip.level.clone(),
                number_font(size),
                colour(mix(rgb, theme::SHADE, 0.75)),
            );
            let badge_w = level.size().x + 10.0;
            ChipLayout {
                width: name.size().x + NAME_GAP + badge_w,
                name,
                level,
                shadow,
                badge_w,
                rgb,
            }
        };
        if notes {
            let mut grouped: Vec<Group> = Vec::new();
            for chip in chips {
                let (title, rgb) = match chip.kind {
                    Kind::Gilded => ("Gilded", orvale_core::chat_palette::Chat::LightPurple.rgb()),
                    Kind::Pact => ("Pact", orvale_core::chat_palette::Chat::Red.rgb()),
                    Kind::Normal => ("Enchants", [110, 150, 255]),
                };
                let entry = Entry {
                    chip: layout(chip),
                    on: chip.level_n,
                    total: chip.peak,
                    effect: hud_tip_rich::rich_aligned(
                        p,
                        &chip.effect,
                        size,
                        width,
                        theme::MUTED,
                        None,
                        true,
                    ),
                };
                match grouped.iter_mut().find(|g| g.title == title) {
                    Some(g) => g.items.push(entry),
                    None => grouped.push(Group {
                        title,
                        rgb,
                        items: vec![entry],
                    }),
                }
            }
            let height = grouped
                .iter()
                .map(|g| {
                    crate::hud_tip::SECTION_RULE_H
                        + g.items
                            .iter()
                            .map(|e| ENTRY_NAME_H + e.effect.height() + NOTE_GAP + 2.0)
                            .sum::<f32>()
                })
                .sum::<f32>()
                + 4.0;
            return Block {
                rows: Vec::new(),
                grouped,
                height,
            };
        }
        let mut rows: Vec<(f32, Vec<ChipLayout>)> = vec![(0.0, Vec::new())];
        for chip in chips {
            push(&mut rows, layout(chip), width);
        }
        // The caption under the chips: Shift opens the details.
        let height = RULE_H + rows.len() as f32 * ROW_H + HINT_H + 4.0;
        Block {
            rows,
            grouped: Vec::new(),
            height,
        }
    }

    /// Draws the block from `(x, y)` across `width`. `accent` is the diamond's colour (the item's rarity).
    pub fn paint(&self, p: &Painter, x: f32, y: f32, width: f32, accent: [u8; 3]) {
        if !self.grouped.is_empty() {
            self.paint_grouped(p, x, y, width);
            return;
        }
        if self.rows.is_empty() {
            return;
        }
        crate::hud_tip::diamond_rule(p, x, y, width, accent, theme::RULE);
        let mut y = y + RULE_H;
        for (row_w, chips) in &self.rows {
            let mut cx = x + (width - row_w) / 2.0;
            for chip in chips {
                paint_chip(p, chip, cx, y);
                cx += chip.width + CHIP_GAP;
            }
            y += ROW_H;
        }
        // "[SHIFT] enchant details", centred and dim.
        let g = p.layout_no_wrap(
            "enchant details".to_string(),
            terrane_app::hud::body(11.5),
            colour([0x8D, 0x8A, 0xA6]),
        );
        let kw = crate::hud_tip::cap_w(p, "SHIFT") + 6.0;
        let mut sx = x + (width - kw - g.size().x) / 2.0;
        crate::hud_tip::keycap(
            p,
            pos2(sx, y + 3.0),
            "SHIFT",
            [0xFF, 0xE7, 0xB0],
            [0xB0, 0xB4, 0xD8],
        );
        sx += kw;
        p.galley(
            pos2(sx, y + 3.0 + (crate::hud_tip::CAP_H - g.size().y) / 2.0),
            g,
            Color32::WHITE,
        );
    }

    fn paint_grouped(&self, p: &Painter, x: f32, mut y: f32, width: f32) {
        for g in &self.grouped {
            crate::hud_tip::labelled_rule(p, x, y + 4.0, width, g.title, g.rgb);
            y += crate::hud_tip::SECTION_RULE_H;
            for e in &g.items {
                // The name and badge centred, then the pips, on one row.
                let pips_w = f32::from(e.total) * (PIP + 3.0);
                let row_w = e.chip.width + 8.0 + pips_w;
                let cx = x + (width - row_w) / 2.0;
                paint_chip(p, &e.chip, cx, y);
                let mut px = cx + e.chip.width + 8.0;
                for i in 0..e.total {
                    let c = pos2(px + PIP / 2.0, y + ENTRY_NAME_H / 2.0);
                    let fill = if i < e.on {
                        colour(g.rgb)
                    } else {
                        colour([0x2A, 0x2E, 0x4D])
                    };
                    let r = PIP / 2.0 + 1.0;
                    p.add(egui::Shape::convex_polygon(
                        vec![
                            c + vec2(0.0, -r),
                            c + vec2(r, 0.0),
                            c + vec2(0.0, r),
                            c + vec2(-r, 0.0),
                        ],
                        fill,
                        Stroke::new(1.0_f32, colour([5, 6, 15])),
                    ));
                    px += PIP + 3.0;
                }
                y += ENTRY_NAME_H;
                hud_tip_rich::paint(p, pos2(x, y), &e.effect, None);
                y += e.effect.height() + NOTE_GAP + 2.0;
            }
        }
    }
}

/// One chip: the name, then the level badge, from `(cx, y)`.
fn paint_chip(p: &Painter, chip: &ChipLayout, cx: f32, y: f32) {
    let name_h = chip.name.size().y;
    let ty = y + (ROW_H - name_h) / 2.0 - 1.0;
    p.galley(pos2(cx, ty), chip.name.clone(), Color32::WHITE);
    let bx = cx + chip.name.size().x + NAME_GAP;
    let badge = Rect::from_min_size(pos2(bx, y + 2.0), vec2(chip.badge_w, ROW_H - 4.0));
    p.rect_filled(badge, 2.0, colour(chip.rgb));
    // A darker inner edge at the bottom and right, so the badge reads as a raised pill.
    p.rect_stroke(
        badge,
        2.0,
        Stroke::new(1.0, colour(mix(chip.rgb, theme::SHADE, 0.45))),
        egui::StrokeKind::Inside,
    );
    let lx = badge.center().x - chip.level.size().x / 2.0;
    let ly = badge.center().y - chip.level.size().y / 2.0;
    p.galley(
        pos2(lx + 1.0, ly + 1.0),
        chip.shadow.clone(),
        Color32::WHITE,
    );
    p.galley(pos2(lx, ly), chip.level.clone(), Color32::WHITE);
}

/// Adds a chip to the last row, or starts a new row when it would pass `width`.
fn push(rows: &mut Vec<(f32, Vec<ChipLayout>)>, chip: ChipLayout, width: f32) {
    let row = rows.last_mut().expect("one row at least");
    if row.1.is_empty() {
        row.0 = chip.width;
        row.1.push(chip);
        return;
    }
    if row.0 + CHIP_GAP + chip.width <= width {
        row.0 += CHIP_GAP + chip.width;
        row.1.push(chip);
    } else {
        rows.push((chip.width, vec![chip]));
    }
}
