//! The button simulator: six skill buttons in a line on a pad beside the spawn plaza.
//!
//! Each press of a button gains that button's stat and spends the stat of the button before it in the line, so
//! the stats form a chain: General (free) feeds Farming, which feeds Foraging, then Mining, Combat and Fishing.
//! A press you cannot pay for is refused and changes nothing.
//!
//! Stats are what buttons trade in. Attributes (Health, Speed and the rest, see `Attribute`) are a separate
//! list: they come from gear and level, never from buttons, and nothing here changes them.
//!
//! Every way of pressing (a right-click, a held right-click, stepping on a plate, standing on it, any mix of
//! these at once) goes through one `Presser`, which allows at most one press per `COOLDOWN` seconds of game
//! time, shared by all six buttons. See `Presser::try_press`.
//!
//! Pure logic: no graphics and no clock of its own. The window passes the time in.

pub mod layout;
pub mod look;
pub mod perks;
pub mod save;
pub mod sidebar;
pub mod tracks;

/// Seconds between two presses, whatever the input. One shared clock for every button and every input.
pub const COOLDOWN: f64 = 0.25;

/// The six button skills, in their order along the line (west to east). Each one's cost is the stat of the
/// skill before it, so the line order is the chain order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Skill {
    General,
    Farming,
    Foraging,
    Mining,
    Combat,
    Fishing,
}

impl Skill {
    pub const ALL: [Skill; 6] = [
        Skill::General,
        Skill::Farming,
        Skill::Foraging,
        Skill::Mining,
        Skill::Combat,
        Skill::Fishing,
    ];

    /// Position in `ALL`, for per-skill arrays.
    pub const fn index(self) -> usize {
        self as usize
    }

    pub const fn name(self) -> &'static str {
        match self {
            Skill::General => "General",
            Skill::Farming => "Farming",
            Skill::Foraging => "Foraging",
            Skill::Mining => "Mining",
            Skill::Combat => "Combat",
            Skill::Fishing => "Fishing",
        }
    }

    /// The stat this skill's button gives.
    pub const fn stat(self) -> Stat {
        match self {
            Skill::General => Stat::Sapphire,
            Skill::Farming => Stat::Grain,
            Skill::Foraging => Stat::Knot,
            Skill::Mining => Stat::Hardness,
            Skill::Combat => Stat::Ruby,
            Skill::Fishing => Stat::Pearl,
        }
    }

    /// The skill before this one in the chain, whose stat this button spends. General spends nothing.
    pub const fn feeder(self) -> Option<Skill> {
        match self {
            Skill::General => None,
            Skill::Farming => Some(Skill::General),
            Skill::Foraging => Some(Skill::Farming),
            Skill::Mining => Some(Skill::Foraging),
            Skill::Combat => Some(Skill::Mining),
            Skill::Fishing => Some(Skill::Combat),
        }
    }
}

/// Chain boost, per step up the line. The button one step above a skill is its booster: each point of the
/// booster's stat raises this skill's gain per press by a percentage. The percentage rises by `BOOST_STEP` per
/// step, so Grain adds 100% per point to Sapphire, Knot 125% to Grain, Hardness 150% to Knot, Ruby 175% to
/// Hardness and Pearl 200% to Ruby. Fishing has nothing above it, so it gets no boost. Costs never change.
/// Direction and numbers as Nate asked on 6 Dec 2026; see `memory/decisions/2026/2026-12-06-stat-chain-boost.md`.
pub const BOOST_STEP: u64 = 25;

impl Skill {
    /// The skill one step up the line, whose stat boosts this button's gain per press. Fishing has none.
    pub const fn booster(self) -> Option<Skill> {
        match self {
            Skill::General => Some(Skill::Farming),
            Skill::Farming => Some(Skill::Foraging),
            Skill::Foraging => Some(Skill::Mining),
            Skill::Mining => Some(Skill::Combat),
            Skill::Combat => Some(Skill::Fishing),
            Skill::Fishing => None,
        }
    }

