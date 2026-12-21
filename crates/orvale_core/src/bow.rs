//! Bows and arrows as data. A bow is one row of `BOWS`: how long each of its three draw stages takes, how fast and
//! how hard an arrow leaves at each, the pull of gravity on the arrow, its colours and its recipe. Adding a bow is
//! adding a row here (and one `ItemDef` line in `gameplay::data` made by `gameplay::data::bow_item`); no other code
//! names a bow. Skeletons hold the same item: they read the stage in `BowDef::skeleton_stage` and never run out of
//! arrows. Arrows are ammo of their own kinds (`ARROWS`), one material each in the bag.
//!
//! Numbers (Nate asked for three stages that set how far and how strong a shot is, 12 Dec 2026): stage 1 is a short
//! weak shot, stage 2 a medium one (the skeleton's), stage 3 a full draw that crits and knocks back harder.

/// A bag cost, as the recipe tables write it: a material key and a count.
pub type Cost = (&'static str, u32);

/// One draw stage of a bow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stage {
    /// Seconds of draw it takes to reach this stage.
    pub at: f32,
    /// Launch speed, blocks per second.
    pub speed: f32,
    /// Damage before the shooter's Strength and the arrow's own bonus.
    pub damage: f32,
    /// Knockback on a creature, blocks per second.
    pub knock: f32,
    /// A full draw crits: the damage is multiplied by `CRIT_FACTOR`.
    pub crit: bool,
    /// Turn of the shot by up to this many radians at random (a short draw wanders more).
    pub spread: f32,
}

/// What a bow looks like, for its icon, its model in the hand and the skeleton's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BowLook {
    pub wood: [u8; 3],
    pub wood_dark: [u8; 3],
    pub string: [u8; 3],
    pub grip: [u8; 3],
}

/// A bow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BowDef {
    pub key: &'static str,
    pub name: &'static str,
    pub tier: u8,
    pub stages: [Stage; 3],
    /// Blocks per second squared pulling an arrow of this bow down.
    pub gravity: f32,
    /// How much a drawing player's walking slows (1 = not at all).
    pub draw_slow: f32,
    /// The stage a skeleton draws to (0-based).
    pub skeleton_stage: usize,
    pub recipe: &'static [Cost],
    pub look: BowLook,
    pub blurb: &'static str,
}

/// An arrow kind: ammo of one family.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArrowDef {
    pub key: &'static str,
    pub name: &'static str,
    /// Added to the stage's damage.
    pub bonus: f32,
    /// The head's and the trail's colour.
    pub head: [u8; 3],
    pub trail: [u8; 3],
    /// How many one craft makes, and what it costs.
    pub makes: u32,
    pub recipe: &'static [Cost],
}

/// Extra damage on a crit (a full draw).
pub const CRIT_FACTOR: f32 = 1.5;
/// Seconds before a drawn bow may be drawn again, so a click cannot machine-gun.
pub const RECOVER: f32 = 0.18;
/// Fraction of arrows that survive a hit or a block and may be picked up again.
pub const SURVIVE: f32 = 1.0;
/// The bag holds this many arrows a stack (the material limit applies; here for Creative's starter).
pub const STARTER_ARROWS: u32 = 32;

pub const OAK_BOW: BowDef = BowDef {
    key: "orvale:oak_bow",
    name: "Oak Bow",
    tier: 1,
    stages: [
        Stage {
            at: 0.35,
            speed: 18.0,
            damage: 6.0,
            knock: 1.5,
            crit: false,
            spread: 0.05,
        },
        Stage {
            at: 0.7,
            speed: 24.0,
            damage: 12.0,
            knock: 2.5,
            crit: false,
            spread: 0.02,
        },
        Stage {
            at: 1.2,
            speed: 34.0,
            damage: 14.0,
            knock: 4.5,
            crit: true,
            spread: 0.0,
        },
    ],
    gravity: 16.0,
    draw_slow: 0.55,
    skeleton_stage: 1,
    recipe: &[("orvale:stick", 3), ("orvale:wool", 2)],
    look: BowLook {
        wood: [0xB2, 0x7E, 0x4A],
        wood_dark: [0x72, 0x52, 0x42],
        string: [0xEE, 0xE4, 0xC8],
        grip: [0x8A, 0x5A, 0x3E],
    },
    blurb: "Hold right-click to draw. Three stages: the longer the draw, the further and harder the arrow flies.",
};

/// Every bow. Add a row to add a bow.
pub const BOWS: &[BowDef] = &[OAK_BOW];

