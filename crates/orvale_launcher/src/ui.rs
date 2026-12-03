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
    let (row, resp) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), 58.0),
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
        FontId::proportional(16.0),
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
        FontId::proportional(16.0),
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

/// A raised square button with a drawn icon, for the icon row. It lifts 2 px on hover and warms to ember, sinks
/// 2 px while pressed, and always sits on a 3 px stepped `SHADE` shadow.
pub fn square_button(
    ui: &mut egui::Ui,
    id: egui::Id,
    draw: impl FnOnce(&egui::Painter, Pos2, f32, theme::Rgb),
) -> Response {
    const FACE: f32 = 40.0;
    const DEPTH: f32 = 3.0;
    let (slot, response) = ui.allocate_exact_size(Vec2::splat(FACE + DEPTH), Sense::click());
    let hover_t = ui
        .ctx()
        .animate_bool_with_time(id, response.hovered(), 0.14);
    let pressed = response.is_pointer_button_down_on();
    let lift = if pressed { 0.0 } else { 2.0 * hover_t };
    let sink = if pressed { 2.0 } else { 0.0 };
    let face = Rect::from_min_size(slot.min + Vec2::new(0.0, sink - lift), Vec2::splat(FACE));
    let painter = ui.painter();
    // The shadow stays put under the face, so a lift opens a gap and the face reads as raised.
    painter.rect_filled(
        Rect::from_min_size(slot.min + Vec2::new(0.0, DEPTH), Vec2::splat(FACE)),
        4.0,
        color(theme::SHADE),
    );
    painter.rect_filled(face, 4.0, mix(theme::PANEL, theme::HAZE, hover_t));
    painter.rect_stroke(
        face,
        4.0,
        Stroke::new(1.0, mix(theme::STROKE, theme::EMBER, hover_t)),
        egui::StrokeKind::Inside,
    );
    // A lit line along the top inside edge, so the face has a bevel.
    painter.rect_filled(
        Rect::from_min_size(face.min + Vec2::new(4.0, 1.0), Vec2::new(FACE - 8.0, 1.0)),
        0.0,
        with_alpha(theme::CREAM, 0.18),
    );
    let tint = if response.hovered() {
        theme::EMBER
    } else {
        theme::MUTED
    };
    draw(painter, face.center(), 9.0, tint);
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
