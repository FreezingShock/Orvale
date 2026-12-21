//! Draws fine-voxel props (`terrane_core::fine`) with wgpu. Generic engine code: no game names.
//!
//! - One vertex buffer and one index buffer hold every mesh in the library. Meshes are indexed quads: four
//!   vertices of 8 bytes each (position in 1/60 block and the face, then the colour) and six u16 indices per quad.
//! - Each chunk keeps one instance buffer of prop origins, sorted by prop, so a chunk costs one draw per prop it
//!   uses. Near chunks draw every prop at full detail. Far chunks draw the half-detail mesh and only every second
//!   prop (`plan::far_subset`), so the far band costs about half.
//! - Distance picks the detail per chunk: full inside `Lod::near`, far out to `Lod::far`, nothing beyond.
//!   Chunks outside the far band are skipped without touching the GPU.
//! - The draw plan (which runs, which spans, how much a frame costs) is in `plan`, with no GPU, so it is tested
//!   and benched on its own.
//!
//! - Highlights (`set_highlights`, `draw_highlights`): any prop id can be given a colour, and every placed copy of it
//!   then draws with an outline and a glint, the enchanted-item look. The passes redraw the chunk runs of those ids with
//!   the instance buffers already on the GPU: no new instance data, no per-frame CPU work beyond the draw calls, and a
//!   change of the highlighted set is one small buffer write.
//!
//! The caller owns the window, the camera and the render pass. It writes the globals every frame with
//! `write_globals` (the block shader's layout), calls `set_chunk` and `remove_chunk` when chunks change,
//! and calls `draw` inside its own pass after the terrain.
pub mod plan;

use bytemuck::{Pod, Zeroable};
use std::collections::HashMap;
use terrane_core::fine::{distance_to_box, mesh_index, Library, Lod, Packed, Place, Prop};
use wgpu::util::DeviceExt;

pub use plan::{Cost, Plan};

/// One vertex as the GPU reads it: 8 bytes. `pos` is x, y, z in 1/QUANT block and the face direction 0..5.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct GpuVert {
    pos: [u8; 4],
    color: [u8; 4], // rgb, then 255
}

