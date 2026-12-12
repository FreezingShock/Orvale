//! A sheep's mind: stand, wander a few blocks keeping near its herd, graze (which grows shorn wool back), run from
//! whatever hit it, and follow a player who holds wheat. Steering is local, with no pathfinding: it looks one step
//! ahead (`entity::probe`) and turns away from walls it cannot step up, drops deeper than one block, and water.

use super::{turn_toward, Creature, Event, Mind, Senses, World, LURE_RANGE};
use terrane_core::entity::{probe, Ahead, Drive};

/// Steering response on the ground, per second.
const ACCEL: f32 = 10.0;
/// A sheep wanders back toward its herd once it is this far from the herd's middle.
const HERD_PULL: f32 = 6.0;
/// A following sheep stops this close to the player.
const FOLLOW_STOP: f32 = 2.2;
/// Each finished graze of a shorn sheep has this chance to grow its wool back.
const REGROW_CHANCE: f32 = 0.34;

/// What the sheep wants of its body for the next `dt` seconds.
pub(super) fn think(
    c: &mut Creature,
    w: &mut impl World,
    s: &Senses,
    herd: Option<[f32; 2]>,
    dt: f32,
    events: &mut Vec<Event>,
) -> Drive {
    let d = c.kind.def();
    let feet = c.body.feet;
    let to_player = [s.player[0] - feet[0], s.player[2] - feet[2]];
    let player_dist = (to_player[0].powi(2) + to_player[1].powi(2)).sqrt();
    let lured = s.lure && player_dist < LURE_RANGE;
    let mut graze_to = 0.0;
    let mut turn_to = 0.0;
    let mut wish = [0.0f32; 2];

    // A call now and then when the player is near enough to hear it.
    c.bleat_in -= dt;
    if c.bleat_in <= 0.0 {
        c.bleat_in = 8.0 + c.roll() * 14.0;
        if player_dist < 20.0 {
            events.push(Event::Call {
                kind: c.kind,
                at: [feet[0], feet[1] + d.height, feet[2]],
            });
        }
    }

    match c.mind {
        Mind::Flee { t, from } => {
            let t = t - dt;
            let mut dir = [feet[0] - from[0], feet[2] - from[1]];
            // A wobble, so a fleeing sheep zigzags.
            let wob = ((c.id as f32) * 1.7 + t * 2.3).sin() * 0.6;
            dir = rotate(dir, wob);
            dir = clear_way(c, w, dir);
            wish = scale(dir, d.run);
            c.mind = if t <= 0.0 {
                Mind::Idle {
                    t: 1.0 + c.roll() * 2.0,
                }
            } else {
                Mind::Flee { t, from }
            };
        }
        Mind::Follow => {
            if !lured {
                c.mind = Mind::Idle { t: 1.5 };
            } else if player_dist > FOLLOW_STOP {
                let dir = clear_way(c, w, to_player);
                wish = scale(dir, d.walk * 1.3);
            } else {
                // Close: stand and look up at the wheat.
                turn_toward(&mut c.yaw, to_player[1].atan2(to_player[0]), 4.0 * dt);
            }
        }
        Mind::Idle { t } => {
            let t = t - dt;
            // An idle sheep glances about.
            turn_to = ((c.id as f32) * 0.37 + t * 0.6).sin() * 0.5;
            if lured {
                c.mind = Mind::Follow;
            } else if t <= 0.0 {
                c.mind = next(c, herd);
            } else {
                c.mind = Mind::Idle { t };
            }
        }
        Mind::Graze { t } => {
            let t = t - dt;
            graze_to = 1.0;
            if lured {
                c.mind = Mind::Follow;
            } else if t <= 0.0 {
                if c.shorn && c.roll() < REGROW_CHANCE {
                    c.shorn = false;
                    events.push(Event::Regrown {
                        at: c.body.centre(),
                    });
                }
                c.mind = Mind::Idle {
                    t: 0.5 + c.roll() * 1.5,
                };
            } else {
                c.mind = Mind::Graze { t };
            }
        }
        Mind::Walk { to, t } => {
            let t = t - dt;
            let dir = [to[0] - feet[0], to[1] - feet[2]];
            let left = (dir[0] * dir[0] + dir[1] * dir[1]).sqrt();
            if lured {
                c.mind = Mind::Follow;
            } else if left < 0.4 || t <= 0.0 {
                c.mind = Mind::Idle {
                    t: 0.8 + c.roll() * 2.5,
                };
            } else {
                match probe(w, feet, dir, d.half + 0.45, 1) {
                    Ahead::Floor(_) => {
                        // Slow down for the last block, so it does not overshoot and turn round.
                        let speed = d.walk * left.min(1.0).max(0.4);
                        wish = scale(dir, speed);
                        c.mind = Mind::Walk { to, t };
                    }
                    // Blocked: stop and think again.
                    _ => {
                        c.mind = Mind::Idle { t: 0.4 + c.roll() };
                    }
                }
            }
        }
    }
    // A shorn sheep that stands still a while starts grazing sooner.
    let k = (dt * 4.0).min(1.0);
    c.graze += (graze_to - c.graze) * k;
    c.turn += (turn_to - c.turn) * k;
    Drive {
        wish,
        accel: ACCEL,
        // Hop out of water toward the bank.
        jump: c.body.in_water && c.body.bumped,
    }
}

/// What a sheep does after standing: wander (toward the herd when it strayed), graze, or stand a while longer.
fn next(c: &mut Creature, herd: Option<[f32; 2]>) -> Mind {
    let r = c.roll();
    let feet = c.body.feet;
    if r < 0.45 {
        let to = match herd {
            Some(h) if ((h[0] - feet[0]).powi(2) + (h[1] - feet[2]).powi(2)).sqrt() > HERD_PULL => {
                [h[0] + (c.roll() - 0.5) * 3.0, h[1] + (c.roll() - 0.5) * 3.0]
            }
            _ => {
                let a = c.roll() * std::f32::consts::TAU;
                let dist = 2.5 + c.roll() * 4.5;
                [feet[0] + a.cos() * dist, feet[2] + a.sin() * dist]
            }
        };
        Mind::Walk { to, t: 9.0 }
    } else if r < 0.78 || c.shorn {
        Mind::Graze {
            t: 3.0 + c.roll() * 4.0,
        }
    } else {
        Mind::Idle {
            t: 1.5 + c.roll() * 3.5,
        }
    }
}

/// `dir`, turned away from a wall, a drop or water one step ahead: tries a quarter turn each way, then back.
fn clear_way(c: &mut Creature, w: &mut impl World, dir: [f32; 2]) -> [f32; 2] {
    let reach = c.body.half + 0.45;
    let ok = |w: &mut _, d: [f32; 2]| matches!(probe(w, c.body.feet, d, reach, 1), Ahead::Floor(_));
    if ok(w, dir) {
        return dir;
    }
    let side = if c.id % 2 == 0 { 1.0 } else { -1.0 };
    for a in [0.8, -0.8, 1.6, -1.6, 2.6, -2.6] {
        let d = rotate(dir, a * side);
        if ok(w, d) {
            return d;
        }
    }
    [0.0, 0.0]
}

fn rotate(d: [f32; 2], a: f32) -> [f32; 2] {
    let (s, c) = a.sin_cos();
    [d[0] * c - d[1] * s, d[0] * s + d[1] * c]
}

/// `d` scaled to length `speed` (zero stays zero).
fn scale(d: [f32; 2], speed: f32) -> [f32; 2] {
    let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
    if len < 1e-4 {
        return [0.0, 0.0];
    }
    [d[0] / len * speed, d[1] / len * speed]
}
