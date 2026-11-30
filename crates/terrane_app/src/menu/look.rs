//! The game's menu look: Orvale look colours and type, the sunset backdrop, and the cairn mark.
//! Colours come from `orvale::theme`. This is game look, so it lives here and not in the engine crate.
use egui::{
    Color32, Context, FontData, FontDefinitions, FontFamily, FontId, Mesh, Painter, Pos2, Rect,
    RichText, Shape, Vec2,
};
use orvale::theme::{self, Rgb};
use std::sync::Arc;

pub fn color(c: Rgb) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

/// A colour with an opacity from 0 to 1.
pub fn alpha(c: Rgb, a: f32) -> Color32 {
    let a = (a.clamp(0.0, 1.0) * 255.0).round() as u8;
    Color32::from_rgba_unmultiplied(c[0], c[1], c[2], a)
}

/// Blend two colours by `t` (0 gives `a`, 1 gives `b`).
pub fn mix(a: Rgb, b: Rgb, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let f = |i: usize| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t).round() as u8;
    Color32::from_rgb(f(0), f(1), f(2))
}

pub fn display_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("display".into()))
}

pub fn body_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

/// Marcellus at `size`, in `c`. Used for titles, buttons and values.
pub fn display(text: &str, size: f32, c: Rgb) -> RichText {
    RichText::new(text).font(display_font(size)).color(color(c))
}

/// Fonts and colours from the Orvale look. Call once, when the UI is made.
pub fn apply(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "marcellus".into(),
        Arc::new(FontData::from_static(theme::FONT_DISPLAY)),
    );
    fonts.font_data.insert(
        "spectral".into(),
        Arc::new(FontData::from_static(theme::FONT_TEXT)),
    );
    fonts.font_data.insert(
        "spectral-bold".into(),
        Arc::new(FontData::from_static(theme::FONT_TEXT_BOLD)),
    );
    fonts
        .families
        .insert(FontFamily::Name("display".into()), vec!["marcellus".into()]);
    let text = fonts.families.entry(FontFamily::Proportional).or_default();
    text.insert(0, "spectral".into());
    text.insert(1, "spectral-bold".into());
    ctx.set_fonts(fonts);

    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = color(theme::NIGHT);
    // Text fields sit in the night colour, not egui's black.
    visuals.extreme_bg_color = color(theme::NIGHT);
    visuals.window_fill = color(theme::PANEL);
    visuals.override_text_color = Some(color(theme::CREAM));
    visuals.selection.bg_fill = color(theme::EMBER);
    visuals.selection.stroke.color = color(theme::NIGHT);
    visuals.widgets.noninteractive.bg_stroke.color = color(theme::RULE);
    visuals.widgets.inactive.bg_fill = color(theme::DUSK);
    visuals.widgets.inactive.weak_bg_fill = color(theme::DUSK);
    visuals.widgets.hovered.bg_fill = color(theme::HAZE);
    visuals.widgets.hovered.weak_bg_fill = color(theme::HAZE);
    visuals.widgets.active.bg_fill = color(theme::EMBER_SOFT);
    visuals.widgets.active.weak_bg_fill = color(theme::EMBER_SOFT);
    visuals.widgets.inactive.fg_stroke.color = color(theme::MUTED);
    ctx.set_visuals(visuals);
}

/// Paint vertical colour bands across `rect`. `stops` are (y, colour) pairs, top to bottom. Colours
/// blend between the stops, because the GPU interpolates vertex colours across each band.
fn bands(painter: &Painter, rect: Rect, stops: &[(f32, Rgb)], strength: f32) {
    let mut mesh = Mesh::default();
    for (k, (y, c)) in stops.iter().enumerate() {
        let base = mesh.vertices.len() as u32;
        let col = alpha(*c, strength);
        mesh.colored_vertex(Pos2::new(rect.left(), *y), col);
        mesh.colored_vertex(Pos2::new(rect.right(), *y), col);
        if k > 0 {
            let prev = base - 2;
            mesh.add_triangle(prev, prev + 1, base);
            mesh.add_triangle(prev + 1, base + 1, base);
        }
    }
    painter.add(Shape::mesh(mesh));
}

