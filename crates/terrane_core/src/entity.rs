//! Bodies for creatures that walk the block grid: gravity, steering speed, stepping up one block, swimming up in
//! water, knockback, and collision with solid cells. Pure maths over a cell lookup (`Ground`), so it has no window,
//! no GPU and no dependencies, and runs in `cargo test`.
//!
//! - `Body`: an axis-aligned box standing on `feet` (the centre of its bottom face), `half` wide each way and
//!   `height` tall. It moves in fixed ticks of `TICK` seconds, so a creature ends in the same place at any frame
//!   rate. The caller keeps the time left over and draws between `prev` and `feet` (`Body::shown`).
//! - `Drive`: what the creature's mind asks for this tick: a horizontal velocity to reach, how quickly, and a jump.
//! - `probe`: what lies one step ahead (open floor, a step up, a wall, a drop, water), so a mind can steer without
//!   pathfinding: no walking off a ledge deeper than it allows, no walking into the sea.
//! - `ray`: a ray against a body's box, for aiming at creatures.
//!
//! Each axis is moved on its own and undone if the box would sit inside a solid cell. A sideways move that hits a
//! wall one block high, while standing, lifts the body onto it (the step up), the way the player's body does.
//! Knockback is a velocity: the steering pulls it back toward the wished speed, so it dies away by itself.
//!
//! Generic engine code: no creature names. What a creature is and how it thinks is the game's.

use crate::player::{gravity_step, jump_speed};

/// Seconds in one body tick.
pub const TICK: f32 = 1.0 / 30.0;
/// The most ticks one `advance` call runs: a long stall (a menu, a hitch) does not make bodies race to catch up.
pub const MAX_TICKS: u32 = 6;
/// A small gap kept between the box and the faces it touches, so float rounding never counts as overlap.
const EPS: f32 = 1e-3;
/// Upward speed a body swims toward while its middle is in water, in blocks per second.
const SWIM_UP: f32 = 1.4;
/// How fast a body in water reaches `SWIM_UP`, per second.
const SWIM_ACCEL: f32 = 6.0;
/// Share of the steering a body has in the air: it keeps most of its speed, so knockback carries.
const AIR_CONTROL: f32 = 0.15;
/// Share of the steering a body has in water.
const WATER_CONTROL: f32 = 0.5;

/// What a body reads from the world: whether a cell stops it, and whether a cell is water.
pub trait Ground {
    fn solid(&mut self, x: i32, y: i32, z: i32) -> bool;
    fn water(&mut self, x: i32, y: i32, z: i32) -> bool;
}

/// What a creature asks of its body for one tick.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Drive {
    /// The horizontal velocity to reach, in blocks per second (x, z).
    pub wish: [f32; 2],
    /// How quickly the body reaches `wish` on the ground, per second (higher is snappier).
    pub accel: f32,
    /// Jump this tick if standing.
    pub jump: bool,
}

/// A creature's body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    /// The centre of the bottom face, now and one tick ago.
    pub feet: [f32; 3],
    pub prev: [f32; 3],
    /// Blocks per second.
    pub vel: [f32; 3],
    /// Half the width (x and z), and the height, in blocks.
    pub half: f32,
    pub height: f32,
    pub on_ground: bool,
    /// The body's middle is in water.
    pub in_water: bool,
    /// The last tick ran into a wall it could not step up.
    pub bumped: bool,
    /// The last tick stepped up onto a block.
    pub stepped: bool,
    /// The height of the last fall that ended on the ground, in blocks (0 until one lands).
    pub landed_from: f32,
    /// The highest the feet were since the body last stood.
    top: f32,
}

impl Body {
    pub fn new(feet: [f32; 3], half: f32, height: f32) -> Body {
        Body {
            feet,
            prev: feet,
            vel: [0.0; 3],
            half,
            height,
            on_ground: false,
            in_water: false,
            bumped: false,
            stepped: false,
            landed_from: 0.0,
            top: feet[1],
        }
    }

    /// Where to draw the body, `alpha` (0 to 1) of the way from the last tick to this one.
    pub fn shown(&self, alpha: f32) -> [f32; 3] {
        let a = alpha.clamp(0.0, 1.0);
        [0, 1, 2].map(|i| self.prev[i] + (self.feet[i] - self.prev[i]) * a)
    }

    /// The box as min and max corners.
    pub fn bounds(&self) -> [f32; 6] {
        let [x, y, z] = self.feet;
        [
            x - self.half,
            y,
            z - self.half,
            x + self.half,
            y + self.height,
            z + self.half,
        ]
    }

