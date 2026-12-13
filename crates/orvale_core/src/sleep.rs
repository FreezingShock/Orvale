//! Sleeping in a bed: when the night lets you, what refuses it, and the lie-down, doze, morning and stand-up that a
//! sleep plays. No world access and no drawing: the app asks the world for a `beds::Rest`, checks it here, runs a
//! `Sleep` each frame for the camera and the fade, and moves the clock on when `step` says so.
//!
//! Modelled on the familiar rules: a bed works only at night, within three blocks, with room above it. Using one
//! sets the respawn point (by day too). The dwarf climbs in and lies on its back with its head on the pillow while the
//! camera pulls out and circles the bed; the screen fades to the blue-purple night shade, the clock jumps to the next
//! morning, the dark lifts on the dwarf still asleep, and it climbs out to stand beside the bed. Every step is a
//! blend, so the body never pops: the figure turns about its middle from standing to lying and back, and the camera
//! glides between the player's own view and the circle. Any movement key gets up at once (the night unchanged if the
//! clock has not jumped yet). No creature can stop a sleep yet: there are no monsters.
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

/// Seconds to climb in: the figure turns from standing to lying, the camera pulls out.
pub const LIE_DOWN: f32 = 1.0;
/// Seconds the camera circles the sleeper before the screen starts to darken.
pub const SHOW: f32 = 3.5;
/// Seconds the screen takes to darken fully.
pub const DOZE: f32 = 2.0;
/// Seconds the dark holds before the morning comes.
pub const DARK_HOLD: f32 = 0.5;
/// Seconds the dark takes to lift on the morning, the sleeper still lying and the camera still circling.
pub const DAWN: f32 = 1.4;
/// Seconds to climb out after the morning.
pub const RISE: f32 = 0.9;
/// Seconds to climb out early (a movement key, a hit).
pub const LEAVE: f32 = 0.6;
/// How fast the camera circles the sleeper, in radians per second (a full turn in about half a minute).
pub const ORBIT_SPEED: f32 = 0.22;
/// The figure turns about this point, this far above the feet (the dwarf's middle), in blocks.
pub const BODY_MIDDLE: f32 = 0.7;
/// Lying, the spine is this far above the blanket (the depth of the back), in blocks.
pub const BACK: f32 = 0.22;
/// Lying, the figure's middle is this far from the middle of the head cell toward the foot: the head (1.65 blocks
/// from the feet) ends on the pillow, a little short of the headboard.
pub const MIDDLE_FROM_HEAD: f32 = 0.57;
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
    /// Nothing new: keep drawing the pose, the camera and the fade.
    Resting,
    /// The dark has held long enough: move the clock to `morning` now.
    Morning,
    /// The climb out starts this frame: stand the (unseen) body at `Sleep::wake_feet`, looking `wake_view`, so the
    /// figure and the camera can blend onto it. Control comes back with `Up`.
    Rise,
    /// The climb out is done: the figure and the camera are the body's own again. Drop the sleep.
    Up,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Lying,
    /// The morning has come; the dark lifts on the sleeper still lying.
    Dawn,
    Rising {
        from: f32,
        secs: f32,
        told: bool,
    },
}

/// One sleep, from climbing in to standing up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sleep {
    pub rest: Rest,
    /// Where the feet go when the sleeper stands up.
    pub wake_feet: [f32; 3],
    /// Whether the night passed (the clock jumped).
    pub slept: bool,
    /// Where the feet were, and the way the figure faced, before climbing in.
    feet: [f32; 3],
    facing: f32,
    yaw: f32,
    pitch: f32,
    phase: Phase,
    /// Seconds into the phase.
    t: f32,
    /// Seconds since climbing in: drives the breath and the camera's circle, so neither jumps between phases.
    age: f32,
    /// Movement counts as getting up only once every movement key has been let go after lying down, so a key still
    /// held from walking to the bed does not end the sleep at once.
    armed: bool,
}

