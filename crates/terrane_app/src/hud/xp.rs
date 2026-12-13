//! Player XP in the world and on the HUD: orbs that pop out of a kill, an ore or a level-up, hover and bob, drift
//! slowly to the player (they ease in, they never snap), and add their XP on touch; and the XP bar, a small upright
//! glass panel just right of the hotbar with the level beside it, that eases up as orbs land and pops when the level
//! changes. A new level also shows a short toast above the hotbar.
//!
//! Orbs are small glowing voxel balls (a core cube with six bumps) whose colour drifts through a bright palette, with a
//! soft halo in the same colour. Look-wise only: the app owns the XP rules and passes in the numbers.
use egui::{pos2, vec2, Align2, Area, Color32, Context, Id, Rect, Sense};
use glam::Vec3;

use super::Hud;
use crate::actor::Frame;
use crate::menu::{look, plate};

/// Most orbs kept at once; the oldest go first.
const ORB_CAP: usize = 160;
/// Seconds an orb waits after it lands before it may be drawn in.
const PICKUP_DELAY: f32 = 0.6;
/// Within this range an orb is drawn toward the player, in blocks.
const ATTRACT: f32 = 6.5;
/// Within this range of the player's centre an orb is taken in.
const TOUCH: f32 = 0.55;
/// The drift's speed at the start and after `RAMP` seconds of drifting, in blocks a second.
const SPEED_START: f32 = 1.4;
const SPEED_END: f32 = 7.5;
const RAMP: f32 = 1.3;
/// How quickly the orb's velocity turns toward the player: low is a lazy curve, high a straight line.
const STEER: f32 = 3.5;
const GRAVITY: f32 = 14.0;
/// How high an orb hovers over the ground it rests on.
const HOVER: f32 = 0.28;
/// Orbs are drawn only this close, in blocks.
const DRAW_RANGE: f32 = 40.0;
/// Seconds the bar takes to ease to a new fill, and the level pop and toast run.
const BAR_EASE: f32 = 0.35;
const POP_TIME: f32 = 0.45;
/// The toast fades in, holds fully readable, then fades out over `TOAST_FADE`.
pub const TOAST_TIME: f32 = 3.6;
const TOAST_IN: f32 = 0.2;
const TOAST_FADE: f32 = 0.6;

/// The bar's mint and its lighter top, and the trough it sits in.
pub const MINT: [u8; 3] = [0x7F, 0xE3, 0xA0];
const MINT_HI: [u8; 3] = [0xC8, 0xFF, 0xD8];
const MINT_LO: [u8; 3] = [0x3A, 0x9E, 0x68];
const TROUGH: [u8; 3] = [0x14, 0x2A, 0x22];
const OUTLINE: [u8; 3] = [0x7D, 0x82, 0xA8];
const GOLD: [u8; 3] = [0xF0, 0xC0, 0x68];

/// The colours an orb drifts through: mint, aqua, gold, rose and lilac.
const PALETTE: [[u8; 3]; 5] = [
    [0x8C, 0xF5, 0xB0],
    [0x7C, 0xE8, 0xF0],
    [0xFF, 0xD8, 0x6A],
    [0xFF, 0x9A, 0xC0],
    [0xC4, 0xA6, 0xFF],
];

/// One XP orb in the world.
#[derive(Clone, Copy, Debug)]
pub struct Orb {
    pub at: Vec3,
    vel: Vec3,
    /// The ground it settles on.
    floor: f32,
    pub value: u64,
    born: f32,
    phase: f32,
    /// When it began drifting to the player, if it has.
    drift: Option<f32>,
}

