//! GPU-instanced item drops (on by default; `TERRANE_GPU_DROPS=0` goes back to building them on the CPU).
//!
//! With it off, `actor::Frame` turns every lying item's model, rim, halo and glint into triangles each frame and uploads
//! them all: a heap of a few dozen voxel items is about 300,000 vertices (10 MB) a frame. With it on, each item's mesh
//! goes to the GPU once, in model units, and a frame sends only one small record per part of each drop. The vertex
//! shader (`vs_drop` in actor.wgsl) does the sums the CPU did: place the model, grow a rim or halo shell, keep only the
//! faces turned away from (or towards) the eye, and push a rim behind the model. `fs_actor` is unchanged.
//!
//! Body faces are solid and draw with the solid actors before the water. The other parts are see-through and draw
//! after it, one draw call each, at the same place among the other see-through triangles (shadows, pools of light) as
//! the CPU path wrote them, so they blend the same way.
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};
use std::collections::HashMap;
use std::ops::Range;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

/// Whether drops are instanced on the GPU (default yes; `TERRANE_GPU_DROPS=0` or `off` turns it off).
pub fn on() -> bool {
    // Unit tests read the CPU triangles in `Frame::world`, so they keep the CPU path.
    if cfg!(test) {
        return false;
    }
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        std::env::var("TERRANE_GPU_DROPS")
            .map(|v| v != "0" && v != "off")
            .unwrap_or(true)
    })
}

/// One face corner of an item mesh, in model units.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, PartialEq)]
pub struct DropVert {
    /// The corner before any growth, and its kind (lit or glowing).
    pub pos: [f32; 4],
    /// The face's unit normal.
    pub nrm: [f32; 3],
    pub rgba: [u8; 4],
    /// Which way the corner moves when its box grows: -1, 0 or 1 on each axis (snorm).
    pub grow: [i8; 4],
    /// The middle of the face before any growth.
    pub centre: [f32; 3],
}

const VERT_BYTES: u64 = std::mem::size_of::<DropVert>() as u64;

/// Which faces of a part are kept, by the way they face the eye.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Keep {
    All,
    /// Faces turned towards the eye.
    Front,
    /// Faces turned away from the eye: an outline or halo shell.
    Back,
}

/// How one part is drawn, as the shader reads it.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct PartGpu {
    model: [f32; 16],
    /// The part's colour and alpha; used where `mode.y` says so.
    rgba: [f32; 4],
    /// The eye, then how far the shell grows in model units.
    eye_grow: [f32; 4],
    /// How far the shell is pushed away from the eye (blocks), the kind to use (0 = the vertex's own), which faces to
    /// keep (0 all, 1 front, 2 back), and unused.
    mode: [f32; 4],
}

impl PartGpu {
    pub fn new(model: Mat4, eye: Vec3, keep: Keep) -> PartGpu {
        let keep = match keep {
            Keep::All => 0.0,
            Keep::Front => 1.0,
            Keep::Back => 2.0,
        };
        PartGpu {
            model: model.to_cols_array(),
            rgba: [0.0; 4],
            eye_grow: [eye.x, eye.y, eye.z, 0.0],
            mode: [0.0, 0.0, keep, 0.0],
        }
    }

    /// A shell grown by `grow` model units, pushed `far` blocks back, all in `rgb` at `alpha` with the shader kind `kind`.
    pub fn shell(mut self, grow: f32, far: f32, kind: f32, rgb: [u8; 3], alpha: u8) -> PartGpu {
        let [r, g, b] = rgb.map(|v| f32::from(v) / 255.0);
        self.rgba = [r, g, b, f32::from(alpha) / 255.0];
        self.eye_grow[3] = grow;
        self.mode[0] = far;
        self.mode[1] = kind;
        self
    }
}

const PART_BYTES: u64 = std::mem::size_of::<PartGpu>() as u64;

