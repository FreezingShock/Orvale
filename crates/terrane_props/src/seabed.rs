//! Seabed rocks and seagrass as library props. The shapes come from `terrane_core::seabed`; this module turns
//! them into a `Library` and places them, so seabed props draw through the same instanced path as every other
//! fine-voxel prop.
//!
//! The core makes a new shape for every seed, but a library holds a fixed list, so it keeps `ROCKS` rock
//! variants and `GRASSES` seagrass variants. A placed prop picks its variant from its seed, so the same spot
//! always shows the same rock. Voxels are tenth-block cells in a `GRID` cell box centred on the prop's base.
use crate::Placed;
use terrane_core::{
    block::COLORS,
    fine::{Library, Voxel},
    seabed::{self, Kind},
};

/// Variants of each kind. Enough that neighbouring props rarely look alike; few enough to keep the library small.
pub const ROCKS: u32 = 24;
pub const GRASSES: u32 = 16;
/// Cells per box edge. The widest rock is about 21 cells and the tallest blade 14.
pub const GRID: u8 = 32;
/// Where the prop's base point sits in the box, in cells, along x and z.
const CENTRE: i32 = (GRID / 2) as i32;
/// One cell is a tenth of a block.
pub const CELL: f32 = 0.1;

/// The seed of a library variant. Spread out so variants differ.
fn variant_seed(v: u32) -> u32 {
    v.wrapping_mul(2_654_435_761).wrapping_add(17)
}

fn voxels(kind: Kind, variant: u32) -> Vec<Voxel> {
    seabed::shape(kind, variant_seed(variant))
        .into_iter()
        .filter_map(|v| {
            let (x, y, z) = (v.at[0] + CENTRE, v.at[1], v.at[2] + CENTRE);
            let fits = |c: i32| (0..GRID as i32).contains(&c);
            if !(fits(x) && fits(y) && fits(z)) {
                return None;
            }
            let c = COLORS[v.block as usize];
            let shade = |c: u8| (c as f32 * v.shade).clamp(0.0, 255.0) as u8;
            Some(Voxel {
                x: x as u8,
                y: y as u8,
                z: z as u8,
                rgb: [shade(c[0]), shade(c[1]), shade(c[2])],
            })
        })
        .collect()
}

/// The seabed library: prop ids `0..ROCKS` are rocks, then `GRASSES` seagrass clumps. `sway[id]` is true
/// for the seagrass. Pass `sway` to `PropLayer::new_with_sway`.
pub struct Seabed {
    pub library: Library,
    pub sway: Vec<bool>,
}

pub fn build() -> Seabed {
    let mut library = Library::new();
    let mut sway = Vec::new();
    for (kind, n) in [(Kind::Rock, ROCKS), (Kind::Seagrass, GRASSES)] {
        for v in 0..n {
            library.add_scaled(&voxels(kind, v), GRID, CELL);
            sway.push(kind == Kind::Seagrass);
        }
    }
    Seabed { library, sway }
}

/// Where each placement's instance origin lands: the prop's base point, less the box centre.
pub fn place(props: &[seabed::Prop]) -> Vec<Placed> {
    let shift = CENTRE as f32 * CELL;
    props
        .iter()
        .map(|p| {
            let (first, n) = match p.kind {
                Kind::Rock => (0, ROCKS),
                Kind::Seagrass => (ROCKS, GRASSES),
            };
            Placed {
                origin: [p.base[0] - shift, p.base[1], p.base[2] - shift],
                prop: first + p.seed % n,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_variant_fits_its_box_and_has_faces() {
        for (kind, n) in [(Kind::Rock, ROCKS), (Kind::Seagrass, GRASSES)] {
            for v in 0..n {
                let shape = seabed::shape(kind, variant_seed(v));
                let kept = voxels(kind, v);
                assert_eq!(
                    kept.len(),
                    shape.len(),
                    "{kind:?} variant {v} was clipped by the box"
                );
                assert!(!kept.is_empty());
            }
        }
    }

    #[test]
    fn library_has_a_full_and_a_half_mesh_per_variant() {
        let s = build();
        let total = (ROCKS + GRASSES) as usize;
        assert_eq!(s.library.prop_count(), total);
        assert_eq!(s.sway.len(), total);
        assert_eq!(s.sway.iter().filter(|&&b| b).count(), GRASSES as usize);
        for m in 0..s.library.mesh_count() {
            assert!(!s.library.mesh(m).is_empty(), "mesh {m} is empty");
            assert_eq!(s.library.mesh(m).len() % 3, 0);
        }
    }

    #[test]
    fn placed_props_use_their_kinds_ids_and_stand_on_the_base_point() {
        let props = [
            seabed::Prop {
                kind: Kind::Rock,
                base: [10.5, 40.0, 7.5],
                seed: 123_456,
            },
            seabed::Prop {
                kind: Kind::Seagrass,
                base: [3.25, 41.0, 9.75],
                seed: 99,
            },
        ];
        let placed = place(&props);
        assert!(placed[0].prop < ROCKS);
        assert!((ROCKS..ROCKS + GRASSES).contains(&placed[1].prop));
        assert_eq!(place(&props), placed, "placement is deterministic");
        // The box centre (cell 16) lands on the base point.
        let centre = CENTRE as f32 * CELL;
        assert!((placed[0].origin[0] + centre - 10.5).abs() < 1e-4);
        assert!((placed[0].origin[1] - 40.0).abs() < 1e-4);
        assert!((placed[1].origin[2] + centre - 9.75).abs() < 1e-4);
    }

    #[test]
    fn a_rock_mesh_rests_on_the_floor_and_a_blade_stays_short() {
        let s = build();
        for v in 0..ROCKS {
            let lowest = s
                .library
                .mesh(2 * v as usize)
                .iter()
                .map(|p| p.pos[1])
                .fold(f32::MAX, f32::min);
            assert!(lowest.abs() < 1e-4, "rock {v} floats at {lowest}");
        }
        for v in ROCKS..ROCKS + GRASSES {
            let top = s
                .library
                .mesh(2 * v as usize)
                .iter()
                .map(|p| p.pos[1])
                .fold(0.0f32, f32::max);
            assert!(top <= 1.41, "seagrass {v} is {top} blocks tall");
        }
    }
}
