//! Eased, key-posed arm moves: swings, chops, slashes and slams that a figure plays on top of its procedural pose.
//! Generic engine code: the game says which moves exist and when each one plays; this file only knows how to play
//! one, and how to chain several into a combo.
//!
//! - `Beat`: a pose offset for one instant of a move. It holds what the third-person figure adds to its joints
//!   (right arm, off arm, torso, head, whole-body lean, lift and bank, a knee bend) and where the first-person view
//!   puts the held item (`view_pos`, `view_rot`), so one move drives both views.
//! - `Key`: a beat at a share of the move's time, with the easing used to arrive there.
//! - `Move`: the keys, the length in seconds, the hit window and the chain window.
//! - `Chain`: a combo player. A press starts the next move of a set; a press late in a move is kept and plays the
//!   next move as soon as this one may chain; a pause past the link time sends the combo back to its first move.
//!   Presses closer together than the input cap are dropped.
//!
//! Weight comes from the easing: a slow wind-up that eases out at the top, a strike that speeds up into the hit,
//! a short hold at the hit (hit-stop, when the game reports a hit), and a recovery that overshoots a hair and settles.

use crate::anim::Joint;

/// How a key is reached from the key before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ease {
    /// Even speed.
    Linear,
    /// Slow in and slow out.
    Smooth,
    /// Starts slow and speeds up: a strike accelerating into its hit.
    In,
    /// Starts fast and slows down: a wind-up settling at its top.
    Out,
    /// Fast, then a small overshoot past the key that settles back: a recovery with weight.
    Back,
}

impl Ease {
    /// The eased share at `t` in 0..=1. Every ease gives 0 at 0 and 1 at 1.
    pub fn at(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Ease::Linear => t,
            Ease::Smooth => t * t * (3.0 - 2.0 * t),
            Ease::In => t * t * t,
            Ease::Out => 1.0 - (1.0 - t) * (1.0 - t) * (1.0 - t),
            Ease::Back => {
                const C1: f32 = 1.2;
                const C3: f32 = C1 + 1.0;
                let u = t - 1.0;
                1.0 + C3 * u * u * u + C1 * u * u
            }
        }
    }
}

/// A pose offset at one instant. Angles in radians, lift in blocks, view offsets in blocks of the first-person
/// view (right, up, forward) and view turns in radians (pitch up, yaw left, roll right).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Beat {
    /// The arm that holds the item.
    pub arm: Joint,
    /// Bend of the holding arm's elbow, added to the figure's own (negative straightens a reach).
    pub elbow: f32,
    /// The other arm.
    pub off: Joint,
    pub torso: Joint,
    pub head: Joint,
    /// Whole-body lean forward, lift up and bank to the left, added to the figure's own.
    pub lean: f32,
    pub lift: f32,
    pub bank: f32,
    /// How far the knees bend into a low stance, 0 none to 1 a deep crouch.
    pub knees: f32,
    /// How far the held item tips at the wrist: 0 points it out of the fist as at rest, about 1.5 lays it along the
    /// arm (a blade at full reach). Negative cocks it back.
    pub wrist: f32,
    /// Turn of the held item about the forearm (0 keeps its grip; a quarter turn lays a blade flat).
    pub grip_roll: f32,
    /// First person: where the held item moves from its rest place, and how it turns.
    pub view_pos: [f32; 3],
    pub view_rot: [f32; 3],
    /// First person: how much the held item grows (positive) or shrinks (negative) about its grip: 0 keeps its size.
    pub view_scale: f32,
}

/// A joint turn for building beats in tables.
pub const fn joint(swing: f32, spread: f32, twist: f32) -> Joint {
    Joint {
        swing,
        spread,
        twist,
        raise: 0.0,
    }
}

/// The rest beat: no offset at all.
pub const REST: Beat = Beat {
    arm: joint(0.0, 0.0, 0.0),
    elbow: 0.0,
    off: joint(0.0, 0.0, 0.0),
    torso: joint(0.0, 0.0, 0.0),
    head: joint(0.0, 0.0, 0.0),
    lean: 0.0,
    lift: 0.0,
    bank: 0.0,
    knees: 0.0,
    wrist: 0.0,
    grip_roll: 0.0,
    view_pos: [0.0; 3],
    view_rot: [0.0; 3],
    view_scale: 0.0,
};

