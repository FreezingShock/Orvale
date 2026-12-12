//! Pickup feel: the chain that makes grabbing several items in a row climb in pitch, the pop of sparks where an
//! item arrives, the hotbar slot that bumps, and the glint that crosses a resting item now and then.
//! The drop's own motion (hover, bob, flight) stays in `hud/mod.rs`.
use super::Hud;
use glam::Vec3;
use orvale_core::gameplay::slots::Slot;

/// A pickup within this many seconds of the last one continues the chain.
pub const CHAIN_WINDOW: f32 = 0.9;
/// Each resting item glints once every this many seconds (shifted by its phase so a row does not flash together).
const GLINT_EVERY: f32 = 3.4;
/// Glints are only thrown for drops this close, in blocks.
const GLINT_RANGE: f32 = 14.0;
/// Resting height of the glint above the ground, matching the drop's hover.
const GLINT_LIFT: f32 = 0.62;

/// The run of pickups: how many in a row, and when the last one was.
#[derive(Clone, Copy, Debug)]
pub struct Chain {
    last: f32,
    step: u8,
}

impl Default for Chain {
    fn default() -> Chain {
        Chain {
            last: f32::NEG_INFINITY,
            step: 0,
        }
    }
}

impl Chain {
    /// Registers a pickup at `now` and returns its step: 0 for the first of a run, then 1, 2, ... while each comes
    /// within `CHAIN_WINDOW` of the one before.
    pub fn next(&mut self, now: f32) -> u8 {
        if now - self.last <= CHAIN_WINDOW {
            self.step = self
                .step
                .saturating_add(1)
                .min(orvale_core::pickup_fx::CHAIN_MAX);
        } else {
            self.step = 0;
        }
        self.last = now;
        self.step
    }
}

/// The sound for a pickup at chain `step`: the base chime, then up to three steps higher.
pub fn cue(step: u8) -> orvale_core::sound::Event {
    match step {
        0 => orvale_core::sound::Event::ItemPickup,
        s => orvale_core::sound::Event::ItemPickupRise(s.min(3)),
    }
}

impl Hud {
    /// Called for a drop just taken into the bag: plays the chime for its place in the chain, queues the sparks at the
    /// player's centre in the item's colour `rgb`, and bumps each hotbar key in `changed` (the keys that gained).
    pub(super) fn picked_up(&mut self, rgb: [u8; 3], changed: &[usize], centre: Vec3, now: f32) {
        let step = self.chain.next(now);
        self.cues.push(cue(step));
        self.pickup_bursts.push((centre.to_array(), rgb, step));
        for &i in changed {
            self.pops.retain(|(s, _)| *s != Slot::Hotbar(i));
            self.pops.push((Slot::Hotbar(i), 0.0));
        }
    }

    /// Throws a glint on each resting drop near `eye` as its glint time comes round. Time between `self.glint_seen`
    /// and `now` is covered, so no frame rate skips one. Thrown, flying and merging drops do not glint.
    pub fn glints(&mut self, pool: &mut terrane_core::particles::Pool, now: f32, eye: Vec3) {
        let from = self.glint_seen;
        self.glint_seen = now;
        if !from.is_finite() || now - from > 1.0 {
            return;
        }
        for d in &self.drops {
            if d.toss.is_some() || d.flight.is_some() || d.ghost.is_some() || now - d.born < 1.0 {
                continue;
            }
            if (d.ground - eye).length_squared() > GLINT_RANGE * GLINT_RANGE {
                continue;
            }
            let at = |t: f32| ((t + d.phase * GLINT_EVERY) / GLINT_EVERY).floor();
            if at(now) > at(from) {
                let hover =
                    super::HOVER + 0.05 * (now * 2.4 + d.phase).sin() + (GLINT_LIFT - super::HOVER);
                let spot =
                    d.ground + Vec3::new(0.1 * d.phase.cos(), hover + 0.12, 0.1 * d.phase.sin());
                orvale_core::pickup_fx::glint(pool, spot.to_array());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quick_run_climbs_and_a_pause_starts_over() {
        let mut c = Chain::default();
        assert_eq!(c.next(10.0), 0);
        assert_eq!(c.next(10.4), 1);
        assert_eq!(c.next(10.9), 2);
        assert_eq!(c.next(12.5), 0);
    }

    #[test]
    fn the_chime_stops_climbing_at_the_third_step() {
        use orvale_core::sound::Event::*;
        assert_eq!(cue(0), ItemPickup);
        assert_eq!(cue(2), ItemPickupRise(2));
        assert_eq!(cue(6), ItemPickupRise(3));
    }
}
