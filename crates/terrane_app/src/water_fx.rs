//! Water effects thrown as particles (`terrane_core::particles`): spray and mist at the feet of falls, a splash where a
//! body drops into water, and bubbles rising round the head under water. Their own pool, so a busy fall never pushes
//! out a sword's sparks, and drawn with the other particles (translucent, after the water).
//!
//! Only the falls near the eye throw anything, and fewer the further they are, so the cost is a few hundred small
//! particles at most however many falls the world holds. `TERRANE_WATER_FX=off` turns all of it off.

use terrane_core::particles::{hash, Burst, Curve, Place, Pool, Shape, BURST};

/// Falls further than this from the eye throw nothing.
pub const FALL_REACH: f32 = 56.0;
/// At most this many falls throw at once, the nearest.
pub const FALL_MAX: usize = 16;
/// The pool's size: the spray, mist, splashes and bubbles together.
const CAP: usize = 700;
/// With falls v2 the foam needs room of its own.
const CAP_V2: usize = 1100;

/// Falls v2: a churning white foam band, bolder spray and rising mist at the foot of every fall (on by default;
/// `TERRANE_FALLS_V2=off` for the old look). The water shader reads it too, for the falling sheet's streaks.
pub fn falls_v2() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("TERRANE_FALLS_V2").as_deref() != Ok("off"))
}

/// Falls v2 foam: chunky cream-white cubes boiling up where the sheet hits, held at size so they read as solid
/// puffs, some shaded blue-purple underneath. They rise a little, hang, and sink back.
const FOAM: Burst = Burst {
    count: 1,
    shape: Shape::Disc { radius: 1.5 },
    speed: [0.8, 2.0],
    push: [0.0, 1.6, 0.0],
    jitter: 0.35,
    life: [0.55, 1.1],
    size: [0.18, 0.42],
    colors: &[
        [255, 255, 252],
        [250, 252, 255],
        [255, 252, 246],
        [214, 220, 244],
    ],
    gravity: 3.2,
    drag: 1.6,
    curve: Curve::Puff,
    opacity: 0.6,
    glow: true,
    ..BURST
};

/// Falls v2 spray: bigger white flecks kicked well out and up.
const SPRAY_V2: Burst = Burst {
    count: 1,
    shape: Shape::Disc { radius: 0.6 },
    speed: [1.8, 4.2],
    push: [0.0, 3.0, 0.0],
    jitter: 0.8,
    life: [0.45, 0.95],
    size: [0.07, 0.13],
    colors: &[[252, 252, 250], [230, 242, 248]],
    gravity: 12.0,
    drag: 0.9,
    curve: Curve::Hold,
    opacity: 1.0,
    ..BURST
};

/// Falls v2 mist: large soft vapour that climbs four to six blocks and thins out, warmed by the sky's light.
const MIST_V2: Burst = Burst {
    count: 1,
    shape: Shape::Disc { radius: 1.1 },
    speed: [0.2, 0.6],
    push: [0.0, 1.1, 0.0],
    jitter: 0.3,
    life: [3.0, 4.6],
    size: [0.5, 1.0],
    colors: &[[240, 244, 250], [246, 238, 236]],
    fade: Some([214, 218, 238]),
    gravity: -0.25,
    drag: 0.9,
    curve: Curve::Puff,
    opacity: 0.24,
    ..BURST
};

/// Fine spray thrown up and out where the falling water hits.
const SPRAY: Burst = Burst {
    count: 1,
    shape: Shape::Disc { radius: 0.45 },
    speed: [1.2, 3.2],
    push: [0.0, 2.2, 0.0],
    jitter: 0.6,
    life: [0.35, 0.75],
    size: [0.045, 0.085],
    colors: &[[246, 250, 252], [214, 238, 244], [232, 246, 250]],
    gravity: 13.0,
    drag: 1.0,
    opacity: 0.9,
    ..BURST
};

