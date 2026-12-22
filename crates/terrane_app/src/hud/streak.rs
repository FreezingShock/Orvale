//! Pickup streaks. While items of one kind keep arriving, one big icon and a rolling "+N" stand beside the crosshair and
//! grow. When the player stops, the icon winds up, bursts into a crowd of tiny copies of itself, and each copy flies to
//! where the items really went: a hotbar slot, the bag button or the sack button, shared out by what each place took.
//!
//! Cost: the crowd never holds more than the caller's cap, every icon's place is worked out from its age (no
//! per-frame physics), and a burst is one mesh with one texture, looked up once. Lines and icons live in screen points
//! round the screen's centre. The module knows no item or game: `K` is whatever the caller keys an icon by.
use super::gain_feed::{stroked, Rgb};
use egui::epaint::Vertex;
use egui::{pos2, vec2, Color32, Context, Id, LayerId, Mesh, Order, Pos2, Rect, TextureId, Vec2};
use std::f32::consts::{PI, TAU};

/// The most icons in the air, and the choices a settings page offers (0 turns the burst off; the count just fades).
pub const MAX_ICONS: u8 = 64;
pub const ICON_CHOICES: [u8; 5] = [0, 16, 32, 48, MAX_ICONS];

/// Seconds without a gain before a streak ends, then the wind-up before it bursts. A gain in either keeps it going.
pub const HOLD: f32 = 1.0;
pub const WINDUP: f32 = 0.28;
/// A streak this long past its burst (the HUD was hidden) is dropped unseen.
const STALE: f32 = 3.0;
/// Seconds the number takes to roll from the old count to the new one.
const ROLL: f32 = 0.16;
/// Lines drawn at once, oldest on top. Others wait their turn; they still burst.
const LINES: usize = 4;
const LINE_STEP: f32 = 40.0;
const NUMBER: f32 = 22.0;
/// The first line's left middle, from the screen's centre.
const LINE_AT: Vec2 = vec2(30.0, 28.0);

/// Seconds the crowd takes to fan out, the least it hangs, how long the releases spread over, and one flight's length.
const FAN: f32 = 0.34;
const HANG: f32 = 0.42;
const RELEASE: f32 = 0.55;
const FLIGHT: [f32; 2] = [0.5, 0.68];
/// Icon side in points: a burst of few, a full burst, and any icon as it lands.
const SIDE: [f32; 2] = [24.0, 17.0];
const SIDE_END: f32 = 13.0;
/// Seconds the ring of pixels round a burst lasts, and how many pixels it has.
const RING: f32 = 0.35;
const RING_BITS: usize = 14;

/// Context-memory ids the HUD's buttons share with the flight: a button writes its rectangle, and reads back how
/// hard icons are landing on it (0 to 1).
pub const SACK_RECT: &str = "hud_streak_sack_rect";
pub const BAG_RECT: &str = "hud_streak_bag_rect";
pub const SACK_KNOCK: &str = "hud_streak_sack_knock";
pub const BAG_KNOCK: &str = "hud_streak_bag_knock";

/// Whole-frame times over a burst, against the same number of frames just before it, printed once the last icon lands.
#[derive(Default)]
pub struct BurstTimer {
    last: Option<std::time::Instant>,
    /// The latest frames with no icon in the air, newest last.
    calm: std::collections::VecDeque<f32>,
    burst: Vec<f32>,
    icons: usize,
}

impl BurstTimer {
    const CALM: usize = 240;

    /// Called once a frame with the icons in the air.
    pub fn frame(&mut self, live: usize) {
        let now = std::time::Instant::now();
        let Some(last) = self.last.replace(now) else {
            return;
        };
        let ms = (now - last).as_secs_f32() * 1e3;
        // The time since the last frame belongs to that frame, so the first with icons counts as calm.
        if self.icons > 0 {
            self.burst.push(ms);
        } else {
            self.calm.push_back(ms);
            if self.calm.len() > Self::CALM {
                self.calm.pop_front();
            }
        }
        if live == 0 && self.icons > 0 {
            let stat = |v: &[f32]| {
                let sum: f32 = v.iter().sum();
                let worst = v.iter().copied().fold(0.0, f32::max);
                (sum / v.len().max(1) as f32, worst)
            };
            let calm = self.calm.make_contiguous();
            let (b, c) = (stat(&self.burst), stat(calm));
            eprintln!(
                "pickup burst: {} icons, {} frames, mean {:.2} ms, worst {:.2} ms; {} frames before: mean {:.2} ms, worst {:.2} ms",
                self.icons,
                self.burst.len(),
                b.0,
                b.1,
                calm.len(),
                c.0,
                c.1
            );
            self.burst.clear();
            self.icons = 0;
        }
        self.icons = if live == 0 { 0 } else { self.icons.max(live) };
    }
}

