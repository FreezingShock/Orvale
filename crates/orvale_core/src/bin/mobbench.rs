//! Creature step cost: how long `Creatures::update` takes per frame with a crowd, on a flat meadow with a few walls.
//! Prints the mean and the worst frame for 12 sheep (the sheep cap), 48 sheep (the hard cap), and a night fight (12
//! sheep plus the hostile caps, 6 zombies and 4 skeletons, hunting and shooting at a player who stands still), at 60
//! frames a second for 60 simulated seconds, after 5 s of warm-up.
//!
//!     cargo run --release -p orvale_core --bin mobbench
//!
//! Write the machine and its core count next to any number you keep (`docs/engine/PERFORMANCE.md`).
use orvale_core::creatures::{Creatures, Fleece, Kind, Senses, World};
use std::time::Instant;
use terrane_core::entity::Ground;
use terrane_core::terrain::Biome;

/// A meadow at y 60 with a low wall every 9 blocks, so bodies step up and steer.
struct Meadow;

impl Ground for Meadow {
    fn solid(&mut self, x: i32, y: i32, z: i32) -> bool {
        y <= 60 || (y == 61 && x.rem_euclid(9) == 0 && z.rem_euclid(5) != 0)
    }
    fn water(&mut self, _x: i32, _y: i32, _z: i32) -> bool {
        false
    }
}

impl World for Meadow {
    fn top(&mut self, x: i32, z: i32, _from: i32) -> Option<i32> {
        Some(if x.rem_euclid(9) == 0 && z.rem_euclid(5) != 0 {
            61
        } else {
            60
        })
    }
    fn biome(&mut self, _x: i32, _z: i32) -> Biome {
        Biome::Meadow
    }
}

fn run(n: usize, hostiles: bool) -> (f64, f64) {
    let mut c = Creatures::new(7);
    let mut w = Meadow;
    let player = [400.0, 61.0, 400.0];
    let mut kinds = vec![Kind::Sheep; n];
    if hostiles {
        kinds.extend([Kind::Zombie; 6]);
        kinds.extend([Kind::Skeleton; 4]);
    }
    for (i, &kind) in kinds.iter().enumerate() {
        let a = i as f32 * 2.4;
        let r = 8.0 + (i as f32).sqrt() * 4.0;
        let feet = [player[0] + a.cos() * r, 61.0, player[2] + a.sin() * r];
        c.summon(kind, feet, Fleece::ALL[i % 4]);
    }
    let s = Senses {
        spawning: false,
        daylight: if hostiles { 0.0 } else { 1.0 },
        ..Senses::at(player)
    };
    let n = kinds.len();
    let dt = 1.0 / 60.0;
    for _ in 0..300 {
        c.update(&mut w, &s, dt);
    }
    let (mut total, mut worst) = (0.0f64, 0.0f64);
    let frames = 3600;
    for _ in 0..frames {
        let t = Instant::now();
        c.update(&mut w, &s, dt);
        let _ = std::hint::black_box(c.shown());
        let us = t.elapsed().as_secs_f64() * 1e6;
        total += us;
        worst = worst.max(us);
    }
    assert_eq!(c.len(), n, "every creature stayed");
    (total / frames as f64, worst)
}

fn main() {
    let cores = std::thread::available_parallelism().map_or(0, |n| n.get());
    println!("mobbench: flat meadow, seed 7, {cores} logical cores, update + shown per frame");
    for (label, n, hostiles) in [
        ("12 sheep", 12, false),
        ("48 sheep", 48, false),
        ("night fight (12 sheep, 6 zombies, 4 skeletons)", 12, true),
    ] {
        let (mean, worst) = run(n, hostiles);
        println!("  {label}: mean {mean:7.1} us, worst {worst:7.1} us");
    }
}
