//! When feet fall, and what each fall is made of. The app feeds one `Gait` a frame; `Footsteps` answers with the
//! sounds to play, each with its own level and a pan to the left or right foot.
//!
//! What it does, after the footstep mods for the block game this one grew from (see the session log of 12 Dec 2026
//! for the references): feet fall at a cadence that follows the speed, not every N blocks, so a sprint quickens the
//! feet without spacing them out; the first step comes at once when the body starts moving, and a softer scuff when it
//! stops; a step up or down a block is its own footfall; left and right feet alternate across the stereo field; and
//! plants at the legs, water at the feet and worn armour each lay their own sound over the step. A jump pushes off
//! with a step, a jump in mid-air whooshes, and a slide scrapes along the surface.
//!
//! This is pure: no clock, no device, no randomness. The same frames give the same cues.
use super::{brushes, is_reeds, is_water, landed, stepped, surface_of, Sound};
use terrane_core::block::BlockId;
use terrane_core::player::{
    EV_AIR_JUMP, EV_JUMP, EV_LAND, EV_MANTLE, EV_SLIDE_START, SPRINT_SPEED, WALK_SPEED,
};

/// One frame of the body, as the footsteps need it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Gait {
    /// Seconds since the last frame.
    pub dt: f32,
    /// Speed across the ground, in blocks a second.
    pub speed: f32,
    pub on_ground: bool,
    /// Creative fly or Spectator: no feet are heard.
    pub flying: bool,
    pub crouching: bool,
    pub sliding: bool,
    /// The height of the feet, to hear a step up or down a block.
    pub feet_y: f32,
    /// The body's events this frame (`terrane_core::player::EV_*`).
    pub events: u32,
    /// How fast the body was falling when it landed, in blocks a second (with `EV_LAND`).
    pub land_speed: f32,
    /// The block under the feet.
    pub ground: BlockId,
    /// The block the feet stand in (air, a plant, water).
    pub at_feet: BlockId,
    /// How much armour is worn, 0 (none) to 1 (all four pieces).
    pub armour: f32,
    /// The foot is in a rain puddle (the weather's puddle query): adds a small splash to the step.
    pub puddle: bool,
}

/// One sound to play: the sound, its level against the World slider (1 is as made), and its pan from -1 (left) to 1
/// (right).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cue {
    pub sound: Sound,
    pub gain: f32,
    pub pan: f32,
}

/// Steps a second at a walk and at a full sprint, and while crouching.
const CADENCE_WALK: f32 = 2.1;
const CADENCE_SPRINT: f32 = 2.8;
const CADENCE_CROUCH: f32 = 1.5;
/// Below this speed the body counts as standing still.
const MOVING: f32 = 0.6;
/// How far apart the feet sound in the stereo field.
const FOOT_PAN: f32 = 0.14;
/// A fall of this many blocks a second lands at full force.
const LAND_FULL: f32 = 30.0;
/// A slide re-scrapes this often, so a long slide keeps sounding.
const SLIDE_EVERY: f32 = 0.42;

/// The footstep state of one body.
#[derive(Clone, Debug, Default)]
pub struct Footsteps {
    /// How far through the current stride, 0 to 1. A step falls at 1.
    phase: f32,
    /// Which foot falls next: false left, true right.
    right: bool,
    /// Footfalls so far, to vary one step from the next (a puddle step's weight).
    falls: u32,
    /// Seconds the body has been moving, and since the last footfall.
    moving_for: f32,
    since_step: f32,
    /// Last frame's state, to see a stop, a step up and a slide going on.
    was_moving: bool,
    was_grounded: bool,
    last_feet_y: Option<f32>,
    slide_for: f32,
}

impl Footsteps {
    pub fn new() -> Self {
        Self::default()
    }

