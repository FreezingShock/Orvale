//! What each world sound is made of: footsteps per surface, blocks per matter, and the body's own sounds.
//!
//! The rule for every recipe here: real sounds are mostly noise in a band, not notes. A footstep is a low thump of
//! weight, a short band for the contact, and the surface's own texture (rustle, crunch, grit), with a second, softer
//! contact 50 to 80 ms later for the toe rolling off (heel then toe). Pure tones only appear where the real thing rings:
//! metal, glass and the glint of an ore.
use super::synth::Part::{self, Band, Crackle, Ping, Thump};
use super::{Matter, Surface};

/// A band of noise: starts `at`, centre `hz`, sharpness `q`, level `gain`, rises over `rise`, decays over `decay`.
const fn band(at: f32, hz: f32, q: f32, gain: f32, rise: f32, decay: f32) -> Part {
    Band {
        at,
        hz,
        q,
        gain,
        rise,
        decay,
    }
}

/// A thump of weight whose pitch falls from `from` to `to`.
const fn thump(at: f32, from: f32, to: f32, gain: f32, decay: f32) -> Part {
    Thump {
        at,
        from,
        to,
        gain,
        decay,
    }
}

/// `count` sharp clicks around `hz`, spread over `window` from `at`.
const fn crackle(at: f32, count: u32, hz: f32, q: f32, gain: f32, decay: f32, window: f32) -> Part {
    Crackle {
        at,
        count,
        hz,
        q,
        gain,
        decay,
        window,
    }
}

/// A ringing partial starting `at`.
const fn ring(at: f32, hz: f32, gain: f32, decay: f32) -> Part {
    Ping {
        at,
        hz,
        gain,
        decay,
    }
}

/// One footstep on `s`: heel, surface texture, toe.
pub fn step(s: Surface) -> Vec<Part> {
    match s {
        Surface::Grass => vec![
            thump(0.0, 120.0, 60.0, 0.16, 0.035),
            band(0.0, 340.0, 0.8, 0.10, 0.004, 0.03),
            band(0.004, 3200.0, 0.7, 0.07, 0.02, 0.05),
            crackle(0.0, 14, 4500.0, 2.0, 0.05, 0.006, 0.12),
            band(0.06, 2500.0, 0.8, 0.04, 0.015, 0.045),
        ],
        Surface::Dirt => vec![
            thump(0.0, 110.0, 50.0, 0.22, 0.04),
            band(0.0, 260.0, 1.0, 0.15, 0.003, 0.035),
            crackle(0.0, 6, 1600.0, 2.5, 0.05, 0.006, 0.08),
            band(0.055, 480.0, 1.0, 0.07, 0.003, 0.03),
        ],
        Surface::Stone => vec![
            band(0.0, 2600.0, 3.0, 0.10, 0.0005, 0.006),
            band(0.0, 900.0, 1.5, 0.08, 0.001, 0.02),
            thump(0.0, 160.0, 90.0, 0.12, 0.025),
            crackle(0.0, 5, 5000.0, 3.0, 0.025, 0.003, 0.09),
            band(0.065, 3200.0, 3.0, 0.05, 0.0005, 0.005),
        ],
        Surface::Wood => vec![
            thump(0.0, 180.0, 110.0, 0.16, 0.05),
            band(0.0, 260.0, 5.0, 0.13, 0.001, 0.05),
            band(0.0, 1400.0, 2.0, 0.06, 0.0005, 0.008),
            band(0.07, 300.0, 5.0, 0.07, 0.001, 0.04),
            band(0.07, 1600.0, 2.0, 0.03, 0.0005, 0.006),
        ],
        Surface::Sand => vec![
            thump(0.0, 90.0, 50.0, 0.12, 0.04),
            band(0.0, 1800.0, 0.7, 0.10, 0.015, 0.06),
            crackle(0.01, 25, 6000.0, 1.5, 0.03, 0.004, 0.13),
            band(0.07, 2400.0, 0.7, 0.05, 0.01, 0.05),
        ],
        Surface::Snow => vec![
            thump(0.0, 90.0, 45.0, 0.10, 0.04),
            crackle(0.0, 40, 1800.0, 3.0, 0.08, 0.005, 0.10),
            band(0.0, 2600.0, 0.8, 0.05, 0.008, 0.05),
            crackle(0.07, 15, 2400.0, 3.0, 0.05, 0.004, 0.06),
        ],
        Surface::Gravel => vec![
            thump(0.0, 120.0, 60.0, 0.13, 0.03),
            crackle(0.0, 45, 2200.0, 2.0, 0.08, 0.008, 0.16),
            band(0.0, 900.0, 1.0, 0.07, 0.004, 0.05),
            crackle(0.08, 15, 3200.0, 2.5, 0.05, 0.006, 0.07),
        ],
        Surface::Leaves => vec![
            thump(0.0, 110.0, 55.0, 0.11, 0.03),
            crackle(0.0, 35, 4200.0, 1.8, 0.07, 0.004, 0.14),
            band(0.0, 3000.0, 0.7, 0.05, 0.02, 0.06),
            crackle(0.07, 15, 5000.0, 2.0, 0.05, 0.004, 0.07),
        ],
        Surface::Metal => vec![
            band(0.0, 3000.0, 4.0, 0.08, 0.0005, 0.006),
            thump(0.0, 200.0, 140.0, 0.10, 0.04),
            ring(0.0, 520.0, 0.04, 0.08),
            ring(0.0, 1385.0, 0.025, 0.05),
            band(0.07, 2600.0, 4.0, 0.04, 0.0005, 0.005),
            ring(0.07, 610.0, 0.025, 0.06),
        ],
        Surface::Glass => vec![
            band(0.0, 4500.0, 5.0, 0.08, 0.0003, 0.004),
            thump(0.0, 150.0, 100.0, 0.10, 0.03),
            ring(0.0, 3150.0, 0.025, 0.04),
            band(0.065, 5000.0, 5.0, 0.04, 0.0003, 0.004),
        ],
        Surface::Cloth => vec![
            thump(0.0, 90.0, 50.0, 0.10, 0.04),
            band(0.0, 220.0, 0.7, 0.13, 0.006, 0.04),
            band(0.01, 1100.0, 0.6, 0.04, 0.02, 0.05),
        ],
    }
}