/// The sunset backdrop: a night sky warming to ember at the horizon, with the sun resting on it, and
/// dusk ground below. `horizon` is the horizon's height as a fraction of `rect`. `strength` (0 to 1)
/// lets the world show through.
pub fn sunset(painter: &Painter, rect: Rect, horizon: f32, strength: f32) {
    let h = rect.top() + rect.height() * horizon;
    let sky = rect.top();
    let span = h - sky;
    bands(
        painter,
        rect,
        &[
            (sky, theme::NIGHT),
            (sky + span * 0.45, theme::HAZE),
            (sky + span * 0.78, theme::SLATE),
            (sky + span * 0.92, theme::ROSE),
            (h, theme::EMBER_SOFT),
        ],
        strength,
    );
    // The sun: a soft halo, then the disc, rising from the horizon. Clipped to the sky, so the
    // ground below stays flat and dark.
    let sky_painter =
        painter.with_clip_rect(Rect::from_min_max(rect.min, Pos2::new(rect.right(), h)));
    let centre = Pos2::new(rect.center().x, h);
    let radius = rect.height().min(rect.width()) * 0.075;
    sky_painter.circle_filled(centre, radius * 2.2, alpha(theme::EMBER, 0.06 * strength));
    sky_painter.circle_filled(centre, radius * 1.5, alpha(theme::EMBER, 0.12 * strength));
    sky_painter.circle_filled(centre, radius, alpha(theme::FIRST_LIGHT, 0.95 * strength));
    bands(
        painter,
        rect,
        &[
            (h, theme::DUSK),
            (h + (rect.bottom() - h) * 0.25, theme::NIGHT),
            (rect.bottom(), theme::NIGHT),
        ],
        strength,
    );
}

/// The whole view dimmed to `strength` of `theme::NIGHT`. Used behind the pause and options menus.
pub fn dim(painter: &Painter, rect: Rect, strength: f32) {
    painter.rect_filled(rect, 0.0, alpha(theme::NIGHT, strength));
}

/// The corners of a rectangle with each corner cut at 45 degrees by `c` px, clockwise from the top edge.
pub fn chamfer_points(r: Rect, c: f32) -> Vec<Pos2> {
    vec![
        Pos2::new(r.left() + c, r.top()),
        Pos2::new(r.right() - c, r.top()),
        Pos2::new(r.right(), r.top() + c),
        Pos2::new(r.right(), r.bottom() - c),
        Pos2::new(r.right() - c, r.bottom()),
        Pos2::new(r.left() + c, r.bottom()),
        Pos2::new(r.left(), r.bottom() - c),
        Pos2::new(r.left(), r.top() + c),
    ]
}

/// A filled rectangle with its corners cut at 45 degrees (the Orvale stone shape).
pub fn chamfer_fill(painter: &Painter, r: Rect, c: f32, fill: Color32) {
    painter.add(Shape::convex_polygon(
        chamfer_points(r, c),
        fill,
        egui::Stroke::NONE,
    ));
}

/// The outline of a chamfered rectangle, in `stroke`.
pub fn chamfer_line(painter: &Painter, r: Rect, c: f32, stroke: egui::Stroke) {
    painter.add(Shape::closed_line(chamfer_points(r, c), stroke));
}

/// The cairn mark drawn into a square. From 48 px up it is the detailed cairn (`theme::CAIRN_DETAILED`,
/// on a 16 grid). Below that it is the plain one (`theme::CAIRN`, on an 8 grid) with its sun and a soft halo.
pub fn cairn(painter: &Painter, rect: Rect) {
    if rect.width() >= 48.0 {
        let u = rect.width() / f32::from(theme::CAIRN_DETAILED_GRID);
        for (x, y, w, h, c) in theme::CAIRN_DETAILED.iter().copied() {
            let block = Rect::from_min_size(
                rect.min + Vec2::new(x as f32 * u, y as f32 * u),
                Vec2::new(w as f32 * u, h as f32 * u),
            );
            painter.rect_filled(block, 0.0, color(c));
        }
        return;
    }
    let u = rect.width() / 8.0;
    let sun = theme::CAIRN[4];
    let centre = rect.min
        + Vec2::new(
            (sun.0 as f32 + sun.2 as f32 / 2.0) * u,
            (sun.1 as f32 + sun.3 as f32 / 2.0) * u,
        );
    painter.circle_filled(centre, 2.7 * u, alpha(theme::EMBER, 0.10));
    painter.circle_filled(centre, 1.9 * u, alpha(theme::EMBER, 0.18));
    for (x, y, w, h, c) in theme::CAIRN {
        let block = Rect::from_min_size(
            rect.min + Vec2::new(x as f32 * u, y as f32 * u),
            Vec2::new(w as f32 * u, h as f32 * u),
        )
        .shrink(0.06 * u);
        let radius = if c == theme::EMBER {
            0.35 * u
        } else {
            0.22 * u
        };
        painter.rect_filled(block, radius, color(c));
        if c != theme::EMBER {
            // A thin light edge along the top of each stone, so it reads as stone and not flat block.
            let edge = Rect::from_min_size(block.min, Vec2::new(block.width(), 0.1 * u));
            painter.rect_filled(edge, 0.05 * u, alpha(theme::CREAM, 0.22));
        }
    }
}

/// A thin horizontal rule across the available width.
pub fn rule(ui: &mut egui::Ui, c: Rgb) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), egui::Sense::hover());
    ui.painter().rect_filled(r, 0.0, color(c));
}
