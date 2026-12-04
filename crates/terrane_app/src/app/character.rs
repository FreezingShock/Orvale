//! The player's figure on screen: the dwarf model, its movement effects (dust, sparks, camera kicks), the sprint
//! bar, and the capture showcases that stand dwarves on the plaza for mockup shots.
//!
//! Movement itself is `terrane_core::player`; the pose is `terrane_core::anim`; the camera is
//! `terrane_core::camera`. This file turns their events into effects and builds the frame's figure triangles.
use super::hand::Hand;
use super::App;
use crate::actor::{Frame, Model, Particle, Particles};
use crate::player::Perspective;
use glam::Vec3;
use orvale::character::{dwarf, Kind};
use orvale::character_fx as fx;
use orvale::theme;
use terrane_core::anim::{Animator, Motion, Pose};
use terrane_core::player::{
    EV_AIR_JUMP, EV_EXHAUSTED, EV_HARD_LAND, EV_JUMP, EV_LAND, EV_MANTLE, EV_SLIDE_START,
    SPRINT_SPEED,
};

/// Dust kicked up from the ground: warm grey-tan, lit like the world.
/// Colours drawn without shading (the Delver's lamp).
pub(crate) const GLOWS: [[u8; 3]; 2] = [[0xFB, 0xD5, 0x8A], [0xFD, 0xFC, 0xC1]];

impl From<fx::Spec> for Particle {
    fn from(s: fx::Spec) -> Particle {
        Particle {
            pos: Vec3::from_array(s.pos),
            vel: Vec3::from_array(s.vel),
            life: s.life,
            max: s.max,
            size: s.size,
            rgb: s.rgb,
            gravity: s.gravity,
            drag: s.drag,
            glow: s.glow,
        }
    }
}

/// The figure, its effects and the sprint bar's state.
pub(crate) struct Character {
    pub(crate) kind: Kind,
    models: Vec<(Kind, Model)>,
    pub(crate) particles: Particles,
    pub(crate) frame: Frame,
    /// The first-person hand: its swing, bob and sway.
    pub(crate) hand: Hand,
    /// Seconds the stamina bar has been full (the bar fades out after a moment).
    full_for: f32,
    /// The sprint bar as drawn: its fill (eased), the drain trail behind it, and its opacity.
    bar_fill: f32,
    bar_ghost: f32,
    bar_alpha: f32,
    time: f32,
    /// A small counter for spreading particles without a random source (keeps captures repeatable).
    spin: u32,
    /// Multiplies the body's ground speeds. The stats hook: `orvale::gameplay` action speed feeds this later.
    pub(crate) speed: f32,
}

impl Character {
    pub(crate) fn new() -> Character {
        Character {
            kind: Kind::Delver,
            models: Kind::ALL
                .iter()
                .map(|&k| (k, Model::new(&dwarf(k), &GLOWS)))
                .collect(),
            particles: Particles::default(),
            frame: Frame::default(),
            hand: Hand::new(),
            full_for: 0.0,
            bar_fill: 1.0,
            bar_ghost: 1.0,
            bar_alpha: 0.0,
            time: 0.0,
            spin: 0,
            speed: 1.0,
        }
    }

    pub(crate) fn model(&self, kind: Kind) -> &Model {
        &self
            .models
            .iter()
            .find(|(k, _)| *k == kind)
            .expect("every kind is built")
            .1
    }

    fn dust(&mut self, at: Vec3, n: usize, speed: f32, up: f32, size: f32) {
        for spec in fx::dust(&mut self.spin, at.to_array(), n, speed, up, size) {
            self.particles.add(spec.into());
        }
    }

    fn sparks(&mut self, at: Vec3, n: usize) {
        for spec in fx::sparks(&mut self.spin, at.to_array(), n) {
            self.particles.add(spec.into());
        }
    }
}

