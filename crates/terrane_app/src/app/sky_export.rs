//! The offline sky export: every time of day as a panorama and six cube faces, the sun and the moon as pictures of
//! their own, a test set for checking directions, and the light and fog numbers in `sky.json`.
//!
//! It draws with the game's shader functions (atmosphere.wgsl and post.wgsl in front of sky_export.wgsl) and takes its
//! values from the game's clock (`Sky::uniforms`), so the pictures follow the sky when it changes. No window, no world.
//! The game picks the times and the date (`Plan`) and calls `export`. Directions: +x east, +y up, -z north.
use super::sky::Sky;
use crate::render::Globals;
use glam::Vec3;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use terrane_core::sky::WorldTime;
use wgpu::util::DeviceExt;

const FACE: u32 = 1024;
const PANO: (u32, u32) = (4096, 2048);
const SPRITE: u32 = 1024;
/// Rows drawn in one go: a software renderer must not hold one submission for minutes.
const STRIP: u32 = 128;
/// Values for `grid.w` (`sky_diag` in atmosphere.wgsl). Bit 0 is the stars' fast path, as in play; the export's own two
/// leave out the sun's disc and the tight glow round it.
const AS_PLAYED: f32 = 1.0;
const NO_DISC: f32 = 65.0;
const NO_SUN: f32 = 193.0;
/// Angles across the pictures and the discs in them, in degrees. The sun's disc fades over dot 0.9990 to 0.9993
/// (`sky_base`); the moon's radius is 0.022 rad (`moon_disc`).
const SUN_PICTURE: f32 = 5.6;
const MOON_PICTURE: f32 = 2.8;
const GLOW_PICTURE: f32 = 24.0;
const SUN_GLOW_PICTURE: f32 = 44.0;
const MOON_DISC: f32 = 2.521;
/// The low sun's height (sine) in `sun_low.png`: the whole disc stands clear of the horizon.
const LOW_SUN: f32 = 0.06;
/// Fog shares that count as the start and the end of the fog.
const FOG_START: f32 = 0.05;
const FOG_END: f32 = 0.95;
/// Samples of the fog along a level view, `FOG_STEP` blocks apart (as `fs_values`).
const FOG_SAMPLES: u32 = 1024;
const FOG_STEP: f32 = 8.0;

/// One time of day to export.
pub struct Time {
    pub name: String,
    pub hour: f64,
    /// The halfway point of a blend, not a named time.
    pub halfway: bool,
}

/// What to export. `times` run in clock order round the day.
pub struct Plan {
    pub folder: PathBuf,
    pub day: f64,
    pub seed: u64,
    /// The hour whose cloud cover every time shares.
    pub cloud_hour: f64,
    /// Draw the sky just as the game shows it, with the sun, the moon and each hour's own clouds. For checking.
    pub as_played: bool,
    pub times: Vec<Time>,
}

/// A cube face: its name, the way it looks and the way its picture's top points. Seen from inside the cube.
struct Face {
    name: &'static str,
    fwd: Vec3,
    up: Vec3,
    colour: [u8; 3],
}

const FACES: [Face; 6] = [
    face("px", Vec3::X, Vec3::Y, [200, 60, 60]),
    face("nx", Vec3::NEG_X, Vec3::Y, [230, 140, 50]),
    face("py", Vec3::Y, Vec3::NEG_Z, [70, 130, 220]),
    face("ny", Vec3::NEG_Y, Vec3::Z, [130, 90, 60]),
    face("pz", Vec3::Z, Vec3::Y, [140, 80, 190]),
    face("nz", Vec3::NEG_Z, Vec3::Y, [60, 160, 90]),
];

const fn face(name: &'static str, fwd: Vec3, up: Vec3, colour: [u8; 3]) -> Face {
    Face {
        name,
        fwd,
        up,
        colour,
    }
}

/// The face direction `d` falls on, and where (0 to 1, from the picture's top left).
fn face_at(d: Vec3) -> (usize, f32, f32) {
    let i = (0..6)
        .max_by(|&a, &b| d.dot(FACES[a].fwd).total_cmp(&d.dot(FACES[b].fwd)))
        .unwrap_or(0);
    let f = &FACES[i];
    let k = 1.0 / d.dot(f.fwd);
    let (x, y) = (d.dot(f.fwd.cross(f.up)) * k, d.dot(f.up) * k);
    (i, x * 0.5 + 0.5, 0.5 - y * 0.5)
}