/// Soft mist rolling off the foot of a fall: big, faint, slow, rising a little as it spreads.
const MIST: Burst = Burst {
    count: 1,
    shape: Shape::Disc { radius: 0.8 },
    speed: [0.25, 0.7],
    push: [0.0, 0.45, 0.0],
    jitter: 0.25,
    life: [1.8, 3.0],
    size: [0.45, 0.8],
    colors: &[[238, 245, 248], [226, 238, 244]],
    fade: Some([214, 228, 236]),
    gravity: -0.12,
    drag: 1.4,
    curve: Curve::Puff,
    opacity: 0.2,
    ..BURST
};

/// A body dropping into water: a crown of spray.
const SPLASH: Burst = Burst {
    count: 26,
    shape: Shape::Ring { radius: 0.35 },
    speed: [1.0, 2.6],
    push: [0.0, 3.6, 0.0],
    jitter: 0.8,
    life: [0.4, 0.8],
    size: [0.05, 0.1],
    colors: &[[246, 250, 252], [214, 238, 244]],
    gravity: 14.0,
    drag: 0.8,
    opacity: 0.9,
    ..BURST
};

/// Bubbles rising round the head under water.
const BUBBLES: Burst = Burst {
    count: 1,
    shape: Shape::Ball { radius: 0.35 },
    speed: [0.05, 0.2],
    push: [0.0, 0.0, 0.0],
    jitter: 0.1,
    life: [0.9, 1.6],
    size: [0.04, 0.075],
    colors: &[[220, 246, 250], [196, 236, 244]],
    gravity: -3.2,
    drag: 2.5,
    curve: Curve::Hold,
    opacity: 0.7,
    ..BURST
};

/// Particles a second from one fall at the reach's near end, by its height in blocks: taller falls spray more.
fn spray_rate(height: f32) -> f32 {
    40.0 * (height / 6.0).clamp(0.5, 1.6)
}
fn mist_rate(height: f32) -> f32 {
    5.0 * (height / 6.0).clamp(0.5, 1.6)
}
/// Falls v2 scale by drop height. Small single drops get a strong floor (Nate, PC check 13 Dec): a lone 3-4 block
/// fall has few feet, so it needs more per foot than a cascade to show.
fn v2_scale(height: f32) -> f32 {
    // Under 6 blocks a drop gets a flat 2.0: still see-through puffs, but a fuller band at its foot (PC check).
    // A ramp step (two cells, `Mesh::water_falls`) is a ripple over a lip, not a fall: a light touch only.
    if height < 3.0 {
        0.6
    } else if height < 6.0 {
        2.0
    } else {
        (height / 6.0).clamp(1.5, 2.4)
    }
}

pub struct WaterFx {
    pub pool: Pool,
    on: bool,
    v2: bool,
    /// The sky's daylight, 0 at night to 1 at noon: the self-lit foam dims with it (set each frame by the app).
    pub daylight: f32,
    /// Fractional particles carried to the next frame, so slow rates still throw.
    carry: f32,
    /// The body was in the water last frame.
    was_in: bool,
}

impl Default for WaterFx {
    fn default() -> Self {
        Self::new()
    }
}

impl WaterFx {
    pub fn new() -> Self {
        Self {
            pool: Pool::with_cap(if falls_v2() { CAP_V2 } else { CAP }),
            on: std::env::var("TERRANE_WATER_FX").as_deref() != Ok("off"),
            v2: falls_v2(),
            daylight: 1.0,
            carry: 0.0,
            was_in: false,
        }
    }

    /// How many of `rate` a second fall in this frame, carrying the fraction (a counter-hashed share, not a clock, so
    /// runs repeat).
    fn take(&mut self, rate: f32, dt: f32) -> u16 {
        let want = rate * dt + self.carry;
        let n = want.floor();
        self.carry = want - n;
        n.min(64.0) as u16
    }

