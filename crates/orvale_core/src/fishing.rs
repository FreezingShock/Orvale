//! Fishing as data and rules. The rod is a material (`ROD`), cast with a right-click: the bobber flies in an arc,
//! lands on water, floats, nibbles, and bites; a right-click while it bites reels in a fish of the water's biome.
//! This file is the whole loop with no graphics: the bobber's flight and bobbing (`Line::step`), the bite timer, the
//! fish tables per biome, the sagging line's points and the catch's XP. The app drives it (`terrane_app/src/app/
//! character.rs`, section "The player's fishing") and draws the bobber and the line.
//!
//! Numbers are my defaults (13 Dec 2026), not Nate's: a bite after 4 to 12 seconds (shorter with Fishing Speed), a
//! nibble of about a second, then a bite window of 1.1 s. Fish are items only: they are cooked in a furnace like meat
//! and never eaten.
use terrane_core::terrain::Biome;

/// The rod's item key (a material, held like the shears).
pub const ROD: &str = "orvale:fishing_rod";
/// What a rod costs: sticks for the rod, wool for the line (no string exists yet) and an iron bar for the reel.
pub const ROD_RECIPE: &[(&str, u32)] = &[
    ("orvale:stick", 3),
    ("orvale:wool", 1),
    ("orvale:iron_bars", 1),
];

/// A fish: a raw item and its cooked one.
#[derive(Clone, Copy, Debug)]
pub struct Fish {
    pub raw: &'static str,
    pub cooked: &'static str,
    pub name: &'static str,
    pub cooked_name: &'static str,
    /// The body, the belly and the fins, for the icon and the held model.
    pub body: [u8; 3],
    pub belly: [u8; 3],
    pub fin: [u8; 3],
    /// A catch worth a little more Fishing XP and an Uncommon item.
    pub uncommon: bool,
    /// The Hearthbook's line on where it is caught.
    pub source: &'static str,
}

/// Every fish. Index = the id the biome tables use.
pub const FISH: &[Fish] = &[
    Fish {
        raw: "orvale:raw_carp",
        cooked: "orvale:cooked_carp",
        name: "Meadow Carp",
        cooked_name: "Cooked Carp",
        body: [0xC8, 0x8A, 0x4E],
        belly: [0xEC, 0xD8, 0x9A],
        fin: [0x8E, 0x4E, 0x3A],
        uncommon: false,
        source: "Fish in meadow, steppe and marsh water",
    },
    Fish {
        raw: "orvale:raw_perch",
        cooked: "orvale:cooked_perch",
        name: "Amber Perch",
        cooked_name: "Cooked Perch",
        body: [0xC9, 0x9A, 0x3A],
        belly: [0xF0, 0xE0, 0x9E],
        fin: [0xD0, 0x5A, 0x3E],
        uncommon: false,
        source: "Fish in forest, autumn and meadow water",
    },
    Fish {
        raw: "orvale:raw_trout",
        cooked: "orvale:cooked_trout",
        name: "Brook Trout",
        cooked_name: "Cooked Trout",
        body: [0x6E, 0x9A, 0x7A],
        belly: [0xEA, 0xE4, 0xD0],
        fin: [0x4A, 0x6A, 0x66],
        uncommon: false,
        source: "Fish in forest, pine and highland streams",
    },
    Fish {
        raw: "orvale:raw_char",
        cooked: "orvale:cooked_char",
        name: "Frost Char",
        cooked_name: "Cooked Char",
        body: [0x7A, 0x92, 0xC8],
        belly: [0xF2, 0xB0, 0x92],
        fin: [0x56, 0x5E, 0xA0],
        uncommon: true,
        source: "Fish in cold water: pine woods, snow and highland",
    },
    Fish {
        raw: "orvale:raw_catfish",
        cooked: "orvale:cooked_catfish",
        name: "Dune Catfish",
        cooked_name: "Cooked Catfish",
        body: [0xA0, 0x84, 0x6C],
        belly: [0xD8, 0xC8, 0xB0],
        fin: [0x6C, 0x52, 0x4A],
        uncommon: true,
        source: "Fish in desert pools, steppe and marsh",
    },
    Fish {
        raw: "orvale:raw_pike",
        cooked: "orvale:cooked_pike",
        name: "Reed Pike",
        cooked_name: "Cooked Pike",
        body: [0x6A, 0x8C, 0x4E],
        belly: [0xD0, 0xD8, 0x9A],
        fin: [0x46, 0x62, 0x3A],
        uncommon: true,
        source: "Fish in marsh and autumn water",
    },
    Fish {
        raw: "orvale:raw_cod",
        cooked: "orvale:cooked_cod",
        name: "Dusk Cod",
        cooked_name: "Cooked Cod",
        body: [0x9A, 0x86, 0xB8],
        belly: [0xE4, 0xDA, 0xEC],
        fin: [0x66, 0x56, 0x8E],
        uncommon: false,
        source: "Fish in the sea and its beaches",
    },
    Fish {
        raw: "orvale:raw_bream",
        cooked: "orvale:cooked_bream",
        name: "Sunset Bream",
        cooked_name: "Cooked Bream",
        body: [0xE8, 0x84, 0x64],
        belly: [0xFA, 0xD4, 0xB4],
        fin: [0xB8, 0x50, 0x58],
        uncommon: true,
        source: "Fish in the sea and its beaches",
    },
];

