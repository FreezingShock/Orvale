//! Bakes a small box model into a picture: an orthographic view at a chosen turn and tilt, drawn on the CPU into
//! an RGBA image with a depth buffer, four samples a pixel each way, then a one-pixel dark outline around it. The HUD
//! uses it for item icons, baked once per item and kept as a texture.
//!
//! Lighting is flat per face, as the world's blocks are: the top brightest, the two sides stepped down, and the
//! shade side leaning blue-purple, never black. A box marked `glow` keeps its full colour, and with an outline its
//! light spills: the rim next to it takes half its colour, and a soft halo of it lies on the clear pixels around.
//! The halo is baked into the picture once, so a glowing icon costs nothing more to draw.
//!
//! Generic engine code: it knows boxes and colours, nothing about what they are.
use glam::{Mat3, Vec3};

/// One box: two corners, a colour, and whether it glows (drawn unlit).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bx {
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub rgb: [u8; 3],
    pub glow: bool,
}

/// How to look at a model.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    /// Turn about the up axis, radians. Positive turns the model's +x toward the viewer's left.
    pub yaw: f32,
    /// Tilt toward the viewer, radians: 0 is side on, positive looks down on the top.
    pub pitch: f32,
    /// Turn in the picture's plane, radians, after the other two (a tool lies along the diagonal).
    pub roll: f32,
    /// How much of the picture the model fills, 0 to 1.
    pub fill: f32,
}

/// The colour the shaded side leans toward.
const SHADE: [f32; 3] = [0x3B as f32, 0x35 as f32, 0x50 as f32];
/// Samples per pixel along each axis.
const SS: usize = 4;

fn rotation(v: &View) -> Mat3 {
    Mat3::from_rotation_z(v.roll) * Mat3::from_rotation_x(v.pitch) * Mat3::from_rotation_y(v.yaw)
}

/// Bakes `boxes` into a `size` x `size` RGBA picture (unpremultiplied, rows from the top). `outline` is the colour of
/// the one-pixel rim; `None` draws none.
pub fn bake(boxes: &[Bx], size: usize, view: View, outline: Option<[u8; 3]>) -> Vec<u8> {
    let r = rotation(&view);
    // Fit the projected model into the picture, keeping its middle in the middle.
    let mut lo = [f32::MAX; 2];
    let mut hi = [f32::MIN; 2];
    for b in boxes {
        for i in 0..8 {
            let c = corner(b, i);
            let p = r * c;
            lo[0] = lo[0].min(p.x);
            lo[1] = lo[1].min(p.y);
            hi[0] = hi[0].max(p.x);
            hi[1] = hi[1].max(p.y);
        }
    }
    let n = size * SS;
    let mut col = vec![[0.0f32; 4]; n * n];
    if boxes.is_empty() {
        return vec![0; size * size * 4];
    }
    let span = (hi[0] - lo[0]).max(hi[1] - lo[1]).max(1e-4);
    let k = n as f32 * view.fill.clamp(0.1, 1.0) / span;
    let mid = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0];
    let to_px = |p: Vec3| -> [f32; 3] {
        [
            (p.x - mid[0]) * k + n as f32 / 2.0,
            (mid[1] - p.y) * k + n as f32 / 2.0,
            p.z,
        ]
    };
    let mut depth = vec![f32::MIN; n * n];
    let mut lit = vec![false; n * n];
    // The light, in view space: from the upper left and in front.
    let light = Vec3::new(-0.45, 0.8, 0.55).normalize();
    for b in boxes {
        for f in 0..6 {
            let (normal, quad) = face(b, f);
            let nv = r * normal;
            if nv.z <= 1e-4 {
                continue;
            }
            let rgb = if b.glow {
                [b.rgb[0] as f32, b.rgb[1] as f32, b.rgb[2] as f32]
            } else {
                let d = nv.dot(light).max(0.0);
                let kf = 0.58 + 0.42 * d;
                let lean = (1.0 - kf) * 0.55;
                let c =
                    |i: usize| (b.rgb[i] as f32 * kf * (1.0 - lean) + SHADE[i] * lean).min(255.0);
                [c(0), c(1), c(2)]
            };
            let q = quad.map(|c| to_px(r * c));
            let mut target = Target {
                col: &mut col,
                depth: &mut depth,
                lit: &mut lit,
                n,
            };
            target.tri(q[0], q[1], q[2], rgb, b.glow);
            target.tri(q[0], q[2], q[3], rgb, b.glow);
        }
    }
    // Down to one sample a pixel: average the covered samples' colour, alpha by coverage.
    let mut out = vec![0u8; size * size * 4];
    // The share of each pixel's samples that glow.
    let mut glow = vec![0.0f32; size * size];
    for y in 0..size {
        for x in 0..size {
            let mut sum = [0.0f32; 3];
            let mut cover = 0.0;
            let mut glowing = 0.0;
            for sy in 0..SS {
                for sx in 0..SS {
                    let i = (y * SS + sy) * n + x * SS + sx;
                    let s = col[i];
                    if lit[i] {
                        glowing += 1.0;
                    }
                    if s[3] > 0.0 {
                        sum[0] += s[0];
                        sum[1] += s[1];
                        sum[2] += s[2];
                        cover += 1.0;
                    }
                }
            }
            if cover > 0.0 {
                let o = (y * size + x) * 4;
                out[o] = (sum[0] / cover) as u8;
                out[o + 1] = (sum[1] / cover) as u8;
                out[o + 2] = (sum[2] / cover) as u8;
                out[o + 3] = (cover / (SS * SS) as f32 * 255.0).round() as u8;
                glow[y * size + x] = glowing / (SS * SS) as f32;
            }
        }
    }
    if let Some(rim) = outline {
        add_outline(&mut out, size, rim, &glow);
        add_halo(&mut out, size, &glow);
    }
    out
}

