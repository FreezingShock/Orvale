//! Lighting look switches. Each part of the lighting overhaul (13 Dec 2026) has its own environment variable, so a
//! capture or a bench can turn one part off and compare. All parts are on by default.
//!
//! | Variable | Bit | What it changes (atmosphere.wgsl, shader.wgsl, fine.wgsl, post.wgsl) |
//! | --- | --- | --- |
//! | `TERRANE_NIGHT_DARK=0` | `NIGHT` | Darker, moonlit nights: the full moon lights more than the new moon, lanterns carry the warmth |
//! | `TERRANE_GOLDEN=0` | `GOLDEN` | Stronger, warmer low sun against a cooler lavender shade; a cooler winter sun |
//! | `TERRANE_LEAF_GLOW=0` | `LEAF_GLOW` | Leaves and grass glow warm when the sun is behind them |
//! | `TERRANE_HAZE=0` | `HAZE` | Light-filled haze toward the sun, bluer haze away from it, a little more aerial depth |
//! | `TERRANE_SHOULDER=0` | `SHOULDER` | Soft highlight shoulder: bright light eases toward white instead of clipping |
//! | `TERRANE_WATER_REFLECT=0` | `REFLECT` | Water mirrors the world on screen (screen-space reflections, water.wgsl `ssr`), not only the sky |
//! | `TERRANE_BLOCK_LIGHT=0` | `BAKED` | Light sources light the world through the baked flood fill (warm additive pools, every source, walls stop it); off, the 16 nearest lanterns light per pixel |
//! | `TERRANE_LIGHT_FLICKER=0` | `FLICKER` | Fire light breathes: a slow, gentle flicker in the baked pools |
//!
//! `TERRANE_LIGHTING=old` turns every part off at once (the look before the overhaul). The post pass (tone curve,
//! bloom, colour grade) has its own switches in `post.rs`.
//!
//! The bits ride in `Globals::look.x` as a float (`look_on` in atmosphere.wgsl reads them back).

use std::sync::OnceLock;

pub const NIGHT: u32 = 1;
pub const GOLDEN: u32 = 2;
pub const LEAF_GLOW: u32 = 4;
pub const HAZE: u32 = 8;
pub const SHOULDER: u32 = 16;
pub const REFLECT: u32 = 32;
pub const BAKED: u32 = 64;
pub const FLICKER: u32 = 128;

/// True unless the variable is set to `0`, `off` or `false`.
pub fn on_unless_off(value: Option<&str>) -> bool {
    !matches!(value, Some("0" | "off" | "false"))
}

/// The look bits from a lookup of environment variables (a function, so tests need no real environment).
pub fn flags_from(get: impl Fn(&str) -> Option<String>) -> u32 {
    if get("TERRANE_LIGHTING").as_deref() == Some("old") {
        return 0;
    }
    [
        ("TERRANE_NIGHT_DARK", NIGHT),
        ("TERRANE_GOLDEN", GOLDEN),
        ("TERRANE_LEAF_GLOW", LEAF_GLOW),
        ("TERRANE_HAZE", HAZE),
        ("TERRANE_SHOULDER", SHOULDER),
        ("TERRANE_WATER_REFLECT", REFLECT),
        ("TERRANE_BLOCK_LIGHT", BAKED),
        ("TERRANE_LIGHT_FLICKER", FLICKER),
    ]
    .into_iter()
    .filter(|(name, _)| on_unless_off(get(name).as_deref()))
    .fold(0, |acc, (_, bit)| acc | bit)
}

/// The look bits for this run, read once.
pub fn flags() -> u32 {
    static FLAGS: OnceLock<u32> = OnceLock::new();
    *FLAGS.get_or_init(|| flags_from(|k| std::env::var(k).ok()))
}

/// True when `TERRANE_LIGHTING=old` asks for the whole look before the overhaul (also turns the post pass off).
pub fn old_lighting() -> bool {
    static OLD: OnceLock<bool> = OnceLock::new();
    *OLD.get_or_init(|| std::env::var("TERRANE_LIGHTING").as_deref() == Ok("old"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(pairs: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
        move |k| {
            pairs
                .iter()
                .find(|(n, _)| *n == k)
                .map(|(_, v)| v.to_string())
        }
    }

    #[test]
    fn every_part_is_on_by_default() {
        assert_eq!(
            flags_from(env(&[])),
            NIGHT | GOLDEN | LEAF_GLOW | HAZE | SHOULDER | REFLECT | BAKED | FLICKER
        );
    }

    #[test]
    fn one_part_turns_off_alone() {
        let f = flags_from(env(&[("TERRANE_HAZE", "0")]));
        assert_eq!(f & HAZE, 0);
        assert_ne!(f & NIGHT, 0);
        let f = flags_from(env(&[("TERRANE_NIGHT_DARK", "off")]));
        assert_eq!(f & NIGHT, 0);
    }

    #[test]
    fn old_turns_everything_off() {
        assert_eq!(flags_from(env(&[("TERRANE_LIGHTING", "old")])), 0);
    }

    #[test]
    fn bits_survive_the_float_trip() {
        // The shader reads u32(look.x + 0.5); every combination of the six bits is exact in an f32.
        for b in 0..64u32 {
            assert_eq!((b as f32 + 0.5) as u32, b);
        }
    }
}
