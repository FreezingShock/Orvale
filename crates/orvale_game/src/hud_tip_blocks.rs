//! The rich sections of an item tooltip, drawn: titled dividers, level plates and bars, cost cells, pips, chips, hints,
//! dye swatches and set tiers. The data is `orvale_core::gameplay::tip_blocks`; this file lays each block out (so the
//! plate's height is known before anything is drawn) and paints it with the shared tooltip pieces: `labelled_rule`
//! for dividers, `keycap` for keys, `hud_tip_rich` for tagged text with attribute icons, Jersey 10 for numbers.

use crate::hud_tip::{keycap, labelled_rule, CAP_H, SECTION_RULE_H};
use crate::hud_tip_rich::{self, Rich};
use egui::{pos2, vec2, Align2, Color32, Painter, Pos2, Rect, Shape, Stroke};
use orvale_core::gameplay::tip_blocks::{self, Block, Cell, Chip};
use orvale_core::theme;
use terrane_app::hud::{body, body_bold, colour};
use terrane_app::menu::look::number_font;
use terrane_app::menu::tooltip::mix;

const SIZE: f32 = terrane_app::menu::tooltip::LINE_SIZE;
const PLATE_H: f32 = 22.0;
const BAR_H: f32 = 16.0;
const CHIP_H: f32 = 19.0;
const CHIP_GAP: f32 = 5.0;
const CELL_H: f32 = 38.0;
const TIER_H: f32 = 22.0;
const PIP: f32 = 9.0;
const SWATCH: f32 = 14.0;
const GAP: f32 = 4.0;
/// Room above a title divider, so it does not touch the row before it.
const TITLE_GAP: f32 = 5.0;

enum Item {
    Title {
        text: String,
        rgb: [u8; 3],
    },
    Text(Rich),
    Progress {
        label: String,
        have: u64,
        need: u64,
        rgb: [u8; 3],
    },
    Plate {
        text: String,
        rgb: [u8; 3],
    },
    Bar {
        frac: f32,
        text: String,
        rgb: [u8; 3],
    },
    Cells(Vec<Cell>, Vec<f32>),
    Pips {
        on: u8,
        total: u8,
        caption: String,
        rgb: [u8; 3],
    },
    Chips(Vec<(Chip, f32)>, Vec<Vec<usize>>),
    Hint {
        key: Option<String>,
        text: String,
    },
    Swatches {
        colours: Vec<[u8; 3]>,
        me: usize,
        per_row: usize,
    },
    Tier {
        label: String,
        glyph: Option<&'static str>,
        rich: Rich,
        on: bool,
        rgb: [u8; 3],
    },
}

/// The laid-out blocks and their total height.
pub struct Layout {
    items: Vec<(Item, f32)>,
    pub height: f32,
}

fn chip_w(p: &Painter, c: &Chip) -> f32 {
    let g = p.layout_no_wrap(c.text.to_uppercase(), body_bold(10.5), Color32::WHITE);
    g.size().x + 14.0 + if c.glyph.is_some() { 17.0 } else { 0.0 }
}