    /// One frame: throw from the falls near the eye (`falls`, from `water::Renderer::falls_near`), a splash when the
    /// body drops in, bubbles while the eye is under, then move everything on by `dt`.
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        dt: f32,
        eye: [f32; 3],
        falls: &[[f32; 4]],
        feet: [f32; 3],
        in_water: bool,
        water_top: f32,
        fall_speed: f32,
        eye_under: bool,
    ) {
        if !self.on {
            self.pool.clear();
            return;
        }
        for (i, f) in falls.iter().enumerate() {
            let d = ((f[0] - eye[0]).powi(2) + (f[1] - eye[1]).powi(2) + (f[2] - eye[2]).powi(2))
                .sqrt();
            let near = (1.0 - d / FALL_REACH).clamp(0.0, 1.0);
            if near <= 0.0 {
                continue;
            }
            let place = Place::yaw(
                [f[0], f[1] - 0.05, f[2]],
                hash(self.pool.spin, i as u32, 7) * 6.283,
            );
            if self.v2 {
                let k = v2_scale(f[3]) * near;
                let n = self.take(95.0 * k, dt);
                if n > 0 {
                    // Near-white by day, a cool blue-purple grey at night (never black); a third take a slight shade.
                    let d = self.daylight.clamp(0.0, 1.0);
                    let l = |a: f32, b: f32| (a + (b - a) * d) as u8;
                    let tint = [l(92.0, 248.0), l(100.0, 250.0), l(138.0, 252.0)];
                    // Lifted a little so the puffs sit on the pool, not half under it.
                    let lift = Place::yaw(
                        [f[0], f[1] + 0.2, f[2]],
                        hash(self.pool.spin, i as u32, 9) * 6.283,
                    );
                    // A taller drop lands wider and harder: a broader foam band, bigger puffs, spray and mist thrown higher.
                    let g = (f[3] / 6.0).clamp(1.0, 2.2);
                    let foam = Burst {
                        shape: Shape::Disc {
                            radius: 1.5 * (f[3] / 6.0).clamp(0.8, 2.0),
                        },
                        size: [FOAM.size[0] * g.sqrt(), FOAM.size[1] * g.sqrt()],
                        push: [0.0, FOAM.push[1] * g.sqrt(), 0.0],
                        ..FOAM
                    };
                    foam.emit_count(&mut self.pool, &lift, n, Some(tint));
                }
                // Spray and mist rise well over the drop's own height: at a short fall they hung over the lip as a pale
                // box and cut the river off from the fall (Nate, 14 Dec). They grow in from 1 and 3 blocks of drop.
                let tall = |lo: f32, hi: f32| ((f[3] - lo) / (hi - lo)).clamp(0.0, 1.0);
                let n = self.take(45.0 * k * tall(1.0, 4.0), dt);
                if n > 0 {
                    let g = (f[3] / 6.0).clamp(1.0, 2.2);
                    Burst {
                        speed: [SPRAY_V2.speed[0] * g, SPRAY_V2.speed[1] * g],
                        push: [0.0, SPRAY_V2.push[1] * g, 0.0],
                        ..SPRAY_V2
                    }
                    .emit_count(&mut self.pool, &place, n, None);
                }
                let n = self.take(16.0 * k * tall(3.0, 7.0), dt);
                if n > 0 {
                    let g = (f[3] / 6.0).clamp(1.0, 2.2);
                    Burst {
                        shape: Shape::Disc { radius: 1.1 * g },
                        push: [0.0, MIST_V2.push[1] * g, 0.0],
                        size: [MIST_V2.size[0] * g.sqrt(), MIST_V2.size[1] * g.sqrt()],
                        ..MIST_V2
                    }
                    .emit_count(&mut self.pool, &place, n, None);
                }
                continue;
            }
            let n = self.take(spray_rate(f[3]) * near, dt);
            if n > 0 {
                SPRAY.emit_count(&mut self.pool, &place, n, None);
            }
            let n = self.take(mist_rate(f[3]) * near, dt);
            if n > 0 {
                MIST.emit_count(&mut self.pool, &place, n, None);
            }
        }
        // Dropping in: the feet cross the surface going down fast enough to throw water.
        if in_water && !self.was_in && fall_speed > 3.0 && water_top > 0.0 {
            let place = Place::yaw([feet[0], water_top - 0.1, feet[2]], 0.0);
            let k = ((fall_speed - 3.0) / 8.0).clamp(0.3, 1.0);
            SPLASH.emit_count(
                &mut self.pool,
                &place,
                (SPLASH.count as f32 * k) as u16,
                None,
            );
        }
        self.was_in = in_water;
        if eye_under {
            let n = self.take(5.0, dt);
            if n > 0 {
                let place = Place::yaw([eye[0], eye[1] - 0.2, eye[2]], 0.0);
                BUBBLES.emit_count(&mut self.pool, &place, n, None);
            }
        }
        self.pool.step(dt);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_near_fall_sprays_and_a_far_one_does_not() {
        let mut fx = WaterFx::new();
        fx.on = true;
        for _ in 0..30 {
            fx.update(
                1.0 / 60.0,
                [0.0, 50.0, 0.0],
                &[[3.0, 48.0, 0.0, 6.0]],
                [0.0; 3],
                false,
                0.0,
                0.0,
                false,
            );
        }
        assert!(fx.pool.len() > 10, "{} particles", fx.pool.len());
        let mut far = WaterFx::new();
        far.on = true;
        for _ in 0..30 {
            far.update(
                1.0 / 60.0,
                [0.0, 50.0, 0.0],
                &[[90.0, 48.0, 0.0, 6.0]],
                [0.0; 3],
                false,
                0.0,
                0.0,
                false,
            );
        }
        assert_eq!(far.pool.len(), 0);
    }

    #[test]
    fn dropping_into_water_splashes_once() {
        let mut fx = WaterFx::new();
        fx.on = true;
        fx.update(
            0.016,
            [0.0; 3],
            &[],
            [0.0, 47.9, 0.0],
            true,
            48.0,
            8.0,
            false,
        );
        let after = fx.pool.len();
        assert!(after > 10);
        fx.update(
            0.016,
            [0.0; 3],
            &[],
            [0.0, 47.5, 0.0],
            true,
            48.0,
            8.0,
            false,
        );
        assert!(fx.pool.len() <= after);
    }
}

