//! Many moving figures at once (creatures, later townsfolk): their models at two levels of detail, the per-frame
//! draw into `actor::Frame` with culling, and the health bars and floating numbers over them.
//!
//! - `Crowd`: every model meshed once at start, near and coarse (`Rig::coarse`, a quarter of the faces). A figure
//!   past `LOD_FAR` blocks draws coarse; past `DRAW_FAR` or behind the camera it is not drawn at all.
//! - `draw`: one frame's figures, each with its hit flash (`Frame::figure_tinted`) and a soft shadow when near.
//! - `overlay_ui`: the bars and numbers, drawn with egui at each figure's head projected by the camera.
//!
//! Generic engine code: no game names. Which rig is which, and what the bars say, is the game's.

use crate::actor::{Frame, Model};
use crate::menu::sprite::{draw_mono_centred, Mono};
use egui::{Align2, Color32, Pos2, Shape, Stroke, Vec2};
use glam::{Mat4, Vec3};
use std::cell::RefCell;
use std::collections::HashMap;
use terrane_core::anim::{Pose, Rig};

/// Figures further than this draw with the coarse model, in blocks. `TERRANE_MOB_LOD=<blocks>` moves it (0 draws
/// every figure coarse, to judge the coarse look up close).
pub const LOD_FAR: f32 = 22.0;

fn lod_far() -> f32 {
    static FAR: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    *FAR.get_or_init(|| {
        std::env::var("TERRANE_MOB_LOD")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(LOD_FAR)
    })
}
/// Figures further than this are not drawn.
pub const DRAW_FAR: f32 = 128.0;
/// Figures further than this cast no shadow.
const SHADOW_FAR: f32 = 40.0;
/// The hit flash's colour and its strongest pull.
const FLASH_RGB: [u8; 3] = [0xE8, 0x3A, 0x48];
const FLASH_MAX: f32 = 0.55;

/// Every model of the crowd, near and far.
pub struct Crowd {
    near: Vec<Model>,
    far: Vec<Model>,
}

impl Crowd {
    /// The near model of figure number `i` (to place things on its joints).
    pub fn model(&self, i: usize) -> Option<&Model> {
        self.near.get(i)
    }

    /// Meshes `rigs` (index = model number) at both levels of detail. Voxels in a `glow` colour draw unshaded.
    pub fn new(rigs: &[Rig], glow: &[[u8; 3]]) -> Crowd {
        Crowd {
            near: rigs.iter().map(|r| Model::new(r, glow)).collect(),
            far: rigs.iter().map(|r| Model::new(&r.coarse(), glow)).collect(),
        }
    }

    pub fn len(&self) -> usize {
        self.near.len()
    }

    pub fn is_empty(&self) -> bool {
        self.near.is_empty()
    }
}

/// A crowd being meshed on its own thread.
pub type Job = Option<std::thread::JoinHandle<Crowd>>;

/// Starts meshing a crowd off the main thread, so the first frame with a figure to draw does not stall on it.
/// `TERRANE_CROWD_BG=0` leaves the job empty, so the crowd is built in that frame (the old way), for a before and after.
pub fn start(build: fn() -> Crowd) -> Job {
    if std::env::var("TERRANE_CROWD_BG").is_ok_and(|v| v == "0") {
        return None;
    }
    std::thread::Builder::new()
        .name("crowd-mesh".into())
        .spawn(build)
        .ok()
}

/// The finished crowd, or None while its thread is still meshing (draw no figures this frame). `wait` blocks for it
/// (captures, which must show everyone). With no job, or if the thread failed, it is built here.
pub fn collect(job: &mut Job, wait: bool, build: fn() -> Crowd) -> Option<Crowd> {
    if !wait && job.as_ref().is_some_and(|j| !j.is_finished()) {
        return None;
    }
    let done = job.take().and_then(|j| j.join().ok());
    Some(done.unwrap_or_else(build))
}