/// The pearl: a rare find in any water, likelier in the sea.
pub const PEARL: &str = "orvale:pearl";

/// The fish of a biome's water as (index into `FISH`, weight). Every biome has a row; one with no entry here
/// (a new biome) fills from the meadow's.
pub fn pool(biome: Biome) -> &'static [(usize, u32)] {
    match biome {
        Biome::Ocean | Biome::Beach => &[(6, 60), (7, 40)],
        Biome::Meadow => &[(0, 55), (1, 45)],
        Biome::Steppe => &[(0, 50), (1, 30), (4, 20)],
        Biome::Forest => &[(2, 45), (1, 40), (0, 15)],
        Biome::Autumn => &[(1, 50), (2, 30), (5, 20)],
        Biome::PineForest => &[(2, 55), (3, 45)],
        Biome::Snow => &[(3, 70), (2, 30)],
        Biome::Highland => &[(3, 55), (2, 45)],
        Biome::Desert => &[(4, 70), (0, 30)],
        Biome::Marsh => &[(5, 50), (0, 25), (4, 25)],
        Biome::MapleSpruce => &[(2, 50), (3, 30), (1, 20)],
        Biome::OldGrowth => &[(2, 55), (3, 45)],
        Biome::Cherry => &[(0, 50), (1, 40), (2, 10)],
    }
}

/// The chance, 0 to 1, that a catch is a pearl instead of a fish.
pub fn pearl_chance(biome: Biome, luck: f32) -> f32 {
    let base = if matches!(biome, Biome::Ocean | Biome::Beach) {
        0.06
    } else {
        0.02
    };
    (base + luck.max(0.0) * 0.0005).min(0.25)
}

/// What a bite brings, from two rolls in `[0, 1)`: the item key. `luck` is Treasure Chance (0 for none).
pub fn catch(biome: Biome, roll: f32, pick: f32, luck: f32) -> &'static str {
    if roll < pearl_chance(biome, luck) {
        return PEARL;
    }
    let pool = pool(biome);
    let total: u32 = pool.iter().map(|(_, w)| w).sum();
    let mut at = (pick.clamp(0.0, 0.9999) * total as f32) as u32;
    for (i, w) in pool {
        if at < *w {
            return FISH[*i].raw;
        }
        at -= w;
    }
    FISH[pool[0].0].raw
}

