//! The launcher's drawn parts: the brand trim and divider, the round action button, the progress ring, the confirmation
//! tick, and the small icons. Everything is drawn with egui's painter from `orvale_shell::theme` colours.
use eframe::egui::{
    self, Align2, Color32, FontFamily, FontId, Pos2, Rect, Response, Sense, Stroke, Vec2,
};
use orvale_shell::theme;
use terrane_core::chamfer::chamfer_corners;

use std::f32::consts::{FRAC_PI_2, TAU};

pub fn color(c: theme::Rgb) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

pub fn with_alpha(c: theme::Rgb, alpha: f32) -> Color32 {
    let a = (alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
    Color32::from_rgba_unmultiplied(c[0], c[1], c[2], a)
}

pub fn display(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("display".into()))
}

/// A horizontal band of flat colour: `y0` to `y1`, filled with `c`.
fn band(painter: &egui::Painter, rect: Rect, y0: f32, y1: f32, c: theme::Rgb) {
    painter.rect_filled(
        Rect::from_min_max(
            Pos2::new(rect.left(), rect.top() + rect.height() * y0),
            Pos2::new(rect.right(), rect.top() + rect.height() * y1),
        ),
        0.0,
        color(c),
    );
}

/// The sunset behind the Play button, in flat bands (no gradients, per the Orvale look). The sky runs from
/// night at the top to ember at the horizon, which sits `horizon` (0 to 1) down `rect`. Dusk ground sits below.
/// Two ridges of stepped hills stand on the horizon, the far one dimmer, so the scene has depth.
pub fn sunset(painter: &egui::Painter, rect: Rect, horizon: f32) {
    let sky_bottom = horizon;
    band(painter, rect, 0.0, sky_bottom * 0.45, theme::NIGHT);
    band(
        painter,
        rect,
        sky_bottom * 0.45,
        sky_bottom * 0.75,
        theme::HAZE,
    );
    band(
        painter,
        rect,
        sky_bottom * 0.75,
        sky_bottom * 0.90,
        theme::SLATE,
    );
    band(
        painter,
        rect,
        sky_bottom * 0.90,
        sky_bottom * 0.97,
        theme::ROSE,
    );
    band(painter, rect, sky_bottom * 0.97, horizon, theme::EMBER_SOFT);
    band(
        painter,
        rect,
        horizon,
        horizon + (1.0 - horizon) * 0.55,
        theme::DUSK,
    );
    band(
        painter,
        rect,
        horizon + (1.0 - horizon) * 0.55,
        1.0,
        theme::NIGHT,
    );

    // The sun rests on the horizon, clipped to the sky so the ground stays flat.
    let h = rect.top() + rect.height() * horizon;
    let sky = painter.with_clip_rect(Rect::from_min_max(rect.min, Pos2::new(rect.right(), h)));
    let centre = Pos2::new(rect.center().x, h);
    let r = rect.height().min(rect.width()) * 0.11;
    sky.circle_filled(centre, r * 2.1, with_alpha(theme::EMBER, 0.10));
    sky.circle_filled(centre, r * 1.45, with_alpha(theme::EMBER, 0.20));
    sky.circle_filled(centre, r, with_alpha(theme::FIRST_LIGHT, 0.95));

    // Two ridges of stepped hills. Each is a flat polygon; the far one is the dimmer.
    ridge(
        painter,
        rect,
        h,
        -0.10,
        &[0.0, 0.18, 0.34, 0.46, 0.60, 0.80, 1.0],
        &[0.10, 0.06, 0.12, 0.04, 0.09, 0.05, 0.11],
        with_alpha(theme::SLATE, 0.70),
    );
    ridge(
        painter,
        rect,
        h,
        0.02,
        &[0.0, 0.12, 0.28, 0.52, 0.70, 0.88, 1.0],
        &[0.04, 0.09, 0.03, 0.07, 0.02, 0.08, 0.03],
        color(theme::PANEL),
    );
}

/// A ridge of hills standing on `base` (a y in points, plus `drop`, a fraction of the rect height). `xs` are
/// fractions across the rect, `hs` the heights of the peaks as fractions of the rect height.
fn ridge(
    painter: &egui::Painter,
    rect: Rect,
    base: f32,
    drop: f32,
    xs: &[f32],
    hs: &[f32],
    fill: Color32,
) {
    let y = base + rect.height() * drop;
    let mut points: Vec<Pos2> = xs
        .iter()
        .zip(hs)
        .map(|(x, h)| Pos2::new(rect.left() + rect.width() * x, y - rect.height() * h))
        .collect();
    points.push(Pos2::new(rect.right(), rect.bottom()));
    points.push(Pos2::new(rect.left(), rect.bottom()));
    painter.add(egui::Shape::convex_polygon(points, fill, Stroke::NONE));
}