impl Layout {
    pub fn new(p: &Painter, blocks: &[Block], w: f32) -> Layout {
        let mut items = Vec::new();
        for b in blocks {
            let (item, h) = match b {
                Block::Title { text, rgb } => (
                    Item::Title {
                        text: text.clone(),
                        rgb: *rgb,
                    },
                    SECTION_RULE_H + TITLE_GAP,
                ),
                Block::Text { text } => {
                    let r = hud_tip_rich::rich_aligned(p, text, SIZE, w, theme::MUTED, None, true);
                    let h = r.height() + GAP;
                    (Item::Text(r), h)
                }
                Block::Plate { text, rgb } => (
                    Item::Plate {
                        text: text.clone(),
                        rgb: *rgb,
                    },
                    PLATE_H + 6.0,
                ),
                Block::Progress {
                    label,
                    have,
                    need,
                    rgb,
                } => {
                    let bar = bar_of(label, *have, *need, *rgb);
                    let h = crate::hud_tip_bar::tip_progress_height(&bar) + 4.0;
                    (
                        Item::Progress {
                            label: label.clone(),
                            have: *have,
                            need: *need,
                            rgb: *rgb,
                        },
                        h,
                    )
                }
                Block::Bar { frac, text, rgb } => (
                    Item::Bar {
                        frac: *frac,
                        text: text.clone(),
                        rgb: *rgb,
                    },
                    BAR_H + 4.0,
                ),
                Block::Cells(cells) => {
                    let widths = cells
                        .iter()
                        .map(|c| {
                            let v = p.layout_no_wrap(
                                c.value.clone(),
                                number_font(18.0),
                                Color32::WHITE,
                            );
                            let l = p.layout_no_wrap(
                                c.label.to_uppercase(),
                                body_bold(9.5),
                                Color32::WHITE,
                            );
                            (v.size().x + 20.0).max(l.size().x + 14.0).max(64.0)
                        })
                        .collect();
                    (Item::Cells(cells.clone(), widths), CELL_H + 8.0)
                }
                Block::Pips {
                    on,
                    total,
                    caption,
                    rgb,
                } => (
                    Item::Pips {
                        on: *on,
                        total: *total,
                        caption: caption.clone(),
                        rgb: *rgb,
                    },
                    18.0,
                ),
                Block::Chips(chips) => {
                    let sized: Vec<(Chip, f32)> =
                        chips.iter().map(|c| (c.clone(), chip_w(p, c))).collect();
                    let mut rows: Vec<Vec<usize>> = vec![Vec::new()];
                    let mut used = 0.0;
                    for (i, (_, cw)) in sized.iter().enumerate() {
                        let need = if rows.last().is_some_and(|r| r.is_empty()) {
                            *cw
                        } else {
                            used + CHIP_GAP + cw
                        };
                        if need > w && !rows.last().unwrap().is_empty() {
                            rows.push(vec![i]);
                            used = *cw;
                        } else {
                            rows.last_mut().unwrap().push(i);
                            used = need;
                        }
                    }
                    let h = rows.len() as f32 * (CHIP_H + 3.0) + 2.0;
                    (Item::Chips(sized, rows), h)
                }
                Block::Hint { key, text } => (
                    Item::Hint {
                        key: key.clone(),
                        text: text.clone(),
                    },
                    CAP_H + 6.0,
                ),
                Block::Swatches { colours, me } => {
                    let per_row = (((w + GAP) / (SWATCH + GAP)) as usize).max(1);
                    let rows = colours.len().div_ceil(per_row);
                    (
                        Item::Swatches {
                            colours: colours.clone(),
                            me: *me,
                            per_row,
                        },
                        rows as f32 * (SWATCH + GAP) + 4.0,
                    )
                }
                Block::Tier {
                    label,
                    glyph,
                    text,
                    on,
                    rgb,
                } => {
                    let (src, base) = if *on {
                        (text.clone(), theme::MUTED)
                    } else {
                        (tip_blocks::plain(text), [0x55, 0x55, 0x55])
                    };
                    let r = hud_tip_rich::rich(p, &src, SIZE, w - 80.0, base, None);
                    let r_h = r.height();
                    (
                        Item::Tier {
                            label: label.clone(),
                            glyph: *glyph,
                            rich: r,
                            on: *on,
                            rgb: *rgb,
                        },
                        TIER_H.max(r_h + 5.0),
                    )
                }
            };
            items.push((item, h));
        }
        let height = items.iter().map(|(_, h)| h).sum();
        Layout { items, height }
    }

    pub fn paint(&self, p: &Painter, x: f32, mut y: f32, w: f32) {
        for (item, h) in &self.items {
            paint_item(p, item, x, y, w);
            y += h;
        }
    }
}