/// Pixels that are mostly glow.
const GLOW_PIXEL: f32 = 0.3;

/// A soft halo in the glow's own colour on the clear pixels around glowing ones: a blur of the glowing pixels, laid
/// under the picture. Strength and reach are fixed fractions of the picture, so every size looks the same.
fn add_halo(img: &mut [u8], size: usize, glow: &[f32]) {
    let on: Vec<bool> = (0..size * size)
        .map(|i| glow[i] > GLOW_PIXEL && img[i * 4 + 3] > 0)
        .collect();
    if !on.iter().any(|&v| v) {
        return;
    }
    let reach = (size / 16).max(2) as i32;
    let sigma = reach as f32 * 0.55;
    let kernel: Vec<f32> = (-2 * reach..=2 * reach)
        .map(|i| (-((i * i) as f32) / (2.0 * sigma * sigma)).exp())
        .collect();
    let total: f32 = kernel.iter().sum();
    let kernel: Vec<f32> = kernel.iter().map(|k| k / total).collect();
    // Four channels: the glow's colour times its weight, and the weight.
    let mut buf = vec![[0.0f32; 4]; size * size];
    for i in 0..size * size {
        if on[i] {
            let o = i * 4;
            buf[i] = [img[o] as f32, img[o + 1] as f32, img[o + 2] as f32, 1.0];
        }
    }
    let r = 2 * reach;
    for pass in 0..2 {
        let src = buf.clone();
        for y in 0..size as i32 {
            for x in 0..size as i32 {
                let mut acc = [0.0f32; 4];
                for (k, w) in kernel.iter().enumerate() {
                    let d = k as i32 - r;
                    let (sx, sy) = if pass == 0 { (x + d, y) } else { (x, y + d) };
                    if sx < 0 || sy < 0 || sx >= size as i32 || sy >= size as i32 {
                        continue;
                    }
                    let s = src[sy as usize * size + sx as usize];
                    for c in 0..4 {
                        acc[c] += s[c] * w;
                    }
                }
                buf[y as usize * size + x as usize] = acc;
            }
        }
    }
    for (i, b) in buf.iter().enumerate() {
        if b[3] <= 1e-4 {
            continue;
        }
        let o = i * 4;
        let alpha = img[o + 3] as f32 / 255.0;
        let halo = (b[3] * 3.0).min(0.8) * (1.0 - alpha);
        let total = alpha + halo;
        if total <= 0.0 {
            continue;
        }
        for c in 0..3 {
            let tint = b[c] / b[3];
            img[o + c] = ((img[o + c] as f32 * alpha + tint * halo) / total)
                .round()
                .clamp(0.0, 255.0) as u8;
        }
        img[o + 3] = (total.min(1.0) * 255.0).round() as u8;
    }
}