    /// Reads one frame and pushes the sounds it makes onto `out`.
    pub fn update(&mut self, g: &Gait, out: &mut Vec<Cue>) {
        self.since_step += g.dt;
        let last_y = self.last_feet_y.replace(g.feet_y);
        let grounded_both = g.on_ground && self.was_grounded;
        self.was_grounded = g.on_ground;
        if g.flying {
            self.was_moving = false;
            self.phase = 0.0;
            return;
        }
        let run = ((g.speed - WALK_SPEED) / (SPRINT_SPEED - WALK_SPEED)).clamp(0.0, 1.0);
        // A crouch is 0, a walk about 0.4, a full sprint 1.
        let loud = if g.crouching { 0.0 } else { 0.35 + 0.65 * run };

        if g.events & EV_LAND != 0 {
            let force = (g.land_speed / LAND_FULL).clamp(0.1, 1.0);
            if let Some(sound) = landed(g.ground, force) {
                out.push(Cue {
                    sound,
                    gain: 1.0,
                    pan: 0.0,
                });
            }
            self.layers(g, 0.6 + 0.4 * force, 0.0, true, out);
            // Both feet came down: the next stride starts over.
            self.phase = 0.0;
            self.since_step = 0.0;
        }
        if g.events & EV_JUMP != 0 {
            // The push-off: a firm step on the ground being left.
            self.foot(g, 0.7, out);
        }
        if g.events & EV_AIR_JUMP != 0 {
            out.push(Cue {
                sound: Sound::Whoosh,
                gain: 1.0,
                pan: 0.0,
            });
        }
        if g.events & EV_MANTLE != 0 {
            // Hands and a knee on the ledge: a soft step and the body's swish.
            self.foot(g, 0.3, out);
            out.push(Cue {
                sound: Sound::Whoosh,
                gain: 0.6,
                pan: 0.0,
            });
        }

        if g.sliding && g.on_ground {
            if g.events & EV_SLIDE_START != 0 || self.slide_for >= SLIDE_EVERY {
                self.slide_for = 0.0;
                if let Some(surface) = surface_of(g.ground) {
                    out.push(Cue {
                        sound: Sound::Slide(surface),
                        gain: 1.0,
                        pan: 0.0,
                    });
                }
            }
            self.slide_for += g.dt;
            self.was_moving = false;
            return;
        }
        self.slide_for = SLIDE_EVERY;

        let moving = g.on_ground && g.speed > MOVING;
        // A step up or down a block while on the ground (a stair, a slab, a ledge walked off and caught): a footfall.
        if let Some(y) = last_y {
            let rise = g.feet_y - y;
            if grounded_both && (0.3..1.3).contains(&rise.abs()) && self.since_step > 0.12 {
                self.foot(g, (loud + if rise > 0.0 { 0.2 } else { 0.1 }).min(1.0), out);
                self.phase = 0.0;
            }
        }
        if moving {
            if !self.was_moving {
                // Starting off: the first foot comes almost at once, not a whole stride later.
                self.phase = self.phase.max(0.8);
                self.moving_for = 0.0;
            }
            self.moving_for += g.dt;
            let cadence = if g.crouching {
                CADENCE_CROUCH
            } else {
                CADENCE_WALK + (CADENCE_SPRINT - CADENCE_WALK) * run
            };
            // Shuffling at a fraction of walking speed: the feet slow too.
            let slow = (g.speed / (0.5 * WALK_SPEED)).clamp(0.4, 1.0);
            self.phase += cadence * slow * g.dt;
            if self.phase >= 1.0 {
                self.phase -= 1.0;
                self.foot(g, loud, out);
            }
        } else if self.was_moving && g.on_ground && self.moving_for > 0.3 && self.since_step > 0.18
        {
            // Stopping: the trailing foot comes down beside the other, softer.
            self.foot(g, (loud * 0.5).min(0.3), out);
            self.phase = 0.0;
        } else if !moving {
            self.phase = 0.0;
        }
        self.was_moving = moving;
    }