pub const FLINT_ARROW: ArrowDef = ArrowDef {
    key: "orvale:arrow",
    name: "Arrow",
    bonus: 0.0,
    head: [0x9A, 0x96, 0xA8],
    trail: [0xEE, 0xE4, 0xC8],
    makes: 4,
    // A flint head, a stick shaft and a feather to fly true (13 Dec 2026; it was cobble and wool until feathers and
    // flint existed).
    recipe: &[
        ("orvale:stick", 1),
        ("orvale:flint", 1),
        ("orvale:feather", 1),
    ],
};

/// Extra damage a dye-tipped arrow does over a plain one.
pub const TIPPED_BONUS: f32 = 2.0;

/// A tipped arrow in dye `$i` of `dyes::COLOURS`: four plain arrows and a dye make four. Head and trail take the
/// wool's colour, and the dye soaks in for `TIPPED_BONUS` more damage.
macro_rules! tipped {
    ($i:expr, $c:literal, $title:literal) => {
        ArrowDef {
            key: concat!("orvale:", $c, "_tipped_arrow"),
            name: concat!($title, " Tipped Arrow"),
            bonus: TIPPED_BONUS,
            head: crate::blocks::WOOL_DEFS[$i].color,
            trail: crate::blocks::WOOL_DEFS[$i].color,
            makes: 4,
            recipe: &[(concat!("orvale:", $c, "_dye"), 1), ("orvale:arrow", 4)],
        }
    };
}

/// Every arrow kind: the plain one first, then one tipped kind per dye (in `dyes::COLOURS` order).
pub const ARROWS: &[ArrowDef] = &[
    FLINT_ARROW,
    tipped!(0, "white", "White"),
    tipped!(1, "light_gray", "Light Gray"),
    tipped!(2, "gray", "Gray"),
    tipped!(3, "black", "Black"),
    tipped!(4, "brown", "Brown"),
    tipped!(5, "red", "Red"),
    tipped!(6, "orange", "Orange"),
    tipped!(7, "yellow", "Yellow"),
    tipped!(8, "lime", "Lime"),
    tipped!(9, "green", "Green"),
    tipped!(10, "cyan", "Cyan"),
    tipped!(11, "light_blue", "Light Blue"),
    tipped!(12, "blue", "Blue"),
    tipped!(13, "purple", "Purple"),
    tipped!(14, "magenta", "Magenta"),
    tipped!(15, "pink", "Pink"),
];

/// The index of the arrow kind with material key `key` in `ARROWS`.
pub fn arrow_index(key: &str) -> Option<usize> {
    ARROWS.iter().position(|a| a.key == key)
}

/// The bow with item key `key`.
pub fn def(key: &str) -> Option<&'static BowDef> {
    BOWS.iter().find(|b| b.key == key)
}

/// The arrow kind with material key `key`.
pub fn arrow_def(key: &str) -> Option<&'static ArrowDef> {
    ARROWS.iter().find(|a| a.key == key)
}

/// The stage reached after `held` seconds of draw: 0 for not drawn enough to loose, 1 to 3 otherwise.
pub fn stage_of(def: &BowDef, held: f32) -> usize {
    def.stages.iter().take_while(|s| held >= s.at).count()
}

/// How far into the draw, 0 to 1 (the bow arm's pull and the full-draw shiver).
pub fn pull(def: &BowDef, held: f32) -> f32 {
    (held / def.stages[2].at).clamp(0.0, 1.0)
}

/// The full-draw hold's tremble: how far the whole bow, with its arrow, drifts from its rest place (blocks, in the
/// hand's view axes), `held` seconds into the draw. Nothing before the last stage; then it eases in over most of a
/// second to a slow sway under a hundredth of a block (two sines at 1.9 and 3.1 Hz, so it never ticks or flickers at
/// any frame rate). The bow and the arrow move as one: the string is never shaken on its own.
pub fn tremble(def: &BowDef, held: f32) -> [f32; 3] {
    let past = held - def.stages[2].at - 0.2;
    if past <= 0.0 {
        return [0.0; 3];
    }
    let u = (past / 0.8).clamp(0.0, 1.0);
    let ramp = u * u * (3.0 - 2.0 * u);
    let (a, b) = (held * 12.0, held * 19.5);
    let amp = TREMBLE * ramp;
    [
        amp * (0.7 * a.sin() + 0.3 * (b + 1.1).sin()),
        amp * (0.6 * (a * 0.83 + 2.0).sin() + 0.4 * (b * 0.9).sin()),
        0.0,
    ]
}

/// The largest drift of the full-draw tremble, blocks.
pub const TREMBLE: f32 = 0.0045;

