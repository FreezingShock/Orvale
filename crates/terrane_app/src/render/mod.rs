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
pub(crate) use setup::start_instance;
pub(crate) mod shadow;

use crate::{gpu_cull, gpu_time, pacing, pool, water};
use std::sync::Arc;
use terrane_core::block::BlockId;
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
    /// Wind: direction x and z, strength, the wind's clock in seconds (`wind.rs`).
    pub(crate) wind: [f32; 4],
    /// Four bending bodies (feet xyz and radius, radius 0 for none), then the leaf shake (xyz, strength).
    pub(crate) touch: [[f32; 4]; crate::wind::PUSHERS + 1],
    /// The weather (app/weather.rs): x rain, y snow, z overcast, w how wet the open ground is.
    pub(crate) weather: [f32; 4],
    /// x rainbow, y snow settled on tops, z lightning flash, w storm.
    pub(crate) wx: [f32; 4],
    /// x bolt azimuth, y bolt shape seed (0 none), z fog bank thickness, w puddle level.
    pub(crate) wx2: [f32; 4],
    /// The rain height grid's corner (x, z), its side, and w 1 once packed. See `rain_grid`.
    pub(crate) rain_grid: [f32; 4],
    /// Each column's rain top, two 16-bit heights to a `u32`. See `rain_grid::RainGrid::packed`.
    pub(crate) rain_top: [[u32; 4]; crate::rain_grid::WORDS],
    /// The lighting look: x the switch bits (`look.rs`), y the moon's light (0 to 1, phase and height), z 1 in a realm with its own sky
    /// (the cloud sea, atmosphere.wgsl), w the height of that realm's cloud tops.
    pub(crate) look: [f32; 4],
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

/// Seconds for a lantern to fade fully in or out. Short enough that a walk feels live, long enough that a chunk
/// coming in or going out does not pop its light.
const LAMP_FADE_SECS: f32 = 0.6;

/// Whether lantern light fades in and out (TERRANE_LAMP_FADE=0 snaps it, the old behaviour, for benching).
fn lamp_fade_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("TERRANE_LAMP_FADE").as_deref() != Ok("0"))
}

/// One lantern's light: where it is and how much of it is on, 0 to 1.
#[derive(Clone, Copy, Debug)]
struct LampState {
    pos: [f32; 3],
    /// The light level the source gives off, 1 to 15.
    level: f32,
    weight: f32,
}

/// The lanterns' fade state, kept across frames. A lantern eases in when it is among the nearest `LAMP_SLOTS` and
/// eases out when it is not, so a chunk that loads, unloads or changes LOD does not snap its light. Keys are the
/// lantern's position rounded to whole blocks, so a lantern keeps its state while its chunk is re-meshed.
#[derive(Default)]
pub(crate) struct LampFade {
    lamps: std::collections::HashMap<[i32; 3], LampState>,
}

impl LampFade {
    /// Advances every source's fade by `dt` seconds and packs the shader slots, strongest at the camera first (its
    /// level less its distance, so a crowd of candles does not push a lantern out). Sources still fading out take a
    /// slot only after the ones that are wanted, so the list never exceeds `LAMP_SLOTS`. Each slot is the position and
    /// w: twice the level plus the fade (0 to 1); an empty slot is 0.
    pub(crate) fn pack(
        &mut self,
        lamps: impl Iterator<Item = [f32; 4]>,
        from: glam::Vec3,
        dt: f32,
    ) -> [[f32; 4]; LAMP_SLOTS] {
        // Rank only decides who is wanted this frame: a source beyond the slots fades out. Lower ranks first.
        let rank = |p: [f32; 3], level: f32| (glam::Vec3::from_array(p) - from).length() - level;
        let mut near: Vec<(f32, [f32; 3], f32)> = lamps
            .map(|l| {
                let p = [l[0], l[1], l[2]];
                (rank(p, l[3]), p, l[3])
            })
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        let wanted: std::collections::HashSet<[i32; 3]> = near
            .iter()
            .take(LAMP_SLOTS)
            .map(|(_, p, _)| key(*p))
            .collect();
        // Snapping (fade off) moves a weight in one step to its target: an infinite step reaches 0 or 1 at once.
        let step = if lamp_fade_on() {
            dt / LAMP_FADE_SECS
        } else {
            f32::INFINITY
        };
        for (_, p, level) in &near {
            let entry = self.lamps.entry(key(*p)).or_insert(LampState {
                pos: *p,
                level: *level,
                weight: 0.0,
            });
            entry.pos = *p;
            entry.level = *level;
        }
        self.lamps.retain(|k, st| {
            let target = if wanted.contains(k) { 1.0 } else { 0.0 };
            st.weight = if target > st.weight {
                (st.weight + step).min(1.0)
            } else if target < st.weight {
                (st.weight - step).max(0.0)
            } else {
                st.weight
            };
            st.weight > 0.0
        });
        // The slots: wanted lanterns first (best rank first), then the ones still fading out, brightest first.
        let mut order: Vec<(bool, f32, LampState)> = self
            .lamps
            .iter()
            .map(|(k, st)| {
                let d = rank(st.pos, st.level);
                (
                    !wanted.contains(k),
                    if wanted.contains(k) { d } else { -st.weight },
                    *st,
                )
            })
            .collect();
        order.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        let mut out = [[0.0; 4]; LAMP_SLOTS];
        for (slot, (_, _, st)) in out.iter_mut().zip(order) {
            *slot = [st.pos[0], st.pos[1], st.pos[2], st.level * 2.0 + st.weight];
        }
        out
    }
}