    /// One foot falls at `loud`: the step on the ground under it, then its layers, panned to that foot.
    fn foot(&mut self, g: &Gait, loud: f32, out: &mut Vec<Cue>) {
        let pan = if self.right { FOOT_PAN } else { -FOOT_PAN };
        self.right = !self.right;
        self.since_step = 0.0;
        self.falls = self.falls.wrapping_add(1);
        let wading = is_water(g.at_feet);
        let puddle = g.puddle && !wading;
        if let Some(sound) = stepped(g.ground, loud) {
            // Under water the step itself is muffled: most of what is heard is the slosh. In a puddle the ground is
            // only a dull heel under the splash.
            let gain = if wading {
                0.5
            } else if puddle {
                0.3
            } else {
                1.0
            };
            out.push(Cue { sound, gain, pan });
        }
        let weight = 0.5 + 0.5 * loud;
        if puddle {
            // Every step in a puddle is a wet one, never quite the same weight twice (with the clip's own variants).
            let jitter = [1.0, 0.86, 0.95, 0.8, 0.92][(self.falls % 5) as usize];
            out.push(Cue {
                sound: Sound::Puddle,
                gain: 1.2 * weight * jitter,
                pan,
            });
        }
        self.layers(g, weight, pan, false, out);
    }

    /// The layers over a footfall or a landing: plants at the legs, water at the feet, armour on the body. A puddle
    /// splash is here only for a landing (`land`); a step's own puddle splash is in `foot`.
    fn layers(&self, g: &Gait, weight: f32, pan: f32, land: bool, out: &mut Vec<Cue>) {
        if brushes(g.at_feet) {
            // Fallen leaves and blossom have their own scuff; every other plant is a soft brush.
            let sound = if is_reeds(g.at_feet) {
                Sound::Reeds
            } else if super::is_litter(g.at_feet) {
                Sound::Litter
            } else if super::is_petals(g.at_feet) {
                Sound::Petals
            } else {
                Sound::Brush
            };
            out.push(Cue {
                sound,
                gain: 0.8 * weight,
                pan,
            });
        }
        if is_water(g.at_feet) {
            out.push(Cue {
                sound: Sound::Wade,
                gain: weight,
                pan,
            });
        } else if g.puddle && land {
            out.push(Cue {
                sound: Sound::Puddle,
                gain: 1.3 * weight,
                pan,
            });
        }
        if g.armour > 0.0 {
            out.push(Cue {
                sound: Sound::Jingle,
                gain: (0.35 + 0.65 * g.armour) * weight,
                pan: -pan * 0.5,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blocks::DEFS;
    use crate::sound::Surface;
    use terrane_core::block::AIR;

    fn id(name: &str) -> BlockId {
        DEFS.iter().position(|d| d.name == name).expect("a block") as BlockId
    }

    fn walk(speed: f32) -> Gait {
        Gait {
            dt: 1.0 / 60.0,
            speed,
            on_ground: true,
            ground: id("grass"),
            at_feet: AIR,
            ..Gait::default()
        }
    }

    /// Runs `secs` of frames of `g` and returns every cue.
    fn run(f: &mut Footsteps, g: Gait, secs: f32) -> Vec<Cue> {
        let mut out = Vec::new();
        for _ in 0..(secs / g.dt) as usize {
            f.update(&g, &mut out);
        }
        out
    }

    fn steps(cues: &[Cue]) -> usize {
        cues.iter()
            .filter(|c| matches!(c.sound, Sound::Step { .. }))
            .count()
    }

    #[test]
    fn walking_steps_about_twice_a_second_and_sprinting_faster() {
        let walking = steps(&run(&mut Footsteps::new(), walk(WALK_SPEED), 10.0));
        let sprinting = steps(&run(&mut Footsteps::new(), walk(SPRINT_SPEED), 10.0));
        assert!((19..=23).contains(&walking), "{walking} steps in 10 s");
        assert!(sprinting > walking + 4, "{sprinting} vs {walking}");
    }

    #[test]
    fn the_first_step_comes_at_once_and_feet_alternate() {
        let cues = run(&mut Footsteps::new(), walk(WALK_SPEED), 0.15);
        assert_eq!(steps(&cues), 1, "a step within 0.15 s of starting");
        let cues = run(&mut Footsteps::new(), walk(WALK_SPEED), 2.0);
        let pans: Vec<f32> = cues.iter().map(|c| c.pan).collect();
        assert!(pans.windows(2).all(|w| w[0] == -w[1]), "{pans:?}");
    }

    #[test]
    fn stopping_scuffs_once_and_standing_is_silent() {
        let mut f = Footsteps::new();
        run(&mut f, walk(WALK_SPEED), 1.37);
        let stop = run(&mut f, walk(0.0), 0.05);
        assert_eq!(steps(&stop), 1, "one scuff on stopping");
        assert!(run(&mut f, walk(0.0), 3.0).is_empty());
    }

    #[test]
    fn flying_is_silent_and_a_step_up_is_heard() {
        let mut g = walk(WALK_SPEED);
        g.flying = true;
        assert!(run(&mut Footsteps::new(), g, 3.0).is_empty());
        let mut f = Footsteps::new();
        let mut still = walk(0.0);
        run(&mut f, still, 0.5);
        still.feet_y = 1.0;
        let mut out = Vec::new();
        f.update(&still, &mut out);
        assert_eq!(steps(&out), 1, "a step up a block");
    }

    #[test]
    fn layers_follow_plants_water_and_armour() {
        let mut g = walk(WALK_SPEED);
        g.at_feet = id("tall_grass");
        g.armour = 0.5;
        let cues = run(&mut Footsteps::new(), g, 0.15);
        assert!(cues.iter().any(|c| c.sound == Sound::Brush));
        assert!(cues.iter().any(|c| c.sound == Sound::Jingle));
        g.at_feet = id("water");
        g.armour = 0.0;
        let cues = run(&mut Footsteps::new(), g, 0.15);
        assert!(cues.iter().any(|c| c.sound == Sound::Wade));
        // A puddle adds its own small splash, and deep water wins over it.
        assert!(!cues.iter().any(|c| c.sound == Sound::Puddle));
        g.at_feet = AIR;
        g.puddle = true;
        let cues = run(&mut Footsteps::new(), g, 0.15);
        assert!(cues.iter().any(|c| c.sound == Sound::Puddle));
    }

    #[test]
    fn every_step_in_a_puddle_is_wet_and_varies() {
        let mut g = walk(WALK_SPEED);
        g.puddle = true;
        let cues = run(&mut Footsteps::new(), g, 4.0);
        let wet: Vec<f32> = cues
            .iter()
            .filter(|c| c.sound == Sound::Puddle)
            .map(|c| c.gain)
            .collect();
        assert_eq!(wet.len(), steps(&cues), "one splash per step");
        assert!(wet.len() >= 6);
        assert!(
            wet.windows(2).any(|w| w[0] != w[1]),
            "weights vary: {wet:?}"
        );
        // The dry ground step is pushed well under the splash.
        let dry = cues
            .iter()
            .find(|c| matches!(c.sound, Sound::Step { .. }))
            .unwrap();
        assert!(dry.gain < 0.5);
        assert!(!cues.iter().any(|c| c.sound == Sound::Jingle));
    }

    #[test]
    fn a_landing_jump_and_slide_make_their_sounds() {
        let mut g = walk(0.0);
        g.events = EV_LAND;
        g.land_speed = 20.0;
        let mut out = Vec::new();
        Footsteps::new().update(&g, &mut out);
        assert!(
            matches!(out[0].sound, Sound::Land { surface: Surface::Grass, force } if force > 0.5)
        );
        g.events = EV_AIR_JUMP;
        out.clear();
        Footsteps::new().update(&g, &mut out);
        assert_eq!(out[0].sound, Sound::Whoosh);
        g.events = EV_SLIDE_START;
        g.sliding = true;
        out.clear();
        Footsteps::new().update(&g, &mut out);
        assert_eq!(out[0].sound, Sound::Slide(Surface::Grass));
    }
}