/// Blend two colours by `t` (0 gives `a`, 1 gives `b`), for the animated switch and slider.
fn mix(a: theme::Rgb, b: theme::Rgb, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let f = |i: usize| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t).round() as u8;
    Color32::from_rgb(f(0), f(1), f(2))
}

/// A stone slider, drawn the way the game draws its own: a carved groove with an ember fill, a stepped shade
/// shadow under it, and a cream stone knob. Clicking or dragging anywhere on the row moves it, and the arrow keys
/// step it once focused. Returns the new value when the player moves it.
pub fn stone_slider(
    ui: &mut egui::Ui,
    label: &str,
    value: f64,
    range: (f64, f64),
    step: Option<f64>,
    shown: &str,
) -> Option<f64> {
    stone_slider_marked(ui, label, value, range, step, shown, None)
}

/// `stone_slider` with an optional recommended mark: a short tick under the groove and the word "Recommended"
/// beneath it, at `mark` on the range. The row is taller when there is a mark.
pub fn stone_slider_marked(
    ui: &mut egui::Ui,
    label: &str,
    value: f64,
    range: (f64, f64),
    step: Option<f64>,
    shown: &str,
    mark: Option<f64>,
) -> Option<f64> {
    let height = if mark.is_some() { 76.0 } else { 58.0 };
    let (row, resp) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), height),
        Sense::click_and_drag(),
    );
    let (lo, hi) = range;
    let track = Rect::from_min_max(
        Pos2::new(row.left() + 6.0, row.top() + 36.0),
        Pos2::new(row.right() - 6.0, row.top() + 36.0 + theme::SLIDER_TRACK_H),
    );
    if resp.clicked() {
        resp.request_focus();
    }
    let mut out = None;
    if resp.dragged() || resp.clicked() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let frac = ((pos.x - track.left()) / track.width()).clamp(0.0, 1.0) as f64;
            let mut v = lo + frac * (hi - lo);
            if let Some(s) = step {
                v = lo + ((v - lo) / s).round() * s;
            }
            let v = v.clamp(lo, hi);
            if (v - value).abs() > 1e-9 {
                out = Some(v);
            }
        }
    }
    if resp.has_focus() {
        let s = step.unwrap_or((hi - lo) / 50.0);
        let (down, up) = ui.input(|i| {
            (
                i.key_pressed(egui::Key::ArrowLeft) || i.key_pressed(egui::Key::ArrowDown),
                i.key_pressed(egui::Key::ArrowRight) || i.key_pressed(egui::Key::ArrowUp),
            )
        });
        let delta = if up {
            s
        } else if down {
            -s
        } else {
            0.0
        };
        if delta != 0.0 {
            let v = (value + delta).clamp(lo, hi);
            if (v - value).abs() > 1e-9 {
                out = Some(v);
            }
        }
    }
    let shown_value = out.unwrap_or(value);
    let t = ((shown_value - lo) / (hi - lo)).clamp(0.0, 1.0) as f32;
    let hot = resp.hovered() || resp.dragged() || resp.has_focus();
    let hot_t = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("hot"), hot, 0.12);

    let painter = ui.painter();
    painter.text(
        Pos2::new(row.left() + 6.0, row.top() + 6.0),
        Align2::LEFT_TOP,
        label,
        FontId::proportional(theme::SIZE_BODY),
        color(theme::CREAM),
    );
    painter.text(
        Pos2::new(row.right() - 6.0, row.top() + 4.0),
        Align2::RIGHT_TOP,
        shown,
        display(16.0),
        color(theme::EMBER),
    );
    // Ticks every tenth of the range, above the groove.
    for i in 0..=10 {
        let x = track.left() + track.width() * (i as f32 / 10.0);
        painter.line_segment(
            [
                Pos2::new(x, track.top() - 8.0),
                Pos2::new(x, track.top() - 3.0),
            ],
            Stroke::new(1.0, color(theme::RULE)),
        );
    }
    // The recommended mark: a tick under the groove, and its word beneath. Kept inside the row at either end.
    if let Some(m) = mark {
        let mt = ((m - lo) / (hi - lo)).clamp(0.0, 1.0) as f32;
        let x = track.left() + track.width() * mt;
        let y = track.bottom();
        painter.line_segment(
            [Pos2::new(x, y + 4.0), Pos2::new(x, y + 10.0)],
            Stroke::new(2.0, color(theme::EMBER)),
        );
        let (anchor, at) = if x - row.left() < 60.0 {
            (Align2::LEFT_TOP, Pos2::new(x - 4.0, y + 12.0))
        } else if row.right() - x < 60.0 {
            (Align2::RIGHT_TOP, Pos2::new(x + 4.0, y + 12.0))
        } else {
            (Align2::CENTER_TOP, Pos2::new(x, y + 12.0))
        };
        painter.text(
            at,
            anchor,
            "Recommended",
            FontId::proportional(theme::MIN_TEXT),
            color(theme::EMBER),
        );
    }
    // The groove: a stepped shade shadow under its lip, the dark bed, a STROKE edge, then the ember fill.
    painter.rect_filled(
        track.translate(Vec2::new(0.0, 2.0)),
        2.0,
        color(theme::SHADE),
    );
    painter.rect_filled(track, 2.0, color(theme::SHADE));
    painter.rect_stroke(
        track,
        2.0,
        Stroke::new(1.0, color(theme::STROKE)),
        egui::StrokeKind::Inside,
    );
    let knob_x = track.left() + track.width() * t;
    let filled = Rect::from_min_max(track.min, Pos2::new(knob_x, track.max.y));
    painter.rect_filled(filled, 2.0, color(theme::EMBER));
    painter.line_segment(
        [filled.left_top(), Pos2::new(knob_x, track.top())],
        Stroke::new(1.0, with_alpha(theme::FIRST_LIGHT, 0.45)),
    );
    // The knob: a cream stone with a stepped shade shadow, growing a little while the pointer or focus is on it.
    let size = 22.0 + 4.0 * hot_t;
    let knob = Rect::from_center_size(
        Pos2::new(knob_x, track.center().y),
        Vec2::new(size * 0.62, size),
    );
    painter.rect_filled(
        knob.translate(Vec2::new(0.0, 3.0)),
        3.0,
        color(theme::SHADE),
    );
    painter.rect_filled(knob, 3.0, color(theme::CREAM));
    painter.rect_filled(
        Rect::from_min_max(
            Pos2::new(knob.left(), knob.bottom() - 4.0),
            knob.right_bottom(),
        ),
        0.0,
        color(theme::EMBER_SOFT),
    );
    painter.rect_stroke(
        knob,
        3.0,
        Stroke::new(1.0, color(theme::NIGHT)),
        egui::StrokeKind::Inside,
    );
    if resp.has_focus() {
        painter.rect_stroke(
            track.expand(4.0),
            4.0,
            Stroke::new(2.0, color(theme::FIRST_LIGHT)),
            egui::StrokeKind::Middle,
        );
    }
    out
}