/// The globals of a clear sky at `time`. Everything the sky does not read stays zero.
fn globals(time: WorldTime, seed: u64) -> Globals {
    let mut sky = Sky::default();
    sky.time = time;
    sky.frozen = true;
    // A frozen clock stands at its capture value, the same for every picture.
    sky.step(0.0, false);
    let u = sky.uniforms(2, seed);
    let mut g: Globals = bytemuck::Zeroable::zeroed();
    g.cam = [0.0, 80.0, 0.0, 0.0];
    g.sun = [u.light.x, u.light.y, u.light.z, u.light_strength];
    g.sky_sun = u.sky_sun;
    g.sky_time = u.sky_time;
    g.season = u.season;
    g.moon = u.moon;
    g.tint = u.tint;
    g.grid[3] = AS_PLAYED;
    g.look = [crate::look::flags() as f32, u.moon_light, 0.0, 0.0];
    g
}

/// Turns the view to look along `fwd` with the picture `degrees` across.
fn aim(g: &mut Globals, fwd: Vec3, up: Vec3, degrees: f32) {
    let right = fwd.cross(up).normalize();
    let up = right.cross(fwd);
    let tan = (degrees.to_radians() * 0.5).tan();
    g.fwd = [fwd.x, fwd.y, fwd.z, FACE as f32];
    g.right = [right.x, right.y, right.z, tan];
    g.up = [up.x, up.y, up.z, tan];
}

/// The sky picture's globals: neither the sun (disc and tight glow) nor the moon. Only `moon_disc` reads the moon's place, and it
/// draws nothing for a moon under the horizon; the moonlight on the sky (`look.y`, the phase) stays.
fn without_bodies(mut g: Globals) -> Globals {
    g.grid[3] = NO_SUN;
    g.moon = [0.0, -1.0, 0.0, g.moon[3]];
    g
}

struct Painter {
    device: wgpu::Device,
    queue: wgpu::Queue,
    module: wgpu::ShaderModule,
    globals_layout: wgpu::BindGroupLayout,
    job_layout: wgpu::BindGroupLayout,
}

const FLOAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba32Float;
const BYTES: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

fn shader_source() -> String {
    [
        crate::with_atmosphere!("../post.wgsl"),
        include_str!("../sky_export.wgsl"),
    ]
    .concat()
}