/// A shot ready to fly: its velocity, damage (before Strength), knockback and whether it crits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    pub vel: [f32; 3],
    pub damage: f32,
    pub knock: f32,
    pub crit: bool,
    pub gravity: f32,
}

/// The shot of `def` at 0-based `stage` along unit `dir`, turned by `(yaw, pitch)` radians of spread, with `arrow`.
pub fn shot(def: &BowDef, arrow: &ArrowDef, stage: usize, dir: [f32; 3], turn: [f32; 2]) -> Shot {
    let s = def.stages[stage.min(2)];
    // Turn about the vertical axis, then tilt in the vertical plane.
    let (sy, cy) = turn[0].sin_cos();
    let d = [dir[0] * cy - dir[2] * sy, dir[1], dir[0] * sy + dir[2] * cy];
    let flat = (d[0] * d[0] + d[2] * d[2]).sqrt().max(1e-5);
    let pitch = d[1].atan2(flat) + turn[1];
    let (sp, cp) = pitch.sin_cos();
    let vel = [
        d[0] / flat * cp * s.speed,
        sp * s.speed,
        d[2] / flat * cp * s.speed,
    ];
    let mut damage = s.damage + arrow.bonus;
    if s.crit {
        damage *= CRIT_FACTOR;
    }
    Shot {
        vel,
        damage,
        knock: s.knock,
        crit: s.crit,
        gravity: def.gravity,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stages_are_ordered_and_stronger() {
        for b in BOWS {
            let s = b.stages;
            assert!(s[0].at < s[1].at && s[1].at < s[2].at, "{}", b.key);
            assert!(
                s[0].speed < s[1].speed && s[1].speed < s[2].speed,
                "{}",
                b.key
            );
            assert!(s[0].damage < s[1].damage && s[1].damage < s[2].damage);
            assert!(s[2].crit && !s[0].crit);
            assert!(b.skeleton_stage < 3);
            assert!(!b.recipe.is_empty());
        }
    }

    #[test]
    fn stage_follows_the_draw_time() {
        let b = &OAK_BOW;
        assert_eq!(stage_of(b, 0.0), 0);
        assert_eq!(stage_of(b, 0.34), 0);
        assert_eq!(stage_of(b, 0.35), 1);
        assert_eq!(stage_of(b, 0.8), 2);
        assert_eq!(stage_of(b, 5.0), 3);
        assert!((pull(b, 0.6) - 0.5).abs() < 1e-6);
        assert_eq!(pull(b, 9.0), 1.0);
    }

    #[test]
    fn a_shot_leaves_at_the_stage_speed_along_the_aim() {
        for stage in 0..3 {
            let s = shot(&OAK_BOW, &FLINT_ARROW, stage, [1.0, 0.0, 0.0], [0.0, 0.0]);
            let sp = (s.vel[0].powi(2) + s.vel[1].powi(2) + s.vel[2].powi(2)).sqrt();
            assert!((sp - OAK_BOW.stages[stage].speed).abs() < 1e-3);
            assert!(s.vel[0] > 0.0 && s.vel[1].abs() < 1e-4 && s.vel[2].abs() < 1e-4);
        }
        // A full draw crits for more than the plain damage.
        let full = shot(&OAK_BOW, &FLINT_ARROW, 2, [0.0, 0.0, 1.0], [0.0, 0.0]);
        assert!(full.crit && (full.damage - 14.0 * CRIT_FACTOR).abs() < 1e-4);
        // Spread turns it.
        let up = shot(&OAK_BOW, &FLINT_ARROW, 1, [1.0, 0.0, 0.0], [0.0, 0.3]);
        assert!(up.vel[1] > 0.0);
    }

    #[test]
    fn keys_are_unique() {
        for (i, a) in BOWS.iter().enumerate() {
            assert!(BOWS.iter().skip(i + 1).all(|b| b.key != a.key));
        }
    }
}

#[cfg(test)]
mod tremble_tests {
    use super::*;

    #[test]
    fn tremble_is_small_smooth_and_only_at_full_draw() {
        let d = &OAK_BOW;
        assert_eq!(tremble(d, d.stages[2].at), [0.0; 3]);
        let mut last = tremble(d, d.stages[2].at + 0.2);
        let mut t = d.stages[2].at + 0.2;
        while t < d.stages[2].at + 5.0 {
            t += 1.0 / 60.0;
            let v = tremble(d, t);
            assert!(v[0].abs() <= TREMBLE && v[1].abs() <= TREMBLE);
            // Frame to frame at 60 fps it moves well under a thousandth of a block.
            assert!((v[0] - last[0]).abs() < 0.0012 && (v[1] - last[1]).abs() < 0.0012);
            last = v;
        }
    }
}
