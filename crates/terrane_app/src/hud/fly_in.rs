//! Pickups flying into the HUD: when items reach the player, a crowd of small icons swings from the middle of the screen
//! into the sack button (what a sack took) and the hotbar (what the Pack took) and goes in behind it. It is a picture
//! of the split, not a count: a pickup of n items throws at most `PER_BURST` icons, shared between the two by the
//! share each took, and the whole screen holds at most `MAX_LIVE`, so a sweep through a field costs a few hundred
//! small quads. Icons start slow, sag a little and then drop in fast, so they look heavy. The module knows no item or
//! game: `K` is whatever the caller keys an icon by, and the caller turns a key into a texture.
use egui::{pos2, vec2, Color32, Context, Id, LayerId, Order, Pos2, Rect, TextureHandle};

/// The most icons one pickup throws, and the most in the air at once.
pub const PER_BURST: u32 = 64;
pub const MAX_LIVE: usize = 160;
/// Seconds an icon takes to land, before its stagger, and the longest stagger a big burst spreads over.
const FLIGHT: [f32; 2] = [0.55, 0.85];
const STAGGER: f32 = 0.35;
/// Icon side in points at the start and as it lands.
const SIDE: [f32; 2] = [26.0, 13.0];

/// Context-memory ids a HUD button shares with the flight: the button writes its rectangle under `TARGET_ID` each frame,
/// and `show` writes how hard icons are landing (0 to 1) under `KNOCK_ID` for the button to read.
pub const TARGET_ID: &str = "hud_fly_target_rect";
pub const KNOCK_ID: &str = "hud_fly_target_knock";

/// Where an icon is headed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dest {
    Sack,
    Bag,
}

struct Sprite<K> {
    key: K,
    dest: Dest,
    start: f32,
    dur: f32,
    from: Pos2,
    /// Sideways pull of the swing, in points (signed).
    swing: f32,
    tilt: f32,
}

/// The icons in the air, and when the last one landed in each place (for the button's knock).
pub struct Fliers<K> {
    sprites: Vec<Sprite<K>>,
    seed: u32,
    pub last_sack_hit: f32,
}

impl<K> Default for Fliers<K> {
    fn default() -> Self {
        Fliers {
            sprites: Vec::new(),
            seed: 0x9E37_79B9,
            last_sack_hit: f32::NEG_INFINITY,
        }
    }
}

/// Whether the flight is on (`TERRANE_PICKUP_FLY=off` turns it off, for an A/B).
pub fn enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("TERRANE_PICKUP_FLY").map_or(true, |v| v != "off"))
}

/// How many of `total` icons go to the sack when it took `sack` items and the Pack `bag`: the share, rounded, but a
/// place that took anything gets at least one while there are two icons or more.
pub fn split(total: u32, sack: u32, bag: u32) -> (u32, u32) {
    let all = sack + bag;
    if all == 0 || total == 0 {
        return (0, 0);
    }
    let mut s = ((total as f32) * sack as f32 / all as f32).round() as u32;
    if total >= 2 {
        if sack > 0 && s == 0 {
            s = 1;
        }
        if bag > 0 && s == total {
            s = total - 1;
        }
    }
    (s, total - s)
}

impl<K: Clone> Fliers<K> {
    fn rand(&mut self) -> f32 {
        // xorshift: a small, fixed sequence is enough for scatter.
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }

    /// `sack` items went into a sack and `bag` into the Pack at `now`: throw icons for them from just under the crosshair
    /// (`from` is kept as an offset from the screen's centre, which `show` is given).
    pub fn add(&mut self, key: K, sack: u32, bag: u32, now: f32) {
        let total = (sack + bag).min(PER_BURST);
        let (to_sack, _) = split(total, sack, bag);
        for i in 0..total {
            if self.sprites.len() >= MAX_LIVE {
                break;
            }
            let dest = if i < to_sack { Dest::Sack } else { Dest::Bag };
            let spread = 18.0 + 3.0 * (total as f32).sqrt();
            let (a, b, c, d) = (self.rand(), self.rand(), self.rand(), self.rand());
            let ang = a * std::f32::consts::TAU;
            let r = spread * b.sqrt();
            // A swing to the side the icon is headed away from the crosshair, so a crowd fans out and closes in.
            let sign = if matches!(dest, Dest::Sack) {
                1.0
            } else {
                -1.0
            };
            self.sprites.push(Sprite {
                key: key.clone(),
                dest,
                start: now + STAGGER * (i as f32 / total as f32) * c,
                dur: FLIGHT[0] + (FLIGHT[1] - FLIGHT[0]) * d,
                from: pos2(0.0, 40.0) + vec2(ang.cos() * r, ang.sin() * r * 0.6),
                swing: sign * (60.0 + 90.0 * a),
                tilt: (b - 0.5) * 1.2,
            });
        }
    }

    /// Icons in the air.
    pub fn live(&self) -> usize {
        self.sprites.len()
    }

