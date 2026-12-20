//! Villager poses, worked out each frame from what the villager is doing. All procedural: a gait set by the stride, a
//! breathing idle with weight shifts, a dozen small gestures (stretch, scratch the head, arms crossed, hands on hips,
//! yawn, look about, dust off the apron, check the sky), a wave and a talking pose, a run with flailing arms when
//! frightened, lying in bed, and one working motion per trade.
//!
//! Signs (from `terrane_app::actor::Model::joints`): a positive `swing` turns a hanging limb forward; a positive head
//! `twist` turns the face to the figure's left; `spread` turns a limb out from the body on either side.
use super::Job;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use terrane_core::anim::{Joint, Pose, ARM_L, ARM_R, HEAD, HIPS, JOINTS, LEG_L, LEG_R, TORSO};

/// A short gesture played while standing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gesture {
    /// Head turns slowly one way, then the other.
    LookAbout,
    /// Both arms up and back, the body arching.
    Stretch,
    /// Right hand up to the back of the head.
    ScratchHead,
    /// Arms folded across the chest, weight on one leg.
    ArmsCrossed,
    /// Fists on the hips, chest out.
    HandsOnHips,
    /// A hand to the mouth, head back.
    Yawn,
    /// Pats down the front: dust off.
    DustOff,
    /// Hand over the brow, looking up at the sky.
    SkyCheck,
    /// Rocks heel to toe, hands behind the back.
    Rock,
    /// Taps a foot.
    FootTap,
    // ---- A trade's own idle gestures (`Gesture::of_job`), and the two halves of a chat (`Chat`, `Listen`) ----
    /// Grower: bends over the crop, a hand brushing the heads, a nod.
    CheckCrop,
    /// Cook, Smokehand: tidies the goods in front, a pat on a loaf, a step back to look.
    Restock,
    /// Smiths, Weaver, Fletcher: holds a piece up to the light and turns it.
    Inspect,
    /// Carpenter, Mason: measures with spread hands, looks, nods.
    Measure,
    /// Lorekeeper, Wayfinder: a page held low, eyes down, a finger run along the line.
    Peruse,
    /// Hearthseer: an open palm held out, watched, head tilted.
    Palm,
    /// Talks to a neighbour: hands move with the words, in turns with `Listen`.
    Chat,
    /// Listens to a neighbour: nods, arms folded, in turns with `Chat`.
    Listen,
}

impl Gesture {
    pub const ALL: [Gesture; 10] = [
        Gesture::LookAbout,
        Gesture::Stretch,
        Gesture::ScratchHead,
        Gesture::ArmsCrossed,
        Gesture::HandsOnHips,
        Gesture::Yawn,
        Gesture::DustOff,
        Gesture::SkyCheck,
        Gesture::Rock,
        Gesture::FootTap,
    ];

    /// How long the gesture plays, seconds.
    pub fn length(self) -> f32 {
        match self {
            Gesture::LookAbout => 4.0,
            Gesture::Stretch => 2.6,
            Gesture::ScratchHead => 2.2,
            Gesture::ArmsCrossed => 6.0,
            Gesture::HandsOnHips => 5.0,
            Gesture::Yawn => 2.4,
            Gesture::DustOff => 1.8,
            Gesture::SkyCheck => 3.0,
            Gesture::Rock => 4.0,
            Gesture::FootTap => 3.0,
            Gesture::CheckCrop => 4.5,
            Gesture::Restock => 5.0,
            Gesture::Inspect => 4.5,
            Gesture::Measure => 4.0,
            Gesture::Peruse => 6.0,
            Gesture::Palm => 4.0,
            Gesture::Chat | Gesture::Listen => CHAT_TIME,
        }
    }

    /// The gesture that belongs to a trade, if it has one (the Angler and the Wanderer keep the common set).
    pub fn of_job(job: Job) -> Option<Gesture> {
        Some(match job {
            Job::Grower => Gesture::CheckCrop,
            Job::Cook | Job::Smokehand => Gesture::Restock,
            Job::Smelter
            | Job::Armourer
            | Job::Toolwright
            | Job::Bladewright
            | Job::Weaver
            | Job::Fletcher => Gesture::Inspect,
            Job::Carpenter | Job::Mason => Gesture::Measure,
            Job::Lorekeeper | Job::Wayfinder => Gesture::Peruse,
            Job::Hearthseer => Gesture::Palm,
            Job::Angler | Job::Wanderer => return None,
        })
    }
}