    /// Percent gain per point of the booster's stat, or None when the skill has no booster.
    /// General 100, Farming 125, Foraging 150, Mining 175, Combat 200.
    pub const fn boost_per_point(self) -> Option<u64> {
        match self.booster() {
            Some(_) => Some(100 + BOOST_STEP * self.index() as u64),
            None => None,
        }
    }
}

/// The stats buttons trade in, one per skill, in `Skill::ALL` order. Names follow the stat families of the
/// stat and gear loop (docs/game/STAT_GEAR_LOOP.md).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Stat {
    Sapphire,
    Grain,
    Knot,
    Hardness,
    Ruby,
    Pearl,
}

impl Stat {
    pub const ALL: [Stat; 6] = [
        Stat::Sapphire,
        Stat::Grain,
        Stat::Knot,
        Stat::Hardness,
        Stat::Ruby,
        Stat::Pearl,
    ];

    pub const fn index(self) -> usize {
        self as usize
    }

    pub const fn name(self) -> &'static str {
        match self {
            Stat::Sapphire => "Sapphire",
            Stat::Grain => "Grain",
            Stat::Knot => "Knot",
            Stat::Hardness => "Hardness",
            Stat::Ruby => "Ruby",
            Stat::Pearl => "Pearl",
        }
    }

    /// The key used in the save file.
    pub const fn key(self) -> &'static str {
        match self {
            Stat::Sapphire => "sapphire",
            Stat::Grain => "grain",
            Stat::Knot => "knot",
            Stat::Hardness => "hardness",
            Stat::Ruby => "ruby",
            Stat::Pearl => "pearl",
        }
    }
}

/// Attributes: the body's numbers. Kept apart from stats on purpose. Buttons never change them; gear and
/// level will. Listed here so the two lists are never mixed up in code or in the UI.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Attribute {
    Health,
    Speed,
    Strength,
    Defense,
    Luck,
    Reach,
}

impl Attribute {
    pub const ALL: [Attribute; 6] = [
        Attribute::Health,
        Attribute::Speed,
        Attribute::Strength,
        Attribute::Defense,
        Attribute::Luck,
        Attribute::Reach,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Attribute::Health => "Health",
            Attribute::Speed => "Speed",
            Attribute::Strength => "Strength",
            Attribute::Defense => "Defense",
            Attribute::Luck => "Luck",
            Attribute::Reach => "Reach",
        }
    }

    /// The value a new player starts with.
    pub const fn base(self) -> f32 {
        match self {
            Attribute::Health => 100.0,
            Attribute::Speed => 100.0,
            Attribute::Strength => 10.0,
            Attribute::Defense => 0.0,
            Attribute::Luck => 0.0,
            // Blocks. The break, place and use reach of a new player (was 6 in the world, 4.5 here).
            Attribute::Reach => 7.5,
        }
    }
}

/// One base-tier button: what a press gives and what it costs. Placeholder numbers, tuned later.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ButtonDef {
    pub skill: Skill,
    /// Stat gained per press.
    pub gain: u64,
    /// Feeder stat spent per press. Zero for General.
    pub cost: u64,
    /// Skill XP per press.
    pub xp: u64,
}

/// The six base buttons, in line order.
pub const BASE: [ButtonDef; 6] = [
    ButtonDef {
        skill: Skill::General,
        gain: 1,
        cost: 0,
        xp: 1,
    },
    ButtonDef {
        skill: Skill::Farming,
        gain: 1,
        cost: 5,
        xp: 2,
    },
    ButtonDef {
        skill: Skill::Foraging,
        gain: 1,
        cost: 5,
        xp: 3,
    },
    ButtonDef {
        skill: Skill::Mining,
        gain: 1,
        cost: 5,
        xp: 4,
    },
    ButtonDef {
        skill: Skill::Combat,
        gain: 1,
        cost: 5,
        xp: 5,
    },
    ButtonDef {
        skill: Skill::Fishing,
        gain: 1,
        cost: 5,
        xp: 6,
    },
];

