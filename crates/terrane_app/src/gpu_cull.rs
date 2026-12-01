//! GPU culling for chunk draws.
//!
//! Each frame a compute shader (`gpu_cull.wgsl`) reads every chunk's box from the pool and writes one
//! DrawIndirect entry per slot: the vertex count when the chunk is drawn, 0 when it is not. The world
//! then takes one multi-draw per page, so the CPU does not test chunks one by one.
//!
//! Occlusion uses a depth pyramid (Hi-Z, `hiz.wgsl`). Level 0 is the depth buffer. Each level above holds
//! the farthest depth of the 2x2 texels below it, so a texel says how far the scene reaches over its area.
//! A chunk whose nearest corner lies behind that depth is hidden. Two passes keep this exact:
//!   A. before drawing, test against last frame's pyramid and last frame's camera. Draw what passes.
//!   B. after pass A is drawn, rebuild the pyramid from this frame's depth and re-test the chunks A hid
//!      with this camera. Draw what is now visible. Nothing is held back for a frame.
//! The pyramid is built once per frame, after the first draws. Pass A of the next frame reads it. It is
//! missing the chunks pass B revealed, which only means less culling, never a chunk wrongly hidden.
//!
//! Metal and older GPUs without multi-draw use the CPU path: a frustum test per chunk, then one direct
//! draw for each visible chunk, from the same pooled buffers. No occlusion there.

use crate::cull::Frustum;
use crate::pool::{Pool, PAGE_SLOTS};
use glam::Mat4;

/// Which culling runs. From the environment variable `TERRANE_CULL`, for tests on any machine:
/// `off` draws every chunk, `cpu` culls on the CPU, `full` culls on the GPU with Hi-Z occlusion,
/// anything else (the default, `frustum`) culls on the GPU by view frustum only.
/// The default is `frustum` because occlusion held back 5 of 386 chunks at the spawn view and adds a
/// pyramid build and a second cull pass every frame. Set `TERRANE_CULL=full` to test occlusion again.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Off,
    Cpu,
    Frustum,
    Full,
}

impl Mode {
    pub fn from_env() -> Mode {
        match std::env::var("TERRANE_CULL").as_deref() {
            Ok("off") => Mode::Off,
            Ok("cpu") => Mode::Cpu,
            Ok("full") => Mode::Full,
            _ => Mode::Frustum,
        }
    }
}

/// True when the GPU path runs: the mode asks for it, the device can multi-draw, and the backend is
/// not Metal. On Metal wgpu 24 turns a multi-draw into one draw per entry, including the empty ones,
/// so the CPU path (which skips the chunks outside the frustum) makes fewer calls there.
pub fn use_gpu(mode: Mode, multi_draw: bool, backend: wgpu::Backend) -> bool {
    matches!(mode, Mode::Frustum | Mode::Full) && multi_draw && backend != wgpu::Backend::Metal
}

/// Uniforms for one culling pass. 256 bytes, the same layout as WGSL `Params`.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Params {
    planes: [[f32; 4]; 6],
    cur_vp: [[f32; 4]; 4],
    prev_vp: [[f32; 4]; 4],
    /// Screen width and height in pixels.
    screen: [f32; 4],
    /// x: 0 for pass A, 1 for pass B. y: 1 when the pyramid holds a finished frame.
    mode: [u32; 4],
}

/// The depth pyramid. Level 0 is the depth buffer copied in, at the screen size rounded up to a power of two
/// so every level halves exactly. Texels outside the screen hold 0, which hides nothing.
struct Hiz {
    _texture: wgpu::Texture,
    /// All levels, for the cull shader to read.
    all: wgpu::TextureView,
    /// One view per level, for the build passes to write (and read, for the level above).
    levels: Vec<wgpu::TextureView>,
    /// `reduce[k]` reads level k and writes level k + 1.
    reduce: Vec<wgpu::BindGroup>,
    /// Level 0 size.
    base: [u32; 2],
    /// Screen size in pixels.
    screen: [u32; 2],
}

