//! Sleeping in a bed: when the night lets you, what refuses it, and the lie-down, doze, morning and stand-up that a
//! sleep plays. No world access and no drawing: the app asks the world for a `beds::Rest`, checks it here, runs a
//! `Sleep` each frame for the camera and the fade, and moves the clock on when `step` says so.
//!
//! Modelled on the familiar rules: a bed works only at night, within three blocks, with room above it. Using one
//! sets the respawn point (by day too). The sleeper lies down with their eye on the pillow, the screen fades to the
//! blue-purple night shade over about three seconds, the clock jumps to the next morning, and they stand up beside
//! the bed. Any movement key before the jump gets them up with the night unchanged. No creature can stop a sleep
//! yet: there are no monsters.
use crate::beds::Rest;
use terrane_core::sky::{Calendar, WorldTime};

/// A bed works while the sky is darker than this (`WorldTime::daylight`, 0 night to 1 day): from late dusk on.
pub const NIGHT_DAYLIGHT: f32 = 0.30;
/// The morning a sleep wakes to: the first time after the night the sky is this light, with the sun rising.
pub const WAKE_DAYLIGHT: f32 = 0.55;
/// How far the feet may be from the nearest half of the bed, across the ground, in blocks.
pub const REACH: f32 = 3.0;
/// How far up or down the bed may be from the feet, in blocks.
pub const REACH_UP: f32 = 2.0;

/// Seconds to lie down (the camera moves onto the pillow).
pub const LIE_DOWN: f32 = 0.6;
/// Seconds after lying down until the screen is fully dark.
pub const DOZE: f32 = 3.0;
/// Seconds the dark holds before the morning comes.
pub const DARK_HOLD: f32 = 0.4;
/// Seconds to stand up again after the morning (the screen lightens over the same time).
pub const RISE: f32 = 1.2;
/// Seconds to get up early, before the night has passed.
pub const LEAVE: f32 = 0.45;
/// The colour the screen fades to: the deep night shade, blue-purple and never black.
pub const SHADE: [u8; 3] = [22, 17, 42];
/// The line shown while lying down.
pub const HINT: &str = "Move to get up";
/// Told when a bed becomes the respawn point.
pub const SPAWN_SET: &str = "Respawn point set";

/// Why a bed refused a rest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    TooFar,
    Obstructed,
    NotNight,
}

impl Refusal {
    /// The line the player is told.
    pub fn message(self) -> &'static str {
        match self {
            Refusal::TooFar => "You can't rest now: the bed is too far away.",
            Refusal::Obstructed => "This bed is obstructed.",
            Refusal::NotNight => "You can only sleep at night.",
        }
    }
}

/// Whether the night lets anyone sleep at `time`.
pub fn is_night(time: &WorldTime, cal: &Calendar) -> bool {
    time.daylight(cal) < NIGHT_DAYLIGHT
}

/// Whether a rest on `rest` may start for a body whose feet are at `feet`. The respawn point is set whatever this says,
/// unless the bed is too far or blocked.
pub fn check(rest: &Rest, feet: [f32; 3], time: &WorldTime, cal: &Calendar) -> Result<(), Refusal> {
    let near = [rest.foot, rest.head].iter().any(|c| {
        let dx = feet[0] - (c[0] as f32 + 0.5);
        let dz = feet[2] - (c[2] as f32 + 0.5);
        let dy = feet[1] - c[1] as f32;
        dx.hypot(dz) <= REACH + 0.5 && dy.abs() <= REACH_UP
    });
    if !near {
        return Err(Refusal::TooFar);
    }
    if rest.obstructed {
        return Err(Refusal::Obstructed);
    }
    if !is_night(time, cal) {
        return Err(Refusal::NotNight);
    }
    Ok(())
}