/// A stone on/off switch across the available width, drawn like the game's switches. Clicking the row flips
/// `value`. Returns true when it changed.
pub fn stone_toggle(ui: &mut egui::Ui, label: &str, value: &mut bool) -> bool {
    let (row, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 40.0), Sense::click());
    let mut changed = false;
    if resp.clicked() {
        *value = !*value;
        changed = true;
    }
    let t = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("switch"), *value, 0.16);
    let hot_t = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("hot"), resp.hovered(), 0.12);
    let painter = ui.painter();
    painter.text(
        Pos2::new(row.left() + 6.0, row.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(theme::SIZE_BODY),
        color(theme::CREAM),
    );
    let track = Rect::from_min_size(
        Pos2::new(row.right() - 58.0, row.center().y - 13.0),
        Vec2::new(54.0, 26.0),
    );
    // A stepped shade shadow under the track, then the track itself: dusk when off, ember when on.
    painter.rect_filled(
        track.translate(Vec2::new(0.0, 2.0)),
        13.0,
        color(theme::SHADE),
    );
    painter.rect_filled(track, 13.0, mix(theme::SHADE, theme::EMBER, t));
    painter.rect_filled(
        track.shrink(2.0),
        11.0,
        mix(theme::DUSK, theme::EMBER_SOFT, t),
    );
    painter.rect_stroke(
        track,
        13.0,
        Stroke::new(1.0, mix(theme::STROKE, theme::EMBER_SOFT, hot_t)),
        egui::StrokeKind::Inside,
    );
    let knob_x = egui::lerp((track.left() + 13.0)..=(track.right() - 13.0), t);
    let knob = Pos2::new(knob_x, track.center().y);
    painter.circle_filled(knob + Vec2::new(0.0, 2.5), 10.0, color(theme::SHADE));
    painter.circle_filled(knob, 10.0, mix(theme::MUTED, theme::NIGHT, t));
    changed
}

/// Points along a circle from `start` (radians) sweeping `sweep` radians.
fn arc(center: Pos2, radius: f32, start: f32, sweep: f32) -> Vec<Pos2> {
    let steps = ((sweep.abs() / TAU) * 96.0).ceil().max(2.0) as usize;
    (0..=steps)
        .map(|i| {
            let a = start + sweep * (i as f32 / steps as f32);
            center + Vec2::new(a.cos(), a.sin()) * radius
        })
        .collect()
}

