//! Creature voices: sheep, zombies, skeletons, and the bow and arrow they use, all code-generated.
//!
//! A call is a voice, not a whistle: a fundamental that glides and quavers, with a stack of harmonics weighted towards
//! a formant (the throat's resonance), and a breath of band-passed noise on top. A sheep's bleat is a high, fast
//! quaver; a zombie's groan a low, slow one; a skeleton has no voice at all, only bone clicks and hollow knocks.
//!
//! The app plays these where the creature stands (pan and distance are the caller's), through `Sound::Creature`.
use super::synth::Part::{self, Band, Crackle, Pulses, Thump, Warble};

/// A creature sound's level trim, from the sound-mix audit (docs/audits/AUDIT_SOUND_MIX_2026-12-12.md). The zombie and
/// sheep clips measured 5 to 12 dB hotter than the skeleton, steps and blocks, with peaks at -3 to -4 dBFS. This brings
/// the zombie and sheep down to sit with the rest; the skeleton and the bow were already in line.
pub fn level_trim(c: Creature) -> f32 {
    match c {
        Creature::ZombieGroan | Creature::ZombieDeath => 0.5,
        Creature::ZombieHurt => 0.45,
        Creature::SheepCall | Creature::SheepHurt | Creature::SheepDeath => 0.6,
        Creature::HareCall => 0.5,
        Creature::HareHurt | Creature::HareDeath => 0.55,
        Creature::DeerCall | Creature::DeerHurt | Creature::DeerDeath => 0.6,
        Creature::FoxCall | Creature::FoxHurt | Creature::FoxDeath => 0.55,
        Creature::ChickenCall | Creature::ChickenHurt | Creature::ChickenDeath => 0.5,
        Creature::PigCall | Creature::PigHurt | Creature::PigDeath => 0.6,
        c if c.villager().is_some() => 0.5,
        _ => 1.0,
    }
}

/// A creature sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Creature {
    /// A sheep's occasional bleat.
    SheepCall,
    /// A sheep is struck: a short, higher bleat over a soft thud.
    SheepHurt,
    /// A sheep dies: a falling, weaker bleat and the body settling.
    SheepDeath,
    /// Shears on a sheep: two blade snips and a soft fleece rustle.
    Shear,
    /// A zombie's low groan.
    ZombieGroan,
    /// A zombie is struck: a short grunt over a thud.
    ZombieHurt,
    /// A zombie dies: a groan that sinks away and the body hitting the ground.
    ZombieDeath,
    /// A skeleton's idle sound: loose bones clicking.
    SkeletonRattle,
    /// A skeleton is struck: a hollow bone knock and a rattle.
    SkeletonHurt,
    /// A skeleton dies: the bones collapse in a heap.
    SkeletonDeath,
    /// A bow looses: the string's twang and the arrow leaving.
    BowShoot,
    /// An arrow strikes: a thwock and the shaft's buzz.
    ArrowHit,
    /// A mob catching fire at sunrise: a hiss and sizzle.
    MobBurn,
    /// A bow drawn to the next stage: a short wood-and-string creak. Played once per stage reached.
    BowDraw,
    /// A bow at full draw: a tighter, higher creak with the string's strain.
    BowFull,
    /// An arrow picked up from the ground: a light wooden rattle.
    ArrowPickup,
    /// An arrow striking a creature: a dull, soft thud (`ArrowHit` is the thwock into a block).
    ArrowThud,
    /// A hare's rare small squeak: a thin, soft chirp with a sniff.
    HareCall,
    /// A hare is struck: a short, sharp squeal over a tiny thud.
    HareHurt,
    /// A hare dies: a squeal that falls away and a light drop.
    HareDeath,
    /// A deer's call: a low, breathy grunt with a nasal edge.
    DeerCall,
    /// A deer is struck: a hard snort and a short bark over a thud.
    DeerHurt,
    /// A deer dies: a low groan that sinks, a heavy body settling.
    DeerDeath,
    /// A fox's rare call: a thin, rising yip with a rasp of breath.
    FoxCall,
    /// A fox is struck: a sharp bark-yelp over a small thud.
    FoxHurt,
    /// A fox dies: a yelp that breaks and falls away.
    FoxDeath,
    /// A spear thrust: a fast, narrow whoosh along the shaft and the grip's creak.
    SpearJab,
    /// A spear point striking: a sharp, dense puncture thunk.
    SpearHit,
    /// A chicken's cluck: a short, bright, nasal double note.
    ChickenCall,
    /// A chicken is struck: a sharp squawk over a flutter.
    ChickenHurt,
    /// A chicken dies: a squawk that cuts off and a light flop.
    ChickenDeath,
    /// A pig's grunt: a low, rough snuffle.
    PigCall,
    /// A pig is struck: a sharp squeal over a thud.
    PigHurt,
    /// A pig dies: a long squeal that sinks and a heavy drop.
    PigDeath,
    /// A villager's greeting: a bright, rising two-note hum (low voice).
    VillagerGreetLow,
    /// A villager's greeting: a bright, rising two-note hum (mid voice).
    VillagerGreetMid,
    /// A villager's greeting: a bright, rising two-note hum (high voice).
    VillagerGreetHigh,
    /// A villager's idle murmur: a soft, wandering three-note mumble (low voice).
    VillagerMurmurLow,
    /// A villager's idle murmur: a soft, wandering three-note mumble (mid voice).
    VillagerMurmurMid,
    /// A villager's idle murmur: a soft, wandering three-note mumble (high voice).
    VillagerMurmurHigh,
    /// A villager's fright: a quick, high gasp that breaks (low voice).
    VillagerFrightLow,
    /// A villager's fright: a quick, high gasp that breaks (mid voice).
    VillagerFrightMid,
    /// A villager's fright: a quick, high gasp that breaks (high voice).
    VillagerFrightHigh,
    /// A villager answering: a run of soft syllable blips (low voice).
    VillagerTalkLow,
    /// A villager answering: a run of soft syllable blips (mid voice).
    VillagerTalkMid,
    /// A villager answering: a run of soft syllable blips (high voice).
    VillagerTalkHigh,
}

