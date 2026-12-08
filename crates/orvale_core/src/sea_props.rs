//! Seabed props (rocks and seagrass) drawn by the prop layer, like plants.
//!
//! `terrane_core::seabed` places one prop per chosen column and gives each its own seed. Drawing a shape per seed
//! would mean one library entry per prop, so instead there is a fixed pool of `FORMS` shapes per kind, built once
//! from `seabed::shape` with fixed seeds. Each prop picks a form from its own seed, then gets its own turn, mirror
//! and size from the same seed. The shape is centred on the prop's base point, as the shape always was, so the
//! placement keeps the seabed's spread and the rock stands where `seabed::props` put it.
//!
//! Shapes are a few blocks across (a rock can be about two), so each form is a 24 x 24 x 24 box at a tenth of a
//! block per cell, which is the fine-voxel size the seabed has always used. `terrane_core::fine::Library::add_box`
//! stores the box. The forms are added after the world's sprites, so their prop ids come last and no plant id moves.

use std::sync::OnceLock;

use terrane_core::{
    block::COLORS,
    fine::{Place, Prop, Voxel},
    seabed::{self, Kind},
};

/// Shapes per kind in the pool.
pub const FORMS: u32 = 12;
/// Cells on each side of a form's box, at `GRID` cells per block.
pub const BOX: u8 = 24;
/// Cells per block, the same tenth-block grid the seabed shapes were written for.
pub const GRID: u8 = 10;
/// Seagrass sways in the wind by this much (`sway` in the prop layer). Rocks do not move.
pub const SEAGRASS_SWAY: f32 = 0.25;
/// Shape coordinates are in tenths of a block from the base, and reach 10 tenths either side of it. The box
/// starts this far in, so every voxel lands at 0 or more.
const OFFSET: i32 = 12;

/// One pool shape: its voxels in the box, its kind, and the centre of its footprint in blocks from the box corner.
pub struct Form {
    pub kind: Kind,
    pub voxels: Vec<Voxel>,
    pub centre: [f32; 2],
}

/// Seeds for the pool. Fixed, so the same forms are built on every run and every platform.
fn pool_seed(kind: Kind, index: u32) -> u32 {
    let k = match kind {
        Kind::Rock => 0x2000_0000,
        Kind::Seagrass => 0x3000_0000,
    };
    k + index * 7 + 1
}

fn build(kind: Kind, index: u32) -> Form {
    let shape = seabed::shape(kind, pool_seed(kind, index));
    let voxels: Vec<Voxel> = shape
        .iter()
        .map(|v| {
            let c = COLORS[v.block as usize];
            let shade = |ch: u8| (ch as f32 * v.shade).clamp(0.0, 255.0) as u8;
            Voxel {
                x: (v.at[0] + OFFSET) as u8,
                y: v.at[1] as u8,
                z: (v.at[2] + OFFSET) as u8,
                rgb: [shade(c[0]), shade(c[1]), shade(c[2])],
            }
        })
        .collect();
    // The footprint's middle: halfway between its outermost cells, in blocks.
    let (mut x0, mut x1, mut z0, mut z1) = (u8::MAX, 0u8, u8::MAX, 0u8);
    for v in &voxels {
        x0 = x0.min(v.x);
        x1 = x1.max(v.x);
        z0 = z0.min(v.z);
        z1 = z1.max(v.z);
    }
    let centre = [
        (x0 as f32 + x1 as f32 + 1.0) * 0.5 / GRID as f32,
        (z0 as f32 + z1 as f32 + 1.0) * 0.5 / GRID as f32,
    ];
    Form {
        kind,
        voxels,
        centre,
    }
}

/// The pool, rocks first, then seagrass. Built once.
pub fn forms() -> &'static [Form] {
    static FORMS_CACHE: OnceLock<Vec<Form>> = OnceLock::new();
    FORMS_CACHE.get_or_init(|| {
        let mut out = Vec::with_capacity(2 * FORMS as usize);
        for kind in [Kind::Rock, Kind::Seagrass] {
            for i in 0..FORMS {
                out.push(build(kind, i));
            }
        }
        out
    })
}

/// The prop id of the first pool form: the number of world sprites, since the pool is added after them.
pub fn first_id() -> u32 {
    static FIRST: OnceLock<u32> = OnceLock::new();
    *FIRST.get_or_init(|| crate::sprites::world_entries().len() as u32)
}

/// Wind sway for each pool form, in library order: rocks, then seagrass.
pub fn sways() -> Vec<f32> {
    forms()
        .iter()
        .map(|f| match f.kind {
            Kind::Rock => 0.0,
            Kind::Seagrass => SEAGRASS_SWAY,
        })
        .collect()
}

/// A cheap, well-mixed hash of a seed and a salt, so each choice for a prop comes from its own bits.
fn mix(x: u32) -> u32 {
    let mut z = x.wrapping_add(0x9E37_79B9);
    z = (z ^ (z >> 16)).wrapping_mul(0x85EB_CA6B);
    z = (z ^ (z >> 13)).wrapping_mul(0xC2B2_AE35);
    z ^ (z >> 16)
}

