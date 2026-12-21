//! The frame's last world step: bloom and the colour grade (post.wgsl). It runs after the world, the water, the god rays
//! and the first-person hand, and before the HUD, so menus and text are never graded or blurred.
//!
//! Switches (all on by default):
//! - `TERRANE_BLOOM=0`: no glow. The chain of half-size targets is skipped entirely.
//! - `TERRANE_GRADE=0`: no film curve, split tone, night shift or vignette.
//! - `TERRANE_POST=0` (or `TERRANE_LIGHTING=old`): the whole pass is skipped, with no frame copy.
//!
//! Cost: one copy of the frame, a bright pass at half size, four steps down and four up the chain (each a quarter of the
//! one before), and one full-size pass that reads the copy and the glow. No per-object work.

use crate::look::on_unless_off;

/// Levels in the glow chain: half, quarter, eighth, sixteenth and thirty-second size.
const LEVELS: usize = 5;
/// The glow's strength in the final mix.
const BLOOM: f32 = 0.11;
/// Light above this (brightest channel, 0 to 1) starts to glow.
const THRESHOLD: f32 = 0.80;
/// Each step up adds the coarser level at this weight.
const UP_WEIGHT: f32 = 0.85;
/// The glow chain's colour format: soft gradients need more than 8 bits.
const GLOW_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

/// The pass's switches, from the environment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Switches {
    pub bloom: bool,
    pub grade: bool,
}

impl Switches {
    /// From a lookup of environment variables. None when the pass is off altogether.
    pub fn from(get: impl Fn(&str) -> Option<String>) -> Option<Switches> {
        if get("TERRANE_LIGHTING").as_deref() == Some("old")
            || !on_unless_off(get("TERRANE_POST").as_deref())
        {
            return None;
        }
        let s = Switches {
            bloom: on_unless_off(get("TERRANE_BLOOM").as_deref()),
            grade: on_unless_off(get("TERRANE_GRADE").as_deref()),
        };
        (s.bloom || s.grade).then_some(s)
    }
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Params {
    p: [f32; 4],
    q: [f32; 4],
}

/// One step's source binding and uniform.
struct Step {
    bind: wgpu::BindGroup,
}

pub struct Pass {
    on: Switches,
    format: wgpu::TextureFormat,
    src_layout: wgpu::BindGroupLayout,
    glow_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    bright: wgpu::RenderPipeline,
    down: wgpu::RenderPipeline,
    up: wgpu::RenderPipeline,
    fin: wgpu::RenderPipeline,
    /// Rebuilt by `resize`.
    targets: Option<Targets>,
}

struct Targets {
    copy: wgpu::Texture,
    levels: Vec<wgpu::TextureView>,
    bright: Step,
    downs: Vec<Step>,
    ups: Vec<Step>,
    fin: Step,
    glow: wgpu::BindGroup,
    /// Keeps the uniform buffers alive with their bind groups.
    _buffers: Vec<wgpu::Buffer>,
}

fn tex_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        },
        count: None,
    }
}