impl From<Packed> for GpuVert {
    fn from(p: Packed) -> Self {
        GpuVert {
            pos: p.pos,
            color: p.rgb,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Origin {
    p: [f32; 3],
    /// `PropTraits::packed`: the wind sway, plus 2 when the prop follows the seasons.
    traits: f32,
    /// The instance's own placement, read by `vs_prop`: [0] and [1] move it inside its cell (x and z), [2] is the
    /// turn in radians about the cell's middle, and [3] the scale, negated to mirror across x. [3] is 0 for an
    /// untransformed prop (every plant), so the shader skips the transform and the output stays exactly as before.
    xf: [f32; 4],
    /// Block light at the prop's cell, baked by the mesher (see terrane_app `mesh::lit`): 0 when not baked, else
    /// `(level + 1) / 16`. `fine.wgsl` warms the prop's colour by it. Plus 2 * the occluding-sides mask (`tag`).
    light: f32,
}

/// What a library prop does in the world, besides being drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PropTraits {
    /// How far it bends in the wind: 0 stiff, 1 full.
    pub sway: f32,
    /// It takes the season's colours, like the ground it grows on.
    pub seasonal: bool,
    /// A costly prop (many vertices): it drops to its half-detail mesh once its chunk is further than `HEAVY_NEAR`
    /// blocks, ahead of the chunk's own near/far band. Every instance still draws, only the mesh is thinner.
    pub heavy: bool,
}

/// Distance in blocks, to a chunk's box, past which a `heavy` prop draws its half-detail mesh. A chunk the camera
/// is inside has distance 0, so this is a floor, not an exact radius: plants within it are always at full detail.
/// `TERRANE_HEAVY_LOD=<blocks>` moves it; 0 draws every heavy prop at half detail, a large value turns the step off.
fn heavy_near() -> f32 {
    static V: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    *V.get_or_init(|| {
        std::env::var("TERRANE_HEAVY_LOD")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(12.0)
    })
}

impl PropTraits {
    fn packed(self) -> f32 {
        self.sway.clamp(0.0, 1.0) + if self.seasonal { 2.0 } else { 0.0 }
    }
}

struct Chunk {
    /// Full-detail origins first, then the far subset, in one buffer: one allocation per chunk.
    origins: wgpu::Buffer,
    /// Byte offset of the far subset inside `origins`.
    far_offset: u64,
    /// The cell of each full-detail instance, in buffer order, so the aimed block's outline draws only its own.
    cells: Vec<[i32; 3]>,
}

pub struct PropLayer {
    pipeline: wgpu::RenderPipeline,
    globals: wgpu::Buffer,
    globals_bg: wgpu::BindGroup,
    verts: wgpu::Buffer,
    indices: wgpu::Buffer,
    plan: Plan,
    chunks: HashMap<[i32; 3], Chunk>,
    pending: HashMap<[i32; 3], ([f32; 3], [f32; 3], Vec<Prop>, HashMap<[i32; 3], u16>)>,
    /// Wind sway per library prop id. Empty means every prop is stiff.
    traits: Vec<f32>,
    /// `PropTraits::heavy` per library prop id.
    heavy: Vec<bool>,
    globals_bytes: usize,
    hl: Highlights,
}

/// Bytes per highlight slot in the colour buffer: the dynamic-offset alignment every device accepts.
const HL_SLOT: u64 = 256;
/// Bytes of one slot the shader reads: the colour, the two target cells and the outline's shift.
const HL_BYTES: u64 = 64;
/// The eight ways the aimed model is shifted to draw its outline, each in its own slot after the highlight colours.
const HL_DIRS: [[f32; 2]; 8] = {
    const D: f32 = std::f32::consts::FRAC_1_SQRT_2;
    [
        [1.0, 0.0],
        [-1.0, 0.0],
        [0.0, 1.0],
        [0.0, -1.0],
        [D, D],
        [-D, D],
        [D, -D],
        [-D, -D],
    ]
};

/// The outline's width in pixels for a picture `height` pixels tall.
fn target_line_px(height: u32) -> f32 {
    (height as f32 / 540.0).max(1.5)
}
/// Distinct prop ids that can be highlighted at once (each crop stage and variant is one id).
pub const HL_SLOTS: usize = 512;

/// The highlight passes and which prop ids take them.
struct Highlights {
    rim: wgpu::RenderPipeline,
    glint: wgpu::RenderPipeline,
    /// The aimed model redrawn over everything, which also marks the pixels it covers (`PropLayer::set_target`).
    target_fill: wgpu::RenderPipeline,
    /// The same mark with no colour, for a model that hides behind what stands in front of it.
    target_mask: wgpu::RenderPipeline,
    /// Widens the mark: a shifted copy with no colour.
    target_widen: wgpu::RenderPipeline,
    /// The thin white outline of the aimed block's props: a shifted copy, seen only off the mark.
    target_ring: wgpu::RenderPipeline,
    colours: wgpu::Buffer,
    bind: wgpu::BindGroup,
    /// The slot of each prop id that is highlighted, by prop id; empty when nothing is.
    slot: Vec<Option<u16>>,
    /// The aimed block's cells, when its props are outlined.
    target: Option<([i32; 3], Option<[i32; 3]>)>,
    target_through: bool,
}

/// The parts of the highlight look to draw: the outline, the glint, or both (the enchant look's Options).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HighlightParts {
    pub outline: bool,
    pub glint: bool,
}

/// Turns a list of `(prop id, rgba)` into the slot table and the slot colours. A prop id listed twice keeps its last
/// colour; ids past `HL_SLOTS` distinct ones are dropped. No GPU, so it is tested on its own.
fn highlight_slots(list: &[(u32, [u8; 4])]) -> (Vec<Option<u16>>, Vec<[u8; 4]>) {
    let mut slot: Vec<Option<u16>> = Vec::new();
    let mut colours: Vec<[u8; 4]> = Vec::new();
    for &(prop, rgba) in list {
        let i = prop as usize;
        if slot.len() <= i {
            slot.resize(i + 1, None);
        }
        match slot[i] {
            Some(k) => colours[usize::from(k)] = rgba,
            None if colours.len() < HL_SLOTS => {
                slot[i] = Some(colours.len() as u16);
                colours.push(rgba);
            }
            None => {}
        }
    }
    (slot, colours)
}

impl PropLayer {
    /// Builds the pipeline and uploads every mesh of `lib`. `format` and `depth_format` must match the pass
    /// the layer draws into. `prelude` is WGSL put in front of the props shader: it must declare the `Globals`
    /// struct (`globals_bytes` long) at group 0 binding 0 as `g`, and the light and fog functions the shader calls
    /// (`ambient_sky`, `ambient_ground`, `light_color`, `season_albedo`, `sky_fog`). `shadow_layout` is the
    /// layout of the sun's shadow map (a depth texture and a comparison sampler, fragment stage, group 1).
    pub fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        depth_format: wgpu::TextureFormat,
        lib: &Library,
        prelude: &str,
        globals_bytes: usize,
        shadow_layout: &wgpu::BindGroupLayout,
    ) -> Self {
        let mut gpu = Vec::new();
        let mut indices: Vec<u16> = Vec::new();
        for m in 0..lib.mesh_count() {
            let q = lib.mesh(m);
            gpu.extend(q.verts.iter().map(|&p| GpuVert::from(p)));
            indices.extend_from_slice(&q.indices);
        }
        if gpu.is_empty() {
            gpu.push(GpuVert::zeroed()); // a zero-size buffer is refused; nothing draws it anyway
        }
        if indices.is_empty() {
            indices.push(0);
        }
        if indices.len() % 2 == 1 {
            indices.push(0); // keep the index buffer a whole number of 4-byte words
        }
        let verts = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("props vertices"),
            contents: bytemuck::cast_slice(&gpu),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let indices = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("props indices"),
            contents: bytemuck::cast_slice(&indices),
            usage: wgpu::BufferUsages::INDEX,
        });

        let globals = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("props globals"),
            size: globals_bytes as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("props globals layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let globals_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("props globals"),
            layout: &group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: globals.as_entire_binding(),
            }],
        });

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("fine props"),
            source: wgpu::ShaderSource::Wgsl(
                format!("{prelude}\n{}", include_str!("fine.wgsl")).into(),
            ),
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("fine props"),
            bind_group_layouts: &[Some(&group_layout), Some(shadow_layout)],
            immediate_size: 0,
        });
        let vertex_attrs = wgpu::vertex_attr_array![0 => Uint8x4, 1 => Unorm8x4];
        let origin_attrs = wgpu::vertex_attr_array![2 => Float32x4, 3 => Float32x4, 4 => Float32];
        let buffers = [
            Some(wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<GpuVert>() as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &vertex_attrs,
            }),
            Some(wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<Origin>() as u64,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &origin_attrs,
            }),
        ];
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("fine props"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_prop"),
                buffers: &buffers,
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_prop"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            // Props are thin and seen from both sides: no culling.
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: depth_format,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::LessEqual),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });

        let hl = Highlights::new(
            device,
            format,
            depth_format,
            &shader,
            &group_layout,
            shadow_layout,
            &buffers,
        );

        Self {
            pipeline,
            globals,
            globals_bg,
            verts,
            indices,
            plan: Plan::new(lib),
            chunks: HashMap::new(),
            pending: HashMap::new(),
            traits: Vec::new(),
            heavy: Vec::new(),
            globals_bytes,
            hl,
        }
    }

    /// Sets which prop ids are highlighted and in what colour (rgb, and the strongest alpha). Every placed copy of a
    /// listed id, in every chunk, near and far, takes the outline and the glint. An empty list turns highlights off.
    pub fn set_highlights(&mut self, queue: &wgpu::Queue, list: &[(u32, [u8; 4])]) {
        let (slot, colours) = highlight_slots(list);
        let mut bytes = vec![0u8; colours.len() * HL_SLOT as usize];
        for (k, c) in colours.iter().enumerate() {
            let v: [f32; 4] = c.map(|b| f32::from(b) / 255.0);
            bytes[k * HL_SLOT as usize..k * HL_SLOT as usize + 16]
                .copy_from_slice(bytemuck::cast_slice(&v));
        }
        if !bytes.is_empty() {
            queue.write_buffer(&self.hl.colours, 0, &bytes);
        }
        self.hl.slot = if colours.is_empty() { Vec::new() } else { slot };
    }

    /// Outlines the props standing in the cell `a` (and `b`, the other half of a two-cell block) with a thin white
    /// line, or turns it off with `None`. This is the aimed block's outline: one line round the model's own
    /// silhouette, where a cube gets its box. `through` shows it through whatever stands in front. `screen` is the
    /// picture's size in pixels.
    pub fn set_target(
        &mut self,
        queue: &wgpu::Queue,
        cells: Option<([i32; 3], Option<[i32; 3]>)>,
        through: bool,
        screen: [u32; 2],
    ) {
        self.hl.target = cells;
        self.hl.target_through = through;
        let Some((a, b)) = cells else { return };
        let cell = |c: Option<[i32; 3]>| {
            c.map_or([0.0; 4], |c| [c[0] as f32, c[1] as f32, c[2] as f32, 1.0])
        };
        let px = target_line_px(screen[1]);
        let [w, h] = screen.map(|n| n.max(1) as f32);
        // Eight slots that widen the mark by one width, then eight that draw the line at two.
        let line = if through { 1.0 } else { 0.0 };
        for (ring, (reach, kind)) in [(1.0, 2.0), (2.0, line)].into_iter().enumerate() {
            for (k, [dx, dy]) in HL_DIRS.into_iter().enumerate() {
                // Clip space is two units across the picture.
                let shift = [
                    dx * reach * px * 2.0 / w,
                    dy * reach * px * 2.0 / h,
                    kind,
                    0.0,
                ];
                let v: [[f32; 4]; 4] = [[1.0; 4], cell(Some(a)), cell(b), shift];
                queue.write_buffer(
                    &self.hl.colours,
                    (HL_SLOTS + ring * HL_DIRS.len() + k) as u64 * HL_SLOT,
                    bytemuck::cast_slice(&v),
                );
            }
        }
    }

    /// Draws the aimed block's outline (`set_target`), after `draw` and after everything else that reads the depth:
    /// it leaves the aimed model's pixels marked at the near plane. Returns the draw calls made.
    pub fn draw_target<'a>(
        &'a self,
        pass: &mut wgpu::RenderPass<'a>,
        shadow: &'a wgpu::BindGroup,
    ) -> u32 {
        let Some((a, b)) = self.hl.target else {
            return 0;
        };
        // The aimed block is within reach, so its full-detail instances are the ones on screen.
        let mut found: Vec<(&wgpu::Buffer, plan::Span, u32)> = Vec::new();
        let spans = self.plan.spans();
        for (key, runs) in self.plan.near_runs() {
            let Some(chunk) = self.chunks.get(key) else {
                continue;
            };
            for run in runs {
                for i in run.start..run.start + run.count {
                    let cell = chunk.cells[i as usize];
                    let s = spans[mesh_index(run.prop, false)];
                    if (cell == a || Some(cell) == b) && s.index_count > 0 {
                        found.push((&chunk.origins, s, i));
                    }
                }
            }
        }
        if found.is_empty() {
            return 0;
        }
        pass.set_bind_group(0, &self.globals_bg, &[]);
        pass.set_bind_group(1, shadow, &[]);
        pass.set_vertex_buffer(0, self.verts.slice(..));
        pass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint16);
        let mark = if self.hl.target_through {
            &self.hl.target_fill
        } else {
            &self.hl.target_mask
        };
        // The whole mark first, then its widening, then the line round it.
        let n = HL_DIRS.len();
        let passes = std::iter::once((mark, 0))
            .chain((0..n).map(|k| (&self.hl.target_widen, k)))
            .chain((n..2 * n).map(|k| (&self.hl.target_ring, k)));
        let mut calls = 0;
        for (pipe, k) in passes {
            pass.set_pipeline(pipe);
            pass.set_bind_group(2, &self.hl.bind, &[(HL_SLOTS + k) as u32 * HL_SLOT as u32]);
            for &(origins, s, i) in &found {
                pass.set_vertex_buffer(1, origins.slice(..));
                pass.draw_indexed(
                    s.first_index..s.first_index + s.index_count,
                    s.base_vertex,
                    i..i + 1,
                );
                calls += 1;
            }
        }
        calls
    }

    /// Whether any prop id is highlighted.
    pub fn has_highlights(&self) -> bool {
        !self.hl.slot.is_empty()
    }

    /// Draws the outline and then the glint over every highlighted prop in range, in the caller's pass, after `draw`
    /// (it reads the depth the props wrote). Uses the globals `draw` was given. Returns the draw calls made.
    pub fn draw_highlights<'a>(
        &'a self,
        pass: &mut wgpu::RenderPass<'a>,
        cam: [f32; 3],
        lod: Lod,
        shadow: &'a wgpu::BindGroup,
        parts: HighlightParts,
    ) -> u32 {
        if self.hl.slot.is_empty() || !(parts.outline || parts.glint) {
            return 0;
        }
        let mut calls = 0;
        for (on, pipe) in [(parts.outline, &self.hl.rim), (parts.glint, &self.hl.glint)] {
            if !on {
                continue;
            }
            pass.set_pipeline(pipe);
            pass.set_bind_group(0, &self.globals_bg, &[]);
            pass.set_bind_group(1, shadow, &[]);
            pass.set_vertex_buffer(0, self.verts.slice(..));
            pass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint16);
            calls += self.for_each_highlighted_run(cam, lod, |slot, offset, buf, span, run| {
                pass.set_bind_group(2, &self.hl.bind, &[slot as u32 * HL_SLOT as u32]);
                pass.set_vertex_buffer(1, buf.slice(offset..));
                pass.draw_indexed(span, run.0 as i32, run.1);
            });
        }
        calls
    }

    /// For a diagnostic, see `Plan::census`, counting the highlighted prop ids.
    pub fn highlight_census(&self, cam: [f32; 3], lod: Lod) -> (usize, usize, u32, u32, f32) {
        self.plan.census(cam, lod, |p| {
            matches!(self.hl.slot.get(p as usize), Some(Some(_)))
        })
    }

    /// Calls `f` for each run of a highlighted prop id in the visible chunks: its slot, the instance buffer and offset,
    /// the index range, and (base vertex, instance range). The same detail choice as `draw`.
    fn for_each_highlighted_run<'a>(
        &'a self,
        cam: [f32; 3],
        lod: Lod,
        mut f: impl FnMut(u16, u64, &'a wgpu::Buffer, std::ops::Range<u32>, (u32, std::ops::Range<u32>)),
    ) -> u32 {
        let spans = self.plan.spans();
        let mut calls = 0;
        for (planned, far) in self.plan.visible(cam, lod) {
            let Some(chunk) = self.chunks.get(&planned.key) else {
                continue;
            };
            let (offset, runs) = if far {
                (chunk.far_offset, &planned.far_runs)
            } else {
                (0, &planned.runs)
            };
            let thin = !far
                && !self.heavy.is_empty()
                && distance_to_box(cam, planned.min, planned.max) > heavy_near();
            for run in runs {
                let Some(Some(slot)) = self.hl.slot.get(run.prop as usize).copied() else {
                    continue;
                };
                let half =
                    far || (thin && self.heavy.get(run.prop as usize).copied().unwrap_or(false));
                let s = spans[mesh_index(run.prop, half)];
                if s.index_count == 0 {
                    continue;
                }
                f(
                    slot,
                    offset,
                    &chunk.origins,
                    s.first_index..s.first_index + s.index_count,
                    (s.base_vertex as u32, run.start..run.start + run.count),
                );
                calls += 1;
            }
        }
        calls
    }

    /// Writes the globals for this frame. `bytes` must be the `globals_bytes` the layer was made with.
    pub fn write_globals(&self, queue: &wgpu::Queue, bytes: &[u8]) {
        assert_eq!(
            bytes.len(),
            self.globals_bytes,
            "globals must match the block shader's layout"
        );
        queue.write_buffer(&self.globals, 0, bytes);
    }

    /// Sets the props of one chunk. `min` and `max` are the chunk's box in block units. Replaces any earlier
    /// set under the same key. An empty list removes the chunk.
    pub fn set_chunk(
        &mut self,
        device: &wgpu::Device,
        key: [i32; 3],
        min: [f32; 3],
        max: [f32; 3],
        props: &[Prop],
        light: &HashMap<[i32; 3], u16>,
    ) {
        if props.is_empty() {
            self.remove_chunk(key);
            return;
        }
        let lay = plan::layout(props);
        self.plan.set_chunk(key, min, max, &lay);
        let far_offset = (lay.sorted.len() * std::mem::size_of::<Origin>()) as u64;
        let all: Vec<Prop> = lay.sorted.iter().chain(lay.far.iter()).copied().collect();
        let chunk = Chunk {
            origins: origin_buffer(device, "props instances", &all, &self.traits, light),
            far_offset,
            cells: lay.sorted.iter().map(|p| [p.x, p.y, p.z]).collect(),
        };
        self.chunks.insert(key, chunk);
    }

    /// Sets how each library prop (by prop id) reacts to the world. Call before chunks are set; chunks already
    /// uploaded keep the old values.
    pub fn set_traits(&mut self, traits: &[PropTraits]) {
        self.traits = traits.iter().map(|t| t.packed()).collect();
        self.heavy = traits.iter().map(|t| t.heavy).collect();
    }

    /// Queues a chunk's props to be uploaded by `pump`, so a burst of chunks does not stall one frame.
    pub fn queue_chunk(
        &mut self,
        key: [i32; 3],
        min: [f32; 3],
        max: [f32; 3],
        props: Vec<Prop>,
        light: HashMap<[i32; 3], u16>,
    ) {
        self.pending.insert(key, (min, max, props, light));
    }

    /// Uploads queued chunks until `budget` has passed (always at least one). Returns how many are left.
    pub fn pump(&mut self, device: &wgpu::Device, budget: std::time::Duration) -> usize {
        let start = std::time::Instant::now();
        let mut done = 0;
        while let Some(key) = self.pending.keys().next().copied() {
            if done > 0 && start.elapsed() >= budget {
                break;
            }
            let (min, max, props, light) = self.pending.remove(&key).unwrap();
            self.set_chunk(device, key, min, max, &props, &light);
            done += 1;
        }
        self.pending.len()
    }

    pub fn remove_chunk(&mut self, key: [i32; 3]) {
        self.pending.remove(&key);
        self.plan.remove_chunk(key);
        self.chunks.remove(&key);
    }

    /// Forgets every chunk, for a new world.
    pub fn clear(&mut self) {
        self.pending.clear();
        let keys: Vec<[i32; 3]> = self.chunks.keys().copied().collect();
        for k in keys {
            self.remove_chunk(k);
        }
    }

    pub fn chunk_count(&self) -> usize {
        self.chunks.len()
    }

    /// The cost of the next frame from `cam`, with the far density step on or off.
    pub fn cost(&self, cam: [f32; 3], lod: Lod, far_density: bool) -> Cost {
        self.plan.cost(cam, lod, far_density)
    }

    /// Draws every chunk in range of the camera, at the detail its distance asks for.
    pub fn draw<'a>(
        &'a self,
        pass: &mut wgpu::RenderPass<'a>,
        cam: [f32; 3],
        lod: Lod,
        shadow: &'a wgpu::BindGroup,
    ) {
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.globals_bg, &[]);
        pass.set_bind_group(1, shadow, &[]);
        pass.set_vertex_buffer(0, self.verts.slice(..));
        pass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint16);
        let spans = self.plan.spans();
        let (mut insts, mut tris) = (0u64, 0u64);
        for (planned, far) in self.plan.visible(cam, lod) {
            let Some(chunk) = self.chunks.get(&planned.key) else {
                continue;
            };
            let (offset, runs) = if far {
                (chunk.far_offset, &planned.far_runs)
            } else {
                (0, &planned.runs)
            };
            pass.set_vertex_buffer(1, chunk.origins.slice(offset..));
            // Heavy props thin out sooner than the rest of the chunk (see `PropTraits::heavy`).
            let thin = !far
                && !self.heavy.is_empty()
                && distance_to_box(cam, planned.min, planned.max) > heavy_near();
            for run in runs {
                let half =
                    far || (thin && self.heavy.get(run.prop as usize).copied().unwrap_or(false));
                let s = spans[mesh_index(run.prop, half)];
                if s.index_count == 0 {
                    continue;
                }
                tris += u64::from(s.index_count / 3) * u64::from(run.count);
                insts += u64::from(run.count);
                pass.draw_indexed(
                    s.first_index..s.first_index + s.index_count,
                    s.base_vertex,
                    run.start..run.start + run.count,
                );
            }
        }
        report_draw(insts, tris);
    }
}

