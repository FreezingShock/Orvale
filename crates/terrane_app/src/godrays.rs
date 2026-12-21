//! Screen-space god rays: the sun's shafts, drawn as one additive fullscreen pass over the finished frame. The shader
//! is godrays.wgsl. It reads the depth buffer, so it runs after the water and before the first-person hand and HUD.
//!
//! `TERRANE_GODRAYS` picks the quality: `off` (no pass), `low` (16 samples a pixel) or `high` (32, the default).
//! `TERRANE_GODRAYS_HALF=1` draws the rays at half width and height into their own target and adds them to the frame
//! with a bilinear upsample (about a quarter of the pixel work). Off by default until benched on the PC.
//! `TERRANE_GODRAYS_COVER=1` draws the cloud cover once a frame into a quarter-size target, and the march reads it with
//! a bilinear fetch instead of evaluating the cloud noise at every one of its 32 samples (about 1/16 of one sample's
//! noise work per pixel instead of 32 samples' worth). On by default; `TERRANE_GODRAYS_COVER=0` turns it off. Max 3/255 colour difference in captures.
//! The pass is skipped on the CPU when the sun is off screen or down, which is the same test the shader makes, so
//! the picture does not change.
//! Clouds block the rays through their cover along each sample's direction. The pass does not run under water (the water
//! pass draws its own shafts there).
//! Nothing is built per light ray or per chunk, so the cost does not grow with the size of the ocean.
//!
//! `TERRANE_GODRAYS_V2` (on by default, `0` turns it off and gives back the single-pass march above): three small passes
//! (godrays.wgsl, second version). A quarter-size mask of open, cloud-free sky weighted toward the sun's glow; a radial
//! march over that mask at half size; a soft upsample added to the frame, coloured and weighted by the hour (strong and
//! golden with the sun low, faint at noon, gone under overcast). The march reads a tiny texture instead of the depth
//! buffer, so it costs a fraction of the old pass. `low` marches 24 samples, `high` 40.

use glam::{Mat4, Vec4};

/// Samples per pixel for a `TERRANE_GODRAYS` value. Anything unknown means the default, high.
pub fn samples_for(setting: &str) -> u32 {
    match setting {
        "off" | "0" => 0,
        "low" => 16,
        _ => 32,
    }
}

/// Width and height of one cloud-cover texel in screen pixels (`TERRANE_GODRAYS_COVER`).
const COVER_SCALE: u32 = 4;
/// Second version: screen pixels per mask texel and per march texel.
const MASK_SCALE: u32 = 4;
const BLUR_SCALE: u32 = 2;

/// True unless `TERRANE_GODRAYS_V2` is set to `0`, `off` or `false`.
pub fn v2_for(setting: Option<&str>) -> bool {
    crate::look::on_unless_off(setting)
}

/// March samples per texel for the second version: 24 on `low`, 40 on `high`.
fn v2_samples(samples: u32) -> u32 {
    if samples <= 16 {
        24
    } else {
        40
    }
}

/// True when `TERRANE_GODRAYS_HALF` turns the half-resolution path on.
pub fn half_for(setting: &str) -> bool {
    matches!(setting, "1" | "on" | "true" | "half")
}

/// The pass's uniform: four floats of settings, the inverse view-projection matrix, then the pixel scale
/// (godrays.wgsl `Params`).
const PARAMS_BYTES: u64 = 16 + 64 + 16;

/// Whether the shader would draw any ray for this sun and view: the same test as godrays.wgsl (sun behind the eye,
/// below the horizon, or far off screen, where the fade is zero). When this is false the pass is skipped on the CPU.
pub fn sun_contributes(view_proj: [[f32; 4]; 4], sun: [f32; 3]) -> bool {
    let c = Mat4::from_cols_array_2d(&view_proj) * Vec4::new(sun[0], sun[1], sun[2], 0.0);
    if c.w <= 0.0 || sun[1] < -0.05 {
        return false;
    }
    let off = (c.x / c.w).abs().max((c.y / c.w).abs());
    let t = ((off - 1.0) / 1.2).clamp(0.0, 1.0);
    let fade_off = 1.0 - t * t * (3.0 - 2.0 * t);
    let t2 = ((sun[1] + 0.03) / 0.15).clamp(0.0, 1.0);
    let fade_up = t2 * t2 * (3.0 - 2.0 * t2);
    fade_off * fade_up > 0.0
}

