//! Water and seabed props, drawn in their own pass after the solid world.
//! The surface is a translucent sheet; the props are rocks and seagrass built from fine voxels, a tenth
//! of a block each. Shaders live in water.wgsl. The mesher's water quads and the core's prop placements
//! come in through `water_vertices` and `prop_vertices`; the chunk's solid faces stay in `Vertex` as before.
use crate::{make_pipeline, Vertex};
use std::collections::HashMap;
use std::time::Instant;
use terrane_core::{
    block::COLORS,
    seabed::{self, Prop},
    ChunkPos,
};
use wgpu::util::DeviceExt;

/// One fine voxel, in blocks: a tenth of a block.
const FINE: f32 = 0.1;

/// A fine-voxel vertex for props. `sway` is 0 at a blade's root and 1 at its tip; rocks use 0.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct PropVertex {
    pub pos: [f32; 3],
    pub color: [u8; 4], // rgb, then the face direction 0..5 in alpha, as in `Vertex`
    pub sway: f32,
}

/// One corner of a light-shaft strip. `top` is where the shaft meets the surface. `p` is: across the strip
/// (-1 or 1), along it (0 at the surface, 1 at the bottom), its length in blocks, and a 0..1 seed.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct ShaftVertex {
    pub top: [f32; 3],
    pub p: [f32; 4],
}

/// Most shafts one chunk may hold.
const MAX_SHAFTS: usize = 64;
/// One surface cell in this many starts a shaft.
const SHAFT_ONE_IN: u32 = 18;
/// Water this shallow gets no shafts; they would be stubs.
const SHAFT_MIN_DEPTH: u8 = 3;
/// Longest a shaft is drawn, in blocks. Past this the murk has swallowed it anyway.
const SHAFT_MAX_LEN: f32 = 22.0;
/// The surface sits this far below the top of its block (`WATER_DROP` in water.wgsl).
const WATER_DROP: f32 = 0.12;

fn hash2(x: i32, z: i32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (z as u32).wrapping_mul(0x85EB_CA77);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^ (h >> 15)
}

/// Light shafts for a chunk, read off its surface quads. A cell starts one when its own coordinates hash
/// into the 1-in-N window, so the result depends on the world position only: no neighbours, no load order.
/// Only full-detail chunks get shafts; a far chunk's cells are too coarse to read as a beam.
pub fn shaft_vertices(pos: ChunkPos, water: &[Vertex]) -> Vec<ShaftVertex> {
    let mut out = Vec::new();
    if pos.cell() != 1 {
        return out;
    }
    'quads: for quad in water.chunks_exact(6) {
        let c = quad[0].color;
        // Face 2 is the upward face, the surface seen from below.
        if c[3] != 2 || c[0] < SHAFT_MIN_DEPTH {
            continue;
        }
        let (mut x0, mut x1, mut z0, mut z1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
        for v in quad {
            x0 = x0.min(v.pos[0]);
            x1 = x1.max(v.pos[0]);
            z0 = z0.min(v.pos[2]);
            z1 = z1.max(v.pos[2]);
        }
        let y = quad[0].pos[1] - WATER_DROP;
        let len = (c[0] as f32).min(SHAFT_MAX_LEN);
        for ix in x0.round() as i32..x1.round() as i32 {
            for iz in z0.round() as i32..z1.round() as i32 {
                let h = hash2(ix, iz);
                if h % SHAFT_ONE_IN != 0 {
                    continue;
                }
                if out.len() >= MAX_SHAFTS * 6 {
                    break 'quads;
                }
                let r = |shift: u32| ((h >> shift) & 255) as f32 / 255.0;
                let top = [
                    ix as f32 + 0.15 + 0.7 * r(8),
                    y,
                    iz as f32 + 0.15 + 0.7 * r(16),
                ];
                let seed = r(24);
                let l = len * (0.6 + 0.4 * r(4));
                let corner = |side: f32, along: f32| ShaftVertex {
                    top,
                    p: [side, along, l, seed],
                };
                out.extend_from_slice(&[
                    corner(-1.0, 0.0),
                    corner(1.0, 0.0),
                    corner(1.0, 1.0),
                    corner(-1.0, 0.0),
                    corner(1.0, 1.0),
                    corner(-1.0, 1.0),
                ]);
            }
        }
    }
    out
}

/// What a chunk sends besides its solid faces.
#[derive(Default)]
pub struct Extra {
    pub water: Vec<Vertex>,
    pub props: Vec<PropVertex>,
}

