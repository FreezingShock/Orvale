//! The banner menu: a right-click on a banner opens the Pack on this face, in the shared well the block menus use
//! (`Hud::open_banner`). Every glyph of the game sits in a grid on the left; on the right a preview of the banner as it
//! will hang, the glyph's ink (the sixteen wool colours and two metals) and the cloth's colour. A click paints at once:
//! the design is kept per banner (`orvale_core::banner_designs`, by the banner's lower cell) and a cloth colour is a
//! block change the app sends to the world (`Hud::banner_recolour`).
use egui::{pos2, vec2, Align2, Color32, Context, Id, Painter, Rect, Sense, Stroke, Ui};
use orvale_core::banner_designs::{Design, DEFAULT_INK, INKS};
use orvale_core::banners;
use orvale_core::glyphs::GLYPHS;
use orvale_core::sound::Event;
use orvale_core::theme;
use terrane_app::game::BookFrame;
use terrane_app::hud::pack::{section_title, SECTION_TITLE_H};
use terrane_app::hud::{body, display, show_label_tip, Hud, LabelTip};
use terrane_app::menu::{plate, sprite};

const PAD: f32 = 12.0;
const GAP: f32 = 4.0;
/// The three columns: the banner's preview on the left, the glyphs in the middle, the swatches on the right.
const PREVIEW_W: f32 = 112.0;
const SWATCH: f32 = 18.0;
const SWATCH_COLS: usize = 6;
const SWATCH_GAP: f32 = 3.0;
const SWATCH_W: f32 = SWATCH_COLS as f32 * (SWATCH + SWATCH_GAP) - SWATCH_GAP;
const COLUMN_GAP: f32 = 16.0;

/// Draws the banner menu into the well.
pub fn show(ctx: &Context, frame: BookFrame, hud: &mut Hud) {
    let Some((lower, id)) = hud.banner_at else {
        return;
    };
    let Some((cloth, banner)) = banners::banner_of(id) else {
        return;
    };
    let r = frame.rect;
    egui::Area::new(Id::unique("hud_creative"))
        .fixed_pos(r.min)
        .order(egui::Order::Middle)
        .fade_in(false)
        .show(ctx, |ui| {
            ui.set_clip_rect(frame.clip.intersect(ui.clip_rect()));
            ui.set_min_size(r.size());
            let p = ui.painter().clone();
            let a = frame.alpha.clamp(0.0, 1.0);
            let design = hud.banner_designs.get(&lower).cloned();
            let ink = design
                .as_ref()
                .map_or(hud.banner_ink.unwrap_or(DEFAULT_INK), |d| d.ink);
            let (top, bottom) = (r.top() + PAD, r.bottom() - PAD);
            let preview = Rect::from_min_max(
                pos2(r.left() + PAD, top),
                pos2(r.left() + PAD + PREVIEW_W, bottom),
            );
            let swatches = Rect::from_min_max(
                pos2(r.right() - PAD - SWATCH_W, top),
                pos2(r.right() - PAD, bottom),
            );
            let grid = Rect::from_min_max(
                pos2(preview.right() + COLUMN_GAP, top),
                pos2(swatches.left() - COLUMN_GAP, bottom),
            );
            let pick = glyph_grid(ui, &p, grid, design.as_ref(), ink, a, frame.live)
                .or(preview_column(
                    ui,
                    &p,
                    preview,
                    cloth,
                    design.as_ref(),
                    ink,
                    a,
                    frame.live,
                ))
                .or(swatch_column(ui, &p, swatches, cloth, ink, a, frame.live));
            let state = banner.index();
            match pick {
                Some(Pick::Glyph(code)) => {
                    hud.banner_designs.insert(
                        lower,
                        Design {
                            glyph: code,
                            ink,
                            state,
                        },
                    );
                    hud.cues.push(Event::BannerPaint);
                }
                Some(Pick::Clear) => {
                    hud.banner_designs.remove(&lower);
                    hud.cues.push(Event::BannerClear);
                }
                Some(Pick::Ink(i)) => {
                    hud.banner_ink = Some(i);
                    if let Some(d) = hud.banner_designs.get_mut(&lower) {
                        d.ink = i;
                    }
                    hud.cues.push(Event::SlotClick);
                }
                Some(Pick::Cloth(c)) => {
                    if let Some(to) = banners::recoloured(id, c) {
                        hud.banner_at = Some((lower, to));
                        hud.banner_recolour = Some((lower, c));
                    }
                    hud.cues.push(Event::BannerPaint);
                }
                None => {}
            }
        });
}