impl Painter {
    fn new() -> Result<Self, String> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: None,
            force_fallback_adapter: false,
            apply_limit_buckets: false,
        }))
        .map_err(|e| format!("no graphics adapter: {e}"))?;
        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
                .map_err(|e| format!("no graphics device: {e}"))?;
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("sky export"),
            source: wgpu::ShaderSource::Wgsl(shader_source().into()),
        });
        let uniform = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let globals_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("sky export globals"),
            entries: &[uniform(0)],
        });
        let job_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("sky export job"),
            entries: &[
                uniform(3),
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
            ],
        });
        Ok(Self {
            device,
            queue,
            module,
            globals_layout,
            job_layout,
        })
    }

    fn target(&self, (width, height): (u32, u32), format: wgpu::TextureFormat) -> wgpu::Texture {
        self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("sky export"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        })
    }

    /// Draws one picture with entry point `entry`. `job` is (kind, pixels per radian); `clouds` the finished cloud layer.
    fn draw(
        &self,
        entry: &str,
        size: (u32, u32),
        format: wgpu::TextureFormat,
        g: &Globals,
        job: (f32, f32),
        clouds: Option<&wgpu::Texture>,
    ) -> wgpu::Texture {
        self.draw_toned(entry, size, format, g, job, clouds, [0.0; 3])
    }

    /// As `draw`, with a colour for `fs_values` to show as the screen would.
    #[allow(clippy::too_many_arguments)]
    fn draw_toned(
        &self,
        entry: &str,
        size: (u32, u32),
        format: wgpu::TextureFormat,
        g: &Globals,
        job: (f32, f32),
        clouds: Option<&wgpu::Texture>,
        tone: [f32; 3],
    ) -> wgpu::Texture {
        let layout = self
            .device
            .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some(entry),
                bind_group_layouts: &[Some(&self.globals_layout), Some(&self.job_layout)],
                immediate_size: 0,
            });
        let pipeline = self
            .device
            .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(entry),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &self.module,
                    entry_point: Some("vs_post"),
                    buffers: &[],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &self.module,
                    entry_point: Some(entry),
                    targets: &[Some(format.into())],
                    compilation_options: Default::default(),
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            });
        let uniform = |bytes: &[u8]| {
            self.device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("sky export"),
                    contents: bytes,
                    usage: wgpu::BufferUsages::UNIFORM,
                })
        };
        let globals = uniform(bytemuck::bytes_of(g));
        let [r, g, b] = tone;
        let job = uniform(bytemuck::cast_slice(&[
            size.0 as f32,
            size.1 as f32,
            job.0,
            job.1,
            r,
            g,
            b,
            0.0,
        ]));
        let none = clouds.is_none().then(|| self.target((1, 1), FLOAT));
        let cloud_view = clouds
            .or(none.as_ref())
            .map(|t| t.create_view(&Default::default()))
            .expect("a cloud layer or its stand-in");
        let bind_globals = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("sky export globals"),
            layout: &self.globals_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: globals.as_entire_binding(),
            }],
        });
        let bind_job = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("sky export job"),
            layout: &self.job_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: job.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::TextureView(&cloud_view),
                },
            ],
        });
        let target = self.target(size, format);
        let view = target.create_view(&Default::default());
        for top in (0..size.1).step_by(STRIP as usize) {
            let mut encoder = self.device.create_command_encoder(&Default::default());
            {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some(entry),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &view,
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
                pass.set_pipeline(&pipeline);
                pass.set_bind_group(0, &bind_globals, &[]);
                pass.set_bind_group(1, &bind_job, &[]);
                pass.set_scissor_rect(0, top, size.0, STRIP.min(size.1 - top));
                pass.draw(0..3, 0..1);
            }
            self.queue.submit([encoder.finish()]);
            let _ = self.device.poll(wgpu::PollType::wait_indefinitely());
        }
        target
    }

    /// The picture's bytes, row after row with no padding.
    fn read(&self, texture: &wgpu::Texture) -> Result<Vec<u8>, String> {
        let size = texture.size();
        let row = size.width * texture.format().block_copy_size(None).unwrap_or(4);
        let padded = row.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("sky export read"),
            size: u64::from(padded) * u64::from(size.height),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded),
                    rows_per_image: None,
                },
            },
            size,
        );
        self.queue.submit([encoder.finish()]);
        let (tx, rx) = std::sync::mpsc::channel();
        buffer.slice(..).map_async(wgpu::MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        let _ = self.device.poll(wgpu::PollType::wait_indefinitely());
        rx.recv()
            .map_err(|e| e.to_string())?
            .map_err(|e| e.to_string())?;
        let data = buffer
            .slice(..)
            .get_mapped_range()
            .map_err(|e| e.to_string())?;
        Ok(data
            .chunks(padded as usize)
            .flat_map(|r| &r[..row as usize])
            .copied()
            .collect())
    }

    fn read_floats(&self, texture: &wgpu::Texture) -> Result<Vec<[f32; 4]>, String> {
        Ok(bytemuck::pod_collect_to_vec(&self.read(texture)?))
    }

    /// One finished sky picture as RGB bytes: the cloud layer with its own clock, then the sky over it.
    fn sky(
        &self,
        size: (u32, u32),
        g: &Globals,
        clouds: &Globals,
        job: (f32, f32),
    ) -> Result<Vec<u8>, String> {
        let layer = self.draw("fs_clouds", size, FLOAT, clouds, job, None);
        let done = self.draw("fs_sky_export", size, BYTES, g, job, Some(&layer));
        Ok(self
            .read(&done)?
            .chunks(4)
            .flat_map(|p| [p[0], p[1], p[2]])
            .collect())
    }
}