/// Unpack the water quads of a chunk. The colour carries the depth in red and the face in alpha.
pub fn water_vertices(pos: ChunkPos, quads: &[u64]) -> Vec<Vertex> {
    let cell = pos.cell() as f32;
    let (ox, oy, oz) = pos.origin();
    let origin = [ox as f32, oy as f32, oz as f32];
    let mut out = Vec::with_capacity(quads.len() * 6);
    for &q in quads {
        let mut base = [
            (q & 63) as f32,
            ((q >> 6) & 63) as f32,
            ((q >> 12) & 63) as f32,
        ];
        let (w, h) = ((((q >> 18) & 31) + 1) as f32, (((q >> 23) & 31) + 1) as f32);
        let face = ((q >> 28) & 7) as usize;
        let depth = ((q >> 40) & 255) as u8;
        let d = face / 2;
        let (u, v) = ((d + 1) % 3, (d + 2) % 3);
        if face % 2 == 0 {
            base[d] += 1.0;
        }
        // Green channel: 255 on shore water (land beside it), which is the only water with foam.
        let shore = if (q >> 48) & 1 == 1 { 255 } else { 0 };
        let color = [depth, shore, 0, face as u8];
        let corner = |a: f32, b: f32| {
            let mut p = base;
            p[u] += w * a;
            p[v] += h * b;
            Vertex {
                pos: [
                    origin[0] + p[0] * cell,
                    origin[1] + p[1] * cell,
                    origin[2] + p[2] * cell,
                ],
                color,
            }
        };
        out.extend_from_slice(&[
            corner(0.0, 0.0),
            corner(1.0, 0.0),
            corner(1.0, 1.0),
            corner(0.0, 0.0),
            corner(1.0, 1.0),
            corner(0.0, 1.0),
        ]);
    }
    out
}

/// One fine voxel as the renderer needs it: its colour and how far up the blade it is.
#[derive(Clone, Copy)]
struct Cell {
    color: [u8; 3],
    sway: f32,
}

/// Triangles for every prop in a chunk, in world space. The shapes are data from `terrane_core`.
pub fn prop_vertices(props: &[Prop]) -> Vec<PropVertex> {
    let mut out = Vec::new();
    for p in props {
        let cells: HashMap<(i32, i32, i32), Cell> = seabed::shape(p.kind, p.seed)
            .into_iter()
            .map(|v| {
                let c = COLORS[v.block as usize];
                let color = [
                    shade(c[0], v.shade),
                    shade(c[1], v.shade),
                    shade(c[2], v.shade),
                ];
                (
                    (v.at[0], v.at[1], v.at[2]),
                    Cell {
                        color,
                        sway: v.sway,
                    },
                )
            })
            .collect();
        emit(&cells, p.base, &mut out);
    }
    out
}

fn shade(c: u8, s: f32) -> u8 {
    (c as f32 * s).clamp(0.0, 255.0) as u8
}

/// Two triangles for every face of a voxel that has no voxel beside it. Positions are base plus
/// the voxel corner times FINE. Faces inside the model are skipped, so a rock costs its surface only.
fn emit(cells: &HashMap<(i32, i32, i32), Cell>, base: [f32; 3], out: &mut Vec<PropVertex>) {
    for (&(i, j, k), cell) in cells {
        for face in 0..6usize {
            let d = face / 2;
            let sign = if face % 2 == 0 { 1 } else { -1 };
            let mut nb = [i, j, k];
            nb[d] += sign;
            if cells.contains_key(&(nb[0], nb[1], nb[2])) {
                continue;
            }
            let mut o = [i as f32, j as f32, k as f32];
            if sign > 0 {
                o[d] += 1.0;
            }
            let (u, v) = ((d + 1) % 3, (d + 2) % 3);
            let color = [cell.color[0], cell.color[1], cell.color[2], face as u8];
            let corner = |a: f32, b: f32| {
                let mut p = o;
                p[u] += a;
                p[v] += b;
                PropVertex {
                    pos: [
                        base[0] + p[0] * FINE,
                        base[1] + p[1] * FINE,
                        base[2] + p[2] * FINE,
                    ],
                    color,
                    sway: cell.sway,
                }
            };
            out.extend_from_slice(&[
                corner(0.0, 0.0),
                corner(1.0, 0.0),
                corner(1.0, 1.0),
                corner(0.0, 0.0),
                corner(1.0, 1.0),
                corner(0.0, 1.0),
            ]);
        }
    }
}

