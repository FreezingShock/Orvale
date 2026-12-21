//! The CPU twin of the block shader's pattern code (`pattern`, `pattern_mean` and `surface` in
//! `terrane_app/src/shader.wgsl`). The shader paints every block face on the GPU; this module paints the same texel
//! on the CPU, so a block's icon in the bag, the hotbar and the creative menu, and a block held in the hand, are
//! built from the same pixels as the block in the world.
//!
//! Same rules, same hashes: `apcg` is the shader's integer hash on the exact bits of its input, so a texel gets the
//! same colour here and there. Change a pattern in one place and the other must follow (the game crate has a
//! test that checks the pattern numbers against the shader).
//!
//! Icons and held blocks paint a block at the origin: a texel's pattern is the one that block has in the world,
//! with no fade (an icon is never far away) and no baked light.

use crate::art::{Art, Pattern, TEXELS};

/// The result of painting one texel: its colour (0 to 1 per channel) and how much it glows (0 to 1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Texel {
    pub rgb: [f32; 3],
    pub glow: f32,
}

/// The shader's integer hash (PCG), on the bits of its input.
pub fn apcg(v: u32) -> u32 {
    let s = v.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    let w = ((s >> ((s >> 28).wrapping_add(4))) ^ s).wrapping_mul(277_803_737);
    (w >> 22) ^ w
}

fn unit(h: u32) -> f32 {
    (h >> 8) as f32 / 16_777_216.0
}

/// A 0..1 hash of a texel (or any two integers) and a salt.
fn th(x: i32, y: i32, s: u32) -> f32 {
    unit(apcg(
        apcg((x as u32) ^ s.wrapping_mul(0x9E37_79B9)) ^ (y as u32),
    ))
}

/// A 0..1 hash of a block cell and a salt.
fn bh(b: [i32; 3], s: u32) -> f32 {
    unit(apcg(
        apcg(apcg((b[0] as u32) ^ s.wrapping_mul(0x9E37_79B9)) ^ (b[1] as u32)) ^ (b[2] as u32),
    ))
}

fn steps(h: f32, n: f32, lo: f32, hi: f32) -> f32 {
    lo + (hi - lo) * (h * n).floor() / (n - 1.0).max(1.0)
}

/// Warm lights and cool darks: leans orange above 1, blue-purple below it.
fn lean(s: f32) -> [f32; 3] {
    [
        (1.0 + 0.10 * (s - 1.0)) * s,
        s,
        (1.0 - 0.16 * (s - 1.0)) * s,
    ]
}

fn mul(c: [f32; 3], k: [f32; 3]) -> [f32; 3] {
    [c[0] * k[0], c[1] * k[1], c[2] * k[2]]
}

