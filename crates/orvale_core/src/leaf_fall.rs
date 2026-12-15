//! Leaves that drop from the trees themselves. A canopy block in a dense cluster has a small chance to let one go: a
//! flake the colour of that block and shaped for its species, a pixel-art silhouette (a four-petal cherry blossom, a
//! pointed maple leaf, a plain leaf) that tumbles, flutters and turns edge-on as it drifts down on the wind. Nothing
//! falls from the empty sky: a leaf only ever leaves a tree.
//!
//! The art is code-generated: a flake is a small mask of pixels (`MASK_*`), posed in the world each frame by
//! [`Flake::pixels`] and drawn as tiny cubes through `terrane_core::particles` (the one particle system; no sprite
//! texture). `sample` is pure: it asks the world through a closure, a few lookups a call, and says where drops start.
//! The app (`terrane_app`, the worker's `Cmd::Fall`) runs it four times a second.

use terrane_core::block::{BlockId, AIR};
use terrane_core::particles::{hash, Curve, Particle};

/// The shape a flake is drawn as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Species {
    /// A four-petal cherry blossom: pink petals with a pale centre.
    Cherry,
    /// A pointed maple leaf with a short stem.
    Maple,
    /// A plain leaf, in the block's own colour.
    Leaf,
}

/// One flake about to fall: where it starts (world blocks, fractional), its colour and its species, and the height
/// of the ground under it (`None` when no ground is near enough to land on).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drop {
    pub pos: [f32; 3],
    pub rgb: [u8; 3],
    pub species: Species,
    pub ground: Option<f32>,
}

/// Candidate cells tried per call. Each is a random spot in a ring round the eye.
pub const TRIES: u32 = 256;
/// Most drops one call may return.
pub const MAX_DROPS: usize = 2;
/// Most flakes in the air at once; a new drop past this waits for an old one to land.
pub const MAX_FLAKES: usize = 32;
/// Chance that a dense canopy cell drops a flake when it is tried.
pub const CHANCE: f32 = 0.2;
/// Leaf neighbours (of 26) a cell needs to count as a dense cluster rather than the rim of a crown. A flake from
/// inside a crown falls out through its underside, so the rim is not needed.
pub const DENSE: u32 = 6;
/// The ring a candidate is picked in, in blocks from the eye: nearest and furthest. Drops land 3 to 18 blocks out, in
/// front of the player (within about 35 degrees either side of the view), so they are seen and not only behind.
const NEAR: f32 = 3.0;
const FAR: f32 = 18.0;
/// How far down from a drop the search goes for the ground it lands on.
const SEARCH_DOWN: i32 = 40;
/// A flake that lands lies on the ground this long, then shrinks away.
const REST: f32 = 2.5;
/// The longest a flake may fall before it is dropped: it lands well before this.
const MAX_FALL: f32 = 30.0;
/// Half the width of the view cone the candidates are picked in, radians.
const VIEW: f32 = 0.6;
/// Ring bias: values above 1 pull drops toward the near edge, where the flakes read best.
const NEAR_BIAS: f32 = 1.4;
/// Maples are rare in mixed forest, so a maple canopy cell rolls this many times the base chance.
const MAPLE_BOOST: f32 = 3.0;
/// Pine needles are thinned: only this share of their rolls pass, so spruce does not bury the view in dark specks.
const PINE_KEEP: f32 = 0.15;

// The flake masks. Each character is one pixel: '.' empty, 'p' petal, 'c' centre (cherry); 'm' leaf, 's' stem (maple);
// 'l' leaf (plain). Rows top to bottom.
const MASK_CHERRY: [&str; 5] = [".ppp.", "ppcpp", "pcqcp", "ppcpp", ".ppp."];
const MASK_MAPLE: [&str; 7] = [
    "...m...", "..mmm..", "mmmmmmm", ".mmmmm.", "mmmmmmm", "..mmm..", "...s...",
];
const MASK_LEAF: [&str; 4] = [".ll.", "llll", "llll", ".ll."];