fn mixf(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn mixj(a: Joint, b: Joint, t: f32) -> Joint {
    Joint {
        swing: mixf(a.swing, b.swing, t),
        spread: mixf(a.spread, b.spread, t),
        twist: mixf(a.twist, b.twist, t),
        raise: mixf(a.raise, b.raise, t),
    }
}

fn mix3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        mixf(a[0], b[0], t),
        mixf(a[1], b[1], t),
        mixf(a[2], b[2], t),
    ]
}

impl Beat {
    /// The beat a share `t` of the way from `self` to `b` (unclamped, so an overshooting ease carries past `b`).
    pub fn mix(&self, b: &Beat, t: f32) -> Beat {
        Beat {
            arm: mixj(self.arm, b.arm, t),
            elbow: mixf(self.elbow, b.elbow, t),
            off: mixj(self.off, b.off, t),
            torso: mixj(self.torso, b.torso, t),
            head: mixj(self.head, b.head, t),
            lean: mixf(self.lean, b.lean, t),
            lift: mixf(self.lift, b.lift, t),
            bank: mixf(self.bank, b.bank, t),
            knees: mixf(self.knees, b.knees, t),
            wrist: mixf(self.wrist, b.wrist, t),
            grip_roll: mixf(self.grip_roll, b.grip_roll, t),
            view_pos: mix3(self.view_pos, b.view_pos, t),
            view_rot: mix3(self.view_rot, b.view_rot, t),
            view_scale: mixf(self.view_scale, b.view_scale, t),
        }
    }

    /// This beat scaled toward rest: 1 keeps it, 0 is rest.
    pub fn scaled(&self, k: f32) -> Beat {
        REST.mix(self, k)
    }

    /// The sum of two beats (a carried-over pose fading under a new move).
    pub fn plus(&self, b: &Beat) -> Beat {
        let add = |x: Joint, y: Joint| Joint {
            swing: x.swing + y.swing,
            spread: x.spread + y.spread,
            twist: x.twist + y.twist,
            raise: x.raise + y.raise,
        };
        let add3 = |x: [f32; 3], y: [f32; 3]| [x[0] + y[0], x[1] + y[1], x[2] + y[2]];
        Beat {
            arm: add(self.arm, b.arm),
            elbow: self.elbow + b.elbow,
            off: add(self.off, b.off),
            torso: add(self.torso, b.torso),
            head: add(self.head, b.head),
            lean: self.lean + b.lean,
            lift: self.lift + b.lift,
            bank: self.bank + b.bank,
            knees: self.knees + b.knees,
            wrist: self.wrist + b.wrist,
            grip_roll: self.grip_roll + b.grip_roll,
            view_pos: add3(self.view_pos, b.view_pos),
            view_rot: add3(self.view_rot, b.view_rot),
            view_scale: self.view_scale + b.view_scale,
        }
    }
}

/// One key of a move: the beat reached at share `at` (0..=1) of the move, arrived at with `ease`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Key {
    pub at: f32,
    pub ease: Ease,
    pub beat: Beat,
}

/// One move. The first key should sit at 0 and the last at 1, both near rest, so moves blend into the idle pose.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Move {
    /// Seconds from start to rest.
    pub seconds: f32,
    pub keys: &'static [Key],
    /// The share of the move during which the stroke can hit (start, end).
    pub hit: (f32, f32),
    /// From this share on, a kept press starts the next move of a chain.
    pub chain_from: f32,
    /// A move that waits at this share until `Chain::release` (an air slam holds its dive until the body lands).
    pub hold_at: Option<f32>,
}