/// How long a chat between two villagers lasts, seconds (both halves play it).
pub const CHAT_TIME: f32 = 9.0;

/// What the body is doing, for the pose.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Doing {
    /// Standing (with a gesture playing, or none), walking or running: the gait comes from `speed`.
    Stand(Option<(Gesture, f32)>),
    /// Waving at the player, 0 to 1 through the wave.
    Wave(f32),
    /// Talking with the player: hands move with the words.
    Talk,
    /// Working at the trade's block; the clock drives the motion.
    Work,
    /// Running from danger, arms up.
    Flee,
    /// Lying in bed asleep.
    Sleep,
    /// Sitting (a bench, a stool).
    Sit,
    /// Changing clothes for a new trade, 0 to 1: a hop and a full spin with the arms flung out, a puff at the middle.
    Change(f32),
}

/// Everything the pose needs.
#[derive(Clone, Copy, Debug)]
pub struct Act {
    pub job: Job,
    pub doing: Doing,
    pub facing: f32,
    /// Stride phase in radians (advances with the distance walked).
    pub phase: f32,
    /// Horizontal speed, blocks per second.
    pub speed: f32,
    /// The clock, seconds.
    pub time: f32,
    /// 0 to 1, fixed per villager: staggers breathing and glances so a crowd never moves in step.
    pub seed: f32,
    /// Head turn toward something (radians, positive to the left) and head tilt (positive up).
    pub look: [f32; 2],
    /// 0 to 1: a flinch, eased out after a fright.
    pub startle: f32,
}

/// Walking speed the gait is scaled to, blocks per second.
pub const WALK: f32 = 1.6;
/// Running speed (fleeing), blocks per second.
pub const RUN: f32 = 4.2;

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// In and out: rises over the first `edge` of 0..1, holds, falls over the last `edge`.
fn envelope(u: f32, edge: f32) -> f32 {
    smooth(u / edge).min(smooth((1.0 - u) / edge))
}