impl Creature {
    /// Every creature sound, in key order.
    pub const ALL: [Creature; 46] = [
        Creature::SheepCall,
        Creature::SheepHurt,
        Creature::SheepDeath,
        Creature::Shear,
        Creature::ZombieGroan,
        Creature::ZombieHurt,
        Creature::ZombieDeath,
        Creature::SkeletonRattle,
        Creature::SkeletonHurt,
        Creature::SkeletonDeath,
        Creature::BowShoot,
        Creature::ArrowHit,
        Creature::MobBurn,
        Creature::BowDraw,
        Creature::BowFull,
        Creature::ArrowPickup,
        Creature::ArrowThud,
        Creature::HareCall,
        Creature::HareHurt,
        Creature::HareDeath,
        Creature::DeerCall,
        Creature::DeerHurt,
        Creature::DeerDeath,
        Creature::FoxCall,
        Creature::FoxHurt,
        Creature::FoxDeath,
        Creature::SpearJab,
        Creature::SpearHit,
        Creature::ChickenCall,
        Creature::ChickenHurt,
        Creature::ChickenDeath,
        Creature::PigCall,
        Creature::PigHurt,
        Creature::PigDeath,
        Creature::VillagerGreetLow,
        Creature::VillagerGreetMid,
        Creature::VillagerGreetHigh,
        Creature::VillagerMurmurLow,
        Creature::VillagerMurmurMid,
        Creature::VillagerMurmurHigh,
        Creature::VillagerFrightLow,
        Creature::VillagerFrightMid,
        Creature::VillagerFrightHigh,
        Creature::VillagerTalkLow,
        Creature::VillagerTalkMid,
        Creature::VillagerTalkHigh,
    ];