/// A dark rim: every clear pixel next to a drawn one becomes the rim colour, so the icon reads on any slot.
/// A rim pixel beside a glowing pixel takes half the glow's colour, so the light spills over the outline.
fn add_outline(img: &mut [u8], size: usize, rim: [u8; 3], glow: &[f32]) {
    let solid = |img: &[u8], x: i32, y: i32| -> bool {
        x >= 0
            && y >= 0
            && (x as usize) < size
            && (y as usize) < size
            && img[(y as usize * size + x as usize) * 4 + 3] >= 128
    };
    let src = img.to_vec();
    for y in 0..size as i32 {
        for x in 0..size as i32 {
            let o = (y as usize * size + x as usize) * 4;
            if src[o + 3] >= 128 {
                continue;
            }
            let near = [(-1, 0), (1, 0), (0, -1), (0, 1)]
                .iter()
                .any(|(dx, dy)| solid(&src, x + dx, y + dy));
            if near {
                // Keep any soft edge colour under the rim at full strength.
                let mut sum = [0u32; 3];
                let mut lit = 0;
                for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                    let (nx, ny) = (x + dx, y + dy);
                    if !solid(&src, nx, ny) {
                        continue;
                    }
                    let n = ny as usize * size + nx as usize;
                    if glow[n] > GLOW_PIXEL {
                        for c in 0..3 {
                            sum[c] += src[n * 4 + c] as u32;
                        }
                        lit += 1;
                    }
                }
                for c in 0..3 {
                    img[o + c] = match sum[c].checked_div(lit) {
                        Some(mean) => ((rim[c] as u32 + mean) / 2) as u8,
                        None => rim[c],
                    };
                }
                img[o + 3] = 255;
            }
        }
    }
}

fn corner(b: &Bx, i: usize) -> Vec3 {
    Vec3::new(
        if i & 1 == 0 { b.min[0] } else { b.max[0] },
        if i & 2 == 0 { b.min[1] } else { b.max[1] },
        if i & 4 == 0 { b.min[2] } else { b.max[2] },
    )
}

/// Face `f` of a box (+x, -x, +y, -y, +z, -z): its outward normal and its four corners in order.
fn face(b: &Bx, f: usize) -> (Vec3, [Vec3; 4]) {
    let (lo, hi) = (Vec3::from_array(b.min), Vec3::from_array(b.max));
    let axis = f / 2;
    let pos = f.is_multiple_of(2);
    let (u, w) = ((axis + 1) % 3, (axis + 2) % 3);
    let mut base = lo;
    base[axis] = if pos { hi[axis] } else { lo[axis] };
    let at = |a: bool, c: bool| {
        let mut p = base;
        p[u] = if a { hi[u] } else { lo[u] };
        p[w] = if c { hi[w] } else { lo[w] };
        p
    };
    let mut n = Vec3::ZERO;
    n[axis] = if pos { 1.0 } else { -1.0 };
    (
        n,
        [
            at(false, false),
            at(true, false),
            at(true, true),
            at(false, true),
        ],
    )
}

/// The sample grid a triangle is drawn into: colour, depth, and whether the nearest sample glows.
struct Target<'a> {
    col: &'a mut [[f32; 4]],
    depth: &'a mut [f32],
    lit: &'a mut [bool],
    n: usize,
}

