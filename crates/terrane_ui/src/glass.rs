//! Liquid glass: the frame behind a panel is blurred, bent at the panel's rounded rim (refraction),
//! tinted, and lit with a rim line and a moving sheen. Engine code: the app says where the panels are
//! and what they look like. Nothing here knows about any game.
//!
//! How a frame is drawn (see `Glass::draw`):
//! 1. The finished world is copied out of the swapchain into `backdrop` (needs `COPY_SRC` on the surface).
//! 2. A dual-filter blur (Bjorge 2015) shrinks it to 1/2, 1/4 and 1/8 size and back up. The result is a
//!    soft copy of the scene at half size, which is cheap to sample.
//! 3. Each panel is drawn over the swapchain. Inside its rounded rectangle it samples the blur, bent
//!    inward near the rim, with a little colour split at the edge. A tint, a rim line and a sheen go on
//!    top. Panels are alpha-blended premultiplied, in the order given.
//!
//! The blur runs at half size and smaller, after one full-frame copy. It runs only when `draw` gets
//! panels, so a frame with no glass pays nothing. Its cost on the PC is not measured yet.
//!
//! Versions: wgpu 24, as the rest of the engine.
use std::time::Instant;

const SHADER: &str = include_str!("glass.wgsl");
/// The most panels one frame may draw. Extra panels are skipped with a warning once per run.
pub const MAX_PANELS: usize = 128;

/// One panel of glass, in physical pixels of the frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Panel {
    /// x, y, width, height from the top left of the frame.
    pub rect: [f32; 4],
    /// Corner radius in pixels. Clamped to half the shorter side.
    pub radius: f32,
    /// How far the rim bends the view, in pixels. 0 for no refraction.
    pub refract: f32,
    /// Strength of the rim line and the sheen, 0 to 1.
    pub rim: f32,
    /// Tint at the top: rgb 0 to 1 and an alpha, which is how much tint covers the blur.
    pub tint_top: [f32; 4],
    /// Tint at the foot: rgb 0 to 1 and an alpha.
    pub tint_bottom: [f32; 4],
    /// A scrim covers the whole frame: blur and tint only, no rim or refraction.
    pub scrim: bool,
    /// How much of the panel shows, 0 (gone) to 1 (full). It fades the blur as well as the tint, so a panel that
    /// opens or closes does not show the blurred world at full strength while its tint is still fading.
    pub fade: f32,
}

/// Per-instance data as the shader reads it. Five vec4s, 80 bytes.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Instance {
    rect: [f32; 4],
    shape: [f32; 4],
    tint_top: [f32; 4],
    tint_bottom: [f32; 4],
    /// x: the fade, 0 to 1. The rest is padding.
    fade: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Globals {
    screen: [f32; 2],
    time: f32,
    _pad: f32,
}

/// Textures that depend on the frame size. Remade when the size changes.
struct Targets {
    size: [u32; 2],
    backdrop: wgpu::Texture,
    /// 1/2 size. The final blur ends here.
    half: wgpu::Texture,
    /// 1/4 size.
    quarter: wgpu::Texture,
    /// 1/8 size.
    eighth: wgpu::Texture,
}

pub struct Glass {
    format: wgpu::TextureFormat,
    sampler: wgpu::Sampler,
    pass_layout: wgpu::BindGroupLayout,
    panel_layout: wgpu::BindGroupLayout,
    down: wgpu::RenderPipeline,
    up: wgpu::RenderPipeline,
    panel: wgpu::RenderPipeline,
    globals: wgpu::Buffer,
    instances: wgpu::Buffer,
    targets: Option<Targets>,
    start: Instant,
    warned: bool,
}

fn texture(
    device: &wgpu::Device,
    label: &str,
    size: [u32; 2],
    format: wgpu::TextureFormat,
    extra: wgpu::TextureUsages,
) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: size[0].max(1),
            height: size[1].max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::RENDER_ATTACHMENT
            | extra,
        view_formats: &[],
    })
}