/// Writes an 8-bit sRGB PNG: RGB, or RGBA when `alpha`.
fn write_png(path: &Path, data: &[u8], (w, h): (u32, u32), alpha: bool) -> Result<(), String> {
    let file = std::fs::File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w, h);
    enc.set_color(if alpha {
        png::ColorType::Rgba
    } else {
        png::ColorType::Rgb
    });
    enc.set_depth(png::BitDepth::Eight);
    enc.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
    enc.write_header()
        .and_then(|mut w| w.write_image_data(data))
        .map_err(|e| format!("{}: {e}", path.display()))
}

fn byte(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// The numbers `fs_values` reads out of the shaders for one time.
struct Values {
    /// The light's colour at full strength (the shader's `light_color` with `g.sun.w` at 1).
    light: [f32; 4],
    ambient_sky: [f32; 4],
    ambient_ground: [f32; 4],
    sun_disc: [f32; 4],
    /// The far fog at 64 headings clockwise from north, on screen.
    fog: Vec<[f32; 4]>,
    fog_start: f32,
    fog_end: f32,
}

impl Values {
    fn read(p: &Painter, g: &Globals) -> Result<Self, String> {
        let size = (FOG_SAMPLES, 3);
        let mut full = *g;
        full.sun[3] = 1.0;
        let light =
            p.read_floats(&p.draw("fs_values", (4, 1), FLOAT, &full, (0.0, 512.0), None))?;
        let rows = p.read_floats(&p.draw("fs_values", size, FLOAT, g, (0.0, 512.0), None))?;
        let mut flat = *g;
        flat.look[0] = (crate::look::flags() & !crate::look::SHOULDER) as f32;
        let fog = p.read_floats(&p.draw("fs_values", size, FLOAT, &flat, (0.0, 512.0), None))?;
        let share = &fog[2 * FOG_SAMPLES as usize..];
        let at = |want: f32| {
            let i = share.iter().position(|s| s[0] >= want);
            i.unwrap_or(share.len()) as f32 * FOG_STEP
        };
        Ok(Self {
            light: light[0],
            ambient_sky: rows[1],
            ambient_ground: rows[2],
            sun_disc: Self::disc(p, g)?,
            fog: rows[FOG_SAMPLES as usize..][..64].to_vec(),
            fog_start: at(FOG_START),
            fog_end: at(FOG_END),
        })
    }

    /// The sun's disc on screen. A sun near or under the horizon gives the colour it sets with.
    fn disc(p: &Painter, g: &Globals) -> Result<[f32; 4], String> {
        let mut g = *g;
        g.grid[3] = AS_PLAYED;
        if g.sky_sun[1] < LOW_SUN {
            g = low_sun(g);
        }
        Ok(p.read_floats(&p.draw("fs_values", (4, 1), FLOAT, &g, (0.0, 512.0), None))?[3])
    }

    /// The far fog's colour averaged over the headings within 45 degrees of `toward`, or over all of them.
    fn fog_colour(&self, toward: Option<Vec3>) -> [f32; 3] {
        let mut sum = [0.0; 3];
        let mut n = 0.0;
        for (i, c) in self.fog.iter().enumerate() {
            let a = (i as f32 + 0.5) / 64.0 * std::f32::consts::TAU;
            let d = Vec3::new(a.sin(), 0.0, -a.cos());
            if toward.is_none_or(|t| Vec3::new(t.x, 0.0, t.z).normalize_or(Vec3::X).dot(d) > 0.707)
            {
                (0..3).for_each(|k| sum[k] += c[k]);
                n += 1.0;
            }
        }
        sum.map(|v| v / n)
    }
}

/// The same sky with the sun lifted to `LOW_SUN`.
fn low_sun(mut g: Globals) -> Globals {
    let s = g.sky_sun;
    let flat = Vec3::new(s[0], 0.0, s[2]).normalize_or(Vec3::X) * (1.0 - LOW_SUN * LOW_SUN).sqrt();
    g.sky_sun = [flat.x, LOW_SUN, flat.z, s[3]];
    g
}

/// The sun's disc as a see-through picture: its colour on screen, and how far it covers the sky behind it. With `glow`
/// the tight glow round it comes too, the same way: the sky's colour right at the sun, and how far each pixel is on the
/// way to it. (The light it adds is no use by itself: near a low sun the sky is clipped at full red already.)
fn sun_picture(p: &Painter, g: &Globals, glow: bool) -> Result<Vec<u8>, String> {
    let mut g = *g;
    let sun = Vec3::new(g.sky_sun[0], g.sky_sun[1], g.sky_sun[2]);
    let degrees = if glow { SUN_GLOW_PICTURE } else { SUN_PICTURE };
    aim(&mut g, sun, Vec3::Y, degrees);
    let size = (SPRITE, SPRITE);
    let mut base = |bits: f32| {
        g.grid[3] = bits;
        p.read_floats(&p.draw("fs_base", size, FLOAT, &g, (0.0, 512.0), None))
    };
    let (with, no_disc, bare) = (base(AS_PLAYED)?, base(NO_DISC)?, base(NO_SUN)?);
    let mid = (SPRITE * SPRITE / 2 + SPRITE / 2) as usize;
    let disc = with[mid];
    let disc_shown = Values::disc(p, &g)?;
    let centre = no_disc[mid];
    let hue = [centre[0], centre[1], centre[2]];
    let toned = p.draw_toned("fs_values", (5, 1), FLOAT, &g, (0.0, 512.0), None, hue);
    let glow_shown = p.read_floats(&toned)?[4];
    let half = SPRITE as f32 * 0.5;
    Ok((0..with.len())
        .flat_map(|i| {
            let (w, n, b) = (with[i], no_disc[i], bare[i]);
            let full: f32 = (0..3).map(|k| (disc[k] - n[k]).powi(2)).sum();
            let part: f32 = (0..3).map(|k| (w[k] - n[k]) * (disc[k] - n[k])).sum();
            let a = (part / full.max(1e-6)).clamp(0.0, 1.0);
            let mut halo = 0.0;
            if glow {
                // Eased out before the picture's edge, where a trace of the glow is left.
                let (x, y) = (i as u32 % SPRITE, i as u32 / SPRITE);
                let r = (x as f32 + 0.5 - half).hypot(y as f32 + 0.5 - half) / half;
                let way: f32 = (0..3).map(|k| (centre[k] - b[k]).powi(2)).sum();
                let gone: f32 = (0..3).map(|k| (n[k] - b[k]) * (centre[k] - b[k])).sum();
                halo = (gone / way.max(1e-6)).clamp(0.0, 1.0)
                    * ((1.0 - r) / 0.4).clamp(0.0, 1.0)
                    * (1.0 - a);
            }
            let all = a + halo;
            let t = if all > 0.0 { halo / all } else { 0.0 };
            let c = [0, 1, 2].map(|k| disc_shown[k] + (glow_shown[k] - disc_shown[k]) * t);
            [byte(c[0]), byte(c[1]), byte(c[2]), byte(all)]
        })
        .collect())
}

/// The moon as a see-through picture, `glow` with its halo.
fn moon_picture(p: &Painter, g: &Globals, glow: bool) -> Result<Vec<u8>, String> {
    let mut g = *g;
    let moon = Vec3::new(g.moon[0], g.moon[1], g.moon[2]);
    let (kind, degrees) = if glow {
        (-1.0, GLOW_PICTURE)
    } else {
        (0.0, MOON_PICTURE)
    };
    aim(&mut g, moon, Vec3::Y, degrees);
    let px = p.read_floats(&p.draw("fs_moon", (SPRITE, SPRITE), FLOAT, &g, (kind, 512.0), None))?;
    // Clear pixels carry the disc's colour, so a filtered edge does not pick up a dark rim.
    let mean = mean_colour(&px);
    Ok(px
        .iter()
        .flat_map(|c| {
            let rgb = if c[3] > 0.0 { [c[0], c[1], c[2]] } else { mean };
            [byte(rgb[0]), byte(rgb[1]), byte(rgb[2]), byte(c[3])]
        })
        .collect())
}

/// The mean colour of a see-through picture, weighted by its coverage.
fn mean_colour(px: &[[f32; 4]]) -> [f32; 3] {
    let total: f32 = px.iter().map(|c| c[3]).sum();
    [0, 1, 2].map(|k| px.iter().map(|c| c[k] * c[3]).sum::<f32>() / total.max(1e-6))
}

/// Letters for the test set, five columns by seven rows, the top row first.
fn letter(c: char) -> [u8; 7] {
    match c {
        'P' => [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10],
        'N' => [0x11, 0x19, 0x15, 0x15, 0x13, 0x11, 0x11],
        'X' => [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11],
        'Y' => [0x11, 0x11, 0x0A, 0x04, 0x04, 0x04, 0x04],
        _ => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F],
    }
}