/// Where items went.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dest {
    /// A hotbar slot, from 0.
    Slot(usize),
    /// The bag's other slots.
    Bag,
    Sack,
}

/// `TERRANE_PICKUP_FLY=off` turns the burst off whatever the setting says, for an A/B.
pub fn enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("TERRANE_PICKUP_FLY").map_or(true, |v| v != "off"))
}

struct Line<K> {
    key: K,
    rgb: Rgb,
    tex: Option<TextureId>,
    count: u32,
    /// The count on screen when the last gain landed: the number rolls up from here.
    prev: u32,
    born: f32,
    last: f32,
    /// Which way the last gain knocked the icon, 1 or -1.
    kick: f32,
    /// Where the line stands, in rows; it slides up as lines above it leave.
    row: f32,
    took: Vec<(Dest, u32)>,
}

impl<K> Line<K> {
    fn shown(&self, now: f32) -> u32 {
        let t = ((now - self.last) / ROLL).clamp(0.0, 1.0);
        let span = self.count.saturating_sub(self.prev) as f32;
        (self.prev as f32 + span * t * (2.0 - t)).round() as u32
    }

    fn due(&self) -> f32 {
        self.last + HOLD + WINDUP
    }

    /// The icon's side in points: a long streak's icon is bigger, up to half again at 64 items.
    fn side(&self, now: f32) -> f32 {
        28.0 * (1.0 + 0.5 * ((self.shown(now).max(1) as f32).log2() / 6.0).min(1.0))
    }
}

/// One tiny icon: all of its motion follows from these and its age.
struct Bit {
    dest: Dest,
    /// Where the fan throws it, from the burst's centre.
    fan: Vec2,
    wait: f32,
    dur: f32,
    turn: f32,
    spin: f32,
    side: f32,
}

struct Crowd<K> {
    key: K,
    rgb: Rgb,
    tex: Option<TextureId>,
    born: f32,
    from: Vec2,
    bits: Vec<Bit>,
}

pub struct Streaks<K> {
    lines: Vec<Line<K>>,
    crowds: Vec<Crowd<K>>,
    seed: u32,
    seen: f32,
    sack_hit: f32,
    bag_hit: f32,
}

impl<K> Default for Streaks<K> {
    fn default() -> Self {
        Streaks {
            lines: Vec::new(),
            crowds: Vec::new(),
            seed: 0x9E37_79B9,
            seen: 0.0,
            sack_hit: f32::NEG_INFINITY,
            bag_hit: f32::NEG_INFINITY,
        }
    }
}

/// Shares `n` icons between places by what each `took`, largest remainder first. A place that took anything gets at
/// least one icon while there are enough to go round.
pub fn share(n: u32, took: &[(Dest, u32)]) -> Vec<(Dest, u32)> {
    let all: u64 = took.iter().map(|t| u64::from(t.1)).sum();
    if all == 0 {
        return Vec::new();
    }
    let part = |c: u32| u64::from(n) * u64::from(c);
    let floor = u32::from(n as usize >= took.len());
    let mut out: Vec<(Dest, u32)> = took
        .iter()
        .map(|&(d, c)| (d, ((part(c) / all) as u32).max(floor.min(c))))
        .collect();
    // How far a place is under its true share (negative: over it).
    let owed = |i: usize, have: u32| part(took[i].1) as i64 - i64::from(have) * all as i64;
    loop {
        let sum: u32 = out.iter().map(|o| o.1).sum();
        if sum == n {
            return out;
        }
        if sum < n {
            let i = (0..out.len()).max_by_key(|&i| owed(i, out[i].1));
            out[i.unwrap_or(0)].1 += 1;
        } else {
            let i = (0..out.len())
                .filter(|&i| out[i].1 > floor)
                .min_by_key(|&i| owed(i, out[i].1));
            match i {
                Some(i) => out[i].1 -= 1,
                None => return out,
            }
        }
    }
}

