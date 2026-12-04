//! The Hearthbook: the central game menu (M). A hub of bevelled tiles, each with its own pixel icon and an
//! animated bevelled tooltip, and one page template that every tile opens.
//!
//! The look mixes the two menu styles: the sheet behind everything is liquid glass (style 1, or stone when
//! glass is off), and everything on it is the sharp plate style (style 2): cut corners, lined borders, gold
//! accents, Marcellus names and Spectral text. What the pages say comes from `orvale::hub`, which is data only.
use super::look::{self, body_font, display_font};
use super::plate::{self, col};
use super::{liquid, Menu, Page};
use egui::{Align2, Context, Id, Order, Painter, Pos2, Rect, Sense, Stroke, Ui, Vec2};
use orvale::gameplay::profile::Profile;
use orvale::hub::{self, Card, PageView, Tile};
use orvale::theme::{self, Rgb};

/// The hub sheet and a page sheet, in points. Both shrink to fit a small window.
const HUB_SIZE: Vec2 = Vec2::new(780.0, 580.0);
const PAGE_SIZE: Vec2 = Vec2::new(860.0, 620.0);
/// Gap from the sheet's edge to its content.
const PAD: f32 = 28.0;
/// One square tile, and the gap between tiles.
const TILE: f32 = 106.0;
const GAP: f32 = 14.0;
/// Icon pixels are drawn this many points wide on a tile, and on a page header.
const TILE_PX: f32 = 4.0;
/// Tile corner cut, and a card's.
const TILE_CUT: f32 = 10.0;
const CARD_CUT: f32 = 7.0;
/// How far a tile's shadow drops, and how far a hovered tile rises.
const DROP: f32 = 4.0;
const LIFT: f32 = 2.0;
/// Tooltip reveal time in seconds, its width, and how far it slides in.
const TIP_TIME: f32 = 0.18;
const TIP_W: f32 = 280.0;
const TIP_SLIDE: f32 = 10.0;
/// A page card's height and the gap between cards.
const CARD_H: f32 = 84.0;
/// A row of cards with no progress bar.
const CARD_H_SHORT: f32 = 62.0;
const CARD_GAP: f32 = 12.0;
/// Height of the band that fades the scrolling cards out at the bottom of a page.
const FADE_H: f32 = 30.0;

/// The hub page, and which tile to show as hovered with its tooltip fully open (capture presets only).
pub fn show(ctx: &Context, menu: &mut Menu, profile: &Profile) {
    backdrop(ctx);
    let screen = ctx.screen_rect();
    match menu.page {
        Page::Hub => {
            let rect = sheet(ctx, screen, HUB_SIZE);
            area(ctx, "hub", |ui| hub(ui, rect, menu, profile));
        }
        Page::HubPage(tile) => {
            let rect = sheet(ctx, screen, PAGE_SIZE);
            let view = hub::page(tile, profile);
            area(ctx, "hub_page", |ui| page(ui, rect, menu, &view));
        }
        _ => {}
    }
}

/// The world behind, blurred and cooled in glass, dimmed in stone.
fn backdrop(ctx: &Context) {
    if liquid::on(ctx) {
        liquid::scrim(ctx, liquid::DIM_TOP, liquid::DIM_BOTTOM);
    } else {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| look::dim(ui.painter(), ui.max_rect(), 0.82));
    }
}

/// Place a centred sheet of `size` (fitted to the screen) and draw its glass or stone body.
fn sheet(ctx: &Context, screen: Rect, size: Vec2) -> Rect {
    let size = size.min(screen.size() - Vec2::splat(32.0));
    let rect = Rect::from_center_size(screen.center(), size);
    if liquid::on(ctx) {
        liquid::sheet(ctx, rect);
    }
    rect
}

/// A full-screen foreground layer for the sheet's content.
fn area(ctx: &Context, id: &str, add: impl FnOnce(&mut Ui)) {
    // No fade-in: an area that appears fades up from clear, so a shot taken then came out washed out.
    egui::Area::new(Id::new(id))
        .fixed_pos(Pos2::ZERO)
        .order(Order::Foreground)
        .fade_in(false)
        .show(ctx, |ui| {
            ui.set_min_size(ctx.screen_rect().size());
            add(ui);
        });
}