/// The test set's colour at (u, v) of face `i`: a flat colour with the face's name in the middle.
fn test_pixel(i: usize, u: f32, v: f32) -> [u8; 3] {
    const CELL: f32 = 1.0 / 18.0;
    let (x, y) = ((u - 0.5) / CELL + 5.5, (v - 0.5) / CELL + 3.5);
    if (0.0..11.0).contains(&x) && (0.0..7.0).contains(&y) {
        let (col, row) = (x as usize, y as usize);
        let name = FACES[i].name.to_uppercase();
        let ch = name.chars().nth(col / 6).unwrap_or(' ');
        if col % 6 < 5 && letter(ch)[row] >> (4 - col % 6) & 1 == 1 {
            return [255, 255, 255];
        }
    }
    FACES[i].colour
}

fn pano_dir(x: u32, y: u32) -> Vec3 {
    let lon = ((x as f32 + 0.5) / PANO.0 as f32 - 0.5) * std::f32::consts::TAU;
    let lat = (0.5 - (y as f32 + 0.5) / PANO.1 as f32) * std::f32::consts::PI;
    Vec3::new(lon.sin() * lat.cos(), lat.sin(), -lon.cos() * lat.cos())
}

fn write_test(folder: &Path) -> Result<(), String> {
    make_dir(folder)?;
    let at = |i: u32| (i as f32 + 0.5) / FACE as f32;
    for (i, f) in FACES.iter().enumerate() {
        let data: Vec<u8> = (0..FACE * FACE)
            .flat_map(|n| test_pixel(i, at(n % FACE), at(n / FACE)))
            .collect();
        write_png(
            &folder.join(format!("{}.png", f.name)),
            &data,
            (FACE, FACE),
            false,
        )?;
    }
    let data: Vec<u8> = (0..PANO.0 * PANO.1)
        .flat_map(|n| {
            let (i, u, v) = face_at(pano_dir(n % PANO.0, n / PANO.0));
            test_pixel(i, u, v)
        })
        .collect();
    write_png(&folder.join("pano.png"), &data, PANO, false)
}

