//! The code-drawn icons. Each one is drawn with lines, polygons and circles in the caller's colour, so the title buttons,
//! the icon-only buttons and the pause screen share one set of shapes.
use super::look::{alpha, bevel, chamfer_fill, mix};
use super::widgets::{self, State, Tone};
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
    /// A die showing five: a random seed.
    Dice,
    /// A five-point star outline: favourite a world.
    Star,
    /// A plus: a new world.
    Plus,
    /// A planet with a ring and a horizon line: a world.
    World,
    /// A left arrow: back.
    Back,
}

/// A five-point star centred on `at`, `r` from the middle to a tip. `fill` 0 draws the outline only, 1 fills it; in
/// between the fill grows from the middle, so a favourite star can be animated.
pub fn star(painter: &egui::Painter, at: Pos2, r: f32, fill: f32, ink: theme::Rgb) {
    let c = Color32::from_rgb(ink[0], ink[1], ink[2]);
    let pts = |k: f32| -> Vec<Pos2> {
        (0..10)
            .map(|i| {
                let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
                let d = if i % 2 == 0 { r } else { r * 0.45 } * k;
                Pos2::new(at.x + a.cos() * d, at.y + a.sin() * d)
            })
            .collect()
    };
    if fill > 0.0 {
        painter.add(egui::Shape::convex_polygon(pts(fill), c, Stroke::NONE));
    }
    painter.add(egui::Shape::closed_line(pts(1.0), Stroke::new(1.6, c)));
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
        Icon::Dice => {
            let stroke = Stroke::new(1.7 * scale, c);
            let die = egui::Rect::from_center_size(Pos2::new(x, y), egui::vec2(s(17.0), s(17.0)));
            painter.rect_stroke(die, s(3.5), stroke, egui::StrokeKind::Inside);
            for (dx, dy) in [
                (-4.5, -4.5),
                (4.5, -4.5),
                (0.0, 0.0),
                (-4.5, 4.5),
                (4.5, 4.5),
            ] {
                painter.circle_filled(Pos2::new(x + s(dx), y + s(dy)), s(1.5), c);
            }
        }
        Icon::Star => star(painter, at, s(9.5), 0.0, ink),
        Icon::Plus => {
            let r = s(7.5);
            let stroke = Stroke::new(2.2 * scale, c);
            painter.line_segment([Pos2::new(x - r, y), Pos2::new(x + r, y)], stroke);
            painter.line_segment([Pos2::new(x, y - r), Pos2::new(x, y + r)], stroke);
        }
        Icon::World => {
            let stroke = Stroke::new(1.7 * scale, c);
            painter.circle_stroke(Pos2::new(x, y), s(8.0), stroke);
            // A horizon curve and a meridian, so it reads as a globe and not a ring.
            painter.line_segment([Pos2::new(x - s(8.0), y), Pos2::new(x + s(8.0), y)], stroke);
            painter.add(egui::Shape::closed_line(
                (0..16)
                    .map(|i| {
                        let a = i as f32 * std::f32::consts::TAU / 16.0;
                        Pos2::new(x + a.cos() * s(3.8), y + a.sin() * s(8.0))
                    })
                    .collect(),
                stroke,
            ));
        }
        Icon::Back => {
            let stroke = Stroke::new(2.0 * scale, c);
            let r = s(7.5);
            painter.line_segment([Pos2::new(x + r, y), Pos2::new(x - r, y)], stroke);
            painter.line_segment(
                [Pos2::new(x - r, y), Pos2::new(x - r * 0.1, y - r * 0.85)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(x - r, y), Pos2::new(x - r * 0.1, y + r * 0.85)],
                stroke,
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

/// A full menu button with `icon` at the left of its face: dark on the gold tone, ember with a hard shadow on stone.
pub fn lead_button(
    ui: &mut egui::Ui,
    label: &str,
    tone: Tone,
    width: f32,
    icon: Icon,
    force: Option<State>,
) -> egui::Response {
    let resp = widgets::button_lead(ui, label, tone, width, true, force, widgets::ICON_LEAD);
    let at = widgets::face_rect(&resp).left_center() + Vec2::new(ICON_X, 0.0);
    if matches!(tone, Tone::Primary) {
        draw_icon(ui.painter(), at, icon, theme::SHADE, 1.0);
    } else {
        draw_icon(ui.painter(), at + Vec2::splat(1.5), icon, theme::SHADE, 1.0);
        draw_icon(ui.painter(), at, icon, theme::EMBER, 1.0);
    }
    resp
}

/// Two `lead_button`s sharing the row: the way back on the left, the way on at the right.
pub fn lead_pair(
    ui: &mut egui::Ui,
    left: (&str, Tone, Icon, Option<State>),
    right: (&str, Tone, Icon, Option<State>),
) -> (bool, bool) {
    let half = (ui.available_width() - theme::SPACE_S) * 0.5;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = theme::SPACE_S;
        let a = lead_button(ui, left.0, left.1, half, left.2, left.3).clicked();
        let b = lead_button(ui, right.0, right.1, half, right.2, right.3).clicked();
        (a, b)
    })
    .inner
}

/// An icon-only button: a square stone face with its icon, no label. It lifts on hover and sinks on press, as the
/// labelled buttons do. Returns the response; `clicked()` says it was pressed.
pub fn icon_button(ui: &mut egui::Ui, icon: Icon) -> egui::Response {
    icon_button_label(ui, icon, None, false)
}

/// The width of an icon button at rest.
pub const ICON_SIDE: f32 = 44.0;

/// An icon button that, on hover, grows to the right to show `label` inside its face, as the launcher's do. The
/// button takes the grown width in the layout, so the buttons to its right are pushed over and glide back when
/// the pointer leaves. Without a label it stays square. `held_open` keeps it grown, for a capture.
pub fn icon_button_label(
    ui: &mut egui::Ui,
    icon: Icon,
    label: Option<&str>,
    held_open: bool,
) -> egui::Response {
    const SIDE: f32 = ICON_SIDE;
    let font = egui::FontId::proportional(theme::SIZE_BODY);
    let label_w = label.map_or(0.0, |l| {
        ui.painter()
            .layout_no_wrap(l.to_owned(), font.clone(), Color32::WHITE)
            .size()
            .x
    });
    // The id comes from the position the button sits at in its row, which does not move with its own growth.
    let id = ui.next_auto_id();
    let open = ui.ctx().animate_bool_with_time_and_easing(
        id.with("open"),
        ui.ctx()
            .data(|d| d.get_temp::<bool>(id.with("over")))
            .unwrap_or(false)
            || held_open,
        0.22,
        egui::emath::easing::cubic_out,
    );
    let extra = if label.is_some() {
        (label_w + 18.0) * open
    } else {
        0.0
    };
    let slot = Vec2::new(SIDE + extra, theme::LIFT + SIDE + theme::SHADOW_STEP);
    let (slot_rect, resp) = ui.allocate_exact_size(slot, Sense::click());
    let over = resp.hovered() || resp.has_focus();
    ui.ctx().data_mut(|d| d.insert_temp(id.with("over"), over));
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
        Vec2::new(SIDE + extra, SIDE),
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
        mix(theme::BRAND_GOLD, theme::BRAND_GOLD_LIGHT, hot),
        0.2 + 0.1 * hot,
    );
    let ink = if hot > 0.5 {
        theme::EMBER
    } else {
        theme::CREAM
    };
    let icon_at = Pos2::new(face.left() + SIDE * 0.5, face.center().y);
    draw_icon(painter, icon_at, icon, ink, 1.1);
    if let Some(label) = label {
        // The label shows inside the face once there is room for it, fading in with the growth.
        let a = ((open - 0.35) / 0.65).clamp(0.0, 1.0);
        if a > 0.0 {
            let clip = painter.with_clip_rect(face.shrink2(Vec2::new(4.0, 0.0)));
            clip.text(
                Pos2::new(face.left() + SIDE - 2.0, face.center().y),
                egui::Align2::LEFT_CENTER,
                label,
                font,
                Color32::from_rgba_unmultiplied(ink[0], ink[1], ink[2], (a * 255.0) as u8),
            );
        }
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        ui.ctx().request_repaint();
    }
    resp
}