    /// The catalogue name of this sound, such as `sheep_call`.
    pub fn name(self) -> &'static str {
        match self {
            Creature::SheepCall => "sheep_call",
            Creature::SheepHurt => "sheep_hurt",
            Creature::SheepDeath => "sheep_death",
            Creature::Shear => "shear",
            Creature::ZombieGroan => "zombie_groan",
            Creature::ZombieHurt => "zombie_hurt",
            Creature::ZombieDeath => "zombie_death",
            Creature::SkeletonRattle => "skeleton_rattle",
            Creature::SkeletonHurt => "skeleton_hurt",
            Creature::SkeletonDeath => "skeleton_death",
            Creature::BowShoot => "bow_shoot",
            Creature::ArrowHit => "arrow_hit",
            Creature::MobBurn => "mob_burn",
            Creature::BowDraw => "bow_draw",
            Creature::BowFull => "bow_full",
            Creature::ArrowPickup => "arrow_pickup",
            Creature::ArrowThud => "arrow_thud",
            Creature::HareCall => "hare_call",
            Creature::HareHurt => "hare_hurt",
            Creature::HareDeath => "hare_death",
            Creature::DeerCall => "deer_call",
            Creature::DeerHurt => "deer_hurt",
            Creature::DeerDeath => "deer_death",
            Creature::FoxCall => "fox_call",
            Creature::FoxHurt => "fox_hurt",
            Creature::FoxDeath => "fox_death",
            Creature::ChickenCall => "chicken_call",
            Creature::ChickenHurt => "chicken_hurt",
            Creature::ChickenDeath => "chicken_death",
            Creature::PigCall => "pig_call",
            Creature::PigHurt => "pig_hurt",
            Creature::PigDeath => "pig_death",
            Creature::SpearJab => "spear_jab",
            Creature::SpearHit => "spear_hit",
            Creature::VillagerGreetLow => "villager_greet_low",
            Creature::VillagerGreetMid => "villager_greet_mid",
            Creature::VillagerGreetHigh => "villager_greet_high",
            Creature::VillagerMurmurLow => "villager_murmur_low",
            Creature::VillagerMurmurMid => "villager_murmur_mid",
            Creature::VillagerMurmurHigh => "villager_murmur_high",
            Creature::VillagerFrightLow => "villager_fright_low",
            Creature::VillagerFrightMid => "villager_fright_mid",
            Creature::VillagerFrightHigh => "villager_fright_high",
            Creature::VillagerTalkLow => "villager_talk_low",
            Creature::VillagerTalkMid => "villager_talk_mid",
            Creature::VillagerTalkHigh => "villager_talk_high",
        }
    }

    /// A villager voice: 0 greet, 1 murmur, 2 fright, 3 talk; and the register, 0 low to 2 high.
    pub fn villager(self) -> Option<(u8, u8)> {
        match self {
            Creature::VillagerGreetLow => Some((0, 0)),
            Creature::VillagerGreetMid => Some((0, 1)),
            Creature::VillagerGreetHigh => Some((0, 2)),
            Creature::VillagerMurmurLow => Some((1, 0)),
            Creature::VillagerMurmurMid => Some((1, 1)),
            Creature::VillagerMurmurHigh => Some((1, 2)),
            Creature::VillagerFrightLow => Some((2, 0)),
            Creature::VillagerFrightMid => Some((2, 1)),
            Creature::VillagerFrightHigh => Some((2, 2)),
            Creature::VillagerTalkLow => Some((3, 0)),
            Creature::VillagerTalkMid => Some((3, 1)),
            Creature::VillagerTalkHigh => Some((3, 2)),
            _ => None,
        }
    }

    /// The villager voice of `kind` (0 greet, 1 murmur, 2 fright, 3 talk) in the register a villager's id picks.
    pub fn villager_voice(kind: u8, id: u32) -> Creature {
        Creature::ALL[34 + (kind.min(3) as usize) * 3 + (id % 3) as usize]
    }

    /// The sound with this catalogue name, if there is one.
    pub fn named(name: &str) -> Option<Creature> {
        Creature::ALL.iter().copied().find(|c| c.name() == name)
    }

    /// What this sound is made of.
    pub fn parts(self) -> Vec<Part> {
        if let Some((kind, reg)) = self.villager() {
            return chatter(kind, reg);
        }
        match self {
            Creature::SheepCall => {
                let mut v = voice(Voice {
                    at: 0.0,
                    from: 290.0,
                    to: 240.0,
                    glide: 0.45,
                    rate: 11.0,
                    wobble: 0.07,
                    gain: 0.13,
                    rise: 0.04,
                    decay: 0.14,
                    formant: 3.5,
                });
                v.push(breath(0.0, 1300.0, 0.05, 0.04, 0.12));
                v
            }
            Creature::SheepHurt => {
                let mut v = voice(Voice {
                    at: 0.0,
                    from: 360.0,
                    to: 300.0,
                    glide: 0.18,
                    rate: 14.0,
                    wobble: 0.08,
                    gain: 0.16,
                    rise: 0.01,
                    decay: 0.06,
                    formant: 3.0,
                });
                v.push(thud(0.0, 140.0, 0.25, 0.04));
                v
            }
            Creature::SheepDeath => {
                let mut v = voice(Voice {
                    at: 0.0,
                    from: 300.0,
                    to: 170.0,
                    glide: 0.7,
                    rate: 9.0,
                    wobble: 0.09,
                    gain: 0.14,
                    rise: 0.03,
                    decay: 0.14,
                    formant: 3.0,
                });
                v.push(breath(0.0, 1000.0, 0.04, 0.05, 0.15));
                v.push(thud(0.75, 110.0, 0.3, 0.06));
                v.push(rustle(0.75, 0.05));
                v
            }
            Creature::Shear => vec![
                snip(0.0),
                snip(0.13),
                rustle(0.05, 0.09),
                rustle(0.18, 0.07),
            ],
            Creature::ZombieGroan => {
                let mut v = voice(Voice {
                    at: 0.0,
                    from: 105.0,
                    to: 88.0,
                    glide: 0.8,
                    rate: 4.5,
                    wobble: 0.05,
                    gain: 0.14,
                    rise: 0.18,
                    decay: 0.18,
                    formant: 5.0,
                });
                v.push(breath(0.0, 480.0, 0.06, 0.2, 0.2));
                v
            }
            Creature::ZombieHurt => {
                let mut v = voice(Voice {
                    at: 0.0,
                    from: 150.0,
                    to: 110.0,
                    glide: 0.15,
                    rate: 6.0,
                    wobble: 0.06,
                    gain: 0.15,
                    rise: 0.01,
                    decay: 0.07,
                    formant: 4.5,
                });
                v.push(thud(0.0, 120.0, 0.35, 0.05));
                v
            }
            Creature::ZombieDeath => {
                let mut v = voice(Voice {
                    at: 0.0,
                    from: 125.0,
                    to: 62.0,
                    glide: 0.9,
                    rate: 4.0,
                    wobble: 0.06,
                    gain: 0.14,
                    rise: 0.05,
                    decay: 0.2,
                    formant: 5.0,
                });
                v.push(breath(0.0, 420.0, 0.05, 0.1, 0.2));
                v.push(thud(0.85, 95.0, 0.45, 0.08));
                v.push(Band {
                    at: 0.85,
                    hz: 700.0,
                    q: 1.0,
                    gain: 0.12,
                    rise: 0.002,
                    decay: 0.04,
                });
                v
            }
            Creature::SkeletonRattle => vec![
                bones(0.0, 10, 0.35, 0.05),
                Pulses {
                    at: 0.05,
                    hz: 1500.0,
                    gain: 0.025,
                    decay: 0.004,
                    count: 5,
                    rate: 22.0,
                    tail: 0.5,
                },
            ],
            Creature::SkeletonHurt => vec![
                knock(0.0, 0.14),
                knock(0.05, 0.07),
                bones(0.02, 14, 0.25, 0.06),
            ],
            Creature::SkeletonDeath => vec![
                knock(0.0, 0.12),
                bones(0.02, 34, 0.7, 0.06),
                knock(0.22, 0.08),
                knock(0.41, 0.07),
                thud(0.5, 160.0, 0.18, 0.04),
            ],
            Creature::BowShoot => vec![
                // The string: a low twang that loses its pitch fast, with one overtone.
                twang(0.0, 175.0, 0.12, 0.09),
                twang(0.0, 350.0, 0.04, 0.05),
                Band {
                    at: 0.0,
                    hz: 900.0,
                    q: 2.0,
                    gain: 0.08,
                    rise: 0.001,
                    decay: 0.012,
                },
                // The arrow leaving: a short rising whoosh.
                Band {
                    at: 0.01,
                    hz: 2600.0,
                    q: 1.2,
                    gain: 0.06,
                    rise: 0.03,
                    decay: 0.06,
                },
            ],
            Creature::ArrowHit => vec![
                thud(0.0, 260.0, 0.3, 0.025),
                Band {
                    at: 0.0,
                    hz: 1800.0,
                    q: 3.0,
                    gain: 0.12,
                    rise: 0.0005,
                    decay: 0.01,
                },
                // The shaft buzzing where it stuck.
                Warble {
                    at: 0.01,
                    from: 190.0,
                    to: 175.0,
                    glide: 0.2,
                    rate: 34.0,
                    wobble: 0.25,
                    gain: 0.06,
                    rise: 0.005,
                    decay: 0.07,
                },
            ],
            Creature::BowDraw => vec![creak(0.0, 520.0, 0.14, 0.14), creak(0.06, 690.0, 0.08, 0.1)],
            Creature::BowFull => vec![
                creak(0.0, 760.0, 0.16, 0.12),
                creak(0.05, 980.0, 0.1, 0.1),
                // The string under strain: a thin, wavering whine.
                Warble {
                    at: 0.02,
                    from: 1250.0,
                    to: 1320.0,
                    glide: 0.15,
                    rate: 18.0,
                    wobble: 0.01,
                    gain: 0.025,
                    rise: 0.04,
                    decay: 0.06,
                },
            ],
            Creature::ArrowPickup => vec![
                Crackle {
                    at: 0.0,
                    count: 5,
                    hz: 1900.0,
                    q: 4.0,
                    gain: 0.07,
                    decay: 0.008,
                    window: 0.07,
                },
                Band {
                    at: 0.0,
                    hz: 900.0,
                    q: 2.5,
                    gain: 0.05,
                    rise: 0.002,
                    decay: 0.02,
                },
            ],
            // A hare: small throat, high thin voice. Calls are rare and tiny; a hurt hare squeals sharply.
            Creature::HareCall => {
                let mut v = voice(Voice {
                    at: 0.0,
                    from: 1250.0,
                    to: 1500.0,
                    glide: 0.5,
                    rate: 18.0,
                    wobble: 0.04,
                    gain: 0.06,
                    rise: 0.01,
                    decay: 0.04,
                    formant: 2.0,
                });
                v.push(breath(0.0, 5200.0, 0.025, 0.01, 0.03));
                v
            }
            Creature::HareHurt => {
                let mut v = voice(Voice {
                    at: 0.0,
                    from: 1900.0,
                    to: 1300.0,
                    glide: 0.5,
                    rate: 24.0,
                    wobble: 0.06,
                    gain: 0.12,
                    rise: 0.004,
                    decay: 0.07,
                    formant: 2.0,
                });
                v.push(thud(0.0, 170.0, 0.14, 0.03));
                v
            }
            Creature::HareDeath => {
                let mut v = voice(Voice {
                    at: 0.0,
                    from: 1700.0,
                    to: 600.0,
                    glide: 0.8,
                    rate: 20.0,
                    wobble: 0.07,
                    gain: 0.10,
                    rise: 0.005,
                    decay: 0.11,
                    formant: 2.0,
                });
                v.push(thud(0.5, 130.0, 0.16, 0.05));
                v
            }
            // A deer: a low, breathy grunt, longer than a sheep's bleat and flatter.
            Creature::DeerCall => {
                let mut v = voice(Voice {
                    at: 0.0,
                    from: 155.0,
                    to: 125.0,
                    glide: 0.55,
                    rate: 5.0,
                    wobble: 0.03,
                    gain: 0.14,
                    rise: 0.05,
                    decay: 0.18,
                    formant: 2.5,
                });
                v.push(breath(0.0, 700.0, 0.06, 0.06, 0.18));
                v
            }
            Creature::DeerHurt => {
                let mut v = voice(Voice {
                    at: 0.06,
                    from: 260.0,
                    to: 180.0,
                    glide: 0.2,
                    rate: 10.0,
                    wobble: 0.05,
                    gain: 0.13,
                    rise: 0.01,
                    decay: 0.06,
                    formant: 3.0,
                });
                // The snort: a hard puff of air through the nose before the bark.
                v.push(breath(0.0, 2400.0, 0.09, 0.005, 0.06));
                v.push(thud(0.0, 120.0, 0.28, 0.05));
                v
            }
            Creature::DeerDeath => {
                let mut v = voice(Voice {
                    at: 0.0,
                    from: 190.0,
                    to: 85.0,
                    glide: 0.9,
                    rate: 6.0,
                    wobble: 0.06,
                    gain: 0.14,
                    rise: 0.03,
                    decay: 0.15,
                    formant: 2.5,
                });
                v.push(breath(0.0, 900.0, 0.05, 0.05, 0.2));
                v.push(thud(0.85, 85.0, 0.34, 0.08));
                v
            }
            // A fox: a thin, high yip that climbs, with a rasp; hurt, a short bark-yelp; dying, a yelp that breaks.
            Creature::FoxCall => {
                let mut v = voice(Voice {
                    at: 0.0,
                    from: 640.0,
                    to: 980.0,
                    glide: 0.35,
                    rate: 14.0,
                    wobble: 0.05,
                    gain: 0.1,
                    rise: 0.01,
                    decay: 0.08,
                    formant: 2.2,
                });
                v.push(breath(0.0, 3800.0, 0.04, 0.01, 0.06));
                v
            }
            Creature::FoxHurt => {
                let mut v = voice(Voice {
                    at: 0.0,
                    from: 1100.0,
                    to: 720.0,
                    glide: 0.6,
                    rate: 20.0,
                    wobble: 0.07,
                    gain: 0.13,
                    rise: 0.004,
                    decay: 0.07,
                    formant: 2.4,
                });
                v.push(breath(0.0, 2800.0, 0.06, 0.004, 0.05));
                v.push(thud(0.0, 150.0, 0.18, 0.04));
                v
            }
            Creature::FoxDeath => {
                let mut v = voice(Voice {
                    at: 0.0,
                    from: 1000.0,
                    to: 380.0,
                    glide: 0.85,
                    rate: 17.0,
                    wobble: 0.09,
                    gain: 0.12,
                    rise: 0.005,
                    decay: 0.12,
                    formant: 2.2,
                });
                v.push(thud(0.6, 110.0, 0.2, 0.06));
                v
            }
            Creature::ArrowThud => vec![
                thud(0.0, 170.0, 0.35, 0.035),
                Band {
                    at: 0.0,
                    hz: 600.0,
                    q: 1.0,
                    gain: 0.1,
                    rise: 0.001,
                    decay: 0.03,
                },
            ],
            // A chicken: a bright, nasal cluck; hurt, a sharp squawk; dying, a squawk that cuts off.
            Creature::ChickenCall => {
                let mut v = voice(Voice {
                    at: 0.0,
                    from: 700.0,
                    to: 520.0,
                    glide: 0.5,
                    rate: 22.0,
                    wobble: 0.05,
                    gain: 0.1,
                    rise: 0.005,
                    decay: 0.05,
                    formant: 2.6,
                });
                v.extend(voice(Voice {
                    at: 0.11,
                    from: 760.0,
                    to: 560.0,
                    glide: 0.5,
                    rate: 22.0,
                    wobble: 0.05,
                    gain: 0.08,
                    rise: 0.005,
                    decay: 0.05,
                    formant: 2.6,
                }));
                v
            }
            Creature::ChickenHurt => {
                let mut v = voice(Voice {
                    at: 0.0,
                    from: 1100.0,
                    to: 760.0,
                    glide: 0.6,
                    rate: 26.0,
                    wobble: 0.08,
                    gain: 0.13,
                    rise: 0.004,
                    decay: 0.08,
                    formant: 2.8,
                });
                v.push(breath(0.0, 3200.0, 0.07, 0.004, 0.12));
                v
            }
            Creature::ChickenDeath => {
                let mut v = voice(Voice {
                    at: 0.0,
                    from: 950.0,
                    to: 420.0,
                    glide: 0.8,
                    rate: 24.0,
                    wobble: 0.09,
                    gain: 0.12,
                    rise: 0.004,
                    decay: 0.09,
                    formant: 2.6,
                });
                v.push(thud(0.6, 140.0, 0.12, 0.04));
                v
            }
            // A pig: a low, rough grunt; hurt, a sharp squeal; dying, a long squeal that sinks.
            Creature::PigCall => {
                let mut v = voice(Voice {
                    at: 0.0,
                    from: 190.0,
                    to: 140.0,
                    glide: 0.5,
                    rate: 14.0,
                    wobble: 0.06,
                    gain: 0.15,
                    rise: 0.015,
                    decay: 0.08,
                    formant: 2.2,
                });
                v.push(breath(0.0, 900.0, 0.07, 0.01, 0.1));
                v
            }
            Creature::PigHurt => {
                let mut v = voice(Voice {
                    at: 0.0,
                    from: 900.0,
                    to: 560.0,
                    glide: 0.6,
                    rate: 18.0,
                    wobble: 0.08,
                    gain: 0.14,
                    rise: 0.006,
                    decay: 0.1,
                    formant: 2.4,
                });
                v.push(thud(0.0, 110.0, 0.22, 0.04));
                v
            }
            Creature::PigDeath => {
                let mut v = voice(Voice {
                    at: 0.0,
                    from: 800.0,
                    to: 180.0,
                    glide: 0.9,
                    rate: 16.0,
                    wobble: 0.07,
                    gain: 0.14,
                    rise: 0.01,
                    decay: 0.14,
                    formant: 2.4,
                });
                v.push(thud(0.85, 80.0, 0.3, 0.07));
                v
            }
            Creature::SpearJab => vec![
                Band {
                    at: 0.0,
                    hz: 1800.0,
                    q: 1.4,
                    gain: 0.09,
                    rise: 0.025,
                    decay: 0.04,
                },
                Band {
                    at: 0.0,
                    hz: 700.0,
                    q: 1.0,
                    gain: 0.04,
                    rise: 0.02,
                    decay: 0.05,
                },
                creak(0.0, 600.0, 0.05, 0.04),
            ],
            Creature::SpearHit => vec![
                thud(0.0, 220.0, 0.3, 0.03),
                Band {
                    at: 0.0,
                    hz: 2400.0,
                    q: 3.0,
                    gain: 0.10,
                    rise: 0.0005,
                    decay: 0.012,
                },
                Band {
                    at: 0.005,
                    hz: 500.0,
                    q: 1.2,
                    gain: 0.08,
                    rise: 0.002,
                    decay: 0.04,
                },
            ],
            Creature::MobBurn => vec![
                Band {
                    at: 0.0,
                    hz: 3200.0,
                    q: 0.8,
                    gain: 0.09,
                    rise: 0.05,
                    decay: 0.12,
                },
                Crackle {
                    at: 0.0,
                    count: 36,
                    hz: 4200.0,
                    q: 5.0,
                    gain: 0.05,
                    decay: 0.004,
                    window: 0.55,
                },
            ],
            _ => unreachable!("villager voices return above"),
        }
    }
}

