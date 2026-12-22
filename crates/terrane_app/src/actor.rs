//! Moving figures, particles and flat screen shapes, drawn after the world and the water.
//!
//! - `Model`: a rig's parts meshed once (the visible voxel faces), in model units.
//! - `Frame`: this frame's triangles, built on the CPU: every figure's parts moved by its pose, every particle
//!   as a small cube, soft shadows under figures, and screen-space quads for the HUD. With `TERRANE_GPU_SKIN=1`
//!   figures are skinned on the GPU instead (`skin.rs`): meshes go up once, a frame sends joint matrices only.
//! - `Renderer`: one buffer, two pipelines (world shapes with depth, and screen shapes on top).
//!
//! The shader is the world shader with `actor.wgsl` appended, so figures share the sun, the shadows, the
//! fog into the sky and the underwater tint, with no second copy of that code.
//! Generic engine code: no game names. What a figure looks like comes from its `Rig`.
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};
use terrane_core::anim::{Pose, Rig, ARM_L, ARM_R, JOINTS, PARENT};
use terrane_core::fine;

pub use crate::icon_bake::Bx;

/// One vertex: position and kind (0 lit, 1 soft shadow, 2 screen, 3 glowing), normal (or the shadow's uv),
/// and colour with alpha.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, PartialEq)]
pub struct Vert {
    pub pos: [f32; 4],
    pub nrm: [f32; 3],
    pub rgba: [u8; 4],
}

pub const LIT: f32 = 0.0;
pub const SHADOW: f32 = 1.0;
pub const SCREEN: f32 = 2.0;
pub const GLOW: f32 = 3.0;
/// The enchant glint: a see-through shell over a held model, tinted in a colour with a diagonal band sweeping across it.
pub const GLINT: f32 = 3.25;
/// A block's own picture in motion, lit like the prop layer lights it at rest (see `actor.wgsl`).
pub const PROP: f32 = 4.0;

/// Steps of the turn angle a `PROP` kind carries for a side normal (see `prop_kind`); up and down follow them.
const PROP_STEPS: f32 = 1024.0;
/// Codes a face normal takes in a `PROP` kind (1024 turn steps, up, down); the touching sides ride above them.
const PROP_FACES: f32 = PROP_STEPS + 2.0;
/// The kind is `PROP + code / PROP_DEN`: 2^21 is the spacing of f32 between 4 and 8, so every code is exact.
const PROP_DEN: f32 = 2_097_152.0;

/// True for the kind of a block's own picture turning (`PROP` plus the face's normal, `prop_kind`).
pub fn is_prop(kind: f32) -> bool {
    (PROP..PROP + 1.0).contains(&kind)
}

/// The kind of a turning block face whose normal is `n` (unit) in a cell whose sides `sides` touch a solid block (bit 0 +x,
/// 1 -x, 2 +y, 3 -y, 4 +z, 5 -z, as `terrane_props::tag`): `PROP` plus the normal and the sides in steps of 2^-21, so the shader takes
/// the true flat normal of the face (as the standing prop layer does) and not one worked out from screen derivatives,
/// which go wrong along every triangle edge and left dark bands and bright lines on a swinging door.
/// A side normal is its turn about +y in `PROP_STEPS` steps; straight up is `PROP_STEPS`, straight down one more.
pub fn prop_kind(n: Vec3, sides: u8, light: Option<u8>) -> f32 {
    let code = if n.y > 0.5 {
        PROP_STEPS
    } else if n.y < -0.5 {
        PROP_STEPS + 1.0
    } else {
        let a = n.z.atan2(n.x).rem_euclid(std::f32::consts::TAU);
        (a / std::f32::consts::TAU * PROP_STEPS).round() % PROP_STEPS
    };
    // The baked block light of the cell rides above the sides: 0 is not baked, else level + 1 (up to 16).
    let baked = light.map_or(0.0, |l| f32::from(l.min(15)) + 1.0);
    PROP + (code + PROP_FACES * (f32::from(sides & 63) + 64.0 * baked)) / PROP_DEN
}

const NORMALS: [[f32; 3]; 6] = [
    [1.0, 0.0, 0.0],
    [-1.0, 0.0, 0.0],
    [0.0, 1.0, 0.0],
    [0.0, -1.0, 0.0],
    [0.0, 0.0, 1.0],
    [0.0, 0.0, -1.0],
];

/// The visible faces of one part, in model units, and the joint they hang from.
struct PartMesh {
    joint: usize,
    /// Position, face (index into `NORMALS`), colour, and the shading kind (`LIT` or `GLOW`), fixed at build so
    /// the per-frame loop does no glow lookup.
    verts: Vec<(Vec3, u8, [u8; 3], f32)>,
}

/// A rig meshed for drawing.
pub struct Model {
    parts: Vec<PartMesh>,
    pivots: [Vec3; JOINTS],
    scale: f32,
    /// The same faces for GPU skinning, in model units with their joint (built once; see `skin.rs`).
    skin: crate::skin::Mesh,
    /// Each part's voxels as boxes (model units, one per cell), the faces of each that no neighbour covers, and the
    /// joint: the voxel shell the shared outline and glint wrap (`figure_shine`), as a dropped item's rim does.
    shells: Vec<(usize, Vec<crate::icon_bake::Bx>, Vec<u8>)>,
}

impl Model {
    /// Mesh every part of `rig`. Colours listed in `glow` are drawn without shading.
    pub fn new(rig: &Rig, glow: &[[u8; 3]]) -> Model {
        let parts: Vec<PartMesh> = rig
            .parts
            .iter()
            .filter(|p| !p.cells.is_empty())
            .map(|p| {
                // fine::mesh wants cells in a 0..grid box: shift the part there, then shift the faces back.
                let lo = [0, 1, 2].map(|i| p.cells.iter().map(|c| c.p[i]).min().unwrap_or(0));
                let hi = [0, 1, 2].map(|i| p.cells.iter().map(|c| c.p[i]).max().unwrap_or(0));
                let grid = (0..3).map(|i| hi[i] - lo[i] + 1).max().unwrap_or(1).max(1) as u8;
                let voxels: Vec<fine::Voxel> = p
                    .cells
                    .iter()
                    .map(|c| fine::Voxel {
                        x: (c.p[0] - lo[0]) as u8,
                        y: (c.p[1] - lo[1]) as u8,
                        z: (c.p[2] - lo[2]) as u8,
                        rgb: c.rgb,
                    })
                    .collect();
                let g = grid as f32;
                let off = Vec3::new(lo[0] as f32, lo[1] as f32, lo[2] as f32);
                let verts = fine::mesh(&voxels, grid)
                    .into_iter()
                    .map(|v| {
                        let kind = if glow.contains(&v.rgb) { GLOW } else { LIT };
                        (Vec3::from_array(v.pos) * g + off, v.face, v.rgb, kind)
                    })
                    .collect();
                PartMesh {
                    joint: p.joint,
                    verts,
                }
            })
            .collect();
        let skin = crate::skin::Mesh::new(
            parts
                .iter()
                .flat_map(|p: &PartMesh| {
                    p.verts
                        .iter()
                        .map(|&(v, face, rgb, kind)| crate::skin::SkinVert {
                            pos: [v.x, v.y, v.z, kind],
                            nrm: NORMALS[face as usize],
                            rgba: [rgb[0], rgb[1], rgb[2], 255],
                            joint: p.joint as u32,
                        })
                })
                .collect(),
        );
        let shells = rig
            .parts
            .iter()
            .filter(|p| !p.cells.is_empty())
            .map(|p| {
                let boxes: Vec<crate::icon_bake::Bx> = p
                    .cells
                    .iter()
                    .map(|c| {
                        let lo = c.p.map(f32::from);
                        crate::icon_bake::Bx {
                            min: lo,
                            max: lo.map(|v| v + 1.0),
                            rgb: c.rgb,
                            glow: false,
                        }
                    })
                    .collect();
                let open = crate::hud::model::open_faces(&boxes);
                (p.joint, boxes, open)
            })
            .collect();
        Model {
            parts,
            skin,
            shells,
            pivots: rig.pivots.map(Vec3::from_array),
            scale: rig.scale,
        }
    }

    /// The pivot of `joint` in model units.
    pub fn pivot(&self, joint: usize) -> Vec3 {
        self.pivots[joint]
    }

    /// The size of one model unit in blocks.
    pub fn unit(&self) -> f32 {
        self.scale
    }

    #[cfg(test)]
    pub fn triangles(&self) -> usize {
        self.parts.iter().map(|p| p.verts.len() / 3).sum()
    }

