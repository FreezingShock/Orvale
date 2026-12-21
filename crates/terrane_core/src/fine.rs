//! Fine voxels: small props drawn on a grid finer than the block grid. A prop is a list of filled cells
//! in a `grid` x `grid` x `grid` box, where `grid` is cells per block edge (10 for the usual tenth-block
//! scale). Generic engine code: no plant, landmark or story names here. What the props look like is the
//! theme in the game's own docs.
//!
//! - `mesh`: the faces of a prop that show, in block units from the prop's block cell. Faces against
//!   another filled cell of the same prop are dropped. Nothing else is looked at, so a prop never
//!   depends on the blocks or other props around it.
//! - `coarse`: the same prop at half the cells, for distant props. Every filled cell stays visible.
//! - `Library`: props by id, each with a full and a half-detail mesh.
//! - `Prop`: one library prop placed at a block cell.
//! - `band`, `distance_to_box`: which detail to draw at what distance. Pure functions, so they are testable
//!   without a GPU.

/// Cells per block edge for the usual fine scale: one cell is a tenth of a block.
pub const SUB: usize = 10;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Voxel {
    pub x: u8,
    pub y: u8,
    pub z: u8,
    pub rgb: [u8; 3],
}

/// One corner of a face, in block units from the prop's block cell. `face` is 0 +x, 1 -x, 2 +y, 3 -y, 4 +z, 5 -z,
/// the same numbering the block mesh uses for its shading.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Vert {
    pub pos: [f32; 3],
    pub rgb: [u8; 3],
    pub face: u8,
}

/// The visible faces of a prop on a `grid` cell box. Six vertices per face (two triangles), no indexing.
pub fn mesh(voxels: &[Voxel], grid: u8) -> Vec<Vert> {
    let g = grid as usize;
    let mut cells: Vec<Option<[u8; 3]>> = vec![None; g * g * g];
    for v in voxels {
        let (x, y, z) = (v.x as usize, v.y as usize, v.z as usize);
        if x < g && y < g && z < g {
            cells[x + z * g + y * g * g] = Some(v.rgb);
        }
    }
    let filled = |p: [i32; 3]| -> Option<[u8; 3]> {
        let s = g as i32;
        if p.iter().any(|&c| c < 0 || c >= s) {
            return None;
        }
        cells[p[0] as usize + p[2] as usize * g + p[1] as usize * g * g]
    };
    let unit = 1.0 / grid as f32;
    let mut out = Vec::new();
    for y in 0..g {
        for z in 0..g {
            for x in 0..g {
                let Some(rgb) = filled([x as i32, y as i32, z as i32]) else {
                    continue;
                };
                let base = [x as f32, y as f32, z as f32];
                for a in 0..3 {
                    for neg in [false, true] {
                        let mut n = [x as i32, y as i32, z as i32];
                        n[a] += if neg { -1 } else { 1 };
                        if filled(n).is_some() {
                            continue;
                        }
                        let face = (a * 2 + neg as usize) as u8;
                        let (u, w) = ((a + 1) % 3, (a + 2) % 3);
                        let plane = base[a] + if neg { 0.0 } else { 1.0 };
                        let corner = |du: f32, dw: f32| -> [f32; 3] {
                            let mut p = [0.0f32; 3];
                            p[a] = plane;
                            p[u] = base[u] + du;
                            p[w] = base[w] + dw;
                            [p[0] * unit, p[1] * unit, p[2] * unit]
                        };
                        let q = [
                            corner(0.0, 0.0),
                            corner(1.0, 0.0),
                            corner(1.0, 1.0),
                            corner(0.0, 1.0),
                        ];
                        for i in [0usize, 1, 2, 0, 2, 3] {
                            out.push(Vert {
                                pos: q[i],
                                rgb,
                                face,
                            });
                        }
                    }
                }
            }
        }
    }
    out
}

/// The same faces as `mesh`, greedy-merged: each run of coplanar faces that share a colour and a direction
/// becomes one rectangle. Six vertices per rectangle, same corner order and winding as `mesh`, so it draws
/// the same picture with far fewer vertices. The unit faces the rectangles cover are exactly the faces `mesh`
/// emits (a test checks this cell by cell).
pub fn mesh_greedy(voxels: &[Voxel], grid: u8) -> Vec<Vert> {
    mesh_greedy_box(voxels, grid, grid)
}