/// One figure to draw this frame.
#[derive(Clone, Copy, Debug)]
pub struct Figure {
    pub model: usize,
    pub pose: Pose,
    pub feet: Vec3,
    /// 0 to 1: the red hit flash.
    pub flash: f32,
    /// Shadow radius, in blocks (about half the body's width).
    pub radius: f32,
    /// An outline and glint in this colour round the figure (the shared highlight look), if any.
    pub shine: Option<[u8; 3]>,
}

/// What a frame's draw did, for the frame log.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Drawn {
    pub near: u32,
    pub far: u32,
    pub culled: u32,
}

/// Adds `figures` to `frame`, seen from `eye` looking along `fwd`. `ground` gives the floor under a point for the
/// shadow, or None to skip it.
pub fn draw(
    frame: &mut Frame,
    crowd: &Crowd,
    figures: &[Figure],
    eye: Vec3,
    fwd: Vec3,
    mut ground: impl FnMut(Vec3) -> Option<f32>,
) -> Drawn {
    let mut out = Drawn::default();
    for f in figures {
        let Some(near) = crowd.near.get(f.model) else {
            continue;
        };
        let to = f.feet + Vec3::Y * 0.6 - eye;
        let dist = to.length();
        // Behind the camera (with room for the body) or past the draw distance: skip it.
        if dist > DRAW_FAR || (dist > 2.5 && to.dot(fwd) < -1.5) {
            out.culled += 1;
            continue;
        }
        let model = if dist > lod_far() {
            out.far += 1;
            &crowd.far[f.model]
        } else {
            out.near += 1;
            near
        };
        frame.figure_tinted(
            model,
            &f.pose,
            f.feet,
            FLASH_RGB,
            f.flash.clamp(0.0, 1.0) * FLASH_MAX,
        );
        if let Some(rgb) = f.shine {
            let (outline, glint) = crate::hud::model::shine_parts();
            frame.figure_shine(model, &f.pose, f.feet, rgb, outline, glint, eye);
        }
        if dist < SHADOW_FAR && f.radius > 0.0 {
            if let Some(g) = ground(f.feet) {
                let h = (f.feet.y - g).max(0.0);
                frame.blob(
                    Vec3::new(f.feet.x, g, f.feet.z),
                    f.radius * (1.0 - 0.05 * h.min(6.0)),
                    0.42 / (1.0 + 0.4 * h),
                );
            }
        }
    }
    out
}

/// A health bar over a figure.
#[derive(Clone, Debug)]
pub struct Bar {
    /// The figure's id, so a bar's trail of lost health survives from one frame to the next.
    pub id: u32,
    /// Health as a whole number of points, for the segment ticks (one tick every ten points).
    pub max: f32,
    /// A hostile bar is red; a passive one is green.
    pub hostile: bool,
    /// The heart tab's glyph, when the game has one.
    pub icon: Option<&'static Mono>,
    /// The point above the head it hangs from.
    pub at: Vec3,
    /// 0 to 1 of the bar full.
    pub fill: f32,
    /// 0 to 1: its fade.
    pub alpha: f32,
    /// The name over the bar, and the value on it ("12/20").
    pub name: String,
    /// A tag printed before the name in the pixel number font, in its own colour (a level, "Lv. 12"), if the game
    /// gives one.
    pub tag: Option<(String, [u8; 3])>,
    pub value: String,
}

/// A floating number.
#[derive(Clone, Debug)]
pub struct Pop {
    pub at: Vec3,
    pub text: String,
    /// Drawn large and gold.
    pub crit: bool,
    /// 0 to 1 through its rise and fade.
    pub age: f32,
    /// The icon drawn each side of a crit.
    pub icon: Option<&'static crate::menu::sprite::Mono>,
}

/// Where `w` lands on the screen `rect`, or None behind the camera.
fn project(view_proj: Mat4, rect: egui::Rect, w: Vec3) -> Option<(Pos2, f32)> {
    let clip = view_proj * w.extend(1.0);
    if clip.w <= 0.1 {
        return None;
    }
    let ndc = clip.truncate() / clip.w;
    if ndc.x.abs() > 1.2 || ndc.y.abs() > 1.2 {
        return None;
    }
    Some((
        Pos2::new(
            rect.left() + (ndc.x * 0.5 + 0.5) * rect.width(),
            rect.top() + (0.5 - ndc.y * 0.5) * rect.height(),
        ),
        clip.w,
    ))
}