    /// The matrix of each joint for `pose`, with the feet at `feet`: model units in, world blocks out.
    pub fn joints(&self, pose: &Pose, feet: Vec3) -> [Mat4; JOINTS] {
        let sq = pose.squash.max(0.2);
        let wide = 1.0 / sq.sqrt();
        let centre = Vec3::new(0.0, 7.0, 0.5);
        let root = Mat4::from_translation(feet + Vec3::Y * pose.lift)
            * Mat4::from_rotation_y(std::f32::consts::FRAC_PI_2 - pose.facing)
            * Mat4::from_scale(Vec3::new(wide, sq, wide) * self.scale * pose.size.max(0.01))
            * Mat4::from_rotation_x(pose.lean)
            * Mat4::from_rotation_z(-pose.bank)
            * Mat4::from_translation(centre)
            * Mat4::from_rotation_x(pose.roll)
            * Mat4::from_translation(-centre);
        let mut out = [Mat4::IDENTITY; JOINTS];
        for j in 0..JOINTS {
            let parent = PARENT[j].map_or(root, |p| out[p]);
            let jt = pose.joints[j];
            let side = match j {
                ARM_L
                | terrane_core::anim::LEG_L
                | terrane_core::anim::FORE_L
                | terrane_core::anim::SHIN_L
                | terrane_core::anim::EAR_L => 1.0,
                ARM_R
                | terrane_core::anim::LEG_R
                | terrane_core::anim::FORE_R
                | terrane_core::anim::SHIN_R
                | terrane_core::anim::EAR_R => -1.0,
                _ => 0.0,
            };
            let r = Mat4::from_rotation_y(jt.twist)
                * Mat4::from_rotation_z(jt.spread * side)
                * Mat4::from_rotation_x(-jt.swing);
            let p = self.pivots[j];
            out[j] = parent
                * Mat4::from_translation(p)
                * r
                * Mat4::from_translation(Vec3::Y * jt.raise - p);
        }
        out
    }
}

/// Particles closer to the eye than this many blocks fade, and closer than `NEAR_CUT` are not drawn.
const NEAR_FADE: f32 = 2.2;
const NEAR_CUT: f32 = 0.7;

/// The particle system is the engine's (`terrane_core::particles`): this file only draws it.
pub use terrane_core::particles::{Particle, Pool as Particles};

/// This frame's triangles.
#[derive(Default)]
pub struct Frame {
    /// The camera's eye this frame, so a held item's outline knows which faces look away from the viewer.
    pub eye: Vec3,
    pub world: Vec<Vert>,
    pub screen: Vec<Vert>,
    /// The first-person hand. It is drawn in its own pass, after the world, with the depth cleared.
    pub hand: Vec<Vert>,
    /// Figures drawn over the finished frame, after the liquid glass, with the depth cleared: the Pack's dwarf, which
    /// sits in a cutout of the blurred glass and must stay sharp (see `Renderer::draw_preview`).
    pub preview: Vec<Vert>,
    /// Figures skinned on the GPU this frame (`TERRANE_GPU_SKIN`); empty when the toggle is off.
    pub skinned: Vec<crate::skin::Draw>,
    /// Instanced boxes (particles) this frame (`TERRANE_GPU_PARTICLES`); empty when the toggle is off.
    pub boxes: Vec<crate::gpu_particles::BoxInst>,
    /// Item drops instanced on the GPU (`TERRANE_GPU_DROPS`); empty when the toggle is off.
    pub drops: Vec<crate::drop_gpu::Draw>,
}

impl Frame {
    pub fn clear(&mut self) {
        self.skinned.clear();
        self.boxes.clear();
        self.drops.clear();
        self.world.clear();
        self.screen.clear();
        self.hand.clear();
        self.preview.clear();
    }

    /// A figure in `pose` with its feet at `feet`.
    pub fn figure(&mut self, model: &Model, pose: &Pose, feet: Vec3) {
        if crate::skin::on() {
            let m = model.joints(pose, feet);
            self.skinned
                .push(crate::skin::Draw::new(&model.skin, &m, [0; 3], 0.0));
            return;
        }
        push_figure(&mut self.world, model, pose, feet);
    }

    /// The shared outline and glint round a figure drawn this frame in `pose` at `feet`: one shell per part, through the
    /// same painters the held enchant look and highlighted props use (`outline` and `glint` follow the Options).
    /// Draw the figure itself first.
    #[allow(clippy::too_many_arguments)]
    pub fn figure_shine(
        &mut self,
        model: &Model,
        pose: &Pose,
        feet: Vec3,
        rgb: [u8; 3],
        outline: bool,
        glint: bool,
        eye: Vec3,
    ) {
        let m = model.joints(pose, feet);
        // The prop highlight's numbers (`fine.wgsl` HL_RIM, HL_GLINT and their per-block parts), so a figure's rim is as
        // thin on screen as a crop's at any distance: the shell grows by a base plus a share of the distance to the eye,
        // and the rim is pushed back along the view ray so it shows only past the silhouette.
        let dist = (feet + Vec3::Y * 0.9).distance(eye).max(1.0);
        let unit = model.unit().max(1e-3);
        let rim = (0.012 + 0.0009 * dist) / unit;
        let glint_grow = (0.006 + 0.0005 * dist) / unit;
        const BACK: f32 = 0.35;
        for (joint, boxes, open) in &model.shells {
            if outline {
                self.hull_faces_far(
                    Layer::World,
                    m[*joint],
                    boxes,
                    Some(open),
                    rim,
                    eye,
                    rgb,
                    215,
                    BACK,
                );
            }
            if glint {
                self.glint_faces(
                    Layer::World,
                    m[*joint],
                    boxes,
                    Some(open),
                    glint_grow,
                    rgb,
                    215,
                    eye,
                );
            }
        }
    }

    /// A figure in `pose` with its feet at `feet`, every colour pulled `amount` (0 to 1) of the way to `tint`: a
    /// creature's hit flash. Glowing colours stay lit.
    pub fn figure_tinted(
        &mut self,
        model: &Model,
        pose: &Pose,
        feet: Vec3,
        tint: [u8; 3],
        amount: f32,
    ) {
        if crate::skin::on() {
            let m = model.joints(pose, feet);
            self.skinned
                .push(crate::skin::Draw::new(&model.skin, &m, tint, amount));
            return;
        }
        let start = self.world.len();
        push_figure(&mut self.world, model, pose, feet);
        let k = amount.clamp(0.0, 1.0);
        if k <= 0.0 {
            return;
        }
        for v in &mut self.world[start..] {
            for i in 0..3 {
                let c = v.rgba[i] as f32;
                v.rgba[i] = (c + (tint[i] as f32 - c) * k).round() as u8;
            }
        }
    }

    /// A figure in `pose` with its feet at `feet`, drawn after the liquid glass rather than in the world.
    pub fn preview_figure(&mut self, model: &Model, pose: &Pose, feet: Vec3) {
        push_figure(&mut self.preview, model, pose, feet);
    }

    /// The parts of `model` that hang from `joint`, placed by `m` (model units in, world blocks out), into the hand
    /// list. Normals go through the inverse transpose, so a matrix with a non-uniform scale still lights each face
    /// the way it faces.
    pub fn view_part(&mut self, model: &Model, joint: usize, m: Mat4) {
        let normal = m.inverse().transpose();
        for part in model.parts.iter().filter(|p| p.joint == joint) {
            for &(p, face, rgb, kind) in &part.verts {
                let w = m.transform_point3(p);
                let n = normal
                    .transform_vector3(Vec3::from_array(NORMALS[face as usize]))
                    .normalize_or_zero();
                self.hand.push(Vert {
                    pos: [w.x, w.y, w.z, kind],
                    nrm: n.to_array(),
                    rgba: [rgb[0], rgb[1], rgb[2], 255],
                });
            }
        }
    }

    /// A soft round shadow of `radius` blocks lying on the ground at `at`, `strength` 0..1.
    pub fn blob(&mut self, at: Vec3, radius: f32, strength: f32) {
        let y = at.y + 0.02;
        let a = (strength.clamp(0.0, 1.0) * 255.0) as u8;
        let c = |dx: f32, dz: f32| Vert {
            pos: [at.x + dx * radius, y, at.z + dz * radius, SHADOW],
            nrm: [dx, dz, 0.0],
            rgba: [40, 34, 72, a],
        };
        let q = [c(-1.0, -1.0), c(1.0, -1.0), c(1.0, 1.0), c(-1.0, 1.0)];
        self.world
            .extend_from_slice(&[q[0], q[2], q[1], q[0], q[3], q[2]]);
    }

    /// A soft round glow of `radius` blocks facing the eye, strongest in the middle and gone at the rim (a firefly's
    /// light). Same fade as the shadow blob, in the light's own colour.
    pub fn halo(&mut self, at: Vec3, eye: Vec3, radius: f32, rgb: [u8; 3], strength: f32) {
        let a = (strength.clamp(0.0, 1.0) * 255.0) as u8;
        if a == 0 {
            return;
        }
        let dist = (eye - at).length();
        let to = (eye - at).normalize_or_zero();
        if to == Vec3::ZERO {
            return;
        }
        // Cap the size on screen: the glow grows with nearness, so past a point it only widens by a little, and it
        // fades out when the light is right at the eye (otherwise a near firefly is a big yellow blob).
        let radius = radius.min(0.04 * dist + 0.08);
        let a = (a as f32 * (dist / 2.0).clamp(0.0, 1.0)) as u8;
        if a == 0 {
            return;
        }
        let side = if to.y.abs() < 0.95 { Vec3::Y } else { Vec3::X };
        let right = to.cross(side).normalize();
        let up = right.cross(to);
        let c = |dx: f32, dy: f32| {
            let w = at + (right * dx + up * dy) * radius;
            Vert {
                pos: [w.x, w.y, w.z, SHADOW],
                nrm: [dx, dy, 0.0],
                rgba: [rgb[0], rgb[1], rgb[2], a],
            }
        };
        let q = [c(-1.0, -1.0), c(1.0, -1.0), c(1.0, 1.0), c(-1.0, 1.0)];
        self.world
            .extend_from_slice(&[q[0], q[1], q[2], q[0], q[2], q[3]]);
    }

