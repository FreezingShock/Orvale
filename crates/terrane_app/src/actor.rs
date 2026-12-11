//! Moving figures, particles and flat screen shapes, drawn after the world and the water.
//!
//! - `Model`: a rig's parts meshed once (the visible voxel faces), in model units.
//! - `Frame`: this frame's triangles, built on the CPU: every figure's parts moved by its pose, every particle
//!   as a small cube, soft shadows under figures, and screen-space quads for the HUD. A figure is a few thousand
//!   triangles, so building them each frame is cheaper than a skinning pipeline and keeps the GPU side small.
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
/// A block's own picture in motion, lit like the prop layer lights it at rest (see `actor.wgsl`).
pub const PROP: f32 = 4.0;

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
    verts: Vec<(Vec3, u8, [u8; 3])>,
}

/// A rig meshed for drawing.
pub struct Model {
    parts: Vec<PartMesh>,
    pivots: [Vec3; JOINTS],
    scale: f32,
    /// Colours that glow (lamps): drawn unlit.
    glow: Vec<[u8; 3]>,
}

impl Model {
    /// Mesh every part of `rig`. Colours listed in `glow` are drawn without shading.
    pub fn new(rig: &Rig, glow: &[[u8; 3]]) -> Model {
        let parts = rig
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
                    .map(|v| (Vec3::from_array(v.pos) * g + off, v.face, v.rgb))
                    .collect();
                PartMesh {
                    joint: p.joint,
                    verts,
                }
            })
            .collect();
        Model {
            parts,
            pivots: rig.pivots.map(Vec3::from_array),
            scale: rig.scale,
            glow: glow.to_vec(),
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
            * Mat4::from_scale(Vec3::new(wide, sq, wide) * self.scale)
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
                | terrane_core::anim::SHIN_L => 1.0,
                ARM_R
                | terrane_core::anim::LEG_R
                | terrane_core::anim::FORE_R
                | terrane_core::anim::SHIN_R => -1.0,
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

/// A short-lived cube: dust, sparks.
#[derive(Clone, Copy, Debug)]
pub struct Particle {
    pub pos: Vec3,
    pub vel: Vec3,
    /// Seconds left, and the seconds it started with.
    pub life: f32,
    pub max: f32,
    /// Edge length in blocks at birth; it shrinks to nothing.
    pub size: f32,
    pub rgb: [u8; 3],
    /// Downward pull (negative floats up), and drag per second.
    pub gravity: f32,
    pub drag: f32,
    pub glow: bool,
}

/// Particles, stepped on the CPU.
#[derive(Default)]
pub struct Particles {
    pub list: Vec<Particle>,
}

/// More particles than this and the oldest are dropped.
const MAX_PARTICLES: usize = 600;

impl Particles {
    pub fn add(&mut self, p: Particle) {
        if self.list.len() >= MAX_PARTICLES {
            self.list.remove(0);
        }
        self.list.push(p);
    }

    pub fn step(&mut self, dt: f32) {
        for p in self.list.iter_mut() {
            p.life -= dt;
            p.vel.y -= p.gravity * dt;
            p.vel *= (-p.drag * dt).exp();
            p.pos += p.vel * dt;
        }
        self.list.retain(|p| p.life > 0.0);
    }
}

/// This frame's triangles.
#[derive(Default)]
pub struct Frame {
    pub world: Vec<Vert>,
    pub screen: Vec<Vert>,
    /// The first-person hand. It is drawn in its own pass, after the world, with the depth cleared.
    pub hand: Vec<Vert>,
    /// Figures drawn over the finished frame, after the liquid glass, with the depth cleared: the Pack's dwarf, which
    /// sits in a cutout of the blurred glass and must stay sharp (see `Renderer::draw_preview`).
    pub preview: Vec<Vert>,
}

impl Frame {
    pub fn clear(&mut self) {
        self.world.clear();
        self.screen.clear();
        self.hand.clear();
        self.preview.clear();
    }

    /// A figure in `pose` with its feet at `feet`.
    pub fn figure(&mut self, model: &Model, pose: &Pose, feet: Vec3) {
        push_figure(&mut self.world, model, pose, feet);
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
            for &(p, face, rgb) in &part.verts {
                let w = m.transform_point3(p);
                let n = normal
                    .transform_vector3(Vec3::from_array(NORMALS[face as usize]))
                    .normalize_or_zero();
                let kind = if model.glow.contains(&rgb) { GLOW } else { LIT };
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

    /// A cube of edge `size` centred at `c`.
    pub fn cube(&mut self, c: Vec3, size: f32, rgb: [u8; 3], alpha: u8, glow: bool) {
        let h = size * 0.5;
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

    /// `boxes_faces` for a block's picture in motion: each box is lit as the prop layer lights it, with the sun's shadow
    /// and the lanterns read at `centre(box)` (the middle of the cell the box belongs to), so it matches the mesh at rest.
    pub fn boxes_prop(
        &mut self,
        m: Mat4,
        boxes: &[Bx],
        faces: &[u8],
        centre: &dyn Fn(&Bx) -> Vec3,
    ) {
        let normal = m.inverse().transpose();
        for (bi, b) in boxes.iter().enumerate() {
            let at = centre(b);
            for f in 0..6 {
                if faces[bi] & (1 << f) == 0 {
                    continue;
                }
                let (n, q) = box_face(b, f, 0.0);
                let _ = normal.transform_vector3(n);
                for i in [0, 1, 2, 0, 2, 3] {
                    let w = m.transform_point3(q[i]);
                    self.world.push(Vert {
                        pos: [w.x, w.y, w.z, PROP],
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
                    let w = m.transform_point3(q[i]);
                    out.push(Vert {
                        pos: [w.x, w.y, w.z, GLOW],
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

    pub fn particles(&mut self, ps: &Particles) {
        for p in &ps.list {
            let t = (p.life / p.max).clamp(0.0, 1.0);
            let alpha = (255.0 * t.sqrt()) as u8;
            self.cube(p.pos, p.size * (0.3 + 0.7 * t), p.rgb, alpha, p.glow);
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

/// The GPU side: one growing vertex buffer, two pipelines.
pub struct Renderer {
    world: wgpu::RenderPipeline,
    screen: wgpu::RenderPipeline,
    buffer: wgpu::Buffer,
    capacity: u64,
    counts: (u32, u32),
    /// First vertex and count of the first-person hand, after the world and screen shapes.
    hand: (u32, u32),
    /// First vertex and count of the figures drawn after the glass, after the hand.
    preview: (u32, u32),
}

/// Adds a figure in `pose` with its feet at `feet` to `out`, as world triangles.
fn push_figure(out: &mut Vec<Vert>, model: &Model, pose: &Pose, feet: Vec3) {
    let m = model.joints(pose, feet);
    for part in &model.parts {
        let mj = m[part.joint];
        for &(p, face, rgb) in &part.verts {
            let w = mj.transform_point3(p);
            let n = mj
                .transform_vector3(Vec3::from_array(NORMALS[face as usize]))
                .normalize_or_zero();
            let kind = if model.glow.contains(&rgb) { GLOW } else { LIT };
            out.push(Vert {
                pos: [w.x, w.y, w.z, kind],
                nrm: n.to_array(),
                rgba: [rgb[0], rgb[1], rgb[2], 255],
            });
        }
    }
}

const VERT_BYTES: u64 = std::mem::size_of::<Vert>() as u64;

impl Renderer {
    /// `layout` is the world's pipeline layout (globals, then the shadow map), so the shader can share them.
    pub fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        layout: &wgpu::PipelineLayout,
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
                    targets: &[blend.clone()],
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
                cache: None,
            })
        };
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
            hand: (0, 0),
            preview: (0, 0),
        }
    }

    /// Copy this frame's triangles to the GPU. The buffer grows when a frame needs more room.
    pub fn upload(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, frame: &Frame) {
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
            queue.write_buffer(&self.buffer, 0, bytemuck::cast_slice(&frame.world));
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
    pub fn draw<'a>(&'a self, pass: &mut wgpu::RenderPass<'a>) {
        let (w, _) = self.counts;
        if w == 0 {
            return;
        }
        pass.set_vertex_buffer(0, self.buffer.slice(..));
        pass.set_pipeline(&self.world);
        pass.draw(0..w, 0..1);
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
        ps.add(Particle {
            pos: Vec3::ZERO,
            vel: Vec3::Y,
            life: 0.5,
            max: 0.5,
            size: 0.1,
            rgb: [1, 1, 1],
            gravity: 0.0,
            drag: 0.0,
            glow: false,
        });
        ps.step(0.25);
        assert_eq!(ps.list.len(), 1);
        ps.step(0.3);
        assert!(ps.list.is_empty());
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
