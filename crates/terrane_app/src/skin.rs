//! GPU skinning for figures (on by default since the PC check of 13 Dec; `TERRANE_GPU_SKIN=0` goes back to the CPU).
//!
//! With it off, `actor::Frame` builds every figure's triangles on the CPU each frame and uploads them all (about
//! 4,700 vertices, 150 KB, per creature). With it on, each `Model`'s faces go to the GPU once, in model units with
//! the joint each hangs from, and a frame sends only each figure's joint matrices and hit-flash tint (784 bytes).
//! The vertex shader (`vs_skin` in actor.wgsl) does the same sums the CPU did: the joint's matrix moves the point,
//! and the face normal goes through the same matrix and is normalised. The fragment shader is the actor one, so
//! lighting, shadows and fog are unchanged.
//!
//! Skinned figures are solid (alpha 255, lit or glowing), so they draw with the solid actors before the water.
//! A model's GPU mesh is dropped when no figure has used it for `IDLE_FRAMES` frames.
use bytemuck::{Pod, Zeroable};
use glam::Mat4;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use terrane_core::anim::JOINTS;

/// Whether figures are skinned on the GPU (default yes; `TERRANE_GPU_SKIN=0` or `off` turns it off).
pub fn on() -> bool {
    // Unit tests read the CPU triangles in `Frame::world`, so they keep the CPU path.
    if cfg!(test) {
        return false;
    }
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        std::env::var("TERRANE_GPU_SKIN")
            .map(|v| v != "0" && v != "off")
            .unwrap_or(true)
    })
}

/// One face corner in model units: position and kind (lit or glowing), the face's unit normal before any joint
/// moves it, colour, and the joint it hangs from.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, PartialEq)]
pub struct SkinVert {
    pub pos: [f32; 4],
    pub nrm: [f32; 3],
    pub rgba: [u8; 4],
    pub joint: u32,
}

const SKIN_VERT_BYTES: u64 = std::mem::size_of::<SkinVert>() as u64;

/// One figure's joint matrices and hit flash (rgb 0..255 target, a = how far to pull), as the shader reads them.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct FigureGpu {
    pub mats: [[f32; 16]; JOINTS],
    pub tint: [f32; 4],
}

const FIGURE_BYTES: u64 = std::mem::size_of::<FigureGpu>() as u64;

/// A model's faces for the GPU, built once with the model. `id` names it in the renderer's cache.
#[derive(Clone)]
pub struct Mesh {
    pub id: u32,
    pub verts: Arc<[SkinVert]>,
}

impl Mesh {
    pub fn new(verts: Vec<SkinVert>) -> Mesh {
        static NEXT: AtomicU32 = AtomicU32::new(1);
        Mesh {
            id: NEXT.fetch_add(1, Ordering::Relaxed),
            verts: verts.into(),
        }
    }
}

/// One skinned figure this frame.
pub struct Draw {
    pub mesh: Mesh,
    pub figure: FigureGpu,
}

impl Draw {
    pub fn new(mesh: &Mesh, mats: &[Mat4; JOINTS], tint: [u8; 3], amount: f32) -> Draw {
        Draw {
            mesh: mesh.clone(),
            figure: FigureGpu {
                mats: mats.map(|m| m.to_cols_array()),
                tint: [
                    tint[0] as f32,
                    tint[1] as f32,
                    tint[2] as f32,
                    amount.clamp(0.0, 1.0),
                ],
            },
        }
    }
}

/// Frames a cached mesh may go unused before its buffer is freed.
const IDLE_FRAMES: u64 = 600;

struct Cached {
    buffer: wgpu::Buffer,
    count: u32,
    used: u64,
}

