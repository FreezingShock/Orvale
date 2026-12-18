//! Huge old-growth oaks, four hand-shaped variants. Every variant has buttress roots of randomly turned logs, a trunk that
//! tapers and bulges, long arching limbs, and canopy pads at the limb ends with leaf curtains hanging below them.
//!
//! `cell(seed, h, dx, dy, dz)` answers for one offset from the trunk base (`dy` >= 1). The shape is a pure function of
//! the tree's seed and trunk height, so it does not depend on which chunk asks first. A `Plan` (limbs, pads, roots)
//! is built once per (seed, h) and cached per thread.
//!
//! Reach: a tree can put blocks up to `REACH` blocks sideways from its trunk, and `DROP` below its top.
use super::{hash, Cell};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// The farthest a block of a tree can be from its trunk, sideways.
pub const REACH: i32 = 28;
/// How far above the trunk height the crown can reach.
pub const ABOVE: i32 = 14;

/// The four shapes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    /// Wide round dome on long level limbs. Short leaf fringe.
    Spreader,
    /// Low flat pads with long hanging curtains of leaves, like a willow in an oak's body.
    Weeper,
    /// The trunk forks at half height into two leaning stems.
    Twin,
    /// A leaning, knotted trunk with thick crooked limbs.
    Gnarled,
}

pub fn variant_of(seed: u64) -> Variant {
    match (seed >> 5) % 4 {
        0 => Variant::Spreader,
        1 => Variant::Weeper,
        2 => Variant::Twin,
        _ => Variant::Gnarled,
    }
}

struct Limb {
    /// Where the limb leaves the trunk.
    o: [f64; 3],
    dir: [f64; 2],
    len: f64,
    rise: f64,
    sag: f64,
    r0: f64,
    r1: f64,
}

impl Limb {
    fn at(&self, t: f64) -> [f64; 3] {
        [
            self.o[0] + self.dir[0] * t,
            self.o[1] + self.rise * t - self.sag * t * t,
            self.o[2] + self.dir[1] * t,
        ]
    }
}

struct Pad {
    c: [f64; 3],
    rh: f64,
    rv: f64,
}

struct Plan {
    v: Variant,
    seed: u64,
    h: i32,
    /// Trunk lean at the top, in blocks (x, z).
    lean: [f64; 2],
    /// Twin split: height of the fork and the unit direction the stems part along.
    fork: f64,
    part: [f64; 2],
    limbs: Vec<Limb>,
    pads: Vec<Pad>,
    roots: Vec<[f64; 2]>,
    /// Longest leaf curtain, and the share of columns that hang one (percent).
    curtain: i32,
    share: u64,
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }
}

impl Plan {
    fn new(seed: u64, h: i32) -> Plan {
        let v = variant_of(seed);
        let mut r = Rng(seed ^ 0xA5A5_1234);
        let hf = h as f64;
        let ang0 = r.range(0.0, std::f64::consts::TAU);
        let (lean, fork, part) = match v {
            Variant::Gnarled => {
                let a = r.range(0.0, std::f64::consts::TAU);
                let m = r.range(2.0, 3.2);
                ([a.cos() * m, a.sin() * m], 1e9, [1.0, 0.0])
            }
            Variant::Twin => (
                [0.0, 0.0],
                hf * r.range(0.45, 0.55),
                [ang0.cos(), ang0.sin()],
            ),
            _ => ([0.0, 0.0], 1e9, [1.0, 0.0]),
        };
        let (n_limbs, rise, sag, rv_ratio, curtain, share) = match v {
            Variant::Spreader => (6, 0.45, 0.012, 0.72, 2, 30),
            Variant::Weeper => (6, 0.30, 0.022, 0.50, 11, 70),
            Variant::Twin => (6, 0.40, 0.014, 0.66, 4, 40),
            Variant::Gnarled => (5, 0.34, 0.016, 0.62, 5, 45),
        };
        let mut plan = Plan {
            v,
            seed,
            h,
            lean,
            fork,
            part,
            limbs: Vec::new(),
            pads: Vec::new(),
            roots: Vec::new(),
            curtain,
            share,
        };
        // Buttress roots.
        let n_roots = 5 + (r.next() * 2.0) as usize;
        for k in 0..n_roots {
            let a = ang0 + k as f64 * std::f64::consts::TAU / n_roots as f64 + r.range(-0.25, 0.25);
            plan.roots.push([a.cos(), a.sin()]);
        }
        // Limbs, spread round the trunk with jitter, the first one low and long.
        let top_pad_r = 4.2 + hf * 0.07;
        for k in 0..n_limbs {
            let a = ang0
                + 0.7
                + k as f64 * std::f64::consts::TAU / n_limbs as f64
                + r.range(-0.35, 0.35);
            let dir = [a.cos(), a.sin()];
            let y0 = hf * (0.40 + 0.45 * (k as f64 / n_limbs as f64)) + r.range(-1.0, 1.0);
            let len = 6.5 + hf * 0.36 + r.range(-1.5, 1.5);
            let o = plan.stem_point(y0 as i32, k);
            let limb = Limb {
                o: [o[0], y0, o[1]],
                dir,
                len,
                rise: rise + r.range(-0.08, 0.08),
                sag,
                r0: if v == Variant::Gnarled { 2.4 } else { 2.0 },
                r1: 0.75,
            };
            let end = limb.at(len);
            let mid = limb.at(len * 0.62);
            let s = r.range(0.92, 1.12);
            plan.pads.push(Pad {
                c: [end[0], end[1] + 1.0, end[2]],
                rh: top_pad_r * s,
                rv: top_pad_r * s * rv_ratio,
            });
            plan.pads.push(Pad {
                c: [mid[0], mid[1] + 1.0, mid[2]],
                rh: top_pad_r * 0.68 * s,
                rv: top_pad_r * 0.68 * s * rv_ratio,
            });
            plan.limbs.push(limb);
        }
        // Crown cap over the trunk top (over each stem for the twin).
        let top = plan.stem_point(h, 0);
        plan.pads.push(Pad {
            c: [top[0], hf + 1.5, top[1]],
            rh: top_pad_r * 0.95,
            rv: top_pad_r * 0.95 * rv_ratio,
        });
        if v == Variant::Twin {
            let other = plan.stem_point(h, 1);
            plan.pads.push(Pad {
                c: [other[0], hf + 1.0, other[1]],
                rh: top_pad_r * 0.85,
                rv: top_pad_r * 0.85 * rv_ratio,
            });
        }
        plan
    }

