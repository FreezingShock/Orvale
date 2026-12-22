//! Signs on screen: the writing on the boards, and the box the keyboard types into.
//!
//! The words are laid out as a flat card (a 2 : 1 canvas, four lines) with the display face, then each vertex of the
//! text is carried through the camera onto the board's writing field, so the letters sit on the wood, turn with the
//! view and shrink with distance. It is the HUD's egui pass, drawn over the world (like the creature bars), so a sign
//! behind a wall is left out by the caller (`App::sign_overlay`).

use crate::menu::liquid;
use crate::menu::look::{body_font, display_font};
use egui::{
    epaint::Vertex, Align2, Color32, FontFamily, FontId, Mesh, Pos2, Rect, Shape, Stroke,
    TextureId, Vec2,
};
use glam::{Mat4, Vec3};
use terrane_ui::glass::Panel;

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
const FONT: f32 = 28.0;

/// The UI's bold text face (Spectral Bold): heavier strokes than the display face, which thins out and blur on a wood board.
fn board_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}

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
            .gamma_multiply(sign.alpha);
        let mut mesh = Mesh::with_texture(TextureId::default());
        let mut shade_mesh = Mesh::with_texture(TextureId::default());
        for (i, line) in sign.lines.iter().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            let galley = painter.layout_no_wrap(line.clone(), board_font(FONT), color);
            let size = galley.size();
            let k = ((CANVAS.x - 6.0) / size.x.max(1.0)).min(1.0);
            let origin = Vec2::new(
                (CANVAS.x - size.x * k) / 2.0,
                i as f32 * LINE_H + (LINE_H - size.y * k) / 2.0,
            );
            for row in &galley.rows {
                // An outline in the other ink (eight copies round the letter) and a drop shadow, then the writing over
                // them: the outline keeps the letters apart from the grain in sun and in shade.
                const R: f32 = 1.4;
                const OUTLINE: [Vec2; 9] = [
                    Vec2::new(R, 0.0),
                    Vec2::new(-R, 0.0),
                    Vec2::new(0.0, R),
                    Vec2::new(0.0, -R),
                    Vec2::new(R * 0.7, R * 0.7),
                    Vec2::new(-R * 0.7, R * 0.7),
                    Vec2::new(R * 0.7, -R * 0.7),
                    Vec2::new(-R * 0.7, -R * 0.7),
                    Vec2::new(0.8, 2.6),
                ];
                let passes = OUTLINE
                    .iter()
                    .map(|&d| (false, d, Some(shadow)))
                    .chain(std::iter::once((true, Vec2::ZERO, None)));
                for (front, shift, tint) in passes {
                    let target = if front { &mut mesh } else { &mut shade_mesh };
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
/// width), its colour and how much of it shows (unused by `decal_boxes`, which draws it whole).
#[derive(Clone, Debug)]
pub struct DecalDraw {
    pub corners: [Vec3; 4],
    pub rows: &'static [&'static str],
    pub rgb: [u8; 3],
    pub alpha: f32,
    /// How far the pixels stand out of the face, in blocks (`0` is not allowed; a glyph cube is one voxel).
    pub depth: f32,
}

/// Puts a decal into the world as raised cubes: one box per run of set pixels, `depth` deep out of the face. Each
/// box has five visible faces (its back is against the surface and is not sent), so the depth buffer hides it behind
/// whatever stands in front, as it hides the surface it stands on. The face must be axis-aligned.
pub fn decal_boxes(frame: &mut crate::actor::Frame, d: &DecalDraw) {
    let rows = d.rows.len().max(1) as f32;
    let cols = d.rows.first().map_or(1, |r| r.len()).max(1) as f32;
    let [tl, tr, _, bl] = d.corners;
    // Out of the face, toward the viewer in front of it.
    let out = -(tr - tl).cross(bl - tl).normalize_or_zero();
    let face = if out.x.abs() > out.z.abs() {
        if out.x > 0.0 {
            0
        } else {
            1
        }
    } else if out.z > 0.0 {
        4
    } else {
        5
    };
    let at = |s: f32, t: f32| tl + (tr - tl) * (s / cols) + (bl - tl) * (t / rows);
    let mut boxes = Vec::new();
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
            let a = at(start as f32, y as f32);
            let b = at(x as f32, y as f32 + 1.0) + out * d.depth;
            boxes.push(crate::icon_bake::Bx {
                min: a.min(b).to_array(),
                max: a.max(b).to_array(),
                rgb: d.rgb,
                glow: false,
            });
        }
    }
    // Every face but the one against the surface (its opposite, `face ^ 1`): the sides of a cube stand in view.
    let mask = 0b11_1111u8 & !(1u8 << (face ^ 1));
    let faces = vec![mask; boxes.len()];
    frame.boxes_faces(
        crate::actor::Layer::World,
        Mat4::IDENTITY,
        &boxes,
        Some(&faces),
        255,
    );
}

