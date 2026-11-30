use terrane_core::fine::{
    band, coarse, distance_to_box, mesh, mesh_index, Band, Library, Lod, Voxel, LOD,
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
    assert_eq!(lib.mesh(0).len(), 36);
    assert_eq!(lib.mesh(1).len(), 36);
    assert!(lib.mesh(3).len() <= lib.mesh(2).len());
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
