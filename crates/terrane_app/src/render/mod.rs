//! The renderer: the GPU device, the surface and every pipeline, and the per-window state. `setup.rs` builds
//! the device and pipelines, `draw.rs` records one frame, `shadow.rs` holds the sun's matrix.
mod draw;
mod ring;

/// The Options choice "Seed switch" (Assemble), kept here so the draw code can read it without the settings.
static ASSEMBLE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Sets the seed-switch style from the settings. Called at start and after the menu changes it.
pub(crate) fn set_assemble(on: bool) {
    ASSEMBLE.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// How a seed switch shows the new world.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum SwitchMode {
    /// The default ("Ring"): a world-space front moves out from the spawn; each chunk appears as the front reaches it,
    /// with a glowing rim. Chunks outside the front are not drawn.
    Front,
    /// "Assemble": each chunk rises into place as it arrives, nearest the spawn first.
    Assemble,
    /// The old screen-space ring over a saved frame. Check only: `TERRANE_SWITCH=screen`.
    Screen,
}

/// The seed-switch mode: `TERRANE_SWITCH` (`screen` or `assemble`) for a check, else the Options choice, else Front.
pub(crate) fn switch_mode() -> SwitchMode {
    match std::env::var("TERRANE_SWITCH").as_deref() {
        Ok("screen") => SwitchMode::Screen,
        Ok("assemble") => SwitchMode::Assemble,
        _ if ASSEMBLE.load(std::sync::atomic::Ordering::Relaxed) => SwitchMode::Assemble,
        _ => SwitchMode::Front,
    }
}
mod setup;
pub(crate) mod shadow;

use crate::{gpu_cull, gpu_time, pacing, pool, water};
use std::sync::Arc;
use terrane_ui::glass::Glass;
use winit::window::Window;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct Globals {
    pub(crate) view_proj: [[f32; 4]; 4],
    pub(crate) cam: [f32; 4],
    pub(crate) right: [f32; 4],
    pub(crate) up: [f32; 4],
    pub(crate) fwd: [f32; 4],
    pub(crate) sun: [f32; 4],
    pub(crate) light_vp: [[f32; 4]; 4],
    /// Each ring's footprint, two vec4 per level: `[lo.xyz, size]` then `[hi.xyz, 0]`. See `pack_rings`.
    pub(crate) rings: [[f32; 4]; RING_SLOTS * 2],
    /// Lanterns nearest the camera, xyz and w 1 for a filled slot. See `pack_lamps`.
    pub(crate) lamps: [[f32; 4]; LAMP_SLOTS],
    /// x: lantern light strength, y: night (0 day to 1 night), z: smooth lighting (1 on, 0 off), w unused.
    pub(crate) env: [f32; 4],
    /// The sky's values: the true sun, the clock, the season weights, the moon and the place's tint.
    /// See atmosphere.wgsl for the meaning of each.
    pub(crate) sky_sun: [f32; 4],
    pub(crate) sky_time: [f32; 4],
    pub(crate) season: [f32; 4],
    pub(crate) moon: [f32; 4],
    pub(crate) tint: [f32; 4],
    /// Which blocks around the camera stop lantern light, one bit per block. See `light_grid`.
    pub(crate) occ: [[u32; 4]; crate::light_grid::WORDS],
    /// xyz: the block at the corner of `occ`. w unused.
    pub(crate) grid: [f32; 4],
}