    /// The trunk (or stem `k`) centre at height `y`.
    fn stem_point(&self, y: i32, k: usize) -> [f64; 2] {
        let f = (y as f64 / self.h as f64).clamp(0.0, 1.2);
        let mut c = [self.lean[0] * f * f, self.lean[1] * f * f];
        if self.v == Variant::Twin && y as f64 > self.fork {
            let s = (y as f64 - self.fork) * 0.30 * if k % 2 == 0 { 1.0 } else { -1.0 };
            c[0] += self.part[0] * s;
            c[1] += self.part[1] * s;
        }
        c
    }

    fn trunk_radius(&self, y: i32) -> f64 {
        let f = y as f64 / self.h as f64;
        let base = if self.v == Variant::Gnarled { 3.7 } else { 3.3 };
        let mut r = base - (base - 1.9) * f.min(1.0).powf(0.7);
        // Knobbly swell every few blocks.
        let n = hash(y, 3, 71 ^ (self.seed & 0xffff)) % 100;
        if n < 22 {
            r += 0.55;
        }
        if self.v == Variant::Gnarled && (y % 9 == 4 || y % 9 == 5) {
            r += 0.5;
        }
        if self.v == Variant::Twin && y as f64 > self.fork {
            r *= 0.78;
        }
        r
    }

    fn in_trunk(&self, dx: i32, dy: i32, dz: i32) -> bool {
        if dy > self.h {
            return false;
        }
        let r = self.trunk_radius(dy);
        let stems = if self.v == Variant::Twin && dy as f64 > self.fork {
            2
        } else {
            1
        };
        (0..stems).any(|k| {
            let c = self.stem_point(dy, k);
            let (a, b) = (dx as f64 - c[0], dz as f64 - c[1]);
            a * a + b * b <= r * r
        })
    }

    /// Buttress roots: sloping ridges at the foot, built of logs turned at random.
    fn root(&self, dx: i32, dy: i32, dz: i32) -> Option<Cell> {
        if dy > 5 {
            return None;
        }
        for (k, a) in self.roots.iter().enumerate() {
            let along = dx as f64 * a[0] + dz as f64 * a[1];
            let side = (dx as f64 * a[1] - dz as f64 * a[0]).abs();
            if !(1.0..=8.0).contains(&along) {
                continue;
            }
            let width = 1.25 - along * 0.07;
            if side > width {
                continue;
            }
            let top = 4.6 - (along - 1.5).max(0.0) * 0.62 + (k % 2) as f64 * 0.6;
            let d = dy as f64;
            if d <= top {
                // Roots are logs lying every which way: upright, along x or along z.
                let g = hash(dx * 7 + dy, dz, 72 ^ (self.seed & 0xffff)) % 3;
                return Some(Cell::Block(["trunk", "trunk_x", "trunk_z"][g as usize]));
            }
        }
        None
    }