impl Glass {
    /// Make the glass renderer for a frame of `format`.
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Glass {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("glass"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("glass sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let tex = |binding: u32| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let samp = |binding: u32| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
            count: None,
        };
        let pass_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("glass pass"),
            entries: &[tex(0), samp(1)],
        });
        let panel_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("glass panel"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                tex(1),
                samp(2),
            ],
        });
        let pass_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("glass pass"),
            bind_group_layouts: &[Some(&pass_layout)],
            immediate_size: 0,
        });
        let blur_target = |format| {
            Some(wgpu::ColorTargetState {
                format,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })
        };
        let pass = |label: &str, fs: &str| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&pass_pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_full"),
                    buffers: &[],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some(fs),
                    targets: &[blur_target(format)],
                    compilation_options: Default::default(),
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        let down = pass("glass down", "fs_down");
        let up = pass("glass up", "fs_up");

        let panel_pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("glass panel"),
                bind_group_layouts: &[Some(&panel_layout)],
                immediate_size: 0,
            });
        let attrs = wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4, 4 => Float32x4];
        let panel = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("glass panel"),
            layout: Some(&panel_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_panel"),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Instance>() as wgpu::BufferAddress,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &attrs,
                })],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_panel"),
                // The shader returns premultiplied colour, so blend it that way.
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });

        let globals = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("glass globals"),
            size: std::mem::size_of::<Globals>() as wgpu::BufferAddress,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let instances = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("glass panels"),
            size: (MAX_PANELS * std::mem::size_of::<Instance>()) as wgpu::BufferAddress,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Glass {
            format,
            sampler,
            pass_layout,
            panel_layout,
            down,
            up,
            panel,
            globals,
            instances,
            targets: None,
            start: Instant::now(),
            warned: false,
        }
    }

    /// Blur `frame` and draw `panels` over `view` (a view of the same frame). `size` is the frame's
    /// size in pixels. The frame must have `COPY_SRC`. Panels are drawn in the order given.
    pub fn draw(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        frame: &wgpu::Texture,
        view: &wgpu::TextureView,
        size: [u32; 2],
        panels: &[Panel],
    ) {
        if panels.is_empty() {
            return;
        }
        if panels.len() > MAX_PANELS && !self.warned {
            self.warned = true;
            eprintln!(
                "glass: {} panels, only {MAX_PANELS} are drawn",
                panels.len()
            );
        }
        let panels = &panels[..panels.len().min(MAX_PANELS)];
        let [w, h] = [size[0].max(1), size[1].max(1)];
        let half = [(w / 2).max(1), (h / 2).max(1)];
        let quarter = [(w / 4).max(1), (h / 4).max(1)];
        let eighth = [(w / 8).max(1), (h / 8).max(1)];
        let fits = self.targets.as_ref().is_some_and(|t| t.size == [w, h]);
        if !fits {
            let usage = wgpu::TextureUsages::COPY_DST;
            self.targets = Some(Targets {
                size: [w, h],
                backdrop: texture(device, "glass backdrop", [w, h], self.format, usage),
                half: texture(
                    device,
                    "glass half",
                    half,
                    self.format,
                    wgpu::TextureUsages::empty(),
                ),
                quarter: texture(
                    device,
                    "glass quarter",
                    quarter,
                    self.format,
                    wgpu::TextureUsages::empty(),
                ),
                eighth: texture(
                    device,
                    "glass eighth",
                    eighth,
                    self.format,
                    wgpu::TextureUsages::empty(),
                ),
            });
        }
        let t = self.targets.as_ref().expect("targets made above");

        // 1. Copy the frame out of the swapchain.
        encoder.copy_texture_to_texture(
            wgpu::TexelCopyTextureInfo {
                texture: frame,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyTextureInfo {
                texture: &t.backdrop,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
        );

        // 2. Blur: down to 1/2, 1/4, 1/8, then back up to 1/2. Quarter is reused for the way up.
        let v = |tex: &wgpu::Texture| tex.create_view(&wgpu::TextureViewDescriptor::default());
        let (v_backdrop, v_half, v_quarter, v_eighth) =
            (v(&t.backdrop), v(&t.half), v(&t.quarter), v(&t.eighth));
        let bind = |src: &wgpu::TextureView| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("glass pass"),
                layout: &self.pass_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(src),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&self.sampler),
                    },
                ],
            })
        };
        let steps: [(
            &wgpu::RenderPipeline,
            &wgpu::TextureView,
            &wgpu::TextureView,
        ); 5] = [
            (&self.down, &v_backdrop, &v_half),
            (&self.down, &v_half, &v_quarter),
            (&self.down, &v_quarter, &v_eighth),
            (&self.up, &v_eighth, &v_quarter),
            (&self.up, &v_quarter, &v_half),
        ];
        for (pipeline, src, dst) in steps {
            let group = bind(src);
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                multiview_mask: None,
                label: Some("glass blur"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    depth_slice: None,
                    view: dst,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &group, &[]);
            pass.draw(0..3, 0..1);
        }
        // Each step's destination is written in full, so `Load` above never reads stale pixels.

        // 3. Panels over the swapchain.
        let globals = Globals {
            screen: [w as f32, h as f32],
            time: self.start.elapsed().as_secs_f32(),
            _pad: 0.0,
        };
        queue.write_buffer(&self.globals, 0, bytemuck::bytes_of(&globals));
        let data: Vec<Instance> = panels
            .iter()
            .map(|p| {
                let short = p.rect[2].min(p.rect[3]) * 0.5;
                Instance {
                    rect: p.rect,
                    shape: [
                        p.radius.clamp(0.0, short),
                        p.refract.max(0.0),
                        p.rim.clamp(0.0, 1.0),
                        if p.scrim { 0.0 } else { 1.0 },
                    ],
                    tint_top: p.tint_top,
                    tint_bottom: p.tint_bottom,
                    fade: [p.fade.clamp(0.0, 1.0), 0.0, 0.0, 0.0],
                }
            })
            .collect();
        queue.write_buffer(&self.instances, 0, bytemuck::cast_slice(&data));
        let panel_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("glass panel"),
            layout: &self.panel_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.globals.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&v_half),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        });
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            multiview_mask: None,
            label: Some("glass panels"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                depth_slice: None,
                view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
        });
        pass.set_pipeline(&self.panel);
        pass.set_bind_group(0, &panel_group, &[]);
        pass.set_vertex_buffer(0, self.instances.slice(..));
        pass.draw(0..6, 0..panels.len() as u32);
    }
}