/// Pixel size in blocks: a flake reads at about a third to a half block near the camera.
const PX_CHERRY: f32 = 0.09;
const PX_MAPLE: f32 = 0.07;
const PX_LEAF: f32 = 0.10;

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
    get: impl FnMut(i32, i32, i32) -> BlockId,
    eye: [f32; 3],
    yaw: f32,
    tick: u32,
    out: &mut Vec<Drop>,
) {
    sample_tallied(get, eye, yaw, tick, out, &mut Tally::default());
}

/// What one `sample` call saw, for the log: every block name it looked at, and where the candidates were thrown out.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tally {
    pub tries: u32,
    /// Candidate cells whose block is canopy (a species), and the subset that passed the density test.
    pub canopy: u32,
    pub dense: u32,
    /// Dense cells that rolled and missed the chance.
    pub missed: u32,
    pub drops: u32,
    /// Block names seen at candidate cells, with counts (names are the registry's own).
    pub names: Vec<(&'static str, u32)>,
}

impl Tally {
    fn see(&mut self, name: &'static str) {
        match self.names.iter_mut().find(|(n, _)| *n == name) {
            Some(e) => e.1 += 1,
            None => self.names.push((name, 1)),
        }
    }
}

/// `sample`, also filling `tally` (the look's reasons for each candidate that did not drop).
pub fn sample_tallied(
    mut get: impl FnMut(i32, i32, i32) -> BlockId,
    eye: [f32; 3],
    yaw: f32,
    tick: u32,
    out: &mut Vec<Drop>,
    tally: &mut Tally,
) {
    out.clear();
    for i in 0..TRIES {
        if out.len() >= MAX_DROPS {
            break;
        }
        tally.tries += 1;
        let r = |k: u32| hash(tick, i, k);
        let a = yaw + (r(1) * 2.0 - 1.0) * VIEW;
        let d = NEAR + (FAR - NEAR) * r(2).powf(NEAR_BIAS);
        // Search from 4 below the eye up to 20 above it: a crown's underside is usually overhead, and cherry groves
        // grow tall.
        let y = eye[1] - 4.0 + r(3) * 24.0;
        let x = (eye[0] + a.cos() * d).floor() as i32;
        let z = (eye[2] + a.sin() * d).floor() as i32;
        let y = y.floor() as i32;
        let id = get(x, y, z);
        if let Some(def) = crate::blocks::def(id) {
            tally.see(def.name);
        }
        let Some(species) = species_of(id) else {
            continue;
        };
        tally.canopy += 1;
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
        if leafy < DENSE {
            continue;
        }
        tally.dense += 1;
        let mut chance = CHANCE;
        if species == Species::Maple {
            chance = (chance * MAPLE_BOOST).min(1.0);
        }
        let pine = crate::blocks::def(id).is_some_and(|d| d.name.starts_with("pine"));
        if pine && r(7) >= PINE_KEEP {
            tally.missed += 1;
            continue;
        }
        if r(4) >= chance {
            tally.missed += 1;
            continue;
        }
        tally.drops += 1;
        // The first solid block below the drop: its top is where the flake lands.
        let ground = (1..=SEARCH_DOWN).find_map(|dy| {
            let b = y - dy;
            (get(x, b, z) != AIR && species_of(get(x, b, z)).is_none()).then_some((b + 1) as f32)
        });
        out.push(Drop {
            pos: [
                x as f32 + 0.2 + 0.6 * r(5),
                y as f32 - 0.1,
                z as f32 + 0.2 + 0.6 * r(6),
            ],
            rgb: crate::blocks::color(id),
            species,
            ground,
        });
    }
}