#[cfg(test)]
mod bench {
    use super::*;
    use crate::actor::Frame;

    /// `cargo test --release -p terrane_app --lib water_fx_bench -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn water_fx_bench() {
        let mut fx = WaterFx::new();
        fx.on = true;
        let falls: Vec<[f32; 4]> = (0..8).map(|i| [i as f32 * 3.0, 48.0, 4.0, 6.0]).collect();
        let eye = [10.0, 50.0, 0.0];
        for _ in 0..600 {
            fx.update(1.0 / 60.0, eye, &falls, [0.0; 3], false, 0.0, 0.0, false);
        }
        let mut frame = Frame::default();
        let n = 2000;
        let (mut up, mut dr, mut split) = (0.0, 0.0, 0.0);
        for _ in 0..n {
            let t0 = std::time::Instant::now();
            fx.update(1.0 / 60.0, eye, &falls, [0.0; 3], false, 0.0, 0.0, false);
            let t1 = std::time::Instant::now();
            frame.clear();
            frame.particles(&fx.pool, glam::Vec3::from_array(eye));
            let t2 = std::time::Instant::now();
            split += crate::actor::bench_split(&frame);
            up += (t1 - t0).as_secs_f64();
            dr += (t2 - t1).as_secs_f64();
        }
        println!(
            "BENCH water_fx (gpu particles {}): {} particles, update {:.4} ms, draw {:.4} ms, upload split {:.4} ms, {} verts + {} boxes, {:.1} KB",
            crate::gpu_particles::on(),
            fx.pool.len(),
            up * 1e3 / n as f64,
            dr * 1e3 / n as f64,
            split * 1e3 / n as f64,
            frame.world.len(),
            frame.boxes.len(),
            (frame.world.len() * 32 + frame.boxes.len() * crate::gpu_particles::BOX_BYTES as usize) as f64 / 1024.0
        );
    }
}