const GLASS: Color32 = Color32::from_rgb(0x22, 0x1E, 0x38);
const RIM: Color32 = Color32::from_rgb(0xF2, 0xE6, 0xD0);
const GOLD: Color32 = Color32::from_rgb(0xF7, 0xC0, 0x4A);
const GOLD_TEXT: Color32 = Color32::from_rgb(0xF3, 0xD9, 0x9A);
const SHADE: Color32 = Color32::from_rgb(0x16, 0x1A, 0x2C);
const MUTED: Color32 = Color32::from_rgb(0xA9, 0xA2, 0xC4);

/// A key cap in the HUD's style: a dark plate, a lit rim and a darker base, the label in the pixel font. Returns
/// its width; `left_top` is its top left corner.
/// The key caps' face: the menus' bold text face, not the pixel font.
fn cap_font() -> FontId {
    FontId::new(13.0, FontFamily::Name("bold".into()))
}

fn keycap(p: &egui::Painter, left_top: Pos2, text: &str) -> f32 {
    let font = cap_font();
    let w = p
        .layout_no_wrap(text.to_string(), font.clone(), Color32::WHITE)
        .size()
        .x
        + 12.0;
    let r = Rect::from_min_size(left_top, Vec2::new(w, 22.0));
    let edge: [u8; 3] = [0xF2, 0xE6, 0xD0];
    let mix = |t: f32, k: u8| {
        Color32::from_rgb(
            (f32::from(edge[0]) * (1.0 - t) + f32::from(k) * t) as u8,
            (f32::from(edge[1]) * (1.0 - t) + f32::from(k) * t) as u8,
            (f32::from(edge[2]) * (1.0 - t) + f32::from(k) * t) as u8,
        )
    };
    p.rect_filled(r, 3.0, mix(0.82, 18));
    p.rect_stroke(
        r,
        3.0,
        Stroke::new(1.0, mix(0.4, 18)),
        egui::StrokeKind::Inside,
    );
    p.line_segment(
        [
            Pos2::new(r.left() + 2.0, r.bottom() - 1.5),
            Pos2::new(r.right() - 2.0, r.bottom() - 1.5),
        ],
        Stroke::new(2.0, mix(0.8, 0)),
    );
    p.text(r.center(), Align2::CENTER_CENTER, text, font, RIM);
    w
}

