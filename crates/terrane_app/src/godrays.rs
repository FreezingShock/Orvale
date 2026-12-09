//! Screen-space god rays: the sun's shafts, drawn as one additive fullscreen pass over the finished frame. The shader
//! is godrays.wgsl. It reads the depth buffer, so it runs after the water and before the first-person hand and HUD.
//!
//! `TERRANE_GODRAYS` picks the quality: `off` (no pass), `low` (16 samples a pixel) or `high` (32, the default).
//! Clouds block the rays through their cover along each sample's direction, and underwater the pass draws animated caustic
//! shafts instead of sky rays.
//! Nothing is built per light ray or per chunk, so the cost does not grow with the size of the ocean.

use glam::Mat4;

/// Samples per pixel for a `TERRANE_GODRAYS` value. Anything unknown means the default, high.
pub fn samples_for(setting: &str) -> u32 {
    match setting {
        "off" | "0" => 0,
        "low" => 16,
        _ => 32,
    }
}

/// The pass's uniform: four floats of settings, then the inverse view-projection matrix (godrays.wgsl `Params`).
const PARAMS_BYTES: u64 = 16 + 64;

/// The light's strength in the shader's units. Tuned by eye on the capture presets; see the session log.
const STRENGTH: f32 = 0.22;

/// The uniform the shader reads. Matches `Params` in godrays.wgsl.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Params {
    p: [f32; 4],
    inv_vp: [[f32; 4]; 4],
}

pub struct Pass {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    params: wgpu::Buffer,
    /// Rebuilt by `set_depth` whenever the window's depth buffer is recreated.
    bind: Option<wgpu::BindGroup>,
    samples: u32,
}

impl Pass {
    /// `globals` is the layout of group 0 the world uses, so the pass binds the same frame globals.
    pub fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        globals: &wgpu::BindGroupLayout,
        setting: &str,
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
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("godrays"),
            bind_group_layouts: &[Some(globals), Some(&layout)],
            immediate_size: 0,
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
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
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
                    blend: Some(additive),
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
        }
    }

    /// True when the pass runs at all (`TERRANE_GODRAYS` is not `off`).
    pub fn enabled(&self) -> bool {
        self.samples > 0
    }

    /// Point the pass at the window's depth buffer. Call it at start-up and after every resize, since the buffer is
    /// recreated then.
    pub fn set_depth(&mut self, device: &wgpu::Device, depth: &wgpu::TextureView) {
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
    pub fn draw(
        &self,
        queue: &wgpu::Queue,
        pass: &mut wgpu::RenderPass<'_>,
        globals: &wgpu::BindGroup,
        view_proj: [[f32; 4]; 4],
        underwater: bool,
        time: f32,
    ) {
        let Some(bind) = &self.bind else { return };
        if !self.enabled() {
            return;
        }
        let inv = Mat4::from_cols_array_2d(&view_proj).inverse();
        let uniform = Params {
            p: [
                self.samples as f32,
                if underwater { 1.0 } else { 0.0 },
                time,
                STRENGTH,
            ],
            inv_vp: inv.to_cols_array_2d(),
        };
        queue.write_buffer(&self.params, 0, bytemuck::bytes_of(&uniform));
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, globals, &[]);
        pass.set_bind_group(1, bind, &[]);
        pass.draw(0..3, 0..1);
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
}