    /// A cube of edge `size` centred at `c`.
    /// One instanced box (`TERRANE_GPU_PARTICLES`): centre `c`, half-axes `axes`.
    fn push_box(&mut self, c: Vec3, axes: [Vec3; 3], rgb: [u8; 3], alpha: u8, glow: bool) {
        self.boxes.push(crate::gpu_particles::BoxInst {
            centre: [c.x, c.y, c.z, if glow { GLOW } else { LIT }],
            a0: axes[0].to_array(),
            a1: axes[1].to_array(),
            a2: axes[2].to_array(),
            rgba: [rgb[0], rgb[1], rgb[2], alpha],
        });
    }

    pub fn cube(&mut self, c: Vec3, size: f32, rgb: [u8; 3], alpha: u8, glow: bool) {
        let h = size * 0.5;
        if crate::gpu_particles::inst(alpha) {
            self.push_box(c, [Vec3::X * h, Vec3::Y * h, Vec3::Z * h], rgb, alpha, glow);
            return;
        }
        for (f, n) in NORMALS.iter().enumerate() {
            let n = Vec3::from_array(*n);
            let a = f / 2;
            let (u, w) = ((a + 1) % 3, (a + 2) % 3);
            let mut du = Vec3::ZERO;
            du[u] = h;
            let mut dw = Vec3::ZERO;
            dw[w] = h;
            let base = c + n * h;
            let q = [
                base - du - dw,
                base + du - dw,
                base + du + dw,
                base - du + dw,
            ];
            let order = if f % 2 == 0 {
                [0, 1, 2, 0, 2, 3]
            } else {
                [0, 2, 1, 0, 3, 2]
            };
            for i in order {
                self.world.push(Vert {
                    pos: [q[i].x, q[i].y, q[i].z, if glow { GLOW } else { LIT }],
                    nrm: n.to_array(),
                    rgba: [rgb[0], rgb[1], rgb[2], alpha],
                });
            }
        }
    }

    /// Boxes placed by `m` (model units in, world blocks out) into `layer`, lit like figures or glowing per box.
    /// Normals go through the inverse transpose, so a non-uniform scale still lights each face the way it faces.
    pub fn boxes(&mut self, layer: Layer, m: Mat4, boxes: &[Bx], alpha: u8) {
        self.boxes_faces(layer, m, boxes, None, alpha);
    }

    /// `boxes` placed by `m`, as instanced boxes when `TERRANE_GPU_PARTICLES` is on (one 56-byte instance a box instead of
    /// 36 vertices); the plain `boxes` otherwise. Every face is drawn, so use it for stand-ins, not for models whose
    /// hidden faces were culled.
    pub fn boxes_inst(&mut self, m: Mat4, boxes: &[Bx], alpha: u8) {
        if !crate::gpu_particles::inst(alpha) {
            self.boxes(Layer::World, m, boxes, alpha);
            return;
        }
        self.boxes.reserve(boxes.len());
        for b in boxes {
            let (lo, hi) = (Vec3::from_array(b.min), Vec3::from_array(b.max));
            let (c, h) = ((lo + hi) * 0.5, (hi - lo) * 0.5);
            let axes =
                [Vec3::X * h.x, Vec3::Y * h.y, Vec3::Z * h.z].map(|a| m.transform_vector3(a));
            self.push_box(m.transform_point3(c), axes, b.rgb, alpha, b.glow);
        }
    }

    /// `boxes`, drawing for box `i` only the faces set in `faces[i]` (bit `f` for face `f`: +x, -x, +y, -y, +z, -z),
    /// so faces hidden against a neighbour are not sent. `None` draws every face.
    pub fn boxes_faces(
        &mut self,
        layer: Layer,
        m: Mat4,
        boxes: &[Bx],
        faces: Option<&[u8]>,
        alpha: u8,
    ) {
        let normal = m.inverse().transpose();
        let out = match layer {
            Layer::World => &mut self.world,
            Layer::Hand => &mut self.hand,
        };
        for (bi, b) in boxes.iter().enumerate() {
            let kind = if b.glow { GLOW } else { LIT };
            let mask = faces.and_then(|f| f.get(bi).copied()).unwrap_or(0x3F);
            for f in 0..6 {
                if mask & (1 << f) == 0 {
                    continue;
                }
                let (n, q) = box_face(b, f, 0.0);
                let n = normal.transform_vector3(n).normalize_or_zero();
                for i in [0, 1, 2, 0, 2, 3] {
                    let w = m.transform_point3(q[i]);
                    out.push(Vert {
                        pos: [w.x, w.y, w.z, kind],
                        nrm: n.to_array(),
                        rgba: [b.rgb[0], b.rgb[1], b.rgb[2], alpha],
                    });
                }
            }
        }
    }

    /// `boxes_faces` from faces worked out once (`cached_faces`): the same vertices, without rebuilding each face's
    /// corners every frame, and each corner moved once rather than once per triangle that uses it.
    pub fn faces_cached(&mut self, layer: Layer, m: Mat4, faces: &[CachedFace], alpha: u8) {
        let normal = m.inverse().transpose();
        let out = match layer {
            Layer::World => &mut self.world,
            Layer::Hand => &mut self.hand,
        };
        out.reserve(faces.len() * 6);
        for f in faces {
            let n = normal.transform_vector3(f.n).normalize_or_zero().to_array();
            let w = f.q.map(|c| m.transform_point3(c));
            for i in [0, 1, 2, 0, 2, 3] {
                out.push(Vert {
                    pos: [w[i].x, w[i].y, w[i].z, f.kind],
                    nrm: n,
                    rgba: [f.rgb[0], f.rgb[1], f.rgb[2], alpha],
                });
            }
        }
    }

    /// `faces_cached` for a solid model seen from `eye`: a face turned away from the eye is left out. It sits behind its
    /// own box's nearer faces, so the picture is the same pixels, in about half the vertices.
    pub fn faces_cached_facing(
        &mut self,
        layer: Layer,
        m: Mat4,
        faces: &[CachedFace],
        alpha: u8,
        eye: Vec3,
    ) {
        let normal = m.inverse().transpose();
        let out = match layer {
            Layer::World => &mut self.world,
            Layer::Hand => &mut self.hand,
        };
        out.reserve(faces.len() * 3);
        for f in faces {
            let n = normal.transform_vector3(f.n).normalize_or_zero();
            let w = f.q.map(|c| m.transform_point3(c));
            if n.dot((w[0] + w[2]) * 0.5 - eye) >= 0.0 {
                continue;
            }
            let n = n.to_array();
            for i in [0, 1, 2, 0, 2, 3] {
                out.push(Vert {
                    pos: [w[i].x, w[i].y, w[i].z, f.kind],
                    nrm: n,
                    rgba: [f.rgb[0], f.rgb[1], f.rgb[2], alpha],
                });
            }
        }
    }

    /// `boxes_faces` for a block's picture in motion: each box is lit as the prop layer lights it, with the sun's shadow
    /// and the lanterns read at `centre(box)` (the middle of the cell the box belongs to), so it matches the mesh at rest.
    pub fn boxes_prop(
        &mut self,
        m: Mat4,
        boxes: &[Bx],
        faces: &[u8],
        centre: &dyn Fn(&Bx) -> Vec3,
        sides: &dyn Fn(&Bx) -> u8,
        light: &dyn Fn(&Bx) -> Option<u8>,
    ) {
        let normal = m.inverse().transpose();
        for (bi, b) in boxes.iter().enumerate() {
            let at = centre(b);
            let touching = sides(b);
            let baked = light(b);
            for f in 0..6 {
                if faces[bi] & (1 << f) == 0 {
                    continue;
                }
                let (n, q) = box_face(b, f, 0.0);
                let kind = prop_kind(
                    normal.transform_vector3(n).normalize_or_zero(),
                    touching,
                    baked,
                );
                for i in [0, 1, 2, 0, 2, 3] {
                    let w = m.transform_point3(q[i]);
                    self.world.push(Vert {
                        pos: [w.x, w.y, w.z, kind],
                        nrm: at.to_array(),
                        rgba: [b.rgb[0], b.rgb[1], b.rgb[2], 255],
                    });
                }
            }
        }
    }

    /// An outline round boxes placed by `m`: each box grown by `grow` model units, keeping only the faces that look
    /// away from `eye`. Those sit behind the model, so only a rim shows past its edges: a glowing outline with no
    /// second pass and no face culling. Drawn after the model, in `rgb` at `alpha`.
    #[allow(clippy::too_many_arguments)]
    pub fn hull(
        &mut self,
        layer: Layer,
        m: Mat4,
        boxes: &[Bx],
        grow: f32,
        eye: Vec3,
        rgb: [u8; 3],
        alpha: u8,
    ) {
        self.hull_faces(layer, m, boxes, None, grow, eye, rgb, alpha);
    }

