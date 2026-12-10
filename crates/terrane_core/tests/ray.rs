//! Block picking: the ray walk over a known scene and over real terrain.
use terrane_core::block::BlockId;
use terrane_core::{
    block::{Block as B, AIR},
    mesh::WATER,
    ray::cast,
    world::World,
};

fn world() -> World {
    World::new(7, 1 << 28, None)
}

/// Clear a column from y 240 to 300, so the test scene has known air above and below its blocks.
fn clear_column(w: &mut World, x: i32, z: i32) {
    for y in 240..=300 {
        w.set_block(x, y, z, AIR);
    }
}

#[test]
fn looking_down_hits_the_top_face() {
    let mut w = world();
    let (x, z) = (5, 5);
    clear_column(&mut w, x, z);
    w.set_block(x, 250, z, B::Marble as BlockId);
    let hit = cast(
        &mut w,
        [x as f32 + 0.5, 252.5, z as f32 + 0.5],
        [0.0, -1.0, 0.0],
        10.0,
    )
    .expect("the marble block is in reach");
    assert_eq!(hit.block, [x, 250, z]);
    assert_eq!(hit.id, B::Marble as BlockId);
    assert_eq!(hit.normal, [0, 1, 0]);
    assert!(
        (hit.distance - 1.5).abs() < 1e-4,
        "distance {}",
        hit.distance
    );
    assert_eq!(hit.cell_in_front(), Some([x, 251, z]));
}

#[test]
fn looking_sideways_hits_the_face_that_faces_the_eye() {
    let mut w = world();
    let (x, z) = (20, 20);
    for dx in -4..=1 {
        w.set_block(x + dx, 250, z, AIR);
    }
    w.set_block(x, 250, z, B::Marble as BlockId);
    // Eye 3.5 blocks to the -x side of the marble, looking +x: the hit is its -x face.
    let hit = cast(
        &mut w,
        [x as f32 - 3.5, 250.5, z as f32 + 0.5],
        [1.0, 0.0, 0.0],
        10.0,
    )
    .expect("in reach");
    assert_eq!(hit.block, [x, 250, z]);
    assert_eq!(hit.normal, [-1, 0, 0]);
    assert!((hit.distance - 3.5).abs() < 1e-4);
    assert_eq!(hit.cell_in_front(), Some([x - 1, 250, z]));
}

#[test]
fn nothing_beyond_the_reach() {
    let mut w = world();
    let (x, z) = (20, 20);
    for dx in -4..=1 {
        w.set_block(x + dx, 250, z, AIR);
    }
    w.set_block(x, 250, z, B::Marble as BlockId);
    let from = [x as f32 - 3.5, 250.5, z as f32 + 0.5];
    assert!(
        cast(&mut w, from, [1.0, 0.0, 0.0], 3.0).is_none(),
        "3 blocks does not reach 3.5"
    );
    assert!(cast(&mut w, from, [1.0, 0.0, 0.0], 4.0).is_some());
}

#[test]
fn water_is_not_a_target() {
    let mut w = world();
    let (x, z) = (40, 40);
    clear_column(&mut w, x, z);
    w.set_block(x, 250, z, WATER);
    w.set_block(x, 249, z, B::Marble as BlockId);
    let hit = cast(
        &mut w,
        [x as f32 + 0.5, 252.5, z as f32 + 0.5],
        [0.0, -1.0, 0.0],
        10.0,
    )
    .expect("the marble under the water");
    assert_eq!(hit.block, [x, 249, z], "the ray passes through the water");
    assert!((hit.distance - 2.5).abs() < 1e-4);
}

#[test]
fn starting_inside_a_block_has_no_face_to_place_on() {
    let mut w = world();
    let (x, z) = (60, 60);
    clear_column(&mut w, x, z);
    w.set_block(x, 250, z, B::Marble as BlockId);
    let hit = cast(
        &mut w,
        [x as f32 + 0.5, 250.5, z as f32 + 0.5],
        [0.0, 1.0, 0.0],
        5.0,
    )
    .expect("standing in the block counts as a hit");
    assert_eq!(hit.normal, [0, 0, 0]);
    assert_eq!(hit.distance, 0.0);
    assert_eq!(hit.cell_in_front(), None);
}

#[test]
fn a_ray_into_open_air_misses() {
    let mut w = world();
    let (x, z) = (80, 80);
    clear_column(&mut w, x, z);
    assert!(cast(
        &mut w,
        [x as f32 + 0.5, 252.5, z as f32 + 0.5],
        [0.0, 1.0, 0.0],
        20.0
    )
    .is_none());
}

#[test]
fn zero_and_non_finite_directions_hit_nothing() {
    let mut w = world();
    assert!(cast(&mut w, [0.5, 100.5, 0.5], [0.0, 0.0, 0.0], 10.0).is_none());
    assert!(cast(&mut w, [0.5, 100.5, 0.5], [f32::NAN, 0.0, 0.0], 10.0).is_none());
    assert!(cast(&mut w, [f32::INFINITY, 100.5, 0.5], [1.0, 0.0, 0.0], 10.0).is_none());
}

#[test]
fn a_ray_down_hits_real_terrain_at_its_surface() {
    let mut w = world();
    let (x, z) = (100, 100);
    let top = w.surface_y(x, z, 300);
    // Skip water on top of the ground: the ray passes through it, so the target is the first solid block.
    let mut y = top;
    while w.get_block(x, y, z) == WATER {
        y -= 1;
    }
    let hit = cast(
        &mut w,
        [x as f32 + 0.5, top as f32 + 20.5, z as f32 + 0.5],
        [0.0, -1.0, 0.0],
        60.0,
    )
    .expect("terrain under the camera");
    assert_eq!(hit.block, [x, y, z]);
    assert_eq!(hit.normal, [0, 1, 0]);
    assert_eq!(hit.cell_in_front(), Some([x, y + 1, z]));
}