impl Highlights {
    #[allow(clippy::too_many_arguments)]
    fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        depth_format: wgpu::TextureFormat,
        shader: &wgpu::ShaderModule,
        globals_layout: &wgpu::BindGroupLayout,
        shadow_layout: &wgpu::BindGroupLayout,
        buffers: &[Option<wgpu::VertexBufferLayout>],
    ) -> Self {
        let colours = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("props highlight colours"),
            // The slots after the colours are the aimed block's outline: two rings of one a direction.
            size: HL_SLOT * (HL_SLOTS + 2 * HL_DIRS.len()) as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("props highlight layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: true,
                    min_binding_size: wgpu::BufferSize::new(HL_BYTES),
                },
                count: None,
            }],
        });
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("props highlight"),
            layout: &layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &colours,
                    offset: 0,
                    size: wgpu::BufferSize::new(HL_BYTES),
                }),
            }],
        });
        let pipe_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("props highlight"),
            bind_group_layouts: &[Some(globals_layout), Some(shadow_layout), Some(&layout)],
            immediate_size: 0,
        });
        let make = |label: &str,
                    vs: &str,
                    fs: &str,
                    compare: wgpu::CompareFunction,
                    blend: Option<wgpu::BlendState>,
                    write: bool| {
            let colour = if label.starts_with("props target mask") {
                wgpu::ColorWrites::empty()
            } else {
                wgpu::ColorWrites::ALL
            };
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&pipe_layout),
                vertex: wgpu::VertexState {
                    module: shader,
                    entry_point: Some(vs),
                    buffers,
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: shader,
                    entry_point: Some(fs),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend,
                        write_mask: colour,
                    })],
                    compilation_options: Default::default(),
                }),
                primitive: wgpu::PrimitiveState::default(),
                // Tested against the world, never written: the passes add colour, not shape.
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: depth_format,
                    depth_write_enabled: Some(write),
                    depth_compare: Some(compare),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        Self {
            rim: make(
                "props highlight rim",
                "vs_hl_rim",
                "fs_hl_rim",
                wgpu::CompareFunction::Less,
                Some(wgpu::BlendState::ALPHA_BLENDING),
                false,
            ),
            glint: make(
                "props highlight glint",
                "vs_hl_glint",
                "fs_hl_glint",
                wgpu::CompareFunction::LessEqual,
                Some(wgpu::BlendState::ALPHA_BLENDING),
                false,
            ),
            target_fill: make(
                "props target model",
                "vs_prop_target",
                "fs_prop",
                wgpu::CompareFunction::LessEqual,
                None,
                true,
            ),
            target_mask: make(
                "props target mask",
                "vs_prop_target",
                "fs_prop",
                wgpu::CompareFunction::LessEqual,
                None,
                true,
            ),
            target_widen: make(
                "props target mask widen",
                "vs_hl_target",
                "fs_hl_rim",
                wgpu::CompareFunction::LessEqual,
                None,
                true,
            ),
            target_ring: make(
                "props target outline",
                "vs_hl_target",
                "fs_hl_rim",
                wgpu::CompareFunction::Less,
                Some(wgpu::BlendState::ALPHA_BLENDING),
                false,
            ),
            colours,
            bind,
            slot: Vec::new(),
            target: None,
            target_through: true,
        }
    }
}

