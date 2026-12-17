use terrane_core::fine::{
    band, coarse, distance_to_box, mesh, mesh_greedy, mesh_index, Band, Library, Lod, Vert, Voxel,
    LOD,
};

fn v(x: u8, y: u8, z: u8) -> Voxel {
    Voxel {
        x,
        y,
        z,
        rgb: [10, 200, 30],
    }
}

#[test]
fn one_voxel_is_six_faces_inside_its_cell() {
    let m = mesh(&[v(3, 4, 5)], 10);
    assert_eq!(m.len(), 36, "six faces, six vertices each");
    for p in &m {
        for a in 0..3 {
            assert!(p.pos[a] >= 0.0 && p.pos[a] <= 1.0);
        }
    }
    // Each cell edge is one tenth of a block: the box runs from (0.3,0.4,0.5) to (0.4,0.5,0.6).
    let lo = [0.3f32, 0.4, 0.5];
    let hi = [0.4f32, 0.5, 0.6];
    for p in &m {
        for a in 0..3 {
            assert!((p.pos[a] - lo[a]).abs() < 1e-5 || (p.pos[a] - hi[a]).abs() < 1e-5);
        }
    }
}

#[test]
fn faces_between_neighbours_are_dropped() {
    // Two touching cells: 12 faces minus the 2 that touch = 10 faces, 60 vertices.
    assert_eq!(mesh(&[v(1, 1, 1), v(2, 1, 1)], 10).len(), 60);
    // A solid 2x2x2 block: 24 faces on the outside.
    let mut solid = Vec::new();
    for x in 0..2 {
        for y in 0..2 {
            for z in 0..2 {
                solid.push(v(x, y, z));
            }
        }
    }
    assert_eq!(mesh(&solid, 10).len(), 24 * 6);
}

#[test]
fn faces_point_the_right_way() {
    // A single cell: the +x face sits at x = 1 cell and the -x face at x = 0, and the face index says which.
    for p in mesh(&[v(0, 0, 0)], 10) {
        let want = match p.face {
            0 => (0usize, 0.1f32),
            1 => (0, 0.0),
            2 => (1, 0.1),
            3 => (1, 0.0),
            4 => (2, 0.1),
            _ => (2, 0.0),
        };
        assert!(
            (p.pos[want.0] - want.1).abs() < 1e-6,
            "face {} is off its plane",
            p.face
        );
    }
}

#[test]
fn coarse_keeps_every_filled_part_visible() {
    let c = coarse(&[v(7, 3, 2), v(6, 2, 3), v(0, 0, 0)]);
    // 7,3,2 and 6,2,3 both land in cell (3,1,1), so there is one coarse cell there, plus (0,0,0).
    assert_eq!(c.len(), 2);
    assert!(c.iter().any(|q| (q.x, q.y, q.z) == (3, 1, 1)));
    assert!(c.iter().any(|q| (q.x, q.y, q.z) == (0, 0, 0)));
}

#[test]
fn library_gives_each_prop_a_near_and_a_far_mesh() {
    let mut lib = Library::new();
    let a = lib.add(&[v(0, 0, 0)], 10);
    let b = lib.add(&[v(0, 0, 0), v(1, 0, 0), v(2, 0, 0)], 10);
    assert_eq!((a, b), (0, 1));
    assert_eq!(lib.prop_count(), 2);
    assert_eq!(lib.mesh_count(), 4);
    assert_eq!(mesh_index(1, false), 2);
    assert_eq!(mesh_index(1, true), 3);
    // Near meshes are the full mesh, far meshes come from the 5-cell grid.
    // One cell: six quads, four vertices each. Three cells in a row: six quads after merging.
    assert_eq!(lib.mesh(0).verts.len(), 24);
    assert_eq!(lib.mesh(0).indices.len(), 36);
    assert_eq!(lib.mesh(1).verts.len(), 24);
    assert!(lib.mesh(3).verts.len() <= lib.mesh(2).verts.len());
}

#[test]
fn bands_follow_the_distance_thresholds() {
    assert_eq!(band(LOD, 0.0), Band::Near);
    assert_eq!(band(LOD, LOD.near), Band::Near);
    assert_eq!(band(LOD, LOD.near + 0.1), Band::Far);
    assert_eq!(band(LOD, LOD.far), Band::Far);
    assert_eq!(band(LOD, LOD.far + 0.1), Band::Culled);
    let custom = Lod {
        near: 5.0,
        far: 6.0,
    };
    assert_eq!(band(custom, 5.5), Band::Far);
}