/// Button tiers: the base row is tier 1. Each tier up gives more per press and costs more, and opens at a skill
/// level. Only tier 1 is built in the world so far; this is the table the later rows will read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tier {
    pub tier: u8,
    /// Multiplies the base gain and XP.
    pub gain_x: u64,
    /// Multiplies the base cost.
    pub cost_x: u64,
    /// Skill level of this button's skill that opens the tier.
    pub opens_at: u32,
}

/// Tiers from docs/plans/skill-stats.md section 1c (5 Dec): tier n gains n primaries and costs 5 n, and opens at
/// skill level 0, 3, 8 and 14. The level gates are placeholders for a playtest. `tracks` reads this table.
pub const TIERS: [Tier; 4] = [
    Tier {
        tier: 1,
        gain_x: 1,
        cost_x: 1,
        opens_at: 0,
    },
    Tier {
        tier: 2,
        gain_x: 2,
        cost_x: 2,
        opens_at: 3,
    },
    Tier {
        tier: 3,
        gain_x: 3,
        cost_x: 3,
        opens_at: 8,
    },
    Tier {
        tier: 4,
        gain_x: 4,
        cost_x: 4,
        opens_at: 14,
    },
];

/// The button for `skill` at `tier` (1-based), or None past the table.
pub fn button(skill: Skill, tier: u8) -> Option<ButtonDef> {
    let t = TIERS.iter().find(|t| t.tier == tier)?;
    let b = BASE[skill.index()];
    Some(ButtonDef {
        skill,
        gain: b.gain * t.gain_x,
        cost: b.cost * t.cost_x,
        xp: b.xp * t.gain_x,
    })
}

impl Ledger {
    /// Whether `skill`'s button at `tier` is open to this player.
    pub fn tier_open(&self, skill: Skill, tier: u8) -> bool {
        TIERS
            .iter()
            .find(|t| t.tier == tier)
            .is_some_and(|t| self.skill_level(skill) >= t.opens_at)
    }
}

/// What the player owns from buttons: a count per stat, XP per skill and presses per button.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ledger {
    pub stats: [u64; 6],
    pub skill_xp: [u64; 6],
    pub presses: [u64; 6],
}

/// What a press attempt did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The press went through.
    Pressed {
        skill: Skill,
        gained: u64,
        /// The stat spent and how much, or None for General.
        spent: Option<(Stat, u64)>,
    },
    /// Not enough of the feeder stat. Nothing changed, and the cooldown still started so a held input
    /// does not flash the refusal every frame.
    TooPoor {
        skill: Skill,
        need: u64,
        have: u64,
        stat: Stat,
    },
    /// Inside the cooldown. Nothing changed.
    Cooling,
}

impl Ledger {
    pub fn stat(&self, s: Stat) -> u64 {
        self.stats[s.index()]
    }

    /// What one press of `def` gains right now: the base gain, plus the booster's percentage per point it owns.
    /// Rounds down. With no booster points it is exactly `def.gain`.
    pub fn gain_now(&self, def: &ButtonDef) -> u64 {
        let Some(per) = def.skill.boost_per_point() else {
            return def.gain;
        };
        let booster = def.skill.booster().unwrap_or(def.skill);
        let points = self.stat(booster.stat());
        let percent = 100u64.saturating_add(per.saturating_mul(points));
        def.gain.saturating_mul(percent) / 100
    }

    /// Apply one press of `def`, ignoring the cooldown. Refuses without change when the feeder stat is short.
    pub fn apply(&mut self, def: &ButtonDef) -> Outcome {
        let skill = def.skill;
        let gained = self.gain_now(def);
        let spent = match skill.feeder() {
            Some(f) => {
                let have = self.stats[f.stat().index()];
                if have < def.cost {
                    return Outcome::TooPoor {
                        skill,
                        need: def.cost,
                        have,
                        stat: f.stat(),
                    };
                }
                self.stats[f.stat().index()] = have - def.cost;
                Some((f.stat(), def.cost))
            }
            None => None,
        };
        let i = skill.index();
        self.stats[skill.stat().index()] = self.stats[skill.stat().index()].saturating_add(gained);
        self.skill_xp[i] = self.skill_xp[i].saturating_add(def.xp);
        self.presses[i] = self.presses[i].saturating_add(1);
        Outcome::Pressed {
            skill,
            gained,
            spent,
        }
    }