impl Move {
    /// The beat at share `t` of the move.
    pub fn sample(&self, t: f32) -> Beat {
        let keys = self.keys;
        let Some(first) = keys.first() else {
            return REST;
        };
        if t <= first.at {
            return first.beat;
        }
        for w in keys.windows(2) {
            let (a, b) = (&w[0], &w[1]);
            if t <= b.at {
                let span = (b.at - a.at).max(1e-6);
                let k = b.ease.at((t - a.at) / span);
                return a.beat.mix(&b.beat, k);
            }
        }
        keys[keys.len() - 1].beat
    }

    /// True while share `t` is inside the hit window.
    pub fn hitting(&self, t: f32) -> bool {
        t >= self.hit.0 && t < self.hit.1
    }
}

/// Seconds a pose carried over from the last move takes to fade under the next one.
const CARRY_SECONDS: f32 = 0.08;

/// What happened in one `Chain::update`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Events {
    /// A move started this frame: its index in the set.
    pub started: Option<usize>,
    /// The hit window of the playing move opened this frame.
    pub hit_open: bool,
    /// The playing move finished this frame.
    pub ended: bool,
}

/// Plays a set of moves as a combo.
#[derive(Clone, Copy, Debug, Default)]
pub struct Chain {
    /// Index of the playing (or last played) move in the set.
    pub step: usize,
    /// Share 0..=1 of the playing move.
    pub t: f32,
    pub playing: bool,
    /// A press was kept for when the playing move may chain.
    kept: bool,
    /// The playing move is held at its `hold_at` share.
    holding: bool,
    /// Seconds since the last move ended (for the link window).
    idle: f32,
    /// Seconds since the last move started (for the input cap).
    since_start: f32,
    /// Seconds of hit-stop left: time stands still in the move.
    stop: f32,
    /// The pose the last move left, fading out under the new one.
    carry: Beat,
    carry_t: f32,
    /// A move began since the last `update` reported one.
    fresh: bool,
    /// `release` came before the move reached its hold, so it does not stop there.
    let_go: bool,
}

impl Chain {
    pub fn new() -> Chain {
        Chain {
            since_start: f32::MAX,
            idle: f32::MAX,
            ..Default::default()
        }
    }

    /// The input was pressed. `set` is the combo, `cap` the fewest seconds between two starts, and `link` the seconds
    /// after a move ends in which a press still continues the combo. Returns the step that will play, if any.
    pub fn press(&mut self, set: &[Move], cap: f32, link: f32) -> Option<usize> {
        if set.is_empty() {
            return None;
        }
        if self.playing {
            self.kept = true;
            return None;
        }
        if self.since_start < cap {
            return None;
        }
        let next = if self.idle <= link {
            (self.step + 1) % set.len()
        } else {
            0
        };
        self.begin(set, next);
        Some(next)
    }

    /// Start move `step` of `set` now, whatever is playing (a context change such as landing into a slam).
    pub fn begin(&mut self, set: &[Move], step: usize) {
        if self.playing {
            self.carry = self.beat(set);
            self.carry_t = CARRY_SECONDS;
        }
        self.step = step.min(set.len().saturating_sub(1));
        self.t = 0.0;
        self.playing = true;
        self.kept = false;
        self.holding = false;
        self.let_go = false;
        self.since_start = 0.0;
        self.idle = 0.0;
        self.fresh = true;
    }

    /// Make the next press start the set over from its first move (the set changed), keeping the input cap.
    pub fn restart_combo(&mut self) {
        self.step = 0;
        self.idle = f32::MAX;
    }

    /// Let a held move go on (a slam's body landed).
    pub fn release(&mut self) {
        if !self.holding {
            self.let_go = true;
        }
        self.holding = false;
    }

    /// Freeze the move for `secs` (hit-stop): the game calls this when a stroke connects.
    pub fn hit_stop(&mut self, secs: f32) {
        self.stop = self.stop.max(secs);
    }

    /// Stop everything at once (the item was put away).
    pub fn cancel(&mut self) {
        *self = Chain {
            step: self.step,
            ..Chain::new()
        };
    }