/// A level trim per surface, so no ground jumps out of the others: low thumps (dirt, wood) are heard less than their
/// peaks say, and thin clicks (glass, metal) and dry litter need a little more.
pub fn step_trim(s: Surface) -> f32 {
    match s {
        Surface::Grass => 1.0,
        Surface::Dirt => 0.8,
        Surface::Stone => 1.0,
        Surface::Wood => 0.8,
        Surface::Sand => 1.1,
        Surface::Snow => 1.0,
        Surface::Gravel => 0.95,
        Surface::Leaves => 1.3,
        Surface::Metal => 1.3,
        Surface::Glass => 1.25,
        Surface::Cloth => 0.9,
    }
}

/// A landing on `s` at `force` (0 to 1): a heavier footstep, a deep thump that grows with the fall, and loose ground
/// thrown up on grass, sand, snow, gravel and leaves.
pub fn land(s: Surface, force: f32) -> Vec<Part> {
    let mut parts = step(s);
    parts.push(thump(0.0, 110.0, 42.0, 0.45 * force, 0.08 * (0.6 + force)));
    parts.push(band(0.0, 200.0, 0.8, 0.18 * force, 0.003, 0.06));
    let (hz, q) = texture(s);
    if matches!(
        s,
        Surface::Grass | Surface::Sand | Surface::Snow | Surface::Gravel | Surface::Leaves
    ) {
        parts.push(crackle(
            0.01,
            10 + (30.0 * force) as u32,
            hz,
            q,
            0.05,
            0.006,
            0.18,
        ));
    }
    parts
}

/// The band each surface's texture lives in, and how sharp it is: for slides and landings.
fn texture(s: Surface) -> (f32, f32) {
    match s {
        Surface::Grass => (4500.0, 2.0),
        Surface::Dirt => (1500.0, 2.0),
        Surface::Stone => (4500.0, 3.0),
        Surface::Wood => (2500.0, 2.0),
        Surface::Sand => (6000.0, 1.5),
        Surface::Snow => (2000.0, 3.0),
        Surface::Gravel => (2500.0, 2.0),
        Surface::Leaves => (4500.0, 1.8),
        Surface::Metal => (4000.0, 6.0),
        Surface::Glass => (5500.0, 6.0),
        Surface::Cloth => (1500.0, 1.0),
    }
}

