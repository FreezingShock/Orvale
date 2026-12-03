//! The launcher's drawn parts: the cairn mark, the round action button, the progress ring, the confirmation
//! tick, and the small icons. Everything is drawn with egui's painter from `orvale::theme` colours.
use eframe::egui::{
    self, Align2, Color32, FontFamily, FontId, Pos2, Rect, Response, Sense, Stroke, Vec2,
};
use orvale::theme;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::time::Duration;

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

/// THE LOGO SLOT. The launcher draws its logo mark through this one function. The logo thread replaces the
/// body (and the wordmark drawn beside it in `main.rs`); callers keep the square they pass. Today: the cairn.
pub fn logo_mark(painter: &egui::Painter, rect: Rect) {
    // From 48 px up, the detailed 16-grid mark; below that, the plain 8-grid one (as the menus do).
    if rect.width() < 48.0 {
        draw_cairn(painter, rect);
        return;
    }
    let u = rect.width() / f32::from(theme::CAIRN_DETAILED_GRID);
    for (x, y, w, h, c) in theme::CAIRN_DETAILED.iter().copied() {
        let block = Rect::from_min_size(
            rect.min + Vec2::new(x as f32 * u, y as f32 * u),
            Vec2::new(w as f32 * u, h as f32 * u),
        );
        painter.rect_filled(block, 0.0, color(c));
    }
}

/// THE HORIZONTAL LOCKUP: the mark beside the cream wordmark "ORVALE", in the row `rect`. `centred` puts the pair in
/// the middle of the row, else it sits on the left. The wordmark is live Marcellus text, close to the outlined one.
pub fn lockup_horizontal(
    painter: &egui::Painter,
    rect: Rect,
    mark: f32,
    word_size: f32,
    centred: bool,
) {
    let galley =
        painter.layout_no_wrap("ORVALE".to_owned(), display(word_size), color(theme::CREAM));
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

/// The shadow and face of a raised stone panel: a `PANEL` fill, a hard `SHADE` shadow stepped down `drop`
/// px (blur 0, so it is sharp), and a 1 px `STROKE` edge. Add `inner_frame` after the content for the double line.
pub fn raised_frame(drop: i8, margin: i8) -> egui::Frame {
    egui::Frame::new()
        .fill(color(theme::PANEL))
        .stroke(Stroke::new(1.0, color(theme::STROKE)))
        .corner_radius(theme::CONTROL_RADIUS)
        .shadow(egui::Shadow {
            offset: [0, drop],
            blur: 0,
            spread: 0,
            color: color(theme::SHADE),
        })
        .inner_margin(margin)
}

/// The inner `RULE` line of a double frame, 4 px inside the panel's edge. Call after the content is drawn.
pub fn inner_frame(painter: &egui::Painter, rect: Rect) {
    painter.rect_stroke(
        rect.shrink(4.0),
        0.0,
        Stroke::new(1.0, color(theme::RULE)),
        egui::StrokeKind::Inside,
    );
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

/// The cairn mark: four rounded stone blocks stacked narrow to wide, with a square sun and a soft halo.
/// Drawn on the 8 by 8 grid in `theme::CAIRN`.
pub fn draw_cairn(painter: &egui::Painter, rect: Rect) {
    let u = rect.width() / 8.0;
    let sun = theme::CAIRN[4];
    let sun_center = rect.min
        + Vec2::new(
            (sun.0 as f32 + sun.2 as f32 / 2.0) * u,
            (sun.1 as f32 + sun.3 as f32 / 2.0) * u,
        );
    painter.circle_filled(sun_center, 2.7 * u, with_alpha(theme::EMBER, 0.10));
    painter.circle_filled(sun_center, 1.9 * u, with_alpha(theme::EMBER, 0.18));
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
            // A thin light edge along the top of each stone, so it reads as a stone and not a flat block.
            let edge = Rect::from_min_size(block.min, Vec2::new(block.width(), 0.1 * u));
            painter.rect_filled(edge, 0.05 * u, with_alpha(theme::CREAM, 0.22));
        }
    }
}