/// A colour pulled toward the marker's dark badge as it fades (the glyph painter takes a plain colour).
fn fade_rgb(c: [u8; 3], a: f32) -> [u8; 3] {
    let f = |i: usize| (INK[i] as f32 + (c[i] as f32 - INK[i] as f32) * a.clamp(0.0, 1.0)) as u8;
    [f(0), f(1), f(2)]
}

fn rgba(c: [u8; 3], a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c[0], c[1], c[2], (a.clamp(0.0, 1.0) * 255.0) as u8)
}

fn chamfer(min: Pos2, max: Pos2, cut: f32) -> Vec<Pos2> {
    terrane_core::chamfer::chamfer_corners([min.x, min.y], [max.x, max.y], cut)
        .iter()
        .map(|p| Pos2::new(p[0], p[1]))
        .collect()
}

/// The bar's colours: glass behind, a lighter top row on the fill, a cream rim, blue-purple shade.
const GLASS: [u8; 3] = [0x22, 0x1E, 0x38];
const TROUGH: [u8; 3] = [0x2A, 0x1A, 0x2C];
const RED: ([u8; 3], [u8; 3]) = ([0xC8, 0x3C, 0x4C], [0xE8, 0x66, 0x6E]);
const GREEN: ([u8; 3], [u8; 3]) = ([0x5E, 0x9E, 0x62], [0x86, 0xC0, 0x7E]);
const RIM: [u8; 3] = [0xF2, 0xE6, 0xD0];
const SHADE: [u8; 3] = [0x16, 0x1A, 0x2C];
const WHITE: [u8; 3] = [0xF6, 0xF0, 0xE6];

/// Seconds a lost chunk of health stays on the bar before it drains, and the share of the bar it drains per second.
const GHOST_HOLD: f32 = 0.35;
const GHOST_DRAIN: f32 = 0.6;
/// Under this share of health the fill pulses.
const LOW: f32 = 0.25;

/// Per figure: the fill last frame, the lost chunk's top edge, and the hold left before it drains.
type Trail = (f32, f32, f32);

thread_local! {
    static TRAILS: RefCell<HashMap<u32, Trail>> = RefCell::new(HashMap::new());
}

/// Moves the lost-health trail one frame and returns where its top edge now sits (at or above `fill`).
fn ghost_of(id: u32, fill: f32, dt: f32, seen: &mut HashMap<u32, Trail>) -> f32 {
    let (prev, mut ghost, mut hold) =
        TRAILS.with(|t| t.borrow().get(&id).copied().unwrap_or((fill, fill, 0.0)));
    if fill < prev - 1e-4 {
        ghost = ghost.max(prev);
        hold = GHOST_HOLD;
    }
    if fill > ghost {
        ghost = fill;
    }
    if hold > 0.0 {
        hold -= dt;
    } else {
        ghost = (ghost - GHOST_DRAIN * dt).max(fill);
    }
    seen.insert(id, (fill, ghost, hold));
    ghost
}