/// The GPU side: the pipeline, the figures' storage buffer and the cache of model meshes.
pub struct Skinner {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    figures: wgpu::Buffer,
    capacity: u64,
    bind: wgpu::BindGroup,
    meshes: HashMap<u32, Cached>,
    /// This frame's draws: mesh id and figure index.
    draws: Vec<u32>,
    staging: Vec<FigureGpu>,
    frame: u64,
    /// Bytes sent this frame (figures plus any newly cached meshes), for the bench and the frame log.
    pub uploaded: u64,
}

impl Skinner {
    pub fn new(
        device: &wgpu::Device,
        shader: &wgpu::ShaderModule,
        groups: [&wgpu::BindGroupLayout; 2],
        target: wgpu::ColorTargetState,
        depth: wgpu::TextureFormat,
    ) -> Skinner {
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("skin figures"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("skin"),
            bind_group_layouts: &[Some(groups[0]), Some(groups[1]), Some(&layout)],
            immediate_size: 0,
        });
        let vertex = wgpu::VertexBufferLayout {
            array_stride: SKIN_VERT_BYTES,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x3, 2 => Unorm8x4, 3 => Uint32],
        };
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("actor skin"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: Some("vs_skin"),
                buffers: &[Some(vertex)],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: shader,
                entry_point: Some("fs_actor"),
                targets: &[Some(target)],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState {
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: depth,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        let capacity = 64 * FIGURE_BYTES;
        let figures = Self::figure_buffer(device, capacity);
        let bind = Self::bind(device, &layout, &figures);
        Skinner {
            pipeline,
            layout,
            figures,
            capacity,
            bind,
            meshes: HashMap::new(),
            draws: Vec::new(),
            staging: Vec::new(),
            frame: 0,
            uploaded: 0,
        }
    }

    fn figure_buffer(device: &wgpu::Device, size: u64) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("skin figures"),
            size,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    fn bind(
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        buffer: &wgpu::Buffer,
    ) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("skin figures"),
            layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 1,
                resource: buffer.as_entire_binding(),
            }],
        })
    }

    /// Sends this frame's figures, and the mesh of any model not seen before.
    pub fn upload(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, draws: &[Draw]) {
        use wgpu::util::DeviceExt;
        self.frame += 1;
        self.uploaded = 0;
        self.draws.clear();
        self.staging.clear();
        for d in draws {
            let frame = self.frame;
            let mut fresh = 0;
            let c = self.meshes.entry(d.mesh.id).or_insert_with(|| {
                fresh = d.mesh.verts.len() as u64 * SKIN_VERT_BYTES;
                Cached {
                    buffer: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                        label: Some("skin mesh"),
                        contents: bytemuck::cast_slice(&d.mesh.verts),
                        usage: wgpu::BufferUsages::VERTEX,
                    }),
                    count: d.mesh.verts.len() as u32,
                    used: frame,
                }
            });
            c.used = frame;
            self.uploaded += fresh;
            if c.count == 0 {
                continue;
            }
            self.draws.push(d.mesh.id);
            self.staging.push(d.figure);
        }
        let frame = self.frame;
        self.meshes.retain(|_, c| frame - c.used < IDLE_FRAMES);
        if self.staging.is_empty() {
            return;
        }
        let need = self.staging.len() as u64 * FIGURE_BYTES;
        if need > self.capacity {
            self.capacity = need.next_power_of_two();
            self.figures = Self::figure_buffer(device, self.capacity);
            self.bind = Self::bind(device, &self.layout, &self.figures);
        }
        queue.write_buffer(&self.figures, 0, bytemuck::cast_slice(&self.staging));
        self.uploaded += need;
    }

    /// Draws this frame's figures: one draw per figure, its index passed as the instance.
    pub fn draw<'a>(&'a self, pass: &mut wgpu::RenderPass<'a>) {
        if self.draws.is_empty() {
            return;
        }
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(2, &self.bind, &[]);
        for (i, id) in self.draws.iter().enumerate() {
            let c = &self.meshes[id];
            pass.set_vertex_buffer(0, c.buffer.slice(..));
            let i = i as u32;
            pass.draw(0..c.count, i..i + 1);
        }
    }
}