/// A slide along `s`: a long scrape that swells and fades, with the surface's grit through it.
pub fn slide(s: Surface) -> Vec<Part> {
    let (hz, q) = texture(s);
    let (body, count) = match s {
        Surface::Grass | Surface::Leaves => (3000.0, 50),
        Surface::Dirt => (600.0, 25),
        Surface::Stone => (2200.0, 25),
        Surface::Wood => (900.0, 10),
        Surface::Sand | Surface::Snow => (2000.0, 60),
        Surface::Gravel => (1500.0, 70),
        Surface::Metal | Surface::Glass => (2600.0, 8),
        Surface::Cloth => (700.0, 4),
    };
    vec![
        band(0.0, body, 0.7, 0.10, 0.06, 0.12),
        band(0.02, body * 0.4, 0.8, 0.06, 0.08, 0.12),
        crackle(0.0, count, hz, q, 0.04, 0.006, 0.45),
    ]
}

/// Legs pushing through tall grass, flowers or crops.
pub fn brush() -> Vec<Part> {
    vec![
        band(0.0, 2800.0, 0.6, 0.09, 0.05, 0.07),
        crackle(0.0, 25, 4800.0, 1.5, 0.045, 0.005, 0.22),
        band(0.08, 1800.0, 0.6, 0.05, 0.05, 0.07),
    ]
}

/// Cutting a crop, by plant `family` (0 grain, 1 root crop, 2 tall corn, 3 bush) and whether it was `ripe`. Each is a
/// soft rustle of stems and leaves, a short pop where the plant parts from its root, and a dry snap on top; ripe ones
/// add a rattle of seeds, a longer tail and a little more weight. Quiet by design: a field is cut thousands of times.
pub fn crop(family: u8, ripe: bool) -> Vec<Part> {
    let k = if ripe { 1.3 } else { 1.0 };
    let mut v = match family {
        // Grain: dry stalks, a papery rustle and a light snap.
        0 => vec![
            band(0.0, 3400.0, 0.7, 0.07, 0.004, 0.07),
            crackle(0.0, 12, 5200.0, 2.0, 0.05, 0.005, 0.12),
            band(0.0, 2000.0, 2.5, 0.05, 0.0005, 0.018),
            thump(0.0, 380.0, 170.0, 0.04, 0.02),
        ],
        // Root: an earthy tug, a duller pop and a wet little tear of leaves.
        1 => vec![
            thump(0.0, 260.0, 110.0, 0.09, 0.045),
            band(0.0, 1300.0, 0.9, 0.06, 0.006, 0.06),
            band(0.015, 3000.0, 0.7, 0.04, 0.01, 0.07),
            crackle(0.01, 6, 3600.0, 2.0, 0.03, 0.006, 0.09),
        ],
        // Tall corn: a stiff stalk cracking, hollow, with long leaves swishing after.
        2 => vec![
            band(0.0, 1500.0, 3.0, 0.08, 0.0005, 0.03),
            thump(0.0, 300.0, 140.0, 0.06, 0.03),
            band(0.01, 3600.0, 0.6, 0.06, 0.015, 0.11),
            crackle(0.02, 8, 4600.0, 2.0, 0.035, 0.006, 0.14),
        ],
        // Bush: a soft leafy shake and a small round pop.
        _ => vec![
            band(0.0, 2800.0, 0.6, 0.06, 0.012, 0.09),
            crackle(0.0, 10, 4200.0, 1.6, 0.04, 0.005, 0.13),
            thump(0.01, 420.0, 200.0, 0.05, 0.025),
        ],
    };
    if ripe {
        // Seeds rattling out of the head, and a tail of dry leaves.
        v.push(crackle(0.03, 7, 7200.0, 3.0, 0.03, 0.004, 0.10));
        v.push(band(0.05, 2400.0, 0.6, 0.03, 0.02, 0.09));
    }
    for p in &mut v {
        match p {
            Band { gain, .. } | Crackle { gain, .. } | Thump { gain, .. } => *gain *= k,
            _ => {}
        }
    }
    v
}

/// A foot scuffing through fallen leaves: sparse, dry, crisp crackles over a papery swish. Louder and crunchier than
/// `brush`, which is a soft pass through living stems.
pub fn litter() -> Vec<Part> {
    vec![
        band(0.0, 2400.0, 0.7, 0.07, 0.02, 0.07),
        crackle(0.0, 9, 4200.0, 2.5, 0.07, 0.006, 0.20),
        crackle(0.03, 5, 6200.0, 3.0, 0.035, 0.004, 0.16),
        thump(0.0, 120.0, 80.0, 0.03, 0.03),
    ]
}