/// Draws `bars` and `pops` over the world in the HUD's egui pass. `view_proj` is the camera of the frame drawn.
///
/// A bar is the HUD's health row in small: a heart tab and a glass bar with the count printed on it, the name floating
/// above. The bar is segmented every ten points, a cream chunk trails off after a hit, and the fill pulses when low.
pub fn overlay_ui(ctx: &egui::Context, view_proj: Mat4, bars: &[Bar], pops: &[Pop]) {
    if bars.is_empty() && pops.is_empty() {
        TRAILS.with(|t| t.borrow_mut().clear());
        return;
    }
    use crate::menu::look::{display_font, number_font};
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Background,
        egui::Id::unique("crowd-overlay"),
    ));
    let rect = ctx.content_rect();
    let (dt, now) = ctx.input(|i| (i.unstable_dt.min(0.1), i.time as f32));
    let mut seen = HashMap::new();
    // Nearest first, so a crowd far off drops the tags that would smear over a nearer one instead of printing them
    // on top of each other. The trail of every bar still moves.
    let depth_of = |b: &Bar| project(view_proj, rect, b.at).map_or(f32::MAX, |(_, d)| d);
    let mut order: Vec<&Bar> = bars.iter().collect();
    order.sort_by(|a, b| depth_of(a).total_cmp(&depth_of(b)));
    let mut taken: Vec<egui::Rect> = Vec::new();
    for b in order {
        let fill = b.fill.clamp(0.0, 1.0);
        // The trail moves even for a bar behind the camera, so it does not jump when the figure turns back.
        let ghost = ghost_of(b.id, fill, dt, &mut seen);
        let Some((p, depth)) = project(view_proj, rect, b.at) else {
            continue;
        };
        // A bar shrinks a little with distance, but stays readable.
        let k = (10.0 / depth.max(1.0)).clamp(0.55, 1.0);
        let a = b.alpha;
        let (tab_w, h, bar_w, gap) = (19.0 * k, 15.0 * k, 104.0 * k, 2.0 * k);
        let x0 = p.x - (tab_w + gap + bar_w) / 2.0;
        let (top, bottom) = (p.y - h, p.y);
        // The tag's footprint: the bar and the name over it.
        let foot = egui::Rect::from_min_max(
            Pos2::new(x0, top - 14.0 * k),
            Pos2::new(x0 + tab_w + gap + bar_w, bottom),
        );
        if taken.iter().any(|t| t.intersects(foot)) {
            continue;
        }
        taken.push(foot);
        let (fill_c, hi_c) = if b.hostile { RED } else { GREEN };
        let cut = 3.0 * k;
        let tab = egui::Rect::from_min_max(Pos2::new(x0, top), Pos2::new(x0 + tab_w, bottom));
        let panel = egui::Rect::from_min_max(
            Pos2::new(x0 + tab_w + gap, top),
            Pos2::new(x0 + tab_w + gap + bar_w, bottom),
        );
        for r in [tab, panel] {
            painter.add(Shape::convex_polygon(
                chamfer(r.min + Vec2::splat(1.5), r.max + Vec2::splat(1.5), cut),
                rgba(SHADE, a * 0.5),
                Stroke::NONE,
            ));
            painter.add(Shape::convex_polygon(
                chamfer(r.min, r.max, cut),
                rgba(RIM, a * 0.95),
                Stroke::NONE,
            ));
            painter.add(Shape::convex_polygon(
                chamfer(
                    r.min + Vec2::splat(1.0),
                    r.max - Vec2::splat(1.0),
                    (cut - 1.0).max(1.0),
                ),
                rgba(GLASS, a * 0.9),
                Stroke::NONE,
            ));
        }
        if let Some(icon) = b.icon {
            // A 14 cell glyph at about 0.7 point a cell fills ten points of the tab.
            draw_mono_centred(
                &painter,
                icon,
                if b.hostile { hi_c } else { hi_c },
                tab.center(),
                0.7 * k,
            );
        }
        // The trough, the trail, the fill (pulsing when low), and a tick every ten points.
        let inset = 3.0 * k;
        let trough = panel.shrink2(Vec2::new(inset, inset));
        painter.rect_filled(trough, 0.0, rgba(TROUGH, a));
        let at = |share: f32| trough.left() + trough.width() * share;
        if ghost > fill + 0.002 {
            let r = egui::Rect::from_min_max(
                Pos2::new(at(fill), trough.top()),
                Pos2::new(at(ghost), trough.bottom()),
            );
            painter.rect_filled(r, 0.0, rgba(RIM, a * 0.85));
        }
        if fill > 0.002 {
            let pulse = if fill < LOW {
                0.18 * (0.5 + 0.5 * (now * 6.0).sin())
            } else {
                0.0
            };
            let lift =
                |c: [u8; 3]| [0, 1, 2].map(|i| (c[i] as f32 + (255.0 - c[i] as f32) * pulse) as u8);
            let r = egui::Rect::from_min_max(trough.min, Pos2::new(at(fill), trough.bottom()));
            painter.rect_filled(r, 0.0, rgba(lift(fill_c), a));
            let line = egui::Rect::from_min_max(
                trough.min,
                Pos2::new(r.right(), trough.top() + (1.5 * k).max(1.0)),
            );
            painter.rect_filled(line, 0.0, rgba(lift(hi_c), a));
        }
        let segs = ((b.max / 10.0).round() as usize).clamp(1, 20);
        for i in 1..segs {
            let x = at(i as f32 / segs as f32);
            let tick = egui::Rect::from_min_max(
                Pos2::new(x - 0.5, trough.top()),
                Pos2::new(x + 0.5, trough.bottom()),
            );
            painter.rect_filled(tick, 0.0, rgba(SHADE, a * 0.75));
        }
        // The count, printed on the bar with a one point outline so it reads on red, green and the trough alike.
        let size = (7.0 * k).round().max(6.0);
        let centre = trough.center();
        for d in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
            painter.text(
                centre + Vec2::new(d.0, d.1),
                Align2::CENTER_CENTER,
                &b.value,
                number_font(size),
                rgba(SHADE, a),
            );
        }
        painter.text(
            centre,
            Align2::CENTER_CENTER,
            &b.value,
            number_font(size),
            rgba(WHITE, a),
        );
        // The name floats over the row, centred, with a soft shadow.
        let nsize = (13.0 * k).round().max(10.0);
        let mut name_at = Pos2::new(p.x, top - 3.0 * k);
        if let Some((tag, rgb)) = &b.tag {
            // The tag and the name share one centred line: the tag's left edge is where the pair starts.
            let tfont = number_font(nsize * 1.4);
            let gap = 4.0 * k;
            let tw = painter
                .layout_no_wrap(tag.clone(), tfont.clone(), Color32::WHITE)
                .size()
                .x;
            let nw = painter
                .layout_no_wrap(b.name.clone(), display_font(nsize), Color32::WHITE)
                .size()
                .x;
            let left = p.x - (tw + gap + nw) * 0.5;
            let tag_at = Pos2::new(left, name_at.y + 2.0 * k);
            painter.text(
                tag_at + Vec2::new(1.0, 1.0),
                Align2::LEFT_BOTTOM,
                tag,
                tfont.clone(),
                rgba(SHADE, a * 0.85),
            );
            painter.text(tag_at, Align2::LEFT_BOTTOM, tag, tfont, rgba(*rgb, a));
            name_at.x = left + tw + gap + nw * 0.5;
        }
        painter.text(
            name_at + Vec2::new(1.0, 1.0),
            Align2::CENTER_BOTTOM,
            &b.name,
            display_font(nsize),
            rgba(SHADE, a * 0.85),
        );
        painter.text(
            name_at,
            Align2::CENTER_BOTTOM,
            &b.name,
            display_font(nsize),
            rgba(RIM, a),
        );
    }
    TRAILS.with(|t| *t.borrow_mut() = seen);
    // The numbers sit on the foreground layer, over the HUD, so a hit near the top of the screen is never hidden.
    let top = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::unique("crowd-numbers"),
    ));
    for pop in pops {
        let Some((p, depth)) = project(view_proj, rect, pop.at) else {
            continue;
        };
        // The side the arc leans to comes from where the hit landed, so quick hits fan out rather than stack.
        let seed = pop.at.x.to_bits() ^ pop.at.z.to_bits().rotate_left(7);
        crate::damage_num::paint(
            &top,
            p,
            rect.height(),
            &crate::damage_num::Number {
                text: &pop.text,
                kind: if pop.crit {
                    crate::damage_num::Kind::Crit
                } else {
                    crate::damage_num::Kind::Hit
                },
                age: pop.age,
                seed,
                life: POPUP_SECONDS,
                far: depth > 28.0,
                icon: pop.icon,
            },
        );
    }
}

