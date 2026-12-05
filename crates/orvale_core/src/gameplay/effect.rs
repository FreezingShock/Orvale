//! Effects: the one place where a stat, a gear piece or an accessory changes the game. Each stat and item
//! lists its effects as data. `Modifiers` gathers the numeric ones for the pipeline.

use super::action::Action;

/// What a numeric effect changes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Target {
    /// Press power for an action. Fractions add: 0.10 is +10%.
    Power(Action),
    /// Presses per second for an action. Fractions add: 0.15 is +15%.
    Speed(Action),
    /// Chance that a Good press becomes Perfect.
    PerfectChance,
    /// Yield on a Perfect press, on top of its double. Fractions add.
    PerfectYield,
    /// XP for every stat. Fractions add.
    XpAll,
}

/// One effect. Stats carry scaling effects; gear carries flat, level and hook effects.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Effect {
    /// Adds `per_level` for each level of the owning stat, up to `cap` when there is one.
    ScalePerLevel {
        target: Target,
        per_level: f32,
        cap: Option<f32>,
    },
    /// Adds a fixed amount. A prefix's roll is one of these.
    Flat { target: Target, amount: f32 },
    /// Gear adds levels to a stat. The stat's own effects then scale with the higher level.
    StatLevels { stat: &'static str, levels: u32 },
    /// Hook for accessories: every `n`th press of `action` also drops one `drop` material.
    EveryNthPress {
        action: Action,
        n: u32,
        drop: &'static str,
    },
}

/// The numeric effects added up for one profile. Fractions add within a target, and the pipeline
/// multiplies the result by the base value.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Modifiers {
    pub power: [f32; 6],
    pub speed: [f32; 6],
    pub perfect_chance: f32,
    pub perfect_yield: f32,
    pub xp_all: f32,
}

impl Modifiers {
    /// Applies one effect. `level` is the level of the owning stat; gear passes 0 because its effects are flat.
    pub fn apply(&mut self, effect: Effect, level: u32) {
        match effect {
            Effect::ScalePerLevel {
                target,
                per_level,
                cap,
            } => {
                let raw = per_level * level as f32;
                self.add(target, cap.map_or(raw, |c| raw.min(c)));
            }
            Effect::Flat { target, amount } => self.add(target, amount),
            // Gear levels and press hooks are read by the pipeline and the profile, not summed here.
            Effect::StatLevels { .. } | Effect::EveryNthPress { .. } => {}
        }
    }

    fn add(&mut self, target: Target, amount: f32) {
        match target {
            Target::Power(action) => self.power[action.index()] += amount,
            Target::Speed(action) => self.speed[action.index()] += amount,
            Target::PerfectChance => self.perfect_chance += amount,
            Target::PerfectYield => self.perfect_yield += amount,
            Target::XpAll => self.xp_all += amount,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scaling_effect_grows_with_level() {
        let grain = Effect::ScalePerLevel {
            target: Target::Power(Action::Chop),
            per_level: 0.01,
            cap: None,
        };
        let mut mods = Modifiers::default();
        mods.apply(grain, 10);
        assert!((mods.power[Action::Chop.index()] - 0.10).abs() < 1e-6);
    }

    #[test]
    fn cap_limits_a_scaling_effect() {
        let sapphire = Effect::ScalePerLevel {
            target: Target::XpAll,
            per_level: 0.005,
            cap: Some(0.25),
        };
        let mut mods = Modifiers::default();
        mods.apply(sapphire, 99);
        assert!((mods.xp_all - 0.25).abs() < 1e-6);
    }

    #[test]
    fn flat_effects_ignore_level_and_add_up() {
        let speed = Effect::Flat {
            target: Target::Speed(Action::Chop),
            amount: 0.15,
        };
        let mut mods = Modifiers::default();
        mods.apply(speed, 0);
        mods.apply(speed, 50);
        assert!((mods.speed[Action::Chop.index()] - 0.30).abs() < 1e-6);
    }

    #[test]
    fn level_and_hook_effects_change_no_numbers() {
        let mut mods = Modifiers::default();
        mods.apply(
            Effect::StatLevels {
                stat: "padding",
                levels: 2,
            },
            0,
        );
        mods.apply(
            Effect::EveryNthPress {
                action: Action::Chop,
                n: 10,
                drop: "orvale:sapling",
            },
            0,
        );
        assert_eq!(mods, Modifiers::default());
    }
}