impl Pass {
    /// None when the pass is switched off, or when the frame cannot be copied (`can_copy` false).
    pub fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        globals: &wgpu::BindGroupLayout,
        can_copy: bool,
    ) -> Option<Self> {
        let on = Switches::from(|k| std::env::var(k).ok())?;
        if !can_copy {
            return None;
        }
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("post"),
            source: wgpu::ShaderSource::Wgsl(crate::with_atmosphere!("post.wgsl").into()),
        });
        let src_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("post src"),
            entries: &[
                tex_entry(0),
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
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
        let glow_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("post glow"),
            entries: &[tex_entry(0)],
        });
        let chain = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("post chain"),
            bind_group_layouts: &[Some(globals), Some(&src_layout)],
            immediate_size: 0,
        });
        let fin_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("post final"),
            bind_group_layouts: &[Some(globals), Some(&src_layout), Some(&glow_layout)],
            immediate_size: 0,
        });
        let make = |layout: &wgpu::PipelineLayout,
                    label: &str,
                    entry: &str,
                    fmt: wgpu::TextureFormat,
                    blend: Option<wgpu::BlendState>| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_post"),
                    buffers: &[],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some(entry),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: fmt,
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
        };
        let add = wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::One,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent::OVER,
        };
        let bright = make(&chain, "post bright", "fs_bright", GLOW_FORMAT, None);
        let down = make(&chain, "post down", "fs_down", GLOW_FORMAT, None);
        let up = make(&chain, "post up", "fs_up", GLOW_FORMAT, Some(add));
        let fin = make(&fin_layout, "post final", "fs_final", format, None);
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("post"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        Some(Pass {
            on,
            format,
            src_layout,
            glow_layout,
            sampler,
            bright,
            down,
            up,
            fin,
            targets: None,
        })
    }

    /// Builds the frame copy, the glow chain and every step's binding for a window of this size.
    pub fn resize(&mut self, device: &wgpu::Device, width: u32, height: u32) {
        let (width, height) = (width.max(1), height.max(1));
        let tex = |label: &str, w: u32, h: u32, fmt: wgpu::TextureFormat, copy: bool| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d {
                    width: w.max(1),
                    height: h.max(1),
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: fmt,
                usage: wgpu::TextureUsages::TEXTURE_BINDING
                    | if copy {
                        wgpu::TextureUsages::COPY_DST
                    } else {
                        wgpu::TextureUsages::RENDER_ATTACHMENT
                    },
                view_formats: &[],
            })
        };
        let copy = tex("post copy", width, height, self.format, true);
        let copy_view = copy.create_view(&Default::default());
        let sizes: Vec<(u32, u32)> = (0..LEVELS)
            .map(|i| {
                let d = 2u32 << i;
                (width.div_ceil(d).max(1), height.div_ceil(d).max(1))
            })
            .collect();
        let levels: Vec<wgpu::TextureView> = sizes
            .iter()
            .map(|&(w, h)| {
                tex("post glow", w, h, GLOW_FORMAT, false).create_view(&Default::default())
            })
            .collect();
        let mut buffers = Vec::new();
        let mut step = |src: &wgpu::TextureView, params: Params| {
            let buf = wgpu::util::DeviceExt::create_buffer_init(
                device,
                &wgpu::util::BufferInitDescriptor {
                    label: Some("post params"),
                    contents: bytemuck::bytes_of(&params),
                    usage: wgpu::BufferUsages::UNIFORM,
                },
            );
            let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("post step"),
                layout: &self.src_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(src),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&self.sampler),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: buf.as_entire_binding(),
                    },
                ],
            });
            buffers.push(buf);
            Step { bind }
        };
        let texel = |(w, h): (u32, u32)| [1.0 / w as f32, 1.0 / h as f32];
        let p = [
            if self.on.bloom { BLOOM } else { 0.0 },
            if self.on.grade { 1.0 } else { 0.0 },
            THRESHOLD,
            0.0,
        ];
        let t_full = texel((width, height));
        let bright = step(
            &copy_view,
            Params {
                p,
                q: [t_full[0], t_full[1], 0.0, 0.0],
            },
        );
        let downs: Vec<Step> = (1..LEVELS)
            .map(|i| {
                let t = texel(sizes[i - 1]);
                step(
                    &levels[i - 1],
                    Params {
                        p,
                        q: [t[0], t[1], 0.0, 0.0],
                    },
                )
            })
            .collect();
        // ups[k] draws level k from level k + 1.
        let ups: Vec<Step> = (0..LEVELS - 1)
            .map(|k| {
                let t = texel(sizes[k + 1]);
                step(
                    &levels[k + 1],
                    Params {
                        p,
                        q: [t[0], t[1], UP_WEIGHT, 0.0],
                    },
                )
            })
            .collect();
        let fin = step(
            &copy_view,
            Params {
                p,
                q: [t_full[0], t_full[1], 0.0, 0.0],
            },
        );
        let glow = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("post glow"),
            layout: &self.glow_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&levels[0]),
            }],
        });
        self.targets = Some(Targets {
            copy,
            levels,
            bright,
            downs,
            ups,
            fin,
            glow,
            _buffers: buffers,
        });
    }

    /// Bloom and grade the frame in place. `frame` is the surface texture and `view` its view; `globals` is group 0.
    pub fn run(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        frame: &wgpu::Texture,
        view: &wgpu::TextureView,
        globals: &wgpu::BindGroup,
        timer: Option<&crate::gpu_time::GpuTimer>,
    ) {
        use crate::gpu_time::POST;
        let Some(t) = &self.targets else { return };
        let size = t.copy.size();
        if frame.size().width != size.width || frame.size().height != size.height {
            return;
        }
        encoder.copy_texture_to_texture(frame.as_image_copy(), t.copy.as_image_copy(), size);
        let draw = |encoder: &mut wgpu::CommandEncoder,
                    label: &str,
                    target: &wgpu::TextureView,
                    load: bool,
                    pipeline: &wgpu::RenderPipeline,
                    src: &wgpu::BindGroup,
                    glow: Option<&wgpu::BindGroup>,
                    timing: Option<wgpu::RenderPassTimestampWrites<'_>>| {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some(label),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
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
            pass.set_bind_group(0, globals, &[]);
            pass.set_bind_group(1, src, &[]);
            if let Some(g) = glow {
                pass.set_bind_group(2, g, &[]);
            }
            pass.draw(0..3, 0..1);
        };
        if self.on.bloom {
            draw(
                encoder,
                "post bright",
                &t.levels[0],
                false,
                &self.bright,
                &t.bright.bind,
                None,
                timer.map(|t| t.begin(POST)),
            );
            for i in 1..LEVELS {
                draw(
                    encoder,
                    "post down",
                    &t.levels[i],
                    false,
                    &self.down,
                    &t.downs[i - 1].bind,
                    None,
                    None,
                );
            }
            for k in (0..LEVELS - 1).rev() {
                draw(
                    encoder,
                    "post up",
                    &t.levels[k],
                    true,
                    &self.up,
                    &t.ups[k].bind,
                    None,
                    None,
                );
            }
        }
        draw(
            encoder,
            "post final",
            view,
            true,
            &self.fin,
            &t.fin.bind,
            Some(&t.glow),
            if self.on.bloom {
                timer.map(|t| t.end(POST))
            } else {
                timer.map(|t| t.render(POST))
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(pairs: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
        move |k| {
            pairs
                .iter()
                .find(|(n, _)| *n == k)
                .map(|(_, v)| v.to_string())
        }
    }

    #[test]
    fn post_shader_parses_and_validates() {
        let module = wgpu::naga::front::wgsl::parse_str(crate::with_atmosphere!("post.wgsl"))
            .expect("post.wgsl does not parse");
        wgpu::naga::valid::Validator::new(
            wgpu::naga::valid::ValidationFlags::all(),
            wgpu::naga::valid::Capabilities::empty(),
        )
        .validate(&module)
        .expect("post.wgsl does not validate");
    }

    #[test]
    fn switches() {
        assert_eq!(
            Switches::from(env(&[])),
            Some(Switches {
                bloom: true,
                grade: true
            })
        );
        assert_eq!(Switches::from(env(&[("TERRANE_POST", "0")])), None);
        assert_eq!(Switches::from(env(&[("TERRANE_LIGHTING", "old")])), None);
        assert_eq!(
            Switches::from(env(&[("TERRANE_BLOOM", "0")])),
            Some(Switches {
                bloom: false,
                grade: true
            })
        );
        assert_eq!(
            Switches::from(env(&[("TERRANE_BLOOM", "0"), ("TERRANE_GRADE", "0")])),
            None
        );
    }
}
