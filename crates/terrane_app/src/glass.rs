//! Glass blocks (roadmap S5): see-through panes, drawn translucent after the opaque world and the water.
//! The mesher's glass quads come in through `vertices`, one list per chunk, in the same `Vertex` layout as the
//! water surface. Shaders are in water.wgsl (`vs_glass`, `fs_glass`). Depth is tested but not written, and
//! chunks are drawn back to front. Inside one chunk the panes are not sorted; they are small and rarely overlap.
use crate::mesh::{corner_light, lit, shape_light, Vertex};
use std::collections::BTreeMap;
use terrane_core::{block::BlockId, ChunkPos, CS};
use wgpu::util::DeviceExt;

/// The translucent shaped faces of one chunk (glass panes): one rectangle per box face, in world space, in the glass
/// pass's layout. Each vertex's alpha is its face, as for the quads above. Colour is the block's own.
pub fn shaped_vertices(
    pos: ChunkPos,
    faces: &[terrane_core::mesh::ShapeFace],
    light: Option<&[u8]>,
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
            let rgb = match light {
                Some(l) => lit(rgb, shape_light(l, f, p[u], p[v])),
                None => rgb,
            };
            Vertex {
                pos: [
                    origin[0] + p[0] * cell,
                    origin[1] + p[1] * cell,
                    origin[2] + p[2] * cell,
                ],
                color: [rgb[0], rgb[1], rgb[2], f.face],
            }
        };
        out.extend_from_slice(&quad_triangles(usize::from(f.face), corner));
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
        if face.is_multiple_of(2) {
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
                    corner_light(l, base, u, v, d, face.is_multiple_of(2), p[u], p[v]),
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
        out.extend_from_slice(&quad_triangles(face, corner));
    }
    out
}

/// The six vertices of one quad, wound counter-clockwise as seen from outside (the side its normal points to), so
/// the pass can cull back faces. Even faces point along +axis and the corner order (u, then v) is already
/// counter-clockwise from there; odd faces point the other way and take the reverse order.
fn quad_triangles<T: Copy>(face: usize, corner: impl Fn(f32, f32) -> T) -> [T; 6] {
    let (a, b, c, d) = (
        corner(0.0, 0.0),
        corner(1.0, 0.0),
        corner(1.0, 1.0),
        corner(0.0, 1.0),
    );
    if face % 2 == 0 {
        [a, b, c, a, c, d]
    } else {
        [a, c, b, a, d, c]
    }
}

/// The quads of a chunk's glass in the order to draw them: farthest from `cam` first, as indices into the quad list.
/// `centres` holds one point per quad. Ties keep the quad order, so a still camera gets the same order every time.
pub fn back_to_front(centres: &[[f32; 3]], cam: [f32; 3]) -> Vec<u32> {
    let d2 =
        |c: &[f32; 3]| (c[0] - cam[0]).powi(2) + (c[1] - cam[1]).powi(2) + (c[2] - cam[2]).powi(2);
    let mut order: Vec<u32> = (0..centres.len() as u32).collect();
    order.sort_by(|&a, &b| d2(&centres[b as usize]).total_cmp(&d2(&centres[a as usize])));
    order
}

/// Triangle indices (six a quad) for quads drawn in `order`; quad `q` owns vertices `6q` to `6q + 5`.
pub fn sorted_indices(order: &[u32]) -> Vec<u32> {
    order
        .iter()
        .flat_map(|&q| (0..6).map(move |k| q * 6 + k))
        .collect()
}

/// Where each quad sits: the middle of its six vertices, one point per quad.
fn quad_centres(verts: &[Vertex]) -> Vec<[f32; 3]> {
    verts
        .chunks_exact(6)
        .map(|q| {
            let mut c = [0.0f32; 3];
            for v in q {
                for (k, x) in c.iter_mut().enumerate() {
                    *x += v.pos[k] / 6.0;
                }
            }
            c
        })
        .collect()
}