#[test]
fn distance_to_a_box_is_zero_inside_and_exact_outside() {
    let (lo, hi) = ([0.0, 0.0, 0.0], [32.0, 32.0, 32.0]);
    assert_eq!(distance_to_box([5.0, 5.0, 5.0], lo, hi), 0.0);
    assert!((distance_to_box([35.0, 16.0, 16.0], lo, hi) - 3.0).abs() < 1e-5);
    assert!((distance_to_box([35.0, 35.0, 16.0], lo, hi) - (18.0f32).sqrt()).abs() < 1e-4);
}

/// Every unit face a mesh covers, as (face, plane, u cell, w cell, colour), sorted. Works for unit quads and for
/// merged rectangles alike, so two meshes cover the same faces exactly when these lists match.
fn unit_faces(verts: &[Vert], g: u8) -> Vec<(u8, i32, i32, i32, [u8; 3])> {
    let s = g as f32;
    let mut out = Vec::new();
    for q in verts.chunks(6) {
        let face = q[0].face;
        let a = (face / 2) as usize;
        let (u, w) = ((a + 1) % 3, (a + 2) % 3);
        let plane = (q[0].pos[a] * s).round() as i32;
        let lo = |k: usize| {
            q.iter()
                .map(|v| (v.pos[k] * s).round() as i32)
                .min()
                .unwrap()
        };
        let hi = |k: usize| {
            q.iter()
                .map(|v| (v.pos[k] * s).round() as i32)
                .max()
                .unwrap()
        };
        for i in lo(u)..hi(u) {
            for j in lo(w)..hi(w) {
                out.push((face, plane, i, j, q[0].rgb));
            }
        }
    }
    out.sort();
    out
}

#[test]
fn greedy_covers_exactly_the_faces_of_mesh() {
    // A solid block, a two-colour L, a checker board (nothing merges) and a hollow shell with a hole.
    let mut shapes: Vec<Vec<Voxel>> = Vec::new();
    let mut solid = Vec::new();
    for x in 0..4 {
        for y in 0..4 {
            for z in 0..4 {
                solid.push(v(x, y, z));
            }
        }
    }
    shapes.push(solid);
    shapes.push(vec![
        Voxel {
            x: 0,
            y: 0,
            z: 0,
            rgb: [200, 10, 10],
        },
        Voxel {
            x: 1,
            y: 0,
            z: 0,
            rgb: [200, 10, 10],
        },
        Voxel {
            x: 2,
            y: 0,
            z: 0,
            rgb: [10, 10, 200],
        },
        Voxel {
            x: 0,
            y: 1,
            z: 0,
            rgb: [200, 10, 10],
        },
        Voxel {
            x: 0,
            y: 2,
            z: 0,
            rgb: [10, 10, 200],
        },
    ]);
    let mut checker = Vec::new();
    for x in 0..5 {
        for z in 0..5 {
            if (x + z) % 2 == 0 {
                checker.push(v(x, 0, z));
            }
        }
    }
    shapes.push(checker);
    let mut shell = Vec::new();
    for x in 0..5u8 {
        for y in 0..5u8 {
            for z in 0..5u8 {
                let edge = [x, y, z].iter().any(|&c| c == 0 || c == 4);
                if edge && !(x == 2 && y == 2) {
                    shell.push(v(x, y, z));
                }
            }
        }
    }
    shapes.push(shell);
    for shape in &shapes {
        let naive = mesh(shape, 10);
        let merged = mesh_greedy(shape, 10);
        assert_eq!(unit_faces(&naive, 10), unit_faces(&merged, 10));
        assert!(merged.len() <= naive.len());
    }
}

#[test]
fn greedy_merges_a_solid_block_into_six_quads() {
    let mut solid = Vec::new();
    for x in 0..10 {
        for y in 0..10 {
            for z in 0..10 {
                solid.push(v(x, y, z));
            }
        }
    }
    // Naive: 600 unit faces, 3600 vertices. Merged: one quad per side, 36 vertices.
    assert_eq!(mesh(&solid, 10).len(), 600 * 6);
    assert_eq!(mesh_greedy(&solid, 10).len(), 36);
}