impl Target<'_> {
    /// Fills one triangle, keeping the nearest (largest z) sample.
    fn tri(&mut self, a: [f32; 3], b: [f32; 3], c: [f32; 3], rgb: [f32; 3], glow: bool) {
        let n = self.n;
        let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        if area.abs() < 1e-6 {
            return;
        }
        let x0 = a[0].min(b[0]).min(c[0]).floor().max(0.0) as usize;
        let x1 = (a[0].max(b[0]).max(c[0]).ceil() as usize).min(n);
        let y0 = a[1].min(b[1]).min(c[1]).floor().max(0.0) as usize;
        let y1 = (a[1].max(b[1]).max(c[1]).ceil() as usize).min(n);
        for y in y0..y1 {
            for x in x0..x1 {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let w0 = ((b[0] - px) * (c[1] - py) - (b[1] - py) * (c[0] - px)) / area;
                let w1 = ((c[0] - px) * (a[1] - py) - (c[1] - py) * (a[0] - px)) / area;
                let w2 = 1.0 - w0 - w1;
                // A small tolerance closes hairline gaps between neighbouring boxes.
                if w0 < -1e-4 || w1 < -1e-4 || w2 < -1e-4 {
                    continue;
                }
                let z = w0 * a[2] + w1 * b[2] + w2 * c[2];
                let i = y * n + x;
                if z > self.depth[i] {
                    self.depth[i] = z;
                    self.col[i] = [rgb[0], rgb[1], rgb[2], 1.0];
                    self.lit[i] = glow;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unit() -> Bx {
        Bx {
            min: [-0.5; 3],
            max: [0.5; 3],
            rgb: [200, 100, 50],
            glow: false,
        }
    }

    fn iso() -> View {
        View {
            yaw: std::f32::consts::FRAC_PI_4,
            pitch: 0.6,
            roll: 0.0,
            fill: 0.8,
        }
    }

    #[test]
    fn a_cube_shows_three_shades_and_a_clear_corner() {
        let img = bake(&[unit()], 32, iso(), None);
        // The corner of the picture is clear; the middle is drawn.
        assert_eq!(img[3], 0);
        let mid = (16 * 32 + 16) * 4;
        assert_eq!(img[mid + 3], 255);
        // Top (above the middle) is brighter than a side (below it).
        let top = (8 * 32 + 16) * 4;
        let side = (22 * 32 + 10) * 4;
        let lum = |o: usize| img[o] as u32 + img[o + 1] as u32 + img[o + 2] as u32;
        assert!(lum(top) > lum(side), "top {} side {}", lum(top), lum(side));
    }

    #[test]
    fn the_outline_rings_the_model() {
        let img = bake(&[unit()], 32, iso(), Some([1, 2, 3]));
        let rim = img.chunks(4).filter(|p| p[..3] == [1, 2, 3]).count();
        assert!(rim > 40);
    }

    #[test]
    fn a_nearer_box_hides_a_farther_one() {
        let back = Bx {
            min: [-0.5, -0.5, -0.5],
            max: [0.5, 0.5, -0.4],
            rgb: [0, 0, 255],
            glow: true,
        };
        let front = Bx {
            min: [-0.5, -0.5, 0.4],
            max: [0.5, 0.5, 0.5],
            rgb: [255, 0, 0],
            glow: true,
        };
        let side_on = View {
            yaw: 0.0,
            pitch: 0.0,
            roll: 0.0,
            fill: 0.8,
        };
        for order in [[back, front], [front, back]] {
            let img = bake(&order, 16, side_on, None);
            let mid = (8 * 16 + 8) * 4;
            assert_eq!(&img[mid..mid + 3], &[255, 0, 0]);
        }
    }

    #[test]
    fn a_glowing_box_spills_a_halo_and_tints_the_rim() {
        let mut lamp = unit();
        lamp.min = [-0.2; 3];
        lamp.max = [0.2; 3];
        lamp.rgb = [255, 220, 80];
        lamp.glow = true;
        let plain = Bx {
            glow: false,
            ..lamp
        };
        let with = bake(&[lamp], 32, iso(), Some([1, 2, 3]));
        let without = bake(&[plain], 32, iso(), Some([1, 2, 3]));
        let drawn = |img: &[u8]| img.chunks(4).filter(|p| p[3] > 0).count();
        assert!(drawn(&with) > drawn(&without) + 20, "the halo adds pixels");
        // No plain rim pixel is left beside the glow: every rim pixel is tinted.
        assert_eq!(with.chunks(4).filter(|p| p[..3] == [1, 2, 3]).count(), 0);
        assert!(without.chunks(4).filter(|p| p[..3] == [1, 2, 3]).count() > 10);
    }
}