/// The light's strength in the shader's units. Tuned by eye on the capture presets; see the session log.
const STRENGTH: f32 = 0.22;

/// The uniform the shader reads. Matches `Params` in godrays.wgsl.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Params {
    p: [f32; 4],
    inv_vp: [[f32; 4]; 4],
    q: [f32; 4],
}

/// True when `TERRANE_GODRAYS_COVER` turns the cloud-cover target on (the caller passes "1" when it is unset, so it is on by default; `0` turns it off).
pub fn cover_for(setting: &str) -> bool {
    matches!(setting, "1" | "on" | "true")
}

pub struct Pass {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    params: wgpu::Buffer,
    /// Rebuilt by `set_depth` whenever the window's depth buffer is recreated.
    bind: Option<wgpu::BindGroup>,
    samples: u32,
    /// Half-resolution path (`TERRANE_GODRAYS_HALF`): the rays go to `ray_view`, then `up_pipeline` adds them.
    half: bool,
    format: wgpu::TextureFormat,
    up_pipeline: wgpu::RenderPipeline,
    ray_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    ray_view: Option<wgpu::TextureView>,
    ray_bind: Option<wgpu::BindGroup>,
    /// Cloud-cover path (`TERRANE_GODRAYS_COVER`): `cover_pipeline` fills `cover_view`, the march reads it (group 3).
    cover: bool,
    cover_pipeline: wgpu::RenderPipeline,
    cover_layout: wgpu::BindGroupLayout,
    cover_view: Option<wgpu::TextureView>,
    cover_bind: Option<wgpu::BindGroup>,
    /// Second version (`TERRANE_GODRAYS_V2`): mask, march and composite. None when it is off.
    v2: Option<V2>,
}

/// The second version's pipelines and targets. Targets are rebuilt in `set_depth`.
struct V2 {
    mask: wgpu::RenderPipeline,
    blur: wgpu::RenderPipeline,
    comp: wgpu::RenderPipeline,
    mask_view: Option<wgpu::TextureView>,
    mask_bind: Option<wgpu::BindGroup>,
    blur_view: Option<wgpu::TextureView>,
    blur_bind: Option<wgpu::BindGroup>,
}

/// One fullscreen-triangle pipeline of the god-ray shader.
#[allow(clippy::too_many_arguments)]
fn screen_pipeline(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
    layout: &wgpu::PipelineLayout,
    label: &str,
    entry: &str,
    format: wgpu::TextureFormat,
    blend: Option<wgpu::BlendState>,
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(label),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("vs_godray"),
            buffers: &[],
            compilation_options: Default::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some(entry),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend,
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: Default::default(),
        }),
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    })
}

/// A target the size of the screen divided by `scale`, drawn to and then sampled.
fn small_target(
    device: &wgpu::Device,
    label: &str,
    width: u32,
    height: u32,
    scale: u32,
    format: wgpu::TextureFormat,
) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width: width.div_ceil(scale).max(1),
                height: height.div_ceil(scale).max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&wgpu::TextureViewDescriptor::default())
}

/// Begins a pass over `view` (cleared to black, or loaded when `load`), draws one triangle with `pipeline` and the
/// given bind groups (index, group).
fn screen_draw(
    encoder: &mut wgpu::CommandEncoder,
    label: &str,
    view: &wgpu::TextureView,
    load: bool,
    pipeline: &wgpu::RenderPipeline,
    binds: &[(u32, &wgpu::BindGroup)],
    timing: Option<wgpu::RenderPassTimestampWrites<'_>>,
) {
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some(label),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: if load {
                    wgpu::LoadOp::Load
                } else {
                    wgpu::LoadOp::Clear(wgpu::Color::BLACK)
                },
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: timing,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    pass.set_pipeline(pipeline);
    for (i, b) in binds {
        pass.set_bind_group(*i, *b, &[]);
    }
    pass.draw(0..3, 0..1);
}