/// The sheet's frame: a plate in stone; in glass, only the sharp lined border over the glass.
fn frame(ui: &Ui, rect: Rect) {
    let p = ui.painter();
    if liquid::on(ui.ctx()) {
        p.rect_stroke(
            rect.shrink(10.0),
            0.0,
            Stroke::new(1.0_f32, col(theme::RULE, 0.9)),
            egui::StrokeKind::Inside,
        );
    } else {
        p.add(egui::Shape::convex_polygon(
            plate::bevel_points(rect.translate(Vec2::new(0.0, 8.0)), 12.0),
            col(theme::SHADE, 0.9),
            Stroke::NONE,
        ));
        plate::fill_bevel(p, rect, 12.0, col(theme::PANEL, 1.0));
        plate::stroke_bevel(p, rect, 12.0, col(theme::STROKE, 1.0));
        p.rect_stroke(
            rect.shrink(plate::LINE_INSET + 2.0),
            0.0,
            Stroke::new(1.0_f32, col(theme::RULE, 1.0)),
            egui::StrokeKind::Inside,
        );
    }
}

/// Draw an icon with its top-left at `at`, each pixel `px` points, at `fade`. Locked icons go grey.
fn icon(p: &Painter, icon: &hub::Icon, at: Pos2, px: f32, fade: f32, grey: bool) {
    for (y, row) in icon.iter().enumerate() {
        for (x, ch) in row.chars().enumerate() {
            let Some(c) = hub::icon_color(ch) else {
                continue;
            };
            let c = if grey { grey_of(c) } else { c };
            let r = Rect::from_min_size(
                at + Vec2::new(x as f32 * px, y as f32 * px),
                Vec2::splat(px),
            );
            p.rect_filled(r, 0.0, col(c, fade));
        }
    }
}

fn grey_of(c: Rgb) -> Rgb {
    let l = (c[0] as u32 * 3 + c[1] as u32 * 6 + c[2] as u32) / 10;
    let l = (l as f32 * 0.7) as u8;
    [l, l, l.saturating_add(14)]
}

fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}

/// The hub: header, the profile banner, then the groups of tiles in their rows, and a footer of hints.
fn hub(ui: &mut Ui, rect: Rect, menu: &mut Menu, profile: &Profile) {
    frame(ui, rect);
    let inner = rect.shrink(PAD);
    let p = ui.painter().clone();
    // Header: the cairn mark, the book's name and a gold rule.
    let mark = Rect::from_min_size(inner.min, Vec2::splat(34.0));
    look::logo_mark(&p, mark);
    plate::text(
        &p,
        Pos2::new(mark.right() + 12.0, mark.center().y),
        Align2::LEFT_CENTER,
        "Hearthbook",
        display_font(28.0),
        theme::CREAM,
        1.0,
    );
    plate::text(
        &p,
        Pos2::new(inner.right(), mark.center().y),
        Align2::RIGHT_CENTER,
        "Everything you are, in one place",
        body_font(theme::SIZE_CAPTION),
        theme::FAINT,
        1.0,
    );
    let mut y = mark.bottom() + 12.0;
    p.rect_filled(
        Rect::from_min_size(
            Pos2::new(inner.left(), y),
            Vec2::new(theme::ORNAMENT_RULE_W, 2.0),
        ),
        0.0,
        col(theme::EMBER, 1.0),
    );
    y += 16.0;

    let mut hovered: Option<(Tile, Rect)> = None;
    // The profile banner across the top.
    let banner = Rect::from_min_size(Pos2::new(inner.left(), y), Vec2::new(inner.width(), 92.0));
    if let Some(r) = profile_banner(ui, banner, menu, profile) {
        hovered = Some((Tile::Profile, r));
    }
    y = banner.bottom() + DROP + 18.0;

    // The tile rows, each centred, with a label over each group.
    for row in hub::GROUPS {
        let count: usize = row.iter().map(|g| g.tiles.len()).sum();
        let seams = row.len().saturating_sub(1) as f32;
        let width = count as f32 * TILE + (count as f32 - 1.0 - seams) * GAP + seams * GAP * 3.0;
        let mut x = inner.center().x - width / 2.0;
        for group in row.iter() {
            let gw = group.tiles.len() as f32 * TILE + (group.tiles.len() as f32 - 1.0) * GAP;
            group_label(
                &p,
                Rect::from_min_size(Pos2::new(x, y), Vec2::new(gw, 18.0)),
                group.name,
            );
            for &t in group.tiles {
                let r = Rect::from_min_size(Pos2::new(x, y + 26.0), Vec2::splat(TILE));
                if tile(ui, r, t, menu, profile) {
                    hovered = Some((t, r));
                }
                x += TILE + GAP;
            }
            x += GAP * 2.0;
        }
        y += 26.0 + TILE + DROP + 18.0;
    }

    // Footer hints.
    let foot = Pos2::new(inner.center().x, inner.bottom() - 6.0);
    plate::text(
        &p,
        foot,
        Align2::CENTER_CENTER,
        "Click a tile to open it  ·  Esc to close",
        body_font(theme::SIZE_LABEL),
        theme::FAINT,
        1.0,
    );

    // Tooltips last, so they sit over the tiles. Each tile keeps its own reveal, so one closes as the next opens.
    let forced = menu.hub_tip;
    for t in Tile::ALL {
        let on = hovered.is_some_and(|(h, _)| h == t) || forced == Some(t);
        let id = Id::new(("hub_tip", t));
        let k = if forced.is_some() {
            if on {
                1.0
            } else {
                0.0
            }
        } else {
            ui.ctx().animate_bool_with_time(id, on, TIP_TIME)
        };
        // Remember where the tile was, so a closing tooltip stays in place.
        let anchor = match hovered.filter(|(h, _)| *h == t) {
            Some((_, r)) => {
                ui.ctx().data_mut(|d| d.insert_temp(id.with("at"), r));
                Some(r)
            }
            None => ui.ctx().data(|d| d.get_temp::<Rect>(id.with("at"))),
        };
        if k > 0.01 {
            if let Some(r) = anchor {
                tooltip(ui, r, t, k);
            }
        }
    }
}