/// The figure this frame, for the app to draw: where its feet are and how it is turned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Figure {
    pub feet: [f32; 3],
    /// The way the figure faces (yaw, as the player's), and its tip back from upright (0 standing, -pi/2 lying on
    /// its back), around the feet.
    pub facing: f32,
    pub lean: f32,
    /// 0 standing to 1 lying.
    pub lying: f32,
    /// The chest's rise and fall: a vertical stretch around 1.
    pub breath: f32,
    /// The head rolling slowly on the pillow, in radians.
    pub head_roll: f32,
    /// The eyes are closed.
    pub asleep: bool,
    /// How far the quilt is pulled up over the sleeper, 0 to 1 (`beds::quilt`): up once the dwarf has settled,
    /// back down before it climbs out.
    pub quilt: f32,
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
    /// A sleep on `rest` by a body standing with its feet at `feet`, its figure facing `facing`, looking `yaw`,
    /// `pitch`.
    pub fn new(rest: Rest, feet: [f32; 3], facing: f32, yaw: f32, pitch: f32) -> Sleep {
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
            feet,
            facing,
            yaw,
            pitch,
            phase: Phase::Lying,
            t: 0.0,
            age: 0.0,
            armed: false,
        }
    }

    /// Whether this frame's movement (`moving`: any movement, jump or sneak key held) asks to get up. Call every frame
    /// while in bed; `leave` when it says so.
    pub fn wants_up(&mut self, moving: bool) -> bool {
        if !moving {
            self.armed = true;
        }
        self.armed && moving && self.in_bed()
    }

    /// Moves the sleep on by `dt` seconds.
    pub fn step(&mut self, dt: f32) -> Step {
        let dt = dt.max(0.0);
        self.t += dt;
        self.age += dt;
        match self.phase {
            Phase::Lying => {
                if self.t >= LIE_DOWN + SHOW + DOZE + DARK_HOLD {
                    self.slept = true;
                    self.phase = Phase::Dawn;
                    self.t = 0.0;
                    return Step::Morning;
                }
                Step::Resting
            }
            Phase::Dawn => {
                if self.t >= DAWN {
                    self.rise(0.0, RISE);
                    return self.step(0.0);
                }
                Step::Resting
            }
            Phase::Rising { from, secs, told } => {
                if !told {
                    self.phase = Phase::Rising {
                        from,
                        secs,
                        told: true,
                    };
                    return Step::Rise;
                }
                if self.t >= secs {
                    Step::Up
                } else {
                    Step::Resting
                }
            }
        }
    }

    fn rise(&mut self, from: f32, secs: f32) {
        self.phase = Phase::Rising {
            from,
            secs,
            told: false,
        };
        self.t = 0.0;
    }

    /// Gets up now: before the night has passed (the night unchanged), or in the morning before the dark has lifted.
    /// Does nothing once climbing out.
    pub fn leave(&mut self) {
        if self.in_bed() {
            self.rise(self.fade(), LEAVE);
        }
    }

    /// The yaw and pitch the sleeper had before lying down.
    pub fn start_view(&self) -> (f32, f32) {
        (self.yaw, self.pitch)
    }

    /// The view on standing up: level, facing away from the bed, so the morning is in front of the sleeper and not
    /// the blanket or the wall behind the headboard. After an early leave, or with no room beside the bed, the view
    /// from before.
    pub fn wake_view(&self) -> (f32, f32) {
        let r = &self.rest;
        let mid = self.bed_middle();
        let (dx, dz) = (self.wake_feet[0] - mid[0], self.wake_feet[2] - mid[2]);
        if !self.slept || r.stand.is_none() || dx * dx + dz * dz < 0.01 {
            return (self.yaw, self.pitch);
        }
        (dz.atan2(dx), 0.0)
    }

    /// Whether the sleeper is still in bed (lying, or the morning lifting): not yet climbing out.
    pub fn in_bed(&self) -> bool {
        !matches!(self.phase, Phase::Rising { .. })
    }

    /// Whether the sleeper is lying before the morning (the "move to get up" line shows).
    pub fn lying(&self) -> bool {
        self.phase == Phase::Lying
    }

    /// Seconds since climbing in.
    pub fn age(&self) -> f32 {
        self.age
    }

    /// How dark the screen is, 0 to 1.
    pub fn fade(&self) -> f32 {
        match self.phase {
            Phase::Lying => smooth((self.t - LIE_DOWN - SHOW) / DOZE),
            Phase::Dawn => 1.0 - smooth(self.t / DAWN),
            Phase::Rising { from, secs, .. } => from * (1.0 - smooth(self.t / secs)),
        }
    }

    /// 0 standing to 1 lying: climbing in, lying, climbing out.
    pub fn lying_amount(&self) -> f32 {
        match self.phase {
            Phase::Lying => smooth(self.t / LIE_DOWN),
            Phase::Dawn => 1.0,
            Phase::Rising { secs, .. } => 1.0 - smooth(self.t / secs),
        }
    }

    /// How much of the camera is the circle round the bed (1) rather than the player's own view (0). It leads the
    /// figure a little on the way in (the camera is out before the dwarf lands) and trails it on the way out.
    pub fn camera_amount(&self) -> f32 {
        match self.phase {
            Phase::Lying => smooth(self.t / (LIE_DOWN * 0.8)),
            Phase::Dawn => 1.0,
            Phase::Rising { secs, .. } => 1.0 - smooth(self.t / secs),
        }
    }

    /// The middle of the bed's two cells, at the height of its blanket.
    pub fn bed_middle(&self) -> [f32; 3] {
        let r = &self.rest;
        [
            (r.foot[0] + r.head[0]) as f32 * 0.5 + 0.5,
            r.foot[1] as f32 + terrane_core::bed::HEIGHT,
            (r.foot[2] + r.head[2]) as f32 * 0.5 + 0.5,
        ]
    }

    /// The figure this frame. It turns about its middle (`BODY_MIDDLE` above the feet): the middle glides on a small
    /// arc from over the standing feet to over the mattress while the body tips back, so the dwarf hops in and lies
    /// down in one motion, and climbs out the same way to the wake cell.
    pub fn figure(&self) -> Figure {
        use std::f32::consts::{FRAC_PI_2, PI};
        let k = self.lying_amount();
        let [hx, hz] = self.rest.facing.step();
        let (hx, hz) = (hx as f32, hz as f32);
        let head = [
            self.rest.head[0] as f32 + 0.5,
            self.rest.head[2] as f32 + 0.5,
        ];
        let lie_middle = [
            head[0] - hx * MIDDLE_FROM_HEAD,
            self.rest.foot[1] as f32 + terrane_core::bed::HEIGHT + BACK,
            head[1] - hz * MIDDLE_FROM_HEAD,
        ];
        // Lying, the figure faces the foot of the bed and tips back, so its head is toward the headboard.
        let lie_facing = (-hz).atan2(-hx);
        let (stand_feet, stand_facing) = if self.in_bed() {
            (self.feet, self.facing)
        } else {
            (self.wake_feet, self.wake_view().0)
        };
        let stand_middle = [stand_feet[0], stand_feet[1] + BODY_MIDDLE, stand_feet[2]];
        let hop = 0.28 * (PI * k).sin();
        let middle = [
            lerp(stand_middle[0], lie_middle[0], k),
            lerp(stand_middle[1], lie_middle[1], k) + hop,
            lerp(stand_middle[2], lie_middle[2], k),
        ];
        let facing = lerp_angle(stand_facing, lie_facing, k);
        let lean = -FRAC_PI_2 * k;
        // The body's up, tipped back by `lean`: up when standing, toward the headboard when lying.
        let (sl, cl) = lean.sin_cos();
        let (sf, cf) = facing.sin_cos();
        let up = [cf * sl, cl, sf * sl];
        let feet = [0, 1, 2].map(|i| middle[i] - BODY_MIDDLE * up[i]);
        Figure {
            feet,
            facing,
            lean,
            lying: k,
            breath: 1.0 + 0.04 * k * (self.age * 1.7).sin(),
            head_roll: 0.22 * k * (self.age * 0.33).sin(),
            asleep: k > 0.6,
            quilt: smooth((k - 0.55) / 0.45),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terrane_core::model::Dir;

    fn rest() -> Rest {
        Rest {
            foot: [0, 5, 0],
            head: [1, 5, 0],
            facing: Dir::East,
            colour: 5,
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

    fn sleep() -> Sleep {
        Sleep::new(rest(), [0.5, 5.0, 1.5], 0.3, 0.3, -0.2)
    }

    #[test]
    fn a_sleep_darkens_skips_the_night_and_gets_up() {
        let mut s = sleep();
        assert_eq!(s.fade(), 0.0);
        let (mut got_morning, mut got_rise) = (false, false);
        let mut t = 0.0;
        while t < 20.0 {
            match s.step(1.0 / 60.0) {
                Step::Morning => {
                    got_morning = true;
                    assert!(t > LIE_DOWN + SHOW + DOZE);
                    assert!(s.fade() > 0.99);
                }
                Step::Rise => {
                    assert!(got_morning && !got_rise);
                    got_rise = true;
                    assert!(s.fade() < 0.01, "the dark lifts before climbing out");
                }
                Step::Up => break,
                Step::Resting => {}
            }
            t += 1.0 / 60.0;
        }
        assert!(got_morning && got_rise && s.slept);
        assert_eq!(s.wake_feet, [0.5, 5.0, 1.5]);
    }

    #[test]
    fn getting_up_early_keeps_the_night() {
        let mut s = sleep();
        for _ in 0..(((LIE_DOWN + SHOW + 1.0) * 60.0) as usize) {
            assert_eq!(s.step(1.0 / 60.0), Step::Resting);
        }
        let dark = s.fade();
        assert!(dark > 0.0);
        s.leave();
        assert!(!s.in_bed());
        assert!((s.fade() - dark).abs() < 1e-5);
        assert_eq!(s.step(1.0 / 60.0), Step::Rise);
        let mut up = false;
        for _ in 0..60 {
            match s.step(1.0 / 60.0) {
                Step::Morning | Step::Rise => panic!("the night passed or rose twice"),
                Step::Up => up = true,
                Step::Resting => {}
            }
        }
        assert!(up && !s.slept);
        assert_eq!(
            s.wake_view(),
            s.start_view(),
            "an early leave keeps the view"
        );
    }

    #[test]
    fn a_key_held_from_the_walk_does_not_get_up() {
        let mut s = sleep();
        assert!(!s.wants_up(true));
        assert!(!s.wants_up(true));
        assert!(!s.wants_up(false));
        assert!(s.wants_up(true));
    }

    #[test]
    fn the_figure_starts_where_the_body_stood_and_lies_on_the_bed() {
        let mut s = sleep();
        let f = s.figure();
        assert_eq!(f.lean, 0.0);
        assert!((0..3).all(|i| (f.feet[i] - [0.5, 5.0, 1.5][i]).abs() < 1e-5));
        assert!((f.facing - 0.3).abs() < 1e-5);
        s.step(LIE_DOWN + 0.5);
        let f = s.figure();
        // Bed foot (0,5,0), head (1,5,0) facing east: lying faces west (the foot), head toward +x.
        assert!((f.lean + std::f32::consts::FRAC_PI_2).abs() < 1e-5);
        assert!(f.facing.cos() < -0.99);
        let spine = 5.0 + terrane_core::bed::HEIGHT + BACK;
        assert!((f.feet[1] - spine).abs() < 1e-4, "{:?}", f.feet);
        // Feet near the foot end, head (1.65 along +x) short of the headboard at x = 2.
        assert!(f.feet[0] > 0.0 && f.feet[0] < 0.5, "{:?}", f.feet);
        assert!(f.feet[0] + 1.65 < 2.0);
        assert!(f.asleep);
    }

    #[test]
    fn the_figure_ends_on_the_wake_cell_facing_away() {
        let mut s = sleep();
        let mut last = s.figure();
        loop {
            let step = s.step(1.0 / 60.0);
            if step == Step::Up {
                break;
            }
            let f = s.figure();
            // No frame moves the feet more than a few hundredths: the figure glides, it never pops.
            let d = (0..3)
                .map(|i| (f.feet[i] - last.feet[i]).abs())
                .fold(0.0, f32::max);
            assert!(d < 0.12, "feet jumped {d} at {step:?}");
            last = f;
        }
        let f = s.figure();
        assert!((0..3).all(|i| (f.feet[i] - s.wake_feet[i]).abs() < 1e-4));
        assert_eq!(f.lean, 0.0);
        assert!((f.facing - s.wake_view().0).abs() < 1e-4);
    }

    #[test]
    fn waking_faces_away_from_the_bed() {
        // Bed along +x, standing south (+z) of its foot: after a full night the view turns to +z and is level.
        let mut s = sleep();
        while s.step(0.1) != Step::Morning {}
        let (yaw, pitch) = s.wake_view();
        assert_eq!(pitch, 0.0);
        assert!(yaw.sin() > 0.7, "faces +z, got yaw {yaw}");
        let boxed = Sleep::new(
            Rest {
                stand: None,
                ..rest()
            },
            [0.5, 5.0, 1.5],
            0.3,
            0.3,
            -0.2,
        );
        assert_eq!(boxed.wake_view(), (0.3, -0.2));
    }
}
