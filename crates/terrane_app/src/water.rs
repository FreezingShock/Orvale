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
    ChunkPos, CS, SEA,
};
use wgpu::util::DeviceExt;

/// One fine voxel, in blocks: a tenth of a block.
const FINE: f32 = 0.1;

/// Light shafts per chunk (roadmap U2). Twelve quads of six vertices is far under the 64 the roadmap allows.
const SHAFTS_PER_CHUNK: u32 = 12;
/// Top of a shaft, a little above the surface (the surface sits near SEA + 0.88, see `main.rs`).
const SHAFT_TOP: f32 = SEA as f32 + 0.9;

/// One corner of a light shaft. Every corner of a shaft shares `pos`, the centre of its top; `water.wgsl`
/// offsets the corners along the sun's light direction, so a shaft tilts with the sun.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct ShaftVertex {
    pub pos: [f32; 3],
    /// x: side across the shaft, -1 to 1. y: distance down the shaft, 0 at the top and 1 at the bottom.
    /// z: brightness, 0.5 to 1. w: unused.
    pub p: [f32; 4],
}

/// The six corners of a shaft quad as (side, along), two triangles.
const SHAFT_CORNERS: [[f32; 2]; 6] = [
    [-1.0, 0.0],
    [1.0, 0.0],
    [1.0, 1.0],
    [-1.0, 0.0],
    [1.0, 1.0],
    [-1.0, 1.0],
];

/// A 32-bit integer hash (Thomas Mueller's `hash` finaliser). Used only to place shafts.
fn mix32(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    x
}