/// `mesh_greedy` for a prop that is wider than one block. Voxels live in a `side` x `side` x `side` box, and
/// each cell is `1 / grid` of a block, so a box of 24 cells at `grid` 10 is 2.4 blocks across. Voxels outside the
/// box are dropped. `side` equal to `grid` is the ordinary one-block prop.
pub fn mesh_greedy_box(voxels: &[Voxel], side: u8, grid: u8) -> Vec<Vert> {
    let g = side as usize;
    let mut cells: Vec<Option<[u8; 3]>> = vec![None; g * g * g];
    for v in voxels {
        let (x, y, z) = (v.x as usize, v.y as usize, v.z as usize);
        if x < g && y < g && z < g {
            cells[x + z * g + y * g * g] = Some(v.rgb);
        }
    }
    let filled = |p: [i32; 3]| -> Option<[u8; 3]> {
        let s = g as i32;
        if p.iter().any(|&c| c < 0 || c >= s) {
            return None;
        }
        cells[p[0] as usize + p[2] as usize * g + p[1] as usize * g * g]
    };
    let unit = 1.0 / grid as f32;
    let mut out = Vec::new();
    for a in 0..3 {
        let (u, w) = ((a + 1) % 3, (a + 2) % 3);
        // A plane `p` along axis `a` separates cell p-1 (behind) from cell p (in front). Only one of the two
        // can be filled, or the plane has no face. The mask holds the face's colour and whether it points -a.
        for plane in 0..=g {
            let mut mask: Vec<Option<([u8; 3], bool)>> = vec![None; g * g];
            for j in 0..g {
                for i in 0..g {
                    let mut behind = [0i32; 3];
                    let mut front = [0i32; 3];
                    behind[u] = i as i32;
                    front[u] = i as i32;
                    behind[w] = j as i32;
                    front[w] = j as i32;
                    behind[a] = plane as i32 - 1;
                    front[a] = plane as i32;
                    mask[j * g + i] = match (filled(behind), filled(front)) {
                        (Some(c), None) => Some((c, false)),
                        (None, Some(c)) => Some((c, true)),
                        _ => None,
                    };
                }
            }
            let mut used = vec![false; g * g];
            for j in 0..g {
                for i in 0..g {
                    let Some(key) = mask[j * g + i] else {
                        continue;
                    };
                    if used[j * g + i] {
                        continue;
                    }
                    // Widen along u while the cells match, then grow along w while whole rows match.
                    let mut wl = 1;
                    while i + wl < g && !used[j * g + i + wl] && mask[j * g + i + wl] == Some(key) {
                        wl += 1;
                    }
                    let mut hl = 1;
                    'grow: while j + hl < g {
                        for k in 0..wl {
                            let id = (j + hl) * g + i + k;
                            if used[id] || mask[id] != Some(key) {
                                break 'grow;
                            }
                        }
                        hl += 1;
                    }
                    for dj in 0..hl {
                        for di in 0..wl {
                            used[(j + dj) * g + i + di] = true;
                        }
                    }
                    let (rgb, neg) = key;
                    let face = (a * 2 + neg as usize) as u8;
                    let corner = |du: usize, dw: usize| -> [f32; 3] {
                        let mut p = [0.0f32; 3];
                        p[a] = plane as f32;
                        p[u] = (i + du) as f32;
                        p[w] = (j + dw) as f32;
                        [p[0] * unit, p[1] * unit, p[2] * unit]
                    };
                    let q = [corner(0, 0), corner(wl, 0), corner(wl, hl), corner(0, hl)];
                    for k in [0usize, 1, 2, 0, 2, 3] {
                        out.push(Vert {
                            pos: q[k],
                            rgb,
                            face,
                        });
                    }
                }
            }
        }
    }
    out
}