/// A villager's wordless voice: short hummed syllables, soft and closed-mouthed (a low formant, little breath), so it
/// reads as speech in another room rather than words. `reg` sets the pitch: 0 a low voice, 2 a high one.
fn chatter(kind: u8, reg: u8) -> Vec<Part> {
    let base = [150.0, 205.0, 265.0][reg.min(2) as usize];
    // (start, length, from, to) per syllable, in multiples of the base pitch.
    let syl: &[(f32, f32, f32, f32)] = match kind {
        0 => &[(0.0, 0.09, 1.0, 1.12), (0.13, 0.16, 1.25, 1.4)],
        1 => &[
            (0.0, 0.1, 1.0, 0.95),
            (0.12, 0.08, 1.1, 1.05),
            (0.23, 0.14, 0.97, 0.85),
        ],
        2 => &[(0.0, 0.05, 1.6, 2.0), (0.06, 0.12, 1.9, 1.3)],
        _ => &[
            (0.0, 0.07, 1.05, 1.1),
            (0.09, 0.06, 1.2, 1.15),
            (0.17, 0.08, 0.98, 1.02),
            (0.28, 0.13, 1.12, 0.92),
        ],
    };
    let mut v = Vec::new();
    for &(at, len, a, b) in syl {
        v.extend(voice(Voice {
            at,
            from: base * a,
            to: base * b,
            glide: len,
            rate: 6.0,
            wobble: 0.015,
            gain: if kind == 2 { 0.09 } else { 0.07 },
            rise: 0.015,
            decay: len * 0.6,
            formant: 2.2,
        }));
    }
    if kind == 2 {
        v.push(breath(0.0, 2600.0, 0.03, 0.004, 0.08));
    }
    v
}