/// Light shafts for one chunk. They come only from chunks with water in them, at LOD 0 and 1, so they stay near
/// the sea. Each position comes from a hash of the chunk's origin and the shaft's index: no neighbour data, and
/// the same result whatever order chunks load in.
pub fn shaft_vertices(pos: ChunkPos, wet: bool) -> Vec<ShaftVertex> {
    if !wet || pos.lod > 1 {
        return Vec::new();
    }
    let (ox, _, oz) = pos.origin();
    let span = (CS as i32 * pos.cell()) as f32;
    let mut out = Vec::with_capacity(SHAFTS_PER_CHUNK as usize * 6);
    for i in 0..SHAFTS_PER_CHUNK {
        let seed = mix32(
            (ox as u32).wrapping_mul(0x9e37_79b1)
                ^ (oz as u32).wrapping_mul(0x85eb_ca77)
                ^ i.wrapping_mul(0xc2b2_ae3d),
        );
        let unit = |h: u32| (h >> 8) as f32 / 16_777_216.0;
        let fx = unit(mix32(seed));
        let fz = unit(mix32(seed ^ 0x5bd1_e995));
        let bright = 0.5 + 0.5 * unit(mix32(seed ^ 0x1b87_3593));
        let top = [ox as f32 + fx * span, SHAFT_TOP, oz as f32 + fz * span];
        for [side, along] in SHAFT_CORNERS {
            out.push(ShaftVertex {
                pos: top,
                p: [side, along, bright, 0.0],
            });
        }
    }
    out
}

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
    /// Glass panes (roadmap S5), built from the mesher's glass quads. Drawn by `glass::Pass`.
    pub glass: Vec<Vertex>,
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
    shafts: wgpu::RenderPipeline,
    /// False when TERRANE_SHAFTS is off: the light shafts are not drawn (for comparing captures).
    shafts_on: bool,
    glass: crate::glass::Pass,
    clock: wgpu::Buffer,
    clock_bind: wgpu::BindGroup,
    water_chunks: BTreeMap<ChunkPos, (wgpu::Buffer, u32)>,
    prop_chunks: BTreeMap<ChunkPos, (wgpu::Buffer, u32)>,
    shaft_chunks: BTreeMap<ChunkPos, (wgpu::Buffer, u32)>,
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
            None,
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
            None,
        );

        // Light shafts: additive (light adds to what is behind it), depth tested but not written, so the
        // terrain hides a shaft that goes into it, and shafts never hide each other or the water.
        let shaft_attrs = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x4];
        let shaft_layout = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<ShaftVertex>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &shaft_attrs,
        };
        let shaft_targets = [Some(wgpu::ColorTargetState {
            format,
            blend: Some(wgpu::BlendState {
                color: wgpu::BlendComponent {
                    src_factor: wgpu::BlendFactor::One,
                    dst_factor: wgpu::BlendFactor::One,
                    operation: wgpu::BlendOperation::Add,
                },
                alpha: wgpu::BlendComponent {
                    src_factor: wgpu::BlendFactor::Zero,
                    dst_factor: wgpu::BlendFactor::One,
                    operation: wgpu::BlendOperation::Add,
                },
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
            None,
        );

        let glass = crate::glass::Pass::new(device, format, &layout, &shader);

        Self {
            surface,
            props,
            shafts,
            shafts_on: std::env::var("TERRANE_SHAFTS").map_or(true, |v| v != "off" && v != "0"),
            glass,
            clock,
            clock_bind,
            water_chunks: BTreeMap::new(),
            prop_chunks: BTreeMap::new(),
            shaft_chunks: BTreeMap::new(),
        }
    }

    /// Replace a chunk's water, props, glass and light shafts. An empty list removes that part.
    pub fn upload(&mut self, device: &wgpu::Device, pos: ChunkPos, extra: &Extra) {
        put(device, &mut self.water_chunks, pos, &extra.water);
        put(device, &mut self.prop_chunks, pos, &extra.props);
        self.glass.upload(device, pos, &extra.glass);
        let shafts = shaft_vertices(pos, !extra.water.is_empty());
        put(device, &mut self.shaft_chunks, pos, &shafts);
    }

    pub fn remove(&mut self, pos: ChunkPos) {
        self.water_chunks.remove(&pos);
        self.prop_chunks.remove(&pos);
        self.glass.remove(pos);
        self.shaft_chunks.remove(&pos);
    }

    /// Forget every chunk's water, props, glass and shafts (a new seed).
    pub fn clear(&mut self) {
        self.water_chunks.clear();
        self.prop_chunks.clear();
        self.glass.clear();
        self.shaft_chunks.clear();
    }

    /// Draw props, then the surface, then glass back to front, then (only when the camera is under water) the
    /// light shafts. The caller has bound groups 0 (globals) and 1 (shadow). `time` is the wave clock in seconds
    /// (see `App::wave_clock`), and `cam` is the eye position, for sorting glass.
    pub fn draw(
        &self,
        queue: &wgpu::Queue,
        pass: &mut wgpu::RenderPass<'_>,
        time: f32,
        underwater: bool,
        cam: [f32; 3],
    ) {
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
        self.glass.draw(pass, cam);
        // Shafts cost nothing from above the surface: skip them entirely unless the eye is under water.
        if underwater && self.shafts_on {
            pass.set_pipeline(&self.shafts);
            for (buffer, count) in self.shaft_chunks.values() {
                pass.set_vertex_buffer(0, buffer.slice(..));
                pass.draw(0..*count, 0..1);
            }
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
    fn shafts_only_come_from_wet_near_chunks() {
        let near = ChunkPos::new(0, 3, 1, -2);
        let far = ChunkPos::new(2, 3, 1, -2);
        assert!(
            shaft_vertices(near, false).is_empty(),
            "a dry chunk has no shafts"
        );
        assert!(
            shaft_vertices(far, true).is_empty(),
            "LOD 2 and up have no shafts"
        );
        let v = shaft_vertices(near, true);
        assert_eq!(v.len(), SHAFTS_PER_CHUNK as usize * 6);
        assert_eq!(v.len() % 6, 0);
    }

    #[test]
    fn shafts_start_inside_their_chunk_and_above_the_sea() {
        for (x, y, z) in [(0, 1, 0), (-1, 1, -1), (5, 1, 7)] {
            let pos = ChunkPos::new(0, x, y, z);
            let (ox, _, oz) = pos.origin();
            let span = CS as f32;
            for v in shaft_vertices(pos, true) {
                assert!(v.pos[0] >= ox as f32 && v.pos[0] < ox as f32 + span);
                assert!(v.pos[2] >= oz as f32 && v.pos[2] < oz as f32 + span);
                assert_eq!(v.pos[1], SHAFT_TOP);
                assert!((0.5..=1.0).contains(&v.p[2]), "brightness {}", v.p[2]);
            }
        }
    }

    #[test]
    fn shafts_are_the_same_every_time() {
        let pos = ChunkPos::new(1, -4, 1, 9);
        let a: Vec<[f32; 3]> = shaft_vertices(pos, true).iter().map(|v| v.pos).collect();
        let b: Vec<[f32; 3]> = shaft_vertices(pos, true).iter().map(|v| v.pos).collect();
        assert_eq!(a, b);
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