/// A value in [0, 1) from a seed and a salt.
fn unit(seed: u32, salt: u32) -> f32 {
    mix(seed ^ salt.wrapping_mul(0x27D4_EB2F)) as f32 / (u32::MAX as f32 + 1.0)
}

/// The seabed props of one chunk as prop-layer props. Each keeps the base point `seabed::props` gave it: the
/// form's footprint middle lands on that point after the prop's turn, mirror and size, so a turned rock does not
/// drift off its spot. The prop's cell is the one holding the anchor, and `place` carries the rest.
pub fn fine_props(props: &[seabed::Prop]) -> Vec<Prop> {
    let base_id = first_id();
    let pool = forms();
    props
        .iter()
        .map(|p| {
            let kind_ix = match p.kind {
                Kind::Rock => 0,
                Kind::Seagrass => 1,
            };
            let index = mix(p.seed ^ 0x51) % FORMS;
            let form_ix = kind_ix * FORMS as usize + index as usize;
            let centre = pool[form_ix].centre;
            let turn = unit(p.seed, 0xA1) * std::f32::consts::TAU;
            let mirror = if unit(p.seed, 0xB2) < 0.5 { -1.0 } else { 1.0 };
            let size = 0.85 + 0.3 * unit(p.seed, 0xC3);
            // The same transform `fine.wgsl` applies to a placed prop, about the cell's middle (0.5, 0.5).
            let lx = (centre[0] - 0.5) * mirror;
            let lz = centre[1] - 0.5;
            let (s, c) = turn.sin_cos();
            let px = 0.5 + size * (lx * c - lz * s);
            let pz = 0.5 + size * (lx * s + lz * c);
            let ax = p.base[0] - px;
            let az = p.base[2] - pz;
            let (ox, oz) = (ax.floor(), az.floor());
            Prop {
                x: ox as i32,
                y: p.base[1] as i32,
                z: oz as i32,
                prop: base_id + form_ix as u32,
                place: Place {
                    dx: ax - ox,
                    dz: az - oz,
                    turn,
                    scale: mirror * size,
                    dy: 0.0,
                },
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forms_fit_their_box_and_sit_on_the_floor() {
        for f in forms() {
            assert!(!f.voxels.is_empty());
            assert!(f.voxels.iter().all(|v| v.x < BOX && v.y < BOX && v.z < BOX));
            assert!(f.voxels.iter().any(|v| v.y == 0), "a form floats");
            assert!(f.centre[0] > 0.0 && f.centre[0] < BOX as f32 / GRID as f32);
        }
    }

    #[test]
    fn a_turned_prop_keeps_its_base_point() {
        // Work out where the footprint middle lands for a placed prop, the way fine.wgsl does, and check it is
        // the base point the seabed gave, for several seeds.
        for seed in 0..200u32 {
            let base = [10.0 + 0.3, 5.0, -4.0 + 0.7];
            let p = seabed::Prop {
                kind: if seed % 3 == 0 {
                    Kind::Seagrass
                } else {
                    Kind::Rock
                },
                base,
                seed: seed.wrapping_mul(2654435761),
            };
            let placed = fine_props(&[p])[0];
            let form = &forms()[(placed.prop - first_id()) as usize];
            let (t, k) = (placed.place.turn, placed.place.scale.abs());
            let mirror = if placed.place.scale < 0.0 { -1.0 } else { 1.0 };
            let lx = (form.centre[0] - 0.5) * mirror;
            let lz = form.centre[1] - 0.5;
            let (s, c) = t.sin_cos();
            let wx = placed.x as f32 + placed.place.dx + 0.5 + k * (lx * c - lz * s);
            let wz = placed.z as f32 + placed.place.dz + 0.5 + k * (lx * s + lz * c);
            assert!((wx - base[0]).abs() < 1e-4, "seed {seed}: x {wx}");
            assert!((wz - base[2]).abs() < 1e-4, "seed {seed}: z {wz}");
            assert_eq!(placed.y, 5);
            assert!(placed.place.scale.abs() >= 0.85 && placed.place.scale.abs() <= 1.15);
        }
    }

    #[test]
    fn rock_and_seagrass_forms_use_their_own_ids() {
        let rock = fine_props(&[seabed::Prop {
            kind: Kind::Rock,
            base: [1.5, 2.0, 1.5],
            seed: 99,
        }])[0];
        let grass = fine_props(&[seabed::Prop {
            kind: Kind::Seagrass,
            base: [1.5, 2.0, 1.5],
            seed: 99,
        }])[0];
        assert!(rock.prop < first_id() + FORMS);
        assert!(grass.prop >= first_id() + FORMS);
        assert_eq!(sways().len(), forms().len());
    }
}
