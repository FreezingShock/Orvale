//! The gateway's live state in the app: the hold-to-open wheel, the one standing gateway, its sparks and shape, the
//! cooldown, and the screen wash when it is walked through. The game's content (which slots, their colours, sounds
//! and the toast) is wired in `character.rs`; this file stays generic.
use terrane_core::gateway::{swirl_rgb, Arms, Gateway, Tint, Voxel};
use terrane_core::particles::Pool;
use terrane_core::radial::Wheel;

/// Seconds the swirl takes to break up off the screen once the far side is there.
const VEIL_OUT: f32 = 0.22;
/// How fast the swirl turns over the screen, radians a second. Fast, so a wait for the far side reads as being inside a
/// moving swirl and never as a still mosaic.
const VEIL_SPIN: f32 = 7.0;

/// The swirl still over the screen in the first moments past a gateway. The frame before the crossing is all swirl, so
/// it goes on in the next world and breaks up from the middle; while the far side is not loaded it stays.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Veil {
    pub(crate) tint: Tint,
    pub(crate) phase: f32,
    /// Seconds since the crossing, and since it began to lift.
    pub(crate) age: f32,
    pub(crate) lifting: Option<f32>,
}

impl Veil {
    /// 0 whole, 1 gone.
    pub(crate) fn gone(&self) -> f32 {
        self.lifting.map_or(0.0, |t| (t / VEIL_OUT).min(1.0))
    }

    /// Covers a `screen` (pixels) in square cells of the swirl, under the HUD. As it goes the cells shrink away, the
    /// middle first, so the new world opens outward.
    fn draw(&self, frame: &mut crate::actor::Frame, screen: [f32; 2]) {
        /// Cells from the middle of the screen to its top.
        const HALF_ROWS: i32 = 9;
        /// How much of the swirl's radius the half height of the screen shows: at the crossing about what the eye saw a
        /// frame ago, then the whole swirl, its arms in view, as the player is drawn in.
        const NEAR: f32 = 0.35;
        const WHOLE: f32 = 0.6;
        const PULL: f32 = 0.2;
        let k = (self.age / PULL).min(1.0);
        let zoom = NEAR + (WHOLE - NEAR) * k * (2.0 - k);
        let gone = self.gone();
        let [w, h] = screen;
        let size = h * 0.5 / HALF_ROWS as f32;
        let cols = (w * 0.5 / size).ceil() as i32;
        let corner = (w / h).hypot(1.0);
        for j in -HALF_ROWS..HALF_ROWS {
            for i in -cols..cols {
                let (x, y) = (i as f32 + 0.5, j as f32 + 0.5);
                let (sx, sy) = (x / HALF_ROWS as f32, y / HALF_ROWS as f32);
                let mix = terrane_core::particles::hash(0x5E11, (i + 512) as u32, (j + 512) as u32);
                let start = 0.55 * sx.hypot(sy) / corner + 0.1 * mix;
                let left = 1.0 - ((gone - start) / 0.35).clamp(0.0, 1.0);
                if left <= 0.0 {
                    continue;
                }
                let (cx, cy) = (w * 0.5 + x * size, h * 0.5 + y * size);
                // Whole cells overlap by a hair, so no line of the world shows between them.
                let half = size * 0.5 * left + 0.3;
                let [r, g, b] = swirl_rgb(sx * zoom, -sy * zoom, self.phase, self.tint);
                frame.rect(
                    screen,
                    [cx - half, cy - half],
                    [cx + half, cy + half],
                    [r, g, b, 255],
                );
            }
        }
    }

    /// Moves it on; `ready` says the far side may be seen. False once it is gone.
    pub(crate) fn step(&mut self, dt: f32, ready: bool) -> bool {
        self.age += dt;
        self.phase += dt * VEIL_SPIN;
        match self.lifting.as_mut() {
            Some(t) => *t += dt,
            None if ready => self.lifting = Some(0.0),
            None => {}
        }
        self.gone() < 1.0
    }
}

/// Whether gateways are drawn and conjured at all (`TERRANE_GATEWAY=0` turns them off for a bench A/B).
pub(crate) fn enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("TERRANE_GATEWAY").map_or(true, |v| v != "0"))
}

