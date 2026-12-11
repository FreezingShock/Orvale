//! The code-drawn icons. Each one is drawn with lines, polygons and circles in the caller's colour, so the title buttons,
//! the icon-only buttons and the pause screen share one set of shapes.
use super::look::{alpha, bevel, chamfer_fill, mix};
use egui::{Color32, Pos2, Rect, Sense, Stroke, Vec2};
use orvale_core::theme;

/// The icon on a title button. Each one is drawn with lines and shapes, in the button's own colour.
#[derive(Clone, Copy)]
pub enum Icon {
    /// A right-pointing triangle: start the game.
    Play,
    /// Three slider tracks with knobs: the options.
    Sliders,
    /// A cross: quit.
    Cross,
    /// An arrow lifting off a tray: the updates.
    Update,
    /// A scroll with its lines: the credits.
    Scroll,
    /// An eye: the Graphics tab.
    Eye,
    /// A gauge with its needle: the Performance tab.
    Gauge,
    /// A speaker with two waves: the Sound tab.
    Speaker,
    /// A key cap: the Controls tab.
    Keys,
    /// A framed panel with a header bar: the Interface tab.
    Panel,
}

/// Where a title button's icon sits, from its left edge. The label rules stop `widgets::ICON_LEAD` in, so they clear it.
pub const ICON_X: f32 = 26.0;

/// Draw `icon` centred on `at`. `scale` grows or shrinks the whole mark (1.0 is the title button's size).
pub fn draw_icon(painter: &egui::Painter, at: Pos2, icon: Icon, ink: theme::Rgb, scale: f32) {
    let c = Color32::from_rgb(ink[0], ink[1], ink[2]);
    let (x, y) = (at.x, at.y);
    let s = |v: f32| v * scale;
    match icon {
        Icon::Play => {
            let r = s(9.0);
            painter.add(egui::Shape::convex_polygon(
                vec![
                    Pos2::new(x - r * 0.6, y - r),
                    Pos2::new(x + r, y),
                    Pos2::new(x - r * 0.6, y + r),
                ],
                c,
                Stroke::NONE,
            ));
        }
        Icon::Sliders => {
            for (dy, knob) in [(-7.0, 0.3), (0.0, 0.7), (7.0, 0.5)] {
                let dy = s(dy);
                painter.line_segment(
                    [Pos2::new(x - s(9.0), y + dy), Pos2::new(x + s(9.0), y + dy)],
                    Stroke::new(1.5 * scale, c),
                );
                painter.circle_filled(Pos2::new(x - s(9.0) + s(18.0) * knob, y + dy), s(2.8), c);
            }
        }
        Icon::Update => {
            // A tray, open at the top, with an arrow lifting out of it. Round caps, so the joins stay clean.
            let stroke = Stroke::new(2.0 * scale, c);
            let tray = [
                Pos2::new(x - s(8.0), y - s(1.0)),
                Pos2::new(x - s(8.0), y + s(7.0)),
                Pos2::new(x + s(8.0), y + s(7.0)),
                Pos2::new(x + s(8.0), y - s(1.0)),
            ];
            painter.add(egui::Shape::line(tray.to_vec(), stroke));
            painter.line_segment([Pos2::new(x, y + s(4.0)), Pos2::new(x, y - s(8.0))], stroke);
            painter.add(egui::Shape::line(
                vec![
                    Pos2::new(x - s(5.0), y - s(3.0)),
                    Pos2::new(x, y - s(8.0)),
                    Pos2::new(x + s(5.0), y - s(3.0)),
                ],
                stroke,
            ));
        }
        Icon::Scroll => {
            // A sheet with its top and bottom curled over, and three text lines.
            let w = s(7.5);
            let h = s(9.5);
            let stroke = Stroke::new(1.6 * scale, c);
            let sheet = egui::Rect::from_center_size(Pos2::new(x, y), egui::vec2(2.0 * w, 2.0 * h));
            painter.rect_stroke(sheet, s(2.0), stroke, egui::StrokeKind::Inside);
            for dy in [-4.0, 0.0, 4.0] {
                let half = if dy == 4.0 { s(3.5) } else { s(5.0) };
                painter.line_segment(
                    [
                        Pos2::new(x - half, y + s(dy)),
                        Pos2::new(x + half, y + s(dy)),
                    ],
                    Stroke::new(1.2 * scale, c),
                );
            }
        }
        Icon::Eye => {
            let stroke = Stroke::new(1.6 * scale, c);
            let pts: Vec<Pos2> = (0..=16)
                .map(|i| {
                    let u = i as f32 / 16.0;
                    let dx = (u - 0.5) * 2.0;
                    Pos2::new(x + s(10.0) * dx, y - s(6.0) * (1.0 - dx * dx))
                })
                .collect();
            let low: Vec<Pos2> = pts.iter().map(|p| Pos2::new(p.x, 2.0 * y - p.y)).collect();
            painter.add(egui::Shape::line(pts, stroke));
            painter.add(egui::Shape::line(low, stroke));
            painter.circle_filled(Pos2::new(x, y), s(3.2), c);
        }
        Icon::Gauge => {
            let stroke = Stroke::new(1.8 * scale, c);
            let arc: Vec<Pos2> = (0..=14)
                .map(|i| {
                    let a = std::f32::consts::PI * (1.0 + i as f32 / 14.0);
                    Pos2::new(x + s(9.5) * a.cos(), y + s(5.0) + s(9.5) * a.sin())
                })
                .collect();
            painter.add(egui::Shape::line(arc, stroke));
            painter.line_segment(
                [Pos2::new(x, y + s(5.0)), Pos2::new(x + s(5.0), y - s(2.5))],
                stroke,
            );
            painter.circle_filled(Pos2::new(x, y + s(5.0)), s(2.0), c);
        }
        Icon::Speaker => {
            painter.add(egui::Shape::convex_polygon(
                vec![
                    Pos2::new(x - s(9.0), y - s(3.0)),
                    Pos2::new(x - s(4.5), y - s(3.0)),
                    Pos2::new(x + s(0.5), y - s(7.5)),
                    Pos2::new(x + s(0.5), y + s(7.5)),
                    Pos2::new(x - s(4.5), y + s(3.0)),
                    Pos2::new(x - s(9.0), y + s(3.0)),
                ],
                c,
                Stroke::NONE,
            ));
            for r in [4.5_f32, 8.0] {
                let wave: Vec<Pos2> = (0..=8)
                    .map(|i| {
                        let a = (i as f32 / 8.0 - 0.5) * 1.6;
                        Pos2::new(x + s(1.5) + s(r) * a.cos(), y + s(r) * a.sin())
                    })
                    .collect();
                painter.add(egui::Shape::line(wave, Stroke::new(1.5 * scale, c)));
            }
        }
        Icon::Keys => {
            let stroke = Stroke::new(1.7 * scale, c);
            let cap = egui::Rect::from_center_size(
                Pos2::new(x, y - s(1.0)),
                egui::vec2(s(19.0), s(15.0)),
            );
            painter.rect_stroke(cap, s(3.0), stroke, egui::StrokeKind::Inside);
            painter.line_segment(
                [
                    Pos2::new(x - s(5.0), y + s(2.5)),
                    Pos2::new(x + s(5.0), y + s(2.5)),
                ],
                stroke,
            );
            painter.circle_filled(Pos2::new(x - s(4.0), y - s(3.5)), s(1.3), c);
            painter.circle_filled(Pos2::new(x + s(0.5), y - s(3.5)), s(1.3), c);
            painter.circle_filled(Pos2::new(x + s(5.0), y - s(3.5)), s(1.3), c);
        }
        Icon::Panel => {
            let stroke = Stroke::new(1.7 * scale, c);
            let frame = egui::Rect::from_center_size(Pos2::new(x, y), egui::vec2(s(19.0), s(16.0)));
            painter.rect_stroke(frame, s(2.5), stroke, egui::StrokeKind::Inside);
            painter.line_segment(
                [
                    Pos2::new(frame.left(), y - s(3.0)),
                    Pos2::new(frame.right(), y - s(3.0)),
                ],
                stroke,
            );
            painter.rect_filled(
                egui::Rect::from_min_size(Pos2::new(x - s(6.0), y), egui::vec2(s(7.0), s(4.5))),
                s(1.0),
                c,
            );
        }
        Icon::Cross => {
            let r = s(7.5);
            let stroke = Stroke::new(2.0 * scale, c);
            painter.line_segment([Pos2::new(x - r, y - r), Pos2::new(x + r, y + r)], stroke);
            painter.line_segment([Pos2::new(x - r, y + r), Pos2::new(x + r, y - r)], stroke);
        }
    }
}

