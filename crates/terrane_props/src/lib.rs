//! Draws fine-voxel props (`terrane_core::fine`) with wgpu. Generic engine code: no game names.
//!
//! - One vertex buffer holds every mesh in the library, full and half detail.
//! - Each chunk keeps one instance buffer of prop origins, sorted by prop, so a chunk costs one draw per
//!   prop it uses.
//! - Distance picks the detail per chunk: full inside `Lod::near`, half detail out to `Lod::far`, and
//!   nothing beyond. Chunks outside the far band are skipped without touching the GPU.
//!
//! - Sway: a prop can be marked as swaying. Its vertices lean with a slow current, more the higher they are
//!   on the prop, so the root stays put. The lean is computed in the vertex shader from a clock the caller
//!   sets each frame with `set_time`; nothing is rebuilt.
//!
//! The caller owns the window, the camera and the render pass. It writes the globals every frame with
//! `write_globals` (the block shader's layout), calls `set_chunk` and `remove_chunk` when chunks change,
//! and calls `draw` inside its own pass after the terrain.
use bytemuck::{Pod, Zeroable};
use std::collections::HashMap;
use terrane_core::fine::{band, distance_to_box, mesh_index, Band, Library, Lod, Prop};

pub mod seabed;

/// A prop at an exact position, for props that do not sit on a block corner (seabed rocks, grass).
/// `origin` is where the prop's mesh origin lands, in block units.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Placed {
    pub origin: [f32; 3],
    pub prop: u32,
}

/// The sway weight of a vertex, 0..=31, packed into the high bits of the face byte.
fn sway_weight(y: f32, height: f32) -> u8 {
    if height <= 0.0 {
        return 0;
    }
    (y / height).clamp(0.0, 1.0).mul_add(31.0, 0.5) as u8
}
use wgpu::util::DeviceExt;