/// Chunks with more glass quads than this are drawn in mesh order: sorting them every frame would cost more than the
/// order is worth.
const SORT_MAX_QUADS: usize = 6000;
/// Chunks whose middle is farther than this from the eye (blocks) are drawn in mesh order: far glass is small, and
/// the chunks themselves are still drawn far to near.
const SORT_REACH: f32 = 96.0;
/// The eye must move this far (blocks) from where a chunk was last sorted before it is sorted again.
const SORT_MOVE: f32 = 0.2;

/// Centre of a chunk in world units, for sorting chunks back to front.
fn centre(pos: ChunkPos) -> [f32; 3] {
    let (ox, oy, oz) = pos.origin();
    let half = CS as f32 * pos.cell() as f32 * 0.5;
    [ox as f32 + half, oy as f32 + half, oz as f32 + half]
}

/// The glass pass: one pipeline and one vertex buffer per chunk that has glass.
pub struct Pass {
    pipeline: wgpu::RenderPipeline,
    chunks: BTreeMap<ChunkPos, Chunk>,
}

/// One chunk's glass: the vertices, where each quad sits, and (near the eye) the quads sorted back to front.
struct Chunk {
    buffer: wgpu::Buffer,
    verts: u32,
    centres: Vec<[f32; 3]>,
    /// Index buffer for the current order, and the eye position it was sorted from.
    sorted: Option<(wgpu::Buffer, [f32; 3])>,
}

/// The glass of a world that is not on screen yet (`water::Parked`).
#[derive(Default)]
pub(crate) struct Panes(BTreeMap<ChunkPos, Chunk>);

impl Panes {
    pub(crate) fn upload(&mut self, device: &wgpu::Device, pos: ChunkPos, verts: &[Vertex]) {
        put(device, &mut self.0, pos, verts);
    }

    pub(crate) fn remove(&mut self, pos: ChunkPos) {
        self.0.remove(&pos);
    }
}

/// Replaces a chunk's glass in `chunks`. An empty list removes it.
fn put(
    device: &wgpu::Device,
    chunks: &mut BTreeMap<ChunkPos, Chunk>,
    pos: ChunkPos,
    verts: &[Vertex],
) {
    if verts.is_empty() {
        chunks.remove(&pos);
        return;
    }
    let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("glass"),
        contents: bytemuck::cast_slice(verts),
        usage: wgpu::BufferUsages::VERTEX,
    });
    chunks.insert(
        pos,
        Chunk {
            buffer,
            verts: verts.len() as u32,
            centres: quad_centres(verts),
            sorted: None,
        },
    );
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
            // Back faces are culled (`quad_triangles` winds every face counter-clockwise from outside): a glass
            // face against a solid block is then never drawn on top of that block's own face, which used to
            // flicker where the two shared a plane. A sheet shows its near face only.
            Some(wgpu::Face::Back),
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
        put(device, &mut self.chunks, pos, verts);
    }

    pub fn remove(&mut self, pos: ChunkPos) {
        self.chunks.remove(&pos);
    }

    pub fn clear(&mut self) {
        self.chunks.clear();
    }

    /// See `water::Parked`.
    pub(crate) fn swap(&mut self, other: &mut Panes) {
        std::mem::swap(&mut self.chunks, &mut other.0);
    }

    /// Sorts the glass quads of the chunks near the eye back to front (`TERRANE_GLASS_SORT=0` turns it off), so
    /// overlapping sheets of different colours blend in the right order. Call it before the pass is recorded.
    pub fn prepare(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, cam: [f32; 3]) {
        if !sort_on() {
            return;
        }
        for (pos, chunk) in self.chunks.iter_mut() {
            let c = centre(*pos);
            let far = (c[0] - cam[0]).powi(2) + (c[1] - cam[1]).powi(2) + (c[2] - cam[2]).powi(2);
            let reach = SORT_REACH + CS as f32 * pos.cell() as f32;
            if chunk.centres.len() > SORT_MAX_QUADS || far > reach * reach {
                chunk.sorted = None;
                continue;
            }
            if let Some((_, from)) = &chunk.sorted {
                let m = (from[0] - cam[0]).powi(2)
                    + (from[1] - cam[1]).powi(2)
                    + (from[2] - cam[2]).powi(2);
                if m < SORT_MOVE * SORT_MOVE {
                    continue;
                }
            }
            let idx = sorted_indices(&back_to_front(&chunk.centres, cam));
            let bytes: &[u8] = bytemuck::cast_slice(&idx);
            match &mut chunk.sorted {
                Some((buf, from)) => {
                    queue.write_buffer(buf, 0, bytes);
                    *from = cam;
                }
                None => {
                    let buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                        label: Some("glass order"),
                        contents: bytes,
                        usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
                    });
                    chunk.sorted = Some((buf, cam));
                }
            }
        }
    }

    /// Draws every chunk's glass, farthest chunk first, from the camera at `cam`. A chunk near the eye draws its
    /// quads in the order `prepare` gave it.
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
        let mut order: Vec<(f32, u32, &Chunk)> = self
            .chunks
            .iter()
            .filter_map(|(p, b)| Some((dist2(p), gate(*p)?, b)))
            .collect();
        order.sort_by(|a, b| b.0.total_cmp(&a.0));
        pass.set_pipeline(&self.pipeline);
        for (_, code, chunk) in order {
            pass.set_vertex_buffer(0, chunk.buffer.slice(..));
            match &chunk.sorted {
                Some((idx, _)) => {
                    pass.set_index_buffer(idx.slice(..), wgpu::IndexFormat::Uint32);
                    pass.draw_indexed(0..chunk.verts, 0, code..code + 1);
                }
                None => pass.draw(0..chunk.verts, code..code + 1),
            }
        }
    }
}

