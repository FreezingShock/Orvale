//! How a hit feels, and how long a fight takes. Pure numbers, no drawing: the app asks here for the hit-stop after a
//! blow and the push a creature takes, behind the `combat_feel` setting (off keeps the old flat 0.025 s stop and the
//! flat push). The time-to-kill table is the measuring stick for balance (`docs/game/COMBAT_NUMBERS.md`).

use crate::creatures::Kind;

/// The old flat hit-stop of a melee blow, seconds.
pub const FLAT_STOP: f32 = 0.025;
/// Hit-stop of a plain blow, a crit's extra, a kill's extra, and the most any blow holds the swing.
pub const STOP_PLAIN: f32 = 0.03;
pub const STOP_CRIT: f32 = 0.03;
pub const STOP_KILL: f32 = 0.04;
pub const STOP_MAX: f32 = 0.09;
/// Hit-stop of an air slam that landed on bare ground (the old value was 0.05 whatever it hit), and when it hit.
pub const STOP_SLAM_EMPTY: f32 = 0.03;
pub const STOP_SLAM_HIT: f32 = 0.08;

/// Seconds the swing freezes after a melee blow that `crit`ed and/or `killed`.
pub fn melee_stop(on: bool, crit: bool, killed: bool) -> f32 {
    if !on {
        return FLAT_STOP;
    }
    let mut s = STOP_PLAIN;
    if crit {
        s += STOP_CRIT;
    }
    if killed {
        s += STOP_KILL;
    }
    s.min(STOP_MAX)
}

/// How far a kind is pushed compared with the flat push: light things fly, heavy things plant their feet.
pub fn weight(kind: Kind) -> f32 {
    match kind {
        Kind::Hare => 1.25,
        Kind::Fox => 1.1,
        Kind::Chicken => 1.3,
        Kind::Pig => 0.8,
        Kind::Sheep => 1.0,
        Kind::Skeleton => 0.9,
        Kind::Deer => 0.85,
        Kind::Zombie => 0.75,
    }
}

/// The push (blocks per second) a blow of `amount` gives a creature of `kind` whose full health is `max_health`,
/// from the flat `flat` push. A blow that takes a big share of its health shoves harder (0.85x to 1.35x); a scratch
/// shoves less. Off returns `flat` unchanged.
pub fn knock(on: bool, flat: f32, kind: Kind, amount: f32, max_health: f32) -> f32 {
    if !on {
        return flat;
    }
    let share = (amount / max_health.max(1.0)).clamp(0.0, 1.0);
    flat * weight(kind) * (0.85 + 0.5 * share)
}

/// Blows to kill a creature of `health` with hits of `damage` (at least one).
pub fn hits_to_kill(health: f32, damage: f32) -> u32 {
    (health / damage.max(0.01)).ceil().max(1.0) as u32
}

/// Seconds to kill with a repeating blow: the first lands at once, each later one a `gap` after the one before.
/// A melee fighter's gap is about 0.3 s (the 0.25 s input cap plus the swing's own wind-up); a bow's gap is its draw
/// plus `bow::RECOVER`.
pub fn time_to_kill(health: f32, damage: f32, gap: f32) -> f32 {
    (hits_to_kill(health, damage) - 1) as f32 * gap
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn off_is_the_old_flat_feel() {
        assert_eq!(melee_stop(false, true, true), FLAT_STOP);
        assert_eq!(knock(false, 5.0, Kind::Zombie, 30.0, 60.0), 5.0);
    }

    #[test]
    fn crits_and_kills_hold_longer_but_never_past_the_cap() {
        let plain = melee_stop(true, false, false);
        let crit = melee_stop(true, true, false);
        let kill = melee_stop(true, true, true);
        assert!(plain < crit && crit < kill && kill <= STOP_MAX);
        assert!(kill < 0.1, "a stop over a tenth of a second reads as lag");
    }

    #[test]
    fn light_things_fly_and_heavy_things_do_not() {
        let hare = knock(true, 5.0, Kind::Hare, 5.0, 8.0);
        let zombie = knock(true, 5.0, Kind::Zombie, 5.0, 60.0);
        assert!(hare > 5.0 && zombie < 5.0);
        // The same blow shoves a creature harder when it is a bigger share of its health.
        assert!(knock(true, 5.0, Kind::Deer, 30.0, 40.0) > knock(true, 5.0, Kind::Deer, 3.0, 40.0));
    }

    /// Prints the table `docs/game/COMBAT_NUMBERS.md` quotes: `cargo test -p orvale_core ttk_table -- --nocapture`.
    #[test]
    fn ttk_table() {
        use crate::creatures::damage::{formula, BASE};
        let kinds = Kind::ALL;
        let mut rows = vec![("hand".to_string(), BASE)];
        for tier in 1..=8 {
            rows.push((
                format!("sword T{tier}"),
                formula(1.0 + 3.0 * tier as f32, 0.0, None),
            ));
        }
        for (name, dmg) in &rows {
            let cells: Vec<String> = kinds
                .iter()
                .map(|k| {
                    let h = k.def().health;
                    format!(
                        "{} {}h {:.1}s",
                        k.def().name,
                        hits_to_kill(h, *dmg),
                        time_to_kill(h, *dmg, 0.3)
                    )
                })
                .collect();
            println!("{name} ({dmg}): {}", cells.join(" | "));
        }
        // Tier 1 never one-shots anything but a hare; tier 8 still needs two blows on the 60 health zombie.
        assert_eq!(hits_to_kill(60.0, 30.0), 2);
        assert_eq!(hits_to_kill(8.0, 9.0), 1);
        assert!(hits_to_kill(20.0, 9.0) > 1);
    }
}