/// A foot through fallen blossom: almost nothing, a faint silky hush and a few tiny ticks, kept quiet so a cherry
/// grove stays soft underfoot.
pub fn petals() -> Vec<Part> {
    vec![
        band(0.0, 5200.0, 0.5, 0.035, 0.05, 0.10),
        band(0.0, 2400.0, 0.5, 0.02, 0.06, 0.10),
        crackle(0.01, 4, 7000.0, 2.0, 0.02, 0.004, 0.14),
    ]
}

/// Legs through sugarcane: stalks knocking hollowly against each other, and their long leaves brushing.
pub fn reeds() -> Vec<Part> {
    vec![
        crackle(0.0, 4, 900.0, 6.0, 0.05, 0.012, 0.12),
        band(0.0, 2600.0, 0.7, 0.05, 0.03, 0.07),
        band(0.02, 5000.0, 0.6, 0.02, 0.03, 0.05),
    ]
}

/// A foot coming down in a rain puddle: a wet step. A soft low slap where the sole meets the water, a quick flat
/// splash, a short suck as the foot lifts, and drops scattering back. Thinner than wading (no deep slosh), since a
/// puddle is only a skin of water, but plainly watery.
pub fn puddle() -> Vec<Part> {
    vec![
        thump(0.0, 170.0, 95.0, 0.06, 0.025),
        band(0.0, 1100.0, 0.8, 0.12, 0.003, 0.035),
        band(0.005, 2600.0, 1.0, 0.05, 0.004, 0.025),
        band(0.09, 650.0, 1.4, 0.04, 0.02, 0.03),
        crackle(0.015, 16, 3200.0, 4.0, 0.035, 0.008, 0.16),
    ]
}

/// A foot moving through shallow water: a low slosh, a brighter splash and a scatter of drops.
pub fn wade() -> Vec<Part> {
    vec![
        thump(0.0, 140.0, 70.0, 0.07, 0.05),
        band(0.0, 900.0, 0.7, 0.13, 0.02, 0.09),
        band(0.0, 300.0, 0.8, 0.10, 0.03, 0.11),
        crackle(0.03, 30, 3000.0, 4.0, 0.035, 0.012, 0.25),
    ]
}

/// Water landing on water or ground after a drop: `force` 0 for a spill off a ledge, 1 for a tall fall. A hollow plop
/// (a low thump that drops in pitch), a wet slap of mid noise, then a spray of bright droplets falling back over a
/// quarter second. Bigger falls are lower, longer and carry more droplets.
pub fn splash(force: f32) -> Vec<Part> {
    let f = force.clamp(0.0, 1.0);
    vec![
        thump(
            0.0,
            220.0 - 90.0 * f,
            70.0 - 25.0 * f,
            0.10 + 0.14 * f,
            0.04 + 0.05 * f,
        ),
        band(
            0.0,
            700.0 - 250.0 * f,
            0.7,
            0.10 + 0.10 * f,
            0.004,
            0.05 + 0.08 * f,
        ),
        band(0.01, 2400.0, 0.9, 0.05 + 0.05 * f, 0.01, 0.06 + 0.10 * f),
        crackle(
            0.03,
            14 + (40.0 * f) as u32,
            3200.0,
            5.0,
            0.035,
            0.01,
            0.2 + 0.35 * f,
        ),
    ]
}

/// Armour moving with the body: small metal plates knocking (sharp narrow bands ring like metal) and a strap rustle.
pub fn jingle() -> Vec<Part> {
    vec![
        crackle(0.0, 6, 3800.0, 30.0, 0.05, 0.03, 0.12),
        crackle(0.02, 4, 5200.0, 30.0, 0.03, 0.02, 0.10),
        band(0.0, 1500.0, 0.8, 0.025, 0.01, 0.04),
    ]
}

/// Air moving past the body: a jump in the air, a quick turn.
pub fn whoosh() -> Vec<Part> {
    vec![
        band(0.0, 700.0, 0.8, 0.11, 0.07, 0.07),
        band(0.02, 1400.0, 1.0, 0.05, 0.06, 0.06),
    ]
}

/// How a block is touched: put down, mined (one strike), or broken.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Touch {
    Place,
    Hit,
    Break,
}