/// Bytes of the globals uniform: the block shader's Globals (view_proj, cam, right, up, fwd, sun, light_vp).
pub const GLOBALS_BYTES: usize = 208;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct GpuVert {
    pos: [f32; 3],
    color: [u8; 4], // rgb, then the face direction 0..5 in alpha
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Origin {
    p: [f32; 3],
}

/// A run of instances in a chunk's buffer that all draw the same prop.
struct Run {
    prop: u32,
    start: u32,
    count: u32,
}

struct Chunk {
    min: [f32; 3],
    max: [f32; 3],
    origins: wgpu::Buffer,
    runs: Vec<Run>,
}

pub struct PropLayer {
    pipeline: wgpu::RenderPipeline,
    globals: wgpu::Buffer,
    globals_bg: wgpu::BindGroup,
    clock: wgpu::Buffer,
    clock_bg: wgpu::BindGroup,
    verts: wgpu::Buffer,
    /// First vertex and vertex count of each mesh, by `mesh_index`.
    spans: Vec<(u32, u32)>,
    chunks: HashMap<[i32; 3], Chunk>,
}

impl PropLayer {
    /// Builds the pipeline and uploads every mesh of `lib`. `format` and `depth_format` must match the pass
    /// the layer draws into.
    pub fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        depth_format: wgpu::TextureFormat,
        lib: &Library,
    ) -> Self {
        Self::new_with_sway(device, format, depth_format, lib, &[])
    }

    /// Like `new`, and `swaying[prop]` marks the props that lean with the current (missing entries are rigid).
    /// A swaying prop's weight rises from 0 at its base to 1 at the top of its own mesh.
    pub fn new_with_sway(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        depth_format: wgpu::TextureFormat,
        lib: &Library,
        swaying: &[bool],
    ) -> Self {
        let mut gpu = Vec::new();
        let mut spans = Vec::new();
        for m in 0..lib.mesh_count() {
            let first = gpu.len() as u32;
            let sways = swaying.get(m / 2).copied().unwrap_or(false);
            let top = lib.mesh(m).iter().map(|v| v.pos[1]).fold(0.0f32, f32::max);
            for v in lib.mesh(m) {
                let weight = if sways { sway_weight(v.pos[1], top) } else { 0 };
                gpu.push(GpuVert {
                    pos: v.pos,
                    color: [v.rgb[0], v.rgb[1], v.rgb[2], v.face | (weight << 3)],
                });
            }
            spans.push((first, gpu.len() as u32 - first));
        }
        if gpu.is_empty() {
            gpu.push(GpuVert::zeroed()); // a zero-size buffer is refused; nothing draws it anyway
        }
        let verts = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("props vertices"),
            contents: bytemuck::cast_slice(&gpu),
            usage: wgpu::BufferUsages::VERTEX,
        });

        let globals = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("props globals"),
            size: GLOBALS_BYTES as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("props globals layout"),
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
        let globals_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("props globals"),
            layout: &group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: globals.as_entire_binding(),
            }],
        });

        let clock = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("props clock"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let clock_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("props clock layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let clock_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("props clock"),
            layout: &clock_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: clock.as_entire_binding(),
            }],
        });

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("fine props"),
            source: wgpu::ShaderSource::Wgsl(include_str!("fine.wgsl").into()),
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("fine props"),
            bind_group_layouts: &[&group_layout, &clock_layout],
            push_constant_ranges: &[],
        });
        let vertex_attrs = wgpu::vertex_attr_array![0 => Float32x3, 1 => Unorm8x4];
        let origin_attrs = wgpu::vertex_attr_array![2 => Float32x3];
        let buffers = [
            wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<GpuVert>() as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &vertex_attrs,
            },
            wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<Origin>() as u64,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &origin_attrs,
            },
        ];
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("fine props"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_prop"),
                buffers: &buffers,
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_prop"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            // Props are thin and seen from both sides: no culling.
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: depth_format,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::LessEqual,
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        Self {
            pipeline,
            globals,
            globals_bg,
            clock,
            clock_bg,
            verts,
            spans,
            chunks: HashMap::new(),
        }
    }

    /// Writes the block shader's globals for this frame. `bytes` must be `GLOBALS_BYTES` long.
    pub fn write_globals(&self, queue: &wgpu::Queue, bytes: &[u8]) {
        assert_eq!(
            bytes.len(),
            GLOBALS_BYTES,
            "globals must match the block shader's layout"
        );
        queue.write_buffer(&self.globals, 0, bytes);
    }

    /// Writes the clock (seconds) that swaying props lean by. Call once a frame.
    pub fn set_time(&self, queue: &wgpu::Queue, seconds: f32) {
        queue.write_buffer(
            &self.clock,
            0,
            bytemuck::bytes_of(&[seconds, 0.0, 0.0, 0.0f32]),
        );
    }

    /// Sets the props of one chunk. `min` and `max` are the chunk's box in block units. Replaces any earlier
    /// set under the same key. An empty list removes the chunk.
    pub fn set_chunk(
        &mut self,
        device: &wgpu::Device,
        key: [i32; 3],
        min: [f32; 3],
        max: [f32; 3],
        props: &[Prop],
    ) {
        let placed: Vec<Placed> = props
            .iter()
            .map(|p| Placed {
                origin: [p.x as f32, p.y as f32, p.z as f32],
                prop: p.prop,
            })
            .collect();
        self.set_chunk_placed(device, key, min, max, &placed);
    }

    /// `set_chunk` for props at exact positions.
    pub fn set_chunk_placed(
        &mut self,
        device: &wgpu::Device,
        key: [i32; 3],
        min: [f32; 3],
        max: [f32; 3],
        props: &[Placed],
    ) {
        if props.is_empty() {
            self.chunks.remove(&key);
            return;
        }
        let mut sorted = props.to_vec();
        sorted.sort_by_key(|p| p.prop);
        let origins: Vec<Origin> = sorted.iter().map(|p| Origin { p: p.origin }).collect();
        let mut runs: Vec<Run> = Vec::new();
        for (i, p) in sorted.iter().enumerate() {
            if let Some(r) = runs.last_mut().filter(|r| r.prop == p.prop) {
                r.count += 1;
            } else {
                runs.push(Run {
                    prop: p.prop,
                    start: i as u32,
                    count: 1,
                });
            }
        }
        let origins = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("props instances"),
            contents: bytemuck::cast_slice(&origins),
            usage: wgpu::BufferUsages::VERTEX,
        });
        self.chunks.insert(
            key,
            Chunk {
                min,
                max,
                origins,
                runs,
            },
        );
    }

    pub fn remove_chunk(&mut self, key: [i32; 3]) {
        self.chunks.remove(&key);
    }

    pub fn chunk_count(&self) -> usize {
        self.chunks.len()
    }

    /// Leaves bind groups 0 and 1 set to this layer's own; a caller that draws more after it sets its own again.
    /// Draws every chunk in range of the camera, at the detail its distance asks for.
    pub fn draw<'a>(&'a self, pass: &mut wgpu::RenderPass<'a>, cam: [f32; 3], lod: Lod) {
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.globals_bg, &[]);
        pass.set_bind_group(1, &self.clock_bg, &[]);
        pass.set_vertex_buffer(0, self.verts.slice(..));
        for chunk in self.chunks.values() {
            let far = match band(lod, distance_to_box(cam, chunk.min, chunk.max)) {
                Band::Near => false,
                Band::Far => true,
                Band::Culled => continue,
            };
            pass.set_vertex_buffer(1, chunk.origins.slice(..));
            for run in &chunk.runs {
                let (first, n) = self.spans[mesh_index(run.prop, far)];
                if n == 0 {
                    continue;
                }
                pass.draw(first..first + n, run.start..run.start + run.count);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::sway_weight;

    #[test]
    fn sway_weight_runs_from_root_to_tip_and_fits_five_bits() {
        assert_eq!(sway_weight(0.0, 1.0), 0);
        assert_eq!(sway_weight(1.0, 1.0), 31);
        assert_eq!(sway_weight(9.0, 1.0), 31);
        assert_eq!(sway_weight(0.5, 0.0), 0);
        // 31 << 3 | 5 still fits a byte, and the face survives the packing.
        assert_eq!((31u8 << 3 | 5) & 7, 5);
    }

    /// The shader must parse and validate with the naga that wgpu 24 uses. No GPU needed.
    #[test]
    fn shader_parses_and_validates() {
        let module = naga::front::wgsl::parse_str(include_str!("fine.wgsl"))
            .expect("fine.wgsl does not parse");
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::empty(),
        )
        .validate(&module)
        .expect("fine.wgsl does not validate");
        let names: Vec<&str> = module
            .entry_points
            .iter()
            .map(|e| e.name.as_str())
            .collect();
        assert!(names.contains(&"vs_prop") && names.contains(&"fs_prop"));
    }
}