    /// `hull`, drawing for box `i` only the faces whose bit is set in `faces[i]` (bit `f` for face `f`: +x, -x, +y,
    /// -y, +z, -z). Faces shared with a neighbouring box are left out, so a grown shell made of many boxes has no inner
    /// faces poking through its seams. `None` draws every face.
    #[allow(clippy::too_many_arguments)]
    pub fn hull_faces(
        &mut self,
        layer: Layer,
        m: Mat4,
        boxes: &[Bx],
        faces: Option<&[u8]>,
        grow: f32,
        eye: Vec3,
        rgb: [u8; 3],
        alpha: u8,
    ) {
        self.hull_faces_far(layer, m, boxes, faces, grow, eye, rgb, alpha, 0.0);
    }

    /// `hull_faces`, with the shell also pushed `far` blocks straight away from `eye`. Seen from `eye` it lands on the
    /// same pixels, but behind the model's own surfaces, so the rim shows only past the model's silhouette and never
    /// as slivers over its own lower steps (a detailed model held close up).
    #[allow(clippy::too_many_arguments)]
    pub fn hull_faces_far(
        &mut self,
        layer: Layer,
        m: Mat4,
        boxes: &[Bx],
        faces: Option<&[u8]>,
        grow: f32,
        eye: Vec3,
        rgb: [u8; 3],
        alpha: u8,
        far: f32,
    ) {
        let normal = m.inverse().transpose();
        let out = match layer {
            Layer::World => &mut self.world,
            Layer::Hand => &mut self.hand,
        };
        for (bi, b) in boxes.iter().enumerate() {
            let mask = faces.and_then(|f| f.get(bi).copied()).unwrap_or(0x3F);
            for f in 0..6 {
                if mask & (1 << f) == 0 {
                    continue;
                }
                let (n, q) = box_face(b, f, grow);
                let n = normal.transform_vector3(n).normalize_or_zero();
                let centre = m.transform_point3((q[0] + q[2]) * 0.5);
                if n.dot(centre - eye) <= 0.0 {
                    continue;
                }
                for i in [0, 1, 2, 0, 2, 3] {
                    let mut w = m.transform_point3(q[i]);
                    if far > 0.0 {
                        w += (w - eye).normalize_or_zero() * far;
                    }
                    out.push(Vert {
                        pos: [w.x, w.y, w.z, GLOW],
                        nrm: n.to_array(),
                        rgba: [rgb[0], rgb[1], rgb[2], alpha],
                    });
                }
            }
        }
    }

    /// The enchant glint: every shown face of `boxes` placed by `m`, grown by `grow`, as a see-through shell in `rgb`
    /// (`alpha` is its strongest). The shader (`actor.wgsl`, kind `GLINT`) fades it to a base tint and sweeps a bright
    /// diagonal band across it, so an enchanted item shimmers wherever it is held.
    #[allow(clippy::too_many_arguments)]
    pub fn glint_faces(
        &mut self,
        layer: Layer,
        m: Mat4,
        boxes: &[Bx],
        faces: Option<&[u8]>,
        grow: f32,
        rgb: [u8; 3],
        alpha: u8,
        eye: Vec3,
    ) {
        let normal = m.inverse().transpose();
        let out = match layer {
            Layer::World => &mut self.world,
            Layer::Hand => &mut self.hand,
        };
        for (bi, b) in boxes.iter().enumerate() {
            let mask = faces.and_then(|f| f.get(bi).copied()).unwrap_or(0x3F);
            for f in 0..6 {
                if mask & (1 << f) == 0 {
                    continue;
                }
                let (n, q) = box_face(b, f, grow);
                let n = normal.transform_vector3(n).normalize_or_zero();
                let centre = m.transform_point3((q[0] + q[2]) * 0.5);
                // A face turned away from the eye is behind the model's own near faces: left out.
                if n.dot(centre - eye) <= 0.0 {
                    continue;
                }
                for i in [0, 1, 2, 0, 2, 3] {
                    let w = m.transform_point3(q[i]);
                    out.push(Vert {
                        pos: [w.x, w.y, w.z, GLINT],
                        nrm: n.to_array(),
                        rgba: [rgb[0], rgb[1], rgb[2], alpha],
                    });
                }
            }
        }
    }

    /// A soft round pool of coloured light lying on the ground at `at`: a glow under a dropped item.
    pub fn pool(&mut self, at: Vec3, radius: f32, rgb: [u8; 3], strength: f32) {
        let y = at.y + 0.025;
        let a = (strength.clamp(0.0, 1.0) * 255.0) as u8;
        let c = |dx: f32, dz: f32| Vert {
            pos: [at.x + dx * radius, y, at.z + dz * radius, SHADOW],
            nrm: [dx, dz, 0.0],
            rgba: [rgb[0], rgb[1], rgb[2], a],
        };
        let q = [c(-1.0, -1.0), c(1.0, -1.0), c(1.0, 1.0), c(-1.0, 1.0)];
        self.world
            .extend_from_slice(&[q[0], q[2], q[1], q[0], q[3], q[2]]);
    }

    /// Every shown particle seen from `eye`: a cube, or a streak along its velocity (`terrane_core::particles::Look`).
    /// Particles fade out as they come within `NEAR_FADE` blocks of the eye and are not drawn inside `NEAR_CUT`, so a
    /// trail the chase camera flies through never fills the screen with one cube.
    pub fn particles(&mut self, ps: &Particles, eye: Vec3) {
        for p in ps.visible() {
            let mut l = p.look();
            let at = Vec3::from_array(l.pos);
            let d = at.distance(eye);
            if d < NEAR_CUT && !l.view {
                continue;
            }
            if d < NEAR_FADE && !l.view {
                let k = (d - NEAR_CUT) / (NEAR_FADE - NEAR_CUT);
                l.alpha = (l.alpha as f32 * k * k * (3.0 - 2.0 * k)) as u8;
            }
            if let Some([right, up]) = l.plate {
                // A flat plate: a thin slab in the flake's plane, opaque, so a silhouette made of them reads clean.
                let (r, u) = (Vec3::from_array(right), Vec3::from_array(up));
                let half = l.size * 0.5;
                let thick = (l.size * 0.08).max(0.004);
                let n = r.cross(u).normalize_or_zero();
                self.boxed(at, [r * half, u * half, n * thick], l.rgb, l.alpha, l.glow);
                continue;
            }
            if l.length > 0.0 {
                self.streak(
                    at,
                    Vec3::from_array(l.dir),
                    l.length,
                    l.size,
                    l.rgb,
                    l.alpha,
                    l.glow,
                );
            } else {
                self.cube(at, l.size, l.rgb, l.alpha, l.glow);
            }
        }
    }

    /// A gateway's voxels, on the axes of its `place`. They are solid at any distance: nothing fades as the eye comes
    /// close, unlike `particles`.
    pub fn gateway(
        &mut self,
        place: &terrane_core::particles::Place,
        voxels: &[terrane_core::gateway::Voxel],
    ) {
        let [r, u, f] = [place.right(), place.up, place.forward].map(Vec3::from_array);
        for v in voxels {
            let axes = [r * v.half[0], u * v.half[1], f * v.half[2]];
            self.boxed(Vec3::from_array(v.at), axes, v.rgb, 255, v.glow);
        }
    }

    /// A box `length` long along unit `dir` and `width` square across it, centred on `c`: a spark's streak.
    #[allow(clippy::too_many_arguments)]
    pub fn streak(
        &mut self,
        c: Vec3,
        dir: Vec3,
        length: f32,
        width: f32,
        rgb: [u8; 3],
        alpha: u8,
        glow: bool,
    ) {
        let a = dir.normalize_or_zero();
        if a == Vec3::ZERO {
            self.cube(c, width, rgb, alpha, glow);
            return;
        }
        let side = if a.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
        let b = a.cross(side).normalize();
        let n = a.cross(b);
        // Half extents along each axis; faces are +axis and -axis for each.
        let axes = [a * (length * 0.5), b * (width * 0.5), n * (width * 0.5)];
        self.boxed(c, axes, rgb, alpha, glow);
    }

    /// A box with three half-extents `axes` round `c`: six faces, or one box on the GPU path. A streak, a cube or a
    /// flat plate (a flake's pixel) all come through here.
    pub fn boxed(&mut self, c: Vec3, axes: [Vec3; 3], rgb: [u8; 3], alpha: u8, glow: bool) {
        if crate::gpu_particles::inst(alpha) {
            self.push_box(c, axes, rgb, alpha, glow);
            return;
        }
        let kind = if glow { GLOW } else { LIT };
        for k in 0..3 {
            let (u, w) = (axes[(k + 1) % 3], axes[(k + 2) % 3]);
            for sign in [1.0_f32, -1.0] {
                let out = axes[k] * sign;
                let nrm = unit_normal(out);
                let base = c + out;
                let q = [base - u - w, base + u - w, base + u + w, base - u + w];
                // Wind each face so its front looks out along `out`.
                let order = if u.cross(w).dot(out) > 0.0 {
                    [0, 1, 2, 0, 2, 3]
                } else {
                    [0, 2, 1, 0, 3, 2]
                };
                for i in order {
                    self.world.push(Vert {
                        pos: [q[i].x, q[i].y, q[i].z, kind],
                        nrm: nrm.to_array(),
                        rgba: [rgb[0], rgb[1], rgb[2], alpha],
                    });
                }
            }
        }
    }

