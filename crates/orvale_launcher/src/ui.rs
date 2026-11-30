//! The launcher's drawn parts: the cairn mark, the round action button, the progress ring, the confirmation
//! tick, and the small icons. Everything is drawn with egui's painter from `orvale::theme` colours.
use eframe::egui::{
    self, Align2, Color32, FontFamily, FontId, Pos2, Rect, Response, Sense, Stroke, Vec2,
};
use orvale::theme;
use std::f32::consts::{FRAC_PI_2, TAU};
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
    let center = rect.center();
    let scale = if pressed { 0.95 } else { 1.0 + 0.04 * hover_t };
    let radius = diameter / 2.0 * scale;
    let painter = ui.painter();
    if enabled && hover_t > 0.0 {
        painter.circle_stroke(
            center,
            radius + 7.0,
            Stroke::new(2.0, with_alpha(accent, 0.35 * hover_t)),
        );
    }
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
    painter.circle_stroke(
        center,
        radius - 5.0,
        Stroke::new(1.0, with_alpha(theme::CREAM, 0.25)),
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