/// `TERRANE_PROP_STATS=1` prints, about once a second, the prop instances and triangles one frame submitted, so an A/B
/// of a plant switch can be read in counts and not only in milliseconds (the F3 triangle counter leaves props out).
fn report_draw(insts: u64, tris: u64) {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    if !*ON.get_or_init(|| std::env::var("TERRANE_PROP_STATS").is_ok_and(|v| v != "0")) {
        return;
    }
    if N.fetch_add(1, std::sync::atomic::Ordering::Relaxed) % 60 == 0 {
        eprintln!("prop stats: {insts} instances, {tris} triangles");
    }
}

/// One instance per prop: its cell, its traits, and its placement. A prop at the identity placement gets `xf` of
/// zero, so the shader skips its transform and draws it exactly as before. Any other placement sends
/// `[dx, dz, turn, scale]`, which `fine.wgsl` reads as the offset, turn and size (negative scale mirrors).
/// One prop's per-instance tag from the mesher: the baked block light (`None` when not baked) and the six sides of its
/// cell that a solid block touches (bit 0 +x, 1 -x, 2 +y, 3 -y, 4 +z, 5 -z). Zero means unbaked and open on every side.
pub fn tag(light: Option<u8>, sides: u8) -> u16 {
    light.map_or(0, |l| u16::from(l.min(15)) | 16) | u16::from(sides & 63) << 8
}