    /// The middle of the box.
    pub fn centre(&self) -> [f32; 3] {
        [self.feet[0], self.feet[1] + self.height * 0.5, self.feet[2]]
    }

    /// A push: horizontal `speed` along `dir` (x, z; need not be unit length) and `lift` upward. It replaces the
    /// body's own speed, and the steering pulls it back over the next ticks.
    pub fn knock(&mut self, dir: [f32; 2], speed: f32, lift: f32) {
        let len = (dir[0] * dir[0] + dir[1] * dir[1]).sqrt();
        if len > 1e-5 {
            self.vel[0] = dir[0] / len * speed;
            self.vel[2] = dir[1] / len * speed;
        }
        self.vel[1] = self.vel[1].max(lift);
        self.on_ground = false;
    }

    /// One tick of movement.
    pub fn tick(&mut self, ground: &mut impl Ground, drive: Drive) {
        self.prev = self.feet;
        self.bumped = false;
        self.stepped = false;
        let mid = self.feet[1] + self.height * 0.5;
        self.in_water = ground.water(
            self.feet[0].floor() as i32,
            mid.floor() as i32,
            self.feet[2].floor() as i32,
        );
        let control = if self.in_water {
            WATER_CONTROL
        } else if self.on_ground {
            1.0
        } else {
            AIR_CONTROL
        };
        let k = (drive.accel * control * TICK).clamp(0.0, 1.0);
        self.vel[0] += (drive.wish[0] - self.vel[0]) * k;
        self.vel[2] += (drive.wish[1] - self.vel[2]) * k;
        if self.in_water {
            let k = (SWIM_ACCEL * TICK).min(1.0);
            self.vel[1] += (SWIM_UP - self.vel[1]) * k;
        } else if drive.jump && self.on_ground {
            self.vel[1] = jump_speed();
        } else {
            self.vel[1] = gravity_step(self.vel[1], TICK);
        }
        let was_on_ground = self.on_ground;
        for axis in [0, 2] {
            let step = self.vel[axis] * TICK;
            if step == 0.0 {
                continue;
            }
            self.feet[axis] += step;
            if !self.overlaps(ground) {
                continue;
            }
            // A wall one block high: stand on it, if there is room above.
            if was_on_ground || self.in_water {
                self.feet[1] += 1.0;
                if !self.overlaps(ground) {
                    self.stepped = true;
                    continue;
                }
                self.feet[1] -= 1.0;
            }
            self.feet[axis] -= step;
            self.vel[axis] = 0.0;
            self.bumped = true;
        }
        let dy = self.vel[1] * TICK;
        self.feet[1] += dy;
        self.on_ground = false;
        if self.overlaps(ground) {
            if dy < 0.0 {
                // Down onto a floor: the top of the cell the feet went into.
                self.feet[1] = (self.feet[1] + EPS).floor() + 1.0;
                if self.overlaps(ground) {
                    // A fall through a thin gap the rounding missed: go back.
                    self.feet[1] -= dy;
                    self.feet[1] = self.feet[1].max(self.prev[1]);
                }
                self.on_ground = true;
            } else {
                self.feet[1] -= dy;
            }
            self.vel[1] = 0.0;
        }
        if self.on_ground {
            if !was_on_ground {
                self.landed_from = (self.top - self.feet[1]).max(0.0);
            }
            self.top = self.feet[1];
        } else {
            self.top = self.top.max(self.feet[1]);
        }
    }