fn group_label(p: &Painter, r: Rect, name: &str) {
    let t = plate::text(
        p,
        Pos2::new(r.left(), r.center().y),
        Align2::LEFT_CENTER,
        &name.to_uppercase(),
        display_font(13.0),
        theme::EMBER_SOFT,
        1.0,
    );
    let line_y = r.center().y.round() + 0.5;
    p.line_segment(
        [
            Pos2::new(t.right() + 10.0, line_y),
            Pos2::new(r.right(), line_y),
        ],
        Stroke::new(1.0_f32, col(theme::RULE, 1.0)),
    );
}

/// The raised, bevelled body shared by tiles and the banner. Returns the face rectangle after the lift.
fn raised(ui: &Ui, rect: Rect, hot: f32, press: bool) -> Rect {
    let p = ui.painter();
    let lift = if press { -1.0 } else { LIFT * hot };
    let face = rect.translate(Vec2::new(0.0, -lift));
    plate::fill_bevel(
        p,
        rect.translate(Vec2::new(0.0, DROP)),
        TILE_CUT,
        col(theme::SHADE, 0.95),
    );
    let fill = look::mix(theme::PANEL, theme::PANEL_HI, 0.55 + 0.45 * hot);
    plate::fill_bevel(p, face, TILE_CUT, fill);
    // A lit top edge, like the other raised faces (`look::bevel`).
    p.line_segment(
        [
            Pos2::new(face.left() + TILE_CUT, face.top() + 1.0),
            Pos2::new(face.right() - TILE_CUT, face.top() + 1.0),
        ],
        Stroke::new(1.0_f32, col(theme::HAZE_HI, 0.8)),
    );
    let edge = look::mix(theme::STROKE, theme::EMBER, hot);
    plate::stroke_bevel(p, face, TILE_CUT, edge);
    face
}