/// An icon-only button: a square stone face with its icon, no label. It lifts on hover and sinks on press, as the
/// labelled buttons do. Returns the response; `clicked()` says it was pressed.
pub fn icon_button(ui: &mut egui::Ui, icon: Icon) -> egui::Response {
    const SIDE: f32 = 44.0;
    let slot = Vec2::new(SIDE, theme::LIFT + SIDE + theme::SHADOW_STEP);
    let (slot_rect, resp) = ui.allocate_exact_size(slot, Sense::click());
    let hot = ui.ctx().animate_bool_with_time(
        resp.id.with("hot"),
        resp.hovered(),
        theme::MOTION_HOVER_MS as f32 / 1000.0,
    );
    let down = ui.ctx().animate_bool_with_time(
        resp.id.with("down"),
        resp.is_pointer_button_down_on(),
        theme::MOTION_PRESS_MS as f32 / 1000.0,
    );
    let base = Rect::from_min_size(
        slot_rect.min + Vec2::new(0.0, theme::LIFT),
        Vec2::splat(SIDE),
    );
    let face = base.translate(Vec2::new(
        0.0,
        down * theme::BUTTON_PRESS_DROP - hot * theme::LIFT,
    ));
    let painter = ui.painter();
    chamfer_fill(
        painter,
        base.translate(Vec2::new(0.0, theme::SHADOW_STEP)),
        theme::BUTTON_CHAMFER,
        alpha(theme::SHADE, 1.0),
    );
    chamfer_fill(
        painter,
        face,
        theme::BUTTON_CHAMFER,
        mix(theme::DUSK, theme::HAZE, hot),
    );
    bevel(
        painter,
        face,
        theme::BUTTON_CHAMFER,
        mix(theme::STROKE, theme::EMBER_SOFT, hot),
        0.2 + 0.1 * hot,
    );
    let ink = if hot > 0.5 {
        theme::EMBER
    } else {
        theme::CREAM
    };
    draw_icon(painter, face.center(), icon, ink, 1.1);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}
