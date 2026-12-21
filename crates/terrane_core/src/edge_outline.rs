//! Edge outlines for shaped blocks: the creases of a block's voxel shape, for an aimed outline that follows the shape
//! instead of boxing it. A block and its neighbours that also have a shape are read as one solid, so no edge is drawn
//! across a join. Nothing has a shape until the game registers one (`register`).

use crate::block::BlockId;
use std::collections::HashMap;
use std::sync::RwLock;

/// Voxels along a cell's side.
pub const G: i32 = 16;

/// One cell's solid voxels: bit `x` of row `y * G + z`.
#[derive(Clone)]
pub struct Shape([u16; 256]);

impl Shape {
    pub fn from_voxels(voxels: impl IntoIterator<Item = [u8; 3]>) -> Self {
        let mut rows = [0u16; 256];
        for [x, y, z] in voxels {
            rows[y as usize * 16 + z as usize] |= 1 << x;
        }
        Shape(rows)
    }

    fn has(&self, x: i32, y: i32, z: i32) -> bool {
        self.0[(y * G + z) as usize] & (1 << x) != 0
    }
}

static SHAPES: RwLock<Option<HashMap<BlockId, &'static Shape>>> = RwLock::new(None);

/// Gives the blocks `ids` the outline shape `shape`. Called once at start; the shape lives as long as the program.
pub fn register(ids: &[BlockId], shape: Shape) {
    let shape: &'static Shape = Box::leak(Box::new(shape));
    let mut map = SHAPES.write().unwrap();
    let map = map.get_or_insert_with(HashMap::new);
    for &id in ids {
        map.insert(id, shape);
    }
}

/// The outline shape of block `id`, if it has one.
pub fn shape(id: BlockId) -> Option<&'static Shape> {
    SHAPES.read().unwrap().as_ref()?.get(&id).copied()
}

/// The ids in the 3x3x3 cells round an aimed block, at `around_index`.
pub type Around = [BlockId; 27];

/// The slot of the cell `d` (each -1, 0 or 1) from the middle of an `Around`.
pub fn around_index(d: [i32; 3]) -> usize {
    ((d[1] + 1) * 9 + (d[2] + 1) * 3 + d[0] + 1) as usize
}

/// A straight edge of the shape, in blocks from the middle cell's low corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Edge {
    pub a: [f32; 3],
    pub b: [f32; 3],
    /// The axis the edge runs along.
    pub axis: usize,
    /// Which of the four voxels round it are solid: bit `du + 2 * dv`, with `u`, `v` the two axes after `axis`.
    mask: u8,
}

impl Edge {
    /// The sides of the edge's two cross axes that have an open face looking that way: (low u, high u, low v, high v).
    fn faces(&self) -> [bool; 4] {
        let s = |du: u8, dv: u8| self.mask & (1 << (du + 2 * dv)) != 0;
        let mut f = [false; 4];
        for k in 0..2u8 {
            // A face on the plane u = line, between the voxels at du = 0 and 1.
            if s(0, k) != s(1, k) {
                f[usize::from(s(0, k))] = true;
            }
            if s(k, 0) != s(k, 1) {
                f[2 + usize::from(s(k, 0))] = true;
            }
        }
        f
    }

    /// Whether an eye at `eye` (same space as `a`) sees one of the faces that meet here. An edge with none is on the
    /// far side of the block. What stands in front of the others is left to the depth test.
    pub fn faces_eye(&self, eye: [f32; 3]) -> bool {
        let (u, v) = ((self.axis + 1) % 3, (self.axis + 2) % 3);
        let [ul, uh, vl, vh] = self.faces();
        (ul && eye[u] < self.a[u])
            || (uh && eye[u] > self.a[u])
            || (vl && eye[v] < self.a[v])
            || (vh && eye[v] > self.a[v])
    }

    /// The way out of the solid from this edge (not normalised), to lift a line clear of the faces.
    pub fn outward(&self) -> [f32; 3] {
        let [ul, uh, vl, vh] = self.faces().map(|b| f32::from(u8::from(b)));
        let mut n = [0.0; 3];
        n[(self.axis + 1) % 3] = uh - ul;
        n[(self.axis + 2) % 3] = vh - vl;
        n
    }
}

/// The edges of the shape of the middle block of `around` that lie in its cell. Empty when it has no shape.
pub fn edges(around: &Around) -> Vec<Edge> {
    let shapes: Vec<Option<&Shape>> = around.iter().map(|&id| shape(id)).collect();
    if shapes[around_index([0, 0, 0])].is_none() {
        return Vec::new();
    }
    let solid = |p: [i32; 3]| {
        let cell = p.map(|c| c.div_euclid(G));
        let [x, y, z] = p.map(|c| c.rem_euclid(G));
        shapes[around_index(cell)].is_some_and(|s| s.has(x, y, z))
    };
    let mut out = Vec::new();
    for axis in 0..3 {
        let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
        for lu in 0..=G {
            for lv in 0..=G {
                let mut run: Option<(i32, u8)> = None;
                for i in 0..=G {
                    let mask = if i < G {
                        (0..4).fold(0u8, |m, k| {
                            let mut p = [0; 3];
                            p[axis] = i;
                            p[u] = lu - 1 + (k & 1);
                            p[v] = lv - 1 + (k >> 1);
                            m | (u8::from(solid(p)) << k)
                        })
                    } else {
                        0
                    };
                    // One or three solid voxels make a corner; two on a diagonal touch along a line.
                    let edge = mask.count_ones() % 2 == 1 || mask == 0b0110 || mask == 0b1001;
                    if let Some((from, m)) = run {
                        if m != mask || !edge {
                            let at = |i: i32| {
                                let mut p = [0.0; 3];
                                p[axis] = i as f32 / G as f32;
                                p[u] = lu as f32 / G as f32;
                                p[v] = lv as f32 / G as f32;
                                p
                            };
                            out.push(Edge {
                                a: at(from),
                                b: at(i),
                                axis,
                                mask: m,
                            });
                            run = None;
                        }
                    }
                    if edge && run.is_none() {
                        run = Some((i, mask));
                    }
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cuboid(height: u8) -> Shape {
        Shape::from_voxels(
            (0..16)
                .flat_map(move |x| (0..height).flat_map(move |y| (0..16).map(move |z| [x, y, z]))),
        )
    }

    #[test]
    fn a_box_has_twelve_edges_and_a_join_has_no_line_across() {
        let id = 60000;
        register(&[id], cuboid(8));
        let mut around = [0; 27];
        around[around_index([0, 0, 0])] = id;
        assert_eq!(edges(&around).len(), 12);
        around[around_index([1, 0, 0])] = id;
        let joined = edges(&around);
        // The four edges on the shared face are gone.
        assert_eq!(joined.len(), 8);
        assert!(joined.iter().all(|e| !(e.axis != 0 && e.a[0] == 1.0)));
    }

    #[test]
    fn an_eye_above_does_not_see_the_bottom_far_edge() {
        let id = 60001;
        register(&[id], cuboid(16));
        let mut around = [0; 27];
        around[around_index([0, 0, 0])] = id;
        let eye = [-1.0, 2.0, -1.0];
        let seen = edges(&around).iter().filter(|e| e.faces_eye(eye)).count();
        // A cube seen from a corner shows three faces and nine edges.
        assert_eq!(seen, 9);
    }
}
