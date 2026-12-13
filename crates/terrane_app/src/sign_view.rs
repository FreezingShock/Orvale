//! Signs on screen: the writing on the boards, and the box the keyboard types into.
//!
//! The words are laid out as a flat card (a 2 : 1 canvas, four lines) with the display face, then each vertex of the
//! text is carried through the camera onto the board's writing field, so the letters sit on the wood, turn with the
//! view and shrink with distance. It is the HUD's egui pass, drawn over the world (like the creature bars), so a sign
//! behind a wall is left out by the caller (`App::sign_overlay`).

use crate::menu::look::{body_font, display_font};
use egui::{epaint::Vertex, Align2, Color32, Mesh, Pos2, Shape, Stroke, TextureId, Vec2};
use glam::{Mat4, Vec3};

/// One sign to draw: the corners of its writing field in the world (top left, top right, bottom right, bottom left,
/// as seen from the front), its four lines, the ink and how much of it shows.
#[derive(Clone, Debug)]
pub struct SignDraw {
    pub corners: [Vec3; 4],
    pub lines: [String; 4],
    pub ink: [u8; 3],
    pub alpha: f32,
}

/// The ink for a board: deep plum on a pale field (birch, blossom, bamboo), cream on the rest: the lit boards read darker than their palette, so only the palest stay on dark ink. Never black (blue-purple shade).
pub fn ink_for(field: [u8; 3]) -> [u8; 3] {
    let lum =
        0.299 * f32::from(field[0]) + 0.587 * f32::from(field[1]) + 0.114 * f32::from(field[2]);
    if lum > 200.0 {
        [0x2B, 0x20, 0x40]
    } else {
        [0xF4, 0xE8, 0xD2]
    }
}

fn ink_is_dark(ink: [u8; 3]) -> bool {
    ink[0] < 0x80
}

/// The canvas the four lines are set on, in points. 12 by 6 voxels of board is 2 : 1.
const CANVAS: Vec2 = Vec2::new(300.0, 150.0);
const LINE_H: f32 = CANVAS.y / 4.0;
const FONT: f32 = 27.0;

fn project(view_proj: Mat4, rect: egui::Rect, w: Vec3) -> Option<Pos2> {
    let clip = view_proj * w.extend(1.0);
    if clip.w <= 0.05 {
        return None;
    }
    let ndc = clip.truncate() / clip.w;
    Some(Pos2::new(
        rect.left() + (ndc.x * 0.5 + 0.5) * rect.width(),
        rect.top() + (0.5 - ndc.y * 0.5) * rect.height(),
    ))
}

