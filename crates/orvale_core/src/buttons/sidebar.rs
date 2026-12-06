//! What the button tooltip and the stats sidebar say, as plain data from the ledger. The window only draws it,
//! so every number on screen is tested here.

use super::perks::Perk;
use super::{ButtonDef, Ledger, Skill, Stat, BASE, COOLDOWN, TIERS};

/// One perk line: name, value now (percent), percent per level, and whether it acts in play yet.
#[derive(Clone, Debug, PartialEq)]
pub struct PerkLine {
    pub name: &'static str,
    pub value: f32,
    pub per_level: f32,
    pub live: bool,
}

/// A tier badge: its number, whether it is open, and the skill level that opens it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Badge {
    pub tier: u8,
    pub open: bool,
    pub opens_at: u32,
}

/// Everything a button's tooltip shows.
#[derive(Clone, Debug, PartialEq)]
pub struct Tip {
    pub skill: Skill,
    /// "Foraging Shrine".
    pub title: String,
    /// Built tier, as a roman numeral.
    pub tier: &'static str,
    /// What the next press gains, boost included.
    pub gain: u64,
    pub gains: Stat,
    /// The chain boost on this button, None for Fishing.
    pub boost: Option<BoostLine>,
    /// The cost and what is paid, None for General.
    pub cost: Option<(u64, Stat)>,
    /// How many of the paid stat the player has.
    pub have: u64,
    /// Presses the player can pay for now; None when the button is free.
    pub affordable: Option<u64>,
    /// How many more of the paid stat one press needs, 0 when it can be paid.
    pub short: u64,
    pub level: u32,
    pub xp_into: u64,
    pub xp_need: u64,
    pub perks: Vec<PerkLine>,
}

/// The chain boost on one button: which stat feeds it, its percent per point, and what the player's points add now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoostLine {
    /// The stat one step up the line, e.g. Grain for Sapphire.
    pub from: Stat,
    /// Percent gain per point of `from`.
    pub per_point: u64,
    /// Points of `from` the player owns.
    pub points: u64,
}

/// Roman numerals for tiers 1 to 4.
pub const fn roman(tier: u8) -> &'static str {
    match tier {
        1 => "I",
        2 => "II",
        3 => "III",
        4 => "IV",
        _ => "?",
    }
}

/// Presses `ledger` can pay for on `def`, None when the button costs nothing.
pub fn affordable(ledger: &Ledger, def: &ButtonDef) -> Option<u64> {
    let feeder = def.skill.feeder()?;
    if def.cost == 0 {
        return None;
    }
    Some(ledger.stat(feeder.stat()) / def.cost)
}

/// The perk lines a skill gives.
pub fn perk_lines(ledger: &Ledger, skill: Skill) -> Vec<PerkLine> {
    Perk::of(skill)
        .map(|p| PerkLine {
            name: p.name(),
            value: ledger.perk(p),
            per_level: p.per_level(),
            live: p.live(),
        })
        .collect()
}

/// The tooltip for the built (tier 1) button of `skill`.
pub fn tip(ledger: &Ledger, skill: Skill) -> Tip {
    let def = BASE[skill.index()];
    let cost = skill
        .feeder()
        .filter(|_| def.cost > 0)
        .map(|f| (def.cost, f.stat()));
    let have = cost.map_or(0, |(_, s)| ledger.stat(s));
    let short = cost.map_or(0, |(c, _)| c.saturating_sub(have));
    let (level, xp_into, xp_need) = ledger.skill_progress(skill);
    Tip {
        skill,
        title: format!("{} Shrine", skill.name()),
        tier: roman(1),
        gain: ledger.gain_now(&def),
        gains: skill.stat(),
        boost: skill
            .booster()
            .zip(skill.boost_per_point())
            .map(|(b, per)| BoostLine {
                from: b.stat(),
                per_point: per,
                points: ledger.stat(b.stat()),
            }),
        cost,
        have,
        affordable: affordable(ledger, &def),
        short,
        level,
        xp_into,
        xp_need,
        perks: perk_lines(ledger, skill),
    }
}

/// The tier badges for a skill.
pub fn badges(ledger: &Ledger, skill: Skill) -> [Badge; 4] {
    std::array::from_fn(|i| Badge {
        tier: TIERS[i].tier,
        open: ledger.tier_open(skill, TIERS[i].tier),
        opens_at: TIERS[i].opens_at,
    })
}