/// A voiced call: a gliding, quavering fundamental and its harmonics.
struct Voice {
    at: f32,
    from: f32,
    to: f32,
    glide: f32,
    rate: f32,
    wobble: f32,
    gain: f32,
    rise: f32,
    decay: f32,
    /// The harmonic the throat rings loudest at; harmonics near it are loudest.
    formant: f32,
}

/// The harmonics of a voice, each a warble at a whole multiple of the fundamental. Weights fall away from the formant
/// so it reads as a throat, not an organ.
fn voice(v: Voice) -> Vec<Part> {
    (1..=7)
        .map(|k| {
            let k = k as f32;
            let near = 1.0 / (1.0 + ((k - v.formant) / 1.5).powi(2));
            let weight = 0.25 / k + 0.75 * near;
            Warble {
                at: v.at,
                from: v.from * k,
                to: v.to * k,
                glide: v.glide,
                rate: v.rate,
                wobble: v.wobble,
                gain: v.gain * weight,
                rise: v.rise,
                decay: v.decay,
            }
        })
        .collect()
}

/// Air through the throat with a call.
fn breath(at: f32, hz: f32, gain: f32, rise: f32, decay: f32) -> Part {
    Band {
        at,
        hz,
        q: 1.5,
        gain,
        rise,
        decay,
    }
}

