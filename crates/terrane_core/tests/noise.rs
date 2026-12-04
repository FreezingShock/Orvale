//! Range and determinism checks for the seeded noise every world field is built from.
use terrane_core::noise::{fbm, hash, perlin, rand, smoothstep, value};

/// A spread of sample points, including negative and large coordinates, where floor and cast edge cases live.
fn samples() -> impl Iterator<Item = (f32, f32)> {
    (-40..40).flat_map(|i| (-40..40).map(move |k| (i as f32 * 3.7 + 0.13, k as f32 * 5.3 - 0.41)))
}

#[test]
fn value_fbm_and_perlin_stay_in_unit_range() {
    for seed in [0u64, 7, 0xDEAD_BEEF, u64::MAX] {
        for (x, z) in samples() {
            let v = value(seed, x, z);
            assert!((0.0..=1.0).contains(&v), "value {v} at {x},{z}");
            let f = fbm(seed, x * 0.01, z * 0.01, 4);
            assert!((0.0..=1.0).contains(&f), "fbm {f} at {x},{z}");
            let p = perlin(seed, x * 0.05, z * 0.05);
            assert!((0.0..=1.0).contains(&p), "perlin {p} at {x},{z}");
        }
    }
}

#[test]
fn rand_is_unit_range_and_hash_is_deterministic() {
    for (i, k) in samples().map(|(x, z)| (x as i32, z as i32)) {
        let r = rand(42, i, k);
        assert!((0.0..=1.0).contains(&r));
        assert_eq!(hash(42, i, k), hash(42, i, k));
    }
    // A different seed gives a different stream: all but a few of 1600 points must differ.
    let same = samples()
        .filter(|&(x, z)| hash(1, x as i32, z as i32) == hash(2, x as i32, z as i32))
        .count();
    assert!(same < 4, "{same} collisions between seeds 1 and 2");
}

#[test]
fn smoothstep_clamps_and_is_monotonic() {
    assert_eq!(smoothstep(2.0, 5.0, -10.0), 0.0);
    assert_eq!(smoothstep(2.0, 5.0, 99.0), 1.0);
    assert_eq!(smoothstep(2.0, 5.0, 2.0), 0.0);
    assert_eq!(smoothstep(2.0, 5.0, 5.0), 1.0);
    let mut last = -1.0;
    for i in 0..=100 {
        let s = smoothstep(0.0, 1.0, i as f32 / 100.0);
        assert!(s >= last);
        last = s;
    }
}