/// A flake in the air: where it is, how it moves, and how it turns. Its look comes from its species mask.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flake {
    pub pos: [f32; 3],
    pub species: Species,
    pub rgb: [u8; 3],
    /// Seconds lived, and the seconds it will live.
    pub age: f32,
    pub life: f32,
    /// Height of the ground it lands on, and the age it landed at (`None` while it is still falling).
    ground: Option<f32>,
    landed: Option<f32>,
    /// Start angle of the tumble and of the flutter, radians.
    phase: f32,
    /// Tumble speed about the vertical axis, radians per second (either way round).
    spin: f32,
    /// Sideways sway amplitude, blocks per second.
    sway: f32,
}

impl Flake {
    /// The flake a drop starts as. `seed` picks its phase, tumble and life, so two flakes from one tree differ.
    pub fn from_drop(d: &Drop, seed: u32) -> Flake {
        let r = |k: u32| hash(seed, k, 9);
        let sway = match d.species {
            Species::Cherry => 0.22,
            Species::Maple => 0.3,
            Species::Leaf => 0.35,
        };
        Flake {
            pos: d.pos,
            species: d.species,
            rgb: d.rgb,
            age: 0.0,
            // A flake with ground under it falls until it lands; one with none drops after a few seconds.
            life: if d.ground.is_some() { MAX_FALL } else { 6.0 },
            ground: d.ground,
            landed: None,
            phase: r(2) * std::f32::consts::TAU,
            spin: (r(3) * 2.0 - 1.0) * 2.4,
            sway,
        }
    }

    /// Blocks per second the flake sinks in still air: a petal floats, a maple leaf drops faster.
    fn fall(&self) -> f32 {
        match self.species {
            Species::Cherry => 1.1,
            Species::Maple => 1.4,
            Species::Leaf => 1.2,
        }
    }

    /// Moves the flake on by `dt` seconds on `wind` (blocks per second, x and z).
    pub fn step(&mut self, dt: f32, wind: [f32; 2]) {
        self.age += dt;
        if self.landed.is_some() {
            return;
        }
        let sway = self.sway * (self.age * 1.3 + self.phase).sin();
        self.pos[0] += (wind[0] * 0.8 + sway) * dt;
        self.pos[1] -= self.fall() * dt;
        self.pos[2] += (wind[1] * 0.8 + sway * 0.5) * dt;
        // Land on the ground: stop, lie flat a hair above it, and rest for `REST` seconds before shrinking away.
        if let Some(g) = self.ground {
            if self.pos[1] <= g {
                self.pos[1] = g + 0.01;
                self.landed = Some(self.age);
                self.life = self.age + REST;
            }
        }
    }

    /// Whether it has lived its life.
    pub fn done(&self) -> bool {
        self.age >= self.life
    }

    /// Its pixels this frame: one small cube each, posed by the tumble (about the vertical) and the flutter (tilting
    /// the flake toward and away from the viewer). Its last half second it shrinks away.
    pub fn pixels(&self, out: &mut Vec<Particle>) {
        let (mask, px): (&[&str], f32) = match self.species {
            Species::Cherry => (&MASK_CHERRY, PX_CHERRY),
            Species::Maple => (&MASK_MAPLE, PX_MAPLE),
            Species::Leaf => (&MASK_LEAF, PX_LEAF),
        };
        let landed = self.landed.is_some();
        // Landed: the flake lies flat on the ground, turned by its phase only. In the air: it tumbles and flutters, and
        // the tilt stays between about 0.05 and 0.85 radians, so a plate is never seen fully edge-on.
        let a = if landed {
            self.phase
        } else {
            self.phase + self.spin * self.age
        };
        let t = 0.45 + 0.4 * (self.age * 1.9 + self.phase).sin();
        let right = [a.cos(), 0.0, -a.sin()];
        let up = if landed {
            [a.sin(), 0.0, a.cos()]
        } else {
            [a.sin() * t.sin(), t.cos(), a.cos() * t.sin()]
        };
        // Fully opaque to the end: the last half second it shrinks to nothing rather than fading through see-through.
        let scale = ((self.life - self.age) / 0.5).clamp(0.0, 1.0);
        let rows = mask.len() as f32;
        let cols = mask[0].len() as f32;
        for (r, row) in mask.iter().enumerate() {
            for (c, ch) in row.bytes().enumerate() {
                if ch == b'.' {
                    continue;
                }
                let u = c as f32 - (cols - 1.0) / 2.0;
                let v = (rows - 1.0) / 2.0 - r as f32;
                let p = [0, 1, 2].map(|k| self.pos[k] + (right[k] * u + up[k] * v) * px);
                let rgb = self.colour(ch, (r + c) % 2 == 0);
                out.push(
                    Particle::new(p, [0.0; 3], 1.0, px * scale, rgb)
                        .curve(Curve::Hold)
                        .plate(right, up),
                );
            }
        }
    }

