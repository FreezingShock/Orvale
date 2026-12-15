//! Leaves that drop from the trees themselves. A canopy block in a dense cluster has a small chance to let one go: a flake the colour of that block and shaped for its species (a cherry petal, a maple leaf,
//! a plain leaf). Nothing falls from the empty sky any more: a leaf only ever leaves a tree.
//!
//! `sample` is pure: it asks the world through a closure, a few lookups a call, and says where drops start. The app
//! (`terrane_app`, the worker's `Listen` command) runs it about twice a second, and `flake` turns a drop into the
//! particle it becomes (`terrane_core::particles`, drifting with the one wind field).

use terrane_core::block::BlockId;
use terrane_core::particles::{hash, Curve, Particle};

/// The shape a flake is drawn as. Only cubes and streaks exist in the particle renderer, so the shapes are
/// approximated by size, colour fade and fall speed (a petal is smaller and lighter, a maple leaf bigger and slower).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Species {
    Cherry,
    Maple,
    Leaf,
}

/// One flake about to fall: where it starts (world blocks, fractional), its colour and its species.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drop {
    pub pos: [f32; 3],
    pub rgb: [u8; 3],
    pub species: Species,
}

/// Candidate cells tried per call. Each is a random spot in a ring round the eye.
pub const TRIES: u32 = 24;
/// Most drops one call may return.
pub const MAX_DROPS: usize = 2;
/// Chance that a dense canopy cell drops a flake when it is tried.
pub const CHANCE: f32 = 0.06;
/// Leaf neighbours (of 26) a cell needs to count as a dense cluster rather than the rim of a crown. A flake from
/// inside a crown falls out through its underside, so the rim is not needed.
pub const DENSE: u32 = 14;
/// The ring a candidate is picked in, in blocks from the eye: nearest and furthest.
const NEAR: f32 = 2.0;
const FAR: f32 = 10.0;

/// The species of a tree's canopy block, or `None` when the block is not canopy. Leaf litter, carpets and moss are
/// on the ground, not in a tree, so they never drop.
pub fn species_of(id: BlockId) -> Option<Species> {
    let name = crate::blocks::def(id)?.name;
    if !name.contains("leaf") || name.contains("litter") || name.contains("carpet") {
        return None;
    }
    Some(if name.contains("cherry") {
        Species::Cherry
    } else if name.contains("maple") {
        Species::Maple
    } else {
        Species::Leaf
    })
}

/// Looks for flakes round `eye`. `get(x, y, z)` is the world's block. Pushes up to `MAX_DROPS` drops into `out`
/// (cleared first). `tick` changes every call, so the picks differ from one call to the next.
pub fn sample(
    mut get: impl FnMut(i32, i32, i32) -> BlockId,
    eye: [f32; 3],
    tick: u32,
    out: &mut Vec<Drop>,
) {
    out.clear();
    for i in 0..TRIES {
        if out.len() >= MAX_DROPS {
            break;
        }
        let r = |k: u32| hash(tick, i, k);
        let a = r(1) * std::f32::consts::TAU;
        let d = NEAR + (FAR - NEAR) * r(2).sqrt();
        let y = eye[1] + (r(3) - 0.6) * 8.0;
        let x = (eye[0] + a.cos() * d).floor() as i32;
        let z = (eye[2] + a.sin() * d).floor() as i32;
        let y = y.floor() as i32;
        let id = get(x, y, z);
        let Some(species) = species_of(id) else {
            continue;
        };
        let mut leafy = 0;
        for dy in -1..=1 {
            for dz in -1..=1 {
                for dx in -1..=1 {
                    if (dx, dy, dz) != (0, 0, 0)
                        && species_of(get(x + dx, y + dy, z + dz)).is_some()
                    {
                        leafy += 1;
                    }
                }
            }
        }
        if leafy < DENSE || r(4) >= CHANCE {
            continue;
        }
        out.push(Drop {
            pos: [
                x as f32 + 0.2 + 0.6 * r(5),
                y as f32 - 0.1,
                z as f32 + 0.2 + 0.6 * r(6),
            ],
            rgb: crate::blocks::color(id),
            species,
        });
    }
}