    /// Advance by `dt` seconds. `cap` is the input cap, as in `press`.
    pub fn update(&mut self, set: &[Move], dt: f32, cap: f32) -> Events {
        let mut ev = Events::default();
        self.since_start = self.since_start.saturating_add_f(dt);
        self.carry_t = (self.carry_t - dt).max(0.0);
        if !self.playing {
            self.idle = self.idle.saturating_add_f(dt);
            return ev;
        }
        let Some(mv) = set.get(self.step) else {
            self.playing = false;
            return ev;
        };
        if self.fresh {
            self.fresh = false;
            ev.started = Some(self.step);
        }
        let mut dt = dt;
        if self.stop > 0.0 {
            let s = self.stop.min(dt);
            self.stop -= s;
            dt -= s;
        }
        let before = self.t;
        if !self.holding {
            self.t += dt / mv.seconds.max(1e-3);
        }
        if let Some(h) = mv.hold_at {
            if before < h && self.t >= h && !self.let_go {
                self.t = h;
                self.holding = true;
            }
        }
        if (before < mv.hit.0 || (before == 0.0 && mv.hit.0 == 0.0)) && self.t >= mv.hit.0 {
            ev.hit_open = true;
        }
        if self.kept && self.t >= mv.chain_from && self.since_start >= cap && set.len() > 1 {
            let next = (self.step + 1) % set.len();
            self.begin(set, next);
            self.fresh = false;
            ev.started = Some(next);
            return ev;
        }
        if self.t >= 1.0 {
            self.t = 1.0;
            self.playing = false;
            self.idle = 0.0;
            ev.ended = true;
            if self.kept && self.since_start >= cap {
                let next = (self.step + 1) % set.len();
                self.begin(set, next);
                self.fresh = false;
                ev.started = Some(next);
            }
        }
        ev
    }

    /// The pose offset to draw now.
    pub fn beat(&self, set: &[Move]) -> Beat {
        let now = match (self.playing, set.get(self.step)) {
            (true, Some(mv)) => mv.sample(self.t),
            _ => REST,
        };
        if self.carry_t > 0.0 {
            let k = Ease::Smooth.at(self.carry_t / CARRY_SECONDS);
            let first = set.get(self.step).map(|m| m.sample(0.0)).unwrap_or(REST);
            // Fade the old pose's difference from the new move's start, so nothing pops.
            let offset = self.carry.plus(&first.scaled(-1.0));
            return now.plus(&offset.scaled(k));
        }
        now
    }

    /// True while the playing move is inside its hit window.
    pub fn hitting(&self, set: &[Move]) -> bool {
        self.playing && set.get(self.step).is_some_and(|m| m.hitting(self.t))
    }

    /// True while a move is held waiting for `release`.
    pub fn holding(&self) -> bool {
        self.holding
    }
}

/// Adds without overflowing past `f32::MAX` (timers that start at "long ago").
trait SatAdd {
    fn saturating_add_f(self, x: f32) -> f32;
}