impl<K: Clone + PartialEq> Streaks<K> {
    fn rand(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }

    /// `n` items of `key` reached `dest` at `now`: they join the item's streak, or start one.
    pub fn add(&mut self, key: &K, rgb: Rgb, dest: Dest, n: u32, now: f32) {
        if n == 0 {
            return;
        }
        self.lines.retain(|l| now - l.due() < STALE);
        let rows = self.lines.len();
        let i = match self.lines.iter().position(|l| l.key == *key) {
            Some(i) => i,
            None => {
                self.lines.push(Line {
                    key: key.clone(),
                    rgb,
                    tex: None,
                    count: 0,
                    prev: 0,
                    born: now,
                    last: now,
                    kick: 1.0,
                    row: rows as f32,
                    took: Vec::new(),
                });
                rows
            }
        };
        let l = &mut self.lines[i];
        // One pickup can fill several places in one frame: that is one gain, so the icon is knocked once.
        if l.last != now {
            l.prev = l.shown(now);
            l.last = now;
            l.kick = -l.kick;
        }
        l.count = l.count.saturating_add(n);
        match l.took.iter_mut().find(|t| t.0 == dest) {
            Some(t) => t.1 = t.1.saturating_add(n),
            None => l.took.push((dest, n)),
        }
    }

    /// Icons in the air.
    pub fn live(&self) -> usize {
        self.crowds.iter().map(|c| c.bits.len()).sum()
    }

    /// Drops every line and icon (a menu opened over them).
    pub fn clear(&mut self) {
        self.lines.clear();
        self.crowds.clear();
    }

    /// Moves everything on to `now`: lands icons (each landing is pushed to `landed` with its item's colour) and bursts
    /// the streaks that ended, with at most `cap` icons in the air. With `cap` 0 an ended streak only fades.
    pub fn update(&mut self, now: f32, cap: usize, landed: &mut Vec<(Dest, Rgb)>) {
        let dt = (now - self.seen).clamp(0.0, 0.1);
        self.seen = now;
        for c in &mut self.crowds {
            let (age, rgb) = (now - c.born, c.rgb);
            c.bits.retain(|b| {
                let flying = age < b.wait + b.dur;
                if !flying {
                    landed.push((b.dest, rgb));
                }
                flying
            });
        }
        self.crowds
            .retain(|c| !c.bits.is_empty() || now - c.born < RING);
        for (d, _) in landed.iter() {
            match d {
                Dest::Sack => self.sack_hit = now,
                Dest::Bag => self.bag_hit = now,
                Dest::Slot(_) => {}
            }
        }
        self.lines.retain(|l| now - l.due() < STALE);
        if cap == 0 {
            self.lines.retain(|l| now < l.due());
        } else {
            self.burst_due(now, cap);
        }
        let ease = 1.0 - (-14.0 * dt).exp();
        for (i, l) in self.lines.iter_mut().enumerate() {
            l.row += (i as f32 - l.row) * ease;
        }
    }

    fn burst_due(&mut self, now: f32, cap: usize) {
        let want = |l: &Line<K>| (l.count as usize).min(cap);
        let mut asked: usize = self.lines.iter().filter(|l| now >= l.due()).map(want).sum();
        let mut free = cap.saturating_sub(self.live());
        let mut i = 0;
        while i < self.lines.len() {
            let w = want(&self.lines[i]);
            if now < self.lines[i].due() {
                i += 1;
                continue;
            }
            // Streaks ending together share the room by size. One with next to no room holds its wind-up instead,
            // until enough of the last crowd has landed.
            let n = w.min((w * free).div_ceil(asked.max(1)));
            asked -= w;
            if n < w.min((cap / 4).max(1)) {
                i += 1;
                continue;
            }
            free -= n;
            let l = self.lines.remove(i);
            self.burst(l, n as u32, now);
        }
    }

