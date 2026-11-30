//! Glass panes: one translucent pass after the solid world and before water.
//! Chunks are drawn back to front by the distance from the camera to each chunk's box. Inside a chunk with
//! fewer than `SORT_LIMIT` quads, the quads are sorted by their centre too (when the camera has moved).
//! Bigger chunks keep the mesher's order. The shader is glass.wgsl.
use crate::{make_pipeline, Vertex};
use std::collections::HashMap;
use std::time::Instant;
use terrane_core::{
    block::{COLORS, GLASS},
    fine::distance_to_box,
    ChunkPos, CS,
};
use wgpu::util::DeviceExt;

/// Chunks with fewer glass quads than this get their quads sorted too.
const SORT_LIMIT: usize = 2000;
/// A chunk's quads are sorted again once the camera has moved this many blocks since the last sort.
const RESORT_MOVE: f32 = 0.75;
/// Chunks farther than this from the camera keep their last order (the error cannot be seen).
const SORT_RANGE: f32 = 96.0;

/// Unpack the mesher's glass quads into triangles in world space (6 vertices a quad).
pub fn vertices(pos: ChunkPos, quads: &[u64]) -> Vec<Vertex> {
    let cell = pos.cell() as f32;
    let (ox, oy, oz) = pos.origin();
    let origin = [ox as f32, oy as f32, oz as f32];
    let rgb = COLORS[GLASS as usize];
    let mut out = Vec::with_capacity(quads.len() * 6);
    for &q in quads {
        let mut base = [
            (q & 63) as f32,
            ((q >> 6) & 63) as f32,
            ((q >> 12) & 63) as f32,
        ];
        let (w, h) = ((((q >> 18) & 31) + 1) as f32, (((q >> 23) & 31) + 1) as f32);
        let face = ((q >> 28) & 7) as usize;
        let d = face / 2;
        let (u, v) = ((d + 1) % 3, (d + 2) % 3);
        if face % 2 == 0 {
            base[d] += 1.0;
        }
        let color = [rgb[0], rgb[1], rgb[2], face as u8];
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

/// Centre of the quad that starts at `quad[0]`: the middle of its first and third vertices.
fn centre(quad: &[Vertex]) -> [f32; 3] {
    let (a, b) = (quad[0].pos, quad[2].pos);
    [
        (a[0] + b[0]) * 0.5,
        (a[1] + b[1]) * 0.5,
        (a[2] + b[2]) * 0.5,
    ]
}

fn dist2(a: [f32; 3], b: [f32; 3]) -> f32 {
    (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)
}

/// Sort a chunk's quads far to near from `cam`. Returns whether the order changed.
fn sort_quads(verts: &mut [Vertex], cam: [f32; 3]) {
    let mut keyed: Vec<(f32, usize)> = verts
        .chunks_exact(6)
        .enumerate()
        .map(|(i, q)| (dist2(centre(q), cam), i))
        .collect();
    keyed.sort_by(|a, b| b.0.total_cmp(&a.0));
    let old = verts.to_vec();
    for (slot, (_, from)) in keyed.into_iter().enumerate() {
        verts[slot * 6..slot * 6 + 6].copy_from_slice(&old[from * 6..from * 6 + 6]);
    }
}

struct Chunk {
    buffer: wgpu::Buffer,
    /// CPU copy in the order currently on the GPU.
    verts: Vec<Vertex>,
    min: [f32; 3],
    max: [f32; 3],
    sorted_at: Option<[f32; 3]>,
}

pub struct Renderer {
    pipeline: wgpu::RenderPipeline,
    chunks: HashMap<ChunkPos, Chunk>,
    /// Chunk keys far to near of the camera, from the last `prepare`.
    order: Vec<ChunkPos>,
    /// Microseconds the last `prepare` spent sorting, for the bench line.
    pub sort_micros: u32,
}

impl Renderer {
    pub fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        globals: &wgpu::BindGroupLayout,
    ) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("glass"),
            source: wgpu::ShaderSource::Wgsl(include_str!("glass.wgsl").into()),
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("glass"),
            bind_group_layouts: &[globals],
            push_constant_ranges: &[],
        });
        let attrs = wgpu::vertex_attr_array![0 => Float32x3, 1 => Unorm8x4];
        let vertex_layout = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &attrs,
        };
        let targets = [Some(wgpu::ColorTargetState {
            format,
            blend: Some(wgpu::BlendState::ALPHA_BLENDING),
            write_mask: wgpu::ColorWrites::ALL,
        })];
        // Depth write off, compare Less; culling stays off (the default), so both sides show.
        let pipeline = make_pipeline(
            device,
            &layout,
            &shader,
            &targets,
            "glass",
            "vs_glass",
            "fs_glass",
            &[vertex_layout],
            false,
            wgpu::CompareFunction::Less,
        );
        Self {
            pipeline,
            chunks: HashMap::new(),
            order: Vec::new(),
            sort_micros: 0,
        }
    }

    /// Replace a chunk's glass. An empty list removes it.
    pub fn upload(&mut self, device: &wgpu::Device, pos: ChunkPos, verts: Vec<Vertex>) {
        if verts.is_empty() {
            self.chunks.remove(&pos);
            return;
        }
        let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("glass chunk"),
            contents: bytemuck::cast_slice(&verts),
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        });
        let (ox, oy, oz) = pos.origin();
        let size = (CS as i32 * pos.cell()) as f32;
        let min = [ox as f32, oy as f32, oz as f32];
        let max = [min[0] + size, min[1] + size, min[2] + size];
        self.chunks.insert(
            pos,
            Chunk {
                buffer,
                verts,
                min,
                max,
                sorted_at: None,
            },
        );
    }

    pub fn remove(&mut self, pos: ChunkPos) {
        self.chunks.remove(&pos);
    }

    /// Order the chunks far to near and re-sort the quads of nearby small chunks. Call before the pass.
    pub fn prepare(&mut self, queue: &wgpu::Queue, cam: [f32; 3]) {
        let start = Instant::now();
        let mut keyed: Vec<(f32, ChunkPos)> = self
            .chunks
            .iter()
            .map(|(p, c)| (distance_to_box(cam, c.min, c.max), *p))
            .collect();
        keyed.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (dist, pos) in &keyed {
            let c = self.chunks.get_mut(pos).expect("key just listed");
            let few = c.verts.len() / 6 < SORT_LIMIT;
            let moved = c
                .sorted_at
                .is_none_or(|s| dist2(s, cam) > RESORT_MOVE * RESORT_MOVE);
            if few && moved && *dist < SORT_RANGE {
                sort_quads(&mut c.verts, cam);
                queue.write_buffer(&c.buffer, 0, bytemuck::cast_slice(&c.verts));
                c.sorted_at = Some(cam);
            }
        }
        self.order = keyed.into_iter().map(|(_, p)| p).collect();
        self.sort_micros = start.elapsed().as_micros().min(u32::MAX as u128) as u32;
    }

    /// Draw far to near. The caller has bound group 0 (globals).
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.order.is_empty() {
            return;
        }
        pass.set_pipeline(&self.pipeline);
        for pos in &self.order {
            if let Some(c) = self.chunks.get(pos) {
                pass.set_vertex_buffer(0, c.buffer.slice(..));
                pass.draw(0..c.verts.len() as u32, 0..1);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad_at(x: f32) -> [Vertex; 6] {
        let v = |px: f32| Vertex {
            pos: [px, 0.0, 0.0],
            color: [0; 4],
        };
        [v(x), v(x), v(x + 1.0), v(x), v(x + 1.0), v(x)]
    }

    #[test]
    fn glass_shader_parses_and_validates() {
        let module = wgpu::naga::front::wgsl::parse_str(include_str!("glass.wgsl"))
            .expect("glass.wgsl does not parse");
        wgpu::naga::valid::Validator::new(
            wgpu::naga::valid::ValidationFlags::all(),
            wgpu::naga::valid::Capabilities::empty(),
        )
        .validate(&module)
        .expect("glass.wgsl does not validate");
    }

    #[test]
    fn quads_sort_far_to_near() {
        let mut v: Vec<Vertex> = Vec::new();
        for x in [2.0, 30.0, 10.0] {
            v.extend_from_slice(&quad_at(x));
        }
        sort_quads(&mut v, [0.0, 0.0, 0.0]);
        let xs: Vec<f32> = v.chunks(6).map(|q| q[0].pos[0]).collect();
        assert_eq!(xs, vec![30.0, 10.0, 2.0]);
    }

    #[test]
    fn a_pane_unpacks_to_two_triangles() {
        // x=1,y=2,z=3, a 1x1 face 0 (+x) quad.
        let q: u64 = 1 | (2 << 6) | (3 << 12);
        let v = vertices(ChunkPos::new(0, 0, 0, 0), &[q]);
        assert_eq!(v.len(), 6);
        assert!(v.iter().all(|p| p.pos[0] == 2.0));
    }
}