/// Whether near glass is sorted each frame (the default).
fn sort_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("TERRANE_GLASS_SORT").map_or(true, |v| v.trim() != "0"))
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

    #[test]
    fn quads_sort_far_to_near_and_keep_ties_in_mesh_order() {
        let centres = [
            [1.0, 0.0, 0.0],
            [5.0, 0.0, 0.0],
            [3.0, 0.0, 0.0],
            [3.0, 0.0, 0.0],
        ];
        assert_eq!(back_to_front(&centres, [0.0, 0.0, 0.0]), vec![1, 2, 3, 0]);
        assert_eq!(back_to_front(&centres, [10.0, 0.0, 0.0]), vec![0, 2, 3, 1]);
    }

    #[test]
    fn sorted_indices_keep_each_quads_six_vertices_together() {
        assert_eq!(
            sorted_indices(&[2, 0]),
            vec![12, 13, 14, 15, 16, 17, 0, 1, 2, 3, 4, 5]
        );
    }

    /// Signed area of the triangle (a, b, c) seen from outside along the face normal `n`: positive is counter-clockwise.
    fn winding(v: &[Vertex], n: [f32; 3]) -> f32 {
        let e = |i: usize, j: usize| {
            [
                v[j].pos[0] - v[i].pos[0],
                v[j].pos[1] - v[i].pos[1],
                v[j].pos[2] - v[i].pos[2],
            ]
        };
        let (p, q) = (e(0, 1), e(0, 2));
        let c = [
            p[1] * q[2] - p[2] * q[1],
            p[2] * q[0] - p[0] * q[2],
            p[0] * q[1] - p[1] * q[0],
        ];
        c[0] * n[0] + c[1] * n[1] + c[2] * n[2]
    }

    #[test]
    fn every_face_is_wound_counter_clockwise_from_outside() {
        let normals = [
            [1.0, 0.0, 0.0],
            [-1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, -1.0, 0.0],
            [0.0, 0.0, 1.0],
            [0.0, 0.0, -1.0],
        ];
        for (face, n) in normals.iter().enumerate() {
            let v = vertices(
                ChunkPos::new(0, 0, 1, 0),
                &[quad(3, 4, 5, 2, 3, face as u64)],
                None,
                |_| [1, 2, 3],
            );
            // Both triangles of the quad face outward.
            assert!(winding(&v[0..3], *n) > 0.0, "face {face} first triangle");
            assert!(winding(&v[3..6], *n) > 0.0, "face {face} second triangle");
        }
    }
}