/// How long a floating number lives, in seconds (the game's `POPUP_TIME`), for the shimmer's clock.
const POPUP_SECONDS: f32 = 1.2;

#[cfg(test)]
mod tests {
    use super::*;
    use terrane_core::anim::{Cell, Part, HIPS, JOINTS};

    fn block_rig(n: i16) -> Rig {
        let mut cells = Vec::new();
        for x in 0..n {
            for y in 0..n {
                for z in 0..n {
                    cells.push(Cell {
                        p: [x - n / 2, y, z - n / 2],
                        rgb: [200, 180, 160],
                    });
                }
            }
        }
        Rig {
            parts: vec![Part { joint: HIPS, cells }],
            pivots: [[0.0, 4.0, 0.0]; JOINTS],
            scale: 0.1,
        }
    }

    #[test]
    fn far_figures_draw_coarse_and_hidden_ones_not_at_all() {
        let crowd = Crowd::new(&[block_rig(8)], &[]);
        let fig = |z: f32| Figure {
            model: 0,
            pose: Pose::default(),
            feet: Vec3::new(0.0, 0.0, z),
            flash: 0.0,
            radius: 0.4,
            shine: None,
        };
        let mut f = Frame::default();
        let d = draw(&mut f, &crowd, &[fig(-5.0)], Vec3::Y, Vec3::NEG_Z, |_| None);
        assert_eq!(d.near, 1);
        let near_verts = f.world.len();
        f.clear();
        let d = draw(&mut f, &crowd, &[fig(-40.0)], Vec3::Y, Vec3::NEG_Z, |_| {
            None
        });
        assert_eq!(d.far, 1);
        assert!(f.world.len() * 3 < near_verts, "coarse is cheaper");
        f.clear();
        let d = draw(
            &mut f,
            &crowd,
            &[fig(10.0), fig(-200.0)],
            Vec3::Y,
            Vec3::NEG_Z,
            |_| None,
        );
        assert_eq!(d.culled, 2);
        assert!(f.world.is_empty());
    }