impl App {
    /// Sounds for the body: a landing, and a footstep each stride while walking on the ground. Nothing is heard
    /// in the air, while flying (Creative fly and Spectator), or in a capture run.
    pub(super) fn walk_sounds(&mut self, dt: f32) {
        // A stride is longer at a sprint, but the feet only come a little faster: about 2.3 steps a second at a
        // walk and 2.7 at a sprint.
        const STRIDE_WALK: f32 = 2.0;
        const STRIDE_SPRINT: f32 = 2.6;
        // A fall of this many blocks a second lands at full force.
        const LAND_FULL: f32 = 30.0;
        let b = self.player.body;
        let flying = self.player.flying();
        if b.events & EV_LAND != 0 && !flying {
            let force = (b.land_speed / LAND_FULL).clamp(0.1, 1.0);
            let block = self.ground_block();
            self.play_sound(orvale::sound::landed(block, force));
        }
        let speed = Vec3::new(b.vel[0], 0.0, b.vel[2]).length();
        if b.on_ground && !flying && speed > 0.8 {
            let span = terrane_core::player::SPRINT_SPEED - terrane_core::player::WALK_SPEED;
            let t = ((speed - terrane_core::player::WALK_SPEED) / span).clamp(0.0, 1.0);
            let stride = STRIDE_WALK + (STRIDE_SPRINT - STRIDE_WALK) * t;
            self.walked += speed * dt;
            if self.walked >= stride {
                self.walked -= stride;
                let block = self.ground_block();
                self.play_sound(orvale::sound::stepped(block, t));
            }
        } else {
            self.walked = 0.0;
        }
    }

    /// The block the feet stand on, or air when there is none.
    fn ground_block(&mut self) -> u8 {
        let f = self.player.body.feet;
        // The feet rest on the top of the block below, so look just under them.
        terrane_core::player::Blocks::block(
            &mut self.collision,
            f[0].floor() as i32,
            (f[1] - 0.05).floor() as i32,
            f[2].floor() as i32,
        )
    }

    /// The sound of a block being put down.
    pub(super) fn sound_placed(&mut self, block: u8) {
        self.play_sound(orvale::sound::placed(block));
    }

    /// Asks for one sound, at the level the settings give. Nothing is asked for in a capture run, or when there is
    /// no sound (air, or water under a foot). The limits decide whether it plays; the game does not wait for it.
    pub(super) fn play_sound(&mut self, sound: Option<orvale::sound::Sound>) {
        if self.capture.is_some() {
            return;
        }
        if let Some(sound) = sound {
            self.audio.play(sound, self.settings.effects_gain());
        }
    }