/// What the XP state on the HUD holds between frames.
#[derive(Default)]
pub struct XpHud {
    pub orbs: Vec<Orb>,
    /// The bar's shown fill and level, eased toward the real ones.
    shown_fill: f32,
    shown_level: u32,
    /// Seconds since the level changed (the pop), and the toast's level and age.
    pop: f32,
    pub toast: Option<(u32, f32)>,
    /// Captures only: keeps the toast at this age so a still shows it mid-hold.
    pub toast_hold: Option<f32>,
    /// Seconds since the last orb landed, for the bar's glow.
    since_gain: f32,
    /// A count of orbs spawned, mixed into each new orb's scatter.
    spawned: u32,
    /// A capture asked for sample orbs round the player; the app drops them once the camera is in place.
    pub demo: bool,
    /// Seen at least once, so the first frame does not pop.
    primed: bool,
}

impl Hud {
    /// Drops one orb for each of `values` at `at`, to settle on the ground at height `floor`.
    pub fn spawn_orbs(&mut self, at: Vec3, floor: f32, values: &[u64], now: f32) {
        for &value in values {
            let s = &mut self.xp.spawned;
            *s = s.wrapping_add(1);
            let h =
                s.wrapping_mul(2_654_435_761) ^ (at.x.to_bits() ^ at.z.to_bits().rotate_left(7));
            let angle = (h % 6283) as f32 / 1000.0;
            let out = 1.2 + ((h >> 13) % 100) as f32 / 100.0 * 1.4;
            let up = 3.2 + ((h >> 7) % 100) as f32 / 100.0 * 2.0;
            if self.xp.orbs.len() >= ORB_CAP {
                self.xp.orbs.remove(0);
            }
            self.xp.orbs.push(Orb {
                at,
                vel: Vec3::new(angle.cos() * out, up, angle.sin() * out),
                floor: floor.min(at.y),
                value,
                born: now,
                phase: angle * 3.0,
                drift: None,
            });
        }
    }

    /// Moves the orbs a step: they fall, settle and bob, and near the player they drift in. Returns the XP of the
    /// orbs that touched the player this step and how many there were; the app adds it and plays the sounds. `feet`
    /// is the player's feet; `take` is false when the player cannot pick things up (spectating, dead).
    pub fn step_orbs(&mut self, feet: Vec3, now: f32, dt: f32, take: bool) -> (u64, u32) {
        let centre = feet + Vec3::Y * (terrane_core::player::HEIGHT * 0.5);
        let mut gained = 0u64;
        let mut touched = 0u32;
        self.xp.orbs.retain_mut(|o| {
            let age = now - o.born;
            let to = centre - o.at;
            let dist = to.length();
            if o.drift.is_none() && take && age >= PICKUP_DELAY && dist <= ATTRACT {
                o.drift = Some(now);
            }
            if let Some(start) = o.drift {
                if !take || dist > ATTRACT * 1.6 {
                    o.drift = None;
                } else {
                    let ramp = ((now - start) / RAMP).clamp(0.0, 1.0);
                    let ramp = ramp * ramp * (3.0 - 2.0 * ramp);
                    let speed = SPEED_START + (SPEED_END - SPEED_START) * ramp;
                    let want = to.normalize_or_zero() * speed;
                    let k = (dt * STEER * (1.0 + 2.0 * ramp)).min(1.0);
                    o.vel += (want - o.vel) * k;
                    o.at += o.vel * dt;
                    if (centre - o.at).length() <= TOUCH {
                        gained += o.value;
                        touched += 1;
                        return false;
                    }
                    return true;
                }
            }
            // Falling and settling: a damped bounce onto the hover height.
            o.vel.y -= GRAVITY * dt;
            o.vel.x *= (1.0 - dt * 2.5).max(0.0);
            o.vel.z *= (1.0 - dt * 2.5).max(0.0);
            o.at += o.vel * dt;
            let rest = o.floor + HOVER;
            if o.at.y < rest {
                o.at.y = rest;
                o.vel.y = if o.vel.y < -1.0 { -o.vel.y * 0.35 } else { 0.0 };
            }
            age < 300.0
        });
        if touched > 0 {
            self.xp.since_gain = 0.0;
        }
        (gained, touched)
    }

    /// Starts the level-up toast for `level`.
    pub fn xp_toast(&mut self, level: u32) {
        self.xp.toast = Some((level, 0.0));
    }