    /// A flat screen rectangle, corners in pixels from the top left, on a `screen`-sized frame.
    pub fn rect(&mut self, screen: [f32; 2], min: [f32; 2], max: [f32; 2], rgba: [u8; 4]) {
        let nx = |x: f32| x / screen[0] * 2.0 - 1.0;
        let ny = |y: f32| 1.0 - y / screen[1] * 2.0;
        let v = |x: f32, y: f32| Vert {
            pos: [nx(x), ny(y), 0.0, SCREEN],
            nrm: [0.0; 3],
            rgba,
        };
        let q = [
            v(min[0], min[1]),
            v(max[0], min[1]),
            v(max[0], max[1]),
            v(min[0], max[1]),
        ];
        self.screen
            .extend_from_slice(&[q[0], q[1], q[2], q[0], q[2], q[3]]);
    }

    /// A flat convex polygon in screen pixels (top left origin), filled as a fan. Points may wind either way.
    pub fn poly(&mut self, screen: [f32; 2], pts: &[[f32; 2]], rgba: [u8; 4]) {
        if pts.len() < 3 {
            return;
        }
        let v = |p: [f32; 2]| Vert {
            pos: [
                p[0] / screen[0] * 2.0 - 1.0,
                1.0 - p[1] / screen[1] * 2.0,
                0.0,
                SCREEN,
            ],
            nrm: [0.0; 3],
            rgba,
        };
        for i in 1..pts.len() - 1 {
            self.screen
                .extend_from_slice(&[v(pts[0]), v(pts[i]), v(pts[i + 1])]);
        }
    }
}

/// Which list a shape goes in: the world, or the first-person hand's own pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    World,
    Hand,
}

/// Face `f` of a box (+x, -x, +y, -y, +z, -z) grown by `grow` on every side: its outward normal and its corners.
/// The unit normal of a box face looking along `out`. An axis-aligned face gets the exact unit vector (`normalize` can
/// land a hair under 1), the same one `vs_box` writes, so the instanced and CPU paths light a face alike.
fn unit_normal(out: Vec3) -> Vec3 {
    if out.y == 0.0 && out.z == 0.0 {
        if out.x == 0.0 {
            Vec3::ZERO
        } else {
            Vec3::new(out.x.signum(), 0.0, 0.0)
        }
    } else if out.x == 0.0 && out.z == 0.0 {
        if out.y == 0.0 {
            Vec3::ZERO
        } else {
            Vec3::new(0.0, out.y.signum(), 0.0)
        }
    } else if out.x == 0.0 && out.y == 0.0 {
        Vec3::new(0.0, 0.0, out.z.signum())
    } else {
        out.normalize_or_zero()
    }
}

fn box_face(b: &Bx, f: usize, grow: f32) -> (Vec3, [Vec3; 4]) {
    let lo = Vec3::from_array(b.min) - Vec3::splat(grow);
    let hi = Vec3::from_array(b.max) + Vec3::splat(grow);
    let axis = f / 2;
    let pos = f.is_multiple_of(2);
    let (u, w) = ((axis + 1) % 3, (axis + 2) % 3);
    let mut base = lo;
    base[axis] = if pos { hi[axis] } else { lo[axis] };
    let at = |a: bool, c: bool| {
        let mut p = base;
        p[u] = if a { hi[u] } else { lo[u] };
        p[w] = if c { hi[w] } else { lo[w] };
        p
    };
    let mut n = Vec3::ZERO;
    n[axis] = if pos { 1.0 } else { -1.0 };
    (
        n,
        [
            at(false, false),
            at(true, false),
            at(true, true),
            at(false, true),
        ],
    )
}

/// The corners of one face of `b` for a GPU drop mesh (`drop_gpu`), in the order `boxes_faces` writes them.
fn drop_face(out: &mut Vec<crate::drop_gpu::DropVert>, b: &Bx, f: usize, rgba: [u8; 4], kind: f32) {
    let (n, q) = box_face(b, f, 0.0);
    let grown = box_face(b, f, 1.0).1;
    let centre = ((q[0] + q[2]) * 0.5).to_array();
    for i in [0, 1, 2, 0, 2, 3] {
        let g = (grown[i] - q[i]).to_array().map(|v| v.round() as i8 * 127);
        out.push(crate::drop_gpu::DropVert {
            pos: [q[i].x, q[i].y, q[i].z, kind],
            nrm: n.to_array(),
            rgba,
            grow: [g[0], g[1], g[2], 0],
            centre,
        });
    }
}

/// The faces `boxes_faces` would draw for these boxes and masks, as GPU drop vertices at `alpha`.
pub fn drop_verts(boxes: &[Bx], faces: Option<&[u8]>, alpha: u8) -> Vec<crate::drop_gpu::DropVert> {
    let mut out = Vec::new();
    for (bi, b) in boxes.iter().enumerate() {
        let mask = faces.and_then(|f| f.get(bi).copied()).unwrap_or(0x3F);
        let kind = if b.glow { GLOW } else { LIT };
        for f in (0..6).filter(|f| mask & (1 << f) != 0) {
            drop_face(&mut out, b, f, [b.rgb[0], b.rgb[1], b.rgb[2], alpha], kind);
        }
    }
    out
}

/// `faces_cached`'s faces as GPU drop vertices.
pub fn drop_cached_verts(faces: &[CachedFace]) -> Vec<crate::drop_gpu::DropVert> {
    let mut out = Vec::with_capacity(faces.len() * 6);
    for f in faces {
        let centre = ((f.q[0] + f.q[2]) * 0.5).to_array();
        for i in [0, 1, 2, 0, 2, 3] {
            out.push(crate::drop_gpu::DropVert {
                pos: [f.q[i].x, f.q[i].y, f.q[i].z, f.kind],
                nrm: f.n.to_array(),
                rgba: [f.rgb[0], f.rgb[1], f.rgb[2], 255],
                grow: [0; 4],
                centre,
            });
        }
    }
    out
}

/// The GPU side: one growing vertex buffer, two pipelines.
pub struct Renderer {
    world: wgpu::RenderPipeline,
    screen: wgpu::RenderPipeline,
    buffer: wgpu::Buffer,
    capacity: u64,
    counts: (u32, u32),
    /// How many of the world vertices are solid (drawn before the water); the rest draw after it. See `upload`.
    split: u32,
    /// This frame's world vertices, solid first (reused each frame).
    order: Vec<Vert>,
    /// Scratch for the see-through triangles while `order` is built (reused each frame).
    scratch: Vec<Vert>,
    /// First vertex and count of the first-person hand, after the world and screen shapes.
    hand: (u32, u32),
    /// First vertex and count of the figures drawn after the glass, after the hand.
    preview: (u32, u32),
    /// GPU-skinned figures (`TERRANE_GPU_SKIN`).
    drops: crate::drop_gpu::Drops,
    skin: crate::skin::Skinner,
    /// Instanced boxes (`TERRANE_GPU_PARTICLES`): pipeline, buffer, capacity in bytes, solid count, total count.
    boxes: wgpu::RenderPipeline,
    box_buffer: wgpu::Buffer,
    box_capacity: u64,
    box_split: u32,
    box_count: u32,
    box_order: Vec<crate::gpu_particles::BoxInst>,
}

/// Is this triangle vertex opaque and lit (solid)? Solid triangles draw before the water, the rest after it.
fn is_solid_vert(v: &Vert) -> bool {
    v.rgba[3] == 255 && (v.pos[3] == LIT || v.pos[3] == GLOW || is_prop(v.pos[3]))
}

/// Puts the solid triangles of `world` first and the see-through ones after, each in their own order, then any
/// trailing vertices that do not make a triangle. Returns where the see-through part starts and whether `order` holds the
/// result. When no triangle is see-through, the order is already `world` itself: `order` is left alone and `false` is returned,
/// so the caller writes `world` with no copy.
fn solid_first(world: &[Vert], order: &mut Vec<Vert>, scratch: &mut Vec<Vert>) -> (u32, bool) {
    let tris = world.chunks_exact(3);
    let rest = tris.remainder();
    if tris.clone().all(|t| t.iter().all(is_solid_vert)) {
        return ((world.len() - rest.len()) as u32, false);
    }
    order.clear();
    scratch.clear();
    order.reserve(world.len());
    for t in tris {
        if t.iter().all(is_solid_vert) {
            order.extend_from_slice(t);
        } else {
            scratch.extend_from_slice(t);
        }
    }
    let split = order.len() as u32;
    order.extend_from_slice(scratch);
    order.extend_from_slice(rest);
    (split, true)
}