/// `catch` with live bait: a pearl is twice as likely and the uncommon fish of the water bite three times as often.
pub fn catch_baited(biome: Biome, roll: f32, pick: f32, luck: f32) -> &'static str {
    if roll < (pearl_chance(biome, luck) * 2.0).min(0.25) {
        return PEARL;
    }
    let weighted: Vec<(usize, u32)> = pool(biome)
        .iter()
        .map(|&(i, w)| (i, if FISH[i].uncommon { w * 3 } else { w }))
        .collect();
    let total: u32 = weighted.iter().map(|(_, w)| w).sum();
    let mut at = (pick.clamp(0.0, 0.9999) * total as f32) as u32;
    for (i, w) in weighted {
        if at < w {
            return FISH[i].raw;
        }
        at -= w;
    }
    FISH[pool(biome)[0].0].raw
}

/// The common raw fish that serve as bait.
pub fn bait_keys() -> impl Iterator<Item = &'static str> {
    FISH.iter().filter(|f| !f.uncommon).map(|f| f.raw)
}

/// What Sunken Treasure brings up beside the fish, from two rolls in `[0, 1)`: an item and a count, or nothing.
pub fn treasure(roll: f32, pick: f32) -> Option<(&'static str, u32)> {
    const CHANCE: f32 = 0.08;
    const LOOT: [(&str, u32, f32); 4] = [
        ("orvale:gem_dust", 2, 0.45),
        ("orvale:lapis_lazuli", 3, 0.30),
        ("orvale:iron_ingot", 1, 0.20),
        ("orvale:diamond", 1, 0.05),
    ];
    if roll >= CHANCE {
        return None;
    }
    let mut at = 0.0;
    LOOT.iter()
        .find(|l| {
            at += l.2;
            pick < at
        })
        .map(|l| (l.0, l.1))
}

/// The fish whose raw or cooked key is `key`.
pub fn fish_of(key: &str) -> Option<&'static Fish> {
    FISH.iter().find(|f| f.raw == key || f.cooked == key)
}

/// Whether `key` is a cooked fish.
pub fn is_cooked(key: &str) -> bool {
    FISH.iter().any(|f| f.cooked == key)
}

/// Fishing skill XP for a common catch: about 300 catches (an hour) to Lv 10. Player XP from a catch is separate
/// (`gameplay::xp::Source::Fish`).
pub const CATCH_SKILL_XP: u64 = 30;

/// The Fishing XP of a catch: more for an uncommon fish, and a pearl is a prize.
pub fn catch_xp(key: &str) -> u64 {
    if key == PEARL {
        CATCH_SKILL_XP * 3
    } else if fish_of(key).is_some_and(|f| f.uncommon) {
        CATCH_SKILL_XP + 20
    } else {
        CATCH_SKILL_XP
    }
}

/// The Hearthbook's line on where an item comes from, for a fish, a cooked fish or the pearl.
pub fn source_text(key: &str) -> Option<&'static str> {
    if let Some(f) = fish_of(key) {
        return Some(if f.raw == key {
            f.source
        } else {
            "Cook the raw fish in a furnace"
        });
    }
    (key == PEARL).then_some("A rare catch from any water, likeliest in the sea")
}

// ---- The line -------------------------------------------------------------------------------------------------------

/// Blocks per second a cast leaves the rod at.
pub const CAST_SPEED: f32 = 15.0;
/// Blocks per second squared pulling the bobber down.
pub const GRAVITY: f32 = 22.0;
/// A cast that has not landed after this many seconds is lost.
pub const MAX_FLIGHT: f32 = 3.0;
/// The line's reach: past this many blocks from the angler it goes slack and is reeled in.
pub const MAX_LINE: f32 = 28.0;
/// Seconds to wait for a nibble, before Fishing Speed.
pub const WAIT: (f32, f32) = (4.0, 12.0);
/// Seconds of nibbling before the bite.
pub const NIBBLE: f32 = 0.9;
/// Seconds a bite lasts: reel in during it to land the fish.
pub const BITE_WINDOW: f32 = 1.1;
/// Seconds the bobber takes to come back to the angler.
pub const REEL_TIME: f32 = 0.4;