/// Per-chunk buffers and the two pipelines for this pass.
pub struct Renderer {
    surface: wgpu::RenderPipeline,
    props: wgpu::RenderPipeline,
    shafts: wgpu::RenderPipeline,
    clock: wgpu::Buffer,
    clock_bind: wgpu::BindGroup,
    start: Instant,
    water_chunks: HashMap<ChunkPos, (wgpu::Buffer, u32)>,
    prop_chunks: HashMap<ChunkPos, (wgpu::Buffer, u32)>,
    shaft_chunks: HashMap<ChunkPos, (wgpu::Buffer, u32)>,
}

impl Renderer {
    /// `globals` and `shadow` are the same bind group layouts the world pipeline uses, so the
    /// water binds the same buffers.
    pub fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        globals: &wgpu::BindGroupLayout,
        shadow: &wgpu::BindGroupLayout,
    ) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("water"),
            source: wgpu::ShaderSource::Wgsl(include_str!("water.wgsl").into()),
        });
        let clock_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("water clock"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("water"),
            bind_group_layouts: &[globals, shadow, &clock_layout],
            push_constant_ranges: &[],
        });
        let clock = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("water clock"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let clock_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("water clock"),
            layout: &clock_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: clock.as_entire_binding(),
            }],
        });

        let surface_attrs = wgpu::vertex_attr_array![0 => Float32x3, 1 => Unorm8x4];
        let surface_layout = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &surface_attrs,
        };
        let surface_targets = [Some(wgpu::ColorTargetState {
            format,
            blend: Some(wgpu::BlendState::ALPHA_BLENDING),
            write_mask: wgpu::ColorWrites::ALL,
        })];
        let surface = make_pipeline(
            device,
            &layout,
            &shader,
            &surface_targets,
            "water surface",
            "vs_surface",
            "fs_surface",
            &[surface_layout],
            false,
            wgpu::CompareFunction::Less,
        );

        let prop_attrs = wgpu::vertex_attr_array![0 => Float32x3, 1 => Unorm8x4, 2 => Float32];
        let prop_layout = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<PropVertex>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &prop_attrs,
        };
        let prop_targets = [Some(wgpu::ColorTargetState {
            format,
            blend: Some(wgpu::BlendState::REPLACE),
            write_mask: wgpu::ColorWrites::ALL,
        })];
        let props = make_pipeline(
            device,
            &layout,
            &shader,
            &prop_targets,
            "seabed props",
            "vs_prop",
            "fs_prop",
            &[prop_layout],
            true,
            wgpu::CompareFunction::Less,
        );

        let shaft_attrs = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x4];
        let shaft_layout = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<ShaftVertex>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &shaft_attrs,
        };
        // Additive: the light adds to whatever is behind it. Depth is tested (the seabed cuts a shaft off)
        // but not written.
        let additive = wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::One,
            dst_factor: wgpu::BlendFactor::One,
            operation: wgpu::BlendOperation::Add,
        };
        let shaft_targets = [Some(wgpu::ColorTargetState {
            format,
            blend: Some(wgpu::BlendState {
                color: additive,
                alpha: additive,
            }),
            write_mask: wgpu::ColorWrites::ALL,
        })];
        let shafts = make_pipeline(
            device,
            &layout,
            &shader,
            &shaft_targets,
            "light shafts",
            "vs_shaft",
            "fs_shaft",
            &[shaft_layout],
            false,
            wgpu::CompareFunction::Less,
        );

        Self {
            surface,
            props,
            shafts,
            clock,
            clock_bind,
            start: Instant::now(),
            water_chunks: HashMap::new(),
            prop_chunks: HashMap::new(),
            shaft_chunks: HashMap::new(),
        }
    }

    /// Replace a chunk's water and props. An empty list removes that part.
    pub fn upload(&mut self, device: &wgpu::Device, pos: ChunkPos, extra: &Extra) {
        put(device, &mut self.water_chunks, pos, &extra.water);
        put(device, &mut self.prop_chunks, pos, &extra.props);
        put(
            device,
            &mut self.shaft_chunks,
            pos,
            &shaft_vertices(pos, &extra.water),
        );
    }

    pub fn remove(&mut self, pos: ChunkPos) {
        self.water_chunks.remove(&pos);
        self.prop_chunks.remove(&pos);
        self.shaft_chunks.remove(&pos);
    }

    /// Draw props, then the surface. The caller has bound groups 0 (globals) and 1 (shadow).
    pub fn draw(&self, queue: &wgpu::Queue, pass: &mut wgpu::RenderPass<'_>) {
        let t = self.start.elapsed().as_secs_f32();
        queue.write_buffer(&self.clock, 0, bytemuck::bytes_of(&[t, 0.0, 0.0, 0.0f32]));
        pass.set_bind_group(2, &self.clock_bind, &[]);
        pass.set_pipeline(&self.props);
        for (buffer, count) in self.prop_chunks.values() {
            pass.set_vertex_buffer(0, buffer.slice(..));
            pass.draw(0..*count, 0..1);
        }
        pass.set_pipeline(&self.surface);
        for (buffer, count) in self.water_chunks.values() {
            pass.set_vertex_buffer(0, buffer.slice(..));
            pass.draw(0..*count, 0..1);
        }
        // Light shafts last. The vertex shader drops them all unless the eye is underwater.
        pass.set_pipeline(&self.shafts);
        for (buffer, count) in self.shaft_chunks.values() {
            pass.set_vertex_buffer(0, buffer.slice(..));
            pass.draw(0..*count, 0..1);
        }
    }
}