#[test]
fn greedy_keeps_colours_apart() {
    // Two touching cells of different colour: the shared faces do not exist, but the outer faces of each
    // colour must not merge across the colour boundary.
    let a = Voxel {
        x: 0,
        y: 0,
        z: 0,
        rgb: [1, 2, 3],
    };
    let b = Voxel {
        x: 1,
        y: 0,
        z: 0,
        rgb: [4, 5, 6],
    };
    let merged = mesh_greedy(&[a, b], 10);
    // Top and bottom of each cell can merge into one 2x1 strip, but the colours stay separate per quad.
    for q in merged.chunks(6) {
        let rgb = q[0].rgb;
        assert!(q.iter().all(|p| p.rgb == rgb));
    }
    assert_eq!(unit_faces(&mesh(&[a, b], 10), 10), unit_faces(&merged, 10));
}

#[test]
fn packed_quads_cover_the_same_faces_as_mesh() {
    use terrane_core::fine::{pack, QUANT};
    let mut shape = Vec::new();
    for x in 0..4 {
        for y in 0..3 {
            for z in 0..5 {
                if (x + y + z) % 3 != 0 {
                    shape.push(Voxel {
                        x,
                        y,
                        z,
                        rgb: [60, 120, 30 + x * 10],
                    });
                }
            }
        }
    }
    let naive = mesh(&shape, 10);
    let quads = pack(&mesh_greedy(&shape, 10));
    // Every quad is four vertices and six indices; the bytes are 8 and 2 each.
    assert_eq!(quads.verts.len() % 4, 0);
    assert_eq!(quads.indices.len(), quads.verts.len() / 4 * 6);
    assert_eq!(
        quads.bytes(),
        quads.verts.len() * 8 + quads.indices.len() * 2
    );
    // Rebuild the six-vertex list from the indexed quads and compare the unit faces.
    let mut six = Vec::new();
    for tri in quads.indices.chunks(6) {
        for &i in tri {
            let p = quads.verts[i as usize];
            six.push(Vert {
                pos: [
                    p.pos[0] as f32 / QUANT,
                    p.pos[1] as f32 / QUANT,
                    p.pos[2] as f32 / QUANT,
                ],
                rgb: [p.rgb[0], p.rgb[1], p.rgb[2]],
                face: p.pos[3],
            });
        }
    }
    assert_eq!(unit_faces(&naive, 10), unit_faces(&six, 10));
    // Positions sit exactly on the 1/10 cell corners that the naive mesh uses.
    assert!(quads
        .verts
        .iter()
        .all(|p| p.pos[..3].iter().all(|&c| c % 6 == 0)));
}

#[test]
fn packing_is_eight_bytes_a_vertex() {
    assert_eq!(std::mem::size_of::<terrane_core::fine::Packed>(), 8);
}

/// A library built on several threads has the same ids and meshes as one built a prop at a time.
#[test]
fn a_library_built_on_threads_matches_one_built_in_order() {
    let props: Vec<Vec<Voxel>> = (0..23u8)
        .map(|k| {
            (0..(k % 7 + 1))
                .map(|i| Voxel {
                    x: (i + k) % 10,
                    y: i,
                    z: (k * 3 + i) % 10,
                    rgb: [k * 9, i * 20, 120],
                })
                .collect()
        })
        .collect();
    let mut seq = Library::new();
    for (k, p) in props.iter().enumerate() {
        let (side, grid) = if k % 5 == 0 { (20, 10) } else { (10, 10) };
        seq.add_box(p, side, grid);
    }
    let items: Vec<(&[Voxel], u8, u8)> = props
        .iter()
        .enumerate()
        .map(|(k, p)| (p.as_slice(), if k % 5 == 0 { 20 } else { 10 }, 10))
        .collect();
    for threads in [1, 3, 8, 64] {
        let par = Library::from_boxes(&items, threads);
        assert_eq!(par.mesh_count(), seq.mesh_count());
        for i in 0..seq.mesh_count() {
            assert_eq!(par.mesh(i), seq.mesh(i), "mesh {i} on {threads} threads");
        }
    }
}
