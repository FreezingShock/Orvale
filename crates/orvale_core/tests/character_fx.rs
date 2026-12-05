//! The dwarf's effect specs: counts, lifetimes, colours and the spin counter that keeps captures repeatable.
use orvale_core::character_fx::{dust, sparks, DUST, DUST_DARK};

#[test]
fn dust_makes_one_grain_per_count_and_alternates_its_colours() {
    let mut spin = 0u32;
    let grains = dust(&mut spin, [0.0, 1.0, 0.0], 6, 1.6, 0.4, 0.12);
    assert_eq!(grains.len(), 6);
    for (i, g) in grains.iter().enumerate() {
        assert_eq!(g.rgb, if i % 2 == 0 { DUST } else { DUST_DARK });
        assert!(!g.glow);
        assert!(g.life > 0.0 && g.life == g.max);
    }
    assert_eq!(spin, 1, "one ring turn per call");
}

#[test]
fn sparks_glow_and_fall_fast() {
    let mut spin = 7u32;
    let s = sparks(&mut spin, [1.0, 2.0, 3.0], 18);
    assert_eq!(s.len(), 18);
    assert!(s
        .iter()
        .all(|p| p.glow && p.gravity > 0.0 && p.pos == [1.0, 2.0, 3.0]));
    assert_eq!(spin, 8);
}

#[test]
fn the_same_spin_gives_the_same_grains() {
    let (mut a, mut b) = (3u32, 3u32);
    assert_eq!(
        dust(&mut a, [0.0; 3], 8, 1.0, 0.5, 0.1),
        dust(&mut b, [0.0; 3], 8, 1.0, 0.5, 0.1)
    );
}