/// A lantern's key: its position rounded to whole blocks.
fn key(p: [f32; 3]) -> [i32; 3] {
    [
        p[0].round() as i32,
        p[1].round() as i32,
        p[2].round() as i32,
    ]
}

/// The lanterns nearest `from` among the loaded chunks, in the layout the shaders read, each faded by `fade`.
pub(crate) fn pack_lamps(
    fade: &mut LampFade,
    pool: &crate::pool::Pool,
    from: glam::Vec3,
    dt: f32,
) -> [[f32; 4]; LAMP_SLOTS] {
    fade.pack(
        pool.chunks.values().flat_map(|e| e.lamps.iter().copied()),
        from,
        dt,
    )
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
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&wgpu::TextureViewDescriptor::default())
}

/// The device's pipeline cache while `TERRANE_PIPE_CACHE` is on (see `setup.rs`), else none.
static PIPE_CACHE: std::sync::Mutex<Option<wgpu::PipelineCache>> = std::sync::Mutex::new(None);

pub(crate) fn pipe_cache() -> Option<wgpu::PipelineCache> {
    PIPE_CACHE.lock().ok().and_then(|c| c.clone())
}

fn set_pipe_cache(cache: Option<wgpu::PipelineCache>) {
    if let Ok(mut c) = PIPE_CACHE.lock() {
        *c = cache;
    }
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
    let cache = pipe_cache();
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(label),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some(vs),
            buffers: &buffers.iter().cloned().map(Some).collect::<Vec<_>>(),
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
            depth_write_enabled: Some(depth_write),
            depth_compare: Some(compare),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: cache.as_ref(),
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
    /// Falling rain and snow (rain.wgsl), one quad per rain-grid column, alpha blended after the water.
    pub(crate) snow_pipeline: wgpu::RenderPipeline,
    /// Anything is falling this frame, so the weather pass draws.
    pub(crate) weather_falling: bool,
    pub(crate) globals: wgpu::Buffer,
    pub(crate) bind: wgpu::BindGroup,
    pub(crate) shadow_view: wgpu::TextureView,
    pub(crate) shadow_bind: wgpu::BindGroup,
    pub(crate) shadow_pipeline: wgpu::RenderPipeline,
    /// Chunk geometry in shared pages. The chunks on screen are `pool.chunks`.
    pub(crate) pool: pool::Pool,
    /// GPU culling (frustum), when the device supports it. None means the CPU path.
    pub(crate) culler: Option<gpu_cull::Culler>,
    /// Chunks are drawn on the CPU path even though the culler exists (set after the character select, see
    /// `App::scene_seen`).
    pub(crate) cpu_draw: bool,
    pub(crate) cull_mode: gpu_cull::Mode,
    /// Draw calls issued for the last frame.
    pub(crate) calls: u32,
    /// GPU pass timings. None unless TERRANE_GPU_TIME is `f3` or `1` and the adapter has timestamp queries. Records only while armed.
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
    /// Translucent water surface and glass, drawn after the solid world.
    pub(crate) water: water::Renderer,
    /// Screen-space god rays, added over the frame after the water (godrays.rs).
    pub(crate) godrays: crate::godrays::Pass,
    /// Bloom and the colour grade, after the hand and before the HUD (`post.rs`). None when switched off.
    pub(crate) post: Option<crate::post::Pass>,
    /// Half-resolution sky (sky_half.rs), when `TERRANE_SKY_HALF` is on. `None` keeps the full-resolution sky pass.
    pub(crate) sky_half: Option<crate::sky_half::Pass>,
    /// Cloud cache (cloud_cache.rs), when `TERRANE_CLOUD_CACHE` is on. `None` marches the clouds per sky pixel.
    pub(crate) cloud_cache: Option<crate::cloud_cache::Cache>,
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
    /// Set when a shadow caster (level 0 or 1 chunk) arrives or leaves inside the sun's box.
    pub(crate) shadow_dirty: bool,
    /// A scene with its own light is up: only chunks near the camera cast, so terrain far above (the hall sits
    /// 400 blocks under the spawn) does not shade it.
    pub(crate) shadow_near_only: bool,
    /// The sun matrix the depth map was last drawn with, so a chunk outside that box does not force a redraw.
    pub(crate) shadow_light: Option<glam::Mat4>,
    /// The ring footprints for the crossfade, from the last `Msg::Rings`. See `pack_rings`.
    pub(crate) rings: [[f32; 4]; RING_SLOTS * 2],
    /// The target outline: a 2 px cream line drawn as quads, with a dark halo under it, both after the water. The
    /// halo's vertices come first in `outline_buf`, then the line's. `outline_count` is the total, 0 when there is none.
    pub(crate) outline: wgpu::RenderPipeline,
    pub(crate) outline_halo: wgpu::RenderPipeline,
    pub(crate) outline_buf: wgpu::Buffer,
    outline_edges: Vec<terrane_core::edge_outline::Edge>,
    pub(crate) outline_count: u32,
    pub(crate) outline_halo_count: u32,
    /// The block the outline is round, from the last `set_outline`. `build_outline` rebuilds the quads each frame.
    pub(crate) outline_block: Option<([i32; 3], BlockId)>,
    /// The second cell of a two-cell block (a door), which the outline wraps with the first.
    pub(crate) outline_other: Option<[i32; 3]>,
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
        self.pool.maintain(&self.device, &self.queue);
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

    /// Shows a world that was loaded beside this one (`app/travel.rs`), in one step: its chunks are already on the GPU.
    /// The old world's go into `pool` and `water`.
    pub(crate) fn swap_world(&mut self, pool: &mut pool::Pool, water: &mut water::Parked) {
        self.pool.swap(pool);
        self.water.swap(water);
        self.props.clear();
        self.sea_props.clear();
        self.shadow_dirty = true;
    }

    /// A level 0 or 1 chunk arrived or left. The depth map needs a redraw only if that chunk lies in the box it was
    /// last drawn for: a chunk outside draws nothing into it. If the box moves later, the key changes and the map is
    /// drawn again anyway, so the picture is the same as redrawing every time (TERRANE_SHADOW_ALWAYS=1 restores that).
    pub(crate) fn shadow_caster_changed(&mut self, p: terrane_core::ChunkPos) {
        if p.lod > 1 {
            return;
        }
        static ALWAYS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        let always =
            *ALWAYS.get_or_init(|| std::env::var("TERRANE_SHADOW_ALWAYS").as_deref() == Ok("1"));
        match self.shadow_light {
            Some(m) if !always && !shadow::chunk_in_light(&m, &p) => {}
            _ => self.shadow_dirty = true,
        }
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
    pub(crate) fn set_outline(
        &mut self,
        block: Option<([i32; 3], BlockId)>,
        other: Option<[i32; 3]>,
        around: Option<terrane_core::edge_outline::Around>,
    ) {
        // Worked out once per aim: a shaped block's edges (none for any other block).
        self.outline_edges =
            around.map_or_else(Vec::new, |a| terrane_core::edge_outline::edges(&a));
        // A block the prop layer draws (a crop, a plant, a model block) is outlined along its own model: a thin white
        // line from the prop layer, not a box. Everything else keeps the box.
        let model = block.filter(|&(_, id)| {
            terrane_core::block::is_prop_block(id) && !terrane_core::model::box_outline(id)
        });
        self.props.set_target(
            &self.queue,
            model.map(|(cell, _)| (cell, other)),
            // Crops and plants stay seen through anything; every other model block hides behind what is in front.
            model.is_none_or(|(_, id)| {
                terrane_core::block::aim_box(id).is_some() || !terrane_core::model::is_model(id)
            }),
            [self.config.width, self.config.height],
        );
        let block = if model.is_some() { None } else { block };
        self.outline_block = block;
        self.outline_other = other;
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
        const EDGE_HALO_HALF_PX: f32 = 2.0;
        // World width of one pixel, per unit of distance: the main view's vertical field of view over the height.
        let px_per_dist =
            2.0 * (OUTLINE_FOV_DEG.to_radians() * 0.5).tan() / self.config.height.max(1) as f32;
        let bounds =
            terrane_core::model::info(id).map_or([0.0, 0.0, 0.0, 1.0, 1.0, 1.0], |i| i.bounds);
        let mut lo = [0, 1, 2].map(|a| b[a] as f32 + bounds[a] - GROW);
        let mut hi = [0, 1, 2].map(|a| b[a] as f32 + bounds[a + 3] + GROW);
        if let Some(o) = self.outline_other {
            for a in 0..3 {
                lo[a] = lo[a].min(o[a] as f32 + bounds[a] - GROW);
                hi[a] = hi[a].max(o[a] as f32 + bounds[a + 3] + GROW);
            }
        }
        if !self.outline_edges.is_empty() {
            let local = [0, 1, 2].map(|a| eye[a] - b[a] as f32);
            let mut halo = Vec::new();
            let mut line = Vec::new();
            for e in self.outline_edges.iter().filter(|e| e.faces_eye(local)) {
                let out = e.outward();
                let at = |p: [f32; 3]| [0, 1, 2].map(|k| b[k] as f32 + p[k] + out[k] * GROW);
                let (p0, p1) = (at(e.a), at(e.b));
                let mid = [0, 1, 2].map(|k| (p0[k] + p1[k]) * 0.5);
                let dir = normalize([0, 1, 2].map(|k| p1[k] - p0[k]));
                let view = [0, 1, 2].map(|k| eye[k] - mid[k]);
                let px = length(view).max(0.1) * px_per_dist;
                let side = cross(dir, view);
                if length(side) < 1e-6 {
                    continue;
                }
                let side = normalize(side);
                push_quad(&mut line, p0, p1, side, px * LINE_HALF_PX);
                // The voxel steps are small, so the halo is thinner than a whole block's.
                push_quad(&mut halo, p0, p1, side, px * EDGE_HALO_HALF_PX);
            }
            self.upload_outline(halo, line);
            return;
        }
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
        self.upload_outline(halo, line);
    }

    /// Writes the halo's quads and then the line's, cut off at what the buffer holds.
    fn upload_outline(&mut self, mut halo: Vec<[f32; 3]>, mut line: Vec<[f32; 3]>) {
        halo.truncate(OUTLINE_VERTS / 2);
        line.truncate(OUTLINE_VERTS / 2);
        let points: Vec<[f32; 3]> = halo.iter().chain(line.iter()).copied().collect();
        if points.is_empty() {
            self.outline_count = 0;
            self.outline_halo_count = 0;
            return;
        }
        self.queue
            .write_buffer(&self.outline_buf, 0, bytemuck::cast_slice(&points));
        self.outline_halo_count = halo.len() as u32;
        self.outline_count = points.len() as u32;
    }

    /// Draw the cracks of a break in progress on every face of `block`: `stage` 0 to 9 shows more of them. Each
    /// crack is a fixed set of lines in the face's own square, so the same stage always looks the same.
    pub(crate) fn set_cracks(&mut self, crack: Option<([i32; 3], u8, [f32; 6])>) {
        let Some((b, stage, bx)) = crack else {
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
                // The face sits a hair outside the block on the side it faces. The cracks cover the block's own box
                // (a slab's half, a door's thin slab), not always the whole cell.
                let (lo, hi) = (bx[axis], bx[axis + 3]);
                let plane = if side == 0.0 {
                    b[axis] as f32 + lo - GROW
                } else {
                    b[axis] as f32 + hi + GROW
                };
                for seg in &SEGMENTS[..shown] {
                    for k in [0usize, 2] {
                        let mut p = [0.0f32; 3];
                        p[axis] = plane;
                        // Along each in-face axis the segment runs over the box's extent.
                        p[u] = b[u] as f32 + bx[u] + seg[k] * (bx[u + 3] - bx[u]);
                        p[v] = b[v] as f32 + bx[v] + seg[k + 1] * (bx[v + 3] - bx[v]);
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
        self.godrays.set_depth(&self.device, &self.depth, w, h);
        if let Some(p) = self.post.as_mut() {
            p.resize(&self.device, w, h);
        }
        self.water.resize(&self.device, &self.depth, w, h);
        if let Some(sky) = self.sky_half.as_mut() {
            sky.set_target(&self.device, &self.depth, w, h);
        }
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

/// The most vertices the outline holds, halo and line together: 500 edges of each, more than a shaped block has.
pub(crate) const OUTLINE_VERTS: usize = 6000;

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

#[cfg(test)]
mod lamp_fade_tests {
    use super::*;

    /// A lantern (level 14) at `x`.
    fn at(x: f32) -> [f32; 4] {
        [x, 10.5, 0.5, 14.0]
    }

    /// The fade (0 to 1) packed in a slot's w.
    fn fade(slot: [f32; 4]) -> f32 {
        slot[3] - 2.0 * ((slot[3] - 0.00001) * 0.5).floor().max(0.0)
    }

    #[test]
    fn a_new_lantern_eases_in_over_the_fade_time() {
        let mut f = LampFade::default();
        let from = glam::Vec3::ZERO;
        let first = f.pack([at(2.0)].into_iter(), from, 0.1);
        assert!(
            fade(first[0]) > 0.0 && fade(first[0]) < 1.0,
            "fading in, not snapped: {}",
            fade(first[0])
        );
        let mut w = fade(first[0]);
        for _ in 0..20 {
            w = fade(f.pack([at(2.0)].into_iter(), from, 0.1)[0]);
        }
        assert_eq!(w, 1.0, "fully on after the fade time");
    }

    #[test]
    fn a_lantern_that_leaves_eases_out_and_is_dropped() {
        let mut f = LampFade::default();
        let from = glam::Vec3::ZERO;
        for _ in 0..20 {
            f.pack([at(2.0)].into_iter(), from, 0.1);
        }
        let out = f.pack(std::iter::empty(), from, 0.1);
        assert!(
            fade(out[0]) > 0.0 && fade(out[0]) < 1.0,
            "fading out: {}",
            fade(out[0])
        );
        for _ in 0..20 {
            f.pack(std::iter::empty(), from, 0.1);
        }
        assert_eq!(f.pack(std::iter::empty(), from, 0.1)[0][3], 0.0);
        assert!(f.lamps.is_empty());
    }

    #[test]
    fn slots_never_overflow_and_the_nearest_are_wanted() {
        let mut f = LampFade::default();
        let from = glam::Vec3::ZERO;
        let many: Vec<[f32; 4]> = (0..40).map(|i| at(i as f32 * 2.0)).collect();
        f.pack(many.iter().copied(), from, 10.0);
        let out = f.pack(many.iter().copied(), from, 10.0);
        // Nearest lantern (x = 0.0) is on and first; the list holds at most LAMP_SLOTS filled slots.
        assert_eq!(out[0][0], 0.0);
        assert!(out.iter().all(|s| fade(*s) >= 0.0 && fade(*s) <= 1.0));
        let filled = out.iter().filter(|s| s[3] > 0.0).count();
        assert_eq!(filled, LAMP_SLOTS);
    }

    #[test]
    fn a_slot_carries_its_sources_level_and_full_fade() {
        let mut f = LampFade::default();
        let candle = [2.0, 10.5, 0.5, 6.0];
        let out = f.pack([candle].into_iter(), glam::Vec3::ZERO, 10.0);
        let out = if fade(out[0]) < 1.0 {
            f.pack([candle].into_iter(), glam::Vec3::ZERO, 10.0)
        } else {
            out
        };
        assert_eq!(out[0][3], 13.0, "twice level 6 plus a full fade");
        assert_eq!(fade(out[0]), 1.0);
    }

    #[test]
    fn a_crowd_of_candles_does_not_push_a_lantern_out() {
        let mut f = LampFade::default();
        let from = glam::Vec3::new(0.0, 10.5, 0.5);
        let mut all: Vec<[f32; 4]> = (1..=20)
            .map(|i| [i as f32 * 0.25, 10.5, 0.5, 6.0])
            .collect();
        all.push(at(9.0));
        let out = f.pack(all.into_iter(), from, 10.0);
        assert!(out.iter().any(|s| s[0] == 9.0));
    }

    #[test]
    fn packing_forty_lanterns_each_frame_is_cheap() {
        let mut f = LampFade::default();
        let from = glam::Vec3::ZERO;
        let many: Vec<[f32; 4]> = (0..4000).map(|i| at((i % 200) as f32 * 3.0)).collect();
        let t = std::time::Instant::now();
        for _ in 0..200 {
            f.pack(many.iter().copied(), from, 1.0 / 60.0);
        }
        // Printed for the session log: frame cost of the CPU side with 4000 lanterns in view (not a GPU number).
        eprintln!(
            "lamp pack: {:.3} ms per frame (4000 lanterns)",
            t.elapsed().as_secs_f64() * 1e3 / 200.0
        );
    }
}
