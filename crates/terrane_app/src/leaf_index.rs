//! Indexed leaf quads (`TERRANE_LEAF_INDEXED=1`, default off). The mesher writes every quad as two triangles, six
//! vertices of 16 bytes. Leaf quads are about four fifths of the chunk pool (11 Dec memory audit), and two of those six
//! vertices repeat a corner. Here the leaf part of a chunk is stored as four vertices a quad and drawn with one
//! shared index buffer (`pattern`), which cuts the leaf vertex memory by a third. The opaque part is unchanged.
//!
//! `Ranges` stay counted in the six-vertex stream (they are the draw index counts), so the culler's trim distances
//! and the triangle counter need no change. Only the vertex bytes of the leaf part are shorter.
//!
//! Stage 1 and 2: the CPU draw path (`Pool::draw_visible`) draws these chunks. The GPU culler writes plain draw
//! arguments, so with this toggle on the app falls back to the CPU path (render/setup.rs) until the culler is ported.

use crate::mesh::Vertex;
use std::sync::OnceLock;

/// True when `TERRANE_LEAF_INDEXED=1`.
pub fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("TERRANE_LEAF_INDEXED").as_deref() == Ok("1"))
}

fn same(a: &Vertex, b: &Vertex) -> bool {
    a.pos == b.pos && a.color == b.color
}

/// Two triangles are the same when one is a rotation of the other (same winding, same corners).
fn same_tri(a: [&Vertex; 3], b: [&Vertex; 3]) -> bool {
    (0..3).any(|r| (0..3).all(|i| same(a[(i + r) % 3], b[i])))
}

/// Four vertices `p` so that triangles `(p0,p1,p2)` and `(p0,p2,p3)` equal the six given ones, either way round.
fn quad_of(six: &[Vertex]) -> Option<[Vertex; 4]> {
    let mut u: Vec<Vertex> = Vec::with_capacity(4);
    for v in six {
        if !u.iter().any(|w| same(w, v)) {
            u.push(*v);
        }
    }
    if u.len() != 4 {
        return None;
    }
    let (t1, t2) = ([&six[0], &six[1], &six[2]], [&six[3], &six[4], &six[5]]);
    for a in 0..4 {
        for b in 0..4 {
            for c in 0..4 {
                for d in 0..4 {
                    if a == b || a == c || a == d || b == c || b == d || c == d {
                        continue;
                    }
                    let p = [u[a], u[b], u[c], u[d]];
                    let (x, y) = ([&p[0], &p[1], &p[2]], [&p[0], &p[2], &p[3]]);
                    if (same_tri(x, t1) && same_tri(y, t2)) || (same_tri(x, t2) && same_tri(y, t1))
                    {
                        return Some(p);
                    }
                }
            }
        }
    }
    None
}

/// The vertices with the leaf part (from `solid` on) stored four a quad. `None` when a leaf quad cannot be expressed
/// that way; the chunk then stays in the plain six-vertex layout, which the pool draws as before.
pub fn compact(verts: &[Vertex], solid: usize) -> Option<Vec<Vertex>> {
    let leaf = &verts[solid..];
    if leaf.is_empty() || leaf.len() % 6 != 0 {
        return None;
    }
    let mut out = Vec::with_capacity(solid + leaf.len() / 6 * 4);
    out.extend_from_slice(&verts[..solid]);
    for six in leaf.chunks_exact(6) {
        out.extend_from_slice(&quad_of(six)?);
    }
    Some(out)
}

/// Indices for `quads` quads: `0,1,2, 0,2,3` then the same plus 4 for the next quad.
pub fn pattern(quads: u32) -> Vec<u32> {
    (0..quads)
        .flat_map(|q| [0, 1, 2, 0, 2, 3].map(|i| q * 4 + i))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(i: u8) -> Vertex {
        Vertex {
            pos: [i as f32, 0.0, 0.0],
            color: [i, 0, 0, 0],
        }
    }

    #[test]
    fn every_corner_order_the_mesher_writes_compacts_to_the_same_triangles() {
        let (a, b, c, d) = (v(0), v(1), v(2), v(3));
        let orders = [
            [a, b, c, a, c, d],
            [b, c, d, b, d, a],
            [a, c, b, a, d, c],
            [b, d, c, b, a, d],
        ];
        for six in orders {
            let p = quad_of(&six).expect("a quad");
            let idx = [0, 1, 2, 0, 2, 3];
            for (t, tri) in six.chunks(3).enumerate() {
                let got = [&p[idx[t * 3]], &p[idx[t * 3 + 1]], &p[idx[t * 3 + 2]]];
                let want = [&tri[0], &tri[1], &tri[2]];
                assert!(
                    same_tri(got, want) || {
                        // the pair may come out swapped
                        let o = 1 - t;
                        let got = [&p[idx[o * 3]], &p[idx[o * 3 + 1]], &p[idx[o * 3 + 2]]];
                        same_tri(got, want)
                    }
                );
            }
        }
    }

    #[test]
    fn a_leaf_part_shrinks_by_a_third_and_the_opaque_part_is_kept() {
        let mut verts = vec![v(9); 6];
        verts.extend([v(0), v(1), v(2), v(0), v(2), v(3)]);
        let out = compact(&verts, 6).unwrap();
        assert_eq!(out.len(), 6 + 4);
        assert_eq!(pattern(2), vec![0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7]);
    }

    #[test]
    fn a_triangle_pair_that_is_not_a_quad_is_refused() {
        let verts = [v(0), v(1), v(2), v(3), v(4), v(5)];
        assert!(compact(&verts, 0).is_none());
    }
}
