//! The build order: ground under the camera first, then coarse rings, then finer rings nearest first.
use terrane_core::{lod, ChunkPos, CS};

fn view(cam: (i32, i32, i32)) -> Vec<ChunkPos> {
    lod::select(cam, 6, 5)
}

fn is_ground(p: &ChunkPos, cam: (i32, i32, i32)) -> bool {
    p.lod == 0
        && (p.x - cam.0.div_euclid(CS as i32)).abs() <= 1
        && (p.z - cam.2.div_euclid(CS as i32)).abs() <= 1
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
fn ground_under_the_camera_comes_first() {
    let cam = (0, 64, 0);
    let order = lod::load_order(cam, view(cam));
    let ground = order.iter().filter(|p| is_ground(p, cam)).count();
    assert!(ground > 0);
    assert!(order[..ground].iter().all(|p| is_ground(p, cam)));
}

#[test]
fn levels_go_coarse_to_fine_after_the_ground() {
    let cam = (-200, 64, 517);
    let order = lod::load_order(cam, view(cam));
    let rest: Vec<&ChunkPos> = order.iter().filter(|p| !is_ground(p, cam)).collect();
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
fn nearest_first_within_a_level() {
    let cam = (40, 64, -70);
    let order = lod::load_order(cam, view(cam));
    let dist = |p: &ChunkPos| {
        let s = (CS as i64) << p.lod;
        let c = |v: i32, o: i32| v as i64 * s + s / 2 - o as i64;
        let (dx, dy, dz) = (c(p.x, cam.0), c(p.y, cam.1), c(p.z, cam.2));
        dx * dx + dy * dy + dz * dz
    };
    for lod_level in 0..5u8 {
        let d: Vec<i64> = order
            .iter()
            .filter(|p| p.lod == lod_level && !is_ground(p, cam))
            .map(dist)
            .collect();
        assert!(
            d.windows(2).all(|w| w[0] <= w[1]),
            "level {lod_level} not nearest first"
        );
    }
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