    fn in_limb(&self, dx: i32, dy: i32, dz: i32) -> bool {
        let p = [dx as f64, dy as f64, dz as f64];
        for l in &self.limbs {
            // Cheap box reject.
            if (p[1] - l.o[1]).abs() > l.len + 3.0
                || (p[0] - l.o[0]).abs() > l.len + 3.0
                || (p[2] - l.o[2]).abs() > l.len + 3.0
            {
                continue;
            }
            let mut t = 0.0;
            while t <= l.len {
                let q = l.at(t);
                let r = l.r0 + (l.r1 - l.r0) * (t / l.len);
                let (a, b, c) = (p[0] - q[0], p[1] - q[1], p[2] - q[2]);
                if a * a + b * b + c * c <= r * r {
                    return true;
                }
                t += 0.5;
            }
        }
        false
    }

    fn leaf(&self, dx: i32, dy: i32, dz: i32) -> Option<Cell> {
        let salt = 73 ^ (self.seed & 0xffff);
        let mut hit = false;
        for p in &self.pads {
            let (ux, uy, uz) = (dx as f64 - p.c[0], dy as f64 - p.c[1], dz as f64 - p.c[2]);
            if ux.abs() > p.rh + 1.0 || uz.abs() > p.rh + 1.0 {
                continue;
            }
            let d = (ux / p.rh).powi(2) + (uy / p.rv).powi(2) + (uz / p.rh).powi(2);
            // Ragged edge: a block-level noise eats into the rim.
            let n = (hash(dx * 131 + dy, dz, salt) % 100) as f64 / 100.0;
            if d <= 1.0 - n * 0.30 {
                hit = true;
                break;
            }
            // Hanging curtains below the pad.
            let r = (ux * ux + uz * uz).sqrt() / p.rh;
            if r < 0.92 {
                let hq = hash(dx, dz, 74 ^ (self.seed & 0xffff) ^ (p.c[1] as u64) << 12);
                let outer = r > 0.45;
                let share = if outer { self.share } else { self.share / 3 };
                if hq % 100 < share {
                    let bottom = p.c[1] - p.rv * (1.0 - r * r).max(0.0).sqrt();
                    let len = 1.0 + ((hq >> 8) % self.curtain.max(1) as u64) as f64;
                    let len = if outer { len } else { len * 0.5 };
                    if (dy as f64) < bottom && dy as f64 >= bottom - len {
                        hit = true;
                        break;
                    }
                }
            }
        }
        if !hit {
            return None;
        }
        // Holes so light and sky show through.
        let hh = hash(dx, dy * 131 + dz, salt + 1) % 100;
        if hh < 12 {
            return None;
        }
        Some(Cell::Block(if hh > 88 { "light_leaf" } else { "leaf" }))
    }
}

thread_local! {
    static PLANS: RefCell<HashMap<(u64, i32), Rc<Plan>>> = RefCell::new(HashMap::new());
}

fn plan(seed: u64, h: i32) -> Rc<Plan> {
    PLANS.with(|m| {
        m.borrow_mut()
            .entry((seed, h))
            .or_insert_with(|| Rc::new(Plan::new(seed, h)))
            .clone()
    })
}

/// The block of a huge old oak at an offset from its trunk base (`dy` >= 1).
pub fn cell(seed: u64, h: i32, dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    if dx.abs() > REACH || dz.abs() > REACH {
        return None;
    }
    let p = plan(seed, h);
    if p.in_trunk(dx, dy, dz) || p.in_limb(dx, dy, dz) {
        return Some(Cell::Block("trunk"));
    }
    if let Some(c) = p.root(dx, dy, dz) {
        return Some(c);
    }
    p.leaf(dx, dy, dz)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_variants_have_wood_and_leaves_in_reach() {
        let mut seen = [false; 4];
        for s in 0..400u64 {
            let seed = s * 0x9E37_79B9;
            let v = variant_of(seed);
            seen[v as usize] = true;
            let h = 20 + (s % 6) as i32;
            let (mut wood, mut leaf, mut far) = (0, 0, 0);
            for dy in 1..=h + ABOVE {
                for dx in -REACH..=REACH {
                    for dz in -REACH..=REACH {
                        match cell(seed, h, dx, dy, dz) {
                            Some(Cell::Block("leaf" | "light_leaf")) => {
                                leaf += 1;
                                if dx.abs() >= REACH - 1 || dz.abs() >= REACH - 1 {
                                    far += 1;
                                }
                            }
                            Some(_) => wood += 1,
                            None => {}
                        }
                    }
                }
            }
            assert!(wood > 150, "{v:?} wood {wood}");
            assert!(leaf > 1200, "{v:?} leaf {leaf}");
            assert_eq!(far, 0, "{v:?} leaves hit the reach edge");
            if s > 40 && seen.iter().all(|&b| b) {
                break;
            }
        }
        assert!(seen.iter().all(|&b| b));
    }
}