/// Seconds to spend everything a button can pay for at the press cap, None when free.
pub fn drain_seconds(ledger: &Ledger, skill: Skill) -> Option<f64> {
    affordable(ledger, &BASE[skill.index()]).map(|n| n as f64 * COOLDOWN)
}

/// Presses per second over the last `window` seconds, in `bins` buckets, oldest first. `presses` holds press
/// times on the press clock; `now` is the clock now.
pub fn rate(presses: &[f64], now: f64, window: f64, bins: usize) -> Vec<f32> {
    let bins = bins.max(1);
    let w = window / bins as f64;
    let mut v = vec![0.0f32; bins];
    for &p in presses {
        let age = now - p;
        if (0.0..window).contains(&age) {
            let b = bins - 1 - ((age / w) as usize).min(bins - 1);
            v[b] += 1.0 / w as f32;
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ledger() -> Ledger {
        Ledger {
            stats: [37, 12, 4, 2, 1, 0],
            skill_xp: [140, 60, 20, 8, 5, 0],
            presses: [0; 6],
        }
    }

    #[test]
    fn the_tip_matches_the_ledger() {
        let l = ledger();
        let t = tip(&l, Skill::Foraging);
        assert_eq!(t.title, "Foraging Shrine");
        assert_eq!(t.gains, Stat::Knot);
        assert_eq!(t.cost, Some((5, Stat::Grain)));
        assert_eq!(t.have, 12);
        assert_eq!(t.affordable, Some(2));
        assert_eq!(t.short, 0);
        let (lv, into, need) = l.skill_progress(Skill::Foraging);
        assert_eq!((t.level, t.xp_into, t.xp_need), (lv, into, need));
        assert_eq!(t.perks.len(), 2, "Foraging Speed and Double Log");
    }

    #[test]
    fn a_short_tip_says_how_many_more() {
        let t = tip(&ledger(), Skill::Fishing);
        assert_eq!(t.cost, Some((5, Stat::Ruby)));
        assert_eq!((t.have, t.short, t.affordable), (1, 4, Some(0)));
    }

    #[test]
    fn general_is_free() {
        let t = tip(&ledger(), Skill::General);
        assert_eq!((t.cost, t.affordable, t.short), (None, None, 0));
        assert_eq!(drain_seconds(&ledger(), Skill::General), None);
        assert_eq!(
            drain_seconds(&ledger(), Skill::Farming),
            Some(7.0 * COOLDOWN)
        );
    }

    #[test]
    fn tier_badges_open_with_level() {
        let mut l = ledger();
        assert_eq!(
            badges(&l, Skill::Mining).map(|b| b.open),
            [true, false, false, false]
        );
        l.skill_xp[Skill::Mining.index()] = super::super::xp_for(8);
        assert_eq!(
            badges(&l, Skill::Mining).map(|b| b.open),
            [true, true, true, false]
        );
        assert_eq!(roman(3), "III");
    }

    #[test]
    fn the_rate_counts_recent_presses() {
        let presses: Vec<f64> = (0..8).map(|k| 10.0 + k as f64 * 0.25).collect();
        let r = rate(&presses, 12.0, 10.0, 10);
        assert_eq!(r.len(), 10);
        assert!(
            (r.iter().sum::<f32>() - 8.0).abs() < 1e-4,
            "each press counts once per second-wide bin"
        );
        assert!(r[9] > 0.0 && r[0] == 0.0, "recent on the right");
        assert!(rate(&presses, 40.0, 10.0, 10).iter().all(|&x| x == 0.0));
    }

    #[test]
    fn the_tip_shows_the_boost_and_the_boosted_gain() {
        let mut l = ledger();
        l.stats[Stat::Hardness.index()] = 2;
        let t = tip(&l, Skill::Foraging);
        assert_eq!(t.gain, 4, "1 * (100 + 150 * 2) / 100");
        assert_eq!(
            t.boost,
            Some(BoostLine {
                from: Stat::Hardness,
                per_point: 150,
                points: 2
            })
        );
        assert_eq!(tip(&l, Skill::Fishing).boost, None);
    }
}