/// Draws the writing on every sign in `signs`.
pub fn world_ui(ctx: &egui::Context, view_proj: Mat4, signs: &[SignDraw]) {
    if signs.is_empty() {
        return;
    }
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Background,
        egui::Id::unique("sign-writing"),
    ));
    let rect = ctx.content_rect();
    let atlas = ctx.fonts(|f| f.font_image_resolution());
    let uv_scale = Vec2::new(1.0 / atlas[0] as f32, 1.0 / atlas[1] as f32);
    for sign in signs {
        let [tl, tr, _, bl] = sign.corners;
        // A corner behind the camera drops the sign: it is at the edge of the view or too close to read.
        if sign
            .corners
            .iter()
            .any(|&c| project(view_proj, rect, c).is_none())
        {
            continue;
        }
        let color =
            Color32::from_rgb(sign.ink[0], sign.ink[1], sign.ink[2]).gamma_multiply(sign.alpha);
        // A shadow under the writing in the other ink: the light board is bright in sun and dark in shade, so one ink
        // alone is lost in one of them (cream on oak at noon, plum on oak at dusk).
        let shadow_ink = if ink_is_dark(sign.ink) {
            [0xF4, 0xE8, 0xD2]
        } else {
            [0x2B, 0x20, 0x40]
        };
        let shadow = Color32::from_rgb(shadow_ink[0], shadow_ink[1], shadow_ink[2])
            .gamma_multiply(sign.alpha * 0.8);
        let mut mesh = Mesh::with_texture(TextureId::default());
        let mut shade_mesh = Mesh::with_texture(TextureId::default());
        for (i, line) in sign.lines.iter().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            let galley = painter.layout_no_wrap(line.clone(), display_font(FONT), color);
            let size = galley.size();
            let k = ((CANVAS.x - 6.0) / size.x.max(1.0)).min(1.0);
            let origin = Vec2::new(
                (CANVAS.x - size.x * k) / 2.0,
                i as f32 * LINE_H + (LINE_H - size.y * k) / 2.0,
            );
            for row in &galley.rows {
                // The shadow first (one canvas point right and down), then the writing over it.
                for (target, shift, tint) in [
                    (&mut shade_mesh, Vec2::splat(1.5), Some(shadow)),
                    (&mut mesh, Vec2::ZERO, None),
                ] {
                    let base = target.vertices.len() as u32;
                    for v in &row.visuals.mesh.vertices {
                        let local = origin + (row.pos.to_vec2() + v.pos.to_vec2()) * k + shift;
                        let (s, t) = (local.x / CANVAS.x, local.y / CANVAS.y);
                        let world = tl + (tr - tl) * s + (bl - tl) * t;
                        let Some(pos) = project(view_proj, rect, world) else {
                            continue;
                        };
                        target.vertices.push(Vertex {
                            pos,
                            uv: (v.uv.to_vec2() * uv_scale).to_pos2(),
                            color: tint.unwrap_or(v.color),
                        });
                    }
                    // A dropped vertex would shift the indices; corners were checked above, so all of them land.
                    if target.vertices.len() as u32 - base == row.visuals.mesh.vertices.len() as u32
                    {
                        target
                            .indices
                            .extend(row.visuals.mesh.indices.iter().map(|i| i + base));
                    } else {
                        target.vertices.truncate(base as usize);
                    }
                }
            }
        }
        if !mesh.is_empty() {
            painter.add(Shape::mesh(shade_mesh));
            painter.add(Shape::mesh(mesh));
        }
    }
}

/// One pixel picture painted on a face in the world (a glyph on a cloth): the corners of its square (top left, top
/// right, bottom right, bottom left, as seen from the front), its rows (`X` set, anything else clear, all the same
/// width), its colour and how much of it shows.
#[derive(Clone, Debug)]
pub struct DecalDraw {
    pub corners: [Vec3; 4],
    pub rows: &'static [&'static str],
    pub rgb: [u8; 3],
    pub alpha: f32,
}

/// Paints every decal in `decals`: each run of set pixels in a row is one quad carried through the camera, with a
/// hard shadow one pixel right and down in the blue-purple shade, as the menus draw glyphs.
pub fn decals_ui(ctx: &egui::Context, view_proj: Mat4, decals: &[DecalDraw]) {
    if decals.is_empty() {
        return;
    }
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Background,
        egui::Id::unique("world-decals"),
    ));
    let rect = ctx.content_rect();
    let uv = egui::epaint::WHITE_UV;
    for d in decals {
        if d.corners
            .iter()
            .any(|&c| project(view_proj, rect, c).is_none())
        {
            continue;
        }
        let rows = d.rows.len().max(1) as f32;
        let cols = d.rows.first().map_or(1, |r| r.len()).max(1) as f32;
        let [tl, tr, _, bl] = d.corners;
        let at = |s: f32, t: f32| tl + (tr - tl) * (s / cols) + (bl - tl) * (t / rows);
        let ink = Color32::from_rgb(d.rgb[0], d.rgb[1], d.rgb[2]).gamma_multiply(d.alpha);
        let shade = Color32::from_rgb(0x2B, 0x20, 0x40).gamma_multiply(d.alpha * 0.75);
        let mut mesh = Mesh::with_texture(TextureId::default());
        for (shift, color) in [(0.6f32, shade), (0.0, ink)] {
            for (y, row) in d.rows.iter().enumerate() {
                let bytes = row.as_bytes();
                let mut x = 0;
                while x < bytes.len() {
                    if bytes[x] != b'X' {
                        x += 1;
                        continue;
                    }
                    let start = x;
                    while x < bytes.len() && bytes[x] == b'X' {
                        x += 1;
                    }
                    let (s0, s1) = (start as f32 + shift, x as f32 + shift);
                    let (t0, t1) = (y as f32 + shift, y as f32 + 1.0 + shift);
                    let quad = [at(s0, t0), at(s1, t0), at(s1, t1), at(s0, t1)]
                        .map(|w| project(view_proj, rect, w));
                    if quad.iter().any(Option::is_none) {
                        continue;
                    }
                    let base = mesh.vertices.len() as u32;
                    for p in quad.into_iter().flatten() {
                        mesh.vertices.push(Vertex { pos: p, uv, color });
                    }
                    mesh.indices
                        .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
                }
            }
        }
        if !mesh.is_empty() {
            painter.add(Shape::mesh(mesh));
        }
    }
}