fn make_dir(p: &Path) -> Result<(), String> {
    std::fs::create_dir_all(p).map_err(|e| format!("{}: {e}", p.display()))
}

fn list(v: &[f32]) -> String {
    let v: Vec<String> = v.iter().map(|x| format!("{x:.4}")).collect();
    format!("[{}]", v.join(", "))
}

/// A colour as red, green and blue from 0 to 1 and as a hex code.
fn colour(c: &[f32]) -> String {
    let c = [c[0], c[1], c[2]].map(|v| v.clamp(0.0, 1.0));
    let h = c.map(byte);
    format!(
        "{{\"rgb\": {}, \"hex\": \"#{:02X}{:02X}{:02X}\"}}",
        list(&c),
        h[0],
        h[1],
        h[2]
    )
}

fn brightest(c: &[f32]) -> f32 {
    c[0].max(c[1]).max(c[2])
}

/// One time's entry in sky.json.
fn time_json(t: &Time, next: &Time, g: &Globals, v: &Values, moon: [f32; 3]) -> String {
    let sun_dir = Vec3::new(g.sky_sun[0], g.sky_sun[1], g.sky_sun[2]);
    let full = brightest(&v.light);
    let strength = full * g.sun[3];
    let hue = v.light.map(|c| c / full.max(1e-6));
    let from_moon = Vec3::new(g.sun[0], 0.0, g.sun[2]).dot(sun_dir) < 0.0;
    let mut s = String::new();
    let _ = write!(
        s,
        r#"    {{
      "name": "{}",
      "hour": {:.4},
      "halfway": {},
      "next": "{}",
      "blend_hours": {:.4},
      "sun": {{"direction": {}, "above_horizon": {}, "color": {}}},
      "moon": {{"direction": {}, "above_horizon": {}, "phase": {:.4}, "color": {}}},
      "light": {{"source": "{}", "direction": {}, "color": {}, "strength": {:.4}}},
      "ambient": {{"color": {}, "from_ground": {}}},
      "fog": {{"color": {}, "toward_sun": {}, "away_from_sun": {}, "start": {:.0}, "end": {:.0}}},
      "exposure": 1.0
    }}"#,
        t.name,
        t.hour,
        t.halfway,
        next.name,
        (next.hour - t.hour).rem_euclid(24.0),
        list(&g.sky_sun[..3]),
        g.sky_sun[1] > 0.0,
        colour(&v.sun_disc),
        list(&g.moon[..3]),
        g.moon[1] > 0.0,
        g.moon[3],
        colour(&moon),
        match (strength > 0.0, from_moon) {
            (false, _) => "none",
            (true, true) => "moon",
            (true, false) => "sun",
        },
        list(&g.sun[..3]),
        colour(&hue),
        strength,
        colour(&v.ambient_sky),
        colour(&v.ambient_ground),
        colour(&v.fog_colour(None)),
        colour(&v.fog_colour(Some(sun_dir))),
        colour(&v.fog_colour(Some(-sun_dir))),
        v.fog_start,
        v.fog_end,
    );
    s
}

