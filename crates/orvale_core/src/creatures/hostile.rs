//! The hostiles' minds. A zombie walks straight at the player it hunts, swings when it is close, and steps round what
//! blocks it. A skeleton keeps 6 to 10 blocks away, strafes from side to side, and shoots real arrows that fly, fall
//! and can be dodged. Both wander slowly when nobody is near. Steering is local (`steer`), as for sheep: one step of
//! look-ahead, a step up of one block, and no drop deeper than `DROP`.

use super::arrow::{self, Arrow};
use super::steer::{clear_way, rotate, scale, sees};
use super::{turn_toward, Creature, Event, Kind, Mind, Senses, World, PLAYER_HALF, ZOMBIE_HIT};
use terrane_core::entity::Drive;

/// Steering response on the ground, per second.
const ACCEL: f32 = 9.0;
/// The deepest step down a hostile takes on its own. A zombie hunting the player takes a little more.
const DROP: i32 = 1;
const HUNT_DROP: i32 = 2;
/// A zombie notices the player within this many blocks when it can see them, or within `SMELL` when it cannot (it
/// hears them through a wall).
const NOTICE: f32 = 24.0;
const SMELL: f32 = 10.0;
/// It gives up beyond this.
const GIVE_UP: f32 = 34.0;
/// A swing starts when the gap between the bodies is under `REACH`, and lands if it still is under `REACH + 0.5`.
const REACH: f32 = 0.9;
/// Seconds from the start of the swing to the blow, and between swings.
pub(super) const WINDUP: f32 = 0.45;
const SWING_EVERY: f32 = 1.1;
/// Knockback of a zombie's blow on the player, blocks per second.
const ZOMBIE_KNOCK: f32 = 5.0;
/// Seconds a blocked zombie pushes before it tries a way round, and how long it keeps to that way.
const STUCK: f32 = 0.5;
const DETOUR: f32 = 1.2;
/// A skeleton notices a player it can see within this many blocks, and keeps between `KEEP_NEAR` and `KEEP_FAR`.
const BOW_NOTICE: f32 = 20.0;
const KEEP_NEAR: f32 = 6.0;
const KEEP_FAR: f32 = 10.0;
/// Seconds to draw the bow: the same oak bow as the player's, through the same stages, to its `skeleton_stage`, then a
/// short hold at that draw before the release (so a player can see it coming and dodge).
pub(super) const DRAW: f32 =
    crate::bow::OAK_BOW.stages[crate::bow::OAK_BOW.skeleton_stage].at + HOLD;
const HOLD: f32 = 0.25;
const RELOAD: f32 = 1.9;
const RELOAD_SPREAD: f32 = 0.8;
/// Height of the bow above the feet, where the arrow leaves.
const BOW_HEIGHT: f32 = 1.45;

/// What the hostile wants of its body for the next `dt` seconds.
pub(super) fn think(
    c: &mut Creature,
    w: &mut impl World,
    s: &Senses,
    dt: f32,
    arrows: &mut Vec<Arrow>,
    events: &mut Vec<Event>,
) -> Drive {
    c.reload = (c.reload - dt).max(0.0);
    c.face = None;
    let feet = c.body.feet;
    let to = [s.player[0] - feet[0], s.player[2] - feet[2]];
    let dist = (to[0] * to[0] + to[1] * to[1]).sqrt();
    let eye = [feet[0], feet[1] + c.body.height * 0.85, feet[2]];
    let chest = [s.player[0], s.player[1] + 1.3, s.player[2]];

    // A groan or a rattle now and then, when the player is near enough to hear it.
    c.bleat_in -= dt;
    if c.bleat_in <= 0.0 {
        c.bleat_in = 6.0 + c.roll() * 10.0;
        if dist < 24.0 {
            events.push(Event::Call {
                kind: c.kind,
                at: eye,
            });
        }
    }

    let wish = match c.kind {
        Kind::Zombie => zombie(c, w, s, dt, to, dist, eye, chest, events),
        Kind::Skeleton => skeleton(c, w, s, dt, to, dist, eye, chest, arrows, events),
        Kind::Sheep | Kind::Hare | Kind::Deer | Kind::Fox | Kind::Chicken | Kind::Pig => [0.0, 0.0],
    };
    Drive {
        wish,
        accel: ACCEL,
        jump: c.body.in_water && c.body.bumped,
    }
}