/// Adds a figure in `pose` with its feet at `feet` to `out`, as world triangles.
fn push_figure(out: &mut Vec<Vert>, model: &Model, pose: &Pose, feet: Vec3) {
    let m = model.joints(pose, feet);
    out.reserve(model.parts.iter().map(|p| p.verts.len()).sum());
    for part in &model.parts {
        let mj = m[part.joint];
        // The six face normals through this joint, once per part rather than once per vertex (same values).
        let normals = NORMALS.map(|n| {
            mj.transform_vector3(Vec3::from_array(n))
                .normalize_or_zero()
                .to_array()
        });
        out.extend(part.verts.iter().map(|&(p, face, rgb, kind)| {
            let w = mj.transform_point3(p);
            Vert {
                pos: [w.x, w.y, w.z, kind],
                nrm: normals[face as usize],
                rgba: [rgb[0], rgb[1], rgb[2], 255],
            }
        }));
    }
}

const VERT_BYTES: u64 = std::mem::size_of::<Vert>() as u64;

impl Renderer {
    /// `layout` is the world's pipeline layout (globals, then the shadow map), so the shader can share them.
    pub fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        layout: &wgpu::PipelineLayout,
        groups: [&wgpu::BindGroupLayout; 2],
        depth: wgpu::TextureFormat,
    ) -> Renderer {
        let source = format!(
            "{}\n{}",
            crate::with_atmosphere!("shader.wgsl"),
            include_str!("actor.wgsl")
        );
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("actor"),
            source: wgpu::ShaderSource::Wgsl(source.into()),
        });
        let vertex = wgpu::VertexBufferLayout {
            array_stride: VERT_BYTES,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x3, 2 => Unorm8x4],
        };
        let blend = Some(wgpu::ColorTargetState {
            format,
            blend: Some(wgpu::BlendState::ALPHA_BLENDING),
            write_mask: wgpu::ColorWrites::ALL,
        });
        let cache = crate::render::pipe_cache();
        let make = |label: &str, depth_write: bool, compare: wgpu::CompareFunction| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_actor"),
                    buffers: &[Some(vertex.clone())],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fs_actor"),
                    targets: std::slice::from_ref(&blend),
                    compilation_options: Default::default(),
                }),
                primitive: wgpu::PrimitiveState {
                    cull_mode: None,
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: depth,
                    depth_write_enabled: Some(depth_write),
                    depth_compare: Some(compare),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: cache.as_ref(),
            })
        };
        let skin = crate::skin::Skinner::new(
            device,
            &shader,
            groups,
            blend.clone().expect("actor blend"),
            depth,
        );
        let drops = crate::drop_gpu::Drops::new(
            device,
            &shader,
            groups,
            blend.clone().expect("actor blend"),
            depth,
        );
        let boxes = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("actor boxes"),
            layout: Some(layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_box"),
                buffers: &[Some(crate::gpu_particles::layout())],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_actor"),
                targets: std::slice::from_ref(&blend),
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState {
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: depth,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        let box_capacity = 1024 * crate::gpu_particles::BOX_BYTES;
        let box_buffer = Self::box_buffer(device, box_capacity);
        let world = make("actor world", true, wgpu::CompareFunction::Less);
        let screen = make("actor screen", false, wgpu::CompareFunction::Always);
        let capacity = 64 * 1024 * VERT_BYTES;
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("actor verts"),
            size: capacity,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Renderer {
            world,
            screen,
            buffer,
            capacity,
            counts: (0, 0),
            split: 0,
            order: Vec::new(),
            scratch: Vec::new(),
            hand: (0, 0),
            preview: (0, 0),
            skin,
            drops,
            boxes,
            box_buffer,
            box_capacity,
            box_split: 0,
            box_count: 0,
            box_order: Vec::new(),
        }
    }

    fn box_buffer(device: &wgpu::Device, size: u64) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("actor boxes"),
            size,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    /// Sends this frame's instanced boxes, solid ones first.
    fn upload_boxes(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, frame: &Frame) {
        // Solid boxes first, then the see-through ones; a frame of solid boxes only is written as it stands.
        let see_through = frame.boxes.iter().any(|b| !b.solid());
        self.box_order.clear();
        if see_through {
            self.box_order
                .extend(frame.boxes.iter().filter(|b| b.solid()).copied());
            self.box_split = self.box_order.len() as u32;
            self.box_order
                .extend(frame.boxes.iter().filter(|b| !b.solid()).copied());
        } else {
            self.box_split = frame.boxes.len() as u32;
        }
        self.box_count = frame.boxes.len() as u32;
        if frame.boxes.is_empty() {
            return;
        }
        let boxes: &[crate::gpu_particles::BoxInst] = if see_through {
            &self.box_order
        } else {
            &frame.boxes
        };
        let need = boxes.len() as u64 * crate::gpu_particles::BOX_BYTES;
        if need > self.box_capacity {
            self.box_capacity = need.next_power_of_two();
            self.box_buffer = Self::box_buffer(device, self.box_capacity);
        }
        queue.write_buffer(&self.box_buffer, 0, bytemuck::cast_slice(boxes));
    }

    fn draw_boxes<'a>(&'a self, pass: &mut wgpu::RenderPass<'a>, range: std::ops::Range<u32>) {
        if range.is_empty() {
            return;
        }
        pass.set_pipeline(&self.boxes);
        pass.set_vertex_buffer(0, self.box_buffer.slice(..));
        pass.draw(0..36, range);
    }

    /// Copy this frame's triangles to the GPU. The buffer grows when a frame needs more room.
    pub fn upload(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, frame: &Frame) {
        self.skin.upload(device, queue, &frame.skinned);
        self.drops.upload(device, queue, &frame.drops);
        self.drops
            .place(&frame.world, |t| !t.iter().all(is_solid_vert));
        self.upload_boxes(device, queue, frame);
        let n = (frame.world.len() + frame.screen.len() + frame.hand.len() + frame.preview.len())
            as u64;
        if n * VERT_BYTES > self.capacity {
            self.capacity = (n * VERT_BYTES).next_power_of_two();
            self.buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("actor verts"),
                size: self.capacity,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }
        if !frame.world.is_empty() {
            // Solid triangles first, then the see-through ones (soft shadows, fading particles). The solid part draws
            // before the water (`draw_solid`), so a figure standing in the water is seen through it like the bed; the
            // see-through part draws after it (`draw`), so it never hides the water behind it.
            // A frame with nothing see-through (the common one) is written as it stands, with no copy.
            let (split, copied) = solid_first(&frame.world, &mut self.order, &mut self.scratch);
            self.split = split;
            let verts: &[Vert] = if copied { &self.order } else { &frame.world };
            queue.write_buffer(&self.buffer, 0, bytemuck::cast_slice(verts));
        } else {
            self.split = 0;
        }
        if !frame.screen.is_empty() {
            queue.write_buffer(
                &self.buffer,
                frame.world.len() as u64 * VERT_BYTES,
                bytemuck::cast_slice(&frame.screen),
            );
        }
        let hand_at = (frame.world.len() + frame.screen.len()) as u64;
        if !frame.hand.is_empty() {
            queue.write_buffer(
                &self.buffer,
                hand_at * VERT_BYTES,
                bytemuck::cast_slice(&frame.hand),
            );
        }
        let preview_at = hand_at + frame.hand.len() as u64;
        if !frame.preview.is_empty() {
            queue.write_buffer(
                &self.buffer,
                preview_at * VERT_BYTES,
                bytemuck::cast_slice(&frame.preview),
            );
        }
        self.counts = (frame.world.len() as u32, frame.screen.len() as u32);
        self.hand = (hand_at as u32, frame.hand.len() as u32);
        self.preview = (preview_at as u32, frame.preview.len() as u32);
    }

    /// Is there a first-person hand to draw this frame?
    pub fn has_hand(&self) -> bool {
        self.hand.1 > 0
    }

    /// Are there figures to draw after the glass this frame?
    pub fn has_preview(&self) -> bool {
        self.preview.1 > 0
    }

    /// Draw the figures that go after the glass. Call it in its own pass, with the depth cleared and bind groups 0
    /// and 1 set, as the hand is drawn.
    pub fn draw_preview<'a>(&'a self, pass: &mut wgpu::RenderPass<'a>) {
        let (first, count) = self.preview;
        if count == 0 {
            return;
        }
        pass.set_vertex_buffer(0, self.buffer.slice(..));
        pass.set_pipeline(&self.world);
        pass.draw(first..first + count, 0..1);
    }

    /// Draw the first-person hand. Call it in its own pass, with the depth cleared and bind groups 0 and 1 set.
    pub fn draw_hand<'a>(&'a self, pass: &mut wgpu::RenderPass<'a>) {
        let (first, count) = self.hand;
        if count == 0 {
            return;
        }
        pass.set_vertex_buffer(0, self.buffer.slice(..));
        pass.set_pipeline(&self.world);
        pass.draw(first..first + count, 0..1);
    }

    /// Draw the world shapes (figures, particles) inside a pass whose bind groups 0 and 1 are the world's globals
    /// and shadow map. The flat screen shapes are drawn later by `draw_screen`.
    /// The solid figures (every opaque triangle of the world shapes), drawn before the water. Bind groups 0 and 1 are
    /// the world's globals and shadow map.
    pub fn draw_solid<'a>(&'a self, pass: &mut wgpu::RenderPass<'a>) {
        if self.split > 0 {
            pass.set_vertex_buffer(0, self.buffer.slice(..));
            pass.set_pipeline(&self.world);
            pass.draw(0..self.split, 0..1);
        }
        self.skin.draw(pass);
        self.drops.draw_solid(pass);
        self.draw_boxes(pass, 0..self.box_split);
    }

    /// Bytes the GPU-skinned figures sent this frame (joint matrices plus any newly cached meshes).
    pub fn skin_uploaded(&self) -> u64 {
        self.skin.uploaded
    }

    /// The see-through world shapes (soft shadows, fading particles), drawn after the water.
    pub fn draw<'a>(&'a self, pass: &mut wgpu::RenderPass<'a>) {
        let (w, _) = self.counts;
        let split = self.split;
        // The see-through world triangles, with the see-through parts of the GPU drops at their places among them.
        self.drops
            .draw_see_through(pass, w.saturating_sub(split), |pass, run| {
                pass.set_vertex_buffer(0, self.buffer.slice(..));
                pass.set_pipeline(&self.world);
                pass.draw(split + run.start..split + run.end, 0..1);
            });
        self.draw_boxes(pass, self.box_split..self.box_count);
    }

    /// Is there any flat screen shape (the HUD's sprint bar, crosshair and item title) to draw this frame?
    pub fn has_screen(&self) -> bool {
        self.counts.1 > 0
    }

    /// Draw the flat screen shapes inside a pass with the same attachments. Call it after the hand's pass, so the
    /// HUD's shapes sit over the hand. Bind groups 0 and 1 are the world's globals and shadow map.
    pub fn draw_screen<'a>(&'a self, pass: &mut wgpu::RenderPass<'a>) {
        let (w, s) = self.counts;
        if s == 0 {
            return;
        }
        pass.set_vertex_buffer(0, self.buffer.slice(..));
        pass.set_pipeline(&self.screen);
        pass.draw(w..w + s, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terrane_core::anim::{Cell, Part, HEAD, HIPS, LEG_L};

    fn rig() -> Rig {
        let mut pivots = [[0.0; 3]; JOINTS];
        pivots[LEG_L] = [0.0, 4.0, 0.0];
        Rig {
            parts: vec![
                Part {
                    joint: LEG_L,
                    cells: (0..4)
                        .map(|y| Cell {
                            p: [0, y, 0],
                            rgb: [200, 100, 50],
                        })
                        .collect(),
                },
                Part {
                    joint: HEAD,
                    cells: vec![Cell {
                        p: [-3, 10, -2],
                        rgb: [1, 2, 3],
                    }],
                },
                Part {
                    joint: HIPS,
                    cells: vec![],
                },
            ],
            pivots,
            scale: 0.1,
        }
    }

    #[test]
    fn a_head_twist_is_a_yaw_and_never_rolls_the_head() {
        // The head's pivot sits at the neck. A point straight above the neck must stay straight above it after the
        // head turns, or the head would look tilted rather than turned.
        let mut pivots = [[0.0; 3]; JOINTS];
        pivots[HEAD] = [0.0, 8.0, 0.0];
        let m = Model::new(
            &Rig {
                parts: vec![],
                pivots,
                scale: 0.1,
            },
            &[],
        );
        for twist in [-0.9f32, -0.3, 0.3, 0.9] {
            let mut pose = Pose::default();
            pose.joints[HEAD].twist = twist;
            let j = m.joints(&pose, Vec3::ZERO)[HEAD];
            let neck = j.transform_point3(Vec3::new(0.0, 8.0, 0.0));
            let above = j.transform_point3(Vec3::new(0.0, 9.0, 0.0));
            let up = above - neck;
            assert!(
                up.x.abs() < 1e-5 && up.z.abs() < 1e-5,
                "twist {twist}: {up:?}"
            );
            assert!(up.y > 0.0, "twist {twist}: {up:?}");
        }
    }

    #[test]
    fn parts_mesh_with_negative_cells_in_the_right_place() {
        let m = Model::new(&rig(), &[]);
        // A column of four cells: 4 sides x 4 + 2 ends = 18 faces, 36 triangles; plus a single cube of 12.
        assert_eq!(m.triangles(), 36 + 12);
        let mut f = Frame::default();
        f.figure(
            &m,
            &Pose {
                facing: std::f32::consts::FRAC_PI_2,
                ..Pose::default()
            },
            Vec3::new(10.0, 20.0, 30.0),
        );
        // Facing +z (yaw pi/2) leaves model axes unturned: the head cube spans x 9.7..9.8 and y 21..21.1.
        let head: Vec<_> = f.world.iter().filter(|v| v.rgba[0] == 1).collect();
        let minx = head.iter().map(|v| v.pos[0]).fold(f32::MAX, f32::min);
        let miny = head.iter().map(|v| v.pos[1]).fold(f32::MAX, f32::min);
        assert!((minx - 9.7).abs() < 1e-4, "{minx}");
        assert!((miny - 21.0).abs() < 1e-4, "{miny}");
    }

    #[test]
    fn a_forward_swing_moves_the_foot_forward() {
        let m = Model::new(&rig(), &[]);
        let mut pose = Pose {
            facing: std::f32::consts::FRAC_PI_2,
            ..Pose::default()
        };
        pose.joints[LEG_L].swing = 0.8;
        let j = m.joints(&pose, Vec3::ZERO);
        let foot = j[LEG_L].transform_point3(Vec3::new(0.0, 0.0, 0.0));
        assert!(foot.z > 0.1, "foot at {foot}");
    }

    #[test]
    fn facing_turns_the_figure_toward_its_yaw() {
        let m = Model::new(&rig(), &[]);
        let pose = Pose {
            facing: 0.0,
            ..Pose::default()
        };
        let j = m.joints(&pose, Vec3::ZERO);
        // Model forward (+z) must land on world +x for yaw 0.
        let f = j[HIPS].transform_vector3(Vec3::Z).normalize();
        assert!((f.x - 1.0).abs() < 1e-4, "{f}");
    }

    #[test]
    fn particles_age_and_go() {
        let mut ps = Particles::default();
        ps.add(Particle::new(
            [0.0; 3],
            [0.0, 1.0, 0.0],
            0.5,
            0.1,
            [1, 1, 1],
        ));
        ps.step(0.25);
        assert_eq!(ps.len(), 1);
        ps.step(0.3);
        assert!(ps.is_empty());
    }

    #[test]
    fn a_posed_figure_matches_per_vertex_skinning() {
        // The per-part normals and build-time glow kind give the same vertices as transforming each one alone.
        let r = rig();
        let glow = [r.parts[0].cells[0].rgb];
        let model = Model::new(&r, &glow);
        let mut pose = Pose::default();
        pose.joints[HEAD].swing = 0.3;
        pose.joints[HEAD].twist = -0.7;
        pose.joints[LEG_L].spread = 0.9;
        let feet = Vec3::new(3.0, 61.0, -2.0);
        let mut got = Vec::new();
        push_figure(&mut got, &model, &pose, feet);
        let m = model.joints(&pose, feet);
        let mut want = Vec::new();
        for part in &model.parts {
            for &(p, face, rgb, _) in &part.verts {
                let w = m[part.joint].transform_point3(p);
                let n = m[part.joint]
                    .transform_vector3(Vec3::from_array(NORMALS[face as usize]))
                    .normalize_or_zero();
                let kind = if glow.contains(&rgb) { GLOW } else { LIT };
                want.push((w.x, w.y, w.z, kind, n.to_array(), rgb));
            }
        }
        assert_eq!(got.len(), want.len());
        assert!(want.iter().any(|v| v.3 == GLOW));
        for (g, w) in got.iter().zip(&want) {
            assert_eq!(
                (g.pos[0], g.pos[1], g.pos[2], g.pos[3], g.nrm),
                (w.0, w.1, w.2, w.3, w.4)
            );
            assert_eq!(&g.rgba[..3], &w.5[..]);
        }
    }

    // Alpha 254: see-through boxes stay on the CPU path whether or not opaque boxes are instanced.
    #[test]
    fn a_streak_is_one_box_lit_outward() {
        let mut f = Frame::default();
        f.streak(Vec3::ZERO, Vec3::Z, 1.0, 0.2, [9, 9, 9], 254, false);
        assert_eq!(f.world.len(), 36);
        // Every face's normal points away from the centre, and the far end reaches half the length.
        for tri in f.world.chunks(3) {
            let mid = tri.iter().fold(Vec3::ZERO, |m, v| {
                m + Vec3::new(v.pos[0], v.pos[1], v.pos[2])
            }) / 3.0;
            assert!(mid.dot(Vec3::from_array(tri[0].nrm)) > 0.0);
        }
        let far = f.world.iter().map(|v| v.pos[2]).fold(f32::MIN, f32::max);
        assert!((far - 0.5).abs() < 1e-5);
    }

    /// Steps and draws a full particle pool (600, the old cap) for 2000 frames and prints the time per frame, once
    /// with cubes only (the same work as before the shared system) and once with every fourth particle a streak.
    /// Ignored by default: `cargo test --release -p terrane_app --lib -- --ignored particles_bench --nocapture`.
    #[test]
    #[ignore]
    fn particles_bench() {
        for streaks in [false, true] {
            let mut ps = Particles::default();
            let mut frame = Frame::default();
            let frames = 2000;
            let mut step_ms = 0.0_f64;
            let mut draw_ms = 0.0_f64;
            let mut verts = 0;
            for f in 0..frames {
                while ps.len() < 600 {
                    let k = (ps.len() + f) as f32;
                    ps.add(bench_particle(k, streaks));
                }
                let t0 = std::time::Instant::now();
                ps.step(1.0 / 120.0);
                let t1 = std::time::Instant::now();
                frame.clear();
                frame.particles(&ps, Vec3::new(0.0, 50.0, 0.0));
                let t2 = std::time::Instant::now();
                verts = frame.world.len();
                step_ms += (t1 - t0).as_secs_f64() * 1000.0;
                draw_ms += (t2 - t1).as_secs_f64() * 1000.0;
            }
            println!(
                "particles_bench (streaks {streaks}): step {:.4} ms, draw {:.4} ms per frame, {} verts",
                step_ms / frames as f64,
                draw_ms / frames as f64,
                verts
            );
        }
    }

    fn bench_particle(k: f32, streaks: bool) -> Particle {
        let p = Particle::new(
            [k.sin(), 1.0, k.cos()],
            [k.cos(), 2.0, k.sin()],
            0.3 + (k * 0.37).fract() * 0.5,
            0.1,
            [200, 180, 150],
        )
        .gravity(4.0)
        .drag(2.0)
        .lit((k as u32).is_multiple_of(2));
        // Every fourth one a streak, as sparks are.
        if streaks && (k as u32).is_multiple_of(4) {
            p.streak(0.03)
        } else {
            p
        }
    }

    #[test]
    fn the_shader_parses_and_validates() {
        let src = format!(
            "{}\n{}",
            crate::with_atmosphere!("shader.wgsl"),
            include_str!("actor.wgsl")
        );
        let module = naga::front::wgsl::parse_str(&src).expect("actor shader does not parse");
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::empty(),
        )
        .validate(&module)
        .expect("actor shader does not validate");
        assert!(module.entry_points.iter().any(|e| e.name == "fs_actor"));
    }
}