/// The shared atmosphere (globals, sky, light, fog) goes in front of every world shader: WGSL has no include.
#[macro_export]
macro_rules! with_atmosphere {
    ($($file:expr),+) => {
        concat!(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/atmosphere.wgsl")), $(include_str!($file)),+)
    };
}

/// Rings the shaders can crossfade. The menu offers up to 6 detail levels, so this is 6. Levels past the ones
/// in use are zero boxes, which contain nothing. `shader.wgsl` and `water.wgsl` declare the same count as `RINGS`.
pub(crate) const RING_SLOTS: usize = 6;

/// Packs the ring footprints for `Globals::rings`, in the layout the shaders read.
pub(crate) fn pack_rings(bounds: &[terrane_core::lod::Bounds]) -> [[f32; 4]; RING_SLOTS * 2] {
    let mut out = [[0.0; 4]; RING_SLOTS * 2];
    // Diagnostic: `TERRANE_CROSSFADE=off` sends zero boxes, so the shaders crossfade nothing while the level
    // still reaches them as the draw instance. Separates the ring boxes from the level path on a real GPU.
    if std::env::var("TERRANE_CROSSFADE").as_deref() == Ok("off") {
        return out;
    }
    for (l, b) in bounds.iter().take(RING_SLOTS).enumerate() {
        out[2 * l] = [b.lo[0], b.lo[1], b.lo[2], b.size];
        out[2 * l + 1] = [b.hi[0], b.hi[1], b.hi[2], 0.0];
    }
    out
}

/// Lantern lights the shaders can sum: the nearest this many to the camera.
pub(crate) const LAMP_SLOTS: usize = 16;

/// The nearest lanterns to `from` among the finest chunks on screen, in the layout the shaders read.
pub(crate) fn pack_lamps(pool: &crate::pool::Pool, from: glam::Vec3) -> [[f32; 4]; LAMP_SLOTS] {
    let mut near: Vec<(f32, [f32; 3])> = pool
        .chunks
        .values()
        .flat_map(|e| e.lamps.iter().copied())
        .map(|p| ((glam::Vec3::from_array(p) - from).length_squared(), p))
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out = [[0.0; 4]; LAMP_SLOTS];
    for (slot, (_, p)) in out.iter_mut().zip(near) {
        *slot = [p[0], p[1], p[2], 1.0];
    }
    out
}

/// Detail distances for the ground plants, in blocks: full detail near, half detail and half the plants to `far`,
/// nothing beyond. Tighter than the engine default (40 / 90) because a plant fills a whole block face.
pub(crate) const PROP_LOD: terrane_core::fine::Lod = terrane_core::fine::Lod {
    near: 28.0,
    far: 64.0,
};

/// Detail distances for the seabed's rocks and seagrass. They were drawn to the edge of the loaded world before
/// they moved to the prop layer, and a meadow seen from the shore is part of the sea floor's look, so they keep the
/// engine's default reach (40 / 90) rather than the plants'.
pub(crate) const SEA_PROP_LOD: terrane_core::fine::Lod = terrane_core::fine::Lod {
    near: 40.0,
    far: 90.0,
};

const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

fn make_depth(device: &wgpu::Device, config: &wgpu::SurfaceConfiguration) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("depth"),
            size: wgpu::Extent3d {
                width: config.width.max(1),
                height: config.height.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: DEPTH_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        })
        .create_view(&wgpu::TextureViewDescriptor::default())
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn make_pipeline(
    device: &wgpu::Device,
    layout: &wgpu::PipelineLayout,
    shader: &wgpu::ShaderModule,
    targets: &[Option<wgpu::ColorTargetState>],
    label: &str,
    vs: &str,
    fs: &str,
    buffers: &[wgpu::VertexBufferLayout<'_>],
    depth_write: bool,
    compare: wgpu::CompareFunction,
    cull: Option<wgpu::Face>,
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(label),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some(vs),
            buffers,
            compilation_options: Default::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some(fs),
            targets,
            compilation_options: Default::default(),
        }),
        primitive: wgpu::PrimitiveState {
            cull_mode: cull,
            ..Default::default()
        },
        depth_stencil: Some(wgpu::DepthStencilState {
            format: DEPTH_FORMAT,
            depth_write_enabled: depth_write,
            depth_compare: compare,
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: wgpu::MultisampleState::default(),
        multiview: None,
        cache: None,
    })
}