impl Hiz {
    fn new(
        device: &wgpu::Device,
        reduce_layout: &wgpu::BindGroupLayout,
        width: u32,
        height: u32,
    ) -> Hiz {
        let screen = [width.max(1), height.max(1)];
        let base = [screen[0].next_power_of_two(), screen[1].next_power_of_two()];
        let mips = 32 - base[0].max(base[1]).leading_zeros();
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("hi-z"),
            size: wgpu::Extent3d {
                width: base[0],
                height: base[1],
                depth_or_array_layers: 1,
            },
            mip_level_count: mips,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R32Float,
            usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let all = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let levels: Vec<wgpu::TextureView> = (0..mips)
            .map(|m| {
                texture.create_view(&wgpu::TextureViewDescriptor {
                    base_mip_level: m,
                    mip_level_count: Some(1),
                    ..Default::default()
                })
            })
            .collect();
        let reduce = (1..mips as usize)
            .map(|m| {
                device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("hi-z reduce"),
                    layout: reduce_layout,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 2,
                            resource: wgpu::BindingResource::TextureView(&levels[m - 1]),
                        },
                        wgpu::BindGroupEntry {
                            binding: 3,
                            resource: wgpu::BindingResource::TextureView(&levels[m]),
                        },
                    ],
                })
            })
            .collect();
        Hiz {
            _texture: texture,
            all,
            levels,
            reduce,
            base,
            screen,
        }
    }
}

/// Running state and pipelines for the GPU path.
pub struct Culler {
    /// Occlusion on: the depth pyramid is built and pass B runs.
    pub occlusion: bool,
    /// The pyramid holds the depth of the previous frame, so pass A may use it.
    hiz_ready: bool,
    /// View-projection of the previous frame, the camera the pyramid was drawn from.
    prev_vp: Mat4,
    cull_pipe: wgpu::ComputePipeline,
    cull_layout: wgpu::BindGroupLayout,
    copy_pipe: wgpu::ComputePipeline,
    copy_layout: wgpu::BindGroupLayout,
    reduce_pipe: wgpu::ComputePipeline,
    reduce_layout: wgpu::BindGroupLayout,
    params: [wgpu::Buffer; 2],
    hiz: Hiz,
    /// Cull bind groups for each page, `[pass A, pass B]`, made on first use. Pages are never freed or
    /// replaced, so an entry stays valid until the pyramid is replaced by a resize.
    cull_groups: Vec<[wgpu::BindGroup; 2]>,
}

/// The cull bind group for one page and one pass.
fn cull_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    params: &wgpu::Buffer,
    page: &crate::pool::Page,
    which: usize,
    pyramid: &wgpu::TextureView,
) -> wgpu::BindGroup {
    let (args, cand) = (&page.args[which], &page.cand);
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("cull"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: params.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: page.records.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: args.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: cand.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 4,
                resource: wgpu::BindingResource::TextureView(pyramid),
            },
        ],
    })
}

fn compute_pipeline(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    module: &wgpu::ShaderModule,
    entry: &str,
) -> wgpu::ComputePipeline {
    let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some(entry),
        bind_group_layouts: &[layout],
        push_constant_ranges: &[],
    });
    device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some(entry),
        layout: Some(&pl),
        module,
        entry_point: Some(entry),
        compilation_options: Default::default(),
        cache: None,
    })
}

fn groups(n: u32) -> u32 {
    n.div_ceil(8)
}