    #[test]
    fn a_flash_turns_the_figure_red() {
        let crowd = Crowd::new(&[block_rig(4)], &[]);
        let mut f = Frame::default();
        let fig = Figure {
            model: 0,
            pose: Pose::default(),
            feet: Vec3::new(0.0, 0.0, -4.0),
            flash: 1.0,
            radius: 0.4,
            shine: None,
        };
        draw(&mut f, &crowd, &[fig], Vec3::Y, Vec3::NEG_Z, |_| None);
        assert!(f.world.iter().all(|v| v.rgba[0] > v.rgba[2]));
    }
}

/// A name over a figure that is not a foe (a townsperson), with an optional line of speech in a bubble above it.
#[derive(Clone, Debug)]
pub struct Bubble {
    /// The point over the head it hangs from.
    pub at: Vec3,
    /// The name, and a second smaller line under it (a trade), drawn in the display font.
    pub name: String,
    pub role: String,
    /// What the figure says, if anything, and 0 to 1 through showing it (it fades in and out at the ends).
    pub speech: Option<(String, f32)>,
    /// 0 to 1: the plate's fade (with distance).
    pub alpha: f32,
    /// A marker over the head (work on offer, a hand-in ready), drawn above the plate. A bubble with no name and no
    /// role is a marker alone (seen from further than a plate is).
    pub mark: Option<Mark>,
    /// 0 to 1: the marker's own fade (with distance); the plate has `alpha`.
    pub mark_alpha: f32,
}

/// A glyph over a head.
#[derive(Clone, Copy, Debug)]
pub struct Mark {
    pub glyph: &'static [&'static str],
    pub rgb: [u8; 3],
    /// Pulses (a ring that swells) to say "ready now".
    pub pulse: bool,
}

/// The bubble's colours: the same glass and cream rim as the health bars, gold for the role.
const GOLD: [u8; 3] = [0xE6, 0xBC, 0x5A];
const INK: [u8; 3] = [0x2E, 0x28, 0x48];
const PAPER: [u8; 3] = [0xF6, 0xEE, 0xDC];