    /// Adds this frame's orbs to the actor frame, seen from `eye`.
    pub fn draw_orbs(&self, frame: &mut Frame, now: f32, eye: Vec3) {
        for o in &self.xp.orbs {
            if (o.at - eye).length() > DRAW_RANGE {
                continue;
            }
            let resting = o.drift.is_none();
            let bob = if resting {
                0.06 * (now * 2.6 + o.phase).sin()
            } else {
                0.0
            };
            let c = o.at + Vec3::Y * bob;
            // Bigger orbs for bigger values, and a soft breathing pulse.
            let base = 0.10 + 0.024 * (o.value as f32).ln_1p().min(5.0);
            let size = base * (1.0 + 0.10 * (now * 6.0 + o.phase).sin());
            let rgb = orb_colour(now, o.phase);
            frame.halo(c, eye, size * 3.6, rgb, 0.55);
            frame.cube(c, size, rgb, 255, true);
            // Six bumps round the core make it read as a ball, not a box.
            let bump = size * 0.62;
            for d in [
                Vec3::X,
                Vec3::NEG_X,
                Vec3::Y,
                Vec3::NEG_Y,
                Vec3::Z,
                Vec3::NEG_Z,
            ] {
                frame.cube(c + d * (size * 0.5), bump, lighten(rgb, 0.18), 255, true);
            }
            // A white heart that shows through as the orb turns its colour.
            frame.cube(
                c + Vec3::Y * (size * 0.18),
                size * 0.35,
                [255, 255, 255],
                255,
                true,
            );
            if !resting {
                // A short tail of fading motes behind a drifting orb.
                for k in 1..=3 {
                    let back = c
                        - (eye - c).normalize_or_zero() * 0.0
                        - o.vel.normalize_or_zero() * (0.12 * k as f32);
                    frame.cube(back, size * (0.5 - 0.12 * k as f32), rgb, 255, true);
                }
            }
        }
    }
}

/// An orb's colour at `now`: it drifts smoothly through the palette, each orb at its own place in it.
fn orb_colour(now: f32, phase: f32) -> [u8; 3] {
    let t = (now * 0.7 + phase).rem_euclid(PALETTE.len() as f32);
    let i = t.floor() as usize % PALETTE.len();
    let j = (i + 1) % PALETTE.len();
    let f = t.fract();
    let f = f * f * (3.0 - 2.0 * f);
    let m =
        |k: usize| (PALETTE[i][k] as f32 + (PALETTE[j][k] as f32 - PALETTE[i][k] as f32) * f) as u8;
    [m(0), m(1), m(2)]
}

fn lighten(c: [u8; 3], t: f32) -> [u8; 3] {
    c.map(|v| (v as f32 + (255.0 - v as f32) * t) as u8)
}