/// One square tile: the icon in a carved well, the name, and its badge. Returns true while hovered.
fn tile(ui: &mut Ui, rect: Rect, t: Tile, menu: &mut Menu, profile: &Profile) -> bool {
    let resp = ui.interact(rect, Id::new(("hub_tile", t)), Sense::click());
    let on = resp.hovered() || menu.hub_tip == Some(t);
    let hot = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("hot"), on, 0.12);
    let hot = if menu.hub_tip.is_some() {
        on as u8 as f32
    } else {
        hot
    };
    let face = raised(ui, rect, hot, resp.is_pointer_button_down_on());
    let p = ui.painter();
    let well = Rect::from_center_size(
        Pos2::new(face.center().x, face.top() + 38.0),
        Vec2::splat(12.0 * TILE_PX + 12.0),
    );
    plate::fill_bevel(p, well, 5.0, col(theme::SHADE, 0.75));
    icon(
        p,
        t.icon(),
        well.min + Vec2::splat(6.0),
        TILE_PX,
        1.0,
        false,
    );
    plate::text(
        p,
        Pos2::new(face.center().x, face.bottom() - 26.0),
        Align2::CENTER_CENTER,
        t.name(),
        display_font(14.0),
        if on { theme::GLOW } else { theme::CREAM },
        1.0,
    );
    plate::text(
        p,
        Pos2::new(face.center().x, face.bottom() - 11.0),
        Align2::CENTER_CENTER,
        &hub::badge(t, profile),
        body_font(12.5),
        theme::FAINT,
        1.0,
    );
    // The gold bar grows under a hovered tile.
    if hot > 0.01 {
        let w = (face.width() - 2.0 * TILE_CUT) * hot;
        p.rect_filled(
            Rect::from_center_size(
                Pos2::new(face.center().x, face.bottom() - 2.0),
                Vec2::new(w, plate::BAR),
            ),
            0.0,
            col(theme::EMBER, 1.0),
        );
    }
    if resp.clicked() {
        menu.open_hub_page(t);
    }
    on
}

/// The wide profile banner: icon, name, Hearth Level with its bar, and the season. Returns its rect if hovered.
fn profile_banner(ui: &mut Ui, rect: Rect, menu: &mut Menu, profile: &Profile) -> Option<Rect> {
    let t = Tile::Profile;
    let resp = ui.interact(rect, Id::new(("hub_tile", t)), Sense::click());
    let on = resp.hovered() || menu.hub_tip == Some(t);
    let hot = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("hot"), on, 0.12);
    let hot = if menu.hub_tip.is_some() {
        on as u8 as f32
    } else {
        hot
    };
    let face = raised(ui, rect, hot, resp.is_pointer_button_down_on());
    let p = ui.painter();
    let well = Rect::from_min_size(face.min + Vec2::new(16.0, 14.0), Vec2::splat(64.0));
    plate::fill_bevel(p, well, 6.0, col(theme::SHADE, 0.75));
    icon(p, t.icon(), well.min + Vec2::splat(8.0), 4.0, 1.0, false);
    let x = well.right() + 18.0;
    plate::text(
        p,
        Pos2::new(x, face.top() + 26.0),
        Align2::LEFT_CENTER,
        t.name(),
        display_font(22.0),
        if on { theme::GLOW } else { theme::CREAM },
        1.0,
    );
    plate::text(
        p,
        Pos2::new(x, face.top() + 50.0),
        Align2::LEFT_CENTER,
        t.blurb(),
        body_font(theme::SIZE_CAPTION),
        theme::MUTED,
        1.0,
    );
    // Hearth Level on the right, over its bar.
    let h = hub::hearth_level(profile);
    let bar = Rect::from_min_size(
        Pos2::new(face.right() - 250.0, face.top() + 52.0),
        Vec2::new(230.0, 12.0),
    );
    plate::text(
        p,
        Pos2::new(bar.left(), face.top() + 28.0),
        Align2::LEFT_CENTER,
        &format!("Hearth Level {}", h.level),
        display_font(18.0),
        theme::EMBER,
        1.0,
    );
    plate::text(
        p,
        Pos2::new(bar.right(), face.top() + 28.0),
        Align2::RIGHT_CENTER,
        &format!("{} / {} XP", h.into, hub::HEARTH_XP_PER_LEVEL),
        body_font(13.0),
        theme::FAINT,
        1.0,
    );
    progress(
        p,
        bar,
        h.into as f32 / hub::HEARTH_XP_PER_LEVEL as f32,
        true,
    );
    plate::text(
        p,
        Pos2::new(bar.left(), bar.bottom() + 12.0),
        Align2::LEFT_CENTER,
        "Autumn  ·  Dusk",
        body_font(12.5),
        theme::FAINT,
        1.0,
    );
    if resp.clicked() {
        menu.open_hub_page(t);
    }
    on.then_some(rect)
}