const GLASS: Color32 = Color32::from_rgb(0x22, 0x1E, 0x38);
const RIM: Color32 = Color32::from_rgb(0xF2, 0xE6, 0xD0);
const GOLD: Color32 = Color32::from_rgb(0xF7, 0xC0, 0x4A);
const SHADE: Color32 = Color32::from_rgb(0x16, 0x1A, 0x2C);
const MUTED: Color32 = Color32::from_rgb(0xA9, 0xA2, 0xC4);

fn chamfer(min: Pos2, max: Pos2, cut: f32) -> Vec<Pos2> {
    terrane_core::chamfer::chamfer_corners([min.x, min.y], [max.x, max.y], cut)
        .iter()
        .map(|p| Pos2::new(p[0], p[1]))
        .collect()
}

/// The box that takes the typing: a glass plate low on the screen with the four lines, the caret on the live one, and
/// the keys. `max_chars` is the line length shown beside each line; `t` is seconds, for the caret's blink.
pub fn editor_ui(ctx: &egui::Context, lines: &[String; 4], line: usize, max_chars: usize, t: f32) {
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::unique("sign-editor"),
    ));
    let screen = ctx.content_rect();
    let (w, h) = (330.0, 214.0);
    let min = Pos2::new(screen.center().x - w / 2.0, screen.bottom() - h - 96.0);
    let max = min + Vec2::new(w, h);
    painter.add(Shape::convex_polygon(
        chamfer(min + Vec2::splat(3.0), max + Vec2::splat(3.0), 6.0),
        SHADE.gamma_multiply(0.55),
        Stroke::NONE,
    ));
    painter.add(Shape::convex_polygon(
        chamfer(min, max, 6.0),
        GLASS.gamma_multiply(0.92),
        Stroke::new(1.0, RIM.gamma_multiply(0.7)),
    ));
    painter.text(
        Pos2::new(screen.center().x, min.y + 12.0),
        Align2::CENTER_TOP,
        "Sign",
        display_font(17.0),
        RIM,
    );
    for (i, text) in lines.iter().enumerate() {
        let row = egui::Rect::from_min_size(
            Pos2::new(min.x + 18.0, min.y + 42.0 + i as f32 * 32.0),
            Vec2::new(w - 36.0, 28.0),
        );
        let live = i == line;
        painter.rect_filled(
            row,
            2.0,
            SHADE.gamma_multiply(if live { 0.9 } else { 0.55 }),
        );
        painter.rect_stroke(
            row,
            2.0,
            Stroke::new(1.0, if live { GOLD } else { RIM.gamma_multiply(0.25) }),
            egui::StrokeKind::Inside,
        );
        let at = Pos2::new(row.left() + 9.0, row.center().y);
        let galley = painter.text(at, Align2::LEFT_CENTER, text, display_font(17.0), RIM);
        if live && (t * 1.8).fract() < 0.6 {
            let x = galley.right() + 1.5;
            painter.line_segment(
                [
                    Pos2::new(x, row.top() + 6.0),
                    Pos2::new(x, row.bottom() - 6.0),
                ],
                Stroke::new(1.5, GOLD),
            );
        }
        painter.text(
            Pos2::new(row.right() - 8.0, row.center().y),
            Align2::RIGHT_CENTER,
            format!("{}/{}", text.chars().count(), max_chars),
            body_font(11.0),
            MUTED,
        );
    }
    painter.text(
        Pos2::new(screen.center().x, max.y - 12.0),
        Align2::CENTER_BOTTOM,
        "Enter next line  ·  Up / Down move  ·  Esc done",
        body_font(12.0),
        MUTED,
    );
}