    pub(super) fn movement_effects(&mut self, dt: f32) {
        let b = self.player.body;
        let ev = b.events;
        let feet = Vec3::from_array(b.feet);
        // The hand swings while a block is being broken (the mining hold), and keeps its bob and sway.
        let digging = self.mining.digging();
        let speed = Vec3::new(b.vel[0], 0.0, b.vel[2]).length();
        // The view is first person once the blend has mostly settled into it: the hand rises then.
        let ready = self.player.view == Perspective::First && self.player.blend >= 0.7;
        self.character.hand.update(dt, digging, speed, ready);
        let ch = &mut self.character;
        ch.time += dt;
        if ev & EV_JUMP != 0 {
            ch.dust(feet, 6, 1.6, 0.4, 0.12);
        }
        if ev & EV_AIR_JUMP != 0 {
            ch.sparks(feet + Vec3::Y * 0.2, 18);
            self.player.orbit.kick(0.25);
        }
        if ev & EV_LAND != 0 {
            let n = ((b.land_speed * 1.2) as usize).clamp(4, 26);
            ch.dust(feet, n, 1.0 + b.land_speed * 0.12, 0.6, 0.14);
            if ev & EV_HARD_LAND != 0 {
                self.player.orbit.kick((b.land_speed / 30.0).min(1.0));
            }
        }
        if ev & EV_SLIDE_START != 0 {
            ch.dust(feet, 10, 2.2, 0.5, 0.13);
            self.player.orbit.kick(0.12);
        }
        if ev & EV_MANTLE != 0 {
            if let Some(m) = b.mantle {
                ch.dust(Vec3::from_array(m.to), 8, 1.4, 0.8, 0.1);
            }
        }
        if ev & EV_EXHAUSTED != 0 {
            let head = feet + Vec3::Y * 1.3;
            for (i, d) in fx::ring(&mut ch.spin, 5).into_iter().enumerate() {
                ch.particles.add(Particle {
                    pos: head + Vec3::from_array(d) * 0.2,
                    vel: Vec3::from_array(d) * 0.5 + Vec3::Y * 0.6,
                    life: 0.8,
                    max: 0.8,
                    size: 0.12 + 0.02 * i as f32,
                    rgb: theme::CREAM,
                    gravity: -0.4,
                    drag: 2.0,
                    glow: false,
                });
            }
        }
        // A dust trail behind a slide, and puffs from a sprinting footstep.
        if b.sliding && b.on_ground {
            let v = Vec3::new(b.vel[0], 0.0, b.vel[2]);
            let back = -v.normalize_or_zero();
            for k in 0..2 {
                ch.spin = ch.spin.wrapping_add(1);
                let side = ((ch.spin % 7) as f32 / 3.0 - 1.0) * 0.6;
                let across = Vec3::new(-back.z, 0.0, back.x) * side;
                ch.particles.add(Particle {
                    pos: feet + across * 0.3 + Vec3::Y * 0.05,
                    vel: back * (1.0 + k as f32) + across + Vec3::Y * 0.8,
                    life: 0.5,
                    max: 0.5,
                    size: 0.13,
                    rgb: if k == 0 { fx::DUST } else { fx::DUST_DARK },
                    gravity: -0.3,
                    drag: 3.5,
                    glow: false,
                });
            }
        }
        if self.player.pose.footstep && b.sprinting && b.on_ground {
            ch.dust(feet, 3, 0.8, 0.5, 0.1);
        }
        ch.particles.step(dt);
        if b.stamina >= 1.0 {
            ch.full_for += dt;
        } else {
            ch.full_for = 0.0;
        }
        // The bar: the fill follows stamina closely, a trail lags behind it while draining, and the bar eases in
        // when stamina is used and out a moment after it is full again.
        let ease = |a: f32, b: f32, rate: f32| a + (b - a) * (1.0 - (-rate * dt).exp());
        ch.bar_fill = ease(ch.bar_fill, b.stamina, 18.0);
        ch.bar_ghost = if ch.bar_ghost < ch.bar_fill {
            ch.bar_fill
        } else {
            ease(ch.bar_ghost, ch.bar_fill, 2.5)
        };
        let show = if ch.full_for < 1.0 { 1.0 } else { 0.0 };
        ch.bar_alpha = ease(ch.bar_alpha, show, if show > 0.5 { 10.0 } else { 3.0 });
    }

    /// The first-person hand, when the camera is in first person and the view has settled into it. A capture shows it
    /// only for a `hand_` preset, which also pins the swing, so the frame is the same every run.
    fn first_person_hand(&mut self, frame: &mut Frame) {
        let shot = self
            .capture
            .as_ref()
            .filter(|c| !c.done)
            .map(|c| c.current().name.clone());
        if let Some(name) = &shot {
            if !(name.starts_with("hand_") || name.starts_with("item_")) {
                return;
            }
            self.character.hand.settle();
            if name.starts_with("hand_swing") || name.starts_with("item_") {
                self.character.hand.pin(0.45);
            }
        }
        let first = self.player.view == Perspective::First && self.player.blend >= 0.7;
        if !first || self.game.menu_open() || !self.mode.mode().shows_body() {
            return;
        }
        let fov = self.settings.fov_rad() * self.player.fov;
        let tan = (fov / 2.0).tan();
        let kind = self.character.kind;
        self.character.hand.build(
            frame,
            kind,
            self.player.anim.phase,
            self.player.pos,
            self.player.view_basis(),
            tan,
        );
        if let Some(stack) = self.profile.hotbar.selected_stack(&self.profile.inventory) {
            let (arm, unit) = self.character.hand.arm_matrix(
                kind,
                self.player.anim.phase,
                self.player.pos,
                self.player.view_basis(),
                tan,
            );
            crate::hud::model::draw_held(frame, stack, arm, unit, Some(super::hand::view_to_arm()));
        }
    }

