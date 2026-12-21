//! The game's menu look: Orvale look colours and type, the sunset backdrop, and the cairn mark.
//! Colours come from `orvale_core::theme`. This is game look, so it lives here and not in the engine crate.
use super::liquid;
use egui::{
    pos2, Align2, Color32, Context, FontData, FontDefinitions, FontFamily, FontId, Margin, Mesh,
    Painter, Pos2, Rect, RichText, Shape, Stroke, Vec2,
};
use orvale_core::theme::{self, Rgb};
use std::sync::Arc;
use terrane_core::chamfer::chamfer_corners;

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

/// One em of the number face in points per font pixel: Jersey 10 is drawn on a grid of 75 units in a 1400 unit em, so it
/// is crisp only at whole multiples of this. Its capitals and digits are 10 font pixels tall.
pub const NUMBER_PIXEL_EM: f32 = 1400.0 / 75.0;

/// Numbers use Jersey 10: hotbar counts, the health and mana bar values, and the tooltip's stat amounts. Names stay
/// in Spectral. `TERRANE_NUMBER_FONT=spectral` switches back to the old face for a before-and-after check.
pub fn number_font(size: f32) -> FontId {
    static SPECTRAL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let spectral =
        *SPECTRAL.get_or_init(|| std::env::var("TERRANE_NUMBER_FONT").as_deref() == Ok("spectral"));
    if spectral {
        body_font(size)
    } else {
        // The size snaps to the pixel grid: one step for everything small, two for the big figures (28 points and up).
        let steps = if size < 28.0 { 1.0 } else { 2.0 };
        let snapped = steps * NUMBER_PIXEL_EM;
        FontId::new(snapped, FontFamily::Name("numbers".into()))
    }
}

/// Marcellus at `size`, in `c`. Used for titles, buttons and values.
pub fn display(text: &str, size: f32, c: Rgb) -> RichText {
    RichText::new(text).font(display_font(size)).color(color(c))
}

/// The advance of a digit in the number face: every digit gets this width, so a column of numbers does not jitter as the
/// values change (Jersey 10 has no tabular figures of its own).
fn digit_advance(p: &Painter, size: f32, color: Color32) -> f32 {
    p.layout_no_wrap("0".to_owned(), number_font(size), color)
        .size()
        .x
}

/// The width of `text` set by `paint_digits`.
pub fn digits_width(p: &Painter, text: &str, size: f32, color: Color32) -> f32 {
    let zero = digit_advance(p, size, color);
    text.chars()
        .map(|c| {
            if c.is_ascii_digit() {
                zero
            } else {
                p.layout_no_wrap(c.to_string(), number_font(size), color)
                    .size()
                    .x
            }
        })
        .sum()
}

/// Paints a number in the number face with each digit on a fixed advance, so the digits line up in columns. Each glyph
/// is centred vertically on `at`'s row, so digits sit on the same middle line as the Spectral names beside them.
/// `anchor` places the whole string: its x sets the left, centre or right edge, and its y sets the row.
pub fn paint_digits(p: &Painter, at: Pos2, anchor: Align2, text: &str, size: f32, color: Color32) {
    let width = digits_width(p, text, size, color);
    let mut x = match anchor.x() {
        egui::Align::Min => at.x,
        egui::Align::Center => at.x - width / 2.0,
        egui::Align::Max => at.x - width,
    };
    let zero = digit_advance(p, size, color);
    let font = number_font(size);
    let glyph_anchor = Align2([egui::Align::Center, anchor.y()]);
    for c in text.chars() {
        let advance = if c.is_ascii_digit() {
            zero
        } else {
            p.layout_no_wrap(c.to_string(), font.clone(), color)
                .size()
                .x
        };
        // The digit is centred in its own advance, so a narrow 1 keeps the same column as a wide 0.
        p.text(
            pos2(x + advance / 2.0, at.y),
            glyph_anchor,
            c,
            font.clone(),
            color,
        );
        x += advance;
    }
}