    fn burst(&mut self, l: Line<K>, n: u32, now: f32) {
        // Mixed so each place's icons leave evenly through the release, not one place after the other.
        let mut order: Vec<(f32, Dest)> = Vec::with_capacity(n as usize);
        for (d, c) in share(n, &l.took) {
            order.extend((0..c).map(|j| ((j as f32 + 0.5) / c as f32, d)));
        }
        order.sort_by(|a, b| a.0.total_cmp(&b.0));
        let full = (n as f32 / f32::from(MAX_ICONS)).min(1.0);
        let reach = 34.0 + 62.0 * full.sqrt();
        let side = SIDE[0] + (SIDE[1] - SIDE[0]) * full;
        let base = self.rand() * TAU;
        let mut bits = Vec::with_capacity(order.len());
        for (i, (_, dest)) in order.into_iter().enumerate() {
            let (a, b, c, d) = (self.rand(), self.rand(), self.rand(), self.rand());
            let f = i as f32 / n as f32;
            // A sunflower: the golden angle fills the disc evenly at any count, and the inner icons leave first. The noise
            // keeps it from looking laid out.
            let ang = base + i as f32 * 2.399_963 + (a - 0.5) * 0.5;
            let r = reach * (0.2 + 0.8 * ((i as f32 + 0.5) / n as f32).sqrt());
            let sign = if b < 0.5 { -1.0 } else { 1.0 };
            bits.push(Bit {
                dest,
                fan: vec2(ang.cos(), ang.sin() * 0.85) * r * (0.85 + 0.3 * b),
                wait: HANG + RELEASE * f * full.sqrt() + 0.06 * c,
                dur: FLIGHT[0] + (FLIGHT[1] - FLIGHT[0]) * d,
                turn: (a - 0.5) * PI,
                spin: sign * (3.0 + 5.0 * c),
                side: side * (0.8 + 0.4 * d),
            });
        }
        self.crowds.push(Crowd {
            from: icon_at(&l),
            key: l.key,
            rgb: l.rgb,
            tex: l.tex,
            born: now,
            bits,
        });
    }

    /// Draws the lines and the icons over the HUD. `place` says where a destination is, and `icon` gives a key's
    /// texture (asked once a streak). Writes the buttons' knocks for them to read next frame.
    pub fn paint(
        &mut self,
        ctx: &Context,
        now: f32,
        cap: usize,
        place: impl Fn(Dest) -> Rect,
        icon: impl Fn(&K) -> TextureId,
    ) {
        let knock = |hit: f32| (1.0 - (now - hit) / 0.2).clamp(0.0, 1.0);
        let (sack, bag) = (knock(self.sack_hit), knock(self.bag_hit));
        ctx.data_mut(|d| {
            d.insert_temp(Id::new(SACK_KNOCK), sack);
            d.insert_temp(Id::new(BAG_KNOCK), bag);
        });
        if self.lines.is_empty() && self.crowds.is_empty() {
            return;
        }
        let p = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("pickup-streak")));
        let centre = ctx.content_rect().center();
        for l in self.lines.iter_mut().take(LINES) {
            let tex = *l.tex.get_or_insert_with(|| icon(&l.key));
            paint_line(&p, l, tex, centre, now, cap > 0);
        }
        for c in &mut self.crowds {
            let age = now - c.born;
            let from = centre + c.from;
            paint_ring(&p, from, c.rgb, age);
            let tex = *c.tex.get_or_insert_with(|| icon(&c.key));
            let mut mesh = Mesh::with_texture(tex);
            mesh.reserve_vertices(c.bits.len() * 8);
            mesh.reserve_triangles(c.bits.len() * 4);
            let mut last: Option<(Dest, Pos2)> = None;
            for b in &c.bits {
                let to = match last {
                    Some((d, at)) if d == b.dest => at,
                    _ => place(b.dest).center(),
                };
                last = Some((b.dest, to));
                let (at, turn, side, alpha) = pose(b, age, from, to);
                icon_quad(&mut mesh, at, side, turn, alpha);
            }
            p.add(mesh);
        }
        ctx.request_repaint();
    }
}