pub(crate) struct Gpu {
    pub(crate) window: Arc<Window>,
    pub(crate) surface: wgpu::Surface<'static>,
    pub(crate) device: wgpu::Device,
    pub(crate) queue: wgpu::Queue,
    pub(crate) config: wgpu::SurfaceConfiguration,
    pub(crate) depth: wgpu::TextureView,
    pub(crate) world_pipeline: wgpu::RenderPipeline,
    /// Leaves: the same vertices, with holes cut by `fs_leaf`. Drawn after the opaque world.
    pub(crate) leaf_pipeline: wgpu::RenderPipeline,
    pub(crate) sky_pipeline: wgpu::RenderPipeline,
    /// Falling snow over the world in winter, alpha blended after the water.
    pub(crate) snow_pipeline: wgpu::RenderPipeline,
    pub(crate) globals: wgpu::Buffer,
    pub(crate) bind: wgpu::BindGroup,
    pub(crate) shadow_view: wgpu::TextureView,
    pub(crate) shadow_bind: wgpu::BindGroup,
    pub(crate) shadow_pipeline: wgpu::RenderPipeline,
    /// Chunk geometry in shared pages. The chunks on screen are `pool.chunks`.
    pub(crate) pool: pool::Pool,
    /// GPU culling (frustum), when the device supports it. None means the CPU path.
    pub(crate) culler: Option<gpu_cull::Culler>,
    pub(crate) cull_mode: gpu_cull::Mode,
    /// Draw calls issued for the last frame.
    pub(crate) calls: u32,
    /// GPU pass timings, from TERRANE_GPU_TIME. None when off or unsupported.
    pub(crate) timer: Option<gpu_time::GpuTimer>,
    /// Milliseconds of the last draw spent waiting for the display and submitting (acquire, submit, present).
    pub(crate) waits: [f32; 3],
    /// Milliseconds of the last draw's own spans (shadow, world, water, ui), indexed as `frame_stats::SPAN_NAMES`.
    pub(crate) spans: [f32; crate::frame_stats::SPANS],
    pub(crate) present_modes: Vec<wgpu::PresentMode>,
    /// Ground plants (grass, flowers, mushrooms), drawn after the solid world. See `orvale_core::placement`.
    pub(crate) props: terrane_props::PropLayer,
    /// The seabed's rocks and seagrass (props at or below sea level). A layer of their own, so they can reach
    /// farther than plants: see `SEA_PROP_LOD`.
    pub(crate) sea_props: terrane_props::PropLayer,
    /// Translucent water surface, light shafts and glass, drawn after the solid world.
    pub(crate) water: water::Renderer,
    /// Figures, particles and the HUD's flat shapes, drawn after the water (see `actor.rs`).
    pub(crate) actors: crate::actor::Renderer,
    /// The egui layer for the pause menu, drawn over the world.
    pub(crate) ui: terrane_ui::Ui,
    /// The egui layer under the glass: the hotbar while the Pack is open, blurred with the world.
    pub(crate) under: terrane_ui::Under,
    /// Liquid glass menus: blurs the world and draws the panels (see `terrane_ui::glass`).
    pub(crate) glass: Glass,
    /// The surface can be copied, so the glass menu can blur the frame. False falls back to stone.
    pub(crate) glass_ok: bool,
    /// The seed-switch reveal: the old frame, and the ring that shows the new world (see `ring.rs`).
    pub(crate) ring: ring::Reveal,
    /// The snapped shadow box the depth map was last drawn for. None means it must be drawn again.
    pub(crate) shadow_key: Option<[i32; 3]>,
    /// Set when a shadow caster (level 0 or 1 chunk) arrives or leaves.
    pub(crate) shadow_dirty: bool,
    /// The ring footprints for the crossfade, from the last `Msg::Rings`. See `pack_rings`.
    pub(crate) rings: [[f32; 4]; RING_SLOTS * 2],
    /// The target outline: a 2 px cream line drawn as quads, with a dark halo under it, both after the water. The
    /// halo's vertices come first in `outline_buf`, then the line's. `outline_count` is the total, 0 when there is none.
    pub(crate) outline: wgpu::RenderPipeline,
    pub(crate) outline_halo: wgpu::RenderPipeline,
    pub(crate) outline_buf: wgpu::Buffer,
    pub(crate) outline_count: u32,
    pub(crate) outline_halo_count: u32,
    /// The block the outline is round, from the last `set_outline`. `build_outline` rebuilds the quads each frame.
    pub(crate) outline_block: Option<([i32; 3], u8)>,
    /// The crack lines on a block being broken: a line list in a dark shade, drawn after the outline.
    pub(crate) crack: wgpu::RenderPipeline,
    pub(crate) crack_buf: wgpu::Buffer,
    pub(crate) crack_count: u32,
    /// The wave clock for the water and props, in seconds. Set by the app each frame before `draw`.
    pub(crate) clock: f32,
}

impl Gpu {
    /// Advances the pool's clock, so chunks that are rising into place keep moving.
    /// Moves the pool on. `held` is true while the spawn is still loading, so a switch's reveal waits for it.
    pub(crate) fn advance_pool(&mut self, dt: f32, held: bool) {
        self.pool.advance_held(&self.queue, dt, held);
    }

    /// Forget every chunk on screen, used when the seed changes.
    pub(crate) fn reset_world(&mut self) {
        self.pool.clear();
        crate::pool::log_mark("seed switch");
        self.water.clear();
        self.props.clear();
        self.sea_props.clear();
        self.shadow_dirty = true;
    }