/// The width of coloured runs set by `paint_digit_runs`. Only the last run (the total) puts its digits on the fixed
/// advance, so its column lines up row to row. Earlier runs (the bracketed breakdown) keep proportional spacing.
pub fn digit_runs_width(p: &Painter, runs: &[(String, Color32)], size: f32) -> f32 {
    let font = number_font(size);
    let zero = p
        .layout_no_wrap("0".to_owned(), font.clone(), Color32::WHITE)
        .size()
        .x;
    let last = runs.len().saturating_sub(1);
    runs.iter()
        .enumerate()
        .flat_map(|(i, (text, c))| text.chars().map(move |ch| (i == last, ch, *c)))
        .map(|(fixed, ch, c)| {
            if fixed && ch.is_ascii_digit() {
                zero
            } else {
                p.layout_no_wrap(ch.to_string(), font.clone(), c).size().x
            }
        })
        .sum()
}

/// Paints coloured runs of a number in the number face, left to right from `left`, centred on `left.y`. Only the last
/// run's digits sit on the fixed advance (see `digit_runs_width`). `shadow` is unused by callers that pass pre-shaded
/// runs; pass `None`.
pub fn paint_digit_runs(
    p: &Painter,
    left: Pos2,
    runs: &[(String, Color32)],
    size: f32,
    shadow: Option<Color32>,
) {
    let font = number_font(size);
    let zero = p
        .layout_no_wrap("0".to_owned(), font.clone(), Color32::WHITE)
        .size()
        .x;
    let last = runs.len().saturating_sub(1);
    let mut x = left.x;
    for (i, (text, c)) in runs.iter().enumerate() {
        let c = shadow.unwrap_or(*c);
        for ch in text.chars() {
            let advance = if i == last && ch.is_ascii_digit() {
                zero
            } else {
                p.layout_no_wrap(ch.to_string(), font.clone(), c).size().x
            };
            p.text(
                pos2(x + advance / 2.0, left.y),
                Align2::CENTER_CENTER,
                ch,
                font.clone(),
                c,
            );
            x += advance;
        }
    }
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
    fonts.font_data.insert(
        "chakra".into(),
        Arc::new(FontData::from_static(theme::FONT_TIP)),
    );
    fonts.font_data.insert(
        "chakra-bold".into(),
        Arc::new(FontData::from_static(theme::FONT_TIP_BOLD)),
    );
    fonts.font_data.insert(
        "jersey10".into(),
        Arc::new(FontData::from_static(theme::FONT_NUMBERS)),
    );
    fonts
        .families
        .insert(FontFamily::Name("display".into()), vec!["marcellus".into()]);
    // Numbers fall back to Spectral for any glyph Jersey 10 lacks.
    fonts.families.insert(
        FontFamily::Name("numbers".into()),
        vec!["jersey10".into(), "spectral".into()],
    );
    fonts.families.insert(
        FontFamily::Name("bold".into()),
        vec!["spectral-bold".into(), "spectral".into()],
    );
    // Tooltip body text: Chakra Petch, falling back to Spectral for any glyph it lacks.
    fonts.families.insert(
        FontFamily::Name("tip".into()),
        vec!["chakra".into(), "spectral".into()],
    );
    fonts.families.insert(
        FontFamily::Name("tip-bold".into()),
        vec!["chakra-bold".into(), "chakra".into(), "spectral".into()],
    );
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
    chamfer_corners([r.left(), r.top()], [r.right(), r.bottom()], c)
        .iter()
        .map(|p| Pos2::new(p[0], p[1]))
        .collect()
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

/// A section heading inside a menu panel: small display capitals in ember with a hairline running to the right edge.
/// Every menu page groups its controls under this one, so a restyle of it reaches all of them.
pub fn section(ui: &mut egui::Ui, text: &str) {
    let size = Vec2::new(ui.available_width(), 18.0);
    let (r, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let p = ui.painter();
    let word = p.text(
        r.left_center() + Vec2::new(2.0, 0.0),
        egui::Align2::LEFT_CENTER,
        text.to_uppercase(),
        display_font(theme::SIZE_CAPTION),
        color(theme::EMBER),
    );
    p.line_segment(
        [
            Pos2::new(word.right() + 12.0, r.center().y),
            Pos2::new(r.right(), r.center().y),
        ],
        Stroke::new(1.0_f32, alpha(theme::STROKE, 0.45)),
    );
}

/// The divider under a page's title: a gold hairline `width` long that fades out at both ends, with a small diamond at
/// its middle, `at`.
pub fn divider(p: &Painter, at: Pos2, width: f32) {
    let half = width * 0.5;
    if half < 1.0 {
        return;
    }
    let (solid, clear) = (alpha(theme::EMBER, 0.75), alpha(theme::EMBER, 0.0));
    let mut mesh = egui::Mesh::default();
    for (x, c) in [(-half, clear), (0.0, solid), (half, clear)] {
        mesh.colored_vertex(Pos2::new(at.x + x, at.y - 0.5), c);
        mesh.colored_vertex(Pos2::new(at.x + x, at.y + 0.5), c);
    }
    for i in [0, 2] {
        mesh.add_triangle(i, i + 1, i + 2);
        mesh.add_triangle(i + 1, i + 2, i + 3);
    }
    p.add(Shape::mesh(mesh));
    super::plate::diamond(p, at, 4.5, color(theme::SHADE));
    super::plate::diamond(p, at, 3.0, color(theme::GLOW));
}

/// A `divider` across the whole of `ui`, taking its own thin row.
pub fn divider_row(ui: &mut egui::Ui) {
    let size = Vec2::new(ui.available_width(), 9.0);
    let (r, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    divider(ui.painter(), r.center(), r.width());
}

/// THE HORIZONTAL LOCKUP: the mark beside the wordmark "ORVALE" in cream display type. `rect` is the row it sits
/// in, and `centred` puts the pair in the middle of it (else it sits on the left). The wordmark is live Marcellus
/// text, so it matches the outlined brand wordmark closely but is not pixel-identical.
pub fn lockup_horizontal(painter: &Painter, rect: Rect, mark: f32, word_size: f32, centred: bool) {
    let galley = painter.layout_no_wrap(
        "ORVALE".to_owned(),
        display_font(word_size),
        color(theme::CREAM),
    );
    let gap = mark * 0.22;
    let width = mark + gap + galley.size().x;
    let left = if centred {
        rect.center().x - width / 2.0
    } else {
        rect.left()
    };
    let mid = rect.center().y;
    logo_mark(
        painter,
        Rect::from_min_size(Pos2::new(left, mid - mark / 2.0), Vec2::splat(mark)),
    );
    let pos = Pos2::new(left + mark + gap, mid - galley.size().y / 2.0);
    painter.galley(pos, galley, color(theme::CREAM));
}

/// THE LOGO SLOT. Every menu screen draws its logo mark through this one function, so a new logo changes
/// one place. The logo thread replaces the body; callers keep the square they pass. Today it is the cairn.
/// The wordmark is drawn by each screen next to it (`wordmark`).
pub fn logo_mark(painter: &Painter, rect: Rect) {
    cairn(painter, rect);
}

/// The corners of a rectangle cut at 45 degrees, filled to the band `band` px down from the top. Used for
/// the lit top of a raised face, so the light follows the chamfer.
fn chamfer_band(r: Rect, c: f32, band: f32) -> Vec<Pos2> {
    vec![
        Pos2::new(r.left() + c, r.top()),
        Pos2::new(r.right() - c, r.top()),
        Pos2::new(r.right(), r.top() + c),
        Pos2::new(r.right(), r.top() + band),
        Pos2::new(r.left(), r.top() + band),
        Pos2::new(r.left(), r.top() + c),
    ]
}

/// The shapes of a raised stone panel over a known rectangle: a hard `SHADE` shadow stepped down by
/// `PANEL_SHADOW`, a `PANEL` face with a lit `PANEL_HI` band along its top, an outer `STROKE` line, and an
/// inner `RULE` line `PANEL_FRAME_INSET` in. Corners are cut by `PANEL_CHAMFER`. Nothing is blurred.
pub fn panel_shapes(r: Rect) -> Vec<Shape> {
    let c = theme::PANEL_CHAMFER;
    let inner = r.shrink(theme::PANEL_FRAME_INSET);
    vec![
        Shape::convex_polygon(
            chamfer_points(r.translate(Vec2::new(0.0, theme::PANEL_SHADOW)), c),
            color(theme::SHADE),
            Stroke::NONE,
        ),
        Shape::convex_polygon(chamfer_points(r, c), color(theme::PANEL), Stroke::NONE),
        Shape::convex_polygon(
            chamfer_band(r, c, 10.0),
            color(theme::PANEL_HI),
            Stroke::NONE,
        ),
        Shape::closed_line(
            chamfer_points(r, c),
            Stroke::new(1.0_f32, color(theme::STROKE)),
        ),
        Shape::closed_line(
            chamfer_points(inner, (c - theme::PANEL_FRAME_INSET).max(1.0)),
            Stroke::new(1.0_f32, color(theme::RULE)),
        ),
    ]
}

/// A raised face's depth: a lit line along its top and a shaded band along its foot, both on the chamfer.
/// Paint it over the face fill. `edge` is the outline colour.
pub fn bevel(painter: &Painter, face: Rect, chamfer: f32, edge: Color32, lit: f32) {
    painter.line_segment(
        [
            face.left_top() + Vec2::new(chamfer + 2.0, theme::TOP_LIGHT_H * 0.5),
            face.right_top() + Vec2::new(-(chamfer + 2.0), theme::TOP_LIGHT_H * 0.5),
        ],
        Stroke::new(theme::TOP_LIGHT_H, alpha(theme::CREAM, lit)),
    );
    let foot = Rect::from_min_max(
        Pos2::new(face.left() + chamfer, face.bottom() - theme::UNDER_SHADE_H),
        Pos2::new(face.right() - chamfer, face.bottom()),
    );
    painter.rect_filled(foot, 0.0, alpha(theme::SHADE, 0.7));
    chamfer_line(painter, face, chamfer, Stroke::new(1.0_f32, edge));
}

/// The text with a hard, stepped shadow under it: the same words in `SHADE`, `drop` px lower.
pub fn shadowed_text(
    painter: &Painter,
    pos: Pos2,
    anchor: egui::Align2,
    text: &str,
    font: FontId,
    c: Rgb,
    drop: f32,
) {
    painter.text(
        pos + Vec2::new(0.0, drop),
        anchor,
        text,
        font.clone(),
        color(theme::SHADE),
    );
    painter.text(pos, anchor, text, font, color(c));
}

/// A raised stone panel around `add`, whose size is only known once its content is drawn. The shadow, face
/// and double frame are painted behind the content. In liquid glass the panel is a glass sheet instead.
pub fn panel_frame(ui: &mut egui::Ui, width: f32, pad: f32, add: impl FnOnce(&mut egui::Ui)) {
    let ctx = ui.ctx().clone();
    // The frame is painted after its content, so the background goes into a slot reserved before it.
    let slot = ui.painter().add(Shape::Noop);
    // Glass takes its place in the draw order now, so it sits behind the content drawn next.
    let glass = liquid::on(&ctx).then(|| liquid::reserve(&ctx));
    let framed = egui::Frame::NONE
        .inner_margin(Margin::same(pad as i8))
        .show(ui, |ui| {
            ui.set_width(width - 2.0 * pad);
            add(ui);
        });
    let r = framed.response.rect;
    let shape = match glass {
        Some(index) => {
            liquid::sheet_at(&ctx, index, r);
            Shape::rect_stroke(
                r,
                liquid::PANEL_RADIUS,
                Stroke::new(1.0_f32, alpha(theme::STROKE, 0.55)),
                egui::StrokeKind::Outside,
            )
        }
        None => Shape::Vec(panel_shapes(r)),
    };
    ui.painter().set(slot, shape);
}

/// A raised stone panel of a known `size`, with its content laid out inside `pad` of its edge. Unlike
/// `panel_frame` the shadow and face are drawn first, so they sit behind the content without a reserved slot.
/// In liquid glass the panel is a glass sheet instead.
pub fn panel_box(ui: &mut egui::Ui, size: egui::Vec2, pad: f32, add: impl FnOnce(&mut egui::Ui)) {
    let (r, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let ctx = ui.ctx().clone();
    if liquid::on(&ctx) {
        liquid::sheet(&ctx, r);
    } else {
        ui.painter().extend(panel_shapes(r));
    }
    ui.scope_builder(egui::UiBuilder::new().max_rect(r.shrink(pad)), |ui| add(ui));
}
