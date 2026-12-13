//! Many moving figures at once (creatures, later townsfolk): their models at two levels of detail, the per-frame
//! draw into `actor::Frame` with culling, and the health bars and floating numbers over them.
//!
//! - `Crowd`: every model meshed once at start, near and coarse (`Rig::coarse`, a quarter of the faces). A figure
//!   past `LOD_FAR` blocks draws coarse; past `DRAW_FAR` or behind the camera it is not drawn at all.
//! - `draw`: one frame's figures, each with its hit flash (`Frame::figure_tinted`) and a soft shadow when near.
//! - `overlay_ui`: the bars and numbers, drawn with egui at each figure's head projected by the camera.
//!
//! Generic engine code: no game names. Which rig is which, and what the bars say, is the game's.

use crate::actor::{Frame, Model};
use egui::{Align2, Color32, Pos2, Shape, Stroke, Vec2};
use glam::{Mat4, Vec3};
use terrane_core::anim::{Pose, Rig};

/// Figures further than this draw with the coarse model, in blocks. `TERRANE_MOB_LOD=<blocks>` moves it (0 draws
/// every figure coarse, to judge the coarse look up close).
pub const LOD_FAR: f32 = 22.0;

fn lod_far() -> f32 {
    static FAR: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    *FAR.get_or_init(|| {
        std::env::var("TERRANE_MOB_LOD")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(LOD_FAR)
    })
}
/// Figures further than this are not drawn.
pub const DRAW_FAR: f32 = 96.0;
/// Figures further than this cast no shadow.
const SHADOW_FAR: f32 = 40.0;
/// The hit flash's colour and its strongest pull.
const FLASH_RGB: [u8; 3] = [0xE8, 0x3A, 0x48];
const FLASH_MAX: f32 = 0.55;

/// Every model of the crowd, near and far.
pub struct Crowd {
    near: Vec<Model>,
    far: Vec<Model>,
}

impl Crowd {
    /// The near model of figure number `i` (to place things on its joints).
    pub fn model(&self, i: usize) -> Option<&Model> {
        self.near.get(i)
    }

    /// Meshes `rigs` (index = model number) at both levels of detail. Voxels in a `glow` colour draw unshaded.
    pub fn new(rigs: &[Rig], glow: &[[u8; 3]]) -> Crowd {
        Crowd {
            near: rigs.iter().map(|r| Model::new(r, glow)).collect(),
            far: rigs.iter().map(|r| Model::new(&r.coarse(), glow)).collect(),
        }
    }

    pub fn len(&self) -> usize {
        self.near.len()
    }

    pub fn is_empty(&self) -> bool {
        self.near.is_empty()
    }
}

/// One figure to draw this frame.
#[derive(Clone, Copy, Debug)]
pub struct Figure {
    pub model: usize,
    pub pose: Pose,
    pub feet: Vec3,
    /// 0 to 1: the red hit flash.
    pub flash: f32,
    /// Shadow radius, in blocks (about half the body's width).
    pub radius: f32,
}

/// What a frame's draw did, for the frame log.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Drawn {
    pub near: u32,
    pub far: u32,
    pub culled: u32,
}

/// Adds `figures` to `frame`, seen from `eye` looking along `fwd`. `ground` gives the floor under a point for the
/// shadow, or None to skip it.
pub fn draw(
    frame: &mut Frame,
    crowd: &Crowd,
    figures: &[Figure],
    eye: Vec3,
    fwd: Vec3,
    mut ground: impl FnMut(Vec3) -> Option<f32>,
) -> Drawn {
    let mut out = Drawn::default();
    for f in figures {
        let Some(near) = crowd.near.get(f.model) else {
            continue;
        };
        let to = f.feet + Vec3::Y * 0.6 - eye;
        let dist = to.length();
        // Behind the camera (with room for the body) or past the draw distance: skip it.
        if dist > DRAW_FAR || (dist > 2.5 && to.dot(fwd) < -1.5) {
            out.culled += 1;
            continue;
        }
        let model = if dist > lod_far() {
            out.far += 1;
            &crowd.far[f.model]
        } else {
            out.near += 1;
            near
        };
        frame.figure_tinted(
            model,
            &f.pose,
            f.feet,
            FLASH_RGB,
            f.flash.clamp(0.0, 1.0) * FLASH_MAX,
        );
        if dist < SHADOW_FAR && f.radius > 0.0 {
            if let Some(g) = ground(f.feet) {
                let h = (f.feet.y - g).max(0.0);
                frame.blob(
                    Vec3::new(f.feet.x, g, f.feet.z),
                    f.radius * (1.0 - 0.05 * h.min(6.0)),
                    0.42 / (1.0 + 0.4 * h),
                );
            }
        }
    }
    out
}