/// A carved progress bar with a gold fill and cut ends.
fn progress(p: &Painter, r: Rect, fill: f32, lit: bool) {
    plate::fill_bevel(p, r, 3.0, col(theme::SHADE, 0.95));
    let f = fill.clamp(0.0, 1.0);
    if f > 0.0 {
        let inner = r.shrink(2.0);
        let w = (inner.width() * f).max(4.0);
        let fr = Rect::from_min_size(inner.min, Vec2::new(w, inner.height()));
        let c = if lit { theme::EMBER } else { theme::EMBER_SOFT };
        plate::fill_bevel(p, fr, 2.0, col(c, 1.0));
        p.line_segment(
            [
                Pos2::new(fr.left() + 2.0, fr.top() + 0.5),
                Pos2::new(fr.right() - 2.0, fr.top() + 0.5),
            ],
            Stroke::new(1.0_f32, col(theme::GLOW, 0.9)),
        );
    }
    plate::stroke_bevel(p, r, 3.0, col(theme::RULE, 1.0));
}

/// The bevelled tooltip next to a tile, revealed by `k` (0 to 1): it unrolls from the top, fades in and
/// slides toward the tile, and the gold bar on its left grows down with it.
fn tooltip(ui: &Ui, anchor: Rect, t: Tile, k: f32) {
    let e = ease_out(k);
    let screen = ui.ctx().screen_rect();
    let lines = t.tip();
    let blurb = ui.painter().layout(
        t.blurb().to_owned(),
        body_font(theme::SIZE_CAPTION),
        egui::Color32::WHITE,
        TIP_W - 36.0,
    );
    let h = 18.0 + 24.0 + 12.0 + blurb.size().y + 10.0 + lines.len() as f32 * 20.0 + 14.0 + 34.0;
    // Right of the tile, or left of it when that would leave the screen.
    let right = anchor.right() + 14.0 + TIP_W < screen.right() - 8.0;
    let x = if right {
        anchor.right() + 14.0 - TIP_SLIDE * (1.0 - e)
    } else {
        anchor.left() - 14.0 - TIP_W + TIP_SLIDE * (1.0 - e)
    };
    let y = anchor
        .top()
        .min(screen.bottom() - h - 8.0)
        .max(screen.top() + 8.0);
    let full = Rect::from_min_size(Pos2::new(x, y), Vec2::new(TIP_W, h));
    let shown = Rect::from_min_max(full.min, Pos2::new(full.right(), full.top() + h * e + DROP));
    let p = ui
        .ctx()
        .layer_painter(egui::LayerId::new(Order::Tooltip, Id::new("hub_tip_layer")))
        .with_clip_rect(shown);
    let a = e;
    plate::fill_bevel(
        &p,
        full.translate(Vec2::new(0.0, DROP)),
        plate::BEVEL,
        col(theme::SHADE, 0.9 * a),
    );
    plate::fill_bevel(&p, full, plate::BEVEL, col(theme::PANEL, 0.97 * a));
    plate::stroke_bevel(&p, full, plate::BEVEL, col(theme::EMBER_SOFT, a));
    p.rect_stroke(
        full.shrink(plate::LINE_INSET),
        0.0,
        Stroke::new(1.0_f32, col(theme::RULE, a)),
        egui::StrokeKind::Inside,
    );
    // The gold bar down the left edge, drawn to the reveal line.
    let bar_h = (full.height() - 2.0 * plate::BEVEL - 8.0) * e;
    p.rect_filled(
        Rect::from_min_size(
            Pos2::new(
                full.left() + plate::LINE_INSET + 1.0,
                full.top() + plate::BEVEL + 4.0,
            ),
            Vec2::new(plate::BAR, bar_h),
        ),
        0.0,
        col(theme::EMBER, a),
    );
    let x0 = full.left() + 20.0;
    let mut y = full.top() + 18.0;
    icon(&p, t.icon(), Pos2::new(x0, y), 2.0, a, false);
    plate::text(
        &p,
        Pos2::new(x0 + 32.0, y + 12.0),
        Align2::LEFT_CENTER,
        t.name(),
        display_font(19.0),
        theme::GLOW,
        a,
    );
    y += 24.0 + 8.0;
    p.rect_filled(
        Rect::from_min_size(Pos2::new(x0, y), Vec2::new(theme::ORNAMENT_RULE_W, 2.0)),
        0.0,
        col(theme::EMBER, a),
    );
    y += 10.0;
    let bh = blurb.size().y;
    p.galley_with_override_text_color(Pos2::new(x0, y), blurb, col(theme::CREAM, a));
    y += bh + 10.0;
    for line in lines {
        p.rect_filled(
            Rect::from_center_size(Pos2::new(x0 + 3.0, y + 9.0), Vec2::splat(4.0)),
            0.0,
            col(theme::EMBER_SOFT, a),
        );
        plate::text(
            &p,
            Pos2::new(x0 + 14.0, y + 9.0),
            Align2::LEFT_CENTER,
            line,
            body_font(14.0),
            theme::MUTED,
            a,
        );
        y += 20.0;
    }
    y += 8.0;
    p.line_segment(
        [Pos2::new(x0, y), Pos2::new(full.right() - 20.0, y)],
        Stroke::new(1.0_f32, col(theme::RULE, a)),
    );
    plate::text(
        &p,
        Pos2::new(x0, y + 15.0),
        Align2::LEFT_CENTER,
        "Click to open",
        body_font(13.0),
        theme::EMBER_SOFT,
        a,
    );
}