/// Draws name plates and speech bubbles over the world in the HUD's egui pass, nearest on top. A bubble is a cream
/// paper card with a chamfered rim and a small tail down to the head; its words are typed out over the first fifth of
/// its life and it fades in the last fifth.
pub fn bubbles_ui(ctx: &egui::Context, view_proj: Mat4, bubbles: &[Bubble]) {
    if bubbles.is_empty() {
        return;
    }
    use crate::menu::look::{body_font, display_font};
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Background,
        egui::Id::unique("crowd-bubbles"),
    ));
    let rect = ctx.content_rect();
    let mut order: Vec<(&Bubble, Pos2, f32)> = bubbles
        .iter()
        .filter_map(|b| project(view_proj, rect, b.at).map(|(p, d)| (b, p, d)))
        .collect();
    // Far ones first, so the nearest draws over them.
    order.sort_by(|a, b| b.2.total_cmp(&a.2));
    // Pass 1: every name tag, on a soft glass backing so a pale sky or wall behind cannot wash it out. Their boxes
    // are kept so no speech bubble is laid over a tag (pass 2).
    let mut taken: Vec<egui::Rect> = Vec::new();
    let now = ctx.input(|i| i.time) as f32;
    for (b, p, depth) in &order {
        let k = (9.0 / depth.max(1.0)).clamp(0.6, 1.0);
        let a = b.alpha.clamp(0.0, 1.0);
        let nsize = (13.0 * k).round().max(10.0);
        let rsize = (10.0 * k).round().max(8.0);
        // The marker sits over the plate (or over the head when there is none), bobbing a little.
        if let Some(m) = b.mark {
            let ma = b.mark_alpha.clamp(0.0, 1.0);
            if ma > 0.01 {
                let plate = if b.name.is_empty() && b.role.is_empty() || a <= 0.01 {
                    0.0
                } else {
                    rsize + nsize + 12.0 * k
                };
                let bob = (now * 2.4 + p.x * 0.05).sin() * 2.0 * k;
                let c = Pos2::new(p.x, p.y - plate - 13.0 * k + bob);
                let half = 11.0 * k;
                let badge = egui::Rect::from_center_size(c, Vec2::splat(half * 2.0));
                let pulse = if m.pulse {
                    0.5 + 0.5 * (now * 4.0).sin()
                } else {
                    0.0
                };
                if m.pulse {
                    let grow = 2.0 + 4.0 * pulse;
                    painter.add(Shape::convex_polygon(
                        chamfer(
                            badge.min - Vec2::splat(grow),
                            badge.max + Vec2::splat(grow),
                            5.0 * k,
                        ),
                        rgba(m.rgb, ma * 0.28 * (1.0 - pulse * 0.5)),
                        Stroke::NONE,
                    ));
                }
                painter.add(Shape::convex_polygon(
                    chamfer(badge.min, badge.max, 4.0 * k),
                    rgba(INK, ma * 0.72),
                    Stroke::new(1.0, rgba(m.rgb, ma * 0.9)),
                ));
                let px = if *depth < 18.0 { 1.0 } else { 0.75 };
                draw_mono_centred(&painter, m.glyph, fade_rgb(m.rgb, ma), c, px);
                taken.push(badge.expand(3.0 * k));
            }
        }
        if a <= 0.01 || b.name.is_empty() && b.role.is_empty() {
            continue;
        }
        let role_at = Pos2::new(p.x, p.y);
        let name_at = Pos2::new(p.x, p.y - rsize - 2.0 * k);
        let name_g = painter.layout_no_wrap(b.name.clone(), display_font(nsize), rgba(WHITE, a));
        let role_g = painter.layout_no_wrap(b.role.clone(), display_font(rsize), rgba(GOLD, a));
        let w = name_g.size().x.max(role_g.size().x) + 10.0 * k;
        let tag = egui::Rect::from_min_max(
            Pos2::new(p.x - w / 2.0, name_at.y - nsize - 3.0 * k),
            Pos2::new(p.x + w / 2.0, role_at.y + 2.0 * k),
        );
        painter.add(Shape::convex_polygon(
            chamfer(tag.min, tag.max, 3.0 * k),
            rgba(INK, a * 0.42),
            Stroke::NONE,
        ));
        taken.push(tag);
        for (text, at, font, col) in [
            (&b.name, name_at, display_font(nsize), WHITE),
            (&b.role, role_at, display_font(rsize), GOLD),
        ] {
            if text.is_empty() {
                continue;
            }
            painter.text(
                at + Vec2::new(1.0, 1.0),
                Align2::CENTER_BOTTOM,
                text,
                font.clone(),
                rgba(SHADE, a * 0.85),
            );
            painter.text(at, Align2::CENTER_BOTTOM, text, font, rgba(col, a));
        }
    }
    // Pass 2: the speech bubbles, nearest last, each lifted clear of every tag and bubble already placed.
    for (b, p, depth) in order {
        let k = (9.0 / depth.max(1.0)).clamp(0.6, 1.0);
        let a = b.alpha.clamp(0.0, 1.0);
        if a <= 0.01 {
            continue;
        }
        let nsize = (13.0 * k).round().max(10.0);
        let rsize = (10.0 * k).round().max(8.0);
        let name_at = Pos2::new(p.x, p.y - rsize - 2.0 * k);
        let Some((words, u)) = &b.speech else {
            continue;
        };
        let u = u.clamp(0.0, 1.0);
        let fade = a * (u / 0.06).min(1.0) * ((1.0 - u) / 0.2).min(1.0);
        if fade <= 0.01 {
            continue;
        }
        // Typed out over the first fifth.
        let n = words.chars().count();
        let shown = ((u / 0.2).min(1.0) * n as f32).ceil() as usize;
        let text: String = words.chars().take(shown.max(1)).collect();
        let font = body_font((12.0 * k).round().max(9.0));
        let wrap = 200.0 * k;
        // Lay out the whole line to size the card, so it does not grow as the words appear.
        let full = painter.layout(words.clone(), font.clone(), rgba(INK, fade), wrap);
        let part = painter.layout(text, font, rgba(INK, fade), wrap);
        let pad = Vec2::new(8.0 * k, 5.0 * k);
        let size = full.size() + pad * 2.0;
        let bottom = name_at.y - nsize - 8.0 * k;
        let mut card =
            egui::Rect::from_min_size(Pos2::new(p.x - size.x / 2.0, bottom - size.y), size);
        // Lift it above anything it would cover (a few passes settle a short stack).
        for _ in 0..8 {
            let Some(hit) = taken
                .iter()
                .filter(|r| r.intersects(card.expand(2.0 * k)))
                .map(|r| r.top())
                .reduce(f32::min)
            else {
                break;
            };
            card = card.translate(Vec2::new(0.0, hit - 4.0 * k - card.bottom()));
        }
        taken.push(card);
        let cut = 4.0 * k;
        painter.add(Shape::convex_polygon(
            chamfer(
                card.min + Vec2::splat(2.0),
                card.max + Vec2::splat(2.0),
                cut,
            ),
            rgba(SHADE, fade * 0.45),
            Stroke::NONE,
        ));
        painter.add(Shape::convex_polygon(
            chamfer(card.min, card.max, cut),
            rgba(GOLD, fade),
            Stroke::NONE,
        ));
        painter.add(Shape::convex_polygon(
            chamfer(
                card.min + Vec2::splat(1.5),
                card.max - Vec2::splat(1.5),
                (cut - 1.0).max(1.0),
            ),
            rgba(PAPER, fade),
            Stroke::NONE,
        ));
        // The tail: a small notch below the card's middle.
        let t = 5.0 * k;
        painter.add(Shape::convex_polygon(
            vec![
                Pos2::new(p.x - t, card.bottom() - 1.5),
                Pos2::new(p.x + t, card.bottom() - 1.5),
                Pos2::new(p.x, card.bottom() + t),
            ],
            rgba(PAPER, fade),
            Stroke::NONE,
        ));
        painter.galley(card.min + pad, part, rgba(INK, fade));
    }
}
