//! The water surface, drawn in its own pass after the solid world: a translucent sheet. The shader is water.wgsl.
//! The mesher's water quads come in through `water_vertices`. The seabed's rocks and seagrass are fine-voxel
//! props now: this module only carries their placements (`Extra::props`) from the world thread, and
//! `terrane_props` draws them.
use crate::{make_pipeline, Vertex};
use std::collections::HashMap;
use std::time::Instant;
use terrane_core::ChunkPos;
use terrane_props::Placed;
use wgpu::util::DeviceExt;

/// What a chunk sends besides its solid faces.
#[derive(Default)]
pub struct Extra {
    pub water: Vec<Vertex>,
    /// Seabed props, placed for `terrane_props`.
    pub props: Vec<Placed>,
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

/// Per-chunk water buffers and the surface pipeline.
pub struct Renderer {
    surface: wgpu::RenderPipeline,
    clock: wgpu::Buffer,
    clock_bind: wgpu::BindGroup,
    start: Instant,
    water_chunks: HashMap<ChunkPos, (wgpu::Buffer, u32)>,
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

        Self {
            surface,
            clock,
            clock_bind,
            start: Instant::now(),
            water_chunks: HashMap::new(),
        }
    }

    /// Replace a chunk's water. An empty list removes it. (`extra.props` goes to `terrane_props`, not here.)
    pub fn upload(&mut self, device: &wgpu::Device, pos: ChunkPos, extra: &Extra) {
        put(device, &mut self.water_chunks, pos, &extra.water);
    }

    pub fn remove(&mut self, pos: ChunkPos) {
        self.water_chunks.remove(&pos);
    }

    /// Seconds since the renderer started: the clock the water and the swaying props share.
    pub fn time(&self) -> f32 {
        self.start.elapsed().as_secs_f32()
    }

    /// Draw the surface. The caller has bound groups 0 (globals) and 1 (shadow).
    pub fn draw(&self, queue: &wgpu::Queue, pass: &mut wgpu::RenderPass<'_>) {
        let t = self.time();
        queue.write_buffer(&self.clock, 0, bytemuck::bytes_of(&[t, 0.0, 0.0, 0.0f32]));
        pass.set_bind_group(2, &self.clock_bind, &[]);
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
}
