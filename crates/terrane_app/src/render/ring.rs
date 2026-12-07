//! Seed-switch reveal. When the seed changes, the last frame of the old world (drawn with no menu open) stays on
//! screen. The new world shows inside a ring that grows out from the middle of the screen, and the old frame shows
//! outside it. The run clock waits while the spawn is still loading (`Clock::hold`), so the old frame covers the
//! wait and no hole of unloaded terrain shows. A limit stops a stuck load from freezing the screen for good.
//!
//! The clock and the ring's size are plain Rust and are tested by `cargo test`. The GPU side copies the surface
//! once per frame (only when no reveal is running) and draws one full-screen pass over the world.

/// Seconds the ring takes to cross the screen once the spawn is loaded.
pub const RUN_SECS: f32 = 1.2;
/// Longest the run waits for the spawn before it goes on anyway. A stuck load must not freeze the screen.
pub const MAX_WAIT_SECS: f32 = 8.0;
/// Width of the glowing edge, in pixels.
pub const BAND_PX: f32 = 24.0;

/// The reveal's clock. `elapsed` is None when no reveal is on screen.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Clock {
    elapsed: Option<f32>,
    waited: f32,
    /// True while the spawn is still loading. The run does not advance then.
    pub hold: bool,
    /// Fixed progress for a check (`TERRANE_RING_PIN`): the ring stays at this size and never ends.
    pub pin: Option<f32>,
}

impl Clock {
    /// Starts a reveal from the middle of the screen.
    pub fn start(&mut self) {
        crate::pool::log_mark("ring start");
        self.elapsed = Some(0.0);
        self.waited = 0.0;
    }

    /// Sets the progress shown for the whole run: 0 for the first ring, 1 for the far corner.
    pub fn pinned(progress: f32) -> Clock {
        Clock {
            elapsed: Some(0.0),
            pin: Some(progress),
            ..Clock::default()
        }
    }

    pub fn active(&self) -> bool {
        self.elapsed.is_some()
    }

    /// Moves the clock on by `dt` seconds. The run stops after `RUN_SECS` of loaded time.
    pub fn tick(&mut self, dt: f32) {
        if self.pin.is_some() {
            return;
        }
        let Some(e) = self.elapsed.as_mut() else {
            return;
        };
        if self.hold && self.waited < MAX_WAIT_SECS {
            self.waited += dt;
            return;
        }
        *e += dt;
        if *e >= RUN_SECS {
            crate::pool::log_mark("ring end");
            self.elapsed = None;
        }
    }

    /// Eased progress from 0 (no ring) to 1 (the ring has crossed the screen).
    pub fn progress(&self) -> f32 {
        if let Some(p) = self.pin {
            return p.clamp(0.0, 1.0);
        }
        match self.elapsed {
            Some(e) => ease_out_cubic((e / RUN_SECS).clamp(0.0, 1.0)),
            None => 0.0,
        }
    }
}

/// Radius of the ring in pixels for `progress` on a `w` by `h` screen. It reaches the far corner at 1.
pub fn radius_px(progress: f32, w: f32, h: f32) -> f32 {
    progress.clamp(0.0, 1.0) * (w * w + h * h).sqrt() * 0.5
}

fn ease_out_cubic(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ring_starts_at_the_middle_and_reaches_the_far_corner() {
        assert_eq!(radius_px(0.0, 800.0, 600.0), 0.0);
        let corner = (800.0f32 * 800.0 + 600.0 * 600.0).sqrt() * 0.5;
        assert!((radius_px(1.0, 800.0, 600.0) - corner).abs() < 1e-3);
        assert!(radius_px(0.5, 800.0, 600.0) < radius_px(0.6, 800.0, 600.0));
    }

    #[test]
    fn progress_is_clamped_and_eases_out() {
        assert_eq!(radius_px(-1.0, 10.0, 10.0), 0.0);
        assert!(radius_px(2.0, 10.0, 10.0) <= radius_px(1.0, 10.0, 10.0) + 1e-4);
        let mut c = Clock::default();
        c.start();
        c.tick(RUN_SECS / 2.0);
        assert!(
            c.progress() > 0.5,
            "ease out: half the time is past half the distance"
        );
    }

    #[test]
    fn the_run_ends_after_its_time_and_then_stops_drawing() {
        let mut c = Clock::default();
        assert!(!c.active());
        c.start();
        c.tick(RUN_SECS + 0.01);
        assert!(!c.active());
        assert_eq!(c.progress(), 0.0);
    }

    #[test]
    fn the_run_waits_while_the_spawn_is_loading() {
        let mut c = Clock::default();
        c.start();
        c.hold = true;
        c.tick(RUN_SECS * 3.0);
        assert!(c.active(), "still waiting, so the old frame stays");
        assert_eq!(c.progress(), 0.0);
        c.hold = false;
        c.tick(RUN_SECS + 0.01);
        assert!(!c.active());
    }

    #[test]
    fn a_pinned_ring_stays_at_its_size() {
        let mut c = Clock::pinned(0.4);
        c.tick(RUN_SECS * 10.0);
        assert!(c.active());
        assert!((c.progress() - 0.4).abs() < 1e-6);
    }

    #[test]
    fn a_stuck_load_stops_waiting_after_the_limit() {
        let mut c = Clock::default();
        c.start();
        c.hold = true;
        c.tick(MAX_WAIT_SECS + 0.1);
        c.hold = true;
        c.tick(RUN_SECS + 0.01);
        assert!(!c.active(), "the wait is over, so the run goes on and ends");
    }
}

