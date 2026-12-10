//! Half-resolution sky, behind `TERRANE_SKY_HALF=1` (off by default until benched on the PC).
//!
//! The sky shader (clouds, stars, aurora) costs most per pixel, and the full-resolution sky pass paid that for every
//! sky pixel. When the flag is on, the sky is drawn at half width and height into its own target (after the opaque
//! world, depth-gated), and a composite pass puts it over the frame before the water. Ground pixels cost only a depth
//! read in both passes. The shader is sky_half.wgsl.

/// True when the `TERRANE_SKY_HALF` value turns the half-resolution sky on.
pub fn enabled_for(setting: &str) -> bool {
    matches!(setting, "1" | "on" | "true" | "half")
}

pub struct Pass {
    format: wgpu::TextureFormat,
    half_pipeline: wgpu::RenderPipeline,
    composite_pipeline: wgpu::RenderPipeline,
    half_layout: wgpu::BindGroupLayout,
    composite_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    sky_view: wgpu::TextureView,
    half_bind: wgpu::BindGroup,
    composite_bind: wgpu::BindGroup,
}

impl Pass {
    /// `globals` is group 0 the world uses. `depth` is the window's depth buffer; call `set_target` after a resize.
    pub fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        globals: &wgpu::BindGroupLayout,
        depth: &wgpu::TextureView,
        width: u32,
        height: u32,
    ) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("sky half"),
            source: wgpu::ShaderSource::Wgsl(crate::with_atmosphere!("sky_half.wgsl").into()),
        });
        let depth_entry = wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Depth,
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let half_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("sky half depth"),
            entries: &[depth_entry],
        });
        let composite_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("sky composite"),
            entries: &[
                depth_entry,
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let half_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("sky half"),
            bind_group_layouts: &[Some(globals), Some(&half_layout)],
            immediate_size: 0,
        });
        let composite_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("sky composite"),
            bind_group_layouts: &[Some(globals), Some(&composite_layout)],
            immediate_size: 0,
        });
        // No depth state on either: the depth is read in the shader, the sky is not depth-written.
        let make = |label: &str, layout: &wgpu::PipelineLayout, fs: &str| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_sky_half"),
                    buffers: &[],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some(fs),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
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
            })
        };
        let half_pipeline = make("sky half", &half_pl, "fs_sky_half");
        let composite_pipeline = make("sky composite", &composite_pl, "fs_sky_composite");
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("sky half"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let sky_view = Self::texture(device, format, width, height);
        let (half_bind, composite_bind) = Self::binds(
            device,
            &half_layout,
            &composite_layout,
            &sampler,
            depth,
            &sky_view,
        );
        Self {
            format,
            half_pipeline,
            composite_pipeline,
            half_layout,
            composite_layout,
            sampler,
            sky_view,
            half_bind,
            composite_bind,
        }
    }

    fn binds(
        device: &wgpu::Device,
        half_layout: &wgpu::BindGroupLayout,
        composite_layout: &wgpu::BindGroupLayout,
        sampler: &wgpu::Sampler,
        depth: &wgpu::TextureView,
        sky_view: &wgpu::TextureView,
    ) -> (wgpu::BindGroup, wgpu::BindGroup) {
        let half = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("sky half depth"),
            layout: half_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(depth),
            }],
        });
        let composite = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("sky composite"),
            layout: composite_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(depth),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(sky_view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        });
        (half, composite)
    }

    fn texture(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        width: u32,
        height: u32,
    ) -> wgpu::TextureView {
        device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("sky half"),
                size: wgpu::Extent3d {
                    width: width.div_ceil(2).max(1),
                    height: height.div_ceil(2).max(1),
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&wgpu::TextureViewDescriptor::default())
    }

    /// Rebuild the half-res target and the bind groups for a new window size and depth buffer.
    pub fn set_target(
        &mut self,
        device: &wgpu::Device,
        depth: &wgpu::TextureView,
        width: u32,
        height: u32,
    ) {
        self.sky_view = Self::texture(device, self.format, width, height);
        let (half, composite) = Self::binds(
            device,
            &self.half_layout,
            &self.composite_layout,
            &self.sampler,
            depth,
            &self.sky_view,
        );
        self.half_bind = half;
        self.composite_bind = composite;
    }

    /// Pass 1: draw the sky into the half-res target. Call between the opaque world and the water.
    pub fn draw_half(&self, encoder: &mut wgpu::CommandEncoder, globals: &wgpu::BindGroup) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("sky half"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &self.sky_view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&self.half_pipeline);
        pass.set_bind_group(0, globals, &[]);
        pass.set_bind_group(1, &self.half_bind, &[]);
        pass.draw(0..3, 0..1);
    }

    /// Pass 2: composite the half-res sky onto the frame's colour view where the world left the pixel empty.
    pub fn draw_composite(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        globals: &wgpu::BindGroup,
    ) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("sky composite"),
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
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&self.composite_pipeline);
        pass.set_bind_group(0, globals, &[]);
        pass.set_bind_group(1, &self.composite_bind, &[]);
        pass.draw(0..3, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn half_sky_shader_parses_and_validates() {
        let module = wgpu::naga::front::wgsl::parse_str(crate::with_atmosphere!("sky_half.wgsl"))
            .expect("sky_half.wgsl does not parse");
        wgpu::naga::valid::Validator::new(
            wgpu::naga::valid::ValidationFlags::all(),
            wgpu::naga::valid::Capabilities::empty(),
        )
        .validate(&module)
        .expect("sky_half.wgsl does not validate");
    }

    #[test]
    fn flag_values() {
        assert!(enabled_for("1"));
        assert!(enabled_for("on"));
        assert!(!enabled_for(""));
        assert!(!enabled_for("0"));
    }
}