/// What the world answers the bobber.
pub trait Probe {
    /// The water's surface height at a point inside water, None when the point is not in water.
    fn water_top(&self, p: [f32; 3]) -> Option<f32>;
    /// Whether the point is inside a solid block.
    fn solid(&self, p: [f32; 3]) -> bool;
}

/// Where the bobber is in its life.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    /// In the air.
    Flying,
    /// On the water, waiting for a fish.
    Floating,
    /// A fish is testing the bait: small dips.
    Nibble,
    /// The fish has taken it: reel in now.
    Bite,
    /// Came down on land: reel it in.
    Resting,
    /// Coming back to the angler; `catch` tells whether a fish is on.
    Reeling { catch: bool },
    /// Arrived: the app takes the fish (if any) and drops the line.
    Done { catch: bool },
}

/// Something that happened this step, for sounds and effects.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// The bobber hit the water at a point, with a force 0 to 1.
    Splash([f32; 3], f32),
    /// A fish tested the line.
    Nibble([f32; 3]),
    /// A fish took it.
    Bite([f32; 3]),
    /// The bite was missed: the fish got away and the line floats again.
    Escaped([f32; 3]),
    /// The cast came down on dry land.
    Dry([f32; 3]),
    /// The line went slack or the cast fell short; it comes back empty.
    Slack,
}

/// One cast line: the bobber, and the bite timer.
#[derive(Clone, Debug)]
pub struct Line {
    pub phase: Phase,
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    /// Seconds in this phase.
    pub t: f32,
    /// How far the bobber is pulled under, 0 to 1 (a nibble is a short dip, a bite a plunge).
    pub dip: f32,
    /// Seconds a floating bobber waits before the nibble.
    wait: f32,
    /// The water's surface where it floats.
    rest_y: f32,
    from: [f32; 3],
    /// Where the bobber was when it was reeled in.
    struck: [f32; 3],
    /// Fishing Speed as a multiplier on the wait (1 is none).
    speed: f32,
    rng: u64,
    clock: f32,
    /// Seconds a bite lasts.
    pub window: f32,
    /// Whether live bait is on the hook.
    pub baited: bool,
    /// A capture holds the line in its phase: no timers run.
    frozen: bool,
}

impl Line {
    /// A cast from `eye` along `dir` (unit), a little up. `seed` makes the waits repeat in a capture, `speed` is the
    /// Fishing Speed multiplier.
    pub fn cast(eye: [f32; 3], dir: [f32; 3], seed: u64, speed: f32) -> Line {
        let mut l = Line {
            phase: Phase::Flying,
            pos: [
                eye[0] + dir[0] * 0.6,
                eye[1] + dir[1] * 0.6 - 0.2,
                eye[2] + dir[2] * 0.6,
            ],
            vel: [
                dir[0] * CAST_SPEED,
                dir[1] * CAST_SPEED + 3.5,
                dir[2] * CAST_SPEED,
            ],
            t: 0.0,
            dip: 0.0,
            wait: 0.0,
            rest_y: 0.0,
            from: eye,
            struck: eye,
            speed: speed.max(0.25),
            rng: seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1,
            clock: 0.0,
            window: BITE_WINDOW,
            baited: false,
            frozen: false,
        };
        l.wait = l.next_wait();
        l
    }

    /// A line already floating at `pos` on water `top` (a capture's scene, tests).
    pub fn floating(pos: [f32; 3], top: f32, seed: u64) -> Line {
        let mut l = Line::cast(pos, [0.0, 0.0, 1.0], seed, 1.0);
        l.phase = Phase::Floating;
        l.pos = [pos[0], top, pos[2]];
        l.vel = [0.0; 3];
        l.rest_y = top;
        l
    }