    /// Build this frame's figure, shadow, particles and HUD triangles, and hand them to the GPU.
    pub(super) fn build_character_frame(&mut self) {
        let Some(screen) = self
            .gpu
            .as_ref()
            .map(|g| [g.config.width as f32, g.config.height.max(1) as f32])
        else {
            return;
        };
        let showcase = self
            .capture
            .as_ref()
            .filter(|c| !c.done)
            .and_then(|c| showcase(&c.current().name, self.player.pos, self.player.yaw));
        let mut frame = std::mem::take(&mut self.character.frame);
        frame.clear();
        let (stamina, exhausted) = match &showcase {
            Some(list) => {
                for s in list {
                    let ground = self
                        .collision
                        .ground_under([s.at.x, s.at.y + 6.0, s.at.z])
                        .unwrap_or(s.at.y);
                    // Far above the ground (a flight shot) the figure stays where it was put, with no shadow.
                    let high = s.at.y - ground > 3.0;
                    let feet_y = if high { s.at.y } else { ground + s.lift };
                    let feet = Vec3::new(s.at.x, feet_y, s.at.z);
                    frame.figure(self.character.model(s.kind), &s.pose, feet);
                    if let Some(stack) = s.holds.as_ref() {
                        let model = self.character.model(s.kind);
                        let arm = model.joints(&s.pose, feet)[terrane_core::anim::ARM_R];
                        crate::hud::model::draw_held(&mut frame, stack, arm, model.unit(), None);
                    }
                    if !high {
                        frame.blob(Vec3::new(feet.x, ground, feet.z), 0.55, 0.45);
                    }
                }
                (0.62, false)
            }
            None => {
                let body = &self.player.body;
                // Capture shots are free-camera views: the player's own figure is never in them.
                let visible = self.player.figure_visible()
                    && self.capture.is_none()
                    && self.mode.mode().shows_body();
                if visible {
                    let feet = Vec3::from_array(body.feet);
                    frame.figure(
                        self.character.model(self.character.kind),
                        &self.player.pose,
                        feet,
                    );
                    if let Some(stack) = self.profile.hotbar.selected_stack(&self.profile.inventory)
                    {
                        let model = self.character.model(self.character.kind);
                        let arm = model.joints(&self.player.pose, feet)[terrane_core::anim::ARM_R];
                        crate::hud::model::draw_held(&mut frame, stack, arm, model.unit(), None);
                    }
                    if let Some(g) = self.collision.ground_under(body.feet) {
                        let h = (feet.y - g).max(0.0);
                        frame.blob(
                            Vec3::new(feet.x, g, feet.z),
                            0.55 - 0.03 * h.min(6.0),
                            0.45 / (1.0 + 0.4 * h),
                        );
                    }
                }
                frame.particles(&self.character.particles);
                let (stamina, exhausted) = (body.stamina, body.exhausted);
                self.first_person_hand(&mut frame);
                (stamina, exhausted)
            }
        };
        let menu_open = self.game.menu_open();
        // Egui points to physical pixels: the window's scale factor times the game's menu and HUD size.
        let ppp = self
            .gpu
            .as_ref()
            .map_or(1.0, |g| g.window.scale_factor() as f32)
            * self.settings.gui_scale;
        // The HUD shows in play, and in capture only on the dwarf showcases.
        if !menu_open && (self.capture.is_none() || showcase.is_some()) {
            let ch = &self.character;
            let (fade, fill, ghost) = if showcase.is_some() {
                (1.0, stamina, stamina + 0.12)
            } else {
                let _ = stamina;
                (ch.bar_alpha, ch.bar_fill, ch.bar_ghost)
            };
            sprint_bar(
                &mut frame,
                screen,
                ppp,
                fill,
                ghost,
                exhausted,
                fade,
                self.character.time,
                self.item_title.lift(),
            );
            if self.player.third() && self.input.grabbed {
                crosshair(&mut frame, screen);
            }
        }
        // The HUD's drops and preview go in before the upload, so they reach the GPU this frame.
        self.hud_draw(&mut frame);
        if let Some(gpu) = self.gpu.as_mut() {
            gpu.actors.upload(&gpu.device, &gpu.queue, &frame);
        }
        self.character.frame = frame;
    }
}