    /// Turn vsync on or off. Reconfigures the surface only when the mode actually changes.
    pub(crate) fn set_vsync(&mut self, on: bool) {
        let mode = pacing::present_mode(on, &self.present_modes);
        if mode != self.config.present_mode {
            self.config.present_mode = mode;
            self.surface.configure(&self.device, &self.config);
        }
    }

    /// Show the outline of `block` (whose id is `id`), or hide it with `None`. The edges are rebuilt each frame by
    /// `build_outline`, so their width stays the same on screen at any distance. A model block (a lantern) is outlined
    /// round its own box, not its cell.
    pub(crate) fn set_outline(&mut self, block: Option<([i32; 3], u8)>) {
        self.outline_block = block;
        if block.is_none() {
            self.outline_count = 0;
            self.outline_halo_count = 0;
        }
    }

    /// Rebuilds the outline's quads for the eye at `eye`. Each of the box's 12 edges becomes two quads: a cream line
    /// `OUTLINE_HALF_PX` pixels either side of the edge, and a wider dark halo under it. Both are as wide on screen
    /// as they are close, so a far block keeps its outline. The edges sit a hair outside the block, so they do not
    /// fight its faces for depth.
    pub(crate) fn build_outline(&mut self, eye: [f32; 3]) {
        let Some((b, id)) = self.outline_block else {
            return;
        };
        const GROW: f32 = 0.004;
        const LINE_HALF_PX: f32 = 1.0;
        const HALO_HALF_PX: f32 = 2.5;
        // World width of one pixel, per unit of distance: the main view's vertical field of view over the height.
        let px_per_dist =
            2.0 * (OUTLINE_FOV_DEG.to_radians() * 0.5).tan() / self.config.height.max(1) as f32;
        let bounds =
            terrane_core::model::info(id).map_or([0.0, 0.0, 0.0, 1.0, 1.0, 1.0], |i| i.bounds);
        let lo = [0, 1, 2].map(|a| b[a] as f32 + bounds[a] - GROW);
        let hi = [0, 1, 2].map(|a| b[a] as f32 + bounds[a + 3] + GROW);
        let corner = |i: usize| [0, 1, 2].map(|a| if (i >> a) & 1 == 1 { hi[a] } else { lo[a] });
        let mut halo: Vec<[f32; 3]> = Vec::with_capacity(72);
        let mut line: Vec<[f32; 3]> = Vec::with_capacity(72);
        // Each of the 12 edges joins two corners that differ in one axis.
        for i in 0..8usize {
            for a in 0..3 {
                if (i >> a) & 1 != 0 {
                    continue;
                }
                let (p0, p1) = (corner(i), corner(i | 1 << a));
                let mid = [0, 1, 2].map(|k| (p0[k] + p1[k]) * 0.5);
                let dir = normalize([0, 1, 2].map(|k| p1[k] - p0[k]));
                let view = [0, 1, 2].map(|k| eye[k] - mid[k]);
                let dist = length(view).max(0.1);
                // Sideways from the eye: the edge's direction crossed with the view. Edges along the view get a fallback.
                let mut side = cross(dir, view);
                if length(side) < 1e-6 {
                    side = cross(dir, [0.0, 1.0, 0.0]);
                    if length(side) < 1e-6 {
                        side = cross(dir, [1.0, 0.0, 0.0]);
                    }
                }
                let side = normalize(side);
                push_quad(&mut line, p0, p1, side, dist * px_per_dist * LINE_HALF_PX);
                push_quad(&mut halo, p0, p1, side, dist * px_per_dist * HALO_HALF_PX);
            }
        }
        let points: Vec<[f32; 3]> = halo.iter().chain(line.iter()).copied().collect();
        self.queue
            .write_buffer(&self.outline_buf, 0, bytemuck::cast_slice(&points));
        self.outline_halo_count = halo.len() as u32;
        self.outline_count = points.len() as u32;
    }