    /// Skill level from XP: level n needs `xp_for(n)` XP in total (50, 175, 375, ... from Nate's table).
    pub fn skill_level(&self, s: Skill) -> u32 {
        level_for(self.skill_xp[s.index()])
    }

    /// The shown level, XP into it, and XP the next level needs. Every skill shows at least Lv 1, so a skill with no XP
    /// is Lv 1 with `0` into 75 (the XP to reach Lv 2). Above zero XP this is the raw level and its thresholds.
    pub fn skill_progress(&self, s: Skill) -> (u32, u64, u64) {
        let xp = self.skill_xp[s.index()];
        let raw = level_for(xp);
        let shown = shown_level(raw);
        let lo = if raw == 0 { 0 } else { xp_for(shown) };
        (shown, xp - lo, xp_for(shown + 1) - lo)
    }

    /// The six skill levels added up.
    pub fn total_level(&self) -> u32 {
        Skill::ALL.iter().map(|&s| self.skill_level(s)).sum()
    }

    /// The total the player sees: the six shown levels added up (each skill counts at least Lv 1).
    pub fn shown_total_level(&self) -> u32 {
        Skill::ALL
            .iter()
            .map(|&s| shown_level(self.skill_level(s)))
            .sum()
    }
}

/// Total skill XP that reaches level `n`.
pub const fn xp_for(n: u32) -> u64 {
    if n <= 50 {
        SKILL_CUMULATIVE_XP[n as usize]
    } else {
        // Past the table (levels 51 to 100): the last step (4,000,000) repeats.
        SKILL_CUMULATIVE_XP[50] + (n as u64 - 50) * 4_000_000
    }
}

/// XP to go from level n-1 to n, levels 0 to 50 (Nate's table, 18 Dec). One curve for every skill.
pub const SKILL_STEP_XP: [u64; 51] = {
    let mut t = [0u64; 51];
    let head: [u64; 20] = [
        50, 125, 200, 300, 500, 750, 1_000, 1_500, 2_000, 3_500, 5_000, 7_500, 10_000, 15_000,
        20_000, 30_000, 50_000, 75_000, 100_000, 200_000,
    ];
    let mut i = 0;
    while i < 20 {
        t[i + 1] = head[i];
        i += 1;
    }
    // Levels 21 to 28: 300k up to 1M in 100k steps.
    let mut n = 21;
    while n <= 44 {
        t[n] = if n <= 27 {
            100_000 * (n as u64 - 18)
        } else {
            1_000_000 + 100_000 * (n as u64 - 28)
        };
        n += 1;
    }
    t[45] = 2_750_000;
    t[46] = 2_900_000;
    t[47] = 3_100_000;
    t[48] = 3_400_000;
    t[49] = 3_700_000;
    t[50] = 4_000_000;
    t
};

/// Total XP at the start of each level, 0 to 50 (the table's Cumulative column; level 50 is 55,172,425).
pub const SKILL_CUMULATIVE_XP: [u64; 51] = {
    let mut t = [0u64; 51];
    let mut n = 1;
    while n <= 50 {
        t[n] = t[n - 1] + SKILL_STEP_XP[n];
        n += 1;
    }
    t
};

/// Coins paid for reaching level n (table's Coins column, level 1 to 50). Stored only: the game has no coin currency yet.
pub const SKILL_LEVEL_COINS: [u32; 51] = {
    let mut t = [0u32; 51];
    let head: [u32; 9] = [100, 250, 500, 750, 1000, 2000, 3000, 4000, 5000];
    let mut i = 0;
    while i < 9 {
        t[i + 1] = head[i];
        i += 1;
    }
    let mid: [u32; 11] = [
        7500, 10000, 15000, 20000, 25000, 30000, 40000, 50000, 65000, 80000, 100000,
    ];
    i = 0;
    while i < 11 {
        t[10 + i] = mid[i];
        i += 1;
    }
    // Levels 21 to 36: 125k, +25k each level.
    let mut n = 21;
    while n <= 36 {
        t[n] = 125_000 + 25_000 * (n as u32 - 21);
        n += 1;
    }
    // 37 to 44: 550k, +50k each.
    while n <= 44 {
        t[n] = 550_000 + 50_000 * (n as u32 - 37);
        n += 1;
    }
    while n <= 50 {
        t[n] = 1_000_000;
        n += 1;
    }
    t
};