/// Where an icon `age` seconds into its burst is: its centre, turn, side and opacity.
fn pose(b: &Bit, age: f32, from: Pos2, to: Pos2) -> (Pos2, f32, f32, f32) {
    let out = 1.0 - (1.0 - (age / FAN).min(1.0)).powi(3);
    let u = ((age - b.wait) / b.dur).clamp(0.0, 1.0);
    // Slow off the mark, fast into the slot.
    let e = u * u * (0.4 + 0.6 * u);
    let bob = (age * 5.0 + b.turn * 2.0).sin() * 2.5 * out * (1.0 - u);
    let a = from + b.fan * out + vec2(0.0, bob);
    // The path first carries on the way the burst threw it, and up a little, then swings down onto its target.
    let ctrl = a + b.fan * 0.9 + vec2((to.x - a.x) * 0.25, -46.0);
    let v = 1.0 - e;
    let at = (a.to_vec2() * v * v + ctrl.to_vec2() * 2.0 * v * e + to.to_vec2() * e * e).to_pos2();
    let turn = (b.turn + b.spin * age) * v;
    let grow = 0.45 + 0.55 * (age / 0.12).min(1.0);
    let side = (b.side + (SIDE_END - b.side) * e) * grow;
    (at, turn, side, ((1.0 - u) / 0.08).min(1.0))
}

/// The middle of a line's icon, from the screen's centre.
fn icon_at<K>(l: &Line<K>) -> Vec2 {
    LINE_AT + vec2(16.0, l.row.min(LINES as f32 - 1.0) * LINE_STEP)
}

/// One streak: the icon, swaying, knocked round by each gain, then the number. In the wind-up the icon swells and shakes
/// harder and harder while the number goes.
fn paint_line<K>(
    p: &egui::Painter,
    l: &Line<K>,
    tex: TextureId,
    centre: Pos2,
    now: f32,
    bursts: bool,
) {
    let since = now - l.last;
    let enter = ((now - l.born) / 0.14).clamp(0.0, 1.0);
    let w = ((since - HOLD) / WINDUP).clamp(0.0, 1.0);
    let hop = (-9.0 * since).exp();
    let mut turn =
        (now * 2.4).sin() * 0.1 + l.kick * 0.5 * (-6.0 * since).exp() * (16.0 * since).cos();
    let mut side = l.side(now) * (0.4 + 0.6 * enter) * (1.0 + 0.24 * hop);
    let mut fade = enter;
    if bursts {
        turn += (since * 70.0).sin() * 0.24 * w;
        // A short squeeze, then a swell: the breath before the pop.
        side *= 1.0 - 0.16 * (w * PI).sin() + 0.32 * w * w;
    } else {
        fade *= 1.0 - w;
    }
    let at = centre + icon_at(l) - vec2(0.0, 5.0 * hop);
    let mut mesh = Mesh::with_texture(tex);
    icon_quad(&mut mesh, at, side, turn, fade);
    p.add(mesh);
    let text = format!("+{}", l.shown(now));
    let left = pos2(centre.x + LINE_AT.x + 40.0, at.y - 2.0 * hop);
    let ink = fade * if bursts { 1.0 - w } else { 1.0 };
    if ink > 0.0 {
        stroked(p, left, &text, NUMBER, l.rgb, ink);
    }
}

/// The pop's ring: square pixels in the item's colour, thrown out and shrinking.
fn paint_ring(p: &egui::Painter, from: Pos2, rgb: Rgb, age: f32) {
    let t = age / RING;
    if t >= 1.0 {
        return;
    }
    let out = 1.0 - (1.0 - t).powi(3);
    let col = Color32::from_rgba_unmultiplied(rgb[0], rgb[1], rgb[2], ((1.0 - t) * 255.0) as u8);
    for i in 0..RING_BITS {
        let a = i as f32 / RING_BITS as f32 * TAU;
        let r = 12.0 + (44.0 + 16.0 * (i % 2) as f32) * out;
        let size = (6.0 * (1.0 - t)).ceil();
        let at = from + vec2(a.cos(), a.sin()) * r;
        p.rect_filled(Rect::from_center_size(at, vec2(size, size)), 0.0, col);
    }
}