/// What a matter is made of, as sound: a thump of weight, a body band, a contact click, a crackle of debris, and
/// rings for the things that ring. A field of zero gain is left out.
struct Recipe {
    /// (from Hz, to Hz, gain, decay)
    thump: (f32, f32, f32, f32),
    /// (Hz, q, gain, rise, decay)
    body: (f32, f32, f32, f32, f32),
    /// (Hz, q, gain, rise, decay): a second body band, for matter with two voices (turf, water, cloth).
    body2: (f32, f32, f32, f32, f32),
    /// (Hz, q, gain)
    click: (f32, f32, f32),
    /// (Hz, q, count, window, decay, gain)
    debris: (f32, f32, u32, f32, f32, f32),
    /// (Hz, gain, decay) per ring.
    rings: &'static [(f32, f32, f32)],
}

const NONE5: (f32, f32, f32, f32, f32) = (1000.0, 1.0, 0.0, 0.0, 0.01);

fn recipe(m: Matter) -> Recipe {
    match m {
        Matter::Stone => Recipe {
            thump: (150.0, 80.0, 0.22, 0.05),
            body: (700.0, 1.2, 0.12, 0.001, 0.04),
            body2: NONE5,
            click: (2800.0, 2.5, 0.10),
            debris: (1800.0, 2.0, 30, 0.22, 0.008, 0.06),
            rings: &[],
        },
        Matter::Ore => Recipe {
            thump: (150.0, 80.0, 0.22, 0.05),
            body: (700.0, 1.2, 0.12, 0.001, 0.04),
            body2: NONE5,
            click: (3000.0, 3.0, 0.11),
            debris: (1900.0, 2.0, 30, 0.22, 0.008, 0.06),
            rings: &[(2100.0, 0.03, 0.12), (3300.0, 0.02, 0.08)],
        },
        Matter::Wood => Recipe {
            thump: (200.0, 120.0, 0.22, 0.06),
            body: (280.0, 5.0, 0.15, 0.001, 0.06),
            body2: (520.0, 4.0, 0.05, 0.001, 0.04),
            click: (1600.0, 2.0, 0.08),
            debris: (2400.0, 3.0, 12, 0.15, 0.006, 0.05),
            rings: &[],
        },
        Matter::Earth => Recipe {
            thump: (110.0, 50.0, 0.18, 0.05),
            body: (300.0, 0.9, 0.13, 0.002, 0.05),
            body2: NONE5,
            click: (900.0, 1.0, 0.05),
            debris: (1200.0, 1.5, 25, 0.20, 0.008, 0.05),
            rings: &[],
        },
        Matter::Turf => Recipe {
            thump: (110.0, 50.0, 0.17, 0.05),
            body: (300.0, 0.9, 0.12, 0.002, 0.05),
            body2: (3000.0, 0.7, 0.07, 0.02, 0.07),
            click: (900.0, 1.0, 0.04),
            debris: (4000.0, 1.8, 25, 0.20, 0.005, 0.045),
            rings: &[],
        },
        Matter::Sand => Recipe {
            thump: (90.0, 50.0, 0.14, 0.04),
            body: (1800.0, 0.6, 0.13, 0.02, 0.10),
            body2: NONE5,
            click: (1000.0, 1.0, 0.0),
            debris: (6000.0, 1.5, 50, 0.25, 0.004, 0.035),
            rings: &[],
        },
        Matter::Gravel => Recipe {
            thump: (120.0, 60.0, 0.18, 0.04),
            body: (900.0, 1.0, 0.10, 0.004, 0.05),
            body2: NONE5,
            click: (1000.0, 1.0, 0.0),
            debris: (2200.0, 2.0, 60, 0.25, 0.008, 0.07),
            rings: &[],
        },
        Matter::Snow => Recipe {
            thump: (90.0, 45.0, 0.14, 0.04),
            body: (2400.0, 0.8, 0.07, 0.008, 0.05),
            body2: NONE5,
            click: (1000.0, 1.0, 0.0),
            debris: (1800.0, 3.0, 50, 0.18, 0.005, 0.07),
            rings: &[],
        },
        Matter::Leaf => Recipe {
            thump: (130.0, 70.0, 0.04, 0.02),
            body: (3000.0, 0.7, 0.11, 0.02, 0.08),
            body2: NONE5,
            click: (1000.0, 1.0, 0.0),
            debris: (4500.0, 1.8, 40, 0.22, 0.004, 0.06),
            rings: &[],
        },
        Matter::Plant => Recipe {
            thump: (130.0, 70.0, 0.05, 0.02),
            body: (2600.0, 0.7, 0.09, 0.01, 0.06),
            body2: NONE5,
            click: (1000.0, 1.0, 0.0),
            debris: (5000.0, 1.6, 20, 0.15, 0.004, 0.05),
            rings: &[],
        },
        Matter::Glass => Recipe {
            thump: (160.0, 110.0, 0.06, 0.02),
            body: (1000.0, 1.0, 0.0, 0.0, 0.01),
            body2: NONE5,
            click: (5000.0, 4.0, 0.13),
            debris: (6000.0, 12.0, 40, 0.35, 0.02, 0.04),
            rings: &[
                (2900.0, 0.05, 0.12),
                (4100.0, 0.04, 0.09),
                (5300.0, 0.03, 0.07),
            ],
        },
        Matter::Metal => Recipe {
            thump: (220.0, 150.0, 0.18, 0.05),
            body: (1000.0, 1.0, 0.0, 0.0, 0.01),
            body2: NONE5,
            click: (3200.0, 4.0, 0.10),
            debris: (3500.0, 25.0, 6, 0.15, 0.03, 0.03),
            rings: &[
                (620.0, 0.07, 0.20),
                (1650.0, 0.045, 0.14),
                (2730.0, 0.03, 0.08),
            ],
        },
        Matter::Cloth => Recipe {
            thump: (100.0, 55.0, 0.14, 0.04),
            body: (260.0, 0.7, 0.15, 0.008, 0.05),
            body2: (1000.0, 0.6, 0.05, 0.015, 0.06),
            click: (1000.0, 1.0, 0.0),
            debris: (1500.0, 1.0, 0, 0.1, 0.01, 0.0),
            rings: &[],
        },
        // Hollow stalks: a dry, bright snap with a short woody knock and a leafy rustle after.
        Matter::Reed => Recipe {
            thump: (240.0, 140.0, 0.06, 0.015),
            body: (1400.0, 2.5, 0.10, 0.0005, 0.02),
            body2: (3200.0, 0.8, 0.04, 0.01, 0.05),
            click: (3600.0, 3.0, 0.09),
            debris: (4600.0, 1.8, 10, 0.14, 0.004, 0.04),
            rings: &[(820.0, 0.02, 0.03)],
        },
        Matter::Water => Recipe {
            thump: (130.0, 60.0, 0.09, 0.06),
            body: (900.0, 0.7, 0.15, 0.02, 0.12),
            body2: (300.0, 0.8, 0.11, 0.03, 0.15),
            click: (1000.0, 1.0, 0.0),
            debris: (2800.0, 5.0, 30, 0.30, 0.015, 0.035),
            rings: &[],
        },
    }
}