/// The two halves of a `tag`.
pub fn untag(t: u16) -> (Option<u8>, u8) {
    (
        (t & 16 != 0).then_some((t & 15) as u8),
        ((t >> 8) & 63) as u8,
    )
}

fn origin_values(props: &[Prop], traits: &[f32], light: &HashMap<[i32; 3], u16>) -> Vec<Origin> {
    props
        .iter()
        .map(|p| {
            let (baked, sides) = untag(light.get(&[p.x, p.y, p.z]).copied().unwrap_or(0));
            // The block-light part is in 0 to 1; the sides part rides above it as 2 * mask (decoded in `vs_prop`).
            let light = baked.map_or(0.0, |l| (l as f32 + 1.0) / 16.0) + 2.0 * f32::from(sides);
            let place = p.place;
            debug_assert!(place.scale != 0.0, "a prop needs a non-zero scale");
            // `dy` moves the anchor, so the shader needs no new field for it.
            let anchor_y = p.y as f32 + place.dy;
            let xf = if place == Place::IDENTITY {
                [0.0; 4]
            } else {
                [place.dx, place.dz, place.turn, place.scale]
            };
            Origin {
                p: [p.x as f32, anchor_y, p.z as f32],
                traits: traits.get(p.prop as usize).copied().unwrap_or(0.0),
                xf,
                light,
            }
        })
        .collect()
}