    /// Draws every icon at `now`, behind the HUD's own plates, and drops the ones that landed. `sack` and `bag` are
    /// the rectangle the Pack's icons fly into (the sack button's own rectangle is read from `TARGET_ID`); `icon`
    /// bakes a key's texture. Writes the button's knock (0 to 1) for it to read next frame.
    pub fn show(
        &mut self,
        ctx: &Context,
        now: f32,
        centre: Pos2,
        bag: Rect,
        icon: impl Fn(&Context, &K) -> TextureHandle,
    ) {
        let mut hit_sack = self.last_sack_hit;
        let mut hits: Vec<Dest> = Vec::new();
        self.sprites.retain(|s| {
            if now - s.start >= s.dur {
                hits.push(s.dest);
                false
            } else {
                true
            }
        });
        for d in hits {
            if d == Dest::Sack {
                hit_sack = now;
            }
        }
        self.last_sack_hit = hit_sack;
        let knock = (1.0 - (now - hit_sack) / 0.2).clamp(0.0, 1.0);
        ctx.data_mut(|d| d.insert_temp(Id::new(KNOCK_ID), knock));
        if self.sprites.is_empty() {
            return;
        }
        let sack: Option<Rect> = ctx.data(|d| d.get_temp(Id::new(TARGET_ID)));
        let painter = ctx.layer_painter(LayerId::new(Order::Background, Id::new("pickup-fly")));
        let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        for s in &self.sprites {
            let t = (now - s.start) / s.dur;
            if t <= 0.0 {
                continue;
            }
            let rect = match s.dest {
                Dest::Sack => match sack {
                    Some(r) => r,
                    None => bag,
                },
                Dest::Bag => bag,
            };
            let to = rect.center();
            // Heavy: slow off the mark, then falling in. The path is a bend whose belly hangs toward the floor.
            let e = t * t * (1.0 + 1.4 * t) / 2.4;
            let from = centre + s.from.to_vec2();
            let mid = (from + to.to_vec2()) * 0.5;
            let ctrl = mid + vec2(s.swing, 70.0);
            let p = quad(from, ctrl, to, e);
            let side = SIDE[0] + (SIDE[1] - SIDE[0]) * e;
            // Fade only over the last stretch, as it slips behind the plate.
            let a = ((1.0 - t) / 0.18).clamp(0.0, 1.0);
            let alpha = (a * 255.0) as u8;
            let r = Rect::from_center_size(p, vec2(side, side));
            let tex = icon(ctx, &s.key);
            // A tilt that swings out and settles: drawn as a skewed quad.
            let ang = s.tilt * (1.0 - e) * (e * 9.0).sin().abs().max(0.3);
            painter.add(turned(
                tex.id(),
                r,
                ang,
                Color32::from_white_alpha(alpha),
                uv,
            ));
        }
        ctx.request_repaint();
    }
}

fn quad(a: Pos2, c: Pos2, b: Pos2, t: f32) -> Pos2 {
    let u = 1.0 - t;
    pos2(
        u * u * a.x + 2.0 * u * t * c.x + t * t * b.x,
        u * u * a.y + 2.0 * u * t * c.y + t * t * b.y,
    )
}

fn turned(tex: egui::TextureId, r: Rect, ang: f32, tint: Color32, uv: Rect) -> egui::Shape {
    let (s, c) = ang.sin_cos();
    let h = r.size() / 2.0;
    let at = |x: f32, y: f32| r.center() + vec2(x * c - y * s, x * s + y * c);
    let corners = [at(-h.x, -h.y), at(h.x, -h.y), at(h.x, h.y), at(-h.x, h.y)];
    let uvs = [
        uv.left_top(),
        uv.right_top(),
        uv.right_bottom(),
        uv.left_bottom(),
    ];
    let mut mesh = egui::Mesh::with_texture(tex);
    for i in 0..4 {
        mesh.vertices.push(egui::epaint::Vertex {
            pos: corners[i],
            uv: uvs[i],
            color: tint,
        });
    }
    mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
    egui::Shape::mesh(mesh)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_split_follows_the_shares_and_keeps_both_places_visible() {
        assert_eq!(split(64, 32, 32), (32, 32));
        assert_eq!(split(64, 64, 0), (64, 0));
        assert_eq!(split(64, 0, 64), (0, 64));
        // A tiny share still shows one icon, and a place that took nothing shows none.
        assert_eq!(split(64, 1, 999), (1, 63));
        assert_eq!(split(10, 999, 1), (9, 1));
        assert_eq!(split(1, 5, 5).0 + split(1, 5, 5).1, 1);
        assert_eq!(split(0, 5, 5), (0, 0));
    }

    #[test]
    fn a_burst_is_capped_and_the_air_is_capped() {
        let mut f: Fliers<u8> = Fliers::default();
        f.add(1, 500, 500, 0.0);
        assert_eq!(f.live(), PER_BURST as usize);
        for _ in 0..10 {
            f.add(1, 50, 50, 0.0);
        }
        assert!(f.live() <= MAX_LIVE);
    }
}