/// The pose for `a`.
pub fn pose(a: &Act) -> Pose {
    let mut p = Pose {
        facing: a.facing,
        ..Pose::default()
    };
    let mut j = [Joint::default(); JOINTS];
    let t = a.time + a.seed * 37.0;

    if a.doing == Doing::Sleep {
        // On the back, arms at the sides, slow breathing. The figure is laid flat by `lean`; the bed's height is the
        // sim's business (it sets the feet).
        p.lean = -FRAC_PI_2;
        let breathe = (t * 1.1).sin();
        j[TORSO].swing = 0.03 * breathe;
        j[HEAD].swing = 0.1;
        j[HEAD].twist = 0.25 * (a.seed - 0.5);
        j[ARM_L].spread = 0.06;
        j[ARM_R].spread = 0.06;
        p.joints = j;
        return p;
    }

    if a.doing == Doing::Sit {
        j[LEG_L].swing = FRAC_PI_2;
        j[LEG_R].swing = FRAC_PI_2;
        p.lift = -0.5;
        j[ARM_L].swing = 0.45;
        j[ARM_R].swing = 0.45;
        j[ARM_L].spread = -0.1;
        j[ARM_R].spread = -0.1;
        let breathe = (t * 2.0).sin();
        j[TORSO].swing = 0.03 * breathe + 0.04;
        j[HEAD].swing = -0.03 * breathe;
        j[HEAD].twist = a.look[0];
        p.joints = j;
        return p;
    }

    // ---- Gait ----
    let running = a.doing == Doing::Flee;
    let stride = (a.speed / WALK).clamp(0.0, 2.6);
    let g = stride.min(1.0);
    let idle = 1.0 - g;
    let amp = if running { 0.75 } else { 0.45 } * stride.min(1.6);
    let s = a.phase.sin();
    j[LEG_L].swing = s * amp;
    j[LEG_R].swing = -s * amp;
    // The leg in the air draws its foot up.
    j[LEG_L].raise = (-a.phase.cos()).max(0.0) * 0.6 * g;
    j[LEG_R].raise = a.phase.cos().max(0.0) * 0.6 * g;
    j[ARM_L].swing = -s * amp * 0.8;
    j[ARM_R].swing = s * amp * 0.8;
    j[HIPS].twist = -s * 0.08 * g;
    j[TORSO].twist = s * 0.12 * g;
    j[HEAD].twist = -s * 0.08 * g;
    p.lift = (a.phase * 2.0).sin().abs() * 0.035 * g;
    p.lean = 0.05 * g + if running { 0.16 } else { 0.0 };
    if running {
        p.lift *= 1.8;
    }

    // ---- Idle life: breathing, weight shift, arms out a touch, a glance now and then ----
    let breathe = (t * 2.1).sin();
    j[TORSO].swing += 0.025 * breathe * idle;
    j[HEAD].swing += -0.03 * breathe * idle;
    j[ARM_L].spread += 0.06 + 0.02 * breathe * idle;
    j[ARM_R].spread += 0.06 + 0.02 * breathe * idle;
    let shift = (t * 0.41).sin() * idle;
    p.bank += 0.035 * shift;
    j[LEG_L].raise += (-shift).max(0.0) * 0.25;
    j[LEG_R].raise += shift.max(0.0) * 0.25;
    j[HEAD].twist += 0.07 * (t * 0.47).sin() * idle;

    // ---- What it is doing ----
    match a.doing {
        Doing::Stand(Some((gesture, u))) => gesture_pose(&mut j, &mut p, gesture, u, t, idle),
        Doing::Wave(u) => {
            let e = envelope(u, 0.22);
            j[ARM_R].swing = mix(j[ARM_R].swing, 2.75, e);
            j[ARM_R].spread = mix(j[ARM_R].spread, 0.35 + 0.32 * (u * 15.0).sin(), e);
            j[HEAD].swing += 0.1 * e;
            j[TORSO].twist += -0.1 * e;
            p.bank += -0.04 * e;
        }
        Doing::Talk => {
            // Hands rise and turn with the words; the head nods.
            let beat = (t * 3.4).sin();
            let beat2 = (t * 2.3 + 1.0).sin();
            j[ARM_L].swing = 0.55 + 0.25 * beat.max(0.0);
            j[ARM_R].swing = 0.6 + 0.3 * beat2.max(0.0);
            j[ARM_L].spread = 0.18 + 0.12 * beat2;
            j[ARM_R].spread = 0.18 + 0.1 * beat;
            j[HEAD].swing += 0.06 * (t * 4.1).sin();
            j[TORSO].twist += 0.05 * beat2;
        }
        Doing::Flee => {
            // Arms up and flapping, head back, looking over a shoulder.
            j[ARM_L].swing = 2.2 + 0.4 * (a.phase * 2.0).sin();
            j[ARM_R].swing = 2.2 - 0.4 * (a.phase * 2.0).sin();
            j[ARM_L].spread = 0.5;
            j[ARM_R].spread = 0.5;
            j[HEAD].swing += 0.15;
            j[HEAD].twist += 0.5 * (t * 1.3).sin();
        }
        Doing::Work => work_pose(&mut j, &mut p, a.job, t),
        Doing::Change(u) => {
            // Two turns over the change, fastest in the middle, a crouch then a hop, arms out like a twirl.
            let spin = smooth(u);
            p.facing += spin * TAU * 2.0;
            let e = envelope(u, 0.25);
            let hop = (u * PI).sin();
            p.lift += 0.18 * hop * hop;
            p.squash = 1.0 - 0.12 * (1.0 - hop) * e + 0.06 * hop;
            for a in [ARM_L, ARM_R] {
                j[a].swing = mix(j[a].swing, 0.4, e);
                j[a].spread = mix(j[a].spread, 1.25, e);
            }
            j[LEG_L].raise += 0.6 * hop;
            j[HEAD].swing += 0.2 * e;
        }
        _ => {}
    }

    // Head toward what it is looking at (the player, a neighbour), on top of whatever the body does.
    let look_w = if matches!(a.doing, Doing::Work | Doing::Flee) {
        0.35
    } else {
        1.0
    };
    j[HEAD].twist += a.look[0].clamp(-1.15, 1.15) * look_w;
    j[TORSO].twist += a.look[0].clamp(-1.15, 1.15) * 0.18 * look_w;
    j[HEAD].swing += -a.look[1].clamp(-0.5, 0.6) * look_w;

    // A fright: the body jerks back, shoulders up.
    if a.startle > 0.0 {
        let k = a.startle;
        p.lean -= 0.18 * k;
        j[ARM_L].spread += 0.4 * k;
        j[ARM_R].spread += 0.4 * k;
        j[ARM_L].swing += 0.5 * k;
        j[ARM_R].swing += 0.5 * k;
        j[HEAD].swing -= 0.2 * k;
    }
    p.joints = j;
    p
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn gesture_pose(j: &mut [Joint; JOINTS], p: &mut Pose, g: Gesture, u: f32, t: f32, idle: f32) {
    let e = envelope(u, 0.2) * idle;
    if e <= 0.0 {
        return;
    }
    match g {
        Gesture::LookAbout => {
            // Left, hold, right, hold, back.
            let k = (u * TAU).sin();
            j[HEAD].twist += 0.85 * k * e;
            j[TORSO].twist += 0.15 * k * e;
            j[HEAD].swing += 0.08 * e;
        }
        Gesture::Stretch => {
            let up = smooth((u - 0.1) / 0.35).min(smooth((0.95 - u) / 0.3)) * idle;
            for a in [ARM_L, ARM_R] {
                j[a].swing = mix(j[a].swing, PI * 0.92, up);
                j[a].spread = mix(j[a].spread, 0.25, up);
            }
            j[TORSO].swing -= 0.16 * up;
            j[HEAD].swing += 0.25 * up;
            p.lift += 0.02 * up;
        }
        Gesture::ScratchHead => {
            j[ARM_R].swing = mix(j[ARM_R].swing, 2.5, e);
            j[ARM_R].spread = mix(j[ARM_R].spread, 0.75 + 0.08 * (t * 14.0).sin(), e);
            j[ARM_R].twist = 0.4 * e;
            j[HEAD].swing += -0.15 * e;
            j[HEAD].twist += -0.2 * e;
        }
        Gesture::ArmsCrossed => {
            for (a, s) in [(ARM_L, 1.0), (ARM_R, 1.0)] {
                j[a].swing = mix(j[a].swing, 1.25, e);
                j[a].spread = mix(j[a].spread, -0.65 * s, e);
            }
            p.bank += 0.04 * e;
            j[LEG_R].raise += 0.3 * e;
            j[HEAD].twist += 0.15 * (t * 0.6).sin() * e;
        }
        Gesture::HandsOnHips => {
            for a in [ARM_L, ARM_R] {
                j[a].swing = mix(j[a].swing, -0.25, e);
                j[a].spread = mix(j[a].spread, 0.62, e);
            }
            j[TORSO].swing -= 0.05 * e;
            j[HEAD].swing += 0.08 * e;
        }
        Gesture::Yawn => {
            let peak = envelope(((u - 0.2) / 0.6).clamp(0.0, 1.0), 0.3) * idle;
            j[ARM_L].swing = mix(j[ARM_L].swing, 2.1, peak);
            j[ARM_L].spread = mix(j[ARM_L].spread, -0.5, peak);
            j[HEAD].swing += 0.35 * peak;
            j[TORSO].swing -= 0.08 * peak;
        }
        Gesture::DustOff => {
            let pat = (u * 22.0).sin();
            for a in [ARM_L, ARM_R] {
                j[a].swing = mix(j[a].swing, 0.55 + 0.25 * pat, e);
                j[a].spread = mix(j[a].spread, -0.15, e);
            }
            j[HEAD].swing += -0.3 * e;
            j[TORSO].swing += 0.12 * e;
        }
        Gesture::SkyCheck => {
            j[ARM_R].swing = mix(j[ARM_R].swing, 2.55, e);
            j[ARM_R].spread = mix(j[ARM_R].spread, -0.35, e);
            j[HEAD].swing += 0.45 * e;
            j[HEAD].twist += 0.3 * (u * PI).sin() * e;
        }
        Gesture::Rock => {
            for a in [ARM_L, ARM_R] {
                j[a].swing = mix(j[a].swing, -0.45, e);
                j[a].spread = mix(j[a].spread, -0.25, e);
            }
            p.lean += 0.06 * (t * 2.6).sin() * e;
            p.lift += 0.02 * (t * 2.6).sin().max(0.0) * e;
        }
        Gesture::CheckCrop => {
            let down = envelope(u, 0.25) * idle;
            p.lean += 0.34 * down;
            j[HEAD].swing += 0.2 * down;
            j[ARM_R].swing = mix(j[ARM_R].swing, 0.9, down);
            j[ARM_R].spread = mix(j[ARM_R].spread, 0.12 + 0.1 * (t * 1.4).sin(), down);
            j[ARM_L].swing = mix(j[ARM_L].swing, -0.3, down);
            j[HEAD].twist += 0.2 * (t * 0.9).sin() * down;
            // A nod at the end: it is good.
            j[HEAD].swing += 0.18 * (smooth((u - 0.7) / 0.1) - smooth((u - 0.9) / 0.1)) * idle;
        }
        Gesture::Restock => {
            let r = (t * 1.5).sin();
            for (a, s) in [(ARM_L, 1.0f32), (ARM_R, -1.0)] {
                j[a].swing = mix(j[a].swing, 1.15 + 0.18 * r * s, e);
                j[a].spread = mix(j[a].spread, 0.1, e);
            }
            j[HEAD].swing += 0.22 * e;
            j[TORSO].twist += 0.1 * (t * 0.75).sin() * e;
            p.lean += 0.06 * e;
        }
        Gesture::Inspect => {
            let up = envelope(u, 0.3) * idle;
            j[ARM_R].swing = mix(j[ARM_R].swing, 1.75, up);
            j[ARM_R].spread = mix(j[ARM_R].spread, 0.3, up);
            j[ARM_R].twist = 0.9 * (t * 1.1).sin() * up;
            j[ARM_L].swing = mix(j[ARM_L].swing, 0.6, up);
            j[HEAD].swing += 0.12 * up;
            j[HEAD].twist += -0.25 * up;
        }
        Gesture::Measure => {
            let w = smooth((u - 0.15) / 0.2).min(smooth((0.85 - u) / 0.15)) * idle;
            let narrow = 0.22 + 0.2 * (u * PI * 2.0).sin().abs();
            for a in [ARM_L, ARM_R] {
                j[a].swing = mix(j[a].swing, 1.35, w);
                j[a].spread = mix(j[a].spread, narrow, w);
            }
            j[HEAD].swing += 0.1 * w;
            j[HEAD].twist += 0.18 * (u * TAU).sin() * w;
        }
        Gesture::Peruse => {
            for a in [ARM_L, ARM_R] {
                j[a].swing = mix(j[a].swing, 1.05, e);
                j[a].spread = mix(j[a].spread, -0.2, e);
            }
            j[ARM_R].swing += 0.05 * (t * 0.9).sin() * e;
            j[HEAD].swing += 0.42 * e;
            j[HEAD].twist += 0.12 * (t * 0.5).sin() * e;
        }
        Gesture::Palm => {
            j[ARM_R].swing = mix(j[ARM_R].swing, 1.4, e);
            j[ARM_R].spread = mix(j[ARM_R].spread, 0.35, e);
            j[ARM_R].twist = 0.3 * e;
            j[HEAD].swing += 0.3 * e;
            j[HEAD].twist += -0.2 * e;
            p.lift += 0.01 * (t * 2.0).sin() * e;
        }
        Gesture::Chat | Gesture::Listen => {
            // Two halves of a talk: the speaker's share swells and fades across the chat, the listener has the rest.
            let said = (0.5 + 0.5 * (u * TAU * 1.5).sin()).powf(0.7);
            let mine = if g == Gesture::Chat { said } else { 1.0 - said };
            let k = e * mine;
            let hold = e * (1.0 - mine);
            for (a, s) in [(ARM_L, 1.0f32), (ARM_R, -1.0)] {
                j[a].swing = mix(j[a].swing, 1.1 + 0.4 * (t * 3.1 + s).sin(), k);
                j[a].spread = mix(j[a].spread, 0.3 + 0.1 * (t * 2.3).sin(), k);
                // Listening: arms folded.
                j[a].swing = mix(j[a].swing, 1.25, hold * 0.8);
                j[a].spread = mix(j[a].spread, -0.65, hold * 0.8);
            }
            j[HEAD].swing += 0.07 * (t * 2.6).sin() * k + 0.18 * (t * 1.8).sin().max(0.0) * hold;
            j[HEAD].twist += 0.1 * (t * 1.3).sin() * k;
            j[TORSO].twist += 0.06 * (t * 1.1).sin() * k;
        }
        Gesture::FootTap => {
            let tap = (t * 9.0).sin().max(0.0);
            j[LEG_R].swing += 0.12 * e;
            j[LEG_R].raise += 0.5 * tap * e;
            for a in [ARM_L, ARM_R] {
                j[a].swing = mix(j[a].swing, -0.25, e);
                j[a].spread = mix(j[a].spread, 0.6, e);
            }
            j[HEAD].twist += 0.25 * (t * 0.8).sin() * e;
        }
    }
}

/// A trade's working motion at its block, looped on the clock.
fn work_pose(j: &mut [Joint; JOINTS], p: &mut Pose, job: Job, t: f32) {
    // Shared: lean in toward the block a little, eyes down.
    p.lean += 0.08;
    j[HEAD].swing -= 0.25;
    match job {
        // Hammer: right arm up, then down hard, a beat between blows.
        Job::Toolwright | Job::Armourer => {
            let c = (t * 1.6).fract();
            let up = if c < 0.55 {
                smooth(c / 0.55)
            } else {
                1.0 - smooth((c - 0.55) / 0.12)
            };
            j[ARM_R].swing = 0.7 + 1.9 * up;
            j[ARM_R].spread = 0.12;
            j[ARM_L].swing = 0.75;
            j[ARM_L].spread = -0.2;
            j[TORSO].swing += 0.12 * (1.0 - up);
            p.lift -= 0.02 * (1.0 - up);
        }
        // Stir a pot or the coals: both hands forward, small circles.
        Job::Smokehand | Job::Smelter => {
            let k = t * 2.4;
            j[ARM_R].swing = 0.85 + 0.15 * k.sin();
            j[ARM_R].spread = -0.25 + 0.15 * k.cos();
            j[ARM_L].swing = 0.65;
            j[ARM_L].spread = -0.1;
            j[TORSO].twist += 0.06 * k.cos();
        }
        // Chop: quick short strokes with the right hand, the left steadying.
        Job::Cook => {
            let c = (t * 3.2).fract();
            let up = if c < 0.6 {
                smooth(c / 0.6)
            } else {
                1.0 - smooth((c - 0.6) / 0.15)
            };
            j[ARM_R].swing = 0.65 + 0.5 * up;
            j[ARM_R].spread = -0.12;
            j[ARM_L].swing = 0.75;
            j[ARM_L].spread = -0.3;
        }
        // Read: both hands low on the page, head down; a page turn every few seconds.
        Job::Lorekeeper | Job::Wayfinder => {
            let turn = (t * 0.25).fract();
            let flip = envelope(((turn - 0.85) / 0.15).clamp(0.0, 1.0), 0.4);
            j[ARM_L].swing = 0.7;
            j[ARM_L].spread = -0.2;
            j[ARM_R].swing = 0.7 + 0.35 * flip;
            j[ARM_R].spread = -0.2 - 0.4 * flip;
            j[HEAD].swing -= 0.15;
            j[HEAD].twist += 0.15 * (t * 0.7).sin();
        }
        // Weave: the arms push the beater in turn, the shuttle passing hand to hand.
        Job::Weaver => {
            let k = t * 2.0;
            j[ARM_L].swing = 0.9 + 0.3 * k.sin();
            j[ARM_R].swing = 0.9 - 0.3 * k.sin();
            j[ARM_L].spread = -0.15 + 0.2 * k.cos().max(0.0);
            j[ARM_R].spread = -0.15 + 0.2 * (-k.cos()).max(0.0);
            j[TORSO].twist += 0.07 * k.cos();
        }
        // Grind a blade on the wheel: both hands forward, sliding along.
        Job::Bladewright => {
            let k = t * 1.8;
            for a in [ARM_L, ARM_R] {
                j[a].swing = 0.95 + 0.1 * k.sin();
                j[a].spread = -0.3;
            }
            j[TORSO].twist += 0.1 * k.sin();
            j[LEG_R].raise += 0.4 * (t * 4.5).sin().max(0.0); // the pedal
        }
        // Saw stone: push and pull.
        Job::Mason | Job::Carpenter => {
            let k = (t * 2.6).sin();
            j[ARM_R].swing = 0.8 + 0.35 * k;
            j[ARM_R].spread = -0.05;
            j[ARM_L].swing = 0.6;
            j[ARM_L].spread = -0.25;
            p.lean += 0.04 * k;
        }
        // Fine work: fletching feathers, fingers busy, small quick motions.
        Job::Fletcher | Job::Hearthseer => {
            let k = t * 5.0;
            j[ARM_L].swing = 0.85 + 0.06 * k.sin();
            j[ARM_R].swing = 0.85 + 0.06 * (k * 1.3).cos();
            j[ARM_L].spread = -0.35;
            j[ARM_R].spread = -0.35;
            j[HEAD].swing -= 0.05;
        }
        // Tend the bin: bend down and turn the compost.
        Job::Grower => {
            let c = (t * 0.9).fract();
            let dig = envelope(c, 0.3);
            p.lean += 0.35 * dig;
            j[ARM_L].swing = 0.6 + 0.6 * dig;
            j[ARM_R].swing = 0.6 + 0.7 * dig;
            j[ARM_L].spread = -0.15;
            j[ARM_R].spread = -0.15;
        }
        // Sort the catch into the barrel: reach down and in.
        Job::Angler => {
            let c = (t * 0.7).fract();
            let reach = envelope(c, 0.3);
            p.lean += 0.25 * reach;
            j[ARM_R].swing = 0.5 + 0.8 * reach;
            j[ARM_L].swing = 0.4 + 0.3 * reach;
        }
        Job::Wanderer => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn act(doing: Doing) -> Act {
        Act {
            job: Job::Toolwright,
            doing,
            facing: 0.0,
            phase: 0.7,
            speed: 0.0,
            time: 3.0,
            seed: 0.3,
            look: [0.0, 0.0],
            startle: 0.0,
        }
    }

    #[test]
    fn every_state_and_trade_gives_a_finite_pose() {
        let mut doings = vec![
            Doing::Change(0.3),
            Doing::Wave(0.5),
            Doing::Talk,
            Doing::Work,
            Doing::Flee,
            Doing::Sleep,
            Doing::Sit,
        ];
        doings.extend(Gesture::ALL.iter().map(|&g| Doing::Stand(Some((g, 0.5)))));
        for d in doings {
            for job in Job::ALL {
                for time in [0.0, 1.3, 7.7] {
                    let p = pose(&Act {
                        job,
                        time,
                        ..act(d)
                    });
                    for jt in p.joints {
                        assert!(
                            jt.swing.is_finite() && jt.spread.is_finite() && jt.twist.is_finite()
                        );
                        assert!(jt.swing.abs() < 4.0, "{d:?} {job:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_wave_raises_the_right_arm() {
        let p = pose(&act(Doing::Wave(0.5)));
        assert!(p.joints[ARM_R].swing > 2.0);
    }

    #[test]
    fn walking_swings_the_legs_opposite() {
        let p = pose(&Act {
            speed: WALK,
            ..act(Doing::Stand(None))
        });
        assert!(p.joints[LEG_L].swing * p.joints[LEG_R].swing < 0.0);
    }
}