    /// A line held in `phase` on water `top` at `pos`, for a capture: its timers never run, so the shot repeats.
    pub fn pinned(pos: [f32; 3], top: f32, phase: Phase) -> Line {
        let mut l = Line::floating(pos, top, 1);
        l.phase = phase;
        l.frozen = true;
        l.dip = match phase {
            Phase::Bite => 0.9,
            Phase::Nibble => 0.3,
            _ => 0.0,
        };
        l
    }

    /// A new line already floating where this one's fish was struck: the same speed and window, a fresh wait, no bait.
    pub fn recast(&self) -> Line {
        let mut l = Line::floating(self.struck, self.rest_y, self.rng);
        l.speed = self.speed;
        l.window = self.window;
        l.wait = l.next_wait();
        l
    }

    /// The next number in `[0, 1)`.
    pub fn roll(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng >> 40) as f32 / (1u64 << 24) as f32
    }

    fn next_wait(&mut self) -> f32 {
        let r = self.roll();
        (WAIT.0 + (WAIT.1 - WAIT.0) * r) / self.speed
    }

    /// Where the bobber is drawn: its place, pulled under by `dip`.
    pub fn draw_pos(&self) -> [f32; 3] {
        [self.pos[0], self.pos[1] - 0.2 * self.dip, self.pos[2]]
    }

    /// Whether a fish is on the line right now.
    pub fn biting(&self) -> bool {
        self.phase == Phase::Bite
    }

    /// Whether the line is in the water (it bobs, and rings spread from it).
    pub fn on_water(&self) -> bool {
        matches!(self.phase, Phase::Floating | Phase::Nibble | Phase::Bite)
    }

    /// Right-click on a cast line: reel it in. A bite lands the fish; anything else brings it back empty. False when
    /// it is already coming back.
    pub fn reel(&mut self) -> bool {
        if matches!(self.phase, Phase::Reeling { .. } | Phase::Done { .. }) {
            return false;
        }
        let catch = self.phase == Phase::Bite;
        self.from = self.pos;
        self.struck = [self.pos[0], self.rest_y, self.pos[2]];
        self.phase = Phase::Reeling { catch };
        self.t = 0.0;
        self.dip = 0.0;
        true
    }

    /// Moves the line `dt` seconds. `anchor` is the rod tip the line hangs from (the reel brings the bobber there).
    pub fn step(&mut self, dt: f32, world: &impl Probe, anchor: [f32; 3]) -> Vec<Event> {
        let mut out = Vec::new();
        if self.frozen {
            return out;
        }
        self.clock += dt;
        self.t += dt;
        let far = {
            let (dx, dz) = (self.pos[0] - anchor[0], self.pos[2] - anchor[2]);
            (dx * dx + dz * dz).sqrt() > MAX_LINE
        };
        if far && !matches!(self.phase, Phase::Reeling { .. } | Phase::Done { .. }) {
            out.push(Event::Slack);
            self.reel();
            self.phase = Phase::Reeling { catch: false };
            return out;
        }
        match self.phase {
            Phase::Flying => self.fly(dt, world, &mut out),
            Phase::Floating => {
                self.bob(0.02);
                self.dip *= (1.0 - dt * 8.0).max(0.0);
                if self.t >= self.wait {
                    self.phase = Phase::Nibble;
                    self.t = 0.0;
                    out.push(Event::Nibble(self.pos));
                }
            }
            Phase::Nibble => {
                // Two quick dips, then it takes.
                let k = (self.t / NIBBLE).min(1.0);
                self.dip = 0.35 * (k * std::f32::consts::PI * 4.0).sin().abs();
                self.bob(0.02);
                if self.t >= NIBBLE {
                    self.phase = Phase::Bite;
                    self.t = 0.0;
                    self.dip = 1.0;
                    out.push(Event::Bite(self.pos));
                }
            }
            Phase::Bite => {
                // The bobber is dragged under and tugged.
                self.dip = 0.85 + 0.15 * (self.t * 30.0).sin();
                self.bob(0.0);
                if self.t >= self.window {
                    self.phase = Phase::Floating;
                    self.t = 0.0;
                    self.dip = 0.0;
                    self.wait = self.next_wait();
                    out.push(Event::Escaped(self.pos));
                }
            }
            Phase::Resting => {}
            Phase::Reeling { catch } => {
                let p = (self.t / REEL_TIME).min(1.0);
                let ease = p * p * (3.0 - 2.0 * p);
                for i in 0..3 {
                    self.pos[i] = self.from[i] + (anchor[i] - self.from[i]) * ease;
                }
                self.pos[1] += 1.2 * (p * std::f32::consts::PI).sin();
                if p >= 1.0 {
                    self.phase = Phase::Done { catch };
                }
            }
            Phase::Done { .. } => {}
        }
        out
    }

    fn bob(&mut self, amp: f32) {
        self.pos[1] = self.rest_y + amp * (self.clock * 3.1).sin();
    }

    fn fly(&mut self, dt: f32, world: &impl Probe, out: &mut Vec<Event>) {
        if self.t > MAX_FLIGHT {
            out.push(Event::Slack);
            self.phase = Phase::Reeling { catch: false };
            self.from = self.pos;
            self.t = 0.0;
            return;
        }
        let speed = (self.vel.iter().map(|v| v * v).sum::<f32>()).sqrt();
        let n = ((speed * dt / 0.25).ceil() as usize).clamp(1, 16);
        let h = dt / n as f32;
        for _ in 0..n {
            self.vel[1] -= GRAVITY * h;
            let next = [
                self.pos[0] + self.vel[0] * h,
                self.pos[1] + self.vel[1] * h,
                self.pos[2] + self.vel[2] * h,
            ];
            if let Some(top) = world.water_top(next) {
                if next[1] <= top {
                    self.pos = [next[0], top, next[2]];
                    self.rest_y = top;
                    let force = (-self.vel[1] / 14.0).clamp(0.2, 1.0);
                    self.vel = [0.0; 3];
                    self.phase = Phase::Floating;
                    self.t = 0.0;
                    out.push(Event::Splash(self.pos, force));
                    return;
                }
            }
            if world.solid(next) {
                self.vel = [0.0; 3];
                self.phase = Phase::Resting;
                self.t = 0.0;
                out.push(Event::Dry(self.pos));
                return;
            }
            self.pos = next;
        }
    }
}

