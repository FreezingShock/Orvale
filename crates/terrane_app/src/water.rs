//! Water and seabed props, drawn in their own pass after the solid world.
//! The surface is a translucent sheet; the props are rocks and seagrass built from fine voxels, a tenth
//! of a block each. Shaders live in water.wgsl. The mesher's water quads and the core's prop placements
//! come in through `water_vertices` and `prop_vertices`; the chunk's solid faces stay in `Vertex` as before.
use crate::{make_pipeline, Vertex};
use std::collections::HashMap;
use std::time::Instant;
use terrane_core::{
    block::COLORS,
    noise::rand,
    seabed::{Kind, Prop},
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
        let color = [depth, 0, 0, face as u8];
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

/// One fine voxel in a prop model: its colour and how far up the blade it is.
#[derive(Clone, Copy)]
struct Cell {
    color: [u8; 3],
    sway: f32,
}

/// Triangles for every prop in a chunk, in world space.
pub fn prop_vertices(props: &[Prop]) -> Vec<PropVertex> {
    let mut out = Vec::new();
    for p in props {
        let cells = match p.kind {
            Kind::Rock => rock(p.seed),
            Kind::Seagrass => seagrass(p.seed),
        };
        emit(&cells, p.base, &mut out);
    }
    out
}

/// A rock: a lumpy ellipsoid, sitting on the seabed, in one of three stone colours.
fn rock(seed: u32) -> HashMap<(i32, i32, i32), Cell> {
    let s = seed as u64;
    let r = 0.20 + 0.15 * rand(s, 0, 1); // radius in blocks
    let (rx, ry) = (r / FINE, r * 0.8 / FINE); // radius in fine voxels, across and up
    let ny = ry.ceil() as i32;
    let nx = rx.ceil() as i32;
    let stone = [COLORS[4], COLORS[5], COLORS[8]]; // Stone, DarkStone, Cobble
    let base = stone[(rand(s, 0, 2) * 3.0) as usize % 3];
    let mut cells = HashMap::new();
    for j in -ny..=ny {
        for k in -nx..=nx {
            for i in -nx..=nx {
                let (x, y, z) = (i as f32, j as f32, k as f32);
                let d = (x / rx).powi(2) + (y / ry).powi(2) + (z / rx).powi(2);
                // Lumpy edge: each voxel nudges the surface a little in or out.
                let lump = (rand(s, i * 31 + k, j * 17 + 5) - 0.5) * 0.35;
                if d + lump >= 1.0 {
                    continue;
                }
                let shade = 0.94 + 0.12 * rand(s ^ 9, i * 13 + k, j * 7 + 3);
                let color = [
                    (base[0] as f32 * shade).min(255.0) as u8,
                    (base[1] as f32 * shade).min(255.0) as u8,
                    (base[2] as f32 * shade).min(255.0) as u8,
                ];
                cells.insert((i, j, k), Cell { color, sway: 0.0 });
            }
        }
    }
    // Shift the rock up so its lowest voxel sits exactly on the seabed (y index 0).
    let lowest = cells.keys().map(|k| k.1).min().unwrap_or(0);
    cells
        .into_iter()
        .map(|((i, j, k), c)| ((i, j - lowest, k), c))
        .collect()
}

/// A clump of seagrass: three blades, one voxel wide, that bend toward the top.
fn seagrass(seed: u32) -> HashMap<(i32, i32, i32), Cell> {
    let s = seed as u64;
    let mut cells = HashMap::new();
    for b in 0..3u64 {
        let root_i = (rand(s ^ (b + 11), 1, 0) * 5.0) as i32 - 2;
        let root_k = (rand(s ^ (b + 21), 0, 1) * 5.0) as i32 - 2;
        let height = 10 + (rand(s ^ (b + 31), 2, 2) * 9.0) as i32; // 1 to 2 blocks tall
        let lean = rand(s ^ (b + 41), 3, 3) - 0.5;
        for j in 0..height {
            let t = j as f32 / height as f32;
            // Bends: the top moves sideways by up to about two voxels.
            let bend = (lean * 2.0 * t * t).round() as i32;
            let tint = t * 0.5;
            let base_green = [63.0, 154.0, 52.0];
            let tip_green = [111.0, 191.0, 74.0];
            let color = [
                (base_green[0] + (tip_green[0] - base_green[0]) * tint) as u8,
                (base_green[1] + (tip_green[1] - base_green[1]) * tint) as u8,
                (base_green[2] + (tip_green[2] - base_green[2]) * tint) as u8,
            ];
            cells.insert((root_i + bend, j, root_k), Cell { color, sway: t });
        }
    }
    cells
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
    clock: wgpu::Buffer,
    clock_bind: wgpu::BindGroup,
    start: Instant,
    water_chunks: HashMap<ChunkPos, (wgpu::Buffer, u32)>,
    prop_chunks: HashMap<ChunkPos, (wgpu::Buffer, u32)>,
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

        Self {
            surface,
            props,
            clock,
            clock_bind,
            start: Instant::now(),
            water_chunks: HashMap::new(),
            prop_chunks: HashMap::new(),
        }
    }

    /// Replace a chunk's water and props. An empty list removes that part.
    pub fn upload(&mut self, device: &wgpu::Device, pos: ChunkPos, extra: &Extra) {
        put(device, &mut self.water_chunks, pos, &extra.water);
        put(device, &mut self.prop_chunks, pos, &extra.props);
    }

    pub fn remove(&mut self, pos: ChunkPos) {
        self.water_chunks.remove(&pos);
        self.prop_chunks.remove(&pos);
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