    /// Draw the cracks of a break in progress on every face of `block`: `stage` 0 to 9 shows more of them. Each
    /// crack is a fixed set of lines in the face's own square, so the same stage always looks the same.
    pub(crate) fn set_cracks(&mut self, crack: Option<([i32; 3], u8)>) {
        let Some((b, stage)) = crack else {
            self.crack_count = 0;
            return;
        };
        // The lines of one face, as (u0, v0, u1, v1) in [0, 1] of the face's square. Stage s shows the first
        // (s + 1) * 16 / 10 of them, so the cracks branch out as the break goes on.
        const SEGMENTS: [[f32; 4]; 16] = [
            [0.50, 0.50, 0.62, 0.42],
            [0.62, 0.42, 0.80, 0.46],
            [0.80, 0.46, 0.92, 0.30],
            [0.62, 0.42, 0.66, 0.22],
            [0.50, 0.50, 0.38, 0.60],
            [0.38, 0.60, 0.20, 0.66],
            [0.20, 0.66, 0.08, 0.52],
            [0.38, 0.60, 0.42, 0.86],
            [0.50, 0.50, 0.54, 0.72],
            [0.54, 0.72, 0.70, 0.84],
            [0.50, 0.50, 0.34, 0.36],
            [0.34, 0.36, 0.14, 0.30],
            [0.50, 0.50, 0.72, 0.62],
            [0.72, 0.62, 0.90, 0.66],
            [0.72, 0.62, 0.66, 0.92],
            [0.50, 0.50, 0.22, 0.46],
        ];
        const GROW: f32 = 0.005;
        let shown = ((stage.min(9) as usize + 1) * SEGMENTS.len()) / 10;
        let mut points: Vec<[f32; 3]> = Vec::with_capacity(6 * shown * 2);
        for axis in 0..3 {
            let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
            for side in [0.0f32, 1.0] {
                // The face sits a hair outside the block on the side it faces.
                let plane = if side == 0.0 {
                    b[axis] as f32 - GROW
                } else {
                    b[axis] as f32 + 1.0 + GROW
                };
                for seg in &SEGMENTS[..shown] {
                    for k in [0usize, 2] {
                        let mut p = [0.0f32; 3];
                        p[axis] = plane;
                        p[u] = b[u] as f32 + seg[k];
                        p[v] = b[v] as f32 + seg[k + 1];
                        points.push(p);
                    }
                }
            }
        }
        self.queue
            .write_buffer(&self.crack_buf, 0, bytemuck::cast_slice(&points));
        self.crack_count = points.len() as u32;
    }

    pub(crate) fn resize(&mut self, w: u32, h: u32) {
        if w == 0 || h == 0 {
            return;
        }
        self.config.width = w;
        self.config.height = h;
        self.surface.configure(&self.device, &self.config);
        self.depth = make_depth(&self.device, &self.config);
    }
}

#[cfg(test)]
mod tests {
    use super::RING_SLOTS;

    /// The shaders hard-code the ring count and the size of the `rings` array. Both must follow `RING_SLOTS`,
    /// or the menu's six detail levels would lose their crossfade (the shader would read past the array).
    #[test]
    fn shaders_declare_the_ring_slots() {
        let count = format!("const RINGS: u32 = {}u;", RING_SLOTS);
        let array = format!("rings: array<vec4<f32>, {}>", RING_SLOTS * 2);
        // The ring array is declared once, in the shared atmosphere, which goes in front of both shaders.
        assert!(
            include_str!("../atmosphere.wgsl").contains(&array),
            "missing `{array}`"
        );
        for src in [
            include_str!("../shader.wgsl"),
            include_str!("../water.wgsl"),
        ] {
            assert!(src.contains(&count), "missing `{count}`");
        }
    }
}

/// The main view's vertical field of view, in degrees (the perspective the world is drawn with).
const OUTLINE_FOV_DEG: f32 = 70.0;

/// Two triangles for the segment p0 to p1, `half` wide along `side` (a unit vector across the segment).
fn push_quad(out: &mut Vec<[f32; 3]>, p0: [f32; 3], p1: [f32; 3], side: [f32; 3], half: f32) {
    let s = [0, 1, 2].map(|k| side[k] * half);
    let a = [0, 1, 2].map(|k| p0[k] + s[k]);
    let b = [0, 1, 2].map(|k| p1[k] + s[k]);
    let c = [0, 1, 2].map(|k| p1[k] - s[k]);
    let d = [0, 1, 2].map(|k| p0[k] - s[k]);
    out.extend_from_slice(&[a, b, c, a, c, d]);
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn length(a: [f32; 3]) -> f32 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}

fn normalize(a: [f32; 3]) -> [f32; 3] {
    let l = length(a).max(1e-9);
    [a[0] / l, a[1] / l, a[2] / l]
}
