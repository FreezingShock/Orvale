//! Skill perks: the things a skill level lets you do (Nate, 21 Dec 2026). Each replaces a plain stat bonus with a change
//! in how you play. A perk is on once its skill reaches `level`; the app asks `has` where the thing happens, and the
//! Hearthbook's skill page reads `ALL` for what each level opens. Only perks that work are listed.
use crate::gameplay::profile::Profile;
use crate::hub::skills::{self, HubSkill};

/// One perk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Perk {
    SteadyGuard,
    CleavingFinisher,
    Parry,
    Shockwave,
    ReturnToSender,
    KeenEye,
    QuickRecast,
    LiveBait,
    GrappleLine,
    SunkenTreasure,
    WideSow,
    RichSpread,
    Replant,
    WideReap,
    DampSoil,
}

/// The Reap that Wide Reap adds: 10 is one more crop.
pub const WIDE_REAP: f32 = 10.0;
/// Seconds after the guard goes up in which a blow is parried.
pub const PARRY_WINDOW: f32 = 0.25;
/// Seconds the guard must have been down before a raise can parry, so tapping the button is no permanent parry.
pub const PARRY_REST: f32 = 0.5;
/// Seconds a parried attacker stands stunned.
pub const PARRY_STUN: f32 = 1.5;
/// Seconds a creature struck by the combo's finisher stands stunned.
pub const CLEAVE_STUN: f32 = 1.0;
/// Seconds a creature caught in the slam's shockwave stands stunned.
pub const SHOCK_STUN: f32 = 1.2;
/// Extra blocks the shockwave reaches past a plain slam.
pub const SHOCK_REACH: f32 = 2.0;
/// How much harder the shockwave throws than a plain slam.
pub const SHOCK_KNOCK: f32 = 1.8;
/// How much longer a bite lasts with Keen Eye.
pub const KEEN_WINDOW: f32 = 1.8;
/// Blocks round the flying bobber in which Grapple Line catches a creature or a dropped item.
pub const GRAPPLE_REACH: f32 = 1.2;
/// The share of a blow and its push a guard lets through, plain and with Steady Guard.
pub const GUARD_SHARE: f32 = 0.5;
pub const STEADY_SHARE: f32 = 0.25;

impl Perk {
    pub const ALL: [Perk; 15] = [
        Perk::SteadyGuard,
        Perk::CleavingFinisher,
        Perk::Parry,
        Perk::Shockwave,
        Perk::ReturnToSender,
        Perk::KeenEye,
        Perk::QuickRecast,
        Perk::LiveBait,
        Perk::GrappleLine,
        Perk::SunkenTreasure,
        Perk::WideSow,
        Perk::RichSpread,
        Perk::Replant,
        Perk::WideReap,
        Perk::DampSoil,
    ];

    pub const fn skill(self) -> HubSkill {
        match self {
            Perk::SteadyGuard
            | Perk::CleavingFinisher
            | Perk::Parry
            | Perk::Shockwave
            | Perk::ReturnToSender => HubSkill::Combat,
            Perk::KeenEye
            | Perk::QuickRecast
            | Perk::LiveBait
            | Perk::GrappleLine
            | Perk::SunkenTreasure => HubSkill::Fishing,
            Perk::WideSow | Perk::RichSpread | Perk::Replant | Perk::WideReap | Perk::DampSoil => {
                HubSkill::Farming
            }
        }
    }

    /// The skill level that opens it.
    pub const fn level(self) -> u32 {
        match self {
            Perk::SteadyGuard | Perk::KeenEye | Perk::Replant => 3,
            Perk::CleavingFinisher | Perk::QuickRecast | Perk::WideReap => 6,
            Perk::Parry | Perk::LiveBait | Perk::WideSow => 9,
            Perk::Shockwave | Perk::GrappleLine | Perk::DampSoil => 12,
            Perk::ReturnToSender | Perk::SunkenTreasure | Perk::RichSpread => 15,
        }
    }