/// What a click asked for.
enum Pick {
    Glyph(&'static str),
    Clear,
    Ink(usize),
    Cloth(usize),
}

fn rgb(c: [u8; 3], a: f32) -> Color32 {
    plate::col(c, a)
}

/// The cell size that fits `n` cells into `area` (largest first, 40 down to 20), and its column count.
fn fit(area: Rect, n: usize) -> (f32, usize) {
    let mut s = 34.0;
    while s > 16.0 {
        let cols = ((area.width() + GAP) / (s + GAP)).floor().max(1.0) as usize;
        let rows = n.div_ceil(cols);
        if rows as f32 * (s + GAP) - GAP <= area.height() {
            return (s, cols);
        }
        s -= 2.0;
    }
    let cols = ((area.width() + GAP) / (s + GAP)).floor().max(1.0) as usize;
    (s, cols)
}

fn glyph_grid(
    ui: &mut Ui,
    p: &Painter,
    area: Rect,
    design: Option<&Design>,
    ink: usize,
    a: f32,
    live: bool,
) -> Option<Pick> {
    section_title(p, area.min, area.width(), "Glyphs", a);
    let cells = Rect::from_min_max(
        pos2(area.left(), area.top() + SECTION_TITLE_H + 6.0),
        area.max,
    );
    let (s, cols) = fit(cells, GLYPHS.len());
    let ink_rgb = INKS[ink].2;
    let pointer = ui.ctx().input(|i| i.pointer.hover_pos());
    let mut out = None;
    for (n, (code, name, glyph)) in GLYPHS.iter().enumerate() {
        let (c, row) = (n % cols, n / cols);
        let cr = Rect::from_min_size(
            pos2(
                cells.left() + c as f32 * (s + GAP),
                cells.top() + row as f32 * (s + GAP),
            ),
            vec2(s, s),
        );
        if cr.top() > cells.bottom() {
            break;
        }
        let resp = ui.interact(
            cr,
            Id::unique(("banner_glyph", n)),
            if live { Sense::click() } else { Sense::hover() },
        );
        let on = design.is_some_and(|d| d.glyph == *code);
        let hover = resp.hovered() && live;
        plate::fill_bevel(
            p,
            cr,
            3.0,
            rgb(
                if on {
                    theme::HAZE_HI
                } else if hover {
                    theme::PANEL_HI
                } else {
                    theme::SHADE
                },
                a * 0.9,
            ),
        );
        plate::stroke_bevel(
            p,
            cr,
            3.0,
            rgb(
                if on {
                    theme::EMBER
                } else if hover {
                    theme::GLOW
                } else {
                    theme::RULE
                },
                a,
            ),
        );
        let mut gp = p.clone();
        gp.multiply_opacity(a);
        let px = ((s - 4.0) / 14.0).max(1.0);
        sprite::draw_mono_centred(
            &gp,
            &glyph[..],
            if on || hover { ink_rgb } else { theme::MUTED },
            cr.center(),
            px,
        );
        if resp.clicked() {
            out = Some(Pick::Glyph(code));
        }
        if let (true, Some(at)) = (hover, pointer) {
            let title = name.replace('_', " ");
            show_label_tip(
                ui.ctx(),
                &LabelTip {
                    title: &title,
                    title_rgb: theme::CREAM,
                    key: None,
                    lines: &["&7Click to paint it on the banner."],
                    accent: ink_rgb,
                    bar: None,
                },
                at,
            );
        }
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn preview_column(
    ui: &mut Ui,
    p: &Painter,
    area: Rect,
    cloth: usize,
    design: Option<&Design>,
    ink: usize,
    a: f32,
    live: bool,
) -> Option<Pick> {
    let w = area.width();
    section_title(p, area.min, w, "Banner", a);
    // The preview: the banner as it hangs, pixel for pixel, with its glyph.
    let top = area.top() + SECTION_TITLE_H + 4.0;
    let room = area.bottom() - top - 64.0;
    let px = (room / 32.0).clamp(2.0, 4.0).floor();
    let pw = 16.0 * px;
    let origin = pos2(area.center().x - pw / 2.0, top);
    let mut mesh = egui::Mesh::default();
    for (x, y, c) in banners::front_pixels(cloth) {
        mesh.add_colored_rect(
            Rect::from_min_size(origin + vec2(x as f32 * px, y as f32 * px), vec2(px, px)),
            rgb(c, a),
        );
    }
    p.add(egui::Shape::mesh(mesh));
    if let Some(d) = design {
        let (gx, gy, gs) = banners::GLYPH_PX;
        let g = orvale_core::glyphs::glyph(d.glyph);
        let gpx = gs * px / 14.0;
        let at = origin + vec2(gx * px, gy * px);
        let mut m = egui::Mesh::default();
        for (shift, c) in [(gpx * 0.6, [0x2B, 0x20, 0x40]), (0.0, d.rgb())] {
            for (yy, row) in g.iter().enumerate() {
                for (xx, ch) in row.bytes().enumerate() {
                    if ch == b'X' {
                        m.add_colored_rect(
                            Rect::from_min_size(
                                at + vec2(xx as f32 * gpx + shift, yy as f32 * gpx + shift),
                                vec2(gpx, gpx),
                            ),
                            rgb(c, a),
                        );
                    }
                }
            }
        }
        p.add(egui::Shape::mesh(m));
    }
    // Under the preview: what is painted, the colours, and a button to clear it.
    let mut y = top + 32.0 * px + 4.0;
    let label = design.map_or_else(|| "Plain cloth".to_owned(), |d| d.glyph_name());
    plate::text(
        p,
        pos2(area.center().x, y),
        Align2::CENTER_TOP,
        &title_case(&label),
        display(14.0),
        theme::CREAM,
        a,
    );
    y += 17.0;
    plate::text(
        p,
        pos2(area.center().x, y),
        Align2::CENTER_TOP,
        &format!("{} on {}", INKS[ink].1, INKS[cloth].1),
        body(12.0),
        theme::FAINT,
        a,
    );
    y += 18.0;
    let clear = Rect::from_min_size(pos2(area.left() + 4.0, y), vec2(w - 8.0, 22.0));
    let on = design.is_some();
    let resp = ui.interact(
        clear,
        Id::unique("banner_clear"),
        if live && on {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let hot = resp.hovered() && live && on;
    plate::fill_bevel(
        p,
        clear,
        4.0,
        rgb(if hot { theme::PANEL_HI } else { theme::SHADE }, a * 0.9),
    );
    plate::stroke_bevel(
        p,
        clear,
        4.0,
        rgb(if hot { theme::EMBER } else { theme::RULE }, a),
    );
    plate::text(
        p,
        clear.center(),
        Align2::CENTER_CENTER,
        "Clear glyph",
        body(12.0),
        if on { theme::CREAM } else { theme::STONE },
        a,
    );
    (resp.clicked() && on).then_some(Pick::Clear)
}

fn swatch_column(
    ui: &mut Ui,
    p: &Painter,
    area: Rect,
    cloth: usize,
    ink: usize,
    a: f32,
    live: bool,
) -> Option<Pick> {
    let mut out = None;
    let w = area.width();
    let mut y = area.top();
    for (title, count, chosen, ink_row) in [
        ("Glyph", INKS.len(), ink, true),
        ("Cloth", banners::COLOURS, cloth, false),
    ] {
        section_title(p, pos2(area.left(), y), w, title, a);
        y += SECTION_TITLE_H + 2.0;
        for i in 0..count {
            let sr = Rect::from_min_size(
                pos2(
                    area.left() + (i % SWATCH_COLS) as f32 * (SWATCH + SWATCH_GAP),
                    y + (i / SWATCH_COLS) as f32 * (SWATCH + SWATCH_GAP),
                ),
                vec2(SWATCH, SWATCH),
            );
            let resp = ui.interact(
                sr,
                Id::unique(("banner_swatch", ink_row, i)),
                if live { Sense::click() } else { Sense::hover() },
            );
            let c = if ink_row {
                INKS[i].2
            } else {
                banners::cloth_rgb(i)
            };
            let on = i == chosen;
            let hot = resp.hovered() && live;
            plate::fill_bevel(p, sr.shrink(if on { 0.0 } else { 1.5 }), 2.0, rgb(c, a));
            plate::stroke_bevel(
                p,
                sr,
                2.0,
                rgb(
                    if on {
                        theme::EMBER
                    } else if hot {
                        theme::GLOW
                    } else {
                        theme::SHADE
                    },
                    a,
                ),
            );
            if on {
                p.line_segment(
                    [
                        sr.left_bottom() + vec2(4.0, -3.0),
                        sr.right_bottom() + vec2(-4.0, -3.0),
                    ],
                    Stroke::new(1.5, rgb(theme::CREAM, a)),
                );
            }
            if resp.clicked() && !on {
                out = Some(if ink_row {
                    Pick::Ink(i)
                } else {
                    Pick::Cloth(i)
                });
            }
            if let (true, Some(at)) = (hot, resp.hover_pos()) {
                show_label_tip(
                    ui.ctx(),
                    &LabelTip {
                        title: INKS[i].1,
                        title_rgb: c,
                        key: None,
                        lines: if ink_row {
                            &["&7The glyph's colour."]
                        } else {
                            &["&7Dyes the cloth."]
                        },
                        accent: c,
                        bar: None,
                    },
                    at,
                );
            }
        }
        y += count.div_ceil(SWATCH_COLS) as f32 * (SWATCH + SWATCH_GAP) + 6.0;
    }
    out
}

fn title_case(s: &str) -> String {
    s.split(' ')
        .map(|w| {
            let mut c = w.chars();
            c.next()
                .map(|f| f.to_uppercase().collect::<String>() + c.as_str())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}