/// `n + 1` points along the line from the rod tip `a` to the bobber `b`, sagging by `slack` blocks at the middle
/// (a taut line has none).
pub fn line_points(a: [f32; 3], b: [f32; 3], n: usize, slack: f32) -> Vec<[f32; 3]> {
    let n = n.max(1);
    (0..=n)
        .map(|i| {
            let k = i as f32 / n as f32;
            let sag = slack * 4.0 * k * (1.0 - k);
            [
                a[0] + (b[0] - a[0]) * k,
                a[1] + (b[1] - a[1]) * k - sag,
                a[2] + (b[2] - a[2]) * k,
            ]
        })
        .collect()
}

/// How much a line of `len` blocks sags: long lines sag more, a bite pulls it taut.
pub fn slack_for(len: f32, phase: Phase) -> f32 {
    let k = match phase {
        Phase::Bite => 0.15,
        Phase::Flying | Phase::Reeling { .. } => 0.3,
        _ => 1.0,
    };
    (0.05 * len).min(1.2) * k
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A flat lake: water below y = 10 for z > 5, dry ground below y = 10 elsewhere.
    struct Lake;
    impl Probe for Lake {
        fn water_top(&self, p: [f32; 3]) -> Option<f32> {
            (p[2] > 5.0 && p[1] < 10.5).then_some(10.0)
        }
        fn solid(&self, p: [f32; 3]) -> bool {
            p[2] <= 5.0 && p[1] < 9.0
        }
    }

    fn run(l: &mut Line, secs: f32, anchor: [f32; 3]) -> Vec<Event> {
        let mut all = Vec::new();
        let mut t = 0.0;
        while t < secs {
            all.extend(l.step(1.0 / 60.0, &Lake, anchor));
            t += 1.0 / 60.0;
        }
        all
    }

    #[test]
    fn a_cast_over_water_lands_and_splashes() {
        let mut l = Line::cast([0.0, 11.6, 0.0], [0.0, 0.2, 0.98], 7, 1.0);
        let ev = run(&mut l, 2.0, [0.0, 11.6, 0.0]);
        assert!(ev.iter().any(|e| matches!(e, Event::Splash(..))), "{ev:?}");
        assert!(l.on_water());
        assert!((l.pos[1] - 10.0).abs() < 0.1);
    }

    #[test]
    fn a_cast_onto_land_rests_and_comes_back_empty() {
        let mut l = Line::cast([0.0, 11.6, 0.0], [0.0, -0.1, -1.0], 7, 1.0);
        let ev = run(&mut l, 2.0, [0.0, 11.6, 0.0]);
        assert!(ev.iter().any(|e| matches!(e, Event::Dry(..))), "{ev:?}");
        assert_eq!(l.phase, Phase::Resting);
        assert!(l.reel());
        run(&mut l, 1.0, [0.0, 11.6, 0.0]);
        assert_eq!(l.phase, Phase::Done { catch: false });
    }

    #[test]
    fn a_floating_line_nibbles_then_bites_then_lets_go() {
        let mut l = Line::floating([0.0, 10.0, 12.0], 10.0, 3);
        let ev = run(&mut l, 20.0, [0.0, 11.0, 0.0]);
        let nib = ev.iter().position(|e| matches!(e, Event::Nibble(_)));
        let bite = ev.iter().position(|e| matches!(e, Event::Bite(_)));
        let gone = ev.iter().position(|e| matches!(e, Event::Escaped(_)));
        assert!(nib.is_some() && bite > nib && gone > bite, "{ev:?}");
    }

    #[test]
    fn reeling_during_a_bite_lands_a_fish() {
        let mut l = Line::floating([0.0, 10.0, 12.0], 10.0, 3);
        let anchor = [0.0, 11.0, 0.0];
        for _ in 0..3000 {
            l.step(1.0 / 60.0, &Lake, anchor);
            if l.biting() {
                break;
            }
        }
        assert!(l.biting());
        assert!(l.dip > 0.5);
        assert!(l.reel());
        assert!(!l.reel(), "a second click while it comes back does nothing");
        run(&mut l, 1.0, anchor);
        assert_eq!(l.phase, Phase::Done { catch: true });
        assert!((l.pos[0] - anchor[0]).abs() < 0.01 && (l.pos[2] - anchor[2]).abs() < 0.01);
    }

    #[test]
    fn reeling_early_brings_it_back_empty() {
        let mut l = Line::floating([0.0, 10.0, 12.0], 10.0, 3);
        run(&mut l, 0.5, [0.0, 11.0, 0.0]);
        assert!(l.reel());
        run(&mut l, 1.0, [0.0, 11.0, 0.0]);
        assert_eq!(l.phase, Phase::Done { catch: false });
    }

    #[test]
    fn a_line_that_stretches_too_far_goes_slack() {
        let mut l = Line::floating([0.0, 10.0, 40.0], 10.0, 3);
        let ev = run(&mut l, 1.0, [0.0, 11.0, 0.0]);
        assert!(ev.contains(&Event::Slack));
        assert_eq!(l.phase, Phase::Done { catch: false });
    }

    #[test]
    fn fishing_speed_shortens_the_wait() {
        let slow = Line::cast([0.0; 3], [0.0, 0.0, 1.0], 9, 1.0).wait;
        let fast = Line::cast([0.0; 3], [0.0, 0.0, 1.0], 9, 3.0).wait;
        assert!(fast < slow / 2.5, "{fast} vs {slow}");
        assert!((WAIT.0..=WAIT.1).contains(&slow));
    }

    #[test]
    fn the_same_seed_waits_the_same() {
        let a = Line::cast([0.0; 3], [0.0, 0.0, 1.0], 5, 1.0).wait;
        let b = Line::cast([0.0; 3], [0.0, 0.0, 1.0], 5, 1.0).wait;
        let c = Line::cast([0.0; 3], [0.0, 0.0, 1.0], 6, 1.0).wait;
        assert_eq!(a, b);
        assert_ne!(a, c);
    }

    #[test]
    fn every_biome_has_fish_and_every_index_exists() {
        for b in [
            Biome::Ocean,
            Biome::Beach,
            Biome::Meadow,
            Biome::Forest,
            Biome::PineForest,
            Biome::Autumn,
            Biome::Desert,
            Biome::Snow,
            Biome::Highland,
            Biome::Marsh,
            Biome::Steppe,
        ] {
            let p = pool(b);
            assert!(!p.is_empty());
            assert!(p.iter().all(|(i, w)| *i < FISH.len() && *w > 0));
        }
    }

    #[test]
    fn a_catch_comes_from_its_biomes_pool_or_is_a_pearl() {
        for biome in [Biome::Forest, Biome::Desert, Biome::Ocean, Biome::Snow] {
            let allowed: Vec<_> = pool(biome).iter().map(|(i, _)| FISH[*i].raw).collect();
            for k in 0..200 {
                let r = k as f32 / 200.0;
                let got = catch(biome, r, (r * 7.3).fract(), 0.0);
                assert!(got == PEARL || allowed.contains(&got), "{biome:?} {got}");
            }
        }
        assert_eq!(catch(Biome::Ocean, 0.99, 0.0, 0.0), "orvale:raw_cod");
        assert_eq!(catch(Biome::Ocean, 0.0, 0.5, 0.0), PEARL);
    }

    #[test]
    fn the_sea_gives_pearls_more_often() {
        assert!(pearl_chance(Biome::Ocean, 0.0) > pearl_chance(Biome::Forest, 0.0));
        assert!(pearl_chance(Biome::Forest, 100.0) > pearl_chance(Biome::Forest, 0.0));
    }

    #[test]
    fn xp_rewards_rarer_catches() {
        assert!(catch_xp("orvale:raw_char") > catch_xp("orvale:raw_carp"));
        assert!(catch_xp(PEARL) > catch_xp("orvale:raw_char"));
    }

    #[test]
    fn the_line_sags_in_the_middle_and_is_straight_at_the_ends() {
        let p = line_points([0.0, 2.0, 0.0], [10.0, 2.0, 0.0], 10, 1.0);
        assert_eq!(p.len(), 11);
        assert_eq!(p[0], [0.0, 2.0, 0.0]);
        assert_eq!(p[10], [10.0, 2.0, 0.0]);
        assert!((p[5][1] - 1.0).abs() < 1e-5);
        assert!(slack_for(20.0, Phase::Bite) < slack_for(20.0, Phase::Floating));
    }

    #[test]
    fn bait_draws_the_uncommon_fish_and_treasure_is_rare() {
        let rare = |f: fn(Biome, f32, f32, f32) -> &'static str| {
            (0..100)
                .filter(|&i| {
                    let key = f(Biome::Marsh, 0.9, i as f32 / 100.0, 0.0);
                    fish_of(key).is_some_and(|x| x.uncommon)
                })
                .count()
        };
        assert!(rare(catch_baited) > rare(catch));
        assert!(treasure(0.5, 0.1).is_none());
        assert_eq!(treasure(0.01, 0.99), Some(("orvale:diamond", 1)));
    }
}