/// The same prop with half as many cells per edge. Each filled cell lands in the coarse cell that holds it,
/// so a distant prop keeps every part that a near one shows. The colour is the last cell written there.
pub fn coarse(voxels: &[Voxel]) -> Vec<Voxel> {
    let mut out: Vec<Voxel> = Vec::new();
    for v in voxels {
        let c = Voxel {
            x: v.x / 2,
            y: v.y / 2,
            z: v.z / 2,
            rgb: v.rgb,
        };
        match out
            .iter_mut()
            .find(|e| e.x == c.x && e.y == c.y && e.z == c.z)
        {
            Some(e) => e.rgb = c.rgb,
            None => out.push(c),
        }
    }
    out
}

/// Positions are stored in units of 1/QUANT of a block. 60 is divisible by 5, 10, 20 and the other grids the
/// engine uses, so a cell corner lands exactly on a stored value. Other grids round to 1/120 of a block.
pub const QUANT: f32 = 60.0;

/// One vertex in 8 bytes: position in 1/QUANT block units and the face direction, then the colour (alpha 255).
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Packed {
    pub pos: [u8; 4],
    pub rgb: [u8; 4],
}

/// A mesh as indexed quads: four vertices per rectangle and six indices (two triangles) into them. Indices
/// are relative to the mesh, so a mesh can be drawn with a base vertex.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Quads {
    pub verts: Vec<Packed>,
    pub indices: Vec<u16>,
}

impl Quads {
    /// Bytes this mesh takes on the GPU: 8 per vertex and 2 per index.
    pub fn bytes(&self) -> usize {
        self.verts.len() * 8 + self.indices.len() * 2
    }
}

fn quant(p: f32) -> u8 {
    (p * QUANT).round().clamp(0.0, 255.0) as u8
}

/// Packs a mesh from `mesh` or `mesh_greedy` (six vertices per quad, in the order 0 1 2 0 2 3) into indexed
/// quads. Panics if a mesh would need more than 16,384 quads, which a fine-voxel prop never does.
pub fn pack(verts: &[Vert]) -> Quads {
    let mut out = Quads::default();
    for q in verts.chunks_exact(6) {
        let base = out.verts.len();
        assert!(base + 4 <= 1 << 16, "a mesh needs more than 16384 quads");
        for c in [q[0], q[1], q[2], q[5]] {
            out.verts.push(Packed {
                pos: [quant(c.pos[0]), quant(c.pos[1]), quant(c.pos[2]), c.face],
                rgb: [c.rgb[0], c.rgb[1], c.rgb[2], 255],
            });
        }
        let b = base as u16;
        out.indices
            .extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
    }
    out
}

/// Props by id. Each prop has two meshes: full detail and half detail. Mesh indices run 2 * prop and 2 * prop + 1.
#[derive(Default)]
pub struct Library {
    meshes: Vec<Quads>,
}