impl Culler {
    pub fn new(device: &wgpu::Device, occlusion: bool, width: u32, height: u32) -> Culler {
        let cull_src = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("cull"),
            source: wgpu::ShaderSource::Wgsl(include_str!("gpu_cull.wgsl").into()),
        });
        let hiz_src = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("hi-z"),
            source: wgpu::ShaderSource::Wgsl(include_str!("hiz.wgsl").into()),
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
        let cull_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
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
                storage(3, false),
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: compute,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
            ],
        });
        let copy_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("hi-z copy"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: compute,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: compute,
                    ty: wgpu::BindingType::StorageTexture {
                        access: wgpu::StorageTextureAccess::WriteOnly,
                        format: wgpu::TextureFormat::R32Float,
                        view_dimension: wgpu::TextureViewDimension::D2,
                    },
                    count: None,
                },
            ],
        });
        let reduce_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("hi-z reduce"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: compute,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: compute,
                    ty: wgpu::BindingType::StorageTexture {
                        access: wgpu::StorageTextureAccess::WriteOnly,
                        format: wgpu::TextureFormat::R32Float,
                        view_dimension: wgpu::TextureViewDimension::D2,
                    },
                    count: None,
                },
            ],
        });
        let params = std::array::from_fn(|_| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("cull params"),
                size: std::mem::size_of::<Params>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        });
        let cull_pipe = compute_pipeline(device, &cull_layout, &cull_src, "cull");
        let copy_pipe = compute_pipeline(device, &copy_layout, &hiz_src, "copy_depth");
        let reduce_pipe = compute_pipeline(device, &reduce_layout, &hiz_src, "reduce");
        let hiz = Hiz::new(device, &reduce_layout, width, height);
        Culler {
            occlusion,
            hiz_ready: false,
            prev_vp: Mat4::IDENTITY,
            cull_pipe,
            cull_layout,
            copy_pipe,
            copy_layout,
            reduce_pipe,
            reduce_layout,
            params,
            hiz,
            cull_groups: Vec::new(),
        }
    }

    /// The window changed size: the pyramid is rebuilt, and pass A must not use the old one.
    pub fn resize(&mut self, device: &wgpu::Device, width: u32, height: u32) {
        self.hiz = Hiz::new(device, &self.reduce_layout, width, height);
        self.hiz_ready = false;
        // The cached bind groups point at the old pyramid.
        self.cull_groups.clear();
    }

    /// Writes both passes' uniforms for this frame. Call before the frame's encoder is submitted.
    pub fn write_params(&self, queue: &wgpu::Queue, vp: Mat4, frustum: &Frustum) {
        let base = Params {
            planes: frustum.planes(),
            cur_vp: vp.to_cols_array_2d(),
            prev_vp: self.prev_vp.to_cols_array_2d(),
            screen: [
                self.hiz.screen[0] as f32,
                self.hiz.screen[1] as f32,
                0.0,
                0.0,
            ],
            mode: [0, self.hiz_ready as u32, 0, 0],
        };
        queue.write_buffer(&self.params[0], 0, bytemuck::bytes_of(&base));
        let pass_b = Params {
            mode: [1, 1, 0, 0],
            ..base
        };
        queue.write_buffer(&self.params[1], 0, bytemuck::bytes_of(&pass_b));
    }

    /// Runs culling pass `which` (0 = A, 1 = B) over every page that holds chunks.
    pub fn cull(
        &mut self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        pool: &Pool,
        which: usize,
        timing: Option<wgpu::ComputePassTimestampWrites<'_>>,
    ) {
        // Make the bind groups for pages added since the last call. Both passes are made together.
        for page in &pool.pages[self.cull_groups.len()..] {
            let pair = [0, 1].map(|w| {
                cull_group(
                    device,
                    &self.cull_layout,
                    &self.params[w],
                    page,
                    w,
                    &self.hiz.all,
                )
            });
            self.cull_groups.push(pair);
        }
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("cull"),
            timestamp_writes: timing,
        });
        pass.set_pipeline(&self.cull_pipe);
        for (page, groups) in pool.pages.iter().zip(&self.cull_groups) {
            if page.high_water(0) + page.high_water(1) == 0 {
                continue;
            }
            pass.set_bind_group(0, &groups[which], &[]);
            // One thread per slot, 64 to a workgroup. Slots past the high-water mark are never drawn.
            pass.dispatch_workgroups(2 * PAGE_SLOTS / 64, 1, 1);
        }
    }

    /// Rebuilds the depth pyramid from `depth`: copy the depth into level 0, then take the farthest depth
    /// of each 2x2 block, level by level. All of it is one compute pass; each dispatch waits for the one
    /// before it, which wgpu handles for storage and sampled textures in the same pass.
    pub fn build_hiz(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        depth: &wgpu::TextureView,
        timing: Option<wgpu::ComputePassTimestampWrites<'_>>,
    ) {
        let copy = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("hi-z copy"),
            layout: &self.copy_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(depth),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&self.hiz.levels[0]),
                },
            ],
        });
        let [bw, bh] = self.hiz.base;
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("hi-z"),
            timestamp_writes: timing,
        });
        pass.set_pipeline(&self.copy_pipe);
        pass.set_bind_group(0, &copy, &[]);
        pass.dispatch_workgroups(groups(bw), groups(bh), 1);
        pass.set_pipeline(&self.reduce_pipe);
        for (k, bg) in self.hiz.reduce.iter().enumerate() {
            let level = k as u32 + 1;
            let (w, h) = ((bw >> level).max(1), (bh >> level).max(1));
            pass.set_bind_group(0, bg, &[]);
            pass.dispatch_workgroups(groups(w), groups(h), 1);
        }
    }

    /// Called at the end of a frame drawn from `vp`. The pyramid built this frame came from this frame's
    /// depth and camera, so it is what next frame's pass A tests against.
    pub fn finish(&mut self, vp: Mat4) {
        self.prev_vp = vp;
        self.hiz_ready = self.occlusion;
    }

    /// Debug only (`TERRANE_CULL_STATS`). Copies the culling results back and waits for the GPU, so it
    /// slows the frame. Counts records drawn in pass A, held back by occlusion, and drawn in pass B.
    pub fn read_stats(&self, device: &wgpu::Device, queue: &wgpu::Queue, pool: &Pool) -> Stats {
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        let mut staged = Vec::new();
        let n = 2 * PAGE_SLOTS as u64;
        for page in &pool.pages {
            let make = |size: u64| {
                device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("cull stats"),
                    size,
                    usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                })
            };
            let (a, b, c) = (make(n * 16), make(n * 16), make(n * 4));
            encoder.copy_buffer_to_buffer(&page.args[0], 0, &a, 0, n * 16);
            encoder.copy_buffer_to_buffer(&page.args[1], 0, &b, 0, n * 16);
            encoder.copy_buffer_to_buffer(&page.cand, 0, &c, 0, n * 4);
            let used = [page.high_water(0), page.high_water(1)];
            staged.push((used, a, b, c));
        }
        queue.submit(Some(encoder.finish()));
        for (_, a, b, c) in &staged {
            for buf in [a, b, c] {
                buf.slice(..).map_async(wgpu::MapMode::Read, |_| {});
            }
        }
        let _ = device.poll(wgpu::Maintain::Wait);
        let mut stats = Stats {
            chunks: pool.chunks.len(),
            drawn_a: 0,
            held_back: 0,
            drawn_b: 0,
        };
        for (used, a, b, c) in &staged {
            let (wa, wb, wc) = (words(a), words(b), words(c));
            for kind in 0..2 {
                for i in 0..used[kind] as usize {
                    let k = kind * PAGE_SLOTS as usize + i;
                    stats.drawn_a += (wa[k * 4] > 0) as u32;
                    stats.drawn_b += (wb[k * 4] > 0) as u32;
                    stats.held_back += wc[k];
                }
            }
        }
        stats
    }
}

/// Culling counts from `Culler::read_stats`.
pub struct Stats {
    pub chunks: usize,
    pub drawn_a: u32,
    pub held_back: u32,
    pub drawn_b: u32,
}

fn words(buf: &wgpu::Buffer) -> Vec<u32> {
    let view = buf.slice(..).get_mapped_range();
    let out: Vec<u32> = bytemuck::cast_slice(&view).to_vec();
    drop(view);
    buf.unmap();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_gpu_path_needs_multi_draw_and_not_metal() {
        assert!(use_gpu(Mode::Full, true, wgpu::Backend::Vulkan));
        assert!(use_gpu(Mode::Frustum, true, wgpu::Backend::Dx12));
        assert!(!use_gpu(Mode::Full, false, wgpu::Backend::Vulkan));
        assert!(!use_gpu(Mode::Full, true, wgpu::Backend::Metal));
        assert!(!use_gpu(Mode::Cpu, true, wgpu::Backend::Vulkan));
        assert!(!use_gpu(Mode::Off, true, wgpu::Backend::Vulkan));
    }
}