/// Writes the whole export into `plan.folder`: a folder a time, `test`, `sun-and-moon` and `sky.json`.
pub fn export(plan: &Plan) -> Result<(), String> {
    let p = Painter::new()?;
    let at = |hour: f64| WorldTime {
        days: plan.day.floor() + hour / 24.0,
    };
    write_test(&plan.folder.join("test"))?;

    // The bodies: the sun at noon and at the horizon, and the moon at midnight, when it stands highest.
    let bodies = plan.folder.join("sun-and-moon");
    make_dir(&bodies)?;
    let (noon, midnight) = (globals(at(12.0), plan.seed), globals(at(0.0), plan.seed));
    let sprite = (SPRITE, SPRITE);
    let save = |name: &str, data: Vec<u8>| write_png(&bodies.join(name), &data, sprite, true);
    for (name, g) in [("sun", noon), ("sun_low", low_sun(noon))] {
        save(&format!("{name}.png"), sun_picture(&p, &g, false)?)?;
        save(&format!("{name}_glow.png"), sun_picture(&p, &g, true)?)?;
    }
    let moon = moon_picture(&p, &midnight, false)?;
    let moon_colour = mean_colour(
        &moon
            .chunks(4)
            .map(|c| [c[0], c[1], c[2], c[3]].map(|v| f32::from(v) / 255.0))
            .collect::<Vec<_>>(),
    );
    save("moon.png", moon)?;
    save("moon_glow.png", moon_picture(&p, &midnight, true)?)?;

    let mut entries = Vec::new();
    for (i, t) in plan.times.iter().enumerate() {
        let started = std::time::Instant::now();
        let folder = plan.folder.join(&t.name);
        make_dir(&folder)?;
        let real = globals(at(t.hour), plan.seed);
        let mut sky = if plan.as_played {
            real
        } else {
            without_bodies(real)
        };
        let mut clouds = sky;
        if !plan.as_played {
            // The cloud cover follows days + hour / 24 (`weather` in atmosphere.wgsl): hold that sum at the shared hour.
            let held = globals(at(plan.cloud_hour), plan.seed).sky_time;
            clouds.sky_time[1] = held[1] + (held[0] - clouds.sky_time[0]) / 24.0;
        }
        // One star size for every picture, so a face shows the same stars as the panorama.
        let per_rad = PANO.0 as f32 / std::f32::consts::TAU;
        let pano = p.sky(PANO, &sky, &clouds, (1.0, per_rad))?;
        write_png(&folder.join("pano.png"), &pano, PANO, false)?;
        for f in &FACES {
            aim(&mut sky, f.fwd, f.up, 90.0);
            aim(&mut clouds, f.fwd, f.up, 90.0);
            let data = p.sky((FACE, FACE), &sky, &clouds, (0.0, per_rad))?;
            write_png(
                &folder.join(format!("{}.png", f.name)),
                &data,
                (FACE, FACE),
                false,
            )?;
        }
        let next = &plan.times[(i + 1) % plan.times.len()];
        entries.push(time_json(
            t,
            next,
            &real,
            &Values::read(&p, &real)?,
            moon_colour,
        ));
        println!("{} in {:.1} s", t.name, started.elapsed().as_secs_f32());
    }

    let sun_disc = 2.0 * 0.999_f32.acos().to_degrees();
    let json = format!(
        r#"{{
  "day_length_seconds": {:.0},
  "axes": "+x east, +y up, -z north. Directions point from the viewer toward the sun, moon or light.",
  "colors": "sRGB, 0 to 1, as shown on screen. light and ambient multiply a surface's sRGB color, before the color grade.",
  "blend_hours": "Game hours from this picture to the next one. The sky moves all the time; it never holds still.",
  "fog_distances": "In game blocks. start is where fog covers 5%, end where it covers 95%.",
  "exposure": "The game has no exposure control; its tone curve and color grade are already in the pictures.",
  "sun_image": {{"files": ["sun-and-moon/sun.png", "sun-and-moon/sun_low.png"], "image_degrees": {SUN_PICTURE}, "disc_degrees": {sun_disc:.3}}},
  "sun_glow_image": {{"files": ["sun-and-moon/sun_glow.png", "sun-and-moon/sun_low_glow.png"], "image_degrees": {SUN_GLOW_PICTURE:.1}, "disc_degrees": {sun_disc:.3}}},
  "moon_image": {{"file": "sun-and-moon/moon.png", "image_degrees": {MOON_PICTURE}, "disc_degrees": {MOON_DISC}}},
  "moon_glow_image": {{"file": "sun-and-moon/moon_glow.png", "image_degrees": {GLOW_PICTURE:.1}, "disc_degrees": {MOON_DISC}}},
  "times": [
{}
  ]
}}
"#,
        Sky::default().cal.day_seconds,
        entries.join(",\n")
    );
    std::fs::write(plan.folder.join("sky.json"), json).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn export_shader_validates() {
        let module = wgpu::naga::front::wgsl::parse_str(&shader_source())
            .expect("sky_export.wgsl does not parse");
        wgpu::naga::valid::Validator::new(
            wgpu::naga::valid::ValidationFlags::all(),
            wgpu::naga::valid::Capabilities::all(),
        )
        .validate(&module)
        .expect("sky_export.wgsl does not validate");
    }

    #[test]
    fn faces_are_seen_from_inside_the_cube() {
        // Looking north, east is on the right and up is at the top.
        let (i, u, v) = face_at(Vec3::new(0.5, 0.25, -1.0));
        assert_eq!(FACES[i].name, "nz");
        assert!(u > 0.7 && v < 0.4);
        // North is at the top of the face overhead and at the bottom of the one underfoot.
        let (i, _, v) = face_at(Vec3::new(0.0, 1.0, -0.9));
        assert!(FACES[i].name == "py" && v < 0.1);
        let (i, _, v) = face_at(Vec3::new(0.0, -1.0, -0.9));
        assert!(FACES[i].name == "ny" && v > 0.9);
    }

    #[test]
    fn the_panorama_has_north_in_the_middle_and_east_to_its_right() {
        let mid = pano_dir(PANO.0 / 2, PANO.1 / 2);
        assert!(mid.z < -0.999);
        assert!(pano_dir(PANO.0 * 3 / 4, PANO.1 / 2).x > 0.999);
        assert!(pano_dir(0, 0).y > 0.999);
    }

    #[test]
    fn the_export_leaves_out_only_the_bodies() {
        let g = globals(WorldTime { days: 60.9 }, 7);
        let s = without_bodies(g);
        assert_eq!(s.sky_sun, g.sky_sun);
        assert_eq!(s.look, g.look);
        assert_eq!(s.moon[3], g.moon[3]);
        // Bit 0 (the stars' fast path), bit 6 (the disc) and bit 7 (its glow), and no other.
        assert_eq!(s.grid[3] as u32, 1 | 32 << 1 | 64 << 1);
    }
}