/// Adds a turned icon over its hard purple shadow, so it reads on any sky.
fn icon_quad(mesh: &mut Mesh, at: Pos2, side: f32, turn: f32, alpha: f32) {
    let (s, c) = turn.sin_cos();
    let h = side / 2.0;
    let shadow = Color32::from_rgba_unmultiplied(20, 10, 40, (alpha * 140.0) as u8);
    let tint = Color32::from_white_alpha((alpha * 255.0) as u8);
    for (off, color) in [(1.5, shadow), (0.0, tint)] {
        let n = mesh.vertices.len() as u32;
        for (x, y) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            mesh.vertices.push(Vertex {
                pos: at + vec2((x * c - y * s) * h + off, (x * s + y * c) * h + off),
                uv: pos2(x * 0.5 + 0.5, y * 0.5 + 0.5),
                color,
            });
        }
        mesh.indices
            .extend_from_slice(&[n, n + 1, n + 2, n, n + 2, n + 3]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WHITE: Rgb = [255; 3];

    fn count(s: &[(Dest, u32)], d: Dest) -> u32 {
        s.iter().find(|x| x.0 == d).map_or(0, |x| x.1)
    }

    fn step(s: &mut Streaks<u8>, now: f32, cap: usize) -> Vec<(Dest, Rgb)> {
        let mut out = Vec::new();
        s.update(now, cap, &mut out);
        out
    }

    #[test]
    fn icons_are_shared_by_what_each_place_took() {
        let s = share(30, &[(Dest::Slot(2), 20), (Dest::Sack, 10)]);
        assert_eq!((s[0].1, s[1].1), (20, 10));
        // A tiny share still shows one icon; the total always holds.
        let s = share(64, &[(Dest::Sack, 999), (Dest::Bag, 1)]);
        assert_eq!((s[0].1, s[1].1), (63, 1));
        let s = share(7, &[(Dest::Slot(0), 1), (Dest::Slot(1), 1), (Dest::Bag, 1)]);
        assert_eq!(s.iter().map(|x| x.1).sum::<u32>(), 7);
        let s = share(1, &[(Dest::Sack, 5), (Dest::Bag, 9)]);
        assert_eq!((count(&s, Dest::Sack), count(&s, Dest::Bag)), (0, 1));
        assert!(share(5, &[]).is_empty());
        let s = share(64, &[(Dest::Sack, u32::MAX), (Dest::Bag, u32::MAX)]);
        assert_eq!((s[0].1, s[1].1), (32, 32));
    }

    #[test]
    fn a_streak_holds_while_items_come_then_every_icon_lands_where_it_should() {
        let mut s = Streaks::default();
        let mut now = 0.0;
        for i in 0..30 {
            now = i as f32 * 0.5;
            let d = if i < 20 { Dest::Slot(3) } else { Dest::Sack };
            s.add(&1u8, WHITE, d, 1, now);
            step(&mut s, now, 64);
            assert_eq!((s.live(), s.lines.len()), (0, 1));
        }
        assert_eq!(s.lines[0].count, 30);
        step(&mut s, now + HOLD + WINDUP + 0.01, 64);
        assert_eq!((s.live(), s.lines.len()), (30, 0));
        let landed = step(&mut s, now + 5.0, 64);
        let slot = landed.iter().filter(|l| l.0 == Dest::Slot(3)).count();
        assert_eq!((slot, landed.len(), s.live()), (20, 30, 0));
    }

    #[test]
    fn a_gain_in_the_wind_up_keeps_the_streak() {
        let mut s = Streaks::default();
        s.add(&1u8, WHITE, Dest::Bag, 5, 0.0);
        s.add(&1u8, WHITE, Dest::Bag, 5, HOLD + WINDUP * 0.9);
        step(&mut s, HOLD + WINDUP + 0.1, 64);
        assert_eq!((s.live(), s.lines[0].count), (0, 10));
    }

    #[test]
    fn the_air_never_holds_more_than_the_cap_and_nothing_is_stuck() {
        for cap in [16usize, 32, 64] {
            let mut s = Streaks::default();
            for k in 0..6u8 {
                s.add(&k, WHITE, Dest::Bag, 500, 0.0);
            }
            let mut last = 0.0;
            for f in 0..1200 {
                last = f as f32 / 60.0;
                step(&mut s, last, cap);
                assert!(s.live() <= cap);
            }
            assert!(s.lines.is_empty() && s.live() == 0, "at {last}");
        }
    }

    #[test]
    fn six_streaks_ending_together_all_burst() {
        let mut s = Streaks::default();
        for k in 0..6u8 {
            s.add(&k, WHITE, Dest::Slot(k as usize), 40, 0.0);
        }
        let mut hit = [false; 6];
        for f in 0..1200 {
            for (d, _) in step(&mut s, f as f32 / 60.0, 64) {
                if let Dest::Slot(k) = d {
                    hit[k] = true;
                }
            }
        }
        assert_eq!(hit, [true; 6]);
    }

    #[test]
    fn cap_zero_fades_and_a_hidden_hud_drops_old_streaks() {
        let mut s = Streaks::default();
        s.add(&1u8, WHITE, Dest::Bag, 5, 0.0);
        step(&mut s, HOLD + WINDUP + 0.01, 0);
        assert_eq!((s.lines.len(), s.live()), (0, 0));
        s.add(&1u8, WHITE, Dest::Bag, 5, 10.0);
        step(&mut s, 60.0, 64);
        assert_eq!((s.lines.len(), s.live()), (0, 0));
    }

    #[test]
    fn the_number_rolls_up_and_never_steps_back() {
        let mut s = Streaks::default();
        s.add(&1u8, WHITE, Dest::Bag, 10, 1.0);
        assert_eq!(s.lines[0].shown(1.0), 0);
        assert_eq!(s.lines[0].shown(1.0 + ROLL), 10);
        let mid = s.lines[0].shown(1.0 + ROLL / 2.0);
        s.add(&1u8, WHITE, Dest::Bag, 10, 1.0 + ROLL / 2.0);
        assert_eq!(s.lines[0].shown(1.0 + ROLL / 2.0), mid);
        assert_eq!(s.lines[0].shown(5.0), 20);
    }

    /// `cargo test --release -p terrane_app --lib streak::tests::bench -- --ignored --nocapture`: CPU time to run
    /// and paint a full burst (egui's tessellation not included).
    #[test]
    #[ignore]
    fn bench() {
        let ctx = Context::default();
        let mut s = Streaks::default();
        let (mut spent, mut worst, mut frames) = (0.0f64, 0.0f64, 0u32);
        let mut landed = Vec::new();
        for round in 0..200 {
            let start = round as f32 * 10.0;
            s.add(&1u8, WHITE, Dest::Slot(1), 40, start);
            s.add(&1u8, WHITE, Dest::Sack, 24, start);
            for f in 0..70 {
                let now = start + HOLD + WINDUP + f as f32 / 60.0;
                let mut ms = 0.0;
                let _ = ctx.run_ui(egui::RawInput::default(), |ui| {
                    let t = std::time::Instant::now();
                    landed.clear();
                    s.update(now, 64, &mut landed);
                    let at = Rect::from_center_size(pos2(900.0, 700.0), vec2(40.0, 40.0));
                    s.paint(ui.ctx(), now, 64, |_| at, |_| TextureId::User(1));
                    ms = t.elapsed().as_secs_f64() * 1e3;
                });
                spent += ms;
                worst = worst.max(ms);
                frames += 1;
            }
        }
        println!(
            "streak: {:.4} ms a frame, worst {worst:.4}",
            spent / f64::from(frames)
        );
    }

    #[test]
    fn an_icon_starts_at_the_burst_and_ends_on_its_target() {
        let mut s = Streaks::default();
        s.add(&1u8, WHITE, Dest::Bag, 64, 0.0);
        step(&mut s, HOLD + WINDUP, 64);
        let (from, to) = (pos2(640.0, 400.0), pos2(1200.0, 780.0));
        for b in &s.crowds[0].bits {
            assert!((pose(b, 0.0, from, to).0 - from).length() < 3.0);
            let end = pose(b, b.wait + b.dur, from, to);
            assert!((end.0 - to).length() < 0.1 && end.1.abs() < 0.01);
        }
    }
}