/// The number a skill shows the player. Every skill starts at Lv 1, so a level of 0 (no XP yet) reads as Lv 1. Every
/// other level reads as itself, so the XP thresholds, the tier gates and the perk values do not move.
pub const fn shown_level(level: u32) -> u32 {
    if level == 0 {
        1
    } else {
        level
    }
}

/// The level a total of skill XP reaches. Capped at `MAX_SKILL_LEVEL`.
pub fn level_for(xp: u64) -> u32 {
    let mut n = 0u32;
    while n < MAX_SKILL_LEVEL && xp_for(n + 1) <= xp {
        n += 1;
    }
    n
}

/// The highest skill level.
pub const MAX_SKILL_LEVEL: u32 = 100;

/// The one press clock. Every input asks it; it lets at most one press through per `COOLDOWN`.
///
/// Rules, each covered by a test:
/// - One clock for all buttons and inputs, so a click while standing on a plate, or two buttons at once,
///   cannot double up.
/// - The next press is allowed `COOLDOWN` after the last one, counted from when it happened. A stalled frame
///   never "catches up" with a burst: it gives one press, then waits a full cooldown.
/// - Time that goes backwards (a reset clock) is treated as no time passing, and the clock re-arms.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Presser {
    /// Game time of the last press attempt that took the slot, or None before the first.
    last: Option<f64>,
}

impl Presser {
    /// Whether a press would go through at `now`.
    pub fn ready(&self, now: f64) -> bool {
        match self.last {
            None => true,
            Some(t) => now < t || now - t >= COOLDOWN - 1e-9,
        }
    }

    /// One press attempt of button `def` at game time `now`, from any input. Call it as often as you like;
    /// only one attempt per cooldown changes anything.
    pub fn try_press(&mut self, now: f64, ledger: &mut Ledger, def: &ButtonDef) -> Outcome {
        if !now.is_finite() || !self.ready(now) {
            return Outcome::Cooling;
        }
        self.last = Some(now);
        ledger.apply(def)
    }
}

/// Every input that can press, gathered for one frame. The window fills this and calls `Inputs::press`
/// once per frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Inputs {
    /// A right-click went down on this button since the last frame (a click shorter than a frame counts).
    pub clicked: Option<usize>,
    /// The right button is held down, aimed at this button.
    pub held: Option<usize>,
    /// The player's feet are on this button's plate.
    pub standing: Option<usize>,
}

impl Inputs {
    /// The button this frame's inputs ask for. Standing wins, then a click, then a hold: they are all the
    /// same press, so the order only picks which button when two differ.
    pub fn target(&self) -> Option<usize> {
        self.standing.or(self.clicked).or(self.held)
    }