/// A block of matter `m` touched in way `t`. Putting down is the full weight and a little debris; a mining strike is a
/// short knock of the same matter; a break is the knock and the whole crumble of debris after it.
pub fn block(m: Matter, t: Touch) -> Vec<Part> {
    let r = recipe(m);
    // (weight, body, click, debris count, debris window, rings, length)
    let (kw, kb, kc, kn, kwin, kr, kd) = match t {
        Touch::Place => (1.0, 0.8, 0.8, 0.25, 0.25, 0.5, 0.8),
        Touch::Hit => (0.6, 0.6, 0.9, 0.15, 0.2, 0.35, 0.6),
        Touch::Break => (1.1, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0),
    };
    let mut parts = Vec::with_capacity(8);
    let (f0, f1, g, d) = r.thump;
    if g > 0.0 {
        parts.push(thump(0.0, f0, f1, g * kw, d * kd));
    }
    for (hz, q, g, rise, d) in [r.body, r.body2] {
        if g > 0.0 {
            parts.push(band(0.0, hz, q, g * kb, rise, d * kd));
        }
    }
    let (hz, q, g) = r.click;
    if g > 0.0 {
        parts.push(band(0.0, hz, q, g * kc, 0.0005, 0.006));
    }
    let (hz, q, n, win, d, g) = r.debris;
    let count = (n as f32 * kn).round() as u32;
    if count > 0 && g > 0.0 {
        parts.push(crackle(0.01, count, hz, q, g, d, win * kwin));
    }
    for &(hz, g, d) in r.rings {
        parts.push(ring(0.0, hz, g * kr, d * kd));
    }
    parts
}