    /// The name and what it does, as the skill page words it.
    pub const fn line(self) -> &'static str {
        match self {
            Perk::SteadyGuard => {
                "Steady Guard: a raised guard takes three quarters of a blow and all its push"
            }
            Perk::CleavingFinisher => {
                "Cleaving Finisher: the third strike hits all in front and stuns them"
            }
            Perk::Replant => {
                "Replant: a ripe crop you harvest is sown again from a seed in your bag"
            }
            Perk::WideReap => "Wide Reap: +10 Reap, one more ripe crop with each harvest",
            Perk::DampSoil => "Damp Soil: ground you till stays wet with no water near",
            Perk::Parry => "Parry: guard just before a blow to take nothing and stun the attacker",
            Perk::Shockwave => "Shockwave: your air slam reaches farther, throws and stuns",
            Perk::ReturnToSender => "Return to Sender: a parried arrow flies back at the archer",
            Perk::KeenEye => "Keen Eye: a bite is called out and lasts longer",
            Perk::QuickRecast => "Quick Recast: landing a fish casts again to the same spot",
            Perk::LiveBait => "Live Bait: cast crouched to spend a common fish on rarer ones",
            Perk::GrappleLine => {
                "Grapple Line: the flying bobber yanks creatures and dropped items to you"
            }
            Perk::SunkenTreasure => "Sunken Treasure: some catches bring up something extra",
            Perk::WideSow => "Wide Sow: till and plant three in a row",
            Perk::RichSpread => {
                "Rich Spread: fertilizer feeds the crops all round the one you use it on"
            }
        }
    }
}

/// What a guard makes of a hostile's blow: the rule, apart from who is drawing it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Guarded {
    /// Turned aside whole.
    Parried,
    /// These shares of the damage and the push get through.
    Taken { damage: f32, push: f32 },
}

/// `guarding` is a sword guard held up; `fresh` is one raised within `PARRY_WINDOW` after `PARRY_REST` down.
pub fn guarded(p: &Profile, guarding: bool, fresh: bool) -> Guarded {
    let taken = |damage, push| Guarded::Taken { damage, push };
    if !guarding {
        taken(1.0, 1.0)
    } else if fresh && has(p, Perk::Parry) {
        Guarded::Parried
    } else if has(p, Perk::SteadyGuard) {
        taken(STEADY_SHARE, 0.0)
    } else {
        taken(GUARD_SHARE, GUARD_SHARE)
    }
}

/// The two cells beside the aimed one that Wide Sow also works, as `[x, z]` steps across the way the player faces.
pub fn sow_steps(dir: [f32; 3]) -> [[i32; 2]; 2] {
    if dir[0].abs() > dir[2].abs() {
        [[0, -1], [0, 1]]
    } else {
        [[-1, 0], [1, 0]]
    }
}

/// The eight cells round a crop that Rich Spread also feeds.
pub const SPREAD_STEPS: [[i32; 2]; 8] = [
    [-1, -1],
    [0, -1],
    [1, -1],
    [-1, 0],
    [1, 0],
    [-1, 1],
    [0, 1],
    [1, 1],
];

/// Whether the player's skill has reached the perk.
pub fn has(p: &Profile, perk: Perk) -> bool {
    skills::level(p, perk.skill()) >= perk.level()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::buttons::{self, Skill};

    #[test]
    fn a_perk_opens_at_its_level_and_not_before() {
        let mut p = Profile::new();
        for perk in Perk::ALL {
            assert!(!has(&p, perk), "{perk:?} open at level 1");
        }
        p.buttons.skill_xp[Skill::Combat.index()] = buttons::xp_for(9);
        assert!(has(&p, Perk::SteadyGuard) && has(&p, Perk::Parry));
        assert!(!has(&p, Perk::Shockwave));
    }

    #[test]
    fn the_guard_grows_with_combat() {
        let mut p = Profile::new();
        let half = Guarded::Taken {
            damage: 0.5,
            push: 0.5,
        };
        assert_eq!(guarded(&p, true, true), half);
        p.buttons.skill_xp[Skill::Combat.index()] = buttons::xp_for(9);
        assert_eq!(guarded(&p, true, true), Guarded::Parried);
        let steady = Guarded::Taken {
            damage: 0.25,
            push: 0.0,
        };
        assert_eq!(guarded(&p, true, false), steady);
        let open = Guarded::Taken {
            damage: 1.0,
            push: 1.0,
        };
        assert_eq!(guarded(&p, false, false), open);
    }

    #[test]
    fn wide_reap_adds_a_crop_of_reap() {
        let mut p = Profile::new();
        let reap = |p: &Profile| crate::stats::totals(p).get(crate::stats::Stat::Reap);
        let before = reap(&p);
        p.buttons.skill_xp[Skill::Farming.index()] = buttons::xp_for(6);
        assert_eq!(reap(&p) - before, WIDE_REAP);
    }

    #[test]
    fn wide_sow_works_across_the_facing() {
        assert_eq!(sow_steps([0.9, 0.0, 0.1]), [[0, -1], [0, 1]]);
        assert_eq!(sow_steps([0.1, 0.0, -0.9]), [[-1, 0], [1, 0]]);
    }

    #[test]
    fn the_skill_page_shows_each_perk_at_its_level() {
        let p = Profile::new();
        for perk in Perk::ALL {
            let track = skills::track(&p, perk.skill());
            assert_eq!(
                track[perk.level() as usize - 1].milestone,
                Some(perk.line())
            );
        }
    }
}
