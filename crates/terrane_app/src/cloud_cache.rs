//! Cloud cache, on by default (PC 3060 Ti, 13 Dec: sky_clouds 6.5 -> 4.5 ms GPU, pictures the same). `TERRANE_CLOUD_CACHE=off` marches per pixel.
//!
//! The volumetric clouds are the costliest part of the sky: 20 to 40 march steps per sky pixel, each with a 3-octave
//! 3D noise and light samples. They depend only on the view direction and the frame's globals (atmosphere.wgsl
//! `sky_clouds`), never on the eye position, so the cache keeps them in a cube map as one affine step per direction
//! (`out = behind * a + rgb`). A few faces are refreshed each frame; the sky pass reads one bilinear texel instead of
//! marching. Stars, sun, moon, aurora, rainbow and bolt stay per pixel. The shader is cloud_cache.wgsl.
//!
//! Value: `1` or `on` (face 512, two faces a frame), or `<size>` / `<size>x<faces>`, such as `768x3`.

/// Cache size and refresh rate from the `TERRANE_CLOUD_CACHE` value. None leaves the clouds marched per pixel.
pub fn config_for(setting: &str) -> Option<(u32, u32)> {
    let s = setting.trim();
    match s {
        "0" | "off" | "false" => return None,
        "" | "1" | "on" | "true" => return Some((512, 2)),
        _ => {}
    }
    let (size, faces) = match s.split_once('x') {
        Some((a, b)) => (a.parse().ok()?, b.parse().ok()?),
        None => (s.parse().ok()?, 2),
    };
    Some((
        u32::clamp(size, 64, 2048),
        u32::clamp(faces, 1, FILL_FACES.len() as u32),
    ))
}

/// Faces that can hold clouds, in refresh order. The bottom face (3) is always below the cloud floor and is never filled.
const FILL_FACES: [u32; 5] = [2, 0, 4, 1, 5];

pub struct Cache {
    fill_pipeline: wgpu::RenderPipeline,
    pub(crate) sky_pipeline: wgpu::RenderPipeline,
    pub(crate) sky_bind: wgpu::BindGroup,
    faces: Vec<wgpu::TextureView>,
    per_frame: u32,
    next: usize,
    primed: bool,
}

impl Cache {
    /// `globals` is group 0 of the world. `targets` are the main pass's colour targets: the cached sky pipeline is
    /// drawn in that pass, with the same depth rule as the plain sky.
    pub fn new(
        device: &wgpu::Device,
        globals: &wgpu::BindGroupLayout,
        targets: &[Option<wgpu::ColorTargetState>],
        size: u32,
        per_frame: u32,
    ) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("cloud cache"),
            source: wgpu::ShaderSource::Wgsl(crate::with_atmosphere!("cloud_cache.wgsl").into()),
        });
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("cloud cache"),
            size: wgpu::Extent3d {
                width: size,
                height: size,
                depth_or_array_layers: 6,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let faces = (0..6)
            .map(|layer| {
                texture.create_view(&wgpu::TextureViewDescriptor {
                    label: Some("cloud cache face"),
                    dimension: Some(wgpu::TextureViewDimension::D2),
                    base_array_layer: layer,
                    array_layer_count: Some(1),
                    ..Default::default()
                })
            })
            .collect();
        let cube = texture.create_view(&wgpu::TextureViewDescriptor {
            label: Some("cloud cache cube"),
            dimension: Some(wgpu::TextureViewDimension::Cube),
            ..Default::default()
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("cloud cache"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let cube_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("cloud cache"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::Cube,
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
        let sky_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("cloud cache"),
            layout: &cube_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&cube),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });
        let fill_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("cloud fill"),
            bind_group_layouts: &[Some(globals)],
            immediate_size: 0,
        });
        let sky_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("sky cached"),
            bind_group_layouts: &[Some(globals), Some(&cube_layout)],
            immediate_size: 0,
        });
        let fill_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("cloud fill"),
            layout: Some(&fill_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_cloud_fill"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_cloud_fill"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: FORMAT,
                    blend: Some(wgpu::BlendState::REPLACE),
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
        let sky_pipeline = crate::render::make_pipeline(
            device,
            &sky_layout,
            &shader,
            targets,
            "sky cached",
            "vs_sky_cached",
            "fs_sky_cached",
            &[],
            false,
            wgpu::CompareFunction::LessEqual,
            None,
        );
        Self {
            fill_pipeline,
            sky_pipeline,
            sky_bind,
            faces,
            per_frame,
            next: 0,
            primed: false,
        }
    }

    /// Refresh this frame's faces (all of them on the first frame). Call before the main pass, with the globals for
    /// this frame already written.
    pub fn fill(&mut self, encoder: &mut wgpu::CommandEncoder, globals: &wgpu::BindGroup) {
        let n = if self.primed {
            self.per_frame as usize
        } else {
            FILL_FACES.len()
        };
        self.primed = true;
        for _ in 0..n {
            let face = FILL_FACES[self.next];
            self.next = (self.next + 1) % FILL_FACES.len();
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("cloud fill"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.faces[face as usize],
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.0,
                            g: 0.0,
                            b: 0.0,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.fill_pipeline);
            pass.set_bind_group(0, globals, &[]);
            pass.draw(0..3, face..face + 1);
        }
    }

    /// Fill every face on the next frame, after a jump in time or weather (sleep, seed switch, time command).
    pub fn invalidate(&mut self) {
        self.primed = false;
    }
}

/// Half floats: the colour is small and smooth, and `a` needs more than 8 bits so thin cloud does not band.
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_parses_the_setting() {
        assert_eq!(config_for(""), Some((512, 2)));
        assert_eq!(config_for("off"), None);
        assert_eq!(config_for("1"), Some((512, 2)));
        assert_eq!(config_for("768x3"), Some((768, 3)));
        assert_eq!(config_for("256"), Some((256, 2)));
        assert_eq!(config_for("9999x9"), Some((2048, 5)));
        assert_eq!(config_for("junk"), None);
    }

    #[test]
    fn cloud_cache_shader_validates() {
        let module =
            wgpu::naga::front::wgsl::parse_str(crate::with_atmosphere!("cloud_cache.wgsl"))
                .expect("cloud_cache.wgsl does not parse");
        wgpu::naga::valid::Validator::new(
            wgpu::naga::valid::ValidationFlags::all(),
            wgpu::naga::valid::Capabilities::all(),
        )
        .validate(&module)
        .expect("cloud_cache.wgsl does not validate");
    }
}