    /// Whether the box overlaps any solid cell.
    pub fn overlaps(&self, ground: &mut impl Ground) -> bool {
        let lo = |v: f32| (v + EPS).floor() as i32;
        let hi = |v: f32| (v - EPS).floor() as i32;
        let b = self.bounds();
        for y in lo(b[1])..=hi(b[4]) {
            for x in lo(b[0])..=hi(b[3]) {
                for z in lo(b[2])..=hi(b[5]) {
                    if ground.solid(x, y, z) {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// Distance along the ray (origin, unit `dir`) to the body's box, if it hits within `max`.
    pub fn ray(&self, origin: [f32; 3], dir: [f32; 3], max: f32) -> Option<f32> {
        ray_box(origin, dir, self.bounds()).filter(|&t| t <= max)
    }
}

/// Distance along a ray (origin, unit `dir`) to a box given as min and max corners, if the ray meets it ahead.
/// A ray that starts inside the box hits at 0.
pub fn ray_box(origin: [f32; 3], dir: [f32; 3], b: [f32; 6]) -> Option<f32> {
    let mut near = 0.0_f32;
    let mut far = f32::INFINITY;
    for a in 0..3 {
        let (lo, hi) = (b[a], b[a + 3]);
        if dir[a].abs() < 1e-8 {
            if origin[a] < lo || origin[a] > hi {
                return None;
            }
            continue;
        }
        let t1 = (lo - origin[a]) / dir[a];
        let t2 = (hi - origin[a]) / dir[a];
        near = near.max(t1.min(t2));
        far = far.min(t1.max(t2));
        if near > far {
            return None;
        }
    }
    Some(near)
}

/// What lies one step ahead of a body, for steering.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ahead {
    /// Floor at this height change (negative is down), walkable.
    Floor(i32),
    /// A wall two or more blocks high.
    Wall,
    /// A drop deeper than allowed.
    Drop,
    /// Water at the floor ahead.
    Water,
}

/// Looks `reach` blocks ahead of `feet` along `dir` (x, z), for a body that may step up one block and drop at most
/// `max_drop` blocks. Unloaded ground reads as whatever `ground` says for it.
pub fn probe(
    ground: &mut impl Ground,
    feet: [f32; 3],
    dir: [f32; 2],
    reach: f32,
    max_drop: i32,
) -> Ahead {
    let len = (dir[0] * dir[0] + dir[1] * dir[1]).sqrt().max(1e-5);
    let x = (feet[0] + dir[0] / len * reach).floor() as i32;
    let z = (feet[2] + dir[1] / len * reach).floor() as i32;
    let y = (feet[1] + EPS).floor() as i32;
    if ground.solid(x, y, z) {
        // Blocked at the feet: a step up if the cell above it and the head room are clear.
        if !ground.solid(x, y + 1, z) && !ground.solid(x, y + 2, z) {
            return Ahead::Floor(1);
        }
        return Ahead::Wall;
    }
    if ground.solid(x, y + 1, z) {
        return Ahead::Wall;
    }
    for d in 0..=max_drop {
        let below = y - 1 - d;
        if ground.water(x, below + 1, z) || ground.water(x, below, z) {
            return Ahead::Water;
        }
        if ground.solid(x, below, z) {
            return Ahead::Floor(-d);
        }
    }
    Ahead::Drop
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// A test world: solid below y = 0 and in the listed cells, water in the listed cells.
    #[derive(Default)]
    struct Grid {
        solid: HashSet<[i32; 3]>,
        water: HashSet<[i32; 3]>,
    }

    impl Ground for Grid {
        fn solid(&mut self, x: i32, y: i32, z: i32) -> bool {
            y < 0 || self.solid.contains(&[x, y, z])
        }
        fn water(&mut self, x: i32, y: i32, z: i32) -> bool {
            self.water.contains(&[x, y, z])
        }
    }

    fn run(body: &mut Body, g: &mut Grid, drive: Drive, ticks: u32) {
        for _ in 0..ticks {
            body.tick(g, drive);
        }
    }

    #[test]
    fn falls_and_lands_on_the_floor() {
        let mut g = Grid::default();
        let mut b = Body::new([0.5, 6.0, 0.5], 0.3, 1.0);
        run(&mut b, &mut g, Drive::default(), 90);
        assert!(b.on_ground);
        assert!((b.feet[1] - 0.0).abs() < 1e-4, "{}", b.feet[1]);
        assert!((b.landed_from - 6.0).abs() < 0.2, "{}", b.landed_from);
    }

    #[test]
    fn walks_at_the_wished_speed() {
        let mut g = Grid::default();
        let mut b = Body::new([0.5, 0.0, 0.5], 0.3, 1.0);
        b.on_ground = true;
        let drive = Drive {
            wish: [2.0, 0.0],
            accel: 20.0,
            jump: false,
        };
        run(&mut b, &mut g, drive, 60);
        assert!((b.vel[0] - 2.0).abs() < 0.05);
        assert!(b.feet[0] > 3.5 && b.feet[0] < 4.6, "{}", b.feet[0]);
    }

    #[test]
    fn steps_up_one_block_but_not_two() {
        let mut g = Grid::default();
        for x in 3..12 {
            for z in -2..3 {
                g.solid.insert([x, 0, z]);
            }
        }
        let drive = Drive {
            wish: [2.0, 0.0],
            accel: 20.0,
            jump: false,
        };
        let mut b = Body::new([0.5, 0.0, 0.5], 0.3, 1.0);
        b.on_ground = true;
        run(&mut b, &mut g, drive, 90);
        assert!(b.feet[0] > 3.0, "stepped onto the block: {:?}", b.feet);
        assert!((b.feet[1] - 1.0).abs() < 1e-3);

        let mut g = Grid::default();
        for z in -2..3 {
            g.solid.insert([3, 0, z]);
            g.solid.insert([3, 1, z]);
        }
        let mut b = Body::new([0.5, 0.0, 0.5], 0.3, 1.0);
        b.on_ground = true;
        run(&mut b, &mut g, drive, 90);
        assert!(b.feet[0] < 3.0 - 0.29, "stopped at the wall: {:?}", b.feet);
        assert!(b.bumped);
    }

    #[test]
    fn knockback_dies_away_to_the_wished_speed() {
        let mut g = Grid::default();
        let mut b = Body::new([0.5, 0.0, 0.5], 0.3, 1.0);
        b.on_ground = true;
        b.knock([1.0, 0.0], 6.0, 4.0);
        assert!(!b.on_ground);
        run(
            &mut b,
            &mut g,
            Drive {
                accel: 12.0,
                ..Drive::default()
            },
            60,
        );
        assert!(b.on_ground);
        assert!(b.vel[0].abs() < 0.05, "{}", b.vel[0]);
        assert!(b.feet[0] > 1.5, "it travelled: {}", b.feet[0]);
    }

    #[test]
    fn swims_up_in_water() {
        let mut g = Grid::default();
        for y in 0..4 {
            g.water.insert([0, y, 0]);
        }
        let mut b = Body::new([0.5, 0.0, 0.5], 0.3, 1.0);
        run(&mut b, &mut g, Drive::default(), 30);
        assert!(b.feet[1] > 1.0, "{}", b.feet[1]);
    }

    #[test]
    fn same_ticks_give_the_same_place() {
        let mut g = Grid::default();
        g.solid.insert([2, 0, 0]);
        let drive = Drive {
            wish: [1.5, 0.7],
            accel: 10.0,
            jump: false,
        };
        let mut a = Body::new([0.5, 3.0, 0.5], 0.3, 1.0);
        let mut b = a;
        run(&mut a, &mut g, drive, 120);
        run(&mut b, &mut g, drive, 120);
        assert_eq!(a, b);
    }

    #[test]
    fn probe_reads_floor_step_wall_drop_and_water() {
        let mut g = Grid::default();
        g.solid.insert([1, 0, 0]);
        let feet = [0.5, 0.0, 0.5];
        assert_eq!(probe(&mut g, feet, [1.0, 0.0], 0.8, 1), Ahead::Floor(1));
        g.solid.insert([1, 1, 0]);
        assert_eq!(probe(&mut g, feet, [1.0, 0.0], 0.8, 1), Ahead::Wall);
        assert_eq!(probe(&mut g, feet, [0.0, 1.0], 0.8, 1), Ahead::Floor(0));
        // A pit three deep at x = -1.
        let mut g = Grid::default();
        let feet = [0.5, 3.0, 0.5];
        for y in 0..3 {
            g.solid.insert([0, y, 0]);
        }
        assert_eq!(probe(&mut g, feet, [-1.0, 0.0], 0.8, 1), Ahead::Drop);
        assert_eq!(probe(&mut g, feet, [-1.0, 0.0], 0.8, 3), Ahead::Floor(-3));
        g.water.insert([-1, 2, 0]);
        assert_eq!(probe(&mut g, feet, [-1.0, 0.0], 0.8, 3), Ahead::Water);
    }

    #[test]
    fn rays_hit_the_box_ahead_only() {
        let b = Body::new([5.0, 0.0, 0.0], 0.5, 1.0);
        let t = b.ray([0.0, 0.5, 0.0], [1.0, 0.0, 0.0], 10.0).unwrap();
        assert!((t - 4.5).abs() < 1e-5);
        assert!(b.ray([0.0, 0.5, 0.0], [-1.0, 0.0, 0.0], 10.0).is_none());
        assert!(b.ray([0.0, 0.5, 0.0], [1.0, 0.0, 0.0], 4.0).is_none());
        assert!(b.ray([0.0, 3.0, 0.0], [1.0, 0.0, 0.0], 10.0).is_none());
    }
}