/// An item's faces for the GPU, built once with the item's drop mesh. Each part is a run of `verts`.
#[derive(Clone)]
pub struct Mesh {
    id: u32,
    verts: Arc<[DropVert]>,
    pub body: Range<u32>,
    pub clear: Range<u32>,
    pub shell: Range<u32>,
    pub glint: Range<u32>,
}

impl Mesh {
    pub fn new(parts: [Vec<DropVert>; 4]) -> Mesh {
        static NEXT: AtomicU32 = AtomicU32::new(1);
        let mut verts = Vec::with_capacity(parts.iter().map(Vec::len).sum());
        let [body, clear, shell, glint] = parts.map(|p| {
            let start = verts.len() as u32;
            verts.extend(p);
            start..verts.len() as u32
        });
        Mesh {
            id: NEXT.fetch_add(1, Ordering::Relaxed),
            verts: verts.into(),
            body,
            clear,
            shell,
            glint,
        }
    }
}

/// One part of one drop this frame.
pub struct Draw {
    pub mesh: Mesh,
    pub range: Range<u32>,
    pub part: PartGpu,
    /// Solid parts draw before the water.
    pub solid: bool,
    /// How many `Frame::world` vertices were written before this part: where a see-through part blends.
    pub at: usize,
}

/// Frames a cached mesh may go unused before its buffer is freed.
const IDLE_FRAMES: u64 = 600;

struct Cached {
    buffer: wgpu::Buffer,
    used: u64,
}

/// The GPU side: the pipeline, the parts' storage buffer and the cache of item meshes.
pub struct Drops {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    parts: wgpu::Buffer,
    capacity: u64,
    bind: wgpu::BindGroup,
    meshes: HashMap<u32, Cached>,
    /// This frame's solid and see-through draws: mesh id, vertex run and part index.
    solid: Vec<(u32, Range<u32>, u32)>,
    clear: Vec<(u32, Range<u32>, u32)>,
    /// For each of `clear`: where it sits in the world vertices, then (after `place`) among the see-through ones.
    cuts: Vec<usize>,
    staging: Vec<PartGpu>,
    frame: u64,
}