/// One box face in model space, ready for `Frame::faces_cached`.
#[derive(Clone, Copy)]
pub struct CachedFace {
    n: Vec3,
    q: [Vec3; 4],
    kind: f32,
    rgb: [u8; 3],
}

/// The faces `Frame::boxes_faces` would draw for these boxes and masks, with coplanar faces of one colour that share
/// a whole edge merged into one rectangle (`merge_rects`). Lighting is per face (one normal) and positions interpolate
/// linearly, so the merged face covers the same pixels with the same colours, in far fewer vertices.
pub fn cached_faces(boxes: &[Bx], faces: Option<&[u8]>) -> Vec<CachedFace> {
    use std::collections::HashMap;
    // Key: face, plane, glow, colour. Value: rectangles [lo_u, hi_u, lo_w, hi_w] in that plane.
    let mut groups: HashMap<(usize, u32, bool, [u8; 3]), Vec<[f32; 4]>> = HashMap::new();
    let mut order = Vec::new();
    for (bi, b) in boxes.iter().enumerate() {
        let mask = faces.and_then(|f| f.get(bi).copied()).unwrap_or(0x3F);
        for f in 0..6 {
            if mask & (1 << f) == 0 {
                continue;
            }
            let axis = f / 2;
            let (u, w) = ((axis + 1) % 3, (axis + 2) % 3);
            let plane = if f % 2 == 0 { b.max[axis] } else { b.min[axis] };
            let key = (f, plane.to_bits(), b.glow, b.rgb);
            let g = groups.entry(key).or_insert_with(|| {
                order.push(key);
                Vec::new()
            });
            g.push([b.min[u], b.max[u], b.min[w], b.max[w]]);
        }
    }
    let mut out = Vec::new();
    for key in order {
        let (f, plane, glow, rgb) = key;
        let axis = f / 2;
        let (u, w) = ((axis + 1) % 3, (axis + 2) % 3);
        for r in merge_rects(groups.remove(&key).unwrap_or_default()) {
            let mut min = [0.0f32; 3];
            let mut max = [0.0f32; 3];
            min[axis] = f32::from_bits(plane);
            max[axis] = f32::from_bits(plane);
            (min[u], max[u], min[w], max[w]) = (r[0], r[1], r[2], r[3]);
            let b = Bx {
                min,
                max,
                rgb,
                glow,
            };
            let (n, q) = box_face(&b, f, 0.0);
            let kind = if glow { GLOW } else { LIT };
            out.push(CachedFace { n, q, kind, rgb });
        }
    }
    out
}

