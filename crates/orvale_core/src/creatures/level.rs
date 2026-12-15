//! Hostile levels: a zombie or skeleton is Lv. 1 near the spawn and grows slowly stronger the farther out it spawns, up
//! to Lv. 100 (docs/game/CREATURES.md, "Levels").
//!
//! The level comes only from where the creature first stands: its flat distance from the world origin (where the spawn
//! plaza is) gives a smooth level, and a deterministic spread from that block (up to about two levels either way, most
//! often less) makes the levels a natural range rather than exact rings. The same place always gives the same levels.
//! Passive creatures have no level. Every number a level changes goes through [`Scale`], so the balance lives in one table.

/// The lowest and highest level.
pub const MIN: u8 = 1;
pub const MAX: u8 = 100;
/// Everything within this many blocks of the origin is Lv. 1 (hostiles never spawn closer than 60 anyway).
pub const FREE_RADIUS: f32 = 60.0;
/// Blocks per level past `FREE_RADIUS` (Nate, 13 Dec: about one level per 30 blocks). Lv. 100 sits at
/// `FREE_RADIUS + 99 * STEP` (3,030 blocks).
pub const STEP: f32 = 30.0;
/// The widest a creature's level strays from the smooth level of its spot, in levels. The stray is triangular (the sum
/// of two rolls), so most land within one level and a few reach two.
pub const SPREAD: f32 = 2.5;

/// Health, damage and Combat XP gained per level above 1 (0.04 is +4% a level).
pub const HEALTH_PER_LEVEL: f32 = 0.04;
pub const DAMAGE_PER_LEVEL: f32 = 0.025;
pub const XP_PER_LEVEL: f32 = 0.03;
/// Passive creatures (sheep, hares, deer, foxes): health and Combat XP as above, at about half the health rate, and
/// drops +0.5% a level. A drop's count is multiplied by `1 + DROP_PER_LEVEL * above`, Fortune-style: the whole part is
/// guaranteed and the fraction is the chance of one more (a Lv. 100 deer averages about 1.5 of each drop).
pub const PASSIVE_HEALTH_PER_LEVEL: f32 = 0.02;
pub const PASSIVE_XP_PER_LEVEL: f32 = 0.03;
pub const DROP_PER_LEVEL: f32 = 0.005;
/// Extra move speed at Lv. 100, and how much shorter a skeleton's reload is at Lv. 100 (both grow evenly from Lv. 1).
pub const SPEED_AT_MAX: f32 = 0.15;
pub const RELOAD_CUT_AT_MAX: f32 = 0.20;

/// The smooth level of ground `dist` blocks (flat) from the origin, before any spread: 1.0 inside `FREE_RADIUS`,
/// then rising one per `STEP`, held at `MAX`.
pub fn smooth(dist: f32) -> f32 {
    if !dist.is_finite() || dist <= FREE_RADIUS {
        return f32::from(MIN);
    }
    (f32::from(MIN) + (dist - FREE_RADIUS) / STEP).min(f32::from(MAX))
}

/// The whole level of ground `dist` blocks from the origin, before any spread.
pub fn base(dist: f32) -> u8 {
    smooth(dist).floor() as u8
}

/// The flat distance of `feet` from the origin.
pub fn distance(feet: [f32; 3]) -> f32 {
    (feet[0] * feet[0] + feet[2] * feet[2]).sqrt()
}