/// A health bar over a figure.
#[derive(Clone, Debug)]
pub struct Bar {
    /// The point above the head it hangs from.
    pub at: Vec3,
    /// 0 to 1 of the bar full.
    pub fill: f32,
    /// 0 to 1: its fade.
    pub alpha: f32,
    /// The name over the bar, and the value on it ("12/20").
    pub name: String,
    pub value: String,
}

/// A floating number.
#[derive(Clone, Debug)]
pub struct Pop {
    pub at: Vec3,
    pub text: String,
    /// Drawn large and gold.
    pub crit: bool,
    /// 0 to 1 through its rise and fade.
    pub age: f32,
    /// The icon drawn each side of a crit.
    pub icon: Option<&'static crate::menu::sprite::Mono>,
}

/// Where `w` lands on the screen `rect`, or None behind the camera.
fn project(view_proj: Mat4, rect: egui::Rect, w: Vec3) -> Option<(Pos2, f32)> {
    let clip = view_proj * w.extend(1.0);
    if clip.w <= 0.1 {
        return None;
    }
    let ndc = clip.truncate() / clip.w;
    if ndc.x.abs() > 1.2 || ndc.y.abs() > 1.2 {
        return None;
    }
    Some((
        Pos2::new(
            rect.left() + (ndc.x * 0.5 + 0.5) * rect.width(),
            rect.top() + (0.5 - ndc.y * 0.5) * rect.height(),
        ),
        clip.w,
    ))
}

fn rgba(c: [u8; 3], a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c[0], c[1], c[2], (a.clamp(0.0, 1.0) * 255.0) as u8)
}

fn chamfer(min: Pos2, max: Pos2, cut: f32) -> Vec<Pos2> {
    terrane_core::chamfer::chamfer_corners([min.x, min.y], [max.x, max.y], cut)
        .iter()
        .map(|p| Pos2::new(p[0], p[1]))
        .collect()
}

/// The bar's colours: glass behind, the red fill with a lighter top row, a cream rim, blue-purple shade.
const GLASS: [u8; 3] = [0x22, 0x1E, 0x38];
const FILL: [u8; 3] = [0xC8, 0x3C, 0x4C];
const FILL_TOP: [u8; 3] = [0xE8, 0x66, 0x6E];
const RIM: [u8; 3] = [0xF2, 0xE6, 0xD0];
const SHADE: [u8; 3] = [0x16, 0x1A, 0x2C];
const GOLD: [u8; 3] = [0xF7, 0xC0, 0x4A];
const WHITE: [u8; 3] = [0xF6, 0xF0, 0xE6];