fn rgb(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

/// The XP bar's panel: just right of the hotbar's glass, as tall as it.
pub fn bar_rect(hotbar_panel: Rect) -> Rect {
    Rect::from_min_size(
        pos2(hotbar_panel.right() + 8.0, hotbar_panel.top()),
        vec2(58.0, hotbar_panel.height()),
    )
}

/// Draws the XP bar right of the hotbar and the level-up toast above it, and eases their motion by `dt`. `level` and
/// `fill` (0 to 1) are the player's.
pub fn show(
    ctx: &Context,
    hud: &mut Hud,
    level: u32,
    fill: f32,
    hotbar_panel: Rect,
    look: &super::hotbar::Look,
    dt: f32,
) {
    let s = &mut hud.xp;
    if !s.primed {
        s.primed = true;
        s.shown_level = level;
        s.shown_fill = fill;
        s.pop = POP_TIME;
    }
    if level != s.shown_level {
        // A new level: the bar runs to the top, then starts again from empty.
        if s.shown_fill < 0.999 && level > s.shown_level {
            s.shown_fill = (s.shown_fill + dt / BAR_EASE * 2.0).min(1.0);
        } else {
            s.shown_level = level;
            s.shown_fill = 0.0;
            s.pop = 0.0;
        }
    } else {
        let k = (dt / BAR_EASE * 3.0).min(1.0);
        s.shown_fill += (fill - s.shown_fill) * k;
    }
    s.pop += dt;
    s.since_gain += dt;
    if let Some((_, age)) = s.toast.as_mut() {
        *age = s.toast_hold.unwrap_or(*age + dt);
        if *age >= TOAST_TIME {
            s.toast = None;
        }
    }
    let moving = (s.shown_fill - fill).abs() > 0.002
        || s.pop < POP_TIME
        || s.toast.is_some()
        || s.since_gain < 1.0;
    if moving {
        ctx.request_repaint();
    }
    let panel = bar_rect(hotbar_panel);
    let (shown_fill, shown_level, pop, glow) = (
        s.shown_fill,
        s.shown_level,
        s.pop,
        (1.0 - s.since_gain).clamp(0.0, 1.0),
    );
    let toast = s.toast;
    Area::new(Id::unique("hud_xp_bar"))
        .fixed_pos(panel.min)
        .interactable(false)
        .fade_in(false)
        .show(ctx, |ui| {
            let (_, _) = ui.allocate_exact_size(panel.size(), Sense::hover());
            let p = ui.painter().clone();
            let pad =
                super::hotbar::back_rect(Rect::from_center_size(panel.center(), vec2(0.0, 0.0)))
                    .size()
                    / 2.0;
            super::hotbar::back_panel(ui.ctx(), &p, panel.shrink2(pad), look);
            // The upright bar on the left of the panel, the level to its right.
            let bar = Rect::from_min_max(
                pos2(panel.left() + 12.0, panel.top() + 12.0),
                pos2(panel.left() + 22.0, panel.bottom() - 12.0),
            );
            plate::fill_bevel(&p, bar.expand(1.5), 3.0, rgb(OUTLINE));
            plate::fill_bevel(&p, bar, 2.0, rgb(TROUGH));
            let h = bar.height() * shown_fill.clamp(0.0, 1.0);
            if h > 0.5 {
                let f = Rect::from_min_max(pos2(bar.left(), bar.bottom() - h), bar.max);
                plate::fill_bevel(&p, f, 2.0, rgb(MINT));
                p.rect_filled(
                    Rect::from_min_max(f.min, pos2(f.left() + 3.0, f.bottom())),
                    0.0,
                    rgb(MINT_HI).gamma_multiply(0.7),
                );
                p.rect_filled(
                    Rect::from_min_max(pos2(f.right() - 2.5, f.top()), f.max),
                    0.0,
                    rgb(MINT_LO),
                );
                p.rect_filled(
                    Rect::from_min_max(f.min, pos2(f.right(), f.top() + 2.0)),
                    0.0,
                    rgb(MINT_HI),
                );
            }
            if glow > 0.0 {
                plate::fill_bevel(
                    &p,
                    bar.expand(3.0),
                    4.0,
                    Color32::from_rgba_unmultiplied(MINT[0], MINT[1], MINT[2], (glow * 70.0) as u8),
                );
            }
            // Quarter marks.
            for q in [0.25, 0.5, 0.75] {
                let y = bar.bottom() - bar.height() * q;
                p.rect_filled(
                    Rect::from_min_max(
                        pos2(bar.left() + 2.0, y - 0.6),
                        pos2(bar.right() - 2.0, y + 0.6),
                    ),
                    0.0,
                    rgb(TROUGH).gamma_multiply(0.9),
                );
            }
            let t = (pop / POP_TIME).clamp(0.0, 1.0);
            let swell = 1.0 + 0.45 * (t * std::f32::consts::PI).sin() * (1.0 - t);
            let num_c = pos2(
                (bar.right() + panel.right() - 6.0) / 2.0,
                panel.center().y + 2.0,
            );
            plate::text(
                &p,
                num_c + vec2(0.0, -14.0),
                Align2::CENTER_CENTER,
                "LV",
                look::display_font(9.0),
                GOLD,
                0.9,
            );
            let text = shown_level.to_string();
            let size = 17.0 * swell;
            look::paint_digits(
                &p,
                num_c + vec2(0.0, 1.0),
                Align2::CENTER_CENTER,
                &text,
                size,
                rgb([0x10, 0x18, 0x14]),
            );
            look::paint_digits(
                &p,
                num_c,
                Align2::CENTER_CENTER,
                &text,
                size,
                rgb(lighten(MINT, 0.35 * (1.0 - t))),
            );
        });
    if let Some((lv, age)) = toast {
        paint_toast(ctx, hotbar_panel, lv, age);
    }
}

/// Toast opacity at `age` seconds: 0 to 1 over `TOAST_IN`, exactly 1 through the hold, 1 to 0 over `TOAST_FADE`.
pub fn toast_fade(age: f32) -> f32 {
    (age / TOAST_IN)
        .min((TOAST_TIME - age) / TOAST_FADE)
        .clamp(0.0, 1.0)
}

/// The level-up toast: "LEVEL 12" in gold display type with a mint rule, rising a little out of the hotbar and fading.
fn paint_toast(ctx: &Context, hotbar_panel: Rect, level: u32, age: f32) {
    let p = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        Id::unique("hud_xp_toast"),
    ));
    let rise = 1.0 - (1.0 - (age / 0.4).min(1.0)).powi(3);
    let fade = toast_fade(age);
    // Sit clear above the held-item name line, never on it.
    let title_top =
        super::stack::title_bottom(hotbar_panel, super::stack::placement()) - super::item_title::H;
    let c = pos2(hotbar_panel.center().x, title_top - 52.0 - 14.0 * rise);
    let scale = 1.0 + 0.25 * (1.0 - rise);
    // A solid plate behind the words so they read over a bright sky on any GPU.
    let label = format!("XP Level {level}");
    let tw = plate::measure(&p, &label, look::display_font(28.0)).max(90.0);
    let back = Rect::from_center_size(c + vec2(0.0, -6.0), vec2(tw + 64.0, 64.0));
    // Opaque fill (not the 94% tooltip glass) so the words read at full strength over any sky.
    look::chamfer_fill(
        &p,
        back.translate(vec2(0.0, 3.0)),
        6.0,
        look::alpha(plate::palette::SHADE, fade * 0.6),
    );
    look::chamfer_fill(&p, back, 6.0, plate::col(plate::palette::NIGHT, fade));
    plate::tooltip_plate(&p, back, fade, MINT, GOLD);
    plate::text(
        &p,
        c + vec2(0.0, -20.0),
        Align2::CENTER_CENTER,
        "EXPERIENCE",
        look::display_font(13.0),
        MINT,
        fade,
    );
    let r = plate::text(
        &p,
        c + vec2(0.0, 2.0),
        Align2::CENTER_CENTER,
        &label,
        look::display_font(28.0 * scale),
        GOLD,
        fade,
    );
    let w = (r.width() * 0.5 + 40.0) * rise;
    for side in [-1.0f32, 1.0] {
        let x0 = c.x + side * (r.width() * 0.5 + 8.0);
        let x1 = c.x + side * w.max(r.width() * 0.5 + 8.0);
        p.line_segment(
            [pos2(x0, c.y + 3.0), pos2(x1, c.y + 3.0)],
            egui::Stroke::new(1.5, plate::col(MINT, fade * 0.8)),
        );
    }
}

#[cfg(test)]
mod toast_tests {
    use super::*;

    #[test]
    fn toast_holds_at_full_opacity() {
        assert_eq!(toast_fade(0.0), 0.0);
        for age in [TOAST_IN, 1.0, 2.0, TOAST_TIME - TOAST_FADE] {
            assert!((toast_fade(age) - 1.0).abs() < 1e-5, "age {age}");
        }
        assert!(toast_fade(TOAST_TIME) <= 0.0);
    }
}
