//! What a frame draws, with no GPU: the mesh spans of the library, the runs of props in each chunk at each
//! detail, and the cost of a frame. Pure functions, so the cost can be counted and tested without a device.
//! `PropLayer` uses the same plan to issue its draws.
use std::collections::HashMap;
use terrane_core::fine::{band, distance_to_box, mesh_index, Band, Library, Lod, Prop};

/// Where one mesh sits in the shared vertex and index buffers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    pub first_index: u32,
    pub index_count: u32,
    pub base_vertex: i32,
    pub vertex_count: u32,
}

/// A run of instances in a chunk's buffer that all draw the same mesh.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Run {
    pub prop: u32,
    pub start: u32,
    pub count: u32,
}

/// The instance layout of one chunk: the sorted props, and the far subset, each with its runs.
pub struct Layout {
    pub sorted: Vec<Prop>,
    pub far: Vec<Prop>,
    pub runs: Vec<Run>,
    pub far_runs: Vec<Run>,
}

/// Every second instance of each prop, so the far band draws about half of them. The first of each pair is
/// kept, so which props stay is fixed per prop and does not change as the camera moves.
pub fn far_subset(sorted: &[Prop]) -> Vec<Prop> {
    let mut out = Vec::new();
    let mut last = None;
    let mut seen = 0usize;
    for p in sorted {
        if last != Some(p.prop) {
            last = Some(p.prop);
            seen = 0;
        }
        if seen & 1 == 0 {
            out.push(*p);
        }
        seen += 1;
    }
    out
}

fn runs_of(sorted: &[Prop]) -> Vec<Run> {
    let mut runs: Vec<Run> = Vec::new();
    for (i, p) in sorted.iter().enumerate() {
        if let Some(r) = runs.last_mut().filter(|r| r.prop == p.prop) {
            r.count += 1;
        } else {
            runs.push(Run {
                prop: p.prop,
                start: i as u32,
                count: 1,
            });
        }
    }
    runs
}

/// Sorts the props of a chunk by prop and works out the runs for the full and the far instance buffers.
pub fn layout(props: &[Prop]) -> Layout {
    let mut sorted = props.to_vec();
    sorted.sort_by_key(|p| p.prop);
    let far = far_subset(&sorted);
    Layout {
        runs: runs_of(&sorted),
        far_runs: runs_of(&far),
        sorted,
        far,
    }
}

/// The span of every mesh in the library, in library order. Vertex and index buffers are built in the same order.
pub fn spans_of(lib: &Library) -> Vec<Span> {
    let mut spans = Vec::with_capacity(lib.mesh_count());
    let (mut first, mut base) = (0u32, 0i32);
    for m in 0..lib.mesh_count() {
        let q = lib.mesh(m);
        let (n, v) = (q.indices.len() as u32, q.verts.len() as u32);
        spans.push(Span {
            first_index: first,
            index_count: n,
            base_vertex: base,
            vertex_count: v,
        });
        first += n;
        base += v as i32;
    }
    spans
}

/// One chunk as the plan sees it.
pub struct PlanChunk {
    pub key: [i32; 3],
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub runs: Vec<Run>,
    pub far_runs: Vec<Run>,
}

/// What a frame costs. `vertices` counts vertex-shader work, `bytes` the vertex and index data streamed for it
/// (instance data not included). Counts only: the GPU is not asked anything.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cost {
    pub chunks: usize,
    pub draws: usize,
    pub instances: usize,
    pub vertices: usize,
    pub bytes: usize,
    /// The same draws in the old layout: six 16-byte vertices a quad, no index buffer. For before-and-after numbers.
    pub legacy_vertices: usize,
    pub legacy_bytes: usize,
}

pub struct Plan {
    spans: Vec<Span>,
    chunks: HashMap<[i32; 3], PlanChunk>,
}

impl Plan {
    pub fn new(lib: &Library) -> Self {
        Self {
            spans: spans_of(lib),
            chunks: HashMap::new(),
        }
    }
    pub fn spans(&self) -> &[Span] {
        &self.spans
    }