/// Draws `bars` and `pops` over the world in the HUD's egui pass. `view_proj` is the camera of the frame drawn.
pub fn overlay_ui(ctx: &egui::Context, view_proj: Mat4, bars: &[Bar], pops: &[Pop]) {
    if bars.is_empty() && pops.is_empty() {
        return;
    }
    use crate::menu::look::{display_font, number_font};
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Background,
        egui::Id::unique("crowd-overlay"),
    ));
    let rect = ctx.content_rect();
    for b in bars {
        let Some((p, depth)) = project(view_proj, rect, b.at) else {
            continue;
        };
        // A bar shrinks a little with distance, but stays readable.
        let k = (10.0 / depth.max(1.0)).clamp(0.55, 1.0);
        let (w, h) = (92.0 * k, 10.0 * k);
        let a = b.alpha;
        let min = Pos2::new(p.x - w / 2.0, p.y - h);
        let max = Pos2::new(p.x + w / 2.0, p.y);
        let cut = 3.0 * k;
        painter.add(Shape::convex_polygon(
            chamfer(min + Vec2::new(1.5, 1.5), max + Vec2::new(1.5, 1.5), cut),
            rgba(SHADE, a * 0.55),
            Stroke::NONE,
        ));
        painter.add(Shape::convex_polygon(
            chamfer(min, max, cut),
            rgba(GLASS, a * 0.82),
            Stroke::new(1.0, rgba(RIM, a * 0.7)),
        ));
        let inset = 2.0 * k;
        let fill_w = (w - 2.0 * inset) * b.fill.clamp(0.0, 1.0);
        if fill_w > 0.5 {
            let fmin = Pos2::new(min.x + inset, min.y + inset);
            let fmax = Pos2::new(min.x + inset + fill_w, max.y - inset);
            painter.rect_filled(egui::Rect::from_min_max(fmin, fmax), 0.0, rgba(FILL, a));
            let top =
                egui::Rect::from_min_max(fmin, Pos2::new(fmax.x, fmin.y + (1.5 * k).max(1.0)));
            painter.rect_filled(top, 0.0, rgba(FILL_TOP, a));
        }
        let nsize = (12.0 * k).round().max(8.0);
        painter.text(
            Pos2::new(p.x, min.y - 2.0 * k) + Vec2::new(1.0, 1.0),
            Align2::CENTER_BOTTOM,
            &b.name,
            display_font(nsize),
            rgba(SHADE, a * 0.8),
        );
        painter.text(
            Pos2::new(p.x, min.y - 2.0 * k),
            Align2::CENTER_BOTTOM,
            &b.name,
            display_font(nsize),
            rgba(RIM, a),
        );
        painter.text(
            Pos2::new(p.x, p.y + 2.0 * k),
            Align2::CENTER_TOP,
            &b.value,
            number_font((10.0 * k).round().max(8.0)),
            rgba(WHITE, a * 0.9),
        );
    }
    // The numbers sit on the foreground layer, over the HUD, so a hit near the top of the screen is never hidden.
    let top = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::unique("crowd-numbers"),
    ));
    for pop in pops {
        let Some((p, depth)) = project(view_proj, rect, pop.at) else {
            continue;
        };
        // The side the arc leans to comes from where the hit landed, so quick hits fan out rather than stack.
        let seed = pop.at.x.to_bits() ^ pop.at.z.to_bits().rotate_left(7);
        crate::damage_num::paint(
            &top,
            p,
            rect.height(),
            &crate::damage_num::Number {
                text: &pop.text,
                kind: if pop.crit {
                    crate::damage_num::Kind::Crit
                } else {
                    crate::damage_num::Kind::Hit
                },
                age: pop.age,
                seed,
                life: POPUP_SECONDS,
                far: depth > 28.0,
                icon: pop.icon,
            },
        );
    }
}

/// How long a floating number lives, in seconds (the game's `POPUP_TIME`), for the shimmer's clock.
const POPUP_SECONDS: f32 = 1.2;

#[cfg(test)]
mod tests {
    use super::*;
    use terrane_core::anim::{Cell, Part, HIPS, JOINTS};

    fn block_rig(n: i16) -> Rig {
        let mut cells = Vec::new();
        for x in 0..n {
            for y in 0..n {
                for z in 0..n {
                    cells.push(Cell {
                        p: [x - n / 2, y, z - n / 2],
                        rgb: [200, 180, 160],
                    });
                }
            }
        }
        Rig {
            parts: vec![Part { joint: HIPS, cells }],
            pivots: [[0.0, 4.0, 0.0]; JOINTS],
            scale: 0.1,
        }
    }

    #[test]
    fn far_figures_draw_coarse_and_hidden_ones_not_at_all() {
        let crowd = Crowd::new(&[block_rig(8)], &[]);
        let fig = |z: f32| Figure {
            model: 0,
            pose: Pose::default(),
            feet: Vec3::new(0.0, 0.0, z),
            flash: 0.0,
            radius: 0.4,
        };
        let mut f = Frame::default();
        let d = draw(&mut f, &crowd, &[fig(-5.0)], Vec3::Y, Vec3::NEG_Z, |_| None);
        assert_eq!(d.near, 1);
        let near_verts = f.world.len();
        f.clear();
        let d = draw(&mut f, &crowd, &[fig(-40.0)], Vec3::Y, Vec3::NEG_Z, |_| {
            None
        });
        assert_eq!(d.far, 1);
        assert!(f.world.len() * 3 < near_verts, "coarse is cheaper");
        f.clear();
        let d = draw(
            &mut f,
            &crowd,
            &[fig(10.0), fig(-200.0)],
            Vec3::Y,
            Vec3::NEG_Z,
            |_| None,
        );
        assert_eq!(d.culled, 2);
        assert!(f.world.is_empty());
    }

    #[test]
    fn a_flash_turns_the_figure_red() {
        let crowd = Crowd::new(&[block_rig(4)], &[]);
        let mut f = Frame::default();
        let fig = Figure {
            model: 0,
            pose: Pose::default(),
            feet: Vec3::new(0.0, 0.0, -4.0),
            flash: 1.0,
            radius: 0.4,
        };
        draw(&mut f, &crowd, &[fig], Vec3::Y, Vec3::NEG_Z, |_| None);
        assert!(f.world.iter().all(|v| v.rgba[0] > v.rgba[2]));
    }
}