/// The GPU side: the copy of the last world-only frame, and the pass that draws the ring over the new world.
pub struct Reveal {
    enabled: bool,
    /// From `TERRANE_RING_PIN`: the run is pinned at this progress when a switch starts.
    pin: Option<f32>,
    pub clock: Clock,
    snap: Option<(wgpu::Texture, wgpu::TextureView, [u32; 2])>,
    snap_valid: bool,
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    params: wgpu::Buffer,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Params {
    centre: [f32; 2],
    radius: f32,
    band: f32,
    size: [f32; 2],
    pad: [f32; 2],
}

const SHADER: &str = r#"
struct Params {
    centre: vec2<f32>,
    radius: f32,
    band: f32,
    size: vec2<f32>,
    pad: vec2<f32>,
};
@group(0) @binding(0) var old: texture_2d<f32>;
@group(0) @binding(1) var<uniform> p: Params;

@vertex
fn vs_full(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let x = f32((i << 1u) & 2u);
    let y = f32(i & 2u);
    return vec4<f32>(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0);
}

@fragment
fn fs_ring(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let d = distance(frag.xy, p.centre);
    if (d < p.radius) {
        discard;
    }
    let c = textureLoad(old, vec2<i32>(frag.xy), 0);
    let edge = 1.0 - smoothstep(0.0, p.band, d - p.radius);
    let ember = vec3<f32>(0.969, 0.706, 0.353);
    return vec4<f32>(mix(c.rgb, ember, edge * 0.6), 1.0);
}
"#;

impl Reveal {
    /// `enabled` is false when the surface cannot be copied. Then a switch just changes the world, as before.
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat, enabled: bool) -> Reveal {
        // Checks only. `TERRANE_RING=off` turns the reveal and its frame copy off, to measure their cost.
        // `TERRANE_RING_PIN=<0..1>` holds the ring at that size, so a capture can show it mid-run.
        let enabled = enabled
            && std::env::var("TERRANE_RING").as_deref() != Ok("off")
            && !super::switch_is_assemble();
        let pin = std::env::var("TERRANE_RING_PIN")
            .ok()
            .and_then(|v| v.parse::<f32>().ok());
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("seed reveal"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("seed reveal"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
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
            label: Some("seed reveal"),
            bind_group_layouts: &[&layout],
            push_constant_ranges: &[],
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("seed reveal"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_full"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_ring"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });
        let params = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("seed reveal params"),
            size: std::mem::size_of::<Params>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Reveal {
            enabled,
            pin,
            clock: Clock::default(),
            snap: None,
            snap_valid: false,
            pipeline,
            layout,
            params,
        }
    }

    /// Starts a reveal, if there is a saved frame of the old world to show outside the ring.
    pub fn start(&mut self) {
        if self.enabled && self.snap_valid && !super::switch_is_assemble() {
            self.clock = match self.pin {
                Some(p) => Clock::pinned(p),
                None => {
                    let mut c = Clock::default();
                    c.start();
                    c
                }
            };
        }
    }

    /// Copies the finished world into the saved frame, unless a reveal is running. Called before the UI is drawn.
    pub fn copy_backdrop(
        &mut self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        frame: &wgpu::Texture,
        size: [u32; 2],
    ) {
        if !self.enabled || self.clock.active() || super::switch_is_assemble() {
            return;
        }
        let size = [size[0].max(1), size[1].max(1)];
        if self.snap.as_ref().is_none_or(|s| s.2 != size) {
            let tex = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("seed reveal backdrop"),
                size: wgpu::Extent3d {
                    width: size[0],
                    height: size[1],
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: frame.format(),
                usage: wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            });
            let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
            self.snap = Some((tex, view, size));
        }
        let (tex, _, _) = self.snap.as_ref().expect("made above");
        encoder.copy_texture_to_texture(
            wgpu::TexelCopyTextureInfo {
                texture: frame,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyTextureInfo {
                texture: tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::Extent3d {
                width: size[0],
                height: size[1],
                depth_or_array_layers: 1,
            },
        );
        self.snap_valid = true;
    }

    /// Draws the old frame outside the ring, over the new world. Does nothing when no reveal is running.
    pub fn draw(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        size: [u32; 2],
    ) {
        if !self.clock.active() {
            return;
        }
        let Some((_, snap_view, snap_size)) = self.snap.as_ref() else {
            return;
        };
        if *snap_size != size {
            return; // the window changed size mid-run: the saved frame no longer fits, so draw nothing
        }
        let (w, h) = (size[0] as f32, size[1] as f32);
        let params = Params {
            centre: [w * 0.5, h * 0.5],
            radius: radius_px(self.clock.progress(), w, h),
            band: BAND_PX,
            size: [w, h],
            pad: [0.0; 2],
        };
        queue.write_buffer(&self.params, 0, bytemuck::bytes_of(&params));
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("seed reveal"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(snap_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: self.params.as_entire_binding(),
                },
            ],
        });
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("seed reveal"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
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
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &bind, &[]);
        pass.draw(0..3, 0..1);
    }
}