    /// Press the targeted button, if any, through the shared clock.
    pub fn press(&self, now: f64, presser: &mut Presser, ledger: &mut Ledger) -> Option<Outcome> {
        let i = self.target().filter(|&i| i < BASE.len())?;
        Some(presser.try_press(now, ledger, &BASE[i]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pressed(o: Option<Outcome>) -> bool {
        matches!(o, Some(Outcome::Pressed { .. }))
    }

    /// Run `frames` frames of `dt` seconds with the same inputs; count presses that went through.
    fn run(inputs: Inputs, dt: f64, frames: usize) -> u64 {
        let (mut p, mut l) = (Presser::default(), Ledger::default());
        let mut n = 0;
        for f in 0..frames {
            if pressed(inputs.press(f as f64 * dt, &mut p, &mut l)) {
                n += 1;
            }
        }
        n
    }

    #[test]
    fn every_skill_shows_at_least_lv_one() {
        assert_eq!(shown_level(0), 1);
        assert_eq!(shown_level(1), 1);
        assert_eq!(shown_level(7), 7);
        let l = Ledger::default();
        assert_eq!(l.shown_total_level(), 6);
        assert_eq!(l.total_level(), 0);
    }

    #[test]
    fn six_buttons_in_chain_order() {
        for (i, d) in BASE.iter().enumerate() {
            assert_eq!(d.skill, Skill::ALL[i]);
            assert_eq!(d.skill.stat(), Stat::ALL[i]);
            match d.skill.feeder() {
                None => assert_eq!((i, d.cost), (0, 0)),
                Some(f) => assert_eq!(f.index(), i - 1),
            }
        }
    }

    #[test]
    fn general_is_free_and_others_spend_the_feeder() {
        let mut l = Ledger::default();
        assert!(matches!(
            l.apply(&BASE[0]),
            Outcome::Pressed { spent: None, .. }
        ));
        assert_eq!(l.stat(Stat::Sapphire), 1);
        assert_eq!(
            l.apply(&BASE[1]),
            Outcome::TooPoor {
                skill: Skill::Farming,
                need: 5,
                have: 1,
                stat: Stat::Sapphire
            }
        );
        assert_eq!(l.stat(Stat::Sapphire), 1, "a refused press changes nothing");
        assert_eq!(l.presses[1], 0);
        for _ in 0..4 {
            l.apply(&BASE[0]);
        }
        assert!(matches!(
            l.apply(&BASE[1]),
            Outcome::Pressed {
                spent: Some((Stat::Sapphire, 5)),
                ..
            }
        ));
        assert_eq!((l.stat(Stat::Sapphire), l.stat(Stat::Grain)), (0, 1));
    }

    #[test]
    fn stats_and_attributes_are_separate_lists() {
        for a in Attribute::ALL {
            assert!(Stat::ALL.iter().all(|s| s.name() != a.name()));
        }
    }

    #[test]
    fn standing_at_60fps_gives_four_per_second() {
        // 10 s at 60 fps: presses at 0, 0.25, ... 9.75 → 40.
        assert_eq!(
            run(
                Inputs {
                    standing: Some(0),
                    ..Default::default()
                },
                1.0 / 60.0,
                600
            ),
            40
        );
    }

    #[test]
    fn holding_right_click_at_high_fps_gives_four_per_second() {
        assert_eq!(
            run(
                Inputs {
                    held: Some(0),
                    ..Default::default()
                },
                1.0 / 500.0,
                5000
            ),
            40
        );
    }

    #[test]
    fn spam_clicking_every_frame_gives_four_per_second() {
        assert_eq!(
            run(
                Inputs {
                    clicked: Some(0),
                    ..Default::default()
                },
                1.0 / 144.0,
                1440
            ),
            40
        );
    }

    #[test]
    fn every_input_at_once_still_gives_four_per_second() {
        let all = Inputs {
            clicked: Some(0),
            held: Some(0),
            standing: Some(0),
        };
        assert_eq!(run(all, 1.0 / 60.0, 600), 40);
    }

    #[test]
    fn two_buttons_at_once_share_the_clock() {
        // Standing on General while clicking Farming: still one press per cooldown in total.
        let mut l = Ledger {
            stats: [1000, 0, 0, 0, 0, 0],
            ..Default::default()
        };
        let mut p = Presser::default();
        let mut n = 0;
        for f in 0..600 {
            let t = f as f64 / 60.0;
            let a = Inputs {
                standing: Some(0),
                ..Default::default()
            };
            let b = Inputs {
                clicked: Some(1),
                ..Default::default()
            };
            n += pressed(a.press(t, &mut p, &mut l)) as u64;
            n += pressed(b.press(t, &mut p, &mut l)) as u64;
        }
        assert_eq!(n, 40);
    }

    #[test]
    fn a_long_frame_gives_one_press_not_a_burst() {
        let (mut p, mut l) = (Presser::default(), Ledger::default());
        let s = Inputs {
            standing: Some(0),
            ..Default::default()
        };
        assert!(pressed(s.press(0.0, &mut p, &mut l)));
        // A 3 second stall, then frames resume.
        assert!(pressed(s.press(3.0, &mut p, &mut l)));
        assert!(!pressed(s.press(3.0, &mut p, &mut l)));
        assert!(!pressed(s.press(3.2, &mut p, &mut l)));
        assert!(pressed(s.press(3.25, &mut p, &mut l)));
        assert_eq!(l.presses[0], 3);
    }

    #[test]
    fn low_fps_never_exceeds_the_rate() {
        // 7 fps: frames 0.142 s apart. A press every other frame at most (0.286 s), never two in 0.25 s.
        let (mut p, mut l) = (Presser::default(), Ledger::default());
        let s = Inputs {
            held: Some(0),
            ..Default::default()
        };
        let mut times = Vec::new();
        for f in 0..70 {
            let t = f as f64 / 7.0;
            if pressed(s.press(t, &mut p, &mut l)) {
                times.push(t);
            }
        }
        assert!(times.windows(2).all(|w| w[1] - w[0] >= COOLDOWN - 1e-9));
    }

    #[test]
    fn a_refused_press_takes_the_slot_too() {
        let (mut p, mut l) = (Presser::default(), Ledger::default());
        let s = Inputs {
            standing: Some(1),
            ..Default::default()
        };
        assert!(matches!(
            s.press(0.0, &mut p, &mut l),
            Some(Outcome::TooPoor { .. })
        ));
        assert_eq!(s.press(0.1, &mut p, &mut l), Some(Outcome::Cooling));
    }

    #[test]
    fn no_input_no_press_and_bad_time_is_ignored() {
        let (mut p, mut l) = (Presser::default(), Ledger::default());
        assert_eq!(Inputs::default().press(0.0, &mut p, &mut l), None);
        let s = Inputs {
            standing: Some(0),
            ..Default::default()
        };
        assert_eq!(s.press(f64::NAN, &mut p, &mut l), Some(Outcome::Cooling));
        assert_eq!(
            Inputs {
                standing: Some(9),
                ..Default::default()
            }
            .press(0.0, &mut p, &mut l),
            None
        );
    }

    #[test]
    fn a_clock_reset_rearms() {
        let (mut p, mut l) = (Presser::default(), Ledger::default());
        let s = Inputs {
            standing: Some(0),
            ..Default::default()
        };
        assert!(pressed(s.press(100.0, &mut p, &mut l)));
        assert!(pressed(s.press(0.0, &mut p, &mut l)));
        assert!(!pressed(s.press(0.1, &mut p, &mut l)));
    }

    #[test]
    fn tiers_scale_and_open_by_level() {
        assert_eq!(button(Skill::Farming, 1), Some(BASE[1]));
        let t2 = button(Skill::Farming, 2).unwrap();
        assert_eq!((t2.gain, t2.cost, t2.xp), (2, 10, 4));
        assert_eq!(
            button(Skill::General, 2).unwrap().cost,
            0,
            "General stays free"
        );
        assert_eq!(button(Skill::Mining, 9), None);
        let mut l = Ledger::default();
        assert!(l.tier_open(Skill::Mining, 1));
        assert!(!l.tier_open(Skill::Mining, 2));
        l.skill_xp[Skill::Mining.index()] = xp_for(3);
        assert!(l.tier_open(Skill::Mining, 2));
        assert!(!l.tier_open(Skill::Mining, 3));
        assert!(!l.tier_open(Skill::Mining, 9));
        for w in TIERS.windows(2) {
            assert!(w[1].opens_at > w[0].opens_at && w[1].gain_x > w[0].gain_x);
        }
    }

    #[test]
    fn skill_levels_climb() {
        let mut l = Ledger::default();
        assert_eq!(l.skill_level(Skill::General), 0);
        l.skill_xp[0] = 50;
        assert_eq!(l.skill_level(Skill::General), 1);
        l.skill_xp[0] = 174;
        assert_eq!(l.skill_level(Skill::General), 1);
        l.skill_xp[0] = 175;
        assert_eq!(l.skill_level(Skill::General), 2);
        l.skill_xp[0] = 200;
        assert_eq!(l.skill_progress(Skill::General), (2, 25, 200));
        l.skill_xp[0] = 0;
        assert_eq!(l.skill_progress(Skill::General), (1, 0, 175));
        l.skill_xp[0] = u64::MAX;
        assert_eq!(l.skill_level(Skill::General), MAX_SKILL_LEVEL);
    }

    #[test]
    fn level_table_matches_nates_numbers() {
        for (n, c) in [
            (1, 50u64),
            (4, 675),
            (10, 9_925),
            (20, 522_425),
            (28, 5_722_425),
            (44, 35_322_425),
            (50, 55_172_425),
        ] {
            assert_eq!(xp_for(n), c, "cumulative at {n}");
        }
        assert_eq!(SKILL_STEP_XP[21], 300_000);
        assert_eq!(SKILL_STEP_XP[43], 2_500_000);
        for (n, c) in [
            (1, 100u32),
            (9, 5000),
            (10, 7500),
            (20, 100_000),
            (21, 125_000),
            (36, 500_000),
            (37, 550_000),
            (44, 900_000),
            (45, 1_000_000),
            (50, 1_000_000),
        ] {
            assert_eq!(SKILL_LEVEL_COINS[n], c, "coins at {n}");
        }
        assert_eq!(xp_for(51), xp_for(50) + 4_000_000);
    }

    #[test]
    fn boost_table_steps_up_by_25_points() {
        assert_eq!(Skill::General.boost_per_point(), Some(100));
        assert_eq!(Skill::Farming.boost_per_point(), Some(125));
        assert_eq!(Skill::Foraging.boost_per_point(), Some(150));
        assert_eq!(Skill::Mining.boost_per_point(), Some(175));
        assert_eq!(Skill::Combat.boost_per_point(), Some(200));
        assert_eq!(Skill::Fishing.boost_per_point(), None);
        assert_eq!(Skill::General.booster(), Some(Skill::Farming));
        assert_eq!(Skill::Fishing.booster(), None);
    }

    #[test]
    fn grain_doubles_sapphire_gain_per_point() {
        let mut l = Ledger::default();
        assert_eq!(l.gain_now(&BASE[0]), 1, "no grain, base gain");
        l.stats[Stat::Grain.index()] = 1;
        assert_eq!(l.gain_now(&BASE[0]), 2, "+100% per Grain");
        l.stats[Stat::Grain.index()] = 3;
        assert_eq!(l.gain_now(&BASE[0]), 4, "+100% per point, additive");
    }

    #[test]
    fn knot_raises_grain_gain_by_125_percent_per_point() {
        let mut l = Ledger::default();
        l.stats[Stat::Knot.index()] = 2;
        // 1 * (100 + 125 * 2) / 100 = 3.5, rounded down.
        assert_eq!(l.gain_now(&BASE[1]), 3);
    }

    #[test]
    fn fishing_gain_is_never_boosted() {
        let mut l = Ledger::default();
        l.stats[Stat::Pearl.index()] = 1000;
        assert_eq!(l.gain_now(&BASE[5]), 1);
    }

    #[test]
    fn pearl_boosts_combat_and_the_press_reports_it() {
        let mut l = Ledger::default();
        l.stats[Stat::Pearl.index()] = 1;
        l.stats[Stat::Hardness.index()] = 5;
        assert_eq!(
            l.apply(&BASE[4]),
            Outcome::Pressed {
                skill: Skill::Combat,
                gained: 3,
                spent: Some((Stat::Hardness, 5)),
            }
        );
    }

    #[test]
    fn boost_never_changes_the_cost() {
        let mut l = Ledger::default();
        l.stats[Stat::Grain.index()] = 50;
        l.stats[Stat::Sapphire.index()] = 5;
        match l.apply(&BASE[1]) {
            Outcome::Pressed { spent, .. } => assert_eq!(spent, Some((Stat::Sapphire, 5))),
            other => panic!("expected a press, got {other:?}"),
        }
    }
}