/// The page template: a back chip, the tile's icon, name and blurb, chips, then scrolling sections of cards.
fn page(ui: &mut Ui, rect: Rect, menu: &mut Menu, view: &PageView) {
    frame(ui, rect);
    let inner = rect.shrink(PAD);
    let p = ui.painter().clone();
    let t = view.tile;

    // Back chip.
    let back = Rect::from_min_size(inner.min, Vec2::new(132.0, 30.0));
    let resp = ui.interact(back, Id::new("hub_back"), Sense::click());
    let hot = ui
        .ctx()
        .animate_bool_with_time(resp.id, resp.hovered(), 0.12);
    plate::fill_bevel(
        &p,
        back,
        plate::BEVEL_SMALL,
        look::mix(theme::PANEL, theme::PANEL_HI, hot),
    );
    plate::stroke_bevel(
        &p,
        back,
        plate::BEVEL_SMALL,
        look::mix(theme::STROKE, theme::EMBER, hot),
    );
    plate::text(
        &p,
        back.center(),
        Align2::CENTER_CENTER,
        "‹  Hearthbook",
        display_font(14.0),
        theme::CREAM,
        1.0,
    );
    if resp.clicked() {
        menu.page = Page::Hub;
    }
    plate::text(
        &p,
        Pos2::new(back.right() + 12.0, back.center().y),
        Align2::LEFT_CENTER,
        &format!("/  {}", t.name()),
        body_font(14.0),
        theme::FAINT,
        1.0,
    );

    // Title block.
    let top = back.bottom() + 16.0;
    let well = Rect::from_min_size(Pos2::new(inner.left(), top), Vec2::splat(60.0));
    plate::fill_bevel(&p, well, 6.0, col(theme::SHADE, 0.8));
    plate::stroke_bevel(&p, well, 6.0, col(theme::EMBER_SOFT, 1.0));
    icon(&p, t.icon(), well.min + Vec2::splat(6.0), 4.0, 1.0, false);
    plate::text(
        &p,
        Pos2::new(well.right() + 16.0, top + 18.0),
        Align2::LEFT_CENTER,
        t.name(),
        display_font(30.0),
        theme::CREAM,
        1.0,
    );
    plate::text(
        &p,
        Pos2::new(well.right() + 16.0, top + 46.0),
        Align2::LEFT_CENTER,
        t.blurb(),
        body_font(theme::SIZE_CAPTION),
        theme::MUTED,
        1.0,
    );
    // Chips, right-aligned in the title block.
    let mut cx = inner.right();
    for (label, value) in view.chips.iter().rev() {
        let lw = plate::measure(&p, &label.to_uppercase(), display_font(11.0));
        let vw = plate::measure(&p, value, display_font(18.0));
        let w = lw.max(vw) + 28.0;
        let r = Rect::from_min_size(Pos2::new(cx - w, top + 6.0), Vec2::new(w, 48.0));
        plate::fill_bevel(&p, r, plate::BEVEL_SMALL, col(theme::SHADE, 0.7));
        plate::stroke_bevel(&p, r, plate::BEVEL_SMALL, col(theme::RULE, 1.0));
        plate::text(
            &p,
            Pos2::new(r.center().x, r.top() + 14.0),
            Align2::CENTER_CENTER,
            &label.to_uppercase(),
            display_font(11.0),
            theme::FAINT,
            1.0,
        );
        plate::text(
            &p,
            Pos2::new(r.center().x, r.top() + 33.0),
            Align2::CENTER_CENTER,
            value,
            display_font(18.0),
            theme::GLOW,
            1.0,
        );
        cx = r.left() - 10.0;
    }
    let rule_y = well.bottom() + 16.0;
    p.line_segment(
        [
            Pos2::new(inner.left(), rule_y),
            Pos2::new(inner.right(), rule_y),
        ],
        Stroke::new(1.0_f32, col(theme::RULE, 1.0)),
    );
    p.rect_filled(
        Rect::from_min_size(
            Pos2::new(inner.left(), rule_y - 1.0),
            Vec2::new(theme::ORNAMENT_RULE_W, 2.0),
        ),
        0.0,
        col(theme::EMBER, 1.0),
    );

    // Body: sections of cards in two columns, scrolling.
    let body = Rect::from_min_max(
        Pos2::new(inner.left(), rule_y + 14.0),
        Pos2::new(inner.right() + 12.0, inner.bottom() - 26.0),
    );
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(body));
    egui::ScrollArea::vertical()
        .id_salt(("hub_scroll", t))
        .auto_shrink([false, false])
        .show(&mut child, |ui| {
            let w = body.width() - 12.0;
            let col_w = (w - CARD_GAP) / 2.0;
            for section in &view.sections {
                let (head, _) = ui.allocate_exact_size(Vec2::new(w, 30.0), Sense::hover());
                group_label(
                    ui.painter(),
                    Rect::from_min_size(head.min + Vec2::new(0.0, 4.0), Vec2::new(w, 18.0)),
                    section.heading,
                );
                for pair in section.cards.chunks(2) {
                    let h = if pair.iter().any(|c| c.progress.is_some()) {
                        CARD_H
                    } else {
                        CARD_H_SHORT
                    };
                    let (row, _) =
                        ui.allocate_exact_size(Vec2::new(w, h + CARD_GAP), Sense::hover());
                    for (i, card) in pair.iter().enumerate() {
                        let r = Rect::from_min_size(
                            row.min + Vec2::new(i as f32 * (col_w + CARD_GAP), 0.0),
                            Vec2::new(col_w, h),
                        );
                        card_view(ui, r, card);
                    }
                }
                ui.add_space(6.0);
            }
        });
    // A soft edge where the cards scroll under the footer: a card cut by the edge fades out, not mid-line.
    let base = if liquid::on(ui.ctx()) {
        liquid::SHEET_TOP.0
    } else {
        theme::PANEL
    };
    fade_down(
        &p,
        Rect::from_min_max(
            Pos2::new(body.left(), body.bottom() - FADE_H),
            body.right_bottom(),
        ),
        base,
    );
    plate::text(
        &p,
        Pos2::new(inner.center().x, inner.bottom() - 4.0),
        Align2::CENTER_CENTER,
        "Esc to go back",
        body_font(theme::SIZE_LABEL),
        theme::FAINT,
        1.0,
    );
}