/// The next morning after `time`: the first moment, in five-minute steps, that the sky is `WAKE_DAYLIGHT` light while
/// the sun climbs. Seasons move sunrise, so this follows the calendar rather than a fixed hour.
pub fn morning(time: &WorldTime, cal: &Calendar) -> WorldTime {
    const STEP: f64 = 5.0 / (24.0 * 60.0);
    let mut t = *time;
    // At most two days of steps: a calendar with no sunrise still ends.
    for _ in 0..(2 * 24 * 12) {
        t.days += STEP;
        if t.hour() < 12.0 && t.daylight(cal) >= WAKE_DAYLIGHT {
            return t;
        }
    }
    let mut t = *time;
    t.skip_to_hour(7.0);
    t
}

/// What a frame of sleep asks the app to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// Nothing new: keep drawing the pose and the fade.
    Resting,
    /// The dark has held long enough: move the clock to `morning` now.
    Morning,
    /// The sleeper is up: put the body at `Sleep::wake_feet` and drop the sleep.
    Up,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Lying,
    Rising { from: f32, secs: f32 },
}

/// One sleep, from lying down to standing up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sleep {
    pub rest: Rest,
    /// Where the feet go when the sleeper stands up.
    pub wake_feet: [f32; 3],
    /// Whether the night passed (the clock jumped).
    pub slept: bool,
    eye: [f32; 3],
    yaw: f32,
    pitch: f32,
    eye_height: f32,
    phase: Phase,
    t: f32,
    /// Movement counts as getting up only once every movement key has been let go after lying down, so a key still
    /// held from walking to the bed does not end the sleep at once.
    armed: bool,
}

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// The angle from `a` to `b` the short way round, eased by `t`.
fn lerp_angle(a: f32, b: f32, t: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    let d = (b - a + PI).rem_euclid(TAU) - PI;
    a + d * t
}

impl Sleep {
    /// A sleep on `rest` by a body standing with its eye at `eye`, looking `yaw`, `pitch`, whose eye is `eye_height`
    /// above its feet.
    pub fn new(rest: Rest, eye: [f32; 3], yaw: f32, pitch: f32, eye_height: f32) -> Sleep {
        let wake_feet = match rest.stand {
            Some(c) => [c[0] as f32 + 0.5, c[1] as f32, c[2] as f32 + 0.5],
            // No room beside it: stand up on the blanket of the head half.
            None => [
                rest.head[0] as f32 + 0.5,
                rest.head[1] as f32 + terrane_core::bed::HEIGHT,
                rest.head[2] as f32 + 0.5,
            ],
        };
        Sleep {
            rest,
            wake_feet,
            slept: false,
            eye,
            yaw,
            pitch,
            eye_height,
            phase: Phase::Lying,
            t: 0.0,
            armed: false,
        }
    }

    /// Whether this frame's movement (`moving`: any movement, jump or sneak key held) asks to get up. Call every frame
    /// while lying; `leave` when it says so.
    pub fn wants_up(&mut self, moving: bool) -> bool {
        if !moving {
            self.armed = true;
        }
        self.armed && moving && self.lying()
    }

    /// Moves the sleep on by `dt` seconds.
    pub fn step(&mut self, dt: f32) -> Step {
        self.t += dt.max(0.0);
        match self.phase {
            Phase::Lying => {
                if self.t >= LIE_DOWN + DOZE + DARK_HOLD {
                    self.slept = true;
                    self.phase = Phase::Rising {
                        from: 1.0,
                        secs: RISE,
                    };
                    self.t = 0.0;
                    return Step::Morning;
                }
                Step::Resting
            }
            Phase::Rising { secs, .. } => {
                if self.t >= secs {
                    Step::Up
                } else {
                    Step::Resting
                }
            }
        }
    }

    /// Gets up before the night has passed (a movement key, a hit). Does nothing once rising.
    pub fn leave(&mut self) {
        if self.phase == Phase::Lying {
            self.phase = Phase::Rising {
                from: self.fade(),
                secs: LEAVE,
            };
            self.t = 0.0;
        }
    }

    /// The yaw and pitch the sleeper had before lying down, which they have again on standing up.
    pub fn start_view(&self) -> (f32, f32) {
        (self.yaw, self.pitch)
    }