/// The round action button: Play, Update, or a disabled state. It grows and gains a halo on hover, shrinks
/// on press, and fades its colour in and out. `pulse` adds a slow ring to draw the eye (used for Update).
pub fn round_button(
    ui: &mut egui::Ui,
    id: egui::Id,
    label: &str,
    diameter: f32,
    enabled: bool,
    accent: theme::Rgb,
    pulse: bool,
) -> Response {
    let space = diameter * 0.2;
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(diameter + space), Sense::click());
    let hover_t = ui
        .ctx()
        .animate_bool_with_time(id, response.hovered() && enabled, 0.16);
    let pressed = enabled && response.is_pointer_button_down_on();
    // Hover lifts the button 2 px off its shadow; a press sinks it 2 px onto the shadow.
    let lift = if enabled && !pressed {
        2.0 * hover_t
    } else {
        0.0
    };
    let sink = if pressed { 2.0 } else { 0.0 };
    let center = rect.center() + Vec2::new(0.0, sink - lift);
    let scale = if pressed { 0.96 } else { 1.0 + 0.03 * hover_t };
    let radius = diameter / 2.0 * scale;
    let painter = ui.painter();
    if enabled && hover_t > 0.0 {
        painter.circle_stroke(
            center,
            radius + 7.0,
            Stroke::new(2.0, with_alpha(accent, 0.35 * hover_t)),
        );
    }
    // The hard, stepped shadow, and under the face a darker rim that reads as its thickness.
    painter.circle_filled(center + Vec2::new(0.0, 7.0), radius, color(theme::SHADE));
    let rim = if enabled {
        theme::EMBER_PRESSED
    } else {
        theme::STONE
    };
    painter.circle_filled(center + Vec2::new(0.0, 3.0), radius, color(rim));
    if pulse && enabled {
        let t = ui.ctx().input(|i| i.time) as f32;
        let phase = (t * 2.2).sin() * 0.5 + 0.5;
        painter.circle_stroke(
            center,
            radius + 4.0 + 10.0 * phase,
            Stroke::new(1.5, with_alpha(accent, 0.35 * (1.0 - phase))),
        );
        // About 30 frames a second is plenty for a slow pulse, and keeps the idle window cheap.
        ui.ctx().request_repaint_after(Duration::from_millis(33));
    }
    let fill = if enabled {
        color(accent)
    } else {
        color(theme::DUSK)
    };
    painter.circle_filled(center, radius, fill);
    // A lit arc over the top of the face, and a fine shaded ring inside it.
    painter.add(egui::Shape::line(
        arc(center, radius - 5.0, PI, PI),
        Stroke::new(1.5, with_alpha(theme::CREAM, 0.30)),
    ));
    painter.circle_stroke(
        center,
        radius - 9.0,
        Stroke::new(1.0, with_alpha(theme::SHADE, 0.35)),
    );
    let text = if enabled { theme::NIGHT } else { theme::FAINT };
    painter.text(
        center,
        Align2::CENTER_CENTER,
        label,
        display(diameter * 0.16),
        color(text),
    );
    response
}

/// A ring that fills clockwise as `progress` goes from 0 to 1, with the percentage in the middle.
pub fn progress_ring(painter: &egui::Painter, center: Pos2, radius: f32, progress: f32) {
    painter.circle_stroke(center, radius, Stroke::new(7.0, color(theme::DUSK)));
    let p = progress.clamp(0.0, 1.0);
    if p > 0.0 {
        let points = arc(center, radius, -FRAC_PI_2, TAU * p);
        painter.add(egui::Shape::line(
            points,
            Stroke::new(7.0, color(theme::EMBER)),
        ));
    }
    let percent = format!("{}%", (p * 100.0).round() as u32);
    painter.text(
        center,
        Align2::CENTER_CENTER,
        percent,
        display(radius * 0.42),
        color(theme::CREAM),
    );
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
            .rect_filled(rect.shrink(2.0), 6.0, with_alpha(theme::HAZE, hover_t));
    }
    let tint = if response.hovered() {
        theme::EMBER
    } else {
        theme::MUTED
    };
    draw(ui.painter(), rect.center(), rect.width() * 0.3, tint);
    response
}