/// Fade a band down to `to`: clear at its top edge, solid at its bottom edge.
fn fade_down(p: &Painter, r: Rect, to: Rgb) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(r.left_top(), col(to, 0.0));
    mesh.colored_vertex(r.right_top(), col(to, 0.0));
    mesh.colored_vertex(r.right_bottom(), col(to, 1.0));
    mesh.colored_vertex(r.left_bottom(), col(to, 1.0));
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    p.add(egui::Shape::mesh(mesh));
}

/// One card: a bevelled plate with its title, tag, text and bar. Locked cards are dim with a lock mark.
fn card_view(ui: &Ui, r: Rect, c: &Card) {
    let p = ui.painter();
    let resp = ui.interact(
        r,
        Id::new(("hub_card", r.min.x as i32, r.min.y as i32)),
        Sense::hover(),
    );
    let hot = if c.locked {
        0.0
    } else {
        ui.ctx()
            .animate_bool_with_time(resp.id, resp.hovered(), 0.12)
    };
    let fade = if c.locked { 0.55 } else { 1.0 };
    plate::fill_bevel(
        p,
        r.translate(Vec2::new(0.0, 3.0)),
        CARD_CUT,
        col(theme::SHADE, 0.8),
    );
    plate::fill_bevel(
        p,
        r,
        CARD_CUT,
        look::mix(theme::PANEL, theme::PANEL_HI, 0.35 + 0.5 * hot),
    );
    let edge = if c.highlight {
        theme::EMBER
    } else if hot > 0.0 {
        return_mix(theme::STROKE, theme::GLOW, hot)
    } else {
        theme::RULE
    };
    plate::stroke_bevel(p, r, CARD_CUT, col(edge, 1.0));
    if c.highlight {
        p.rect_filled(
            Rect::from_min_size(
                Pos2::new(r.left() + 1.0, r.top() + CARD_CUT),
                Vec2::new(plate::BAR, r.height() - 2.0 * CARD_CUT),
            ),
            0.0,
            col(theme::EMBER, 1.0),
        );
    }
    let x0 = r.left() + 16.0;
    plate::text(
        p,
        Pos2::new(x0, r.top() + 18.0),
        Align2::LEFT_CENTER,
        &c.title,
        display_font(16.5),
        theme::CREAM,
        fade,
    );
    let tag = if c.locked && c.tag.is_empty() {
        "Locked"
    } else {
        &c.tag
    };
    if !tag.is_empty() {
        let tag_c = if c.highlight {
            theme::GLOW
        } else {
            theme::EMBER_SOFT
        };
        let tr = plate::text(
            p,
            Pos2::new(r.right() - 14.0, r.top() + 18.0),
            Align2::RIGHT_CENTER,
            tag,
            display_font(13.0),
            tag_c,
            fade,
        );
        if c.locked {
            lock(p, Pos2::new(tr.left() - 12.0, tr.center().y), fade);
        }
    } else if c.locked {
        lock(p, Pos2::new(r.right() - 20.0, r.top() + 18.0), fade);
    }
    let text = p.layout(
        c.text.clone(),
        body_font(14.0),
        egui::Color32::WHITE,
        r.width() - 32.0,
    );
    p.galley_with_override_text_color(Pos2::new(x0, r.top() + 32.0), text, col(theme::MUTED, fade));
    if let Some((fill, label)) = &c.progress {
        let bar = Rect::from_min_size(
            Pos2::new(x0, r.bottom() - 20.0),
            Vec2::new(r.width() - 32.0 - 110.0, 10.0),
        );
        progress(p, bar, *fill, c.highlight);
        plate::text(
            p,
            Pos2::new(r.right() - 14.0, bar.center().y),
            Align2::RIGHT_CENTER,
            label,
            body_font(12.5),
            theme::FAINT,
            fade,
        );
    }
}

fn return_mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let m = |i: usize| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t).round() as u8;
    [m(0), m(1), m(2)]
}

/// A small padlock, centred on `at`.
fn lock(p: &Painter, at: Pos2, fade: f32) {
    let body = Rect::from_center_size(at + Vec2::new(0.0, 2.0), Vec2::new(9.0, 7.0));
    p.rect_stroke(
        Rect::from_center_size(at + Vec2::new(0.0, -2.5), Vec2::new(5.0, 6.0)),
        0.0,
        Stroke::new(1.5_f32, col(theme::STONE_LIGHT, fade)),
        egui::StrokeKind::Middle,
    );
    p.rect_filled(body, 0.0, col(theme::STONE_LIGHT, fade));
}