fn put<T: bytemuck::Pod>(
    device: &wgpu::Device,
    map: &mut HashMap<ChunkPos, (wgpu::Buffer, u32)>,
    pos: ChunkPos,
    verts: &[T],
) {
    if verts.is_empty() {
        map.remove(&pos);
        return;
    }
    let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: None,
        contents: bytemuck::cast_slice(verts),
        usage: wgpu::BufferUsages::VERTEX,
    });
    map.insert(pos, (buffer, verts.len() as u32));
}

#[cfg(test)]
mod tests {
    use super::*;
    use terrane_core::seabed::Kind;

    #[test]
    fn water_shader_parses_and_validates() {
        let module = wgpu::naga::front::wgsl::parse_str(include_str!("water.wgsl"))
            .expect("water.wgsl does not parse");
        wgpu::naga::valid::Validator::new(
            wgpu::naga::valid::ValidationFlags::all(),
            wgpu::naga::valid::Capabilities::empty(),
        )
        .validate(&module)
        .expect("water.wgsl does not validate");
    }

    #[test]
    fn shafts_are_deterministic_bounded_and_whole() {
        let pos = ChunkPos::new(0, 0, 0, 0);
        // A 32 x 32 sheet of deep water, one quad per cell, top face (2) with depth 10 in red.
        let mut water = Vec::new();
        for x in 0..32 {
            for z in 0..32 {
                let c = [10, 0, 0, 2];
                for (a, b) in [(0, 0), (1, 0), (1, 1), (0, 0), (1, 1), (0, 1)] {
                    water.push(Vertex {
                        pos: [(x + a) as f32, 48.0, (z + b) as f32],
                        color: c,
                    });
                }
            }
        }
        let a = shaft_vertices(pos, &water);
        let b = shaft_vertices(pos, &water);
        assert!(!a.is_empty());
        assert_eq!(a.len() % 6, 0);
        assert!(a.len() <= MAX_SHAFTS * 6);
        assert_eq!(a.len(), b.len());
        assert!(a.iter().zip(&b).all(|(p, q)| p.top == q.top && p.p == q.p));
        // Shallow water gets none.
        let shallow: Vec<Vertex> = water
            .iter()
            .map(|v| Vertex {
                color: [1, 0, 0, 2],
                ..*v
            })
            .collect();
        assert!(shaft_vertices(pos, &shallow).is_empty());
    }

    #[test]
    fn props_make_whole_triangles() {
        for seed in 0..50u32 {
            let rock = prop_vertices(&[Prop {
                kind: Kind::Rock,
                base: [0.0; 3],
                seed,
            }]);
            let grass = prop_vertices(&[Prop {
                kind: Kind::Seagrass,
                base: [0.0; 3],
                seed,
            }]);
            assert_eq!(rock.len() % 3, 0);
            assert_eq!(grass.len() % 3, 0);
            assert!(!rock.is_empty() && !grass.is_empty());
        }
    }

    #[test]
    fn a_rock_sits_on_the_seabed() {
        let v = prop_vertices(&[Prop {
            kind: Kind::Rock,
            base: [0.0, 5.0, 0.0],
            seed: 3,
        }]);
        let lowest = v.iter().map(|p| p.pos[1]).fold(f32::MAX, f32::min);
        assert!((lowest - 5.0).abs() < 1e-4, "lowest vertex at {lowest}");
    }
}