/// The bevel: a sharp plate with its corners cut at 45 degrees, as in the game's hotbar and menus. `cut` is the depth
/// of each corner in pixels.
pub fn bevel_points(rect: Rect, cut: f32) -> Vec<Pos2> {
    chamfer_corners(
        [rect.left(), rect.top()],
        [rect.right(), rect.bottom()],
        cut,
    )
    .iter()
    .map(|p| Pos2::new(p[0], p[1]))
    .collect()
}

/// Corner depth for the launcher's cards and buttons.
pub const CUT: f32 = 6.0;

/// A bevelled plate with a fill, an outline and the fine lined border inside it, at corner depth `cut`.
pub fn plate(painter: &egui::Painter, rect: Rect, cut: f32, fill: Color32, edge: theme::Rgb) {
    painter.add(egui::Shape::convex_polygon(
        bevel_points(rect, cut),
        fill,
        Stroke::NONE,
    ));
    let (outline, inner) = frame_strokes(edge);
    painter.add(egui::Shape::closed_line(bevel_points(rect, cut), outline));
    painter.rect_stroke(rect.shrink(3.0), 0.0, inner, egui::StrokeKind::Inside);
}

/// A plate's outline and the fine line inside it. `theme::BRAND_GOLD` gives the menus' gold frame (a 2 point line and a
/// fainter gold hairline); any other colour gives a single line of it over a quiet rule.
fn frame_strokes(edge: theme::Rgb) -> (Stroke, Stroke) {
    if edge == theme::BRAND_GOLD {
        (
            Stroke::new(2.0, color(edge)),
            Stroke::new(1.0, with_alpha(edge, 0.45)),
        )
    } else {
        (
            Stroke::new(1.0, color(edge)),
            Stroke::new(1.0, with_alpha(theme::RULE, 0.6)),
        )
    }
}

/// The brand divider, as in the game's menus: a gold rule `width` long that fades out at both ends, with the sword's
/// cyan gem at its middle, `at`.
pub fn divider(painter: &egui::Painter, at: Pos2, width: f32) {
    let half = width * 0.5;
    let solid = color(theme::BRAND_GOLD);
    let clear = with_alpha(theme::BRAND_GOLD, 0.0);
    let mut mesh = egui::Mesh::default();
    for (x, c) in [(-half, clear), (0.0, solid), (half, clear)] {
        mesh.colored_vertex(Pos2::new(at.x + x, at.y - 1.0), c);
        mesh.colored_vertex(Pos2::new(at.x + x, at.y + 1.0), c);
    }
    for i in [0, 2] {
        mesh.add_triangle(i, i + 1, i + 2);
        mesh.add_triangle(i + 1, i + 2, i + 3);
    }
    painter.add(egui::Shape::mesh(mesh));
    for (radius, fill) in [(6.0, theme::BRAND_INK), (4.0, theme::BRAND_GEM)] {
        let points = [(0.0, -1.0), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)]
            .map(|(x, y)| at + Vec2::new(x, y) * radius);
        painter.add(egui::Shape::convex_polygon(
            points.to_vec(),
            color(fill),
            Stroke::NONE,
        ));
    }
}