impl Library {
    pub fn new() -> Self {
        Self::default()
    }
    /// Adds a prop on a `grid` box. Returns its id.
    pub fn add(&mut self, voxels: &[Voxel], grid: u8) -> u32 {
        self.add_box(voxels, grid, grid)
    }
    /// Adds a prop whose voxels fill a `side` box at `grid` cells per block (see `mesh_greedy_box`). Returns its id.
    pub fn add_box(&mut self, voxels: &[Voxel], side: u8, grid: u8) -> u32 {
        let id = (self.meshes.len() / 2) as u32;
        self.meshes.push(pack(&mesh_greedy_box(voxels, side, grid)));
        self.meshes.push(pack(&mesh_greedy_box(
            &coarse(voxels),
            side.div_ceil(2),
            grid.div_ceil(2),
        )));
        id
    }
    /// A library of the boxes `items` (voxels, side, grid), in order, so item `i` is prop id `i`: the same ids and
    /// meshes as `add_box` called on each in turn. The meshes are built on up to `threads` threads (1 builds them
    /// on this one), as each prop's meshes depend on its own voxels alone.
    pub fn from_boxes(items: &[(&[Voxel], u8, u8)], threads: usize) -> Self {
        let build = |&(voxels, side, grid): &(&[Voxel], u8, u8)| {
            [
                pack(&mesh_greedy_box(voxels, side, grid)),
                pack(&mesh_greedy_box(
                    &coarse(voxels),
                    side.div_ceil(2),
                    grid.div_ceil(2),
                )),
            ]
        };
        let threads = threads.clamp(1, items.len().max(1));
        let meshes: Vec<[Quads; 2]> = if threads == 1 {
            items.iter().map(build).collect()
        } else {
            let per = items.len().div_ceil(threads);
            std::thread::scope(|s| {
                let jobs: Vec<_> = items
                    .chunks(per)
                    .map(|part| s.spawn(move || part.iter().map(build).collect::<Vec<_>>()))
                    .collect();
                jobs.into_iter()
                    .flat_map(|j| j.join().expect("library mesh thread"))
                    .collect()
            })
        };
        Self {
            meshes: meshes.into_iter().flatten().collect(),
        }
    }
    /// Swaps prop `id`'s two meshes for ones built elsewhere, for a shape that is not solid voxels (flat cards).
    pub fn replace(&mut self, id: u32, full: &[Vert], half: &[Vert]) {
        self.meshes[mesh_index(id, false)] = pack(full);
        self.meshes[mesh_index(id, true)] = pack(half);
    }
    pub fn mesh_count(&self) -> usize {
        self.meshes.len()
    }
    pub fn mesh(&self, index: usize) -> &Quads {
        &self.meshes[index]
    }
    pub fn prop_count(&self) -> usize {
        self.meshes.len() / 2
    }
}

/// The mesh index to draw for a prop: full detail, or the half-detail mesh when `far` is set.
pub fn mesh_index(prop: u32, far: bool) -> usize {
    prop as usize * 2 + far as usize
}

/// Where a prop sits inside its block cell, and how it is turned and sized. The default (`IDENTITY`) draws the
/// prop at the cell corner, untouched, which is how plants have always been drawn.
///
/// `dx` and `dz` move the prop in blocks from the cell corner, so several props can share a cell and sit off the
/// grid. `turn` is in radians about the cell's middle. `scale` is a size factor about the cell's middle, where 1 is
/// normal size and a negative value mirrors the prop across x first. A scale of 0 is not a size; it is rejected
/// where the placement is sent to the GPU.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Place {
    pub dx: f32,
    pub dz: f32,
    pub turn: f32,
    pub scale: f32,
    /// Lift (positive) or sink (negative) in blocks, from the prop's anchor. Crops sink 1/16 into tilled dirt.
    pub dy: f32,
}

impl Place {
    /// No offset, no turn, normal size, not mirrored.
    pub const IDENTITY: Place = Place {
        dx: 0.0,
        dz: 0.0,
        turn: 0.0,
        scale: 1.0,
        dy: 0.0,
    };
}

impl Default for Place {
    fn default() -> Self {
        Place::IDENTITY
    }
}

/// One library prop placed at a block cell. The prop's origin is the corner of that cell, moved by `place`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Prop {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub prop: u32,
    pub place: Place,
}

impl Prop {
    /// A prop at the corner of its cell with no placement, as plants are placed.
    pub fn at(x: i32, y: i32, z: i32, prop: u32) -> Prop {
        Prop {
            x,
            y,
            z,
            prop,
            place: Place::IDENTITY,
        }
    }
}

/// Distances in blocks: full detail inside `near`, half detail out to `far`, nothing beyond.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Lod {
    pub near: f32,
    pub far: f32,
}

pub const LOD: Lod = Lod {
    near: 40.0,
    far: 90.0,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Band {
    Near,
    Far,
    Culled,
}

pub fn band(lod: Lod, dist: f32) -> Band {
    if dist <= lod.near {
        Band::Near
    } else if dist <= lod.far {
        Band::Far
    } else {
        Band::Culled
    }
}

/// The distance from a point to the nearest point of an axis-aligned box. Zero inside the box.
pub fn distance_to_box(p: [f32; 3], min: [f32; 3], max: [f32; 3]) -> f32 {
    let mut d2 = 0.0f32;
    for a in 0..3 {
        let c = p[a].clamp(min[a], max[a]);
        d2 += (p[a] - c) * (p[a] - c);
    }
    d2.sqrt()
}