    /// The view on waking after a full night: level, facing away from the bed, so the morning is in front of the
    /// sleeper and not the blanket or the wall behind the headboard. With no room beside the bed, the view from before.
    pub fn wake_view(&self) -> (f32, f32) {
        let r = &self.rest;
        let mid = [
            (r.foot[0] + r.head[0]) as f32 * 0.5 + 0.5,
            (r.foot[2] + r.head[2]) as f32 * 0.5 + 0.5,
        ];
        let (dx, dz) = (self.wake_feet[0] - mid[0], self.wake_feet[2] - mid[1]);
        if r.stand.is_none() || dx * dx + dz * dz < 0.01 {
            return (self.yaw, self.pitch);
        }
        (dz.atan2(dx), 0.0)
    }

    /// Whether the sleeper is still lying down (not yet getting up).
    pub fn lying(&self) -> bool {
        self.phase == Phase::Lying
    }

    /// How dark the screen is, 0 to 1.
    pub fn fade(&self) -> f32 {
        match self.phase {
            Phase::Lying => smooth((self.t - LIE_DOWN) / DOZE),
            Phase::Rising { from, secs } => from * (1.0 - smooth(self.t / secs)),
        }
    }

    /// The camera this frame: eye, yaw and pitch, eased between standing and the pillow.
    pub fn pose(&self) -> ([f32; 3], f32, f32) {
        let (bed_eye, bed_yaw, bed_pitch) =
            terrane_core::bed::rest_pose(self.rest.foot, self.rest.facing);
        // The breath: a slow, small rise and fall of the eye while lying.
        let breath = 0.012 * (self.t * 1.6).sin();
        let (stand_eye, k) = match self.phase {
            Phase::Lying => (self.eye, smooth(self.t / LIE_DOWN)),
            Phase::Rising { secs, .. } => {
                let up = [
                    self.wake_feet[0],
                    self.wake_feet[1] + self.eye_height,
                    self.wake_feet[2],
                ];
                (up, 1.0 - smooth(self.t / secs))
            }
        };
        let eye = [
            lerp(stand_eye[0], bed_eye[0], k),
            lerp(stand_eye[1], bed_eye[1] + breath * k, k),
            lerp(stand_eye[2], bed_eye[2], k),
        ];
        (
            eye,
            lerp_angle(self.yaw, bed_yaw, k),
            lerp(self.pitch, bed_pitch, k),
        )
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn waking_faces_away_from_the_bed() {
        // Bed along +x, standing south (+z) of its head: the view turns to +z and is level.
        let rest = Rest {
            foot: [0, 1, 0],
            head: [1, 1, 0],
            facing: terrane_core::model::Dir::East,
            obstructed: false,
            stand: Some([1, 1, 1]),
        };
        let s = Sleep::new(rest, [0.0; 3], 3.0, -0.5, 1.6);
        let (yaw, pitch) = s.wake_view();
        assert_eq!(pitch, 0.0);
        assert!(yaw.sin() > 0.7, "faces +z, got yaw {yaw}");
        let boxed = Sleep::new(
            Rest {
                stand: None,
                ..rest
            },
            [0.0; 3],
            3.0,
            -0.5,
            1.6,
        );
        assert_eq!(boxed.wake_view(), (3.0, -0.5));
    }

    use super::*;
    use terrane_core::model::Dir;

    fn rest() -> Rest {
        Rest {
            foot: [0, 5, 0],
            head: [1, 5, 0],
            facing: Dir::East,
            obstructed: false,
            stand: Some([0, 5, 1]),
        }
    }

    fn cal() -> Calendar {
        Calendar::default()
    }

    #[test]
    fn a_bed_works_at_midnight_and_not_at_noon() {
        let c = cal();
        let night = WorldTime::at(&c, 1, 3, 0.5);
        let noon = WorldTime::at(&c, 1, 3, 12.0);
        assert!(is_night(&night, &c));
        assert!(!is_night(&noon, &c));
        assert_eq!(check(&rest(), [0.5, 5.0, 1.5], &night, &c), Ok(()));
        assert_eq!(
            check(&rest(), [0.5, 5.0, 1.5], &noon, &c),
            Err(Refusal::NotNight)
        );
    }

    #[test]
    fn too_far_and_obstructed_refuse_first() {
        let c = cal();
        let night = WorldTime::at(&c, 1, 3, 0.5);
        assert_eq!(
            check(&rest(), [9.0, 5.0, 0.5], &night, &c),
            Err(Refusal::TooFar)
        );
        let blocked = Rest {
            obstructed: true,
            ..rest()
        };
        assert_eq!(
            check(&blocked, [0.5, 5.0, 1.5], &night, &c),
            Err(Refusal::Obstructed)
        );
    }

    #[test]
    fn the_morning_is_after_the_night_in_every_season() {
        let c = cal();
        for season in 0..4 {
            let night = WorldTime::at(&c, season, 5, 23.0);
            let m = morning(&night, &c);
            assert!(m.days > night.days && m.days - night.days < 1.0);
            assert!(m.hour() < 12.0 && m.daylight(&c) >= WAKE_DAYLIGHT);
            assert!(!is_night(&m, &c), "season {season} wakes at night");
        }
    }

    #[test]
    fn a_sleep_darkens_skips_the_night_and_gets_up() {
        let mut s = Sleep::new(rest(), [0.5, 6.6, 1.5], 0.0, 0.0, 1.6);
        assert_eq!(s.fade(), 0.0);
        let mut got_morning = false;
        let mut t = 0.0;
        while t < 10.0 {
            match s.step(1.0 / 60.0) {
                Step::Morning => {
                    got_morning = true;
                    assert!(t > LIE_DOWN + DOZE);
                }
                Step::Up => break,
                Step::Resting => {}
            }
            t += 1.0 / 60.0;
        }
        assert!(got_morning && s.slept);
        assert!(s.fade() < 0.01);
        assert_eq!(s.wake_feet, [0.5, 5.0, 1.5]);
    }

    #[test]
    fn getting_up_early_keeps_the_night() {
        let mut s = Sleep::new(rest(), [0.5, 6.6, 1.5], 0.0, 0.0, 1.6);
        for _ in 0..90 {
            assert_eq!(s.step(1.0 / 60.0), Step::Resting);
        }
        let dark = s.fade();
        assert!(dark > 0.0);
        s.leave();
        assert!(!s.lying());
        assert!((s.fade() - dark).abs() < 1e-5);
        let mut up = false;
        for _ in 0..60 {
            match s.step(1.0 / 60.0) {
                Step::Morning => panic!("the night passed"),
                Step::Up => up = true,
                Step::Resting => {}
            }
        }
        assert!(up && !s.slept);
    }

    #[test]
    fn a_key_held_from_the_walk_does_not_get_up() {
        let mut s = Sleep::new(rest(), [0.5, 6.6, 1.5], 0.0, 0.0, 1.6);
        assert!(!s.wants_up(true));
        assert!(!s.wants_up(true));
        assert!(!s.wants_up(false));
        assert!(s.wants_up(true));
    }

    #[test]
    fn the_pose_goes_from_standing_to_the_pillow() {
        let mut s = Sleep::new(rest(), [0.5, 6.6, 1.5], 0.3, -0.2, 1.6);
        let (e0, y0, p0) = s.pose();
        assert_eq!((e0, y0, p0), ([0.5, 6.6, 1.5], 0.3, -0.2));
        s.step(LIE_DOWN + 0.2);
        let (e, _, p) = s.pose();
        let (bed, _, bp) = terrane_core::bed::rest_pose([0, 5, 0], Dir::East);
        assert!((e[0] - bed[0]).abs() < 1e-4 && (e[1] - bed[1]).abs() < 0.02);
        assert!((p - bp).abs() < 1e-5);
    }
}