impl Pass {
    /// `globals` is the layout of group 0 the world uses, so the pass binds the same frame globals.
    pub fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        globals: &wgpu::BindGroupLayout,
        setting: &str,
        half: bool,
        cover: bool,
        v2: bool,
    ) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("godrays"),
            source: wgpu::ShaderSource::Wgsl(crate::with_atmosphere!("godrays.wgsl").into()),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("godrays"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        let cover_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("godrays cover"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        // The march binds the cover target at group 3 (group 2 is the half path's ray target, used by another pipeline).
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("godrays"),
            bind_group_layouts: &[Some(globals), Some(&layout), None, Some(&cover_layout)],
            immediate_size: 0,
        });
        let cover_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("godrays cover"),
            bind_group_layouts: &[Some(globals), Some(&layout)],
            immediate_size: 0,
        });
        let cover_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("godrays cover"),
            layout: Some(&cover_pl),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_godray"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_cover"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: wgpu::TextureFormat::R8Unorm,
                    blend: None,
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
        // Additive colour, and the destination alpha is kept: the frame's own alpha is not changed.
        let additive = wgpu::BlendState {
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
        };
        // No depth attachment: the pass only reads the depth buffer, so the pipeline has no depth state.
        // Full resolution: the rays are added straight onto the frame. Half: they are written to the ray target
        // (replace, cleared first) and `up_pipeline` adds that target onto the frame.
        let (pipeline, targets_blend) = (
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("godrays"),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_godray"),
                    buffers: &[],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fs_godray"),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend: Some(if half {
                            wgpu::BlendState::REPLACE
                        } else {
                            additive
                        }),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            }),
            additive,
        );
        let ray_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("godrays up"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let up_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("godrays up"),
            bind_group_layouts: &[Some(globals), Some(&layout), Some(&ray_layout)],
            immediate_size: 0,
        });
        let up_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("godrays up"),
            layout: Some(&up_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_godray"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_godray_up"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(targets_blend),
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
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("godrays up"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let v2 = v2.then(|| {
            let step_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("godrays v2"),
                bind_group_layouts: &[Some(globals), Some(&layout), Some(&ray_layout)],
                immediate_size: 0,
            });
            V2 {
                mask: screen_pipeline(
                    device,
                    &shader,
                    &cover_pl,
                    "godrays mask",
                    "fs_ray_mask",
                    wgpu::TextureFormat::R8Unorm,
                    None,
                ),
                blur: screen_pipeline(
                    device,
                    &shader,
                    &step_layout,
                    "godrays march",
                    "fs_ray_blur",
                    wgpu::TextureFormat::R16Float,
                    None,
                ),
                // Added light, plus a little darkening of the shadowed lanes (alpha): dst * (1 - a) + src.
                comp: screen_pipeline(
                    device,
                    &shader,
                    &step_layout,
                    "godrays comp",
                    "fs_ray_comp",
                    format,
                    Some(wgpu::BlendState {
                        color: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::One,
                            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                            operation: wgpu::BlendOperation::Add,
                        },
                        alpha: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::Zero,
                            dst_factor: wgpu::BlendFactor::One,
                            operation: wgpu::BlendOperation::Add,
                        },
                    }),
                ),
                mask_view: None,
                mask_bind: None,
                blur_view: None,
                blur_bind: None,
            }
        });
        let params = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("godrays params"),
            size: PARAMS_BYTES,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            pipeline,
            layout,
            params,
            bind: None,
            samples: samples_for(setting),
            half,
            format,
            up_pipeline,
            ray_layout,
            sampler,
            ray_view: None,
            ray_bind: None,
            cover,
            cover_pipeline,
            cover_layout,
            cover_view: None,
            cover_bind: None,
            v2,
        }
    }

    /// True when the pass runs at all (`TERRANE_GODRAYS` is not `off`).
    pub fn enabled(&self) -> bool {
        self.samples > 0
    }

    /// Point the pass at the window's depth buffer. Call it at start-up and after every resize, since the buffer is
    /// recreated then.
    pub fn set_depth(
        &mut self,
        device: &wgpu::Device,
        depth: &wgpu::TextureView,
        width: u32,
        height: u32,
    ) {
        // The cover target: a quarter-size grid with the cover path on, a 1x1 stand-in otherwise (group 3 is always bound).
        let (cw, ch) = if self.cover {
            (
                width.div_ceil(COVER_SCALE).max(1),
                height.div_ceil(COVER_SCALE).max(1),
            )
        } else {
            (1, 1)
        };
        let cview = device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("godrays cover"),
                size: wgpu::Extent3d {
                    width: cw,
                    height: ch,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::R8Unorm,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&wgpu::TextureViewDescriptor::default());
        self.cover_bind = Some(device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("godrays cover"),
            layout: &self.cover_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&cview),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        }));
        self.cover_view = Some(cview);
        if self.half {
            let view = device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some("godrays half"),
                    size: wgpu::Extent3d {
                        width: width.div_ceil(2).max(1),
                        height: height.div_ceil(2).max(1),
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: self.format,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                        | wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                })
                .create_view(&wgpu::TextureViewDescriptor::default());
            self.ray_bind = Some(device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("godrays up"),
                layout: &self.ray_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&self.sampler),
                    },
                ],
            }));
            self.ray_view = Some(view);
        }
        if let Some(v2) = &mut self.v2 {
            let step_bind = |view: &wgpu::TextureView, label: &str| {
                device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some(label),
                    layout: &self.ray_layout,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: wgpu::BindingResource::TextureView(view),
                        },
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: wgpu::BindingResource::Sampler(&self.sampler),
                        },
                    ],
                })
            };
            let mask = small_target(
                device,
                "godrays mask",
                width,
                height,
                MASK_SCALE,
                wgpu::TextureFormat::R8Unorm,
            );
            let blur = small_target(
                device,
                "godrays march",
                width,
                height,
                BLUR_SCALE,
                wgpu::TextureFormat::R16Float,
            );
            v2.mask_bind = Some(step_bind(&mask, "godrays mask"));
            v2.blur_bind = Some(step_bind(&blur, "godrays march"));
            v2.mask_view = Some(mask);
            v2.blur_view = Some(blur);
        }
        self.bind = Some(device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("godrays"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(depth),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: self.params.as_entire_binding(),
                },
            ],
        }));
    }

    /// Add the rays to the frame. The caller has begun a pass with the frame's colour view and no depth attachment,
    /// and `globals` is the frame's group 0. `view_proj` is the frame's matrix (the same one the world uses), `time`
    /// is the sky clock in seconds, for the slow drift of the streaks.
    pub fn run(
        &self,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        globals: &wgpu::BindGroup,
        view_proj: [[f32; 4]; 4],
        sun: [f32; 3],
        time: f32,
        timer: Option<&crate::gpu_time::GpuTimer>,
    ) {
        let Some(bind) = &self.bind else { return };
        // Off screen, behind the eye or down: the shader would add nothing, so do not run the pass at all.
        if !self.enabled() || !sun_contributes(view_proj, sun) {
            return;
        }
        let inv = Mat4::from_cols_array_2d(&view_proj).inverse();
        if let Some(v2) = &self.v2 {
            let uniform = Params {
                p: [v2_samples(self.samples) as f32, 0.0, time, 1.0],
                inv_vp: inv.to_cols_array_2d(),
                q: [MASK_SCALE as f32, BLUR_SCALE as f32, 0.0, 1.0],
            };
            queue.write_buffer(&self.params, 0, bytemuck::bytes_of(&uniform));
            let (Some(mask_view), Some(mask_bind), Some(blur_view), Some(blur_bind)) =
                (&v2.mask_view, &v2.mask_bind, &v2.blur_view, &v2.blur_bind)
            else {
                return;
            };
            screen_draw(
                encoder,
                "godrays mask",
                mask_view,
                false,
                &v2.mask,
                &[(0, globals), (1, bind)],
                timer.map(|t| t.begin(crate::gpu_time::GODRAYS)),
            );
            screen_draw(
                encoder,
                "godrays march",
                blur_view,
                false,
                &v2.blur,
                &[(0, globals), (1, bind), (2, mask_bind)],
                None,
            );
            screen_draw(
                encoder,
                "godrays comp",
                view,
                true,
                &v2.comp,
                &[(0, globals), (1, bind), (2, blur_bind)],
                timer.map(|t| t.end(crate::gpu_time::GODRAYS)),
            );
            return;
        }
        let scale = if self.half { 2.0 } else { 1.0 };
        let uniform = Params {
            p: [self.samples as f32, 0.0, time, STRENGTH],
            inv_vp: inv.to_cols_array_2d(),
            q: [
                scale,
                COVER_SCALE as f32,
                if self.cover { 1.0 } else { 0.0 },
                0.0,
            ],
        };
        queue.write_buffer(&self.params, 0, bytemuck::bytes_of(&uniform));
        let Some(cover_bind) = &self.cover_bind else {
            return;
        };
        // Cloud cover for this frame on the coarse grid, before the march reads it.
        if self.cover {
            if let Some(cview) = &self.cover_view {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("godrays cover"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: cview,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: timer.map(|t| t.begin(crate::gpu_time::GODRAYS)),
                    occlusion_query_set: None,
                    multiview_mask: None,
                });
                pass.set_pipeline(&self.cover_pipeline);
                pass.set_bind_group(0, globals, &[]);
                pass.set_bind_group(1, bind, &[]);
                pass.draw(0..3, 0..1);
            }
        }
        if self.half {
            let (Some(ray_view), Some(ray_bind)) = (&self.ray_view, &self.ray_bind) else {
                return;
            };
            {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("godrays half"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: ray_view,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: if self.cover {
                        None
                    } else {
                        timer.map(|t| t.begin(crate::gpu_time::GODRAYS))
                    },
                    occlusion_query_set: None,
                    multiview_mask: None,
                });
                pass.set_pipeline(&self.pipeline);
                pass.set_bind_group(0, globals, &[]);
                pass.set_bind_group(1, bind, &[]);
                pass.set_bind_group(3, cover_bind, &[]);
                pass.draw(0..3, 0..1);
            }
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("godrays up"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: timer.map(|t| t.end(crate::gpu_time::GODRAYS)),
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.up_pipeline);
            pass.set_bind_group(0, globals, &[]);
            pass.set_bind_group(1, bind, &[]);
            pass.set_bind_group(2, ray_bind, &[]);
            pass.draw(0..3, 0..1);
        } else {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("godrays"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: if self.cover {
                    timer.map(|t| t.end(crate::gpu_time::GODRAYS))
                } else {
                    timer.map(|t| t.render(crate::gpu_time::GODRAYS))
                },
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, globals, &[]);
            pass.set_bind_group(1, bind, &[]);
            pass.set_bind_group(3, cover_bind, &[]);
            pass.draw(0..3, 0..1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn godray_shader_parses_and_validates() {
        let module = wgpu::naga::front::wgsl::parse_str(crate::with_atmosphere!("godrays.wgsl"))
            .expect("godrays.wgsl does not parse");
        wgpu::naga::valid::Validator::new(
            wgpu::naga::valid::ValidationFlags::all(),
            wgpu::naga::valid::Capabilities::empty(),
        )
        .validate(&module)
        .expect("godrays.wgsl does not validate");
    }

    #[test]
    fn quality_settings_map_to_sample_counts() {
        assert_eq!(samples_for("off"), 0);
        assert_eq!(samples_for("0"), 0);
        assert_eq!(samples_for("low"), 16);
        assert_eq!(samples_for("high"), 32);
        assert_eq!(samples_for("anything else"), 32);
    }

    #[test]
    fn v2_is_on_unless_turned_off() {
        assert!(v2_for(None));
        assert!(v2_for(Some("1")));
        assert!(!v2_for(Some("0")));
        assert!(!v2_for(Some("off")));
        assert_eq!(v2_samples(16), 24);
        assert_eq!(v2_samples(32), 40);
    }

    #[test]
    fn cover_flag_values() {
        assert!(cover_for("1"));
        assert!(!cover_for(""));
        assert!(!cover_for("0"));
    }

    #[test]
    fn half_flag_values() {
        assert!(half_for("1"));
        assert!(half_for("on"));
        assert!(!half_for(""));
        assert!(!half_for("0"));
    }

    #[test]
    fn sun_test_matches_the_shader_gate() {
        // A view-projection whose w is -z, so a sun at (x, y, -1) lands at ndc (x, y) with w 1.
        let vp = [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, -1.0],
            [0.0, 0.0, 0.0, 0.0],
        ];
        assert!(
            sun_contributes(vp, [0.0, 0.5, -1.0]),
            "sun up in view should contribute"
        );
        assert!(
            !sun_contributes(vp, [0.0, -0.5, -1.0]),
            "sun below the horizon should not"
        );
        assert!(
            !sun_contributes(vp, [50.0, 0.3, -1.0]),
            "sun far off screen should not"
        );
        assert!(
            !sun_contributes(vp, [0.0, 0.5, 1.0]),
            "sun behind the eye should not"
        );
    }
}