fn rgba(c: [u8; 3], a: f32) -> [u8; 4] {
    [c[0], c[1], c[2], (a.clamp(0.0, 1.0) * 255.0) as u8]
}

/// The sprint bar: a slim ember bar low in the middle of the screen, in a dusk frame. It fades out once full,
/// and turns rose and pulses while the dwarf is out of breath.
#[allow(clippy::too_many_arguments)]
fn sprint_bar(
    f: &mut Frame,
    screen: [f32; 2],
    ppp: f32,
    stamina: f32,
    ghost: f32,
    exhausted: bool,
    fade: f32,
    time: f32,
    lift: f32,
) {
    if fade <= 0.01 {
        return;
    }
    let scale = (screen[1] / 1080.0).clamp(0.7, 2.0);
    let w = 260.0 * scale;
    let h = 10.0 * scale;
    let x0 = (screen[0] - w) * 0.5;
    // Above the hotbar with a clear gap (both measured in egui points, so `ppp` turns them into pixels), and up out
    // of the item title's way while it shows.
    let rise = (crate::hud::item_title::HOTBAR_RISE
        + crate::hud::item_title::BAR_GAP
        + lift * crate::hud::item_title::LIFT)
        * ppp;
    let y0 = screen[1] - rise - h;
    let border = 2.0 * scale;
    // Drop shadow, outline, trough.
    f.rect(
        screen,
        [x0 - border, y0 - border + 3.0 * scale],
        [x0 + w + border, y0 + h + border + 3.0 * scale],
        rgba(theme::NIGHT, 0.45 * fade),
    );
    f.rect(
        screen,
        [x0 - border, y0 - border],
        [x0 + w + border, y0 + h + border],
        rgba(theme::STROKE, 0.9 * fade),
    );
    f.rect(
        screen,
        [x0, y0],
        [x0 + w, y0 + h],
        rgba(theme::NIGHT, 0.92 * fade),
    );
    // The drain trail: what was just spent, fading behind the fill.
    let fill = w * stamina.clamp(0.0, 1.0);
    let trail = w * ghost.clamp(0.0, 1.0);
    if trail > fill + 0.5 {
        f.rect(
            screen,
            [x0 + fill, y0],
            [x0 + trail, y0 + h],
            rgba(theme::EMBER_PRESSED, 0.55 * fade),
        );
    }
    // The fill, with a lighter top line for depth.
    let (main, top) = if exhausted {
        let pulse = 0.75 + 0.25 * (time * 7.0).sin();
        (
            theme::ROSE,
            [
                (theme::ROSE[0] as f32 * 1.25).min(255.0) as u8,
                theme::ROSE[1],
                theme::ROSE[2],
            ]
            .map(|c| (c as f32 * pulse) as u8),
        )
    } else {
        (theme::EMBER, theme::GLOW)
    };
    if fill > 0.5 {
        f.rect(screen, [x0, y0], [x0 + fill, y0 + h], rgba(main, fade));
        f.rect(
            screen,
            [x0, y0],
            [x0 + fill, y0 + h * 0.35],
            rgba(top, fade),
        );
        // A bright tip at the end of the fill.
        f.rect(
            screen,
            [x0 + fill - 2.0 * scale, y0],
            [x0 + fill, y0 + h],
            rgba(theme::FIRST_LIGHT, 0.9 * fade),
        );
    }
    // Ticks at quarters, and the recover line while exhausted.
    for q in [0.25, 0.5, 0.75] {
        let x = x0 + w * q;
        f.rect(
            screen,
            [x - 0.5 * scale, y0],
            [x + 0.5 * scale, y0 + h],
            rgba(theme::DUSK, 0.8 * fade),
        );
    }
    if exhausted {
        let x = x0 + w * terrane_core::player::EXHAUST_RECOVER;
        f.rect(
            screen,
            [x - scale, y0 - 3.0 * scale],
            [x + scale, y0 + h + 3.0 * scale],
            rgba(theme::CREAM, 0.9 * fade),
        );
    }
    // A small cairn mark at the left end: three stacked stones.
    let cx = x0 - 16.0 * scale;
    let cy = y0 + h * 0.5;
    for (i, (sw, sh)) in [(10.0, 4.0), (8.0, 3.5), (5.0, 3.0)].iter().enumerate() {
        let yb = cy + 6.0 * scale - i as f32 * 4.5 * scale;
        f.rect(
            screen,
            [cx - sw * 0.5 * scale, yb - sh * scale],
            [cx + sw * 0.5 * scale, yb],
            rgba(
                if i == 2 {
                    theme::EMBER
                } else {
                    theme::STONE_LIGHT
                },
                fade,
            ),
        );
    }
}