/// The Collections bar for a block's numbers.
fn bar_of(label: &str, have: u64, need: u64, rgb: [u8; 3]) -> terrane_app::hud::TipBar<'_> {
    terrane_app::hud::TipBar {
        label: Some(label),
        have,
        need,
        rgb,
        percent: false,
        footer: None,
        second: None,
        second_rgb: None,
        heading: None,
    }
}

fn glyph(p: &Painter, code: &str, rgb: [u8; 3], at: Pos2) {
    terrane_app::menu::sprite::draw_mono(p, orvale_core::glyphs::glyph(code), rgb, at, 1.0);
}

fn paint_item(p: &Painter, item: &Item, x: f32, y: f32, w: f32) {
    let cx = x + w / 2.0;
    match item {
        Item::Title { text, rgb } => labelled_rule(p, x, y + 4.0 + TITLE_GAP, w, text, *rgb),
        Item::Text(r) => hud_tip_rich::paint(p, pos2(x, y), r, None),
        Item::Plate { text, rgb } => {
            let g = p.layout_no_wrap(text.clone(), body_bold(12.0), Color32::WHITE);
            let pw = (g.size().x + 44.0).max(140.0);
            let r = Rect::from_center_size(pos2(cx, y + 3.0 + PLATE_H / 2.0), vec2(pw, PLATE_H));
            let hex = |r: Rect, cut: f32| {
                vec![
                    pos2(r.left() + cut, r.top()),
                    pos2(r.right() - cut, r.top()),
                    pos2(r.right(), r.center().y),
                    pos2(r.right() - cut, r.bottom()),
                    pos2(r.left() + cut, r.bottom()),
                    pos2(r.left(), r.center().y),
                ]
            };
            p.add(Shape::convex_polygon(
                hex(r, 10.0),
                colour(mix(*rgb, [0, 0, 0], 0.7)),
                Stroke::NONE,
            ));
            p.add(Shape::closed_line(
                hex(r, 10.0),
                Stroke::new(2.0_f32, colour(*rgb)),
            ));
            let c = if *rgb == [0x55, 0x55, 0x55] {
                [0xC8, 0xC8, 0xD8]
            } else {
                [255, 255, 255]
            };
            p.text(
                r.center(),
                Align2::CENTER_CENTER,
                text,
                body_bold(12.0),
                colour(c),
            );
        }
        Item::Progress {
            label,
            have,
            need,
            rgb,
        } => {
            let bar = bar_of(label, *have, *need, *rgb);
            let id = egui::Id::unique(("tip_blocks_progress", label.as_str()));
            crate::hud_tip_bar::tip_progress(p, &p.ctx().clone(), id, pos2(x, y), w, &bar);
        }
        Item::Bar { frac, text, rgb } => {
            let r = Rect::from_center_size(pos2(cx, y + 2.0 + BAR_H / 2.0), vec2(w - 28.0, BAR_H));
            p.rect_filled(r, 1.0, colour([8, 9, 20]));
            let inner = r.shrink(2.0);
            let fw = (inner.width() * frac.clamp(0.0, 1.0)).floor();
            let mut sx = inner.left();
            while sx < inner.left() + fw {
                let cw = 6.0_f32.min(inner.left() + fw - sx);
                p.rect_filled(
                    Rect::from_min_size(pos2(sx, inner.top()), vec2(cw, inner.height())),
                    0.0,
                    colour(*rgb),
                );
                sx += 8.0;
            }
            p.rect_stroke(
                r,
                1.0,
                Stroke::new(1.0_f32, colour(mix(*rgb, [0x4A, 0x4F, 0x7E], 0.5))),
                egui::StrokeKind::Inside,
            );
            if !text.is_empty() {
                let f = number_font(15.0);
                for d in [
                    vec2(1.0, 0.0),
                    vec2(-1.0, 0.0),
                    vec2(0.0, 1.0),
                    vec2(0.0, -1.0),
                ] {
                    p.text(
                        r.center() + d,
                        Align2::CENTER_CENTER,
                        text,
                        f.clone(),
                        Color32::BLACK,
                    );
                }
                p.text(r.center(), Align2::CENTER_CENTER, text, f, Color32::WHITE);
            }
        }
        Item::Cells(cells, widths) => {
            let total: f32 = widths.iter().sum::<f32>() + 6.0 * (cells.len() as f32 - 1.0);
            let mut sx = cx - total / 2.0;
            for (c, cw) in cells.iter().zip(widths) {
                let r = Rect::from_min_size(pos2(sx, y + 2.0), vec2(*cw, CELL_H));
                p.rect_filled(r, 2.0, colour([11, 13, 29]));
                p.rect_stroke(
                    r,
                    2.0,
                    Stroke::new(1.0_f32, colour(mix(c.rgb, [0x2F, 0x33, 0x58], 0.75))),
                    egui::StrokeKind::Inside,
                );
                p.text(
                    pos2(r.center().x, r.top() + 9.0),
                    Align2::CENTER_CENTER,
                    c.label.to_uppercase(),
                    body_bold(9.5),
                    colour([0x77, 0x7A, 0x99]),
                );
                let g = p.layout_no_wrap(c.value.clone(), number_font(18.0), colour(c.rgb));
                let vw = g.size().x + 18.0;
                let vx = r.center().x - vw / 2.0;
                glyph(p, c.glyph, c.rgb, pos2(vx, r.top() + 17.0));
                p.galley(pos2(vx + 18.0, r.top() + 17.0), g, Color32::WHITE);
                sx += cw + 6.0;
            }
        }
        Item::Pips {
            on,
            total,
            caption,
            rgb,
        } => {
            let cap = p.layout_no_wrap(caption.clone(), body(11.5), colour([0x77, 0x7A, 0x99]));
            let pw = *total as f32 * (PIP + 5.0) - 5.0;
            let full = pw
                + if caption.is_empty() {
                    0.0
                } else {
                    10.0 + cap.size().x
                };
            let mut sx = cx - full / 2.0;
            for i in 0..*total {
                let c = pos2(sx + PIP / 2.0, y + 9.0);
                diamond(p, c, PIP / 2.0 + 1.0, colour([5, 6, 15]));
                diamond(
                    p,
                    c,
                    PIP / 2.0,
                    if i < *on {
                        colour(*rgb)
                    } else {
                        colour([0x2A, 0x2E, 0x4D])
                    },
                );
                sx += PIP + 5.0;
            }
            if !caption.is_empty() {
                p.galley(
                    pos2(sx + 5.0, y + 9.0 - cap.size().y / 2.0),
                    cap,
                    Color32::WHITE,
                );
            }
        }
        Item::Chips(chips, rows) => {
            let mut ry = y + 2.0;
            for row in rows {
                let tw: f32 = row.iter().map(|i| chips[*i].1).sum::<f32>()
                    + CHIP_GAP * (row.len() as f32 - 1.0).max(0.0);
                let mut sx = cx - tw / 2.0;
                for i in row {
                    let (c, cw) = &chips[*i];
                    let r = Rect::from_min_size(pos2(sx, ry), vec2(*cw, CHIP_H));
                    let (fill, edge, ink) = if c.dim {
                        ([24, 27, 51], [61, 65, 102], [0x77, 0x7A, 0x99])
                    } else {
                        (
                            mix(c.rgb, [10, 12, 28], 0.8),
                            mix(c.rgb, [0, 0, 0], 0.35),
                            c.rgb,
                        )
                    };
                    p.rect_filled(r, 2.0, colour(fill));
                    p.rect_stroke(
                        r,
                        2.0,
                        Stroke::new(1.0_f32, colour(edge)),
                        egui::StrokeKind::Inside,
                    );
                    let mut tx = r.left() + 7.0;
                    if let Some(g) = c.glyph {
                        glyph(p, g, ink, pos2(tx, r.center().y - 7.0));
                        tx += 17.0;
                    }
                    p.text(
                        pos2(tx, r.center().y),
                        Align2::LEFT_CENTER,
                        c.text.to_uppercase(),
                        body_bold(10.5),
                        colour(ink),
                    );
                    sx += cw + CHIP_GAP;
                }
                ry += CHIP_H + 3.0;
            }
        }
        Item::Hint { key, text } => {
            let g = p.layout_no_wrap(text.clone(), body(11.5), colour([0x8D, 0x8A, 0xA6]));
            let kw = key
                .as_ref()
                .map_or(0.0, |k| crate::hud_tip::cap_w(p, k) + 6.0);
            let full = kw + g.size().x;
            let mut sx = cx - full / 2.0;
            if let Some(k) = key {
                keycap(
                    p,
                    pos2(sx, y + 3.0),
                    k,
                    [0xFF, 0xE7, 0xB0],
                    [0xB0, 0xB4, 0xD8],
                );
                sx += kw;
            }
            p.galley(
                pos2(sx, y + 3.0 + (CAP_H - g.size().y) / 2.0),
                g,
                Color32::WHITE,
            );
        }
        Item::Swatches {
            colours,
            me,
            per_row,
        } => {
            for (row, chunk) in colours.chunks(*per_row).enumerate() {
                let rw = chunk.len() as f32 * (SWATCH + GAP) - GAP;
                let mut sx = cx - rw / 2.0;
                for (i, c) in chunk.iter().enumerate() {
                    let r = Rect::from_min_size(
                        pos2(sx, y + 2.0 + row as f32 * (SWATCH + GAP)),
                        vec2(SWATCH, SWATCH),
                    );
                    p.rect_filled(r, 0.0, colour(*c));
                    p.rect_stroke(
                        r,
                        0.0,
                        Stroke::new(1.0_f32, Color32::BLACK),
                        egui::StrokeKind::Outside,
                    );
                    if row * per_row + i == *me {
                        p.rect_stroke(
                            r.expand(2.5),
                            0.0,
                            Stroke::new(1.5_f32, Color32::WHITE),
                            egui::StrokeKind::Outside,
                        );
                    }
                    sx += SWATCH + GAP;
                }
            }
        }
        Item::Tier {
            label,
            glyph: g,
            rich,
            on,
            rgb,
        } => {
            let tag = Rect::from_min_size(pos2(x, y + 2.0), vec2(36.0, 17.0));
            if *on {
                p.rect_filled(tag, 2.0, colour(*rgb));
            } else {
                p.rect_filled(tag, 2.0, colour([24, 27, 51]));
                p.rect_stroke(
                    tag,
                    2.0,
                    Stroke::new(1.0_f32, colour([74, 79, 126])),
                    egui::StrokeKind::Inside,
                );
            }
            p.text(
                tag.center(),
                Align2::CENTER_CENTER,
                label,
                body_bold(10.5),
                if *on {
                    colour([11, 13, 29])
                } else {
                    colour([0x77, 0x7A, 0x99])
                },
            );
            let mut tx = x + 46.0;
            if let Some(code) = g {
                glyph(
                    p,
                    code,
                    if *on { *rgb } else { [0x55, 0x55, 0x66] },
                    pos2(tx, y + 4.0),
                );
                tx += 20.0;
            }
            hud_tip_rich::paint(
                p,
                pos2(tx, y + 2.0 + (17.0 - rich.height()) / 2.0),
                rich,
                None,
            );
            if *on {
                glyph(
                    p,
                    tip_blocks::GLYPH_CHECK,
                    [0x55, 0xFF, 0x55],
                    pos2(x + w - 14.0, y + 4.0),
                );
            } else {
                glyph(
                    p,
                    tip_blocks::GLYPH_LOCK,
                    [0x66, 0x69, 0x88],
                    pos2(x + w - 14.0, y + 4.0),
                );
            }
        }
    }
}

fn diamond(p: &Painter, c: Pos2, r: f32, col: Color32) {
    p.add(Shape::convex_polygon(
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
