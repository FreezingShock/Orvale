//! Water and seabed props, drawn in their own pass after the solid world.
//! The surface is a translucent sheet; the props are rocks and seagrass built from fine voxels, a tenth
//! of a block each. Shaders live in water.wgsl. The mesher's water quads and the core's prop placements
//! come in through `water_vertices` and `prop_vertices`; the chunk's solid faces stay in `Vertex` as before.
use crate::mesh::Vertex;
use crate::render::make_pipeline;
use std::collections::BTreeMap;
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

/// What a chunk sends besides its solid faces.
#[derive(Default)]
pub struct Extra {
    pub water: Vec<Vertex>,
    pub props: Vec<PropVertex>,
}

/// Unpack the water quads of a chunk. `corners` has one packed u32 per quad, from the mesher, and
/// `depths` one u32 per quad with the seabed depth at each corner (a byte per corner). Each vertex takes
/// the counts and the depth for its own grid corner, so the GPU interpolates them smoothly over the cell.
/// Colour: red is the seabed depth in blocks at that corner; green is the land count at the corner and blue
/// the deeper-water count, each times 63 (so 0 to 4 becomes 0 to 252); alpha is the face (0 to 5) plus
/// eight times the level of detail.
pub fn water_vertices(
    pos: ChunkPos,
    quads: &[u64],
    corners: &[u32],
    depths: &[u32],
) -> Vec<Vertex> {
    let cell = pos.cell() as f32;
    let (ox, oy, oz) = pos.origin();
    let origin = [ox as f32, oy as f32, oz as f32];
    let mut out = Vec::with_capacity(quads.len() * 6);
    for ((&q, &packed), &corner_depth) in quads.iter().zip(corners).zip(depths) {
        let mut base = [
            (q & 63) as f32,
            ((q >> 6) & 63) as f32,
            ((q >> 12) & 63) as f32,
        ];
        // The cell's own x and z, before the face offset below moves base along its normal.
        let (cell_x, cell_z) = (base[0], base[2]);
        let (w, h) = ((((q >> 18) & 31) + 1) as f32, (((q >> 23) & 31) + 1) as f32);
        let face = ((q >> 28) & 7) as usize;
        let d = face / 2;
        let (u, v) = ((d + 1) % 3, (d + 2) % 3);
        if face % 2 == 0 {
            base[d] += 1.0;
        }
        // Alpha: the face (0 to 5), plus eight times the level of detail, plus 64 when the cell's own seabed is
        // one block down. That flag marks the outer ring of the shallows for the offshore foam, which must stay
        // on whole cells, so it is not interpolated (see water.wgsl).
        let ring = if (q >> 40) & 255 == 1 { 64 } else { 0 };
        let alpha = face as u8 + 8 * pos.lod + ring;
        let corner = |a: f32, b: f32| {
            let mut p = base;
            p[u] += w * a;
            p[v] += h * b;
            // Which grid corner of the cell this vertex sits on: dx + 2 dz, with dx and dz 0 or 1.
            let dx = (p[0] - cell_x).round() as usize;
            let dz = (p[2] - cell_z).round() as usize;
            let c = (dx.min(1) + 2 * dz.min(1)) as u32;
            let land = (packed >> (4 * c)) & 15;
            let deeper = (packed >> (16 + 4 * c)) & 15;
            let depth = ((corner_depth >> (8 * c)) & 255) as u8;
            let color = [depth, (land * 63) as u8, (deeper * 63) as u8, alpha];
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
        let cells: BTreeMap<(i32, i32, i32), Cell> = seabed::shape(p.kind, p.seed)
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
fn emit(cells: &BTreeMap<(i32, i32, i32), Cell>, base: [f32; 3], out: &mut Vec<PropVertex>) {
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
    water_chunks: BTreeMap<ChunkPos, (wgpu::Buffer, u32)>,
    prop_chunks: BTreeMap<ChunkPos, (wgpu::Buffer, u32)>,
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
            source: wgpu::ShaderSource::Wgsl(crate::with_atmosphere!("water.wgsl").into()),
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
            water_chunks: BTreeMap::new(),
            prop_chunks: BTreeMap::new(),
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

    /// Forget every chunk's water and props (a new seed).
    pub fn clear(&mut self) {
        self.water_chunks.clear();
        self.prop_chunks.clear();
    }

    /// Draw props, then the surface. The caller has bound groups 0 (globals) and 1 (shadow).
    /// Draw the props and the water. `time` is the wave clock in seconds (see `App::wave_clock`).
    pub fn draw(&self, queue: &wgpu::Queue, pass: &mut wgpu::RenderPass<'_>, time: f32) {
        queue.write_buffer(
            &self.clock,
            0,
            bytemuck::bytes_of(&[time, 0.0, 0.0, 0.0f32]),
        );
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
    map: &mut BTreeMap<ChunkPos, (wgpu::Buffer, u32)>,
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
        let module = wgpu::naga::front::wgsl::parse_str(crate::with_atmosphere!("water.wgsl"))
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