impl SatAdd for f32 {
    fn saturating_add_f(self, x: f32) -> f32 {
        if self >= f32::MAX - x {
            f32::MAX
        } else {
            self + x
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const UP: Beat = Beat { lift: 1.0, ..REST };

    const KEYS: [Key; 3] = [
        Key {
            at: 0.0,
            ease: Ease::Linear,
            beat: REST,
        },
        Key {
            at: 0.4,
            ease: Ease::In,
            beat: UP,
        },
        Key {
            at: 1.0,
            ease: Ease::Back,
            beat: REST,
        },
    ];

    const MV: Move = Move {
        seconds: 0.4,
        keys: &KEYS,
        hit: (0.3, 0.5),
        chain_from: 0.5,
        hold_at: None,
    };

    #[test]
    fn eases_start_and_end_in_place() {
        for e in [Ease::Linear, Ease::Smooth, Ease::In, Ease::Out, Ease::Back] {
            assert!(e.at(0.0).abs() < 1e-5, "{e:?} at 0");
            assert!((e.at(1.0) - 1.0).abs() < 1e-5, "{e:?} at 1");
        }
        // Back overshoots past the key on the way.
        assert!((0..100).any(|i| Ease::Back.at(i as f32 / 100.0) > 1.0));
        // In is slow to start; Out is fast to start.
        assert!(Ease::In.at(0.3) < 0.1 && Ease::Out.at(0.3) > 0.6);
    }

    #[test]
    fn sample_hits_its_keys() {
        assert_eq!(MV.sample(0.0), REST);
        assert!((MV.sample(0.4).lift - 1.0).abs() < 1e-5);
        assert!(MV.sample(1.0).lift.abs() < 1e-5);
        assert!(
            MV.sample(0.2).lift < 0.5,
            "the strike speeds up into the key"
        );
    }

    fn run(c: &mut Chain, set: &[Move], secs: f32) -> Vec<usize> {
        let mut started = vec![];
        let steps = (secs / 0.01).round() as usize;
        for _ in 0..steps {
            if let Some(s) = c.update(set, 0.01, 0.25).started {
                started.push(s);
            }
        }
        started
    }

    #[test]
    fn combo_links_and_resets() {
        let set = [MV, MV, MV];
        let mut c = Chain::new();
        assert_eq!(c.press(&set, 0.25, 0.45), Some(0));
        run(&mut c, &set, 0.5);
        assert!(!c.playing);
        assert_eq!(
            c.press(&set, 0.25, 0.45),
            Some(1),
            "a quick press continues"
        );
        run(&mut c, &set, 0.5);
        assert_eq!(c.press(&set, 0.25, 0.45), Some(2));
        run(&mut c, &set, 0.5);
        assert_eq!(c.press(&set, 0.25, 0.45), Some(0), "the combo wraps");
        run(&mut c, &set, 1.5);
        assert_eq!(
            c.press(&set, 0.25, 0.45),
            Some(0),
            "a long pause starts over"
        );
    }

    #[test]
    fn kept_press_chains_after_the_cap() {
        let set = [MV, MV];
        let mut c = Chain::new();
        c.press(&set, 0.25, 0.45);
        run(&mut c, &set, 0.05);
        assert_eq!(c.press(&set, 0.25, 0.45), None, "kept, not started");
        let started = run(&mut c, &set, 0.4);
        assert_eq!(started, vec![1]);
        // Pressed at 0.05 s; the move may chain at 0.2 s but the cap holds it to 0.25 s, so 0.2 s have passed since.
        assert!(
            (c.since_start - 0.2).abs() < 0.02,
            "started {} s ago",
            c.since_start
        );
    }

    #[test]
    fn hold_waits_for_release_and_hit_stop_freezes() {
        const HELD: Move = Move {
            hold_at: Some(0.4),
            ..MV
        };
        let set = [HELD];
        let mut c = Chain::new();
        c.press(&set, 0.25, 0.45);
        run(&mut c, &set, 2.0);
        assert!(c.playing && c.holding() && (c.t - 0.4).abs() < 1e-5);
        c.release();
        c.hit_stop(0.05);
        let t0 = c.t;
        c.update(&set, 0.04, 0.25);
        assert_eq!(c.t, t0, "hit-stop holds time still");
        run(&mut c, &set, 0.5);
        assert!(!c.playing);
    }

    #[test]
    fn an_early_release_skips_the_hold() {
        const HELD: Move = Move {
            hold_at: Some(0.4),
            ..MV
        };
        let set = [HELD];
        let mut c = Chain::new();
        c.press(&set, 0.25, 0.45);
        c.update(&set, 0.02, 0.25);
        c.release();
        run(&mut c, &set, 0.6);
        assert!(!c.playing, "landed before the dive: the move plays through");
    }

    #[test]
    fn carried_pose_fades_without_a_pop() {
        let set = [MV, MV];
        let mut c = Chain::new();
        c.press(&set, 0.25, 0.45);
        run(&mut c, &set, 0.16);
        let before = c.beat(&set).lift;
        c.begin(&set, 1);
        let after = c.beat(&set).lift;
        assert!((before - after).abs() < 1e-4, "{before} vs {after}");
        run(&mut c, &set, 0.1);
        assert!(c.beat(&set).lift < before);
    }
}