/// A card on a bevelled plate. The plate is painted behind the content, after it is laid out, so the card sizes to
/// what it holds. Returns what `add` returns.
pub fn plate_card<R>(
    ui: &mut egui::Ui,
    margin: f32,
    edge: theme::Rgb,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> (R, Rect) {
    plate_card_sized(ui, margin, edge, true, add)
}

/// `plate_card`, or with `full_width` false, a card only as wide as its content (the status line).
pub fn plate_card_sized<R>(
    ui: &mut egui::Ui,
    margin: f32,
    edge: theme::Rgb,
    full_width: bool,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> (R, Rect) {
    let slot = ui.painter().add(egui::Shape::Noop);
    // The card's outer width is what the parent has; the content gets that less the margins, so a full-width card
    // never runs past its column.
    let outer = ui.available_width();
    let framed = egui::Frame::new().inner_margin(margin).show(ui, |ui| {
        if full_width {
            ui.set_width((outer - 2.0 * margin).max(0.0));
        }
        add(ui)
    });
    let rect = framed.response.rect;
    let mut shapes = Vec::new();
    shapes.push(egui::Shape::convex_polygon(
        bevel_points(rect, CUT),
        with_alpha(theme::PANEL, 0.97),
        Stroke::NONE,
    ));
    let (outline, inner) = frame_strokes(edge);
    shapes.push(egui::Shape::closed_line(bevel_points(rect, CUT), outline));
    ui.painter().set(slot, egui::Shape::Vec(shapes));
    ui.painter()
        .rect_stroke(rect.shrink(3.0), 0.0, inner, egui::StrokeKind::Inside);
    (framed.inner, rect)
}

/// The two button styles: `Primary` is the one action on a screen (ember, dark label), `Secondary` is everything else
/// (panel, cream label, gold edge on hover).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Primary,
    Secondary,
    /// The Update action: leaf green, so an available update reads apart from Play.
    Update,
}

/// The launcher's one button: a sharp bevelled plate with an inset line, a hover lift and a press sink. A disabled
/// button is drawn dim and does not respond.
pub fn bevel_button(
    ui: &mut egui::Ui,
    salt: &str,
    label: &str,
    size: Vec2,
    style: Style,
    enabled: bool,
) -> Response {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    let response = if enabled {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response
    };
    // The hover animation is keyed by the button's place in the layout plus its name, so it persists across frames.
    let id = ui.scope_id().with(salt);
    let hover_t = ui
        .ctx()
        .animate_bool_with_time(id, enabled && response.hovered(), 0.12);
    let pressed = enabled && response.is_pointer_button_down_on();
    let lift = if pressed { 0.0 } else { 1.0 * hover_t };
    let face = rect.translate(Vec2::new(0.0, if pressed { 1.0 } else { -lift }));
    let painter = ui.painter();
    let (fill, edge, ink) = match style {
        Style::Primary => (
            mix(theme::EMBER_SOFT, theme::EMBER, hover_t),
            theme::EMBER_PRESSED,
            theme::NIGHT,
        ),
        Style::Secondary => (
            mix(theme::PANEL, theme::HAZE, hover_t),
            mix_rgb(theme::STROKE, theme::BRAND_GOLD_LIGHT, hover_t),
            mix_rgb(theme::CREAM, theme::GLOW, hover_t),
        ),
        Style::Update => (
            mix_color(UPDATE_FACE, UPDATE_HOVER, hover_t),
            UPDATE_EDGE,
            theme::NIGHT,
        ),
    };
    let fill = if enabled {
        fill
    } else {
        with_alpha(theme::PANEL, 0.6)
    };
    let ink = if enabled {
        color(ink)
    } else {
        with_alpha(theme::MUTED, 0.9)
    };
    painter.add(egui::Shape::convex_polygon(
        bevel_points(face, CUT),
        fill,
        Stroke::NONE,
    ));
    painter.add(egui::Shape::closed_line(
        bevel_points(face, CUT),
        Stroke::new(1.0, color(edge)),
    ));
    // The inset line: a fine rule one step inside the edge, and a lit top edge on the primary.
    painter.rect_stroke(
        face.shrink(3.0),
        0.0,
        Stroke::new(1.0, with_alpha(theme::RULE, 0.6)),
        egui::StrokeKind::Inside,
    );
    if style != Style::Secondary && enabled {
        lit_top(painter, face);
        let shine_hover =
            ui.ctx()
                .animate_bool_with_time(id.with("shine"), enabled && response.hovered(), 0.5);
        shine(ui, face, salt, shine_hover);
    }
    painter.text(
        face.center(),
        Align2::CENTER_CENTER,
        label,
        display(18.0),
        ink,
    );
    response
}

/// The Update button's green faces: the rest, the hover, and the edge.
const UPDATE_FACE: Color32 = Color32::from_rgb(0x8F, 0xC2, 0x76);
const UPDATE_HOVER: Color32 = Color32::from_rgb(0xA6, 0xD4, 0x8C);
const UPDATE_EDGE: theme::Rgb = [0x5E, 0x8A, 0x4C];

/// The lit line along the top of a button face, inside its bevel.
fn lit_top(painter: &egui::Painter, face: Rect) {
    painter.rect_filled(
        Rect::from_min_size(
            face.min + Vec2::new(CUT, 2.0),
            Vec2::new(face.width() - 2.0 * CUT, 2.0),
        ),
        0.0,
        with_alpha(theme::CREAM, 0.45),
    );
}

/// The shine: a soft band of light that sweeps across the face every few seconds, clipped to the bevel. The
/// repaint is asked for only while a face is on screen, at about 20 frames a second.
fn shine(ui: &egui::Ui, face: Rect, salt: &str, hover: f32) {
    // The pass runs at 0.31 cycles a second at rest (about 3.2 seconds a pass) and 0.9 under the pointer. The speed
    // eases with `hover` (0 to 1), so entering or leaving never jumps the band.
    const REST: f32 = 0.31;
    const HOT: f32 = 0.9;
    let id = ui.scope_id().with(("shine_phase", salt));
    let dt = ui.input(|i| i.stable_dt).min(0.1);
    let speed = REST + (HOT - REST) * hover;
    // The phase only ever grows (then wraps at 1), so the band keeps going from where it is: a hover speeds it up in
    // place rather than restarting it.
    let phase = ui.ctx().data_mut(|d| {
        let at: f32 = d.get_temp(id).unwrap_or(0.0);
        let next = (at + dt * speed).fract();
        d.insert_temp(id, next);
        next
    });
    // The band starts fully off the left edge and leaves fully off the right, so each wrap is seamless.
    const BAND: f32 = 48.0;
    let travel = face.width() + 2.0 * BAND;
    let x = face.left() - BAND + travel * phase;
    let alpha = (phase * std::f32::consts::PI).sin();
    let painter = ui.painter().with_clip_rect(face);
    let band = vec![
        Pos2::new(x, face.top()),
        Pos2::new(x + BAND, face.top()),
        Pos2::new(x + BAND - 22.0, face.bottom()),
        Pos2::new(x - 22.0, face.bottom()),
    ];
    painter.add(egui::Shape::convex_polygon(
        band,
        with_alpha(theme::CREAM, 0.55 * alpha),
        Stroke::NONE,
    ));
    // A gentle gloss on the upper half, always on.
    painter.rect_filled(
        Rect::from_min_max(face.min, Pos2::new(face.right(), face.center().y)),
        0.0,
        with_alpha(theme::CREAM, 0.06),
    );
    // Smooth motion needs a frame each vsync, so the shine asks for one every frame while it is on screen.
    ui.ctx().request_repaint();
}

/// The Update and Play face as a progress bar while the update runs: the dark plate fills in ember from the left as
/// the update goes, with the shine across the fill and the percentage in the middle.
pub fn progress_button(
    ui: &mut egui::Ui,
    salt: &str,
    size: Vec2,
    progress: f32,
    stage: &str,
) -> Response {
    let (face, response) = ui.allocate_exact_size(size, Sense::click());
    // The bar eases toward the reported progress rather than jumping, so the build's steps read as motion. The
    // displayed value only ever moves toward the target and never passes it.
    let id = ui.scope_id().with(("progress_shown", salt));
    let dt = ui.input(|i| i.stable_dt).min(0.1);
    let target = progress.clamp(0.0, 1.0);
    let p = ui.ctx().data_mut(|d| {
        let shown: f32 = d.get_temp(id).unwrap_or(target);
        let eased = shown + (target - shown) * (1.0 - (-dt * 8.0).exp());
        let next = if (target - eased).abs() < 0.001 {
            target
        } else {
            eased
        };
        d.insert_temp(id, next);
        next
    });
    if (target - p).abs() > 0.0005 {
        ui.ctx().request_repaint();
    }
    let painter = ui.painter();
    painter.add(egui::Shape::convex_polygon(
        bevel_points(face, CUT),
        color(theme::PANEL),
        Stroke::NONE,
    ));
    let fill_w = (face.width() * p).max(0.0);
    if fill_w > 0.5 {
        let fill = Rect::from_min_size(face.min, Vec2::new(fill_w, face.height()));
        let clipped = painter.with_clip_rect(fill);
        clipped.add(egui::Shape::convex_polygon(
            bevel_points(face, CUT),
            color(theme::EMBER),
            Stroke::NONE,
        ));
        lit_top(&clipped, face);
        shine(ui, fill, salt, 0.0);
    }
    let painter = ui.painter();
    painter.add(egui::Shape::closed_line(
        bevel_points(face, CUT),
        Stroke::new(1.0, color(theme::STROKE)),
    ));
    painter.rect_stroke(
        face.shrink(3.0),
        0.0,
        Stroke::new(1.0, with_alpha(theme::RULE, 0.6)),
        egui::StrokeKind::Inside,
    );
    // The percentage alone, since the card above the button names the step; `stage` adds a line only when it has news.
    // Dark letters on the ember fill and cream on the plate, so they read wherever the edge of the fill falls.
    let pct = format!("{}%", (p * 100.0).round() as u32);
    let edge = face.left() + fill_w;
    let filled = Rect::from_min_max(face.min, Pos2::new(edge, face.bottom()));
    let rest = Rect::from_min_max(Pos2::new(edge, face.top()), face.max);
    let (pct_at, pct_size) = if stage.is_empty() {
        (face.center(), 28.0)
    } else {
        (face.center() - Vec2::new(0.0, 10.0), 22.0)
    };
    for (area, tone) in [(filled, theme::SHADE), (rest, theme::CREAM)] {
        let half = painter.with_clip_rect(area);
        let middle = Align2::CENTER_CENTER;
        half.text(pct_at, middle, &pct, display(pct_size), color(tone));
        half.text(
            face.center() + Vec2::new(0.0, 14.0),
            middle,
            stage,
            display(16.0),
            color(tone),
        );
    }
    response
}

/// Blend two colours by `t`, for the Update face's hover.
fn mix_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

/// Blend two palette colours (the bevel's hover and press).
fn mix_rgb(a: theme::Rgb, b: theme::Rgb, t: f32) -> theme::Rgb {
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    [m(a[0], b[0]), m(a[1], b[1]), m(a[2], b[2])]
}

/// The confirmation: a ring draws itself, then a tick. `t` is seconds since the update finished.
pub fn confirmation(painter: &egui::Painter, center: Pos2, radius: f32, t: f32) {
    let stroke = Stroke::new(5.0, color(theme::EMBER));
    let ring_t = (t / 0.5).clamp(0.0, 1.0);
    let ring = arc(center, radius, -FRAC_PI_2, TAU * ring_t);
    if ring.len() > 1 {
        painter.add(egui::Shape::line(ring, stroke));
    }
    let tick_t = ((t - 0.4) / 0.35).clamp(0.0, 1.0);
    if tick_t > 0.0 {
        let a = center + Vec2::new(-radius * 0.42, 0.02 * radius);
        let b = center + Vec2::new(-radius * 0.08, radius * 0.36);
        let c = center + Vec2::new(radius * 0.48, -radius * 0.34);
        if tick_t < 0.5 {
            painter.line_segment([a, a.lerp(b, tick_t * 2.0)], stroke);
        } else {
            painter.line_segment([a, b], stroke);
            painter.line_segment([b, b.lerp(c, (tick_t - 0.5) * 2.0)], stroke);
        }
    }
}

/// A gear icon: a ring with eight teeth and a hub.
pub fn gear(painter: &egui::Painter, center: Pos2, radius: f32, c: theme::Rgb) {
    for i in 0..8 {
        let a = i as f32 * TAU / 8.0;
        let dir = Vec2::new(a.cos(), a.sin());
        painter.line_segment(
            [center + dir * radius * 0.78, center + dir * radius],
            Stroke::new(2.6, color(c)),
        );
    }
    painter.circle_stroke(center, radius * 0.74, Stroke::new(1.8, color(c)));
    painter.circle_filled(center, radius * 0.28, color(c));
}

/// A close cross.
pub fn cross(painter: &egui::Painter, center: Pos2, radius: f32, c: theme::Rgb) {
    let stroke = Stroke::new(1.8, color(c));
    let d = Vec2::new(radius, radius);
    painter.line_segment([center - d, center + d], stroke);
    painter.line_segment(
        [
            center + Vec2::new(-radius, radius),
            center + Vec2::new(radius, -radius),
        ],
        stroke,
    );
}

/// A minimize bar.
pub fn bar(painter: &egui::Painter, center: Pos2, radius: f32, c: theme::Rgb) {
    painter.line_segment(
        [
            center + Vec2::new(-radius, 0.0),
            center + Vec2::new(radius, 0.0),
        ],
        Stroke::new(1.8, color(c)),
    );
}

/// A small icon button drawn inside `rect` with a hover tint. Add it after the widget it sits on (a drag strip,
/// say) so its click wins over the strip's drag.
pub fn icon_button(
    ui: &mut egui::Ui,
    rect: Rect,
    id: egui::Id,
    draw: impl FnOnce(&egui::Painter, Pos2, f32, theme::Rgb),
) -> Response {
    let response = ui.interact(rect, id, Sense::click());
    let hover_t = ui
        .ctx()
        .animate_bool_with_time(id, response.hovered(), 0.12);
    if hover_t > 0.0 {
        ui.painter()
            .rect_filled(rect.shrink(2.0), 0.0, with_alpha(theme::HAZE, hover_t));
    }
    let tint = if response.hovered() {
        theme::EMBER
    } else {
        theme::MUTED
    };
    draw(ui.painter(), rect.center(), rect.width() * 0.3, tint);
    response
}

/// Three rules: the list icon, for the update history.
pub fn list(painter: &egui::Painter, center: Pos2, radius: f32, c: theme::Rgb) {
    for dy in [-0.6_f32, 0.0, 0.6] {
        painter.line_segment(
            [
                center + Vec2::new(-radius, dy * radius),
                center + Vec2::new(radius, dy * radius),
            ],
            Stroke::new(1.8, color(c)),
        );
    }
}

/// An open box with an arrow leaving it: opens a page outside the launcher.
pub fn link(painter: &egui::Painter, center: Pos2, radius: f32, c: theme::Rgb) {
    let s = Stroke::new(1.8, color(c));
    let p = |x: f32, y: f32| center + Vec2::new(x * radius, y * radius);
    painter.line_segment([p(-0.7, -0.1), p(-0.7, 0.8)], s);
    painter.line_segment([p(-0.7, 0.8), p(0.6, 0.8)], s);
    painter.line_segment([p(0.6, 0.8), p(0.6, 0.3)], s);
    painter.line_segment([p(-0.1, 0.3), p(0.8, -0.6)], s);
    painter.line_segment([p(0.8, -0.6), p(0.3, -0.6)], s);
    painter.line_segment([p(0.8, -0.6), p(0.8, -0.1)], s);
}

/// A circular arrow: check again with origin.
pub fn refresh(painter: &egui::Painter, center: Pos2, radius: f32, c: theme::Rgb) {
    let s = Stroke::new(1.8, color(c));
    let r = radius * 0.78;
    let start = -FRAC_PI_2 + 0.5;
    let sweep = TAU * 0.8;
    painter.add(egui::Shape::line(arc(center, r, start, sweep), s));
    // The arrowhead sits at the end of the arc and points along it.
    let end = start + sweep;
    let normal = Vec2::new(end.cos(), end.sin());
    let tangent = Vec2::new(-end.sin(), end.cos());
    let tip = center + normal * r;
    let k = radius * 0.42;
    let back = tip - tangent * k;
    painter.line_segment([tip, back + normal * k], s);
    painter.line_segment([tip, back - normal * k], s);
}

/// A chevron pointing left or right: the carousel's previous and next.
pub fn chevron(painter: &egui::Painter, center: Pos2, radius: f32, c: theme::Rgb, left: bool) {
    let d = if left { -1.0 } else { 1.0 };
    let s = Stroke::new(2.0, color(c));
    let tip = center + Vec2::new(d * radius * 0.45, 0.0);
    painter.line_segment(
        [tip, center + Vec2::new(-d * radius * 0.45, -radius * 0.7)],
        s,
    );
    painter.line_segment(
        [tip, center + Vec2::new(-d * radius * 0.45, radius * 0.7)],
        s,
    );
}

/// An exclamation mark in a ring: the attention icon beside the status card.
pub fn alert(painter: &egui::Painter, center: Pos2, radius: f32, c: theme::Rgb) {
    let stroke = Stroke::new(1.8, color(c));
    painter.circle_stroke(center, radius, stroke);
    painter.line_segment(
        [
            center + Vec2::new(0.0, -radius * 0.5),
            center + Vec2::new(0.0, radius * 0.15),
        ],
        Stroke::new(2.2, color(c)),
    );
    painter.circle_filled(
        center + Vec2::new(0.0, radius * 0.5),
        radius * 0.13,
        color(c),
    );
}

/// A carved text field in the stone style: its label above, then a shaded well with a STROKE edge. `hint` shows
/// while it is empty. Returns true when the text changed.
pub fn stone_text(ui: &mut egui::Ui, label: &str, value: &mut String, hint: &str) -> bool {
    let mut changed = false;
    ui.vertical(|ui| {
        ui.label(
            egui::RichText::new(label)
                .size(16.0)
                .color(color(theme::CREAM)),
        );
        egui::Frame::new()
            .fill(color(theme::SHADE))
            .stroke(Stroke::new(1.0, color(theme::STROKE)))
            .corner_radius(3.0)
            .inner_margin(egui::Margin::symmetric(10, 7))
            .show(ui, |ui| {
                let edit = egui::TextEdit::singleline(value)
                    .hint_text(egui::RichText::new(hint).color(color(theme::FAINT)))
                    .font(egui::FontId::proportional(theme::SIZE_BODY))
                    .text_color(color(theme::CREAM))
                    .frame(egui::Frame::NONE)
                    .desired_width(ui.available_width());
                changed = ui.add(edit).changed();
            });
    });
    ui.add_space(6.0);
    changed
}

/// The game's raised stone panel over a known rectangle (the in-game menus' `panel_shapes`): a hard shade
/// stepped down, the panel face with a lit band along its top, a gold line and a fainter one inside it, corners cut.
pub fn game_panel(r: Rect) -> Vec<egui::Shape> {
    let c = theme::PANEL_CHAMFER;
    let inner = r.shrink(theme::PANEL_FRAME_INSET);
    let (l, t, rr, b) = (r.left(), r.top(), r.right(), r.top() + 10.0);
    let band_pts = vec![
        Pos2::new(l + c, t),
        Pos2::new(rr - c, t),
        Pos2::new(rr, t + c),
        Pos2::new(rr, b),
        Pos2::new(l, b),
        Pos2::new(l, t + c),
    ];
    vec![
        egui::Shape::convex_polygon(
            bevel_points(r.translate(Vec2::new(0.0, theme::PANEL_SHADOW)), c),
            color(theme::SHADE),
            Stroke::NONE,
        ),
        egui::Shape::convex_polygon(bevel_points(r, c), color(theme::PANEL), Stroke::NONE),
        egui::Shape::convex_polygon(band_pts, color(theme::PANEL_HI), Stroke::NONE),
        egui::Shape::closed_line(
            bevel_points(r, c),
            Stroke::new(2.0, color(theme::BRAND_GOLD)),
        ),
        egui::Shape::closed_line(
            bevel_points(inner, (c - theme::PANEL_FRAME_INSET).max(1.0)),
            Stroke::new(1.0, with_alpha(theme::BRAND_GOLD, 0.7)),
        ),
    ]
}
