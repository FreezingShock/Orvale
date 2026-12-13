//! Player XP: one pool of experience, apart from the seven skills, that the player earns from nearly everything
//! (ores, kills, smelting, breeding, fishing, and a lump on every skill level-up) and spends at the enchanting
//! table. Levels follow a Minecraft-like curve: early levels come quickly, each later one costs more, and level 30
//! takes 1,395 XP in all. XP is a whole number, so it never drifts.
//!
//! XP reaches the player as orbs (`split`): the world drops a few orbs worth the total, which drift to the player
//! and add their value on touch.

/// The player's XP: the total held, from which the level and the bar's fill follow.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlayerXp {
    pub total: u64,
}

/// XP it takes to go from `level` to `level + 1`.
pub fn step(level: u32) -> u64 {
    let l = u64::from(level);
    if level < 16 {
        2 * l + 7
    } else if level < 31 {
        5 * l - 38
    } else {
        9 * l - 158
    }
}

/// Total XP at the start of `level` (level 0 starts at 0).
pub fn total_for(level: u32) -> u64 {
    let l = u64::from(level);
    if level <= 16 {
        l * l + 6 * l
    } else if level <= 31 {
        (5 * l * l + 720 - 81 * l) / 2
    } else {
        (9 * l * l + 4440 - 325 * l) / 2
    }
}

/// The highest level the curve tracks; XP above it still counts, the level stops.
pub const MAX_LEVEL: u32 = 1000;

impl PlayerXp {
    /// The level the total reaches.
    pub fn level(&self) -> u32 {
        // Binary search over the closed-form totals.
        let (mut lo, mut hi) = (0u32, MAX_LEVEL);
        while lo < hi {
            let mid = (lo + hi).div_ceil(2);
            if total_for(mid) <= self.total {
                lo = mid;
            } else {
                hi = mid - 1;
            }
        }
        lo
    }

    /// The level, XP into it, and XP the next level needs.
    pub fn progress(&self) -> (u32, u64, u64) {
        let l = self.level();
        (l, self.total - total_for(l), step(l))
    }

    /// How full the bar is, 0 to 1.
    pub fn fill(&self) -> f32 {
        let (_, into, need) = self.progress();
        (into as f64 / need.max(1) as f64) as f32
    }

    /// Adds XP. Returns how many levels it went up (0 for none).
    pub fn gain(&mut self, xp: u64) -> u32 {
        let before = self.level();
        self.total = self.total.saturating_add(xp);
        self.level() - before
    }

    /// Takes `levels` whole levels, keeping the same share of the bar where it can (as the table does in
    /// Minecraft-likes: you lose levels, not the progress into the next). False, and nothing taken, when there are
    /// not that many.
    pub fn spend_levels(&mut self, levels: u32) -> bool {
        let (l, into, _) = self.progress();
        if levels > l {
            return false;
        }
        let to = l - levels;
        self.total = total_for(to) + into.min(step(to).saturating_sub(1));
        true
    }
}

/// Where XP comes from. Each kind has a base amount; callers may scale it (a tougher mob, a rarer ore).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// Breaking an ore block; `tier` is the ore's tier from 1 (coal) up.
    Ore { tier: u32 },
    /// Killing a creature; `health` is its full health.
    Kill { health: u32 },
    /// Taking one smelted item out of a furnace.
    Smelt,
    /// Breeding two animals.
    Breed,
    /// Landing a catch.
    Fish,
    /// One of the seven skills reached `level`.
    SkillLevel { level: u32 },
}

/// The XP a source gives.
pub fn amount(source: Source) -> u64 {
    match source {
        Source::Ore { tier } => u64::from(tier.clamp(1, 8)) * 2 - 1,
        Source::Kill { health } => (u64::from(health) / 4).clamp(1, 60),
        Source::Smelt => 1,
        Source::Breed => 4,
        Source::Fish => 3,
        Source::SkillLevel { level } => 5 + 3 * u64::from(level.min(60)),
    }
}

/// The XP an ore block gives when broken, by its block name; None for anything that is not an ore.
pub fn ore_xp(block: &str) -> Option<u64> {
    let tier = match block {
        "coal_ore" => 1,
        "iron_ore" => 2,
        "lapis_ore" | "redspark_ore" => 3,
        "gold_ore" => 4,
        "emerald_ore" => 5,
        "diamond_ore" => 6,
        _ => return None,
    };
    Some(amount(Source::Ore { tier }))
}

/// The orb sizes the world drops for `xp`: bigger orbs first, at most `max` orbs, summing to exactly `xp`. Sizes
/// follow 1, 3, 7, 17, 37, 73, 149 so a big drop is a few big orbs and a small one a few small ones.
pub fn split(xp: u64, max: usize) -> Vec<u64> {
    const SIZES: [u64; 7] = [149, 73, 37, 17, 7, 3, 1];
    let mut out = Vec::new();
    let mut left = xp;
    while left > 0 {
        let s = *SIZES.iter().find(|&&s| s <= left).unwrap_or(&1);
        if out.len() + 1 >= max {
            out.push(left);
            break;
        }
        out.push(s);
        left -= s;
    }
    out
}

/// The XP levels the enchanting table takes for writing `level` of an enchant of `kind`: two per level for a normal
/// enchant, three for a Pact and four for a Gilded, so a high level costs more than a low one.
pub fn enchant_levels(kind: super::enchant::Kind, level: u8) -> u32 {
    let per = match kind {
        super::enchant::Kind::Normal => 2,
        super::enchant::Kind::Pact => 3,
        super::enchant::Kind::Gilded => 4,
    };
    per * u32::from(level)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn totals_match_the_steps() {
        let mut sum = 0;
        for l in 0..80 {
            assert_eq!(total_for(l), sum, "level {l}");
            sum += step(l);
        }
        assert_eq!(total_for(30), 1395);
    }

    #[test]
    fn level_and_progress() {
        let mut x = PlayerXp::default();
        assert_eq!(x.level(), 0);
        assert_eq!(x.gain(7), 1);
        assert_eq!(x.progress(), (1, 0, 9));
        x.total = total_for(30) + 10;
        assert_eq!(x.level(), 30);
        assert!((x.fill() - 10.0 / step(30) as f32).abs() < 1e-6);
    }

    #[test]
    fn spending_keeps_progress_and_refuses_too_many() {
        let mut x = PlayerXp {
            total: total_for(10) + 5,
        };
        assert!(!x.spend_levels(11));
        assert_eq!(x.total, total_for(10) + 5);
        assert!(x.spend_levels(4));
        assert_eq!(x.progress(), (6, 5, step(6)));
        assert!(x.spend_levels(6));
        assert_eq!(x.level(), 0);
    }

    #[test]
    fn split_sums_and_caps() {
        for xp in [0u64, 1, 2, 9, 40, 333, 5000] {
            let s = split(xp, 8);
            assert_eq!(s.iter().sum::<u64>(), xp);
            assert!(s.len() <= 8);
        }
        assert_eq!(split(10, 8), vec![7, 3]);
    }

    #[test]
    fn sources_give_something() {
        for s in [
            Source::Ore { tier: 1 },
            Source::Kill { health: 20 },
            Source::Smelt,
            Source::Breed,
            Source::Fish,
            Source::SkillLevel { level: 1 },
        ] {
            assert!(amount(s) > 0);
        }
    }
}
