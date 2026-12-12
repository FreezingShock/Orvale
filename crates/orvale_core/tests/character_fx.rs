//! The dwarf's effects: counts, lifetimes, colours and the pool's spin counter that keeps captures repeatable.
use orvale_core::character_fx::{debris, dust, sparks, DUST, DUST_DARK};
use terrane_core::particles::{Particle, Pool};

fn all(pool: &Pool) -> Vec<Particle> {
    pool.visible().copied().collect()
}

#[test]
fn dust_makes_one_grain_per_count_and_alternates_its_colours() {
    let mut pool = Pool::default();
    dust(&mut pool, [0.0, 1.0, 0.0], 6, 1.6, 0.4, 0.12);
    let grains = all(&pool);
    assert_eq!(grains.len(), 6);
    for (i, g) in grains.iter().enumerate() {
        assert_eq!(g.rgb, if i % 2 == 0 { DUST } else { DUST_DARK });
        assert!(!g.glow);
        assert!(g.life > 0.0 && g.life == g.max);
    }
    assert_eq!(pool.spin, 1, "one ring turn per call");
}

#[test]
fn sparks_glow_streak_and_fall_fast() {
    let mut pool = Pool::default();
    pool.spin = 7;
    sparks(&mut pool, [1.0, 2.0, 3.0], 18);
    let s = all(&pool);
    assert_eq!(s.len(), 18);
    assert!(s
        .iter()
        .all(|p| p.glow && p.gravity > 0.0 && p.streak > 0.0 && p.pos == [1.0, 2.0, 3.0]));
    assert_eq!(pool.spin, 8);
}

#[test]
fn the_same_spin_gives_the_same_grains() {
    let (mut a, mut b) = (Pool::default(), Pool::default());
    a.spin = 3;
    b.spin = 3;
    dust(&mut a, [0.0; 3], 8, 1.0, 0.5, 0.1);
    dust(&mut b, [0.0; 3], 8, 1.0, 0.5, 0.1);
    assert_eq!(all(&a), all(&b));
}

#[test]
fn debris_takes_the_block_colour_and_a_shade() {
    let mut pool = Pool::default();
    debris(&mut pool, [0.5, 0.5, 0.5], [200, 100, 40]);
    let d = all(&pool);
    assert_eq!(d.len(), 12);
    assert_eq!(d[0].rgb, [150, 75, 30]);
    assert_eq!(d[1].rgb, [200, 100, 40]);
}