    /// Every chunk's full-detail runs, with its key.
    pub fn near_runs(&self) -> impl Iterator<Item = (&[i32; 3], &[Run])> {
        self.chunks.iter().map(|(k, c)| (k, c.runs.as_slice()))
    }
    pub fn set_chunk(&mut self, key: [i32; 3], min: [f32; 3], max: [f32; 3], lay: &Layout) {
        if lay.sorted.is_empty() {
            self.chunks.remove(&key);
            return;
        }
        self.chunks.insert(
            key,
            PlanChunk {
                key,
                min,
                max,
                runs: lay.runs.clone(),
                far_runs: lay.far_runs.clone(),
            },
        );
    }
    pub fn remove_chunk(&mut self, key: [i32; 3]) {
        self.chunks.remove(&key);
    }
    pub fn chunk_count(&self) -> usize {
        self.chunks.len()
    }
    /// Every chunk in range of the camera, with whether it draws at far detail. Chunks beyond the far band are skipped.
    pub fn visible(
        &self,
        cam: [f32; 3],
        lod: Lod,
    ) -> impl Iterator<Item = (&PlanChunk, bool)> + '_ {
        self.chunks.values().filter_map(move |c| {
            match band(lod, distance_to_box(cam, c.min, c.max)) {
                Band::Near => Some((c, false)),
                Band::Far => Some((c, true)),
                Band::Culled => None,
            }
        })
    }
    /// For a diagnostic: (chunks held, chunks in view, instances of a `lit` prop id in any held chunk, the same in
    /// view, distance in blocks to the nearest held chunk with one). Walks every chunk, so call it rarely.
    pub fn census(
        &self,
        cam: [f32; 3],
        lod: Lod,
        lit: impl Fn(u32) -> bool,
    ) -> (usize, usize, u32, u32, f32) {
        let count = |c: &PlanChunk| -> u32 {
            c.runs
                .iter()
                .filter(|r| lit(u32::from(r.prop)))
                .map(|r| r.count)
                .sum()
        };
        let mut all = 0;
        let mut near = f32::MAX;
        for c in self.chunks.values() {
            let n = count(c);
            if n > 0 {
                all += n;
                near = near.min(distance_to_box(cam, c.min, c.max));
            }
        }
        let seen: Vec<_> = self.visible(cam, lod).collect();
        let in_view = seen.iter().map(|(c, _)| count(c)).sum();
        (self.chunks.len(), seen.len(), all, in_view, near)
    }
    /// The cost of one frame from `cam`. `far_density` false draws every far prop, as before the density step.
    pub fn cost(&self, cam: [f32; 3], lod: Lod, far_density: bool) -> Cost {
        let mut c = Cost::default();
        for (chunk, far) in self.visible(cam, lod) {
            c.chunks += 1;
            let runs = if far && far_density {
                &chunk.far_runs
            } else {
                &chunk.runs
            };
            for run in runs {
                let s = self.spans[mesh_index(run.prop, far)];
                if s.index_count == 0 {
                    continue;
                }
                let n = run.count as usize;
                c.draws += 1;
                c.instances += n;
                c.vertices += s.vertex_count as usize * n;
                c.bytes += (s.vertex_count as usize * 8 + s.index_count as usize * 2) * n;
                c.legacy_vertices += s.index_count as usize * n;
                c.legacy_bytes += s.index_count as usize * 16 * n;
            }
        }
        c
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terrane_core::fine::{Voxel, LOD};

    fn p(x: i32, prop: u32) -> Prop {
        Prop::at(x, 0, 0, prop)
    }

    #[test]
    fn far_subset_keeps_every_second_prop_of_each_kind() {
        let sorted = vec![
            p(0, 0),
            p(1, 0),
            p(2, 0),
            p(3, 0),
            p(4, 1),
            p(5, 1),
            p(6, 1),
        ];
        let far = far_subset(&sorted);
        let xs: Vec<i32> = far.iter().map(|q| q.x).collect();
        assert_eq!(xs, vec![0, 2, 4, 6]);
        // A single instance is always kept, so no prop vanishes from the far band.
        assert_eq!(far_subset(&[p(9, 3)]).len(), 1);
    }

    #[test]
    fn layout_runs_cover_both_buffers() {
        let lay = layout(&[p(0, 1), p(1, 0), p(2, 0), p(3, 0)]);
        assert_eq!(
            lay.runs,
            vec![
                Run {
                    prop: 0,
                    start: 0,
                    count: 3
                },
                Run {
                    prop: 1,
                    start: 3,
                    count: 1
                },
            ]
        );
        assert_eq!(
            lay.far_runs,
            vec![
                Run {
                    prop: 0,
                    start: 0,
                    count: 2
                },
                Run {
                    prop: 1,
                    start: 2,
                    count: 1
                },
            ]
        );
    }

    fn lib() -> Library {
        let mut lib = Library::new();
        lib.add(
            &[Voxel {
                x: 0,
                y: 0,
                z: 0,
                rgb: [9, 9, 9],
            }],
            10,
        );
        lib
    }

    #[test]
    fn density_halves_the_far_instances() {
        let lib = lib();
        let mut plan = Plan::new(&lib);
        let props: Vec<Prop> = (0..40).map(|i| p(i % 10, 0)).collect();
        let lay = layout(&props);
        // Chunk 60 blocks away: inside the far band.
        plan.set_chunk([0, 0, 0], [60.0, 0.0, 0.0], [61.0, 1.0, 1.0], &lay);
        let full = plan.cost([0.0; 3], LOD, false);
        let thin = plan.cost([0.0; 3], LOD, true);
        assert_eq!(full.instances, 40);
        assert_eq!(thin.instances, 20);
        assert_eq!(thin.draws, full.draws);
        assert!(thin.bytes < full.bytes);
        // The old layout reads six vertices of 16 bytes for every quad, so it costs more than the new one.
        assert!(full.legacy_bytes > full.bytes);
        assert_eq!(full.legacy_vertices, full.legacy_bytes / 16);
    }

    #[test]
    fn near_chunks_keep_every_prop() {
        let lib = lib();
        let mut plan = Plan::new(&lib);
        let props: Vec<Prop> = (0..10).map(|i| p(i, 0)).collect();
        plan.set_chunk([0, 0, 0], [1.0, 0.0, 0.0], [2.0, 1.0, 1.0], &layout(&props));
        let near = plan.cost([0.0; 3], LOD, true);
        assert_eq!(near.instances, 10);
    }

    #[test]
    fn chunks_past_the_far_band_cost_nothing() {
        let lib = lib();
        let mut plan = Plan::new(&lib);
        plan.set_chunk(
            [0, 0, 0],
            [500.0, 0.0, 0.0],
            [501.0, 1.0, 1.0],
            &layout(&[p(0, 0)]),
        );
        assert_eq!(plan.cost([0.0; 3], LOD, true), Cost::default());
    }
}