/// `TERRANE_GATEWAY_STEP=<seconds>` moves the wheel and the gateway that much every frame whatever the machine's
/// pace, so a slow headless run can film the conjuring frame by frame.
pub(crate) fn step_override() -> Option<f32> {
    static STEP: std::sync::OnceLock<Option<f32>> = std::sync::OnceLock::new();
    *STEP.get_or_init(|| {
        std::env::var("TERRANE_GATEWAY_STEP")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            .filter(|s| *s > 0.0)
    })
}

pub(crate) struct GatewayState {
    pub(crate) wheel: Wheel,
    /// The wheel's open share, eased, 0 to 1.
    pub(crate) shown: f32,
    /// The conjured gateway and the slot it was opened for.
    pub(crate) live: Option<(Gateway, usize)>,
    /// A dimension's permanent way home, which never closes.
    pub(crate) fixed: Option<Gateway>,
    /// The one behind an arrival, closing by itself.
    pub(crate) exit: Option<Gateway>,
    /// Sparks, stepped.
    pub(crate) sparks: Pool,
    /// Room for the voxels of the gateways, kept between frames.
    pub(crate) voxels: Vec<Voxel>,
    /// The middle of the body last frame, for `Gateway::crossed`. `None` right after an arrival.
    pub(crate) was: Option<[f32; 3]>,
    pub(crate) cooldown: f32,
    /// The HUD Conjure button was clicked: the wheel counts as held until the key is pressed and let go (or it is blocked).
    pub(crate) latched: bool,
    pub(crate) veil: Option<Veil>,
    /// The plans of the worlds gateways lead to are being built off the main thread.
    pub(crate) planned: bool,
}

impl Default for GatewayState {
    fn default() -> GatewayState {
        GatewayState {
            wheel: Wheel::default(),
            shown: 0.0,
            live: None,
            fixed: None,
            exit: None,
            sparks: Pool::with_cap(1200),
            voxels: Vec::new(),
            was: None,
            cooldown: 0.0,
            latched: false,
            veil: None,
            planned: false,
        }
    }
}

impl GatewayState {
    /// The arms' pose while a gateway is being conjured.
    pub(crate) fn arms(&self) -> Option<Arms> {
        self.live
            .as_ref()
            .map(|(g, _)| g.arms())
            .filter(|a| a.raise > 0.0)
    }

    /// Every gateway standing now.
    pub(crate) fn standing(&self) -> impl Iterator<Item = &Gateway> {
        self.live
            .iter()
            .map(|(g, _)| g)
            .chain(&self.fixed)
            .chain(&self.exit)
    }

    /// Draws every standing gateway, its light on the air and the sparks, seen from `eye`. `feet` is the player's: a
    /// chase camera left on the other side of a gateway looks through its frame at them.
    pub(crate) fn draw(
        &mut self,
        frame: &mut crate::actor::Frame,
        eye: glam::Vec3,
        feet: [f32; 3],
        screen: [f32; 2],
    ) {
        use terrane_core::gateway::{Seen, RADIUS};
        /// A chase camera is never farther than this from its figure.
        const CHASE: f32 = 9.0;
        let mut voxels = std::mem::take(&mut self.voxels);
        for g in self.standing() {
            let at = glam::Vec3::from_array(g.place.at);
            let forward = glam::Vec3::from_array(g.place.forward);
            let body = glam::Vec3::from_array(feet);
            let between = (eye - at).dot(forward) * (body - at).dot(forward) < 0.0;
            let distance = eye.distance(at);
            voxels.clear();
            g.shape(
                Seen {
                    distance,
                    hollow: between && distance < CHASE && body.distance(at) < CHASE,
                },
                &mut voxels,
            );
            frame.gateway(&g.place, &voxels);
            let light = g.light();
            if light > 0.01 {
                let radius = RADIUS * (1.5 + 0.5 * g.flash());
                frame.halo(at, eye, radius, g.colours().rim, light);
            }
        }
        self.voxels = voxels;
        frame.particles(&self.sparks, eye);
        if let Some(veil) = &self.veil {
            veil.draw(frame, screen);
        }
    }

    /// The snap's flash, 0 to 1.
    pub(crate) fn flash(&self) -> f32 {
        self.live.as_ref().map_or(0.0, |(g, _)| g.flash())
    }
}
