//! Glass blocks (roadmap S5): see-through panes, drawn translucent after the opaque world and the water.
//! The mesher's glass quads come in through `vertices`, one list per chunk, in the same `Vertex` layout as the
//! water surface. Shaders are in water.wgsl (`vs_glass`, `fs_glass`). Depth is tested but not written, and
//! chunks are drawn back to front. Inside one chunk the panes are not sorted; they are small and rarely overlap.
use crate::mesh::{corner_light, lit, Vertex};
use std::collections::BTreeMap;
use terrane_core::{block::BlockId, ChunkPos, CS};
use wgpu::util::DeviceExt;

/// The translucent shaped faces of one chunk (glass panes): one rectangle per box face, in world space, in the glass
/// pass's layout. Each vertex's alpha is its face, as for the quads above. Colour is the block's own.
pub fn shaped_vertices(
    pos: ChunkPos,
    faces: &[terrane_core::mesh::ShapeFace],
    color_of: fn(BlockId) -> [u8; 3],
) -> Vec<Vertex> {
    let cell = pos.cell() as f32;
    let (ox, oy, oz) = pos.origin();
    let origin = [ox as f32, oy as f32, oz as f32];
    let mut out = Vec::with_capacity(faces.len() * 6);
    for f in faces {
        let rgb = color_of(f.block);
        let d = usize::from(f.face / 2);
        let (u, v) = ((d + 1) % 3, (d + 2) % 3);
        let corner = |a: f32, b: f32| {
            let mut p = [
                f32::from(f.cell[0]),
                f32::from(f.cell[1]),
                f32::from(f.cell[2]),
            ];
            p[d] += f32::from(f.at) / 16.0;
            p[u] += (f32::from(f.rect[0]) + a * f32::from(f.rect[2] - f.rect[0])) / 16.0;
            p[v] += (f32::from(f.rect[1]) + b * f32::from(f.rect[3] - f.rect[1])) / 16.0;
            Vertex {
                pos: [
                    origin[0] + p[0] * cell,
                    origin[1] + p[1] * cell,
                    origin[2] + p[2] * cell,
                ],
                color: [rgb[0], rgb[1], rgb[2], f.face],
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

/// Glass quads of one chunk as triangles in world space. Each quad is packed like the mesher's other quads.
/// The alpha of a vertex is its face (0 to 5), as in the solid vertices; the colour is the glass block's colour.
pub fn vertices(
    pos: ChunkPos,
    quads: &[u64],
    light: Option<&[u8]>,
    color_of: fn(BlockId) -> [u8; 3],
) -> Vec<Vertex> {
    let cell = pos.cell() as f32;
    let (ox, oy, oz) = pos.origin();
    let origin = [ox as f32, oy as f32, oz as f32];
    let mut out = Vec::with_capacity(quads.len() * 6);
    for &q in quads {
        let rgb = color_of(((q >> 32) & 0xffff) as BlockId);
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
        let corner = |a: f32, b: f32| {
            let mut p = base;
            p[u] += w * a;
            p[v] += h * b;
            // Baked block light (TERRANE_BLOCK_LIGHT), taken at this corner like the solid faces.
            let rgb = match light {
                Some(l) => lit(
                    rgb,
                    corner_light(l, base, u, v, d, face % 2 == 0, p[u], p[v]),
                ),
                None => rgb,
            };
            Vertex {
                pos: [
                    origin[0] + p[0] * cell,
                    origin[1] + p[1] * cell,
                    origin[2] + p[2] * cell,
                ],
                color: [rgb[0], rgb[1], rgb[2], face as u8],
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

/// Centre of a chunk in world units, for sorting chunks back to front.
fn centre(pos: ChunkPos) -> [f32; 3] {
    let (ox, oy, oz) = pos.origin();
    let half = CS as f32 * pos.cell() as f32 * 0.5;
    [ox as f32 + half, oy as f32 + half, oz as f32 + half]
}

/// The glass pass: one pipeline and one vertex buffer per chunk that has glass.
pub struct Pass {
    pipeline: wgpu::RenderPipeline,
    chunks: BTreeMap<ChunkPos, (wgpu::Buffer, u32)>,
}

impl Pass {
    /// `layout` and `shader` are the water's: group 0 holds the globals and group 1 the sun's shadow, unused here.
    pub fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        layout: &wgpu::PipelineLayout,
        shader: &wgpu::ShaderModule,
    ) -> Self {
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
        let pipeline = crate::render::make_pipeline(
            device,
            layout,
            shader,
            &targets,
            "glass",
            "vs_glass",
            "fs_glass",
            &[vertex_layout],
            false,
            wgpu::CompareFunction::Less,
            None,
        );
        Self {
            pipeline,
            chunks: BTreeMap::new(),
        }
    }

    /// Replace a chunk's glass. An empty list removes it.
    /// Whether any chunk holds glass.
    pub fn any(&self) -> bool {
        !self.chunks.is_empty()
    }

    pub fn upload(&mut self, device: &wgpu::Device, pos: ChunkPos, verts: &[Vertex]) {
        if verts.is_empty() {
            self.chunks.remove(&pos);
            return;
        }
        let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("glass"),
            contents: bytemuck::cast_slice(verts),
            usage: wgpu::BufferUsages::VERTEX,
        });
        self.chunks.insert(pos, (buffer, verts.len() as u32));
    }

    pub fn remove(&mut self, pos: ChunkPos) {
        self.chunks.remove(&pos);
    }

    pub fn clear(&mut self) {
        self.chunks.clear();
    }

    /// Draws every chunk's glass, farthest chunk first, from the camera at `cam`.
    pub fn draw(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        cam: [f32; 3],
        gate: &dyn Fn(ChunkPos) -> Option<u32>,
    ) {
        if self.chunks.is_empty() {
            return;
        }
        let dist2 = |p: &ChunkPos| {
            let c = centre(*p);
            (c[0] - cam[0]).powi(2) + (c[1] - cam[1]).powi(2) + (c[2] - cam[2]).powi(2)
        };
        let mut order: Vec<(f32, u32, &(wgpu::Buffer, u32))> = self
            .chunks
            .iter()
            .filter_map(|(p, b)| Some((dist2(p), gate(*p)?, b)))
            .collect();
        order.sort_by(|a, b| b.0.total_cmp(&a.0));
        pass.set_pipeline(&self.pipeline);
        for (_, code, (buffer, count)) in order {
            pass.set_vertex_buffer(0, buffer.slice(..));
            pass.draw(0..*count, code..code + 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A packed quad: position, width and height minus one, face, and block, as the mesher packs them.
    fn quad(x: u64, y: u64, z: u64, w: u64, h: u64, face: u64) -> u64 {
        x | (y << 6) | (z << 12) | ((w - 1) << 18) | ((h - 1) << 23) | (face << 28)
    }

    #[test]
    fn a_quad_is_two_triangles_with_its_face_in_alpha() {
        let v = vertices(
            ChunkPos::new(0, 0, 1, 0),
            &[quad(3, 4, 5, 2, 3, 2)],
            None,
            |_| [9, 8, 7],
        );
        assert_eq!(v.len(), 6);
        assert!(v.iter().all(|x| x.color[3] == 2));
    }

    #[test]
    fn corners_stay_inside_the_chunk() {
        let pos = ChunkPos::new(1, -2, 0, 3);
        let (ox, oy, oz) = pos.origin();
        let span = CS as f32 * pos.cell() as f32;
        for v in vertices(
            pos,
            &[quad(0, 0, 0, 1, 1, 0), quad(31, 31, 31, 1, 1, 5)],
            None,
            |_| [9, 8, 7],
        ) {
            assert!(v.pos[0] >= ox as f32 && v.pos[0] <= ox as f32 + span);
            assert!(v.pos[1] >= oy as f32 && v.pos[1] <= oy as f32 + span);
            assert!(v.pos[2] >= oz as f32 && v.pos[2] <= oz as f32 + span);
        }
    }
}