/// The particle a drop becomes: small, slow, drifting on `wind` (blocks per second, x and z) with a little
/// flutter of its own. `spin` picks the flutter, so two flakes from one tree do not fall in step.
pub fn flake(d: &Drop, wind: [f32; 2], spin: u32) -> Particle {
    let f = |k: u32| hash(spin, k, 7) * 2.0 - 1.0;
    let (size, life, fall) = match d.species {
        Species::Cherry => (0.07, 5.0, 0.55),
        Species::Maple => (0.11, 6.5, 0.8),
        Species::Leaf => (0.09, 5.5, 0.7),
    };
    let vel = [
        wind[0] * 0.8 + f(1) * 0.25,
        -fall,
        wind[1] * 0.8 + f(2) * 0.25,
    ];
    let mut p = Particle::new(d.pos, vel, life, size, d.rgb)
        .gravity(0.9)
        .drag(1.2)
        .curve(Curve::Hold)
        .opacity(0.95);
    // A cherry petal pales as it goes; a maple leaf keeps its red.
    if d.species == Species::Cherry {
        p = p.fade_to([255, 226, 236]);
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    use terrane_core::block::AIR;

    /// A solid block of canopy `id` (no ground under it), with the air below the bottom layer.
    fn canopy(id: BlockId) -> impl FnMut(i32, i32, i32) -> BlockId {
        move |_, y, _| if y >= 60 { id } else { AIR }
    }

    #[test]
    fn only_tree_canopy_is_canopy() {
        let leaf = crate::blocks::REGISTRY.id_of("leaf").expect("leaf");
        let cherry = crate::blocks::REGISTRY.id_of("cherry_leaf").expect("cherry");
        let litter = crate::blocks::REGISTRY
            .id_of("maple_leaf_litter")
            .expect("litter");
        let stone = crate::blocks::REGISTRY.id_of("stone").expect("stone");
        assert_eq!(species_of(leaf), Some(Species::Leaf));
        assert_eq!(species_of(cherry), Some(Species::Cherry));
        assert_eq!(
            species_of(crate::blocks::REGISTRY.id_of("maple_leaf").expect("maple")),
            Some(Species::Maple)
        );
        assert_eq!(species_of(litter), None);
        assert_eq!(species_of(stone), None);
    }

    #[test]
    fn a_dense_canopy_drops_flakes_in_its_own_colour() {
        let cherry = crate::blocks::REGISTRY.id_of("cherry_leaf").expect("cherry");
        let mut total = 0;
        for tick in 0..200 {
            let mut out = Vec::new();
            sample(canopy(cherry), [0.5, 62.0, 0.5], tick, &mut out);
            assert!(out.len() <= MAX_DROPS);
            for d in &out {
                assert_eq!(d.species, Species::Cherry);
                assert_eq!(d.rgb, crate::blocks::color(cherry));
                assert!(d.pos[1] >= 59.5, "a flake starts in the canopy, at {}", d.pos[1]);
            }
            total += out.len();
        }
        assert!(total > 0, "a solid canopy should drop something");
    }

    #[test]
    fn open_air_and_thin_canopy_drop_nothing() {
        let leaf = crate::blocks::REGISTRY.id_of("leaf").expect("leaf");
        let mut out = Vec::new();
        // Empty world: no candidate is canopy.
        sample(|_, _, _| AIR, [0.5, 62.0, 0.5], 3, &mut out);
        assert!(out.is_empty());
        // Single leaves with nothing round them: never dense.
        sample(
            |x, y, z| if (x + y + z).rem_euclid(9) == 0 { leaf } else { AIR },
            [0.5, 62.0, 0.5],
            3,
            &mut out,
        );
        assert!(out.is_empty());
    }

    #[test]
    fn a_cherry_flake_is_smaller_than_a_maple_one_and_drifts_with_the_wind() {
        let d = |species| Drop {
            pos: [0.0, 60.0, 0.0],
            rgb: [255, 0, 0],
            species,
        };
        let c = flake(&d(Species::Cherry), [2.0, 0.0], 5);
        let m = flake(&d(Species::Maple), [2.0, 0.0], 5);
        assert!(c.size < m.size);
        assert!(c.vel[0] > 0.0, "the wind carries it");
        assert!(c.vel[1] < 0.0, "it falls");
    }

    /// `cargo test --release -p orvale_core --lib -- --ignored leaf_fall_bench --nocapture`. The cost of one `sample`
    /// call with a canopy all round (the worst case: every candidate is leaves), not counting the world's own lookups.
    #[test]
    #[ignore]
    fn leaf_fall_bench() {
        let cherry = crate::blocks::REGISTRY.id_of("cherry_leaf").expect("cherry");
        let world = |x: i32, y: i32, z: i32| {
            if (60..=66).contains(&y) && (x * 31 + z * 17 + y * 7).rem_euclid(3) != 0 {
                cherry
            } else {
                AIR
            }
        };
        let mut get = world;
        let mut out = Vec::new();
        let calls = 10_000u32;
        let t = std::time::Instant::now();
        let mut drops = 0usize;
        for tick in 0..calls {
            sample(&mut get, [0.5, 62.0, 0.5], tick, &mut out);
            drops += out.len();
        }
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        println!(
            "leaf_fall_bench: {:.4} ms per sample call (worst case), {:.2} drops per call",
            ms / calls as f64,
            drops as f64 / calls as f64
        );
    }
}
