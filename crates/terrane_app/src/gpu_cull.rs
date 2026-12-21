//! GPU culling for chunk draws.
//!
//! Each frame a compute shader (`gpu_cull.wgsl`) reads every chunk's box from the pool and writes one
//! DrawIndirect entry per slot: the vertex count when the chunk is inside the view, 0 when it is not. The
//! world then takes one multi-draw per page, so the CPU does not test chunks one by one.
//!
//! Metal, and devices without multi-draw, use the CPU path: a frustum test per chunk, then one direct draw
//! for each visible chunk, from the same pooled buffers.
//!
//! Occlusion (a depth pyramid) was tried and removed. At the spawn view it held back 5 of 386 chunks, and at
//! a far view none, while it cost a pyramid build and a second cull pass every frame. See
//! `memory/decisions/2026/2026-12-01-cull-default-frustum.md`.

use crate::cull::Frustum;
use crate::pool::{Pool, PAGE_SLOTS};

/// Which culling runs. From the environment variable `TERRANE_CULL`, for tests on any machine:
/// `off` draws every chunk, `cpu` culls on the CPU, anything else (the default) culls on the GPU by frustum.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Off,
    Cpu,
    Frustum,
}

impl Mode {
    pub fn from_env() -> Mode {
        match std::env::var("TERRANE_CULL").as_deref() {
            Ok("off") => Mode::Off,
            Ok("cpu") => Mode::Cpu,
            _ => Mode::Frustum,
        }
    }
}

/// True when the GPU path runs: the mode asks for it, the device can multi-draw, and the backend is not
/// Metal. On Metal wgpu 24 turns a multi-draw into one draw per entry, including the empty ones, so the CPU
/// path (which skips the chunks outside the frustum) makes fewer calls there.
pub fn use_gpu(mode: Mode, multi_draw: bool, backend: wgpu::Backend) -> bool {
    mode == Mode::Frustum && multi_draw && backend != wgpu::Backend::Metal
}

/// Uniforms for the culling pass. 112 bytes, the same layout as the WGSL `Params`.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Params {
    planes: [[f32; 4]; 6],
    /// The eye, and in `w` flags: bit 0 the leaf-range trim (`TERRANE_LEAF_TRIM`, default on), bit 1 indexed leaf draws.
    eye: [f32; 4],
}

/// Leaf-range trim distances: keep equal to CARD_RANGE and INNER_RANGE in gpu_cull.wgsl.
pub(crate) const CARD_RANGE: f32 = 49.0;
pub(crate) const INNER_RANGE: f32 = 29.0;

/// `TERRANE_LEAF_TRIM=0` turns off the per-chunk leaf-range trim (cards and inner planes of far chunks not drawn).
pub(crate) fn leaf_trim() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("TERRANE_LEAF_TRIM").as_deref() != Ok("0"))
}

/// Running state and pipeline for the GPU path.
pub struct Culler {
    pipe: wgpu::ComputePipeline,
    layout: wgpu::BindGroupLayout,
    params: wgpu::Buffer,
    /// One cull bind group per page, made on first use. Pages are never removed; one whose buffers are replaced bumps `Pool::page_epoch` and the groups are remade.
    groups: Vec<wgpu::BindGroup>,
    /// `Pool::page_epoch` the groups were made for. A page that got fresh buffers (trim) needs a new group: the old
    /// one would cull into the buffers the draws no longer read, and the chunks in that page would never show.
    epoch: u32,
}

impl Culler {
    pub fn new(device: &wgpu::Device) -> Culler {
        let src = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("cull"),
            source: wgpu::ShaderSource::Wgsl(include_str!("gpu_cull.wgsl").into()),
        });
        let compute = wgpu::ShaderStages::COMPUTE;
        let storage = |binding: u32, read_only: bool| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: compute,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("cull"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: compute,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                storage(1, true),
                storage(2, false),
                storage(3, true),
            ],
        });
        let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("cull"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipe = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("cull"),
            layout: Some(&pl),
            module: &src,
            entry_point: Some("cull"),
            compilation_options: Default::default(),
            cache: None,
        });
        let params = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("cull params"),
            size: std::mem::size_of::<Params>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Culler {
            pipe,
            layout,
            params,
            groups: Vec::new(),
            epoch: 0,
        }
    }

    /// Writes this frame's frustum planes. Call before the frame's encoder is submitted.
    pub fn write_params(&self, queue: &wgpu::Queue, frustum: &Frustum, eye: [f32; 3]) {
        let p = Params {
            planes: frustum.planes(),
            eye: [
                eye[0],
                eye[1],
                eye[2],
                (u32::from(leaf_trim()) | u32::from(crate::leaf_index::enabled()) << 1) as f32,
            ],
        };
        queue.write_buffer(&self.params, 0, bytemuck::bytes_of(&p));
    }

    /// Runs the culling pass over every page that holds chunks.
    pub fn cull(
        &mut self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        pool: &Pool,
        timing: Option<wgpu::ComputePassTimestampWrites<'_>>,
    ) {
        if self.epoch != pool.page_epoch() {
            self.groups.clear();
            self.epoch = pool.page_epoch();
        }
        for page in &pool.pages[self.groups.len()..] {
            let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("cull"),
                layout: &self.layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: self.params.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: page.records.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: page.args.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: page.order.as_entire_binding(),
                    },
                ],
            });
            self.groups.push(group);
        }
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("cull"),
            timestamp_writes: timing,
        });
        pass.set_pipeline(&self.pipe);
        for (page, group) in pool.pages.iter().zip(&self.groups) {
            if page.high_water(0) + page.high_water(1) == 0 {
                continue;
            }
            pass.set_bind_group(0, group, &[]);
            // One thread per slot, 64 to a workgroup. Slots past the high-water mark are never drawn.
            pass.dispatch_workgroups(2 * PAGE_SLOTS / 64, 1, 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_gpu_path_needs_multi_draw_and_not_metal() {
        assert!(use_gpu(Mode::Frustum, true, wgpu::Backend::Vulkan));
        assert!(use_gpu(Mode::Frustum, true, wgpu::Backend::Dx12));
        assert!(!use_gpu(Mode::Frustum, false, wgpu::Backend::Vulkan));
        assert!(!use_gpu(Mode::Frustum, true, wgpu::Backend::Metal));
        assert!(!use_gpu(Mode::Cpu, true, wgpu::Backend::Vulkan));
        assert!(!use_gpu(Mode::Off, true, wgpu::Backend::Vulkan));
    }

    #[test]
    fn params_are_the_wgsl_layout() {
        assert_eq!(std::mem::size_of::<Params>(), 112);
    }
}
