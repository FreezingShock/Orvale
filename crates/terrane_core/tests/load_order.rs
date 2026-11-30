//! The build order: chunks near the camera first (nearest first), then coarse rings, then finer rings nearest first.
use terrane_core::{lod, ChunkPos, CS};

fn view(cam: (i32, i32, i32)) -> Vec<ChunkPos> {
    lod::select(cam, 6, 5)
}

/// Squared distance from the camera to a chunk's centre, in blocks, in full 3D.
fn dist2(p: &ChunkPos, cam: (i32, i32, i32)) -> i64 {
    let s = (CS as i64) << p.lod;
    let c = |v: i32, o: i32| v as i64 * s + s / 2 - o as i64;
    let (dx, dy, dz) = (c(p.x, cam.0), c(p.y, cam.1), c(p.z, cam.2));
    dx * dx + dy * dy + dz * dz
}

/// Squared horizontal distance from the camera to a chunk's centre.
fn horiz2(p: &ChunkPos, cam: (i32, i32, i32)) -> i64 {
    let s = (CS as i64) << p.lod;
    let c = |v: i32, o: i32| v as i64 * s + s / 2 - o as i64;
    let (dx, dz) = (c(p.x, cam.0), c(p.z, cam.2));
    dx * dx + dz * dz
}

fn is_near(p: &ChunkPos, cam: (i32, i32, i32)) -> bool {
    horiz2(p, cam) <= lod::NEAR_BLOCKS * lod::NEAR_BLOCKS
}

#[test]
fn order_is_a_permutation_of_the_set() {
    let cam = (3, 64, -9);
    let set = view(cam);
    let mut got = lod::load_order(cam, set.clone());
    let mut want = set;
    got.sort_by_key(|p| (p.lod, p.x, p.y, p.z));
    want.sort_by_key(|p| (p.lod, p.x, p.y, p.z));
    assert_eq!(got, want);
}

#[test]
fn the_near_zone_comes_first() {
    for cam in [(0, 64, 0), (-200, 64, 517), (40, 64, -70)] {
        let order = lod::load_order(cam, view(cam));
        let near = order.iter().filter(|p| is_near(p, cam)).count();
        assert!(near > 0);
        assert!(
            order[..near].iter().all(|p| is_near(p, cam)),
            "a far chunk came before the near zone at {cam:?}"
        );
    }
}

#[test]
fn the_near_zone_is_nearest_first() {
    let cam = (40, 64, -70);
    let order = lod::load_order(cam, view(cam));
    let near: Vec<i64> = order
        .iter()
        .filter(|p| is_near(p, cam))
        .map(|p| dist2(p, cam))
        .collect();
    assert!(near.windows(2).all(|w| w[0] <= w[1]));
}

#[test]
fn the_rest_go_coarse_to_fine() {
    let cam = (-200, 64, 517);
    let order = lod::load_order(cam, view(cam));
    let rest: Vec<&ChunkPos> = order.iter().filter(|p| !is_near(p, cam)).collect();
    for pair in rest.windows(2) {
        assert!(
            pair[0].lod >= pair[1].lod,
            "{:?} built before {:?}",
            pair[0],
            pair[1]
        );
    }
}

#[test]
fn the_rest_are_nearest_first_within_a_level() {
    let cam = (40, 64, -70);
    let order = lod::load_order(cam, view(cam));
    for level in 0..5u8 {
        let d: Vec<i64> = order
            .iter()
            .filter(|p| p.lod == level && !is_near(p, cam))
            .map(|p| dist2(p, cam))
            .collect();
        assert!(
            d.windows(2).all(|w| w[0] <= w[1]),
            "level {level} not nearest first"
        );
    }
}

#[test]
fn zero_near_radius_is_coarse_first_throughout() {
    let cam = (0, 64, 0);
    let order = lod::load_order_within(cam, view(cam), 0);
    assert!(order.windows(2).all(|w| w[0].lod >= w[1].lod));
}

#[test]
fn order_does_not_depend_on_input_order() {
    let cam = (12, 64, 33);
    let mut shuffled = view(cam);
    shuffled.reverse();
    let a = lod::load_order(cam, view(cam));
    let b = lod::load_order(cam, shuffled);
    assert_eq!(a, b);
}