    /// The colour of one mask character. `light` picks the lighter of two shades, so a flake reads as a leaf, not a
    /// flat sticker.
    fn colour(&self, ch: u8, light: bool) -> [u8; 3] {
        let k = if light { 1.15 } else { 1.0 };
        let shade = |c: [u8; 3], k: f32| c.map(|v| (v as f32 * k).min(255.0) as u8);
        match (self.species, ch) {
            (Species::Cherry, b'c') => [255, 244, 214],
            (Species::Cherry, b'q') => [246, 206, 120],
            (Species::Cherry, _) => shade([255, 184, 214], k),
            (Species::Maple, b's') => [120, 80, 52],
            (Species::Maple, _) => shade([240, 100, 70], k),
            (Species::Leaf, _) => shade(self.rgb, k * 1.25),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terrane_core::block::AIR;

    /// A solid block of canopy `id` (no ground under it), with the air below the bottom layer.
    fn canopy(id: BlockId) -> impl FnMut(i32, i32, i32) -> BlockId {
        move |_, y, _| if y >= 60 { id } else { AIR }
    }

    fn drop_of(species: Species) -> Drop {
        Drop {
            pos: [0.0, 60.0, 0.0],
            rgb: [200, 90, 60],
            species,
            ground: None,
        }
    }

    #[test]
    fn only_tree_canopy_is_canopy() {
        let leaf = crate::blocks::REGISTRY.id_of("leaf").expect("leaf");
        let cherry = crate::blocks::REGISTRY
            .id_of("cherry_leaf")
            .expect("cherry");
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
        let cherry = crate::blocks::REGISTRY
            .id_of("cherry_leaf")
            .expect("cherry");
        let mut total = 0;
        for tick in 0..200 {
            let mut out = Vec::new();
            sample(canopy(cherry), [0.5, 62.0, 0.5], 0.0, tick, &mut out);
            assert!(out.len() <= MAX_DROPS);
            for d in &out {
                assert_eq!(d.species, Species::Cherry);
                assert_eq!(d.rgb, crate::blocks::color(cherry));
                assert!(
                    d.pos[1] >= 59.5,
                    "a flake starts in the canopy, at {}",
                    d.pos[1]
                );
            }
            total += out.len();
        }
        assert!(total > 0, "a solid canopy should drop something");
    }

    #[test]
    fn open_air_and_thin_canopy_drop_nothing() {
        let leaf = crate::blocks::REGISTRY.id_of("leaf").expect("leaf");
        let mut out = Vec::new();
        sample(|_, _, _| AIR, [0.5, 62.0, 0.5], 0.0, 3, &mut out);
        assert!(out.is_empty());
        sample(
            // Lone leaves three blocks apart on every axis: no leaf has a leaf neighbour.
            |x, y, z| {
                if x.rem_euclid(3) == 0 && y.rem_euclid(3) == 0 && z.rem_euclid(3) == 0 {
                    leaf
                } else {
                    AIR
                }
            },
            [0.5, 62.0, 0.5],
            0.0,
            3,
            &mut out,
        );
        assert!(out.is_empty());
    }

    #[test]
    fn each_species_has_its_silhouette() {
        // Pixel counts are the masks' filled cells: the blossom 12, the lobed maple leaf and stem 27, the plain leaf 12.
        let count = |s: Species| {
            let f = Flake::from_drop(&drop_of(s), 1);
            let mut px = Vec::new();
            f.pixels(&mut px);
            px.len()
        };
        assert_eq!(count(Species::Cherry), 21);
        assert_eq!(count(Species::Maple), 27);
        assert_eq!(count(Species::Leaf), 12);
    }

    #[test]
    fn a_flake_falls_drifts_and_fades() {
        let mut f = Flake::from_drop(&drop_of(Species::Maple), 4);
        let y0 = f.pos[1];
        f.step(0.5, [2.0, 0.0]);
        assert!(f.pos[1] < y0, "it falls");
        assert!(f.pos[0] > 0.0, "the wind carries it");
        // In its last half second it shrinks, and every pixel stays fully opaque.
        f.age = f.life - 0.25;
        let mut px = Vec::new();
        f.pixels(&mut px);
        assert!(px.iter().all(|p| p.opacity == 1.0));
        assert!(px
            .iter()
            .all(|p| p.size < PX_CHERRY.max(PX_MAPLE).max(PX_LEAF)));
        assert!(!f.done());
        f.age = f.life;
        assert!(f.done());
    }

    #[test]
    fn a_flake_lands_on_the_ground_and_rests_then_goes() {
        let mut d = drop_of(Species::Cherry);
        d.ground = Some(50.0);
        let mut f = Flake::from_drop(&d, 3);
        for _ in 0..400 {
            f.step(0.05, [0.0, 0.0]);
            if f.landed.is_some() {
                break;
            }
        }
        assert!(f.landed.is_some(), "it lands");
        assert!((f.pos[1] - 50.01).abs() < 1e-4, "it rests on the ground");
        let landed_at = f.age;
        let x_landed = f.pos[0];
        f.step(0.05, [3.0, 0.0]);
        assert!(
            (f.pos[0] - x_landed).abs() < 1e-4,
            "it does not drift once down"
        );
        assert!(!f.done(), "it rests a while");
        f.age = landed_at + REST;
        assert!(f.done());
    }

    #[test]
    fn a_flake_tumbles_so_its_pixels_move() {
        let mut f = Flake::from_drop(&drop_of(Species::Leaf), 7);
        let mut a = Vec::new();
        f.pixels(&mut a);
        f.age += 0.6;
        let mut b = Vec::new();
        f.pixels(&mut b);
        assert_ne!(a[0].pos, b[0].pos, "the pose changes with time");
    }

    /// `cargo test --release -p orvale_core --lib -- --ignored leaf_fall_bench --nocapture`. The cost of `sample` with
    /// a canopy all round, and of posing a full set of flakes for one frame.
    #[test]
    #[ignore]
    fn leaf_fall_bench() {
        let cherry = crate::blocks::REGISTRY
            .id_of("cherry_leaf")
            .expect("cherry");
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
            sample(&mut get, [0.5, 62.0, 0.5], 0.0, tick, &mut out);
            drops += out.len();
        }
        let sample_ms = t.elapsed().as_secs_f64() * 1000.0;
        let flakes: Vec<Flake> = (0..MAX_FLAKES as u32)
            .map(|i| Flake::from_drop(&drop_of(Species::Cherry), i))
            .collect();
        let t = std::time::Instant::now();
        let mut px = Vec::new();
        for _ in 0..calls {
            px.clear();
            for f in &flakes {
                f.pixels(&mut px);
            }
        }
        let pose_ms = t.elapsed().as_secs_f64() * 1000.0;
        println!(
            "leaf_fall_bench: sample {:.4} ms per call (worst case, {:.2} drops per call); pose {} flakes {:.4} ms per frame ({} cubes)",
            sample_ms / calls as f64,
            drops as f64 / calls as f64,
            MAX_FLAKES,
            pose_ms / calls as f64,
            px.len()
        );
    }
}