fn scale(c: [f32; 3], k: f32) -> [f32; 3] {
    [c[0] * k, c[1] * k, c[2] * k]
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// Value noise on a coarse grid of `size` texels, blocky.
fn blot(t: [i32; 2], size: i32, s: u32) -> f32 {
    th(t[0].div_euclid(size), t[1].div_euclid(size), s)
}

/// Nearest and second-nearest jittered points of a grid of `size` texels: (d1, d2, cell id hash).
fn cells(t: [i32; 2], size: f32, jit: f32, s: u32) -> [f32; 3] {
    let p = [(t[0] as f32 + 0.5) / size, (t[1] as f32 + 0.5) / size];
    let c = [p[0].floor(), p[1].floor()];
    let (mut d1, mut d2, mut id) = (9.0f32, 9.0f32, 0.0f32);
    for j in -1..=1 {
        for i in -1..=1 {
            let k = [c[0] + i as f32, c[1] + j as f32];
            let ki = [k[0] as i32, k[1] as i32];
            let o = [
                th(ki[0], ki[1], s) * jit + (1.0 - jit) * 0.5,
                th(ki[0], ki[1], s + 77) * jit + (1.0 - jit) * 0.5,
            ];
            let dv = [(k[0] + o[0] - p[0]) * 0.85, (k[1] + o[1] - p[1])];
            let d = (dv[0] * dv[0] + dv[1] * dv[1]).sqrt();
            if d < d1 {
                d2 = d1;
                d1 = d;
                id = th(ki[0], ki[1], s + 31);
            } else if d < d2 {
                d2 = d;
            }
        }
    }
    [d1 * size, d2 * size, id]
}

fn rock(t: [i32; 2], base: [f32; 3], dark: [f32; 3], light: [f32; 3], s: u32) -> [f32; 3] {
    let b = blot(t, 4, s) * 0.55 + blot([t[0] + 2, t[1] + 1], 3, s + 5) * 0.45;
    let mut c = mul(base, lean(steps(b, 4.0, 0.90, 1.08)));
    let f = th(t[0], t[1], s + 9);
    if f > 0.93 {
        c = mix(c, light, 0.55);
    }
    if f < 0.07 {
        c = mix(c, dark, 0.6);
    }
    // Hairline cracks: short runs where a coarse hash lines up with the texel row or column.
    let cr = th(t[0] / 5, t[1] / 7, s + 13);
    if cr > 0.86 && (t[0] + t[1] * 2) % 7 == 0 {
        c = dark;
    }
    c
}

fn soil(t: [i32; 2], base: [f32; 3], dark: [f32; 3], pebble: [f32; 3], s: u32) -> [f32; 3] {
    let h = th(t[0], t[1], s + 21);
    let mut c = mul(base, lean(steps(h, 3.0, 0.90, 1.08)));
    if blot(t, 3, s + 22) > 0.72 {
        c = mix(c, dark, 0.55);
    }
    if h > 0.965 {
        c = pebble;
    }
    c
}

fn turf(t: [i32; 2], base: [f32; 3], s: u32) -> [f32; 3] {
    let h = th(t[0], t[1], s + 41);
    let mut k = steps(h, 4.0, 0.86, 1.10) * (0.96 + 0.08 * blot(t, 4, s + 42));
    if h > 0.975 {
        k = 1.24;
    }
    if h < 0.03 {
        k = 0.74;
    }
    mul(base, lean(k))
}

/// The pattern of one texel. `t` is the texel on the face (u right, v up), `lt` the texel inside the block, `b` the
/// block cell, `top` 1 up, -1 down, 0 a side. Mirrors `pattern` in shader.wgsl case by case.
#[allow(clippy::too_many_arguments)]
/// The wood frame of a smoker face: posts at the sides, rails at the foot, the middle and the top.
fn smoker_frame(x: i32, y: i32, a1: [f32; 3], s: u32) -> Option<[f32; 3]> {
    let post = x <= 1 || x >= 14;
    if !(post || y <= 1 || y >= 14 || y == 7 || y == 8) {
        return None;
    }
    let h = if post {
        th(x, y / 5, s + 281)
    } else {
        th(x / 5, y, s + 282)
    };
    let mut c = mul(a1, lean(steps(h, 3.0, 0.88, 1.08)));
    if x == 0 || y == 15 {
        c = scale(c, 1.15);
    } else if x == 15 || y == 0 {
        c = scale(c, 0.82);
    }
    Some(c)
}

/// The stone panel inside a smoker's frame, shaded along the frame's inner edge.
fn smoker_panel(x: i32, y: i32, base: [f32; 3], s: u32) -> [f32; 3] {
    let c = mul(
        base,
        lean(steps(th(x / 2, y / 2, s + 283), 3.0, 0.90, 1.08)),
    );
    if x == 2 || x == 13 || y == 2 || y == 6 || y == 9 || y == 13 {
        scale(c, 0.84)
    } else {
        c
    }
}

/// A blast furnace's body: dark blotched metal, a pale stone band along the foot, brackets on the top corners.
fn blast_body(x: i32, y: i32, base: [f32; 3], a1: [f32; 3], s: u32) -> [f32; 3] {
    let mut c = mul(
        base,
        lean(steps(th(x / 2, y / 2, s + 291), 3.0, 0.90, 1.08)),
    );
    if y <= 5 {
        let course = y / 3;
        let off = if course % 2 == 0 { 0 } else { 4 };
        c = mul(a1, lean(0.96 + 0.08 * th((x + off) / 8, course, s + 292)));
        if y % 3 == 0 || (x + off) % 8 == 0 {
            c = scale(c, 0.86);
        }
        if y == 5 {
            c = scale(c, 1.2);
        }
    } else if y == 6 {
        c = scale(base, 0.7);
    }
    if y >= 12 && (x <= 3 || x >= 12) && (x <= 1 || x >= 14 || y >= 14) {
        c = mul(a1, lean(1.0));
        if x == 0 || y == 15 {
            c = scale(c, 1.2);
        }
    }
    c
}

/// The body of polished stone: soft blotches at three scales, a faint sheen, thin veins and the odd fleck.
fn polished_body(t: [i32; 2], base: [f32; 3], a1: [f32; 3], a2: [f32; 3], s: u32) -> [f32; 3] {
    let n = blot(t, 8, s + 301) * 0.4 + blot(t, 4, s + 304) * 0.35 + blot(t, 2, s + 305) * 0.25;
    let sheen = (t[0].rem_euclid(16) + t[1].rem_euclid(16) - 15).abs() < 2;
    let mut c = mul(
        base,
        lean(steps(n, 5.0, 0.94, 1.06) * if sheen { 1.03 } else { 1.0 }),
    );
    let w = t[0] as f32 + t[1] as f32 * 0.6 + 4.0 * blot(t, 5, s + 306);
    if (((w / 13.0).fract()) - 0.5).abs() < 0.03 {
        c = mix(c, a1, 0.3);
    }
    let f = th(t[0], t[1], s + 303);
    if f > 0.975 {
        c = mix(c, a2, 0.45);
    } else if f < 0.02 {
        c = mix(c, a1, 0.4);
    }
    c
}

/// The frame of dressed stone: a one-texel outline (accent) and a lit bevel (second accent) on the upper and left edges.
fn frame(c: [f32; 3], lt: [i32; 2], t: [i32; 2], a1: [f32; 3], a2: [f32; 3], s: u32) -> [f32; 3] {
    let (x, y) = (lt[0], lt[1]);
    let e = x.min(y).min(15 - x).min(15 - y);
    if e == 0 {
        return mul(a1, lean(0.96 + 0.06 * th(t[0], t[1], s + 302)));
    }
    let c = if e == 1 {
        if y == 14 || x == 1 {
            mix(c, a2, 0.55)
        } else {
            mix(c, a1, 0.22)
        }
    } else {
        c
    };
    scale(c, 0.99 + 0.02 * th(t[0], t[1], s + 303))
}

/// Sand: low diagonal ripples, fine grain, light and dark grains and the odd shell-bit.
fn dune(t: [i32; 2], base: [f32; 3], a1: [f32; 3], a2: [f32; 3], s: u32) -> [f32; 3] {
    let w = t[0] as f32 + t[1] as f32 * 0.5 + 4.0 * blot(t, 6, s + 351);
    let r = (w / 6.0).fract();
    let k = if r < 0.3 {
        1.045
    } else if r < 0.65 {
        1.0
    } else {
        0.955
    };
    let mut c = mul(
        base,
        lean(k * steps(th(t[0], t[1], s + 352), 3.0, 0.975, 1.025)),
    );
    let f = th(t[0], t[1], s + 353);
    if f > 0.94 {
        c = mix(c, a1, 0.6);
    } else if f < 0.05 {
        c = mix(c, a2, 0.6);
    }
    if th(t[0].div_euclid(2), t[1].div_euclid(2), s + 354) > 0.985 {
        c = mix(c, a2, 0.45);
    }
    c
}

/// Tuff: soft blotches in five shades with a greener dark patch, pale streaks and small pits.
fn tuff(t: [i32; 2], base: [f32; 3], a1: [f32; 3], a2: [f32; 3], s: u32) -> [f32; 3] {
    let b = blot(t, 6, s + 361) * 0.5 + blot([t[0] + 3, t[1] + 2], 3, s + 362) * 0.5;
    let lvl = steps(b, 5.0, 0.86, 1.08);
    let mut c = mul(base, lean(lvl));
    if lvl < 0.93 {
        c = mix(c, a1, 0.35);
    }
    let v =
        (t[0] * 3 + t[1] * 2 + (th(t[0].div_euclid(6), t[1].div_euclid(6), s + 363) * 11.0) as i32)
            .rem_euclid(11);
    if v == 0 && th(t[0].div_euclid(5), t[1].div_euclid(5), s + 364) > 0.55 {
        c = mix(c, a2, 0.55);
    }
    let f = th(t[0], t[1], s + 365);
    if f < 0.04 {
        c = mix(c, a1, 0.8);
    } else if f > 0.96 {
        c = mix(c, a2, 0.4);
    }
    c
}

/// Dark rough rock: blotches at four scales, mineral flecks, two families of cracks and pits.
fn crag(t: [i32; 2], base: [f32; 3], a1: [f32; 3], a2: [f32; 3], s: u32) -> [f32; 3] {
    let b = blot(t, 8, s + 401) * 0.28
        + blot(t, 4, s + 402) * 0.30
        + blot([t[0] + 1, t[1] + 2], 2, s + 403) * 0.22
        + th(t[0], t[1], s + 404) * 0.20;
    let mut c = mul(base, lean(steps(b, 6.0, 0.80, 1.14)));
    let f = th(t[0], t[1], s + 405);
    if f > 0.95 {
        c = mix(c, a2, 0.6);
    } else if f < 0.035 {
        c = mix(c, a1, 0.7);
    }
    let cr = th(t[0].div_euclid(5), t[1].div_euclid(6), s + 406);
    if (cr > 0.80 && (t[0] * 2 + t[1]).rem_euclid(5) == 0)
        || (cr < 0.12 && (t[0] - t[1] * 2).rem_euclid(7) == 0)
    {
        c = a1;
    }
    c
}

#[allow(clippy::too_many_arguments)]
fn pattern(
    kind: Pattern,
    t: [i32; 2],
    lt: [i32; 2],
    b: [i32; 3],
    top: i32,
    base: [f32; 3],
    a1: [f32; 3],
    a2: [f32; 3],
    s: u32,
) -> Texel {
    let mut out = Texel {
        rgb: base,
        glow: 0.0,
    };
    let tx = t[0];
    let ty = t[1];
    match kind {
        Pattern::Flat => {}
        Pattern::Turf => out.rgb = turf(t, base, s),
        Pattern::TurfSide => {
            // A ragged fringe 3 to 6 texels deep over soil, with the odd longer blade.
            let col = th(tx, b[1], s + 43);
            let mut depth = 3 + (col * 3.0) as i32;
            if col > 0.92 {
                depth += 2;
            }
            if lt[1] >= TEXELS as i32 - depth {
                let edge = lt[1] == TEXELS as i32 - depth;
                out.rgb = scale(turf(t, base, s), if edge { 0.92 } else { 1.0 });
            } else {
                out.rgb = soil(t, a1, scale(a1, 0.8), a2, s);
            }
        }
        Pattern::Soil => out.rgb = soil(t, base, a1, a2, s),
        Pattern::UnderSoil => out.rgb = soil(t, a1, scale(a1, 0.8), a2, s),
        Pattern::Rock => out.rgb = rock(t, base, a1, a2, s),
        Pattern::Cobble | Pattern::MossyCobble => {
            let c = cells(t, 6.0, 0.8, s + 51);
            let edge = c[1] - c[0];
            if edge < 1.0 {
                out.rgb = mul(a1, lean(0.95 + 0.1 * th(tx, ty, s + 52)));
            } else {
                let mut k = steps(c[2], 5.0, 0.80, 1.12);
                let up = cells([tx, ty + 1], 6.0, 0.8, s + 51);
                let dn = cells([tx, ty - 1], 6.0, 0.8, s + 51);
                if up[1] - up[0] < 1.0 {
                    k *= 1.12;
                }
                if dn[1] - dn[0] < 1.0 {
                    k *= 0.86;
                }
                out.rgb = scale(mul(base, lean(k)), 0.96 + 0.08 * th(tx, ty, s + 53));
                if kind == Pattern::MossyCobble {
                    let moss = blot(t, 3, s + 54)
                        + if up[1] - up[0] < 1.0 || top == 1 {
                            0.35
                        } else {
                            0.0
                        };
                    if moss > 0.85 {
                        out.rgb = mul(a2, lean(steps(th(tx, ty, s + 55), 3.0, 0.88, 1.1)));
                    }
                }
            }
        }
        Pattern::Grain => {
            let h = th(tx, ty, s + 61);
            let mut k = steps(h, 3.0, 0.95, 1.04);
            if top == 1 {
                let r = (ty + (3.0 * blot(t, 6, s + 62)) as i32) % 6;
                if r == 0 {
                    k *= 0.94;
                }
                if r == 1 {
                    k *= 1.03;
                }
            }
            out.rgb = mul(base, lean(k));
            if h > 0.96 {
                out.rgb = a1;
            }
            if h < 0.035 {
                out.rgb = a2;
            }
        }
        Pattern::Pebbles => {
            let c = cells(t, 3.0, 0.9, s + 71);
            if c[1] - c[0] < 0.8 {
                out.rgb = mul(base, [0.58, 0.56, 0.66]);
            } else {
                let pick = c[2];
                let tone = if pick > 0.70 {
                    a1
                } else if pick < 0.25 {
                    a2
                } else {
                    base
                };
                let mut k = steps((pick * 7.3).fract(), 3.0, 0.86, 1.12);
                let up = cells([tx, ty + 1], 3.0, 0.9, s + 71);
                if up[1] - up[0] < 0.8 {
                    k *= 1.12;
                }
                out.rgb = mul(tone, lean(k));
            }
        }
        Pattern::Layers => {
            if top == 0 {
                // Bands 2 to 4 texels tall, chosen per band.
                let band = (ty + (4.0 * blot([tx, 0], 7, s + 81)) as i32) / 3;
                let h = th(band, 0, s + 82);
                let mut c = mix(base, a1, if h >= 0.5 { 1.0 } else { 0.0 });
                if h > 0.88 {
                    c = a2;
                }
                out.rgb = mul(c, lean(0.97 + 0.06 * th(tx, ty, s + 83)));
            } else {
                out.rgb = mul(base, lean(steps(th(tx, ty, s + 84), 3.0, 0.95, 1.04)));
            }
        }
        Pattern::Boards => {
            let row = ty / 4;
            let r = ((ty % 4) + 4) % 4;
            let shift = (th(row, b[0] + b[2], s + 91) * 16.0) as i32;
            let along = tx + shift;
            let board = along / 16;
            let mut k = 0.95 + 0.10 * th(board, row, s + 92);
            let g = th(along / 3, ty, s + 93);
            if g > 0.78 {
                k *= 0.92;
            }
            if r == 3 {
                k *= 1.07;
            }
            out.rgb = mul(base, lean(k));
            if g > 0.97 {
                out.rgb = a2;
            }
            if r == 0 {
                out.rgb = a1;
            }
            if r != 0 && ((along % 16) + 16) % 16 == 0 {
                out.rgb = mix(out.rgb, a1, 0.7);
            }
        }
        Pattern::Bark => {
            let ridge = th(tx, 0, s + 101);
            let run = th(
                tx,
                (ty + (ridge * 9.0) as i32) / (3 + (ridge * 4.0) as i32),
                s + 102,
            );
            out.rgb = mul(base, lean(steps(run, 4.0, 0.84, 1.10)));
            if run < 0.22 || (ridge < 0.2 && run < 0.5) {
                out.rgb = mul(a1, lean(0.95 + 0.1 * run));
            }
        }
        Pattern::PaperBark => {
            let h = th(tx, ty, s + 111);
            out.rgb = mul(base, lean(steps(h, 3.0, 0.94, 1.03)));
            let line = th(ty, b[0] * 3 + b[2], s + 112);
            if line > 0.70 {
                let start = (th(ty, b[0] + b[2] * 5, s + 113) * 12.0) as i32;
                let len = 3 + (line * 23.0) as i32 % 5;
                if lt[0] >= start && lt[0] < start + len {
                    out.rgb = mul(a1, lean(0.95 + 0.1 * h));
                }
            }
            if h < 0.025 {
                out.rgb = mix(out.rgb, a1, 0.5);
            }
        }
        Pattern::Rings => {
            let p = [lt[0] as f32 + 0.5 - 8.0, lt[1] as f32 + 0.5 - 8.0];
            let r = p[0].abs().max(p[1].abs()) * 0.55 + (p[0] * p[0] + p[1] * p[1]).sqrt() * 0.45;
            if r > 6.9 {
                out.rgb = mul(base, lean(0.92 + 0.12 * th(tx, ty, s + 121)));
            } else {
                let seed_b = (b[0].wrapping_mul(7).wrapping_add(b[2].wrapping_mul(13))) as u32;
                let wob = th(
                    lt[0] / 3,
                    lt[1] / 3,
                    s.wrapping_add(seed_b).wrapping_add(122),
                ) * 0.8;
                let ring = ((r + wob) / 1.6).floor() as i32;
                let mut k = if ring % 2 == 1 { 0.86 } else { 1.0 };
                if r < 1.2 {
                    k = 0.80;
                }
                out.rgb = mul(a2, lean(k * (0.97 + 0.06 * th(tx, ty, s + 123))));
            }
        }
        Pattern::Ore => {
            out.rgb = rock(t, base, mul(base, [0.74, 0.72, 0.86]), scale(base, 1.18), s);
            for i in 0..4u32 {
                let cx = 2.5 + 11.0 * bh(b, s + 131 + i * 7);
                let cy = 2.5 + 11.0 * bh(b, s + 132 + i * 7);
                let rad = 1.1 + 1.1 * bh(b, s + 133 + i * 7);
                let q = [
                    lt[0] as f32 + 0.5 - cx + top as f32 * 3.0,
                    lt[1] as f32 + 0.5 - cy,
                ];
                let d = ((q[0] * q[0]) + (q[1] * 1.15) * (q[1] * 1.15)).sqrt();
                if d < rad {
                    out.rgb = mul(a1, lean(steps(th(tx, ty, s + 134), 3.0, 0.88, 1.08)));
                    if q[0] < -0.2 && q[1] > 0.2 && d < rad * 0.8 {
                        out.rgb = a2;
                    }
                    out.glow = 1.0;
                } else if d < rad + 0.9 && q[0] > 0.0 && q[1] < 0.0 {
                    out.rgb = mul(out.rgb, [0.74, 0.72, 0.86]);
                }
            }
        }
        Pattern::Brick => {
            let row = ty / 4;
            let off = if row & 1 == 1 { 4 } else { 0 };
            let col = (tx + off) / 8;
            let ry = ((ty % 4) + 4) % 4;
            let rx = (((tx + off) % 8) + 8) % 8;
            if ry == 0 || rx == 0 {
                out.rgb = mul(a1, lean(0.95 + 0.1 * th(tx, ty, s + 141)));
            } else {
                let h = th(col, row, s + 142);
                let mut c = mul(base, lean(steps(h, 4.0, 0.86, 1.08)));
                if h > 0.86 {
                    c = a2;
                }
                if ry == 3 {
                    c = scale(c, 1.08);
                }
                out.rgb = scale(c, 0.96 + 0.08 * th(tx, ty, s + 143));
            }
        }
        Pattern::Powder => {
            let h = th(tx, ty, s + 151);
            out.rgb = scale(base, steps(blot(t, 3, s + 152), 3.0, 0.96, 1.02));
            if h > 0.985 {
                out.rgb = a2;
            }
            if h < 0.03 {
                out.rgb = a1;
            }
        }
        Pattern::Tiles => {
            let row = ty / 4;
            let ry = ((ty % 4) + 4) % 4;
            let off = if row & 1 == 1 { 2 } else { 0 };
            let rx = (((tx + off) % 4) + 4) % 4;
            let h = th((tx + off) / 4, row, s + 161);
            let k = 0.80 + 0.09 * ry as f32 + 0.08 * h;
            out.rgb = mul(base, lean(k));
            if h > 0.9 {
                out.rgb = mul(a2, lean(0.86 + 0.06 * ry as f32));
            }
            if rx == 3 && ry > 0 {
                out.rgb = scale(out.rgb, 0.88);
            }
            if ry == 0 {
                out.rgb = mul(a1, lean(0.95 + 0.1 * h));
            }
        }
        Pattern::Straw => {
            let h = th(tx, (ty + tx * 3) / 5, s + 171);
            out.rgb = mul(base, lean(steps(h, 4.0, 0.84, 1.10)));
            if h > 0.9 {
                out.rgb = a2;
            }
            if th(tx, 0, s + 172) < 0.18 && h < 0.6 {
                out.rgb = a1;
            }
        }
        Pattern::Veined => {
            let w =
                tx as f32 + ty as f32 * 0.6 + 4.0 * blot(t, 5, s + 181) + 3.0 * blot(t, 2, s + 182);
            let v = ((w / 13.0).fract() - 0.5).abs();
            out.rgb = scale(base, steps(th(tx, ty, s + 183), 3.0, 0.97, 1.02));
            if v < 0.04 {
                out.rgb = a1;
            }
            if (0.04..0.07).contains(&v) {
                out.rgb = mix(base, a1, 0.4);
            }
        }
        Pattern::Framed => {
            let (x, y) = (lt[0], lt[1]);
            let e = x.min(y).min(15 - x).min(15 - y);
            if e < 2 {
                out.rgb = mul(a1, lean(steps(th(tx, ty, s + 191), 3.0, 0.88, 1.08)));
                if e == 1 && (y == 14 || x == 1) {
                    out.rgb = scale(out.rgb, 1.12);
                }
            } else {
                out.rgb = mul(base, lean(steps(th(tx, ty, s + 192), 3.0, 0.96, 1.03)));
                if e == 2 && (y == 13 || x == 2) {
                    out.rgb = a2;
                }
                if e == 2 && (y == 2 || x == 13) {
                    out.rgb = scale(base, 0.86);
                }
                out.glow = 1.0;
            }
        }
        Pattern::Crystal => {
            let c = cells(t, 4.0, 1.0, s + 201);
            out.rgb = mix(base, a2, steps(c[2], 4.0, 0.0, 0.9));
            if c[0] < 0.8 && c[2] < 0.3 {
                out.rgb = a1;
            }
            out.glow = 1.0;
        }
        Pattern::Plaster => {
            let b0 = blot(t, 4, s + 211) * 0.6 + blot([tx + 1, ty + 3], 2, s + 212) * 0.4;
            out.rgb = mul(base, lean(steps(b0, 3.0, 0.94, 1.05)));
            let h = th(tx, ty, s + 213);
            if h < 0.04 {
                out.rgb = a1;
            }
            if h > 0.975 {
                out.rgb = a2;
            }
        }
        Pattern::Furnace => {
            let (x, y) = (lt[0], lt[1]);
            // Stone courses four texels tall, joints staggered, with a mortar line under each.
            let course = y / 4;
            let off = if course % 2 == 0 { 0 } else { 4 };
            let mut c = mul(base, lean(0.96 + 0.08 * th((x + off) / 8, course, s + 241)));
            if y % 4 == 0 || (x + off) % 8 == 0 {
                c = scale(c, 0.84);
            }
            out.rgb = c;
            // The iron posts at the corners, lit on the outer edge.
            if x <= 1 || x >= 14 {
                out.rgb = mul(a1, lean(steps(th(0, y, s + 242), 3.0, 0.92, 1.06)));
                if x == 0 || x == 15 {
                    out.rgb = scale(out.rgb, 1.12);
                }
            }
            // The iron cap, with a lit lip.
            if y >= 14 {
                out.rgb = mul(a1, lean(1.0));
                if y == 14 {
                    out.rgb = scale(out.rgb, 1.22);
                }
            }
            // Two slits for the draught.
            if (11..=12).contains(&y) && ((4..=5).contains(&x) || (10..=11).contains(&x)) {
                out.rgb = scale(a1, 0.8);
            }
            // The mouth: a lighter lip round an arch, a dark inside, the fire bed glowing at its foot.
            let mouth = ((4..=11).contains(&x) && (2..=8).contains(&y))
                || ((5..=10).contains(&x) && y == 9)
                || ((6..=9).contains(&x) && y == 10);
            let lip = ((3..=12).contains(&x) && (1..=9).contains(&y))
                || ((4..=11).contains(&x) && y == 10)
                || ((5..=10).contains(&x) && y == 11);
            if lip {
                out.rgb = scale(base, 1.2);
            }
            if mouth {
                let up = (y - 4).max(0) as f32 / 6.0;
                out.rgb = mix(
                    scale(a1, 0.62),
                    mix(a1, a2, 0.55),
                    (1.0 - up).clamp(0.0, 1.0),
                );
                out.glow = 1.0;
                if y <= 4 {
                    out.rgb = mul(a2, lean(0.82 + 0.3 * th(x, y, s + 243)));
                }
                // The grate: two bars across the mouth, dark against the fire.
                if y >= 5 && (x == 6 || x == 9) && y <= 9 {
                    out.rgb = scale(a1, 0.9);
                    out.glow = 0.0;
                }
            }
        }
        Pattern::SmokerSide => {
            let (x, y) = (lt[0], lt[1]);
            out.rgb = smoker_frame(x, y, a1, s).unwrap_or_else(|| smoker_panel(x, y, base, s));
        }
        Pattern::SmokerFront => {
            let (x, y) = (lt[0], lt[1]);
            out.rgb = smoker_frame(x, y, a1, s).unwrap_or_else(|| smoker_panel(x, y, base, s));
            // The window: a pale lip round dark glass with a glint.
            if (3..=12).contains(&x) && (9..=13).contains(&y) {
                out.rgb = scale(base, 1.3);
            }
            if (4..=11).contains(&x) && (10..=12).contains(&y) {
                out.rgb = scale(base, 0.28);
                if y == 12 && (5..=8).contains(&x) {
                    out.rgb = scale(base, 0.6);
                }
            }
            // The firebox: a lip round a dark mouth with flames along its floor.
            if (3..=12).contains(&x) && (2..=6).contains(&y) {
                out.rgb = scale(base, 1.2);
            }
            if (4..=11).contains(&x) && (3..=6).contains(&y) {
                out.rgb = scale(a1, 0.3);
                if y == 3 || (y == 4 && th(x, 0, s + 284) > 0.45) {
                    out.rgb = mul(a2, lean(0.85 + 0.3 * th(x, y, s + 285)));
                    out.glow = 1.0;
                }
            }
        }
        Pattern::SmokerTop => {
            let (x, y) = (lt[0], lt[1]);
            out.rgb = mul(
                base,
                lean(steps(th(x / 2, y / 2, s + 286), 3.0, 0.92, 1.08)),
            );
            if (3..=12).contains(&x) && (3..=12).contains(&y) {
                out.rgb = scale(base, 1.2);
            }
            if (4..=11).contains(&x) && (4..=11).contains(&y) {
                out.rgb = scale(base, 0.45);
            }
            if (5..=10).contains(&x) && (5..=10).contains(&y) {
                out.rgb = scale(base, 0.18);
            }
            // Wood corners.
            if (x <= 2 || x >= 13) && (y <= 2 || y >= 13) {
                out.rgb = mul(a1, lean(steps(th(x, y, s + 287), 3.0, 0.9, 1.08)));
            }
        }
        Pattern::BlastSide => {
            out.rgb = blast_body(lt[0], lt[1], base, a1, s);
        }
        Pattern::BlastFront => {
            let (x, y) = (lt[0], lt[1]);
            out.rgb = blast_body(x, y, base, a1, s);
            // The grille: a plate in a lip, dark behind three bars that glow when the fire is lit.
            if (2..=13).contains(&x) && (7..=12).contains(&y) {
                out.rgb = scale(a1, 1.05);
            }
            if (3..=12).contains(&x) && (8..=11).contains(&y) {
                out.rgb = scale(base, 0.3);
                if matches!(x, 4 | 5 | 7 | 8 | 10 | 11) {
                    out.rgb = mul(a2, lean(0.85 + 0.3 * th(x, y, s + 293)));
                    if y == 11 {
                        out.rgb = scale(out.rgb, 1.15);
                    }
                    out.glow = 1.0;
                }
            }
        }
        Pattern::Polished => {
            let c = polished_body(t, base, a1, a2, s);
            out.rgb = frame(c, lt, [tx, ty], a1, a2, s);
        }
        Pattern::PolishedTuff => {
            let c = mix(base, tuff(t, base, a1, a2, s + 40), 0.6);
            let c = mix(c, polished_body(t, base, a1, a2, s), 0.35);
            let mut c = frame(c, lt, [tx, ty], a1, a2, s);
            // A second, inner frame: a dark groove four texels in and a lit lip inside it, so the face reads as a
            // carved panel.
            let e = lt[0].min(lt[1]).min(15 - lt[0]).min(15 - lt[1]);
            if e == 3 {
                c = mix(c, a1, 0.5);
            } else if e == 4 && (lt[1] == 11 || lt[0] == 4) {
                c = mix(c, a2, 0.45);
            }
            out.rgb = c;
        }
        Pattern::SandTop => {
            // Wind-smoothed sand: soft broad bands over the ripples, a carved rim with a shadowed groove inside it.
            let band = steps(blot(t, 8, s + 55), 4.0, 0.95, 1.05);
            let c = scale(mix(base, dune(t, base, a1, a2, s + 50), 0.6), band);
            let mut c = frame(c, lt, [tx, ty], a1, a2, s);
            let e = lt[0].min(lt[1]).min(15 - lt[0]).min(15 - lt[1]);
            if e == 3 {
                c = mix(c, a1, 0.28);
            } else if e == 4 && (lt[1] == 11 || lt[0] == 4) {
                c = mix(c, a2, 0.3);
            }
            out.rgb = c;
        }
        Pattern::Tile => {
            let (x, y) = (lt[0] % 8, lt[1] % 8);
            let h = th(tx.div_euclid(8), ty.div_euclid(8), s + 311);
            if x == 0 || y == 0 {
                out.rgb = mul(a1, lean(0.94 + 0.08 * th(tx, ty, s + 312)));
            } else {
                let mut c = mul(base, lean(steps(h, 3.0, 0.94, 1.05)));
                if y == 7 || x == 1 {
                    c = mix(c, a2, 0.5);
                } else if y == 1 || x == 7 {
                    c = scale(c, 0.9);
                }
                out.rgb = scale(c, 0.97 + 0.06 * th(tx, ty, s + 313));
            }
        }
        Pattern::Columns => {
            if top != 0 {
                let c = cells(t, 5.0, 0.7, s + 321);
                if c[1] - c[0] < 0.9 {
                    out.rgb = mul(a1, lean(0.94 + 0.1 * th(tx, ty, s + 322)));
                } else {
                    out.rgb = mul(base, lean(steps(c[2], 4.0, 0.9, 1.08)));
                }
            } else {
                let cx = tx.div_euclid(3);
                let shade = steps(th(cx, 0, s + 323), 4.0, 0.88, 1.08);
                out.rgb = mul(base, lean(shade));
                if tx.rem_euclid(3) == 0 && th(tx, ty / 5, s + 324) > 0.22 {
                    out.rgb = mul(a1, lean(0.96 + 0.08 * th(tx, ty, s + 325)));
                }
            }
            let f = th(tx, ty, s + 326);
            if f > 0.955 {
                out.rgb = mix(out.rgb, a2, 0.6);
            } else if f < 0.035 {
                out.rgb = mix(out.rgb, a1, 0.7);
            }
        }
        Pattern::Strata => {
            if top != 0 {
                out.rgb = crag(t, base, a1, a2, s + 331);
            } else {
                // Wavy strata, each band its own shade, soft blotches across them, pale mineral bands, hairline
                // cracks and violet flecks.
                let wob = (th(tx.div_euclid(4), 0, s + 332) * 3.0) as i32;
                let yb = ty + wob;
                let band = yb.div_euclid(3);
                let tone = steps(th(band, 0, s + 333), 5.0, 0.82, 1.10);
                let mut c = mul(base, lean(tone * (0.94 + 0.12 * blot(t, 5, s + 338))));
                if th(band, 1, s + 339) > 0.88 {
                    c = mix(c, a2, 0.22);
                }
                if yb.rem_euclid(3) == 0 && th(tx.div_euclid(3), band, s + 334) > 0.3 {
                    c = mul(a1, lean(0.94 + 0.1 * th(tx, ty, s + 335)));
                }
                let f = th(tx, ty, s + 336);
                if f > 0.96 {
                    c = mix(c, a2, 0.6);
                } else if f < 0.03 {
                    c = mix(c, a1, 0.7);
                }
                if th(tx / 5, ty / 8, s + 337) > 0.86 && (tx * 2 + ty * 5).rem_euclid(11) == 0 {
                    c = a1;
                }
                out.rgb = c;
            }
        }
        Pattern::PebbleBrick => {
            // The bevelled-brick layout filled with small stones: each stone its own shade with a dark rim.
            let row = ty.div_euclid(8);
            let off = if row & 1 == 0 { 8 } else { 0 };
            let ry = ty.rem_euclid(8);
            let rx = (tx + off).rem_euclid(16);
            if ry == 0 || rx == 0 {
                out.rgb = mul(a1, lean(0.92 + 0.1 * th(tx, ty, s + 341)));
            } else {
                let c = cells(t, 3.0, 0.9, s + 342);
                let mut k = steps(c[2], 5.0, 0.84, 1.14);
                if c[1] - c[0] < 0.6 {
                    k *= 0.80;
                }
                let mut col = mul(base, lean(k));
                if c[2] > 0.78 {
                    col = mul(a2, lean(k));
                }
                if ry == 7 || rx == 1 {
                    col = mix(col, scale(a2, 1.12), 0.3);
                } else if ry == 1 || rx == 15 {
                    col = scale(col, 0.86);
                }
                out.rgb = col;
            }
        }
        Pattern::Granite => {
            // Reddish rock: broad mottling, clusters of pale feldspar crystals two texels wide, and small dark-violet
            // mica flecks (never black).
            let b = blot(t, 6, s + 411) * 0.5 + blot(t, 3, s + 412) * 0.5;
            let mut c = mul(base, lean(steps(b, 5.0, 0.88, 1.10)));
            let cl = blot(t, 5, s + 413);
            let cx = tx.div_euclid(2);
            let cy = ty.div_euclid(2);
            if th(cx, cy, s + 414) > 0.80 - 0.18 * cl {
                c = mix(c, a2, 0.7);
                if (tx.rem_euclid(2) == 0) && (ty.rem_euclid(2) == 1) {
                    c = scale(c, 1.08);
                }
            }
            if th(tx, ty, s + 415) < 0.05 + 0.04 * cl {
                c = mix(c, a1, 0.75);
            }
            out.rgb = c;
        }
        Pattern::Dune => out.rgb = dune(t, base, a1, a2, s),
        Pattern::Tuff => out.rgb = tuff(t, base, a1, a2, s),
        Pattern::BevelBrick | Pattern::MossyBrick => {
            // Large bevelled bricks in running bond: on a side the upper course is one big brick and the lower
            // course two (the big brick sits on top); mortar in the accent, a lit top and left bevel.
            let mossy = kind == Pattern::MossyBrick;
            let row = ty.div_euclid(8);
            let off = if row & 1 == 0 { 8 } else { 0 };
            let ry = ty.rem_euclid(8);
            let rx = (tx + off).rem_euclid(16);
            if ry == 0 || rx == 0 {
                out.rgb = mul(a1, lean(0.94 + 0.1 * th(tx, ty, s + 371)));
            } else {
                let h = th((tx + off).div_euclid(16), row, s + 372);
                let mut c = mul(base, lean(steps(h, 4.0, 0.92, 1.06)));
                if ry == 7 || rx == 1 {
                    c = mix(c, if mossy { scale(base, 1.18) } else { a2 }, 0.5);
                } else if ry == 1 || rx == 15 {
                    c = scale(c, 0.88);
                }
                let m = blot(t, 3, s + 373);
                out.rgb = scale(
                    c,
                    steps(m, 3.0, 0.97, 1.03) * (0.98 + 0.04 * th(tx, ty, s + 374)),
                );
            }
            if mossy {
                // Moss creeps over the upper edge of each brick and into the mortar.
                let upper = if ry >= 5 || ry == 0 { 0.30 } else { 0.0 };
                let m = blot(t, 3, s + 375) * 0.6 + th(tx, ty, s + 376) * 0.4 + upper;
                if m > 0.82 {
                    out.rgb = mul(a2, lean(steps(th(tx, ty, s + 377), 3.0, 0.88, 1.10)));
                }
            }
        }
        Pattern::TileSmall => {
            let (x, y) = (lt[0] % 4, lt[1] % 4);
            let h = th(tx.div_euclid(4), ty.div_euclid(4), s + 381);
            if x == 0 || y == 0 {
                out.rgb = mul(a1, lean(0.94 + 0.08 * th(tx, ty, s + 382)));
            } else {
                let mut c = mul(base, lean(steps(h, 4.0, 0.90, 1.08)));
                if y == 3 {
                    c = mix(c, a2, 0.45);
                }
                out.rgb = scale(c, 0.97 + 0.06 * th(tx, ty, s + 383));
            }
        }
        Pattern::Slate => {
            // Plates two texels thick that tilt one texel every six across; a dark seam under a lit edge.
            let plate = (ty + tx.div_euclid(6)).div_euclid(2);
            let r = (ty + tx.div_euclid(6)).rem_euclid(2);
            let h = th(plate, tx.div_euclid(9), s + 391);
            let mut c = mul(base, lean(steps(h, 5.0, 0.84, 1.10)));
            if r == 0 && th(plate, 5, s + 392) > 0.25 {
                c = mul(a1, lean(0.92 + 0.1 * th(tx, ty, s + 393)));
            } else if r == 1 {
                c = mix(c, a2, 0.25);
            }
            let f = th(tx, ty, s + 394);
            if f > 0.97 {
                c = mix(c, a2, 0.7);
            } else if f < 0.03 {
                c = mix(c, a1, 0.7);
            }
            if th(tx.div_euclid(4), ty.div_euclid(6), s + 395) > 0.88 && tx.rem_euclid(4) == 1 {
                c = mul(a1, lean(0.9));
            }
            out.rgb = c;
        }
        Pattern::Crag => out.rgb = crag(t, base, a1, a2, s),
        Pattern::Bale => {
            // Packed strands up the face, a darker gap now and then, a shaded fold at the two side edges, and the
            // two twines (two texels wide, lit on their left texel) at a quarter and three quarters across.
            let x = lt[0];
            let h = th(tx, (ty + tx * 3) / 3, s + 261);
            out.rgb = mul(base, lean(steps(h, 4.0, 0.88, 1.08)));
            if h > 0.86 {
                out.rgb = a2;
            }
            if th(tx, (ty + tx * 5) / 4, s + 262) < 0.12 {
                out.rgb = mul(base, [0.80, 0.78, 0.88]);
            }
            if x == 0 || x == 15 {
                out.rgb = mul(out.rgb, [0.90, 0.88, 0.95]);
            }
            if matches!(x, 3 | 4 | 11 | 12) {
                let lit = if x == 3 || x == 11 { 1.06 } else { 0.88 };
                out.rgb = mul(a1, lean(lit * (0.96 + 0.08 * th(tx, ty / 2, s + 263))));
            }
        }
        Pattern::BaleEnd => {
            // Cut straw ends packed tight, a folded rim, and the two twines each way crossing the end.
            let (x, y) = (lt[0], lt[1]);
            let h = th(tx, ty, s + 271);
            out.rgb = mul(base, lean(steps(h, 4.0, 0.82, 1.10)));
            if h > 0.86 {
                out.rgb = a2;
            }
            if h < 0.14 {
                out.rgb = mul(base, [0.74, 0.70, 0.84]);
            }
            let e = x.min(y).min(15 - x).min(15 - y);
            if e == 0 {
                out.rgb = mul(base, lean(0.84));
            } else if e == 1 {
                out.rgb = mul(base, lean(1.04));
            }
            let bx = matches!(x, 3 | 4 | 11 | 12);
            let by = matches!(y, 3 | 4 | 11 | 12);
            if bx || by {
                let lit = if (bx && (x == 3 || x == 11)) || (by && (y == 3 || y == 11)) {
                    1.06
                } else {
                    0.88
                };
                out.rgb = mul(a1, lean(lit * (0.96 + 0.08 * th(tx / 2, ty / 2, s + 273))));
                if bx && by {
                    out.rgb = mul(a1, lean(1.14));
                }
            }
        }
        Pattern::FurnaceTop => {
            let (x, y) = (lt[0], lt[1]);
            out.rgb = mul(a1, lean(steps(th(x / 2, y / 2, s + 251), 3.0, 0.98, 1.08)));
            // A raised rim round the plate.
            if x == 0 || y == 0 || x == 15 || y == 15 {
                out.rgb = scale(out.rgb, 0.8);
            } else if x == 1 || y == 1 || x == 14 || y == 14 {
                out.rgb = scale(out.rgb, 1.2);
            }
            // The flue: a slot showing the fire below it.
            if (5..=10).contains(&x) && (6..=9).contains(&y) {
                out.rgb = mix(scale(a1, 0.6), a2, if y == 7 || y == 8 { 0.9 } else { 0.5 });
                out.glow = 1.0;
            }
        }
        Pattern::Workbench => {
            let (x, y) = (lt[0], lt[1]);
            const METAL: [f32; 3] = [0.66, 0.70, 0.80];
            if y >= 13 {
                // The apron: dark, with a shadow row under it.
                out.rgb = mul(a1, lean(steps(th(tx, ty, s + 231), 3.0, 0.9, 1.08)));
                if y == 13 {
                    out.rgb = scale(out.rgb, 0.78);
                }
            } else if x <= 2 || x >= 13 {
                // The posts: dark and vertical, lit on the outer edge, shaded on the inner one.
                out.rgb = mul(a1, lean(steps(th(tx, 0, s + 232), 3.0, 0.92, 1.06)));
                if x == 0 || x == 15 {
                    out.rgb = scale(out.rgb, 1.12);
                }
                if x == 2 || x == 13 {
                    out.rgb = scale(out.rgb, 0.8);
                }
            } else {
                // Planks run up, four texels wide, with a seam between them.
                let board = (x - 3) / 4;
                out.rgb = mul(base, lean(0.95 + 0.10 * th(board, 0, s + 233)));
                if (x - 3) % 4 == 3 {
                    out.rgb = scale(out.rgb, 0.86);
                }
                if th(x, y / 3, s + 234) > 0.8 {
                    out.rgb = scale(out.rgb, 0.93);
                }
                let handle = mul(a1, lean(1.0));
                let inside =
                    |x0: i32, x1: i32, y0: i32, y1: i32| x >= x0 && x <= x1 && y >= y0 && y <= y1;
                // The saw: a handle at the left, a blade with teeth under it.
                if inside(3, 4, 10, 11) {
                    out.rgb = handle;
                }
                if inside(5, 12, 10, 11) {
                    out.rgb = METAL;
                    if y == 10 {
                        out.rgb = scale(METAL, 0.8);
                    }
                }
                if inside(5, 12, 9, 9) && x % 2 == 1 {
                    out.rgb = scale(METAL, 0.8);
                }
                // The hammer: a handle and a head across its top.
                if inside(8, 9, 2, 4) {
                    out.rgb = handle;
                }
                if inside(6, 11, 5, 6) {
                    out.rgb = METAL;
                    if y == 5 {
                        out.rgb = scale(METAL, 0.8);
                    }
                }
            }
        }
        Pattern::Fibre => {
            out.rgb = soil(t, base, a2, base, s);
            let run = th(tx / 4, ty, s + 221);
            if run > 0.82 && th(tx, ty, s + 222) > 0.3 {
                out.rgb = mul(a1, lean(0.95 + 0.1 * run));
            }
        }
        Pattern::Wool => {
            let row = ty / 3;
            let ry = ((ty % 3) + 3) % 3;
            let off = if row & 1 == 1 { 2 } else { 0 };
            let rx = (((tx + off) % 4) + 4) % 4;
            // Each stitch is a soft loop: its middle two columns are lit toward the top, its sides lean darker.
            let mut k = match (rx, ry) {
                (1 | 2, 2) => 1.10,
                (1 | 2, 1) => 1.03,
                (1 | 2, _) => 0.95,
                (_, 2) => 0.97,
                _ => 0.90,
            };
            k *= steps(blot(t, 4, s + 232), 3.0, 0.96, 1.04);
            let h = th(tx, ty, s + 231);
            k *= 0.96 + 0.08 * h;
            out.rgb = mul(base, lean(k));
            if (rx == 0 || rx == 3) && ry == 0 {
                out.rgb = mul(a1, lean(0.96 + 0.08 * h));
            }
            if h > 0.965 {
                out.rgb = a2;
            }
        }
    }
    out
}

/// What a pattern averages to: the far colour of a face, and the colour a face has with the patterns off. Mirrors
/// `pattern_mean` in shader.wgsl.
fn pattern_mean(kind: Pattern, base: [f32; 3], a1: [f32; 3], a2: [f32; 3]) -> [f32; 3] {
    match kind {
        Pattern::TurfSide => mix(scale(a1, 0.95), base, 0.55),
        Pattern::UnderSoil => scale(a1, 0.95),
        Pattern::Rings => scale(a2, 0.94),
        _ => base,
    }
}

fn rgb01(c: [u8; 3]) -> [f32; 3] {
    [
        c[0] as f32 / 255.0,
        c[1] as f32 / 255.0,
        c[2] as f32 / 255.0,
    ]
}

/// The texel at `(u, v)` on one face of a block at the origin, with the block's art. `face` is 0 +x, 1 -x, 2 +y,
/// 3 -y, 4 +z, 5 -z (the shader's order). `u` runs right and `v` up across the face, as the shader lays them out:
/// on x faces (z, y), on y faces (x, z), on z faces (x, y). Each is 0 to `TEXELS - 1`.
///
/// Mirrors `surface` in shader.wgsl with the bake at 1 and the fade at 1: the icon is never far away.
pub fn paint(art: &Art, face: u8, u: u32, v: u32) -> Texel {
    let base = rgb01(art.base);
    let a1 = rgb01(art.accent);
    let a2 = rgb01(art.accent2);
    let axis = face / 2;
    let (mut kind, top) = match (axis, face) {
        (1, 2) => (art.top, 1),
        (1, _) => (art.bottom, -1),
        _ => (art.side, 0),
    };
    // The front face of a furnace wears the mouth (`Art::front`).
    if axis != 1 && art.front != 0 && face == art.front - 1 {
        kind = match art.side {
            Pattern::SmokerSide => Pattern::SmokerFront,
            Pattern::BlastSide => Pattern::BlastFront,
            _ => Pattern::Furnace,
        };
    }
    let mean = pattern_mean(kind, base, a1, a2);
    if kind == Pattern::Flat {
        return Texel {
            rgb: mean,
            glow: 0.0,
        };
    }
    let t = [u as i32, v as i32];
    let seed = art.seed as u32 * 1013 + axis as u32 * 7;
    let p = pattern(kind, t, t, [0, 0, 0], top, base, a1, a2, seed);
    let k = art.contrast as f32 / 128.0;
    let rgb = [
        (mean[0] + (p.rgb[0] - mean[0]) * k).max(0.0),
        (mean[1] + (p.rgb[1] - mean[1]) * k).max(0.0),
        (mean[2] + (p.rgb[2] - mean[2]) * k).max(0.0),
    ];
    Texel {
        rgb,
        glow: p.glow * art.glow as f32 / 255.0,
    }
}

/// A glass pane's texel: the glass colour, with the pale rim round each block and two diagonal glints, on the same
/// grid as the world (`fs_glass` in water.wgsl).
pub fn glass(base: [u8; 3], u: u32, v: u32) -> [f32; 3] {
    let (x, y) = (u as i32, v as i32);
    let rim = x == 0 || x == 15 || y == 0 || y == 15;
    let d = x + y;
    let glint = ((d == 9 || d == 10) || d == 13) && (3..=12).contains(&x);
    let mark = match (rim, glint) {
        (true, _) => 0.6,
        (false, true) => 0.45,
        _ => 0.0,
    };
    mix(rgb01(base), [0.96, 0.95, 1.0], mark)
}

/// The hole shares of the leaf pass (`HOLES_OUTER` and `HOLES_INNER` in shader.wgsl): the fraction of texels cut away.
const LEAF_HOLES_OUTER: f32 = 0.47;
const LEAF_HOLES_INNER: f32 = 0.30;

/// The shader's `hash3` (shader.wgsl), ported exactly.
fn hash3(p: [f32; 3]) -> f32 {
    let q = |x: f32| (x * std::f32::consts::FRAC_1_PI + 0.1).rem_euclid(1.0) * 17.0;
    let (x, y, z) = (q(p[0]), q(p[1]), q(p[2]));
    (x * y * z * (x + y + z)).rem_euclid(1.0)
}

/// A leaf block's texel on one face, as the leaf pass draws it at close range (`fs_leaf` in shader.wgsl): `None` is a
/// hole, otherwise the biome colour in one of three or four shades. `inner` is the layer behind the outer one, which
/// the holes show. The world's texels sit on a fixed world grid, so an icon's holes fall in other places than a
/// particular leaf's, but they come from the same mask and shade rules.
pub fn leaf(base: [u8; 3], face: u8, u: u32, v: u32, inner: bool) -> Option<[f32; 3]> {
    let (kind, share) = if inner {
        (2.0_f32, LEAF_HOLES_INNER)
    } else {
        (1.0_f32, LEAF_HOLES_OUTER)
    };
    let f = face as f32;
    let seed = [kind * 7.31 + f * 1.7, kind * 3.17, f * 5.3];
    let cell = [u as f32, v as f32, 0.0];
    let add = |a: [f32; 3], b: [f32; 3]| [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
    // Coarse cells of four texels, so holes come in small ragged clusters.
    let coarse = cell.map(|c| (c / 4.0).floor());
    let h = hash3(add(cell, seed)) * 0.6 + hash3(add(add(coarse, seed), [3.7; 3])) * 0.4;
    if h < share {
        return None;
    }
    let hs = hash3(add(add(cell.map(|c| c * 1.37), seed), [11.0; 3]));
    let mut s = 0.80 + 0.12 * (hs * 4.0).floor();
    if hs > 0.955 {
        s = 1.30;
    }
    if hs < 0.045 {
        s = 0.58;
    }
    let mut tint = [
        (1.0 + 0.06 * (s - 0.98)) * s,
        s,
        (1.0 - 0.10 * (s - 0.98)) * s,
    ];
    if inner {
        tint = tint.map(|t| t * 0.84);
    }
    let b = rgb01(base);
    Some([
        (b[0] * tint[0]).clamp(0.0, 1.0),
        (b[1] * tint[1]).clamp(0.0, 1.0),
        (b[2] * tint[2]).clamp(0.0, 1.0),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::art::Art;

    #[test]
    fn a_flat_face_is_its_base_colour() {
        let art = Art::flat([120, 200, 60]);
        assert_eq!(paint(&art, 0, 3, 4).rgb, rgb01([120, 200, 60]));
    }

    #[test]
    fn a_patterned_face_has_several_shades() {
        let art = Art::same(
            Pattern::Rock,
            [150, 146, 156],
            [96, 92, 110],
            [190, 186, 196],
        );
        let mut shades = std::collections::HashSet::new();
        for u in 0..TEXELS {
            for v in 0..TEXELS {
                let c = paint(&art, 4, u, v).rgb;
                shades.insert((c[0] * 255.0) as u32);
            }
        }
        assert!(shades.len() > 4, "only {} shades", shades.len());
    }

    #[test]
    fn nothing_goes_black() {
        for pattern in [Pattern::Soil, Pattern::Rock, Pattern::Bark, Pattern::Brick] {
            let art = Art::same(pattern, [40, 36, 60], [30, 26, 50], [50, 44, 70]);
            for u in 0..TEXELS {
                for v in 0..TEXELS {
                    let c = paint(&art, 0, u, v).rgb;
                    assert!(c.iter().any(|&x| x > 0.05), "{pattern:?} went black");
                }
            }
        }
    }

    #[test]
    fn glass_has_a_rim_and_glints() {
        let base = [120, 180, 220];
        assert_ne!(glass(base, 0, 5), glass(base, 5, 5));
        assert_eq!(glass(base, 1, 1), rgb01(base));
    }
}