/// A small dot with four ticks in the middle of the screen, for aiming in third person.
fn crosshair(f: &mut Frame, screen: [f32; 2]) {
    let s = (screen[1] / 1080.0).clamp(0.7, 2.0);
    let (cx, cy) = (screen[0] * 0.5, screen[1] * 0.5);
    let c = rgba(theme::CREAM, 0.85);
    let shade = rgba(theme::NIGHT, 0.5);
    f.rect(
        screen,
        [cx - 2.0 * s, cy - 2.0 * s],
        [cx + 2.0 * s, cy + 2.0 * s],
        shade,
    );
    f.rect(
        screen,
        [cx - 1.0 * s, cy - 1.0 * s],
        [cx + 1.0 * s, cy + 1.0 * s],
        c,
    );
    for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0f32)] {
        let a = [cx + dx * 5.0 * s, cy + dy * 5.0 * s];
        let b = [cx + dx * 9.0 * s, cy + dy * 9.0 * s];
        let min = [a[0].min(b[0]) - 0.75 * s, a[1].min(b[1]) - 0.75 * s];
        let max = [a[0].max(b[0]) + 0.75 * s, a[1].max(b[1]) + 0.75 * s];
        f.rect(screen, min, max, c);
    }
}

/// One dwarf placed for a capture showcase.
pub(crate) struct Shown {
    kind: Kind,
    at: Vec3,
    lift: f32,
    pose: Pose,
    /// What the figure holds in its right hand (the `dwarf_hold` capture).
    holds: Option<orvale::gameplay::inventory::Stack>,
}

/// Run the animator on a made-up motion for `frames` frames, so a showcase pose is the same on every run.
fn posed(facing: f32, frames: usize, mut m: impl FnMut(usize) -> Motion) -> Pose {
    let mut a = Animator::new(facing);
    let mut p = Pose::default();
    for i in 0..frames {
        p = a.update(&m(i), 1.0 / 60.0);
    }
    p
}