impl Drops {
    pub fn new(
        device: &wgpu::Device,
        shader: &wgpu::ShaderModule,
        groups: [&wgpu::BindGroupLayout; 2],
        target: wgpu::ColorTargetState,
        depth: wgpu::TextureFormat,
    ) -> Drops {
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("drop parts"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("drops"),
            bind_group_layouts: &[Some(groups[0]), Some(groups[1]), Some(&layout)],
            immediate_size: 0,
        });
        let vertex = wgpu::VertexBufferLayout {
            array_stride: VERT_BYTES,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &wgpu::vertex_attr_array![
                0 => Float32x4, 1 => Float32x3, 2 => Unorm8x4, 3 => Snorm8x4, 4 => Float32x3
            ],
        };
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("actor drops"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: Some("vs_drop"),
                buffers: &[Some(vertex)],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: shader,
                entry_point: Some("fs_actor"),
                targets: &[Some(target)],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState {
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: depth,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        let capacity = 256 * PART_BYTES;
        let parts = Self::parts_buffer(device, capacity);
        let bind = Self::bind(device, &layout, &parts);
        Drops {
            pipeline,
            layout,
            parts,
            capacity,
            bind,
            meshes: HashMap::new(),
            solid: Vec::new(),
            clear: Vec::new(),
            cuts: Vec::new(),
            staging: Vec::new(),
            frame: 0,
        }
    }

    fn parts_buffer(device: &wgpu::Device, size: u64) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("drop parts"),
            size,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    fn bind(
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        buffer: &wgpu::Buffer,
    ) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("drop parts"),
            layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 2,
                resource: buffer.as_entire_binding(),
            }],
        })
    }

    /// Sends this frame's part records, and the mesh of any item not seen before.
    pub fn upload(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, draws: &[Draw]) {
        use wgpu::util::DeviceExt;
        self.frame += 1;
        let frame = self.frame;
        self.solid.clear();
        self.clear.clear();
        self.cuts.clear();
        self.staging.clear();
        for d in draws {
            if d.range.is_empty() {
                continue;
            }
            self.meshes
                .entry(d.mesh.id)
                .or_insert_with(|| Cached {
                    buffer: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                        label: Some("drop mesh"),
                        contents: bytemuck::cast_slice(&d.mesh.verts),
                        usage: wgpu::BufferUsages::VERTEX,
                    }),
                    used: frame,
                })
                .used = frame;
            let list = if d.solid {
                &mut self.solid
            } else {
                self.cuts.push(d.at);
                &mut self.clear
            };
            list.push((d.mesh.id, d.range.clone(), self.staging.len() as u32));
            self.staging.push(d.part);
        }
        self.meshes.retain(|_, c| frame - c.used < IDLE_FRAMES);
        if self.staging.is_empty() {
            return;
        }
        let need = self.staging.len() as u64 * PART_BYTES;
        if need > self.capacity {
            self.capacity = need.next_power_of_two();
            self.parts = Self::parts_buffer(device, self.capacity);
            self.bind = Self::bind(device, &self.layout, &self.parts);
        }
        queue.write_buffer(&self.parts, 0, bytemuck::cast_slice(&self.staging));
    }

    /// Turns each see-through part's place among all the world vertices into its place among the see-through ones.
    /// `see_through` says whether a triangle of `world` is one of those.
    pub fn place<V>(&mut self, world: &[V], see_through: impl Fn(&[V]) -> bool) {
        place_cuts(&mut self.cuts, world, see_through);
    }

    /// Draws the solid parts: one draw per part, its index passed as the instance.
    pub fn draw_solid<'a>(&'a self, pass: &mut wgpu::RenderPass<'a>) {
        if self.solid.is_empty() {
            return;
        }
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(2, &self.bind, &[]);
        let mut bound = 0;
        for (id, range, i) in &self.solid {
            if *id != bound {
                pass.set_vertex_buffer(0, self.meshes[id].buffer.slice(..));
                bound = *id;
            }
            pass.draw(range.clone(), *i..*i + 1);
        }
    }

    /// Draws the see-through parts, calling `others` with each run of the other see-through vertices (of `total`) that
    /// blends between two of them, and after the last. `others` must set its own pipeline and vertex buffer.
    pub fn draw_see_through<'a>(
        &'a self,
        pass: &mut wgpu::RenderPass<'a>,
        total: u32,
        others: impl Fn(&mut wgpu::RenderPass<'a>, Range<u32>),
    ) {
        let mut done = 0;
        let mut ours = false;
        for ((id, range, i), cut) in self.clear.iter().zip(&self.cuts) {
            let cut = (*cut as u32).min(total);
            if cut > done {
                others(pass, done..cut);
                done = cut;
                ours = false;
            }
            if !ours {
                pass.set_pipeline(&self.pipeline);
                pass.set_bind_group(2, &self.bind, &[]);
                ours = true;
            }
            pass.set_vertex_buffer(0, self.meshes[id].buffer.slice(..));
            pass.draw(range.clone(), *i..*i + 1);
        }
        if total > done {
            others(pass, done..total);
        }
    }
}

/// Rewrites `cuts` (rising vertex counts into `world`, three a triangle) as counts of the see-through vertices before
/// each.
fn place_cuts<V>(cuts: &mut [usize], world: &[V], see_through: impl Fn(&[V]) -> bool) {
    let mut tris = world.chunks_exact(3);
    let (mut walked, mut seen) = (0, 0);
    for cut in cuts {
        while walked < *cut {
            let Some(t) = tris.next() else { break };
            walked += 3;
            if see_through(t) {
                seen += 3;
            }
        }
        *cut = seen;
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_cut_counts_only_the_see_through_vertices_before_it() {
        // Triangles: solid, see-through, solid, see-through.
        let world = [0, 0, 0, 1, 1, 1, 0, 0, 0, 1, 1, 1];
        let mut cuts = [0, 3, 6, 6, 12];
        super::place_cuts(&mut cuts, &world, |t| t[0] == 1);
        assert_eq!(cuts, [0, 0, 3, 3, 6]);
    }
}
