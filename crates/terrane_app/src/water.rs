//! Water surface and glass, drawn in their own pass after the solid world. The surface is a
//! translucent sheet. Seabed rocks and seagrass are not here: they are fine-voxel props, drawn by the prop layer
//! like plants (see `PlantContent::seabed`). Shaders live in water.wgsl. The mesher's water quads come in through
//! `water_vertices`; the chunk's solid faces stay in `Vertex` as before.
use crate::mesh::Vertex;
use crate::render::make_pipeline;
use std::collections::BTreeMap;
use terrane_core::block::BlockId;
use terrane_core::ChunkPos;
use wgpu::util::DeviceExt;

/// What a chunk sends besides its solid faces.
#[derive(Default)]
pub struct Extra {
    pub water: Vec<Vertex>,
    /// Glass panes (roadmap S5), built from the mesher's glass quads. Drawn by `glass::Pass`.
    pub glass: Vec<Vertex>,
    /// Connected-ground fringe words, one per 6 vertices of the chunk's solid part (see `pool::Pool::insert`).
    /// Empty unless `TERRANE_BLEND=1`.
    pub fringe: Vec<u32>,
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
    light: Option<&[u8]>,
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
        // Flowing water tops out at its own level: amount `a` reaches `a / 8` of the cell. The source and full
        // cells reach the top, so their quads are unchanged. Only vertices at the top of the cell move.
        let cell_y = base[1] - if d == 1 && face % 2 == 0 { 1.0 } else { 0.0 };
        let block = ((q >> 32) & 0xffff) as BlockId;
        let surface = terrane_core::block::water_surface(block);
        // Alpha: the face (0 to 5), plus eight times the level of detail, plus 64 when the cell's own seabed is
        // one block down. That flag marks the outer ring of the shallows for the offshore foam, which must stay
        // on whole cells, so it is not interpolated (see water.wgsl).
        let ring = if (q >> 48) & 255 == 1 { 64 } else { 0 };
        // Baked block light at the water cell, in four steps (0 to 3), in alpha bits 4 and 5 (see water.wgsl).
        // Water lets light through, so the cell's own level is the light it sits in.
        let lamp = match light {
            Some(l) => {
                let level = terrane_core::light::local_level(
                    l,
                    cell_x as i32,
                    ((q >> 6) & 63) as i32,
                    cell_z as i32,
                );
                ((level as u32 * 3 + 7) / 15) as u8
            }
            None => 0,
        };
        let alpha = face as u8 + 8 * pos.lod + 16 * lamp + ring;
        let corner = |a: f32, b: f32| {
            let mut p = base;
            p[u] += w * a;
            p[v] += h * b;
            if p[1] > cell_y + 0.5 {
                p[1] = cell_y + surface;
            }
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

/// Per-chunk buffers and the two pipelines for this pass.
pub struct Renderer {
    surface: wgpu::RenderPipeline,
    glass: crate::glass::Pass,
    clock: wgpu::Buffer,
    clock_bind: wgpu::BindGroup,
    water_chunks: BTreeMap<ChunkPos, (wgpu::Buffer, u32)>,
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
            bind_group_layouts: &[Some(globals), Some(shadow), Some(&clock_layout)],
            immediate_size: 0,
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

        let glass = crate::glass::Pass::new(device, format, &layout, &shader);

        Self {
            surface,
            glass,
            clock,
            clock_bind,
            water_chunks: BTreeMap::new(),
        }
    }

    /// Replace a chunk's water and glass. An empty list removes that part.
    pub fn upload(&mut self, device: &wgpu::Device, pos: ChunkPos, extra: &Extra) {
        put(device, &mut self.water_chunks, pos, &extra.water);
        self.glass.upload(device, pos, &extra.glass);
    }

    pub fn remove(&mut self, pos: ChunkPos) {
        self.water_chunks.remove(&pos);
        self.glass.remove(pos);
    }

    /// Forget every chunk's water and glass (a new seed).
    pub fn clear(&mut self) {
        self.water_chunks.clear();
        self.glass.clear();
    }

    /// Draw the surface, then glass back to front. The caller has bound groups 0 (globals) and 1 (shadow). `time` is the wave clock in seconds
    /// (see `App::wave_clock`), and `cam` is the eye position, for sorting glass.
    pub fn draw(
        &self,
        queue: &wgpu::Queue,
        pass: &mut wgpu::RenderPass<'_>,
        time: f32,
        cam: [f32; 3],
        gate: &dyn Fn(ChunkPos) -> Option<u32>,
    ) {
        queue.write_buffer(
            &self.clock,
            0,
            bytemuck::bytes_of(&[time, 0.0, 0.0, 0.0f32]),
        );
        pass.set_bind_group(2, &self.clock_bind, &[]);
        pass.set_pipeline(&self.surface);
        for (pos, (buffer, count)) in self.water_chunks.iter() {
            // The chunk's reveal state rides in the instance index, like the solid chunks' (see `Pool::chunk_gate`).
            let Some(code) = gate(*pos) else { continue };
            pass.set_vertex_buffer(0, buffer.slice(..));
            pass.draw(0..*count, code..code + 1);
        }
        self.glass.draw(pass, cam, gate);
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
}