/// A body's weight landing or being struck.
fn thud(at: f32, from: f32, gain: f32, decay: f32) -> Part {
    Thump {
        at,
        from,
        to: from * 0.55,
        gain,
        decay,
    }
}

/// A blade closing: a bright, narrow tick.
fn snip(at: f32) -> Part {
    Crackle {
        at,
        count: 3,
        hz: 5200.0,
        q: 7.0,
        gain: 0.12,
        decay: 0.006,
        window: 0.02,
    }
}

/// Wool moving: a soft, low swell.
fn rustle(at: f32, gain: f32) -> Part {
    Band {
        at,
        hz: 1400.0,
        q: 0.7,
        gain,
        rise: 0.04,
        decay: 0.06,
    }
}

/// Bones clicking against each other.
fn bones(at: f32, count: u32, window: f32, gain: f32) -> Part {
    Crackle {
        at,
        count,
        hz: 2300.0,
        q: 9.0,
        gain,
        decay: 0.006,
        window,
    }
}

/// A hollow bone knock: a short ringing band with a hard edge.
fn knock(at: f32, gain: f32) -> Part {
    Band {
        at,
        hz: 950.0,
        q: 5.0,
        gain,
        rise: 0.0005,
        decay: 0.025,
    }
}

/// Wood bending under the string: a burst of dense, low clicks through a ringing band.
fn creak(at: f32, hz: f32, gain: f32, window: f32) -> Part {
    Crackle {
        at,
        count: (window * 180.0) as u32,
        hz,
        q: 12.0,
        gain,
        decay: 0.004,
        window,
    }
}

/// A plucked string.
fn twang(at: f32, hz: f32, gain: f32, decay: f32) -> Part {
    Warble {
        at,
        from: hz * 1.08,
        to: hz,
        glide: 0.03,
        rate: 0.0,
        wobble: 0.0,
        gain,
        rise: 0.001,
        decay,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_unique_and_round_trip() {
        for c in Creature::ALL {
            assert_eq!(Creature::named(c.name()), Some(c));
        }
        let mut names: Vec<_> = Creature::ALL.iter().map(|c| c.name()).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), Creature::ALL.len());
    }

    #[test]
    fn all_is_in_declaration_order() {
        for (i, c) in Creature::ALL.iter().enumerate() {
            assert_eq!(*c as usize, i);
        }
    }

    #[test]
    fn calls_are_voiced_with_harmonics() {
        for c in [Creature::SheepCall, Creature::ZombieGroan] {
            let warbles = c
                .parts()
                .iter()
                .filter(|p| matches!(p, Warble { .. }))
                .count();
            assert!(warbles >= 5, "{c:?} has {warbles} harmonics");
        }
    }
}