/// Joins rectangles `[lo_u, hi_u, lo_w, hi_w]` that share a whole edge, until no two do. Built once per model.
fn merge_rects(mut rs: Vec<[f32; 4]>) -> Vec<[f32; 4]> {
    loop {
        let mut joined = false;
        'outer: for i in 0..rs.len() {
            for j in 0..rs.len() {
                if i == j {
                    continue;
                }
                let (a, b) = (rs[i], rs[j]);
                let m = if a[2] == b[2] && a[3] == b[3] && a[1] == b[0] {
                    Some([a[0], b[1], a[2], a[3]])
                } else if a[0] == b[0] && a[1] == b[1] && a[3] == b[2] {
                    Some([a[0], a[1], a[2], b[3]])
                } else {
                    None
                };
                if let Some(m) = m {
                    rs[i] = m;
                    rs.swap_remove(j);
                    joined = true;
                    break 'outer;
                }
            }
        }
        if !joined {
            return rs;
        }
    }
}

/// The CPU half of `Renderer::upload` (the solid / see-through split), timed in seconds, for benches.
#[cfg(test)]
pub fn bench_split(frame: &Frame) -> f64 {
    let t = std::time::Instant::now();
    let mut order: Vec<Vert> = Vec::new();
    let solid =
        |v: &Vert| v.rgba[3] == 255 && (v.pos[3] == LIT || v.pos[3] == GLOW || is_prop(v.pos[3]));
    let tris = frame.world.chunks_exact(3);
    for t in tris.clone() {
        if t.iter().all(solid) {
            order.extend_from_slice(t);
        }
    }
    for t in tris {
        if !t.iter().all(solid) {
            order.extend_from_slice(t);
        }
    }
    std::hint::black_box(&order);
    t.elapsed().as_secs_f64()
}

#[cfg(test)]
mod unit_normal_tests {
    use super::*;

    #[test]
    fn an_aligned_face_gets_an_exact_unit_normal() {
        for h in [0.013_f32, 0.049, 0.1, 0.3333333, 49.0, 0.07] {
            assert_eq!(
                unit_normal(Vec3::new(0.0, -h, 0.0)),
                Vec3::new(0.0, -1.0, 0.0)
            );
            assert_eq!(unit_normal(Vec3::new(h, 0.0, 0.0)), Vec3::X);
        }
        assert_eq!(unit_normal(Vec3::ZERO), Vec3::ZERO);
        let t = unit_normal(Vec3::new(1.0, 1.0, 0.0));
        assert!((t.length() - 1.0).abs() < 1e-6);
    }
}

#[cfg(test)]
mod solid_first_tests {
    use super::*;

    fn vert(i: usize, alpha: u8, kind: f32) -> Vert {
        Vert {
            pos: [i as f32, 0.0, 0.0, kind],
            nrm: [0.0; 3],
            rgba: [1, 2, 3, alpha],
        }
    }

    /// The loop `upload` used before: the same split and order, with two passes.
    fn old(world: &[Vert]) -> (Vec<Vert>, u32) {
        let mut order = Vec::new();
        let tris = world.chunks_exact(3);
        let rest = tris.remainder();
        for t in tris.clone() {
            if t.iter().all(is_solid_vert) {
                order.extend_from_slice(t);
            }
        }
        let split = order.len() as u32;
        for t in tris {
            if !t.iter().all(is_solid_vert) {
                order.extend_from_slice(t);
            }
        }
        order.extend_from_slice(rest);
        (order, split)
    }

    #[test]
    fn solid_first_matches_the_two_pass_loop() {
        let mut seed = 12345u32;
        let mut next = move || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            seed >> 8
        };
        let (mut order, mut scratch) = (Vec::new(), Vec::new());
        for n in [0usize, 1, 2, 3, 4, 30, 31, 32, 300, 301] {
            for mode in 0..3 {
                let world: Vec<Vert> = (0..n)
                    .map(|i| {
                        let alpha = match mode {
                            0 => 255,
                            1 => {
                                if next() % 7 == 0 {
                                    120
                                } else {
                                    255
                                }
                            }
                            _ => {
                                if next() % 2 == 0 {
                                    255
                                } else {
                                    40
                                }
                            }
                        };
                        vert(i, alpha, if next() % 5 == 0 { GLOW } else { LIT })
                    })
                    .collect();
                let (want, want_split) = old(&world);
                let (split, copied) = solid_first(&world, &mut order, &mut scratch);
                let got: &[Vert] = if copied { &order } else { &world };
                assert_eq!((got, split), (&want[..], want_split), "n {n} mode {mode}");
            }
        }
    }
}