/// Dwarves to stand in front of the camera for capture presets named `dwarf_*`. The camera is `eye`, looking along
/// `yaw`; the dwarves stand ahead of it facing back toward it.
pub(crate) fn showcase(name: &str, eye: Vec3, yaw: f32) -> Option<Vec<Shown>> {
    let fwd = Vec3::new(yaw.cos(), 0.0, yaw.sin());
    let right = Vec3::new(-fwd.z, 0.0, fwd.x);
    let toward = (yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU);
    let row = |dist: f32, n: usize, gap: f32| -> Vec<Vec3> {
        (0..n)
            .map(|i| {
                let off = (i as f32 - (n as f32 - 1.0) * 0.5) * gap;
                eye + fwd * dist + right * off - Vec3::Y * 2.0
            })
            .collect()
    };
    let run = SPRINT_SPEED;
    let still = |facing: f32| {
        posed(facing, 40, |_| Motion {
            on_ground: true,
            look_yaw: facing,
            run_speed: run,
            ..Motion::default()
        })
    };
    let vel = |facing: f32, s: f32| [facing.cos() * s, 0.0, facing.sin() * s];
    match name {
        "dwarf_lineup" | "dwarf_lineup_far" | "dwarf_hold" => {
            let dist = if name == "dwarf_lineup_far" { 6.0 } else { 3.6 };
            // dwarf_hold gives each dwarf something to hold: grass, a block, the axe and a sapling.
            let held = |i: usize| -> Option<orvale::gameplay::inventory::Stack> {
                use orvale::gameplay::inventory::Stack;
                if name != "dwarf_hold" {
                    return None;
                }
                Some(match i {
                    0 => Stack::Material {
                        key: "grass_tuft",
                        count: 1,
                    },
                    1 => Stack::Material {
                        key: "cobble",
                        count: 1,
                    },
                    2 => Stack::Gear(orvale::gameplay::item::Gear::new("oak_axe")),
                    _ => Stack::Material {
                        key: "sapling",
                        count: 1,
                    },
                })
            };
            Some(
                row(dist, 4, 1.35)
                    .into_iter()
                    .zip(Kind::ALL)
                    .enumerate()
                    .map(|(i, (at, kind))| Shown {
                        kind,
                        at,
                        lift: 0.0,
                        pose: still(toward),
                        holds: held(i),
                    })
                    .collect(),
            )
        }
        "dwarf_action" => {
            // Seen from the side: each one moves across the view.
            let across = (yaw + std::f32::consts::FRAC_PI_2).rem_euclid(std::f32::consts::TAU);
            let spots = row(5.2, 4, 1.9);
            let running = posed(across, 37, |_| Motion {
                vel: vel(across, run),
                on_ground: true,
                sprinting: true,
                look_yaw: across,
                run_speed: run,
                ..Motion::default()
            });
            let sliding = posed(across, 24, |_| Motion {
                vel: vel(across, 9.5),
                on_ground: true,
                sliding: true,
                look_yaw: across,
                run_speed: run,
                ..Motion::default()
            });
            let flipping = posed(across, 14, |i| Motion {
                vel: [vel(across, 5.0)[0], 6.0, vel(across, 5.0)[2]],
                on_ground: false,
                air_jump: i == 0,
                look_yaw: across,
                run_speed: run,
                ..Motion::default()
            });
            let mantling = posed(across, 4, |_| Motion {
                on_ground: false,
                mantle: Some(0.2),
                look_yaw: across,
                run_speed: run,
                ..Motion::default()
            });
            let list = [
                (Kind::Delver, running, 0.0),
                (Kind::Forgewright, sliding, 0.0),
                (Kind::Warden, flipping, 0.7),
                (Kind::Elder, mantling, 0.3),
            ];
            Some(
                spots
                    .into_iter()
                    .zip(list)
                    .map(|(at, (kind, pose, lift))| Shown {
                        kind,
                        at,
                        lift,
                        pose,
                        holds: None,
                    })
                    .collect(),
            )
        }
        "dwarf_flight" => {
            // Flying, seen from the side: hovering, cruising, diving fast and climbing.
            let across = (yaw + std::f32::consts::FRAC_PI_2).rem_euclid(std::f32::consts::TAU);
            let spots = row(5.2, 4, 1.9);
            let fly = |speed: f32, up: f32| {
                posed(across, 60, move |_| Motion {
                    vel: [vel(across, speed)[0], up, vel(across, speed)[2]],
                    flying: true,
                    look_yaw: across,
                    run_speed: run,
                    ..Motion::default()
                })
            };
            let list = [
                (Kind::Delver, fly(0.0, 0.0)),
                (Kind::Forgewright, fly(7.0, 0.0)),
                (Kind::Warden, fly(30.0, 0.0)),
                (Kind::Elder, fly(3.0, 8.0)),
            ];
            Some(
                spots
                    .into_iter()
                    .zip(list)
                    .map(|(at, (kind, pose))| Shown {
                        kind,
                        at,
                        lift: 0.8,
                        pose,
                        holds: None,
                    })
                    .collect(),
            )
        }
        _ if name.starts_with("dwarf_walk_") || name.starts_with("dwarf_run_") => {
            // One full stride cycle in eight frames: settle for a second, then step to frame i's moment.
            let i: f32 = name.rsplit('_').next()?.parse().ok()?;
            let running = name.starts_with("dwarf_run_");
            let speed = if running {
                run
            } else {
                terrane_core::player::WALK_SPEED
            };
            let across = (yaw + std::f32::consts::FRAC_PI_2).rem_euclid(std::f32::consts::TAU);
            let motion = Motion {
                vel: vel(across, speed),
                on_ground: true,
                sprinting: running,
                look_yaw: across,
                run_speed: run,
                ..Motion::default()
            };
            let mut a = Animator::new(across);
            for _ in 0..60 {
                a.update(&motion, 1.0 / 60.0);
            }
            // Advance to the start of a cycle, then by i eighths of it, in small steps.
            let start = a.phase;
            let to = (start / std::f32::consts::TAU).ceil() * std::f32::consts::TAU
                + i / 8.0 * std::f32::consts::TAU;
            let mut pose = a.update(&motion, 1.0 / 600.0);
            let mut guard = 0;
            while a.phase < to && guard < 20_000 {
                pose = a.update(&motion, 1.0 / 600.0);
                guard += 1;
            }
            Some(vec![Shown {
                kind: Kind::Delver,
                at: eye + fwd * 3.4 - Vec3::Y * 2.0,
                lift: 0.0,
                pose,
                holds: None,
            }])
        }
        "dwarf_third_person" => {
            // The play view: one dwarf mid-sprint, seen from the orbit camera's spot behind and over the shoulder.
            let at = eye + fwd * terrane_core::camera::DISTANCE
                - right * terrane_core::camera::SHOULDER
                - Vec3::Y * 2.0;
            let pose = posed(yaw, 41, |_| Motion {
                vel: vel(yaw, run),
                on_ground: true,
                sprinting: true,
                look_yaw: yaw,
                run_speed: run,
                ..Motion::default()
            });
            Some(vec![Shown {
                kind: Kind::Delver,
                at,
                lift: 0.0,
                pose,
                holds: None,
            }])
        }
        "dwarf_fly_chase" => {
            // Fast flight from the play camera: one dwarf stretched into a dive, seen from behind and above.
            let at = eye + fwd * terrane_core::camera::DISTANCE_FAST
                - right * terrane_core::camera::SHOULDER
                - Vec3::Y * 1.6;
            let pose = posed(yaw, 90, |_| Motion {
                vel: vel(yaw, 400.0),
                flying: true,
                look_yaw: yaw,
                run_speed: run,
                ..Motion::default()
            });
            Some(vec![Shown {
                kind: Kind::Warden,
                at,
                lift: 0.0,
                pose,
                holds: None,
            }])
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn showcases_place_dwarves_ahead_of_the_camera() {
        let eye = Vec3::new(0.0, 60.0, 12.0);
        let yaw = -std::f32::consts::FRAC_PI_2; // looking toward -z
        for name in [
            "dwarf_lineup",
            "dwarf_action",
            "dwarf_flight",
            "dwarf_fly_chase",
            "dwarf_third_person",
        ] {
            let list = showcase(name, eye, yaw).expect(name);
            assert!(!list.is_empty());
            for s in list {
                assert!(
                    s.at.z < eye.z - 2.0,
                    "{name}: a dwarf is not in front: {:?}",
                    s.at
                );
            }
        }
        assert!(showcase("spawn", eye, yaw).is_none());
    }

    #[test]
    fn every_dwarf_meshes() {
        let c = Character::new();
        for k in Kind::ALL {
            let t = c.model(k).triangles();
            assert!(t > 500 && t < 20_000, "{k:?}: {t} triangles");
        }
    }
}