/// The box that takes the typing: a glass modal in the middle of the screen over a blurred world, four centred line
/// fields with the caret on the live one, and the keys. `t` is seconds, for the caret's blink. Returns the glass
/// panels to draw behind the text (none when `glass` is false: the plate is painted solid instead).
pub fn editor_ui(
    ctx: &egui::Context,
    lines: &[String; 4],
    line: usize,
    title: &str,
    t: f32,
    glass: bool,
) -> Vec<Panel> {
    liquid::begin(ctx, glass);
    liquid::clear_layer(ctx);
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::unique("sign-editor"),
    ));
    let screen = ctx.content_rect();
    let (w, h) = (480.0, 332.0);
    let sheet = Rect::from_center_size(screen.center(), Vec2::new(w, h));
    if glass {
        liquid::scrim(ctx, liquid::DIM_TOP, liquid::DIM_BOTTOM);
        liquid::sheet(ctx, sheet);
        painter.extend(crate::menu::look::trim_shapes(ctx, sheet));
    } else {
        painter.rect_filled(screen, 0.0, SHADE.gamma_multiply(0.55));
        painter.rect_filled(sheet, liquid::PANEL_RADIUS, GLASS.gamma_multiply(0.95));
        painter.rect_stroke(
            sheet,
            liquid::PANEL_RADIUS,
            Stroke::new(1.0, RIM.gamma_multiply(0.5)),
            egui::StrokeKind::Inside,
        );
    }
    let cx = sheet.center().x;
    painter.text(
        Pos2::new(cx, sheet.top() + 30.0),
        Align2::CENTER_CENTER,
        title,
        display_font(22.0),
        RIM,
    );
    painter.line_segment(
        [
            Pos2::new(cx - 28.0, sheet.top() + 52.0),
            Pos2::new(cx + 28.0, sheet.top() + 52.0),
        ],
        Stroke::new(1.5, Color32::from_rgb(0xF0, 0x8A, 0x3C)),
    );
    for (i, text) in lines.iter().enumerate() {
        let row = Rect::from_min_size(
            Pos2::new(sheet.left() + 40.0, sheet.top() + 78.0 + i as f32 * 44.0),
            Vec2::new(w - 80.0, 36.0),
        );
        let live = i == line;
        // The underline grows from a short stub to the full width as the line is picked, and back.
        let open = ctx.animate_bool_with_time(egui::Id::new(("sign-line", i)), live, 0.18);
        let open = open * open * (3.0 - 2.0 * open);
        let half = (row.width() * 0.5) * (0.2 + 0.2 * open);
        let y = row.bottom() - 2.0;
        painter.line_segment(
            [
                Pos2::new(row.center().x - half, y),
                Pos2::new(row.center().x + half, y),
            ],
            Stroke::new(1.0 + open, GOLD.gamma_multiply(0.35 + 0.65 * open)),
        );
        let font = body_font(20.0);
        let galley = painter.layout_no_wrap(text.clone(), font, GOLD_TEXT);
        let size = galley.size();
        let at = Pos2::new(
            row.center().x - size.x / 2.0,
            row.center().y - size.y / 2.0 - 2.0,
        );
        painter.galley(at, galley, GOLD_TEXT);
        if live && (t * 1.8).fract() < 0.6 {
            let x = row.center().x + size.x / 2.0 + 2.0;
            painter.line_segment(
                [
                    Pos2::new(x, row.top() + 5.0),
                    Pos2::new(x, row.bottom() - 8.0),
                ],
                Stroke::new(1.5, GOLD),
            );
        }
    }
    // The hints: a key cap, then what it does, in a row centred on the plate.
    let hints = [
        ("ENTER", "Next line"),
        ("UP", "Up"),
        ("DOWN", "Down"),
        ("ESC", "Done"),
    ];
    let label = body_font(14.0);
    let mut total = 0.0;
    let mut parts = Vec::new();
    for (key, what) in hints {
        let cap = painter
            .layout_no_wrap(key.to_string(), cap_font(), Color32::WHITE)
            .size()
            .x
            + 12.0;
        let wl = painter
            .layout_no_wrap(what.to_string(), label.clone(), MUTED)
            .size()
            .x;
        parts.push((key, what, cap, wl));
        total += cap + 7.0 + wl + 22.0;
    }
    total -= 22.0;
    let mut x = cx - total / 2.0;
    let y = sheet.bottom() - 50.0;
    for (key, what, cap, wl) in parts {
        keycap(&painter, Pos2::new(x, y), key);
        painter.text(
            Pos2::new(x + cap + 7.0, y + 12.0),
            Align2::LEFT_CENTER,
            what,
            label.clone(),
            MUTED,
        );
        x += cap + 7.0 + wl + 22.0;
    }
    liquid::end(ctx)
}