#[allow(clippy::too_many_arguments)]
fn zombie(
    c: &mut Creature,
    w: &mut impl World,
    s: &Senses,
    dt: f32,
    to: [f32; 2],
    dist: f32,
    eye: [f32; 3],
    chest: [f32; 3],
    events: &mut Vec<Event>,
) -> [f32; 2] {
    let d = c.kind.def();
    let gap = dist - c.body.half - PLAYER_HALF;
    let level = (s.player[1] - c.body.feet[1]).abs() < 1.6;
    match c.mind {
        Mind::Strike { t } => {
            let t = t - dt;
            c.face = Some(to[1].atan2(to[0]));
            if t <= 0.0 {
                if s.target && gap < REACH + 0.5 && level {
                    events.push(Event::PlayerHit {
                        kind: c.kind,
                        amount: ZOMBIE_HIT * c.scale().damage,
                        from: c.body.feet,
                        knock: ZOMBIE_KNOCK,
                    });
                }
                c.reload = SWING_EVERY;
                c.mind = Mind::Hunt {
                    stuck: 0.0,
                    detour: 0.0,
                };
            } else {
                c.mind = Mind::Strike { t };
            }
            [0.0, 0.0]
        }
        Mind::Hunt { stuck, detour } => {
            if !s.target || dist > GIVE_UP {
                c.mind = Mind::Idle { t: 1.0 };
                return [0.0, 0.0];
            }
            if gap < REACH && level && c.reload <= 0.0 {
                c.mind = Mind::Strike { t: WINDUP };
                return [0.0, 0.0];
            }
            // Close enough to stand and wait for the next swing.
            if gap < REACH * 0.6 {
                c.face = Some(to[1].atan2(to[0]));
                return [0.0, 0.0];
            }
            let side = if c.id % 2 == 0 { 1.0 } else { -1.0 };
            let mut dir = if detour > 0.0 {
                rotate(to, 1.3 * side)
            } else {
                to
            };
            dir = clear_way(c, w, dir, HUNT_DROP);
            let blocked = c.body.bumped && !c.body.stepped;
            let (stuck, detour) = if detour > 0.0 {
                (0.0, detour - dt)
            } else if blocked || dir == [0.0, 0.0] {
                let st = stuck + dt;
                if st > STUCK {
                    (0.0, DETOUR)
                } else {
                    (st, 0.0)
                }
            } else {
                (0.0, 0.0)
            };
            c.mind = Mind::Hunt { stuck, detour };
            scale(dir, d.run * c.scale().speed)
        }
        _ => {
            let noticed = s.target && (dist < SMELL || (dist < NOTICE && sees(w, eye, chest)));
            if noticed {
                c.mind = Mind::Hunt {
                    stuck: 0.0,
                    detour: 0.0,
                };
                return [0.0, 0.0];
            }
            wander(c, w, dt)
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn skeleton(
    c: &mut Creature,
    w: &mut impl World,
    s: &Senses,
    dt: f32,
    to: [f32; 2],
    dist: f32,
    eye: [f32; 3],
    chest: [f32; 3],
    arrows: &mut Vec<Arrow>,
    events: &mut Vec<Event>,
) -> [f32; 2] {
    let d = c.kind.def();
    match c.mind {
        Mind::Keep { side, t } => {
            if !s.target || dist > GIVE_UP {
                c.draw = 0.0;
                c.mind = Mind::Idle { t: 1.0 };
                return [0.0, 0.0];
            }
            c.face = Some(to[1].atan2(to[0]));
            let bow = [c.body.feet[0], c.body.feet[1] + BOW_HEIGHT, c.body.feet[2]];
            let seen = sees(w, bow, chest);
            // Draw while it sees the player and is loaded; let the string go slack when it loses sight.
            if seen && c.reload <= 0.0 {
                let before = c.draw;
                c.draw += dt;
                // A glint at each stage the draw passes, as the player's bow gives.
                let stages = &crate::bow::OAK_BOW.stages[..=crate::bow::OAK_BOW.skeleton_stage];
                if stages.iter().any(|st| before < st.at && c.draw >= st.at) {
                    events.push(Event::Nock { at: bow });
                }
                if c.draw >= DRAW {
                    let lead = arrow::lead(s.player_vel);
                    let target = [
                        chest[0] + lead[0] * dist / arrow::SPEED,
                        chest[1] - 0.2,
                        chest[2] + lead[2] * dist / arrow::SPEED,
                    ];
                    let spread = [(c.roll() - 0.5) * 0.06, (c.roll() - 0.5) * 0.05];
                    if let Some(mut a) = Arrow::aimed(c.id, bow, target, spread) {
                        a.damage *= c.scale().damage;
                        if arrows.iter().filter(|a| !a.is_players()).count() < arrow::CAP {
                            arrows.push(a);
                            events.push(Event::Shot { at: bow });
                        }
                    }
                    c.draw = 0.0;
                    c.since_shot = 0.0;
                    c.reload = (RELOAD + c.roll() * RELOAD_SPREAD) * c.scale().reload;
                }
            } else {
                c.draw = (c.draw - dt * 2.0).max(0.0);
            }
            // Keep the distance: back off when close, come in when far, strafe in between.
            let t = t - dt;
            let (side, t) = if t <= 0.0 {
                (-side, 1.4 + c.roll() * 1.6)
            } else {
                (side, t)
            };
            c.mind = Mind::Keep { side, t };
            let dir = if dist < KEEP_NEAR {
                [-to[0], -to[1]]
            } else if dist > KEEP_FAR || !seen {
                to
            } else {
                rotate(to, std::f32::consts::FRAC_PI_2 * side)
            };
            let dir = clear_way(c, w, dir, DROP);
            // Slower while the bow is drawn.
            let speed = if c.draw > 0.0 { d.walk } else { d.run } * c.scale().speed;
            scale(dir, speed)
        }
        _ => {
            let noticed = s.target && dist < BOW_NOTICE && sees(w, eye, chest);
            if noticed {
                let side = if c.roll() < 0.5 { 1.0 } else { -1.0 };
                c.mind = Mind::Keep {
                    side,
                    t: 1.0 + c.roll(),
                };
                c.reload = c.reload.max(0.6);
                return [0.0, 0.0];
            }
            wander(c, w, dt)
        }
    }
}

/// A slow wander for a hostile with nobody near: stand, then walk a few blocks, and again.
fn wander(c: &mut Creature, w: &mut impl World, dt: f32) -> [f32; 2] {
    let d = c.kind.def();
    let feet = c.body.feet;
    match c.mind {
        Mind::Walk { to, t } => {
            let t = t - dt;
            let dir = [to[0] - feet[0], to[1] - feet[2]];
            let left = (dir[0] * dir[0] + dir[1] * dir[1]).sqrt();
            if left < 0.4 || t <= 0.0 {
                c.mind = Mind::Idle {
                    t: 2.0 + c.roll() * 4.0,
                };
                return [0.0, 0.0];
            }
            // Steer round a bush, a fence or a drop instead of stopping at it; stand still only when boxed in.
            let way = clear_way(c, w, dir, DROP);
            if way == [0.0, 0.0] {
                c.mind = Mind::Idle { t: 0.8 + c.roll() };
                [0.0, 0.0]
            } else {
                c.mind = Mind::Walk { to, t };
                scale(way, d.walk * c.scale().speed)
            }
        }
        Mind::Idle { t } => {
            let t = t - dt;
            if t <= 0.0 {
                let a = c.roll() * std::f32::consts::TAU;
                let r = 3.0 + c.roll() * 5.0;
                c.mind = Mind::Walk {
                    to: [feet[0] + a.cos() * r, feet[2] + a.sin() * r],
                    t: 10.0,
                };
            } else {
                c.mind = Mind::Idle { t };
                // Turn slowly on the spot now and then.
                let want = c.yaw + ((c.id as f32) * 0.9 + t).sin() * 0.4;
                turn_toward(&mut c.yaw, want, 0.4 * dt);
            }
            [0.0, 0.0]
        }
        _ => {
            c.mind = Mind::Idle { t: 1.0 };
            [0.0, 0.0]
        }
    }
}