/// The level a hostile spawning with its feet at `feet` gets in the world of `seed`: the smooth level of its spot plus
/// a triangular stray of up to `SPREAD` either way, from a hash of the block it stands on, rounded. Inside
/// `FREE_RADIUS` it is always Lv. 1.
pub fn roll(feet: [f32; 3], seed: u64) -> u8 {
    let dist = distance(feet);
    if !dist.is_finite() || dist <= FREE_RADIUS {
        return MIN;
    }
    let (x, z) = (feet[0].floor() as i32, feet[2].floor() as i32);
    let h = super::spawn::mix(
        seed ^ (x as u32 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ (z as u32 as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
            ^ 0x4C45_5645_4C53,
    );
    let a = (h >> 40) as f32 / (1u64 << 24) as f32;
    let b = ((h >> 16) & 0xFF_FFFF) as f32 / (1u64 << 24) as f32;
    let stray = (a + b - 1.0) * SPREAD;
    // The uncapped level, so ground well past Lv. 100 always rolls 100 rather than straying below it.
    let raw = f32::from(MIN) + (dist - FREE_RADIUS) / STEP;
    clamp((raw + stray).round().min(f32::from(MAX)) as i32)
}

/// `n` held to `MIN..=MAX`.
pub fn clamp(n: i32) -> u8 {
    n.clamp(i32::from(MIN), i32::from(MAX)) as u8
}

/// What a level multiplies. Lv. 1 is all ones.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scale {
    pub health: f32,
    pub damage: f32,
    pub xp: f32,
    /// Walking and running speed.
    pub speed: f32,
    /// A skeleton's time between shots (below 1 is faster).
    pub reload: f32,
    /// How many of each drop a kill gives (1 is the table as written; passive creatures only).
    pub drops: f32,
}

impl Scale {
    pub const ONE: Scale = Scale {
        health: 1.0,
        damage: 1.0,
        xp: 1.0,
        speed: 1.0,
        reload: 1.0,
        drops: 1.0,
    };

    pub fn of(level: u8) -> Scale {
        let above = f32::from(clamp(i32::from(level)) - MIN);
        let share = above / f32::from(MAX - MIN);
        Scale {
            health: 1.0 + HEALTH_PER_LEVEL * above,
            damage: 1.0 + DAMAGE_PER_LEVEL * above,
            xp: 1.0 + XP_PER_LEVEL * above,
            speed: 1.0 + SPEED_AT_MAX * share,
            reload: 1.0 - RELOAD_CUT_AT_MAX * share,
            drops: 1.0,
        }
    }

    /// A passive creature's scale at `level`: the gentler health and XP, drops that grow, and no change to speed or
    /// damage (they have neither).
    pub fn passive(level: u8) -> Scale {
        let above = f32::from(clamp(i32::from(level)) - MIN);
        Scale {
            health: 1.0 + PASSIVE_HEALTH_PER_LEVEL * above,
            damage: 1.0,
            xp: 1.0 + PASSIVE_XP_PER_LEVEL * above,
            speed: 1.0,
            reload: 1.0,
            drops: 1.0 + DROP_PER_LEVEL * above,
        }
    }
}

/// The nameplate's level tag ("Lv. 12") and its colour, by band: cream 1-24, gold 25-49, orange 50-74, red 75-100.
pub fn tag(level: u8) -> (String, [u8; 3]) {
    (format!("Lv. {level}"), band_rgb(level))
}

/// The colour of a level's band.
pub fn band_rgb(level: u8) -> [u8; 3] {
    match level {
        0..=24 => [0xF2, 0xE6, 0xC8],
        25..=49 => [0xF2, 0xC2, 0x4E],
        50..=74 => [0xF0, 0x8A, 0x3C],
        _ => [0xE8, 0x4A, 0x4A],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spawn_ring_is_level_one() {
        for d in [0.0, 30.0, 59.9, FREE_RADIUS] {
            assert_eq!(base(d), 1, "{d}");
        }
        // No spread inside the free radius, whatever the seed.
        for s in 0..50u64 {
            assert_eq!(roll([40.0, 70.0, -30.0], s), 1);
        }
    }

    #[test]
    fn levels_climb_slowly_to_a_hundred() {
        assert_eq!(base(FREE_RADIUS + 29.0), 1);
        assert_eq!(base(FREE_RADIUS + 30.0), 2);
        assert_eq!(base(330.0), 10);
        assert_eq!(base(1_530.0), 50);
        assert_eq!(base(3_030.0), 100);
        assert_eq!(base(1.0e7), 100);
        assert_eq!(base(f32::INFINITY), 1);
        let mut last = 0;
        for d in (0..12_000).step_by(37) {
            let lv = base(d as f32);
            assert!(lv >= last && (MIN..=MAX).contains(&lv));
            last = lv;
        }
    }

    #[test]
    fn spread_is_small_and_repeatable() {
        // Around Lv. 40 ground: levels stay within the spread, repeat, and form a range that is busiest in the middle.
        let mut count = [0u32; 7];
        for i in 0..2000 {
            let feet = [1_000.0 + (i % 50) as f32, 60.0, 700.0 + (i / 50) as f32];
            let lv = roll(feet, 7);
            assert_eq!(lv, roll(feet, 7));
            let off = f32::from(lv) - smooth(distance(feet));
            assert!(off.abs() <= SPREAD + 0.5, "{lv} {off}");
            count[(off.round() as i32 + 3) as usize] += 1;
        }
        let near = count[2] + count[3] + count[4];
        assert!(near > 1400, "{count:?}");
        assert!(count[1] > 0 && count[5] > 0, "{count:?}");
        // A different seed gives different levels on the same ground.
        let differs = (0..50).any(|i| {
            let f = [2_000.0 + i as f32, 0.0, 0.0];
            roll(f, 1) != roll(f, 2)
        });
        assert!(differs);
        assert_eq!(roll([20_000.0, 0.0, 0.0], 3), MAX);
    }

    #[test]
    fn scale_matches_the_table() {
        assert_eq!(Scale::of(1), Scale::ONE);
        let top = Scale::of(MAX);
        assert!((top.health - 4.96).abs() < 1e-4);
        assert!((top.damage - 3.475).abs() < 1e-4);
        assert!((top.xp - 3.97).abs() < 1e-4);
        assert!((top.speed - 1.15).abs() < 1e-4);
        assert!((top.reload - 0.80).abs() < 1e-4);
        // Out-of-range levels clamp.
        assert_eq!(Scale::of(0), Scale::ONE);
        assert_eq!(Scale::of(255), top);
    }

    #[test]
    fn tags_by_band() {
        assert_eq!(tag(12).0, "Lv. 12");
        assert_eq!(band_rgb(24), band_rgb(1));
        assert_ne!(band_rgb(25), band_rgb(24));
        assert_ne!(band_rgb(50), band_rgb(49));
        assert_ne!(band_rgb(75), band_rgb(74));
        assert_eq!(band_rgb(100), band_rgb(75));
    }
}
