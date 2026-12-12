//! The tooltip's enchant block: a rule with a diamond, then every enchant as a chip (its name in caps, then a level
//! badge filled in the rarity colour of how far the level is toward its peak), laid out in centred rows that wrap.
//! While Shift is held, each enchant's effect follows under the block in the shared iconed text
//! (`hud_tip_rich`). Data comes from `orvale_core::gameplay::enchant::chips`; this file only lays out and draws.

use crate::hud_tip_rich::{self, Rich};
use egui::{pos2, vec2, Color32, Galley, Painter, Rect, Stroke};
use orvale_core::gameplay::enchant::Chip;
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
    notes: Vec<Rich>,
    pub height: f32,
}

impl Block {
    /// Lays out `chips` to fit `width`. `notes` adds each enchant's effect under the block.
    pub fn new(p: &Painter, chips: &[Chip], width: f32, size: f32, notes: bool) -> Block {
        if chips.is_empty() {
            return Block {
                rows: Vec::new(),
                notes: Vec::new(),
                height: 0.0,
            };
        }
        let mut rows: Vec<(f32, Vec<ChipLayout>)> = vec![(0.0, Vec::new())];
        for chip in chips {
            let name = p.layout_no_wrap(chip.name.clone(), body_bold(size), colour(chip.name_rgb));
            let rgb = chip.rarity.colour();
            let level = p.layout_no_wrap(chip.level.clone(), number_font(size), Color32::WHITE);
            let shadow = p.layout_no_wrap(
                chip.level.clone(),
                number_font(size),
                colour(mix(rgb, theme::SHADE, 0.75)),
            );
            let badge_w = level.size().x + 10.0;
            let layout = ChipLayout {
                width: name.size().x + NAME_GAP + badge_w,
                name,
                level,
                shadow,
                badge_w,
                rgb,
            };
            push(&mut rows, layout, width);
        }
        let notes: Vec<Rich> = if notes {
            chips
                .iter()
                .map(|c| hud_tip_rich::rich(p, &c.text, size, width, theme::MUTED, None))
                .collect()
        } else {
            Vec::new()
        };
        let notes_h = if notes.is_empty() {
            0.0
        } else {
            6.0 + notes.iter().map(|n| n.height() + NOTE_GAP).sum::<f32>()
        };
        let height = RULE_H + rows.len() as f32 * ROW_H + notes_h + 4.0;
        Block {
            rows,
            notes,
            height,
        }
    }

    /// Draws the block from `(x, y)` across `width`. `accent` is the diamond's colour (the item's rarity).
    pub fn paint(&self, p: &Painter, x: f32, y: f32, width: f32, accent: [u8; 3]) {
        if self.rows.is_empty() {
            return;
        }
        crate::hud_tip::diamond_rule(p, x, y, width, accent, theme::RULE);
        let mut y = y + RULE_H;
        for (row_w, chips) in &self.rows {
            let mut cx = x + (width - row_w) / 2.0;
            for chip in chips {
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
                cx += chip.width + CHIP_GAP;
            }
            y += ROW_H;
        }
        if !self.notes.is_empty() {
            y += 6.0;
            for note in &self.notes {
                hud_tip_rich::paint(p, pos2(x, y), note, None);
                y += note.height() + NOTE_GAP;
            }
        }
    }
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