fn origin_buffer(
    device: &wgpu::Device,
    label: &str,
    props: &[Prop],
    traits: &[f32],
    light: &HashMap<[i32; 3], u16>,
) -> wgpu::Buffer {
    let origins = origin_values(props, traits, light);
    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some(label),
        contents: bytemuck::cast_slice(&origins),
        usage: wgpu::BufferUsages::VERTEX,
    })
}

#[cfg(test)]
mod tests {
    use terrane_core::fine::{Prop, QUANT};

    /// The shader must parse and validate with the naga that wgpu 24 uses. No GPU needed.
    #[test]
    fn shader_parses_and_validates() {
        let module = naga::front::wgsl::parse_str(&format!(
            "{}\n{}",
            include_str!("../../terrane_app/src/atmosphere.wgsl"),
            include_str!("fine.wgsl")
        ))
        .expect("fine.wgsl does not parse");
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::empty(),
        )
        .validate(&module)
        .expect("fine.wgsl does not validate");
        let names: Vec<&str> = module
            .entry_points
            .iter()
            .map(|e| e.name.as_str())
            .collect();
        assert!(names.contains(&"vs_prop") && names.contains(&"fs_prop"));
        for e in [
            "vs_hl_rim",
            "fs_hl_rim",
            "vs_hl_glint",
            "fs_hl_glint",
            "vs_prop_target",
            "vs_hl_target",
        ] {
            assert!(names.contains(&e), "{e} missing");
        }
    }

    #[test]
    fn highlight_slots_give_each_prop_one_colour() {
        let (slot, colours) =
            super::highlight_slots(&[(3, [1, 2, 3, 4]), (7, [9; 4]), (3, [5; 4])]);
        assert_eq!(slot.len(), 8);
        assert_eq!(slot[3], Some(0));
        assert_eq!(slot[7], Some(1));
        assert_eq!(slot[0], None);
        // A repeated id keeps one slot and takes its last colour.
        assert_eq!(colours, vec![[5; 4], [9; 4]]);
        let many: Vec<(u32, [u8; 4])> = (0..super::HL_SLOTS as u32 + 10)
            .map(|i| (i, [1; 4]))
            .collect();
        let (slot, colours) = super::highlight_slots(&many);
        assert_eq!(colours.len(), super::HL_SLOTS);
        assert_eq!(slot[super::HL_SLOTS], None);
    }

    /// The vertex is the 8 bytes the layout declares, and the quantum is one the grids divide.
    #[test]
    fn vertex_is_eight_bytes_and_the_quantum_is_exact() {
        assert_eq!(std::mem::size_of::<super::GpuVert>(), 8);
        for grid in [5.0f32, 10.0, 20.0] {
            for k in 0..=grid as i32 {
                let p = k as f32 / grid;
                assert_eq!((p * QUANT).round() / QUANT, p);
            }
        }
    }

    #[test]
    fn origin_is_two_vec4s_and_a_float_and_an_untransformed_prop_has_no_placement() {
        // The shader reads the instance as two vec4s (locations 2 and 3) and one f32 (location 4, the baked light).
        // An untransformed prop has xf.w = 0, so `vs_prop` skips its transform and a plant draws exactly as before.
        assert_eq!(std::mem::size_of::<super::Origin>(), 36);
        let o = super::origin_values(
            &[Prop::at(3, 4, 5, 0)],
            &[0.5],
            &std::collections::HashMap::new(),
        );
        assert_eq!(o[0].xf, [0.0; 4]);
        assert_eq!(o[0].p, [3.0, 4.0, 5.0]);
        assert_eq!(o[0].traits, 0.5);
    }

    #[test]
    fn a_tag_keeps_the_baked_light_and_the_touching_sides_apart() {
        use super::{tag, untag};
        assert_eq!(untag(0), (None, 0));
        assert_eq!(untag(tag(None, 0b101010)), (None, 0b101010));
        assert_eq!(untag(tag(Some(0), 0)), (Some(0), 0));
        assert_eq!(untag(tag(Some(15), 63)), (Some(15), 63));
        // The sides ride above the light part in the instance's float (2 * mask), so a shader splits them exactly.
        let mut light = std::collections::HashMap::new();
        light.insert([1, 2, 3], tag(Some(7), 0b100001));
        let o = super::origin_values(&[Prop::at(1, 2, 3, 0)], &[0.0], &light);
        assert_eq!(o[0].light, 8.0 / 16.0 + 2.0 * 33.0);
        // An untagged prop (every plant) keeps its light at 0, as it was.
        let o = super::origin_values(&[Prop::at(9, 9, 9, 0)], &[0.0], &light);
        assert_eq!(o[0].light, 0.0);
    }

    #[test]
    fn placed_prop_sends_its_offset_turn_and_scale() {
        // Two props in one cell, one moved and turned, one mirrored: each keeps its own placement.
        let a = Prop {
            place: terrane_core::fine::Place {
                dx: 0.25,
                dz: 0.75,
                turn: 1.5,
                scale: 0.8,
                dy: 0.0,
            },
            ..Prop::at(7, 0, 9, 0)
        };
        let b = Prop {
            place: terrane_core::fine::Place {
                dx: 0.5,
                dz: 0.5,
                turn: 0.0,
                scale: -1.0,
                dy: 0.0,
            },
            ..Prop::at(7, 0, 9, 0)
        };
        let o = super::origin_values(&[a, b], &[0.0], &std::collections::HashMap::new());
        assert_eq!(o[0].p, [7.0, 0.0, 9.0]);
        assert_eq!(o[0].xf, [0.25, 0.75, 1.5, 0.8]);
        assert_eq!(o[1].xf, [0.5, 0.5, 0.0, -1.0]);
        // The identity is the only placement that leaves the shader's transform off.
        assert_eq!(
            super::origin_values(
                &[Prop::at(0, 0, 0, 0)],
                &[0.0],
                &std::collections::HashMap::new()
            )[0]
            .xf,
            [0.0; 4]
        );
    }
}
