//! The forge: tool, sword and material models in the Orvale item style. Every model is fine voxels on one grid
//! (`CELL`, a sixteenth of the model's unit), drawn from a pixel pattern and a metal swatch, or built from a shape.
//!
//! The style (Nate's pick of three mockups, 7 Dec 2026, `/mnt/project-files/item-style/`):
//! - A head or blade is three voxels thick in its core and one at its edges, so it has a bevel from any side.
//! - Rim light is built in: an edge open to the upper left takes the swatch's shine, one open to the lower right its
//!   deep tone, and the row under a top edge its light tone.
//! - Glow is an accent: inlays, gems and cores marked `G` and `E` are drawn unlit, and the icon baker spills their
//!   colour into a soft halo and the outline next to them. Tiers 1 to 3 have no glow; 4 to 8 each have their own.
//! - Each tier has its own silhouette as well as its own colour.
//!
//! Pattern roles: `.` empty, `M` metal (bevelled, rim lit), `K` dark metal, `L` light metal, `S` an edge in shine,
//! `G` glow inlay, `E` gem (glows, stands proud front and back), `A` trim, `R` rivet (metal with trim studs),
//! `H` handle (two voxels deep), `W` wrap or lashing.
//!
//! No textures: every voxel is one palette colour, and the shade comes from the lighting, as in the world.
use crate::item_look::{Piece, Rgb};

/// The side of one voxel, in model units. A tool is sixteen voxels long, about one model unit.
pub const CELL: f32 = 1.0 / 16.0;

/// A metal's colours.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Swatch {
    pub deep: Rgb,
    pub base: Rgb,
    pub light: Rgb,
    pub shine: Rgb,
    /// The `K` role: a dark, blue-purple steel (never black).
    pub dark: Rgb,
    /// The tier's glow, if it has one.
    pub glow: Option<Rgb>,
    pub trim: Rgb,
    pub trim_light: Rgb,
    pub handle: Rgb,
    pub handle_dark: Rgb,
    pub wrap: Rgb,
    pub wrap_dark: Rgb,
    /// A set gem's colour; it glows.
    pub gem: Option<Rgb>,
}

/// The eight metals by tier: wood 1, stone 2, iron 3, Sunbrass 4, Azure Steel 5, Glow Steel 6, Rime Diamond 7,
/// Verdant 8.
pub const SWATCHES: [Swatch; 8] = [
    // Wood
    Swatch {
        // Matched to the plank and log art (block_art.rs `plank`, `trunk`): planks' base, their dark seam, the bark.
        deep: [0x70, 0x4A, 0x32],
        base: [0xB2, 0x7E, 0x4A],
        light: [0xCC, 0x96, 0x5C],
        shine: [0xE6, 0xBA, 0x84],
        dark: [0x4E, 0x34, 0x3E],
        glow: None,
        trim: [0x96, 0x68, 0x3E],
        trim_light: [0xCC, 0x96, 0x5C],
        handle: [0x60, 0x42, 0x34],
        handle_dark: [0x3E, 0x2C, 0x2C],
        wrap: [0xD8, 0xC0, 0x8A],
        wrap_dark: [0xA8, 0x8C, 0x5A],
        gem: None,
    },
    // Stone
    Swatch {
        deep: [0x5A, 0x5E, 0x70],
        base: [0x86, 0x8A, 0x96],
        light: [0xAE, 0xB2, 0xBC],
        shine: [0xCE, 0xD1, 0xD8],
        dark: [0x5A, 0x5E, 0x70],
        glow: None,
        trim: [0x6E, 0x74, 0x88],
        trim_light: [0xAE, 0xB2, 0xBC],
        handle: [0x8A, 0x6A, 0x4F],
        handle_dark: [0x5E, 0x42, 0x3A],
        wrap: [0xD8, 0xC0, 0x8A],
        wrap_dark: [0xA8, 0x8C, 0x5A],
        gem: None,
    },
    // Iron
    Swatch {
        deep: [0x66, 0x70, 0x8A],
        base: [0x9A, 0xA3, 0xB5],
        light: [0xC6, 0xCD, 0xD9],
        shine: [0xEE, 0xF2, 0xF8],
        dark: [0x66, 0x70, 0x8A],
        glow: None,
        trim: [0x5A, 0x60, 0x78],
        trim_light: [0x8A, 0x92, 0xA8],
        handle: [0x7A, 0x5A, 0x44],
        handle_dark: [0x5E, 0x42, 0x3A],
        wrap: [0x5E, 0x42, 0x3A],
        wrap_dark: [0x4A, 0x34, 0x34],
        gem: None,
    },
    // Sunbrass
    Swatch {
        deep: [0xA8, 0x64, 0x2A],
        base: [0xD9, 0x9A, 0x3C],
        light: [0xF0, 0xC0, 0x60],
        shine: [0xFF, 0xE6, 0xA0],
        dark: [0xA8, 0x64, 0x2A],
        glow: Some([0xFF, 0xB3, 0x47]),
        trim: [0xB8, 0x7A, 0x30],
        trim_light: [0xF7, 0xD2, 0x7A],
        handle: [0x6A, 0x4A, 0x3C],
        handle_dark: [0x4E, 0x34, 0x36],
        wrap: [0x8E, 0x3B, 0x2E],
        wrap_dark: [0x6A, 0x2C, 0x2A],
        gem: Some([0xFF, 0x8A, 0x3A]),
    },
    // Azure Steel
    Swatch {
        deep: [0x2E, 0x3A, 0x80],
        base: [0x4A, 0x5C, 0xB8],
        light: [0x7C, 0x8E, 0xE0],
        shine: [0xBC, 0xC8, 0xFF],
        dark: [0x2E, 0x3A, 0x80],
        glow: Some([0x6F, 0xE8, 0xFF]),
        trim: [0xC8, 0xCE, 0xE8],
        trim_light: [0xFF, 0xFF, 0xFF],
        handle: [0x3A, 0x34, 0x58],
        handle_dark: [0x2A, 0x26, 0x44],
        wrap: [0x2C, 0x3A, 0x70],
        wrap_dark: [0x22, 0x2C, 0x58],
        gem: Some([0x6F, 0xE8, 0xFF]),
    },
    // Glow Steel
    Swatch {
        deep: [0x3E, 0x44, 0x62],
        base: [0x5A, 0x62, 0x86],
        light: [0x7E, 0x88, 0xAA],
        shine: [0xB4, 0xBC, 0xD6],
        dark: [0x46, 0x4C, 0x6E],
        glow: Some([0xDF, 0xFF, 0x6A]),
        trim: [0x8E, 0x98, 0xB8],
        trim_light: [0xC8, 0xD0, 0xE4],
        handle: [0x3A, 0x36, 0x56],
        handle_dark: [0x2E, 0x2A, 0x46],
        wrap: [0x6A, 0x8A, 0x3A],
        wrap_dark: [0x4E, 0x6A, 0x2C],
        gem: Some([0xDF, 0xFF, 0x6A]),
    },
    // Rime Diamond
    Swatch {
        deep: [0x7A, 0xA8, 0xCC],
        base: [0xA8, 0xD4, 0xEA],
        light: [0xD6, 0xF0, 0xFA],
        shine: [0xFF, 0xFF, 0xFF],
        dark: [0x7A, 0xA8, 0xCC],
        glow: Some([0x9F, 0xF4, 0xFF]),
        trim: [0xE8, 0xF4, 0xFA],
        trim_light: [0xFF, 0xFF, 0xFF],
        handle: [0x5A, 0x6A, 0x90],
        handle_dark: [0x44, 0x50, 0x7A],
        wrap: [0xDC, 0xEA, 0xF4],
        wrap_dark: [0xA8, 0xC0, 0xD8],
        gem: Some([0xB8, 0xFA, 0xFF]),
    },
    // Verdant
    Swatch {
        deep: [0x1F, 0x50, 0x34],
        base: [0x3F, 0x80, 0x50],
        light: [0x6F, 0xB0, 0x70],
        shine: [0xB0, 0xE8, 0x90],
        dark: [0x1F, 0x50, 0x34],
        glow: Some([0x7C, 0xFF, 0xB0]),
        trim: [0xD9, 0xA4, 0x41],
        trim_light: [0xF7, 0xD2, 0x7A],
        handle: [0x5E, 0x42, 0x3A],
        handle_dark: [0x44, 0x30, 0x2E],
        wrap: [0x4F, 0xA0, 0x48],
        wrap_dark: [0x2F, 0x70, 0x34],
        gem: Some([0x4C, 0xFF, 0xA0]),
    },
];

/// Gold, for gold bars: warm yellow with an orange deep tone.
pub const GOLD: Swatch = Swatch {
    deep: [0xA8, 0x74, 0x2A],
    base: [0xD9, 0xA4, 0x41],
    light: [0xF0, 0xC0, 0x60],
    shine: [0xFF, 0xF0, 0xB0],
    dark: [0xA8, 0x74, 0x2A],
    glow: None,
    trim: [0xB8, 0x7A, 0x30],
    trim_light: [0xF7, 0xD2, 0x7A],
    handle: [0x8A, 0x6A, 0x4F],
    handle_dark: [0x5E, 0x42, 0x3A],
    wrap: [0x8E, 0x3B, 0x2E],
    wrap_dark: [0x6A, 0x2C, 0x2A],
    gem: None,
};

/// The swatch of a tier (0 and 1 are wood; anything past 8 is Verdant).
pub fn swatch(tier: u8) -> &'static Swatch {
    &SWATCHES[(tier.clamp(1, 8) - 1) as usize]
}

/// One voxel of a model on the grid, before it becomes a piece.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Vox {
    at: [i32; 3],
    rgb: Rgb,
    glow: bool,
}

fn finish(v: Vec<Vox>) -> Vec<Piece> {
    let mut out: Vec<Piece> = Vec::with_capacity(v.len());
    let mut seen = std::collections::HashSet::new();
    for x in v {
        if !seen.insert(x.at) {
            continue;
        }
        let lo = x.at.map(|c| c as f32 * CELL);
        out.push(Piece {
            min: lo,
            max: [lo[0] + CELL, lo[1] + CELL, lo[2] + CELL],
            rgb: x.rgb,
            glow: x.glow,
        });
    }
    crate::item_look::centre(&mut out);
    out
}

/// Builds a model from an upright pattern (row 0 at the top) in a swatch. See the module notes for the roles.
pub fn extrude(pattern: &[&str], sw: &Swatch) -> Vec<Piece> {
    finish(extrude_vox(pattern, sw))
}

/// `extrude`'s voxels, before they are made into centred pieces.
fn extrude_vox(pattern: &[&str], sw: &Swatch) -> Vec<Vox> {
    let rows = pattern.len() as i32;
    let at = |x: i32, y: i32| -> u8 {
        if x < 0 || y < 0 || y >= rows {
            return b'.';
        }
        let line = pattern[(rows - 1 - y) as usize].as_bytes();
        *line.get(x as usize).unwrap_or(&b'.')
    };
    let filled = |x: i32, y: i32| at(x, y) != b'.';
    let is_metal = |c: u8| matches!(c, b'M' | b'K' | b'G' | b'R' | b'L' | b'S');
    let mut v = Vec::new();
    for y in 0..rows {
        for x in 0..pattern[(rows - 1 - y) as usize].len() as i32 {
            let ch = at(x, y);
            if ch == b'.' {
                continue;
            }
            let (up, left, down, right) = (
                !filled(x, y + 1),
                !filled(x - 1, y),
                !filled(x, y - 1),
                !filled(x + 1, y),
            );
            let edge = up || left || down || right;
            let lit = up || left;
            let shade = down || right;
            let bevel = if edge { 1 } else { 3 };
            let (rgb, glow, depth) = match ch {
                b'M' | b'R' => {
                    let rgb = if edge && lit && !shade {
                        sw.shine
                    } else if edge && shade && !lit {
                        sw.deep
                    } else if edge || !filled(x - 1, y + 1) || !is_metal(at(x, y + 1)) {
                        sw.light
                    } else {
                        sw.base
                    };
                    (rgb, false, bevel)
                }
                b'K' => (sw.dark, false, bevel),
                b'L' => (sw.light, false, 3),
                b'S' => (sw.shine, false, 1),
                b'G' => (sw.glow.unwrap_or(sw.light), sw.glow.is_some(), 3),
                b'E' => (sw.gem.unwrap_or(sw.light), sw.gem.is_some(), 3),
                b'A' => (if up { sw.trim_light } else { sw.trim }, false, 3),
                b'H' => (
                    if x % 2 == 1 {
                        sw.handle
                    } else {
                        sw.handle_dark
                    },
                    false,
                    2,
                ),
                b'W' => (
                    if (x + y) % 2 == 0 {
                        sw.wrap
                    } else {
                        sw.wrap_dark
                    },
                    false,
                    3,
                ),
                _ => continue,
            };
            // Depth 1 is the middle layer, 2 the middle and the one behind, 3 one each side.
            let zs: &[i32] = match depth {
                1 => &[0],
                2 => &[0, 1],
                _ => &[-1, 0, 1],
            };
            for &z in zs {
                v.push(Vox {
                    at: [x, y, z],
                    rgb,
                    glow,
                });
            }
            match ch {
                b'R' => {
                    for z in [-2, 2] {
                        v.push(Vox {
                            at: [x, y, z],
                            rgb: sw.trim_light,
                            glow: false,
                        });
                    }
                }
                b'E' => {
                    for z in [-2, 2] {
                        v.push(Vox {
                            at: [x, y, z],
                            rgb,
                            glow,
                        });
                    }
                }
                _ => {}
            }
        }
    }
    v
}

/// A pickaxe of a tier, 1 to 8.
pub fn pickaxe(tier: u8) -> Vec<Piece> {
    let t = tier.clamp(1, 8);
    extrude(PICK[(t - 1) as usize], swatch(t))
}

/// A sword of a tier, 1 to 8.
pub fn sword(tier: u8) -> Vec<Piece> {
    let t = tier.clamp(1, 8);
    extrude(SWORD[(t - 1) as usize], swatch(t))
}

/// An axe of a tier, its blade to the left so that on an icon's diagonal it points up. Every tier has its own head.
pub fn axe(tier: u8) -> Vec<Piece> {
    let t = tier.clamp(1, 8);
    extrude(AXE[(t - 1) as usize], swatch(t))
}

/// A shovel of a tier, as `axe`.
pub fn shovel(tier: u8) -> Vec<Piece> {
    let t = tier.clamp(1, 8);
    extrude(SHOVEL[(t - 1) as usize], swatch(t))
}

/// A hoe of a tier, 1 to 8: a flat blade swept out from the top of the handle, hooked at the cutting end, so the head points the same way on an icon as the axe. Each tier has its own blade shape echoing its pickaxe and sword: plain wood, stone and iron, then a rounded ember blade (Sunbrass), a forked blade with cyan tips (Azure), a narrow lime-veined blade (Glow Steel), a scalloped ice blade (Rime) and a leafed blade (Verdant).
pub fn hoe(tier: u8) -> Vec<Piece> {
    let t = tier.clamp(1, 8);
    extrude(HOE[(t - 1) as usize], swatch(t))
}

/// A bow from its row in `crate::bow`: a curved wooden stave with a grip, a taut string down the right side. Its
/// colours come from the row, so a new bow is a new row and no new drawing code unless it wants its own shape.
pub fn bow(look: &crate::bow::BowLook) -> Vec<Piece> {
    extrude(BOW, &bow_swatch(look))
}

fn bow_swatch(look: &crate::bow::BowLook) -> Swatch {
    // The string is the `K` role, one voxel deep, so it reads as a thread and not a slab.
    Swatch {
        deep: look.wood_dark,
        base: look.wood,
        light: look.wood,
        shine: look.wood,
        dark: look.string,
        handle: look.grip,
        handle_dark: look.grip,
        ..*swatch(1)
    }
}

/// The bow's raw voxels, the centre of their bounds, and a function to make a raw voxel into a piece in the bow's
/// centred frame. The frame and the string are drawn apart (`bow_frame`, `bow_string`) so the string can bend.
fn bow_raw(look: &crate::bow::BowLook) -> (Vec<Vox>, [f32; 3]) {
    let v = extrude_vox(BOW, &bow_swatch(look));
    let pieces: Vec<Piece> = v.iter().map(|x| vox_piece(x)).collect();
    let (lo, hi) = crate::item_look::bounds(&pieces);
    let c = [
        (lo[0] + hi[0]) / 2.0,
        (lo[1] + hi[1]) / 2.0,
        (lo[2] + hi[2]) / 2.0,
    ];
    (v, c)
}

fn vox_piece(v: &Vox) -> Piece {
    let lo = v.at.map(|c| c as f32 * CELL);
    Piece {
        min: lo,
        max: [lo[0] + CELL, lo[1] + CELL, lo[2] + CELL],
        rgb: v.rgb,
        glow: v.glow,
    }
}

fn shifted(mut p: Piece, c: [f32; 3]) -> Piece {
    for i in 0..3 {
        p.min[i] -= c[i];
        p.max[i] -= c[i];
    }
    p
}

/// The bow without its string, centred as `bow` is: what the hand holds (the string is `bow_string`).
pub fn bow_frame(look: &crate::bow::BowLook) -> Vec<Piece> {
    let (v, c) = bow_raw(look);
    v.iter()
        .filter(|x| x.rgb != look.string)
        .map(|x| shifted(vox_piece(x), c))
        .collect()
}

/// The string, in the bow model's frame: straight at `pull` 0, drawn back into a V to the nock as `pull` grows to 1.
/// With `nocked`, an arrow lies along the bow's x axis from the nock, head toward the belly (past the grip). `full`
/// (0 to 1) is how far past the last stage's draw it is: the string goes three voxels deeper, so a full draw reads.
pub fn bow_string(
    look: &crate::bow::BowLook,
    head: [u8; 3],
    pull: f32,
    full: f32,
    nocked: bool,
) -> Vec<Piece> {
    let nock = nock_x(pull, full);
    let mut out = string_at(look, nock);
    if nocked {
        out.extend(arrow_at(look, head, nock.round(), 0.0));
    }
    out
}

/// Where the string's nock sits along the bow's x axis (cells) at `pull` and `full`.
fn nock_x(pull: f32, full: f32) -> f32 {
    13.0 + 5.0 * pull.clamp(-0.5, 1.0) + 3.0 * full.clamp(0.0, 1.0)
}

/// The moment after the release: the string springing at `pull` (it rings past rest, so it may be negative) and the
/// arrow that was on it sliding off toward the belly, `slide` cells past where it sat at full draw. The arrow is the
/// same voxels as the nocked one, so the hand shows it leaving the bow before the flying arrow takes over.
pub fn bow_loosed(look: &crate::bow::BowLook, head: [u8; 3], pull: f32, slide: f32) -> Vec<Piece> {
    let mut out = string_at(look, nock_x(pull, 0.0));
    out.extend(arrow_at(look, head, nock_x(1.0, 1.0).round(), slide));
    out
}

/// The string from each tip to the nock at `nock` (cells along x).
fn string_at(look: &crate::bow::BowLook, nock: f32) -> Vec<Piece> {
    let (_, c) = bow_raw(look);
    // A thin cord, not whole voxels: whole voxels made a pale staircase that filled the first-person view at full
    // draw. Each half runs from a tip, (13, 15) or (13, 0), to the nock at (nock, 7.5) as short thin boxes along the
    // true line, a third of a voxel thick.
    const HALF: f32 = 0.16;
    const STEPS: usize = 14;
    let mut out = Vec::new();
    for tip_y in [15.5_f32, 0.5] {
        let (x0, y0, x1, y1) = (13.5, tip_y, nock + 0.5, 8.0);
        for i in 0..STEPS {
            let t0 = i as f32 / STEPS as f32;
            let t1 = (i + 1) as f32 / STEPS as f32;
            let (ax, ay) = (x0 + (x1 - x0) * t0, y0 + (y1 - y0) * t0);
            let (bx, by) = (x0 + (x1 - x0) * t1, y0 + (y1 - y0) * t1);
            let lo = [ax.min(bx) - HALF, ay.min(by) - HALF, 0.5 - HALF];
            let hi = [ax.max(bx) + HALF, ay.max(by) + HALF, 0.5 + HALF];
            out.push(Piece {
                min: [
                    lo[0] * CELL - c[0],
                    lo[1] * CELL - c[1],
                    lo[2] * CELL - c[2],
                ],
                max: [
                    hi[0] * CELL - c[0],
                    hi[1] * CELL - c[1],
                    hi[2] * CELL - c[2],
                ],
                rgb: look.string,
                glow: false,
            });
        }
    }
    out
}

/// The nocked arrow with its nock at cell `nock` along x, moved `slide` cells toward the belly (-x).
fn arrow_at(look: &crate::bow::BowLook, head: [u8; 3], nock: f32, slide: f32) -> Vec<Piece> {
    let (_, c) = bow_raw(look);
    let rows = ARROW.len() as i32;
    let mut out = Vec::new();
    for (row, line) in ARROW.iter().enumerate() {
        for (px, ch) in line.bytes().enumerate() {
            let rgb = match ch {
                // Nocked in the hand the head is one tip voxel (the full barb filled the view).
                b'M' if px == 7 && row == 0 => head,
                b'M' if px == 7 => [0xB2, 0x7E, 0x4A],
                b'M' => continue,
                b'H' => [0xB2, 0x7E, 0x4A],
                b'W' => [0xD8, 0x5E, 0x50],
                _ => continue,
            };
            let x = nock as i32 - (rows - 1) + row as i32;
            let y = 8 + 7 - px as i32;
            let mut p = shifted(
                vox_piece(&Vox {
                    at: [x, y, 0],
                    rgb,
                    glow: false,
                }),
                c,
            );
            p.min[0] -= slide * CELL;
            p.max[0] -= slide * CELL;
            // Thinner than a whole voxel across the shaft (the fletching a little less so): close to the eye in first
            // person whole voxels read as a big block.
            let keep = if ch == b'W' { 0.6 } else { 0.45 };
            for i in [1, 2] {
                let mid = (p.min[i] + p.max[i]) * 0.5;
                let half = (p.max[i] - p.min[i]) * 0.5 * keep;
                p.min[i] = mid - half;
                p.max[i] = mid + half;
            }
            out.push(p);
        }
    }
    out
}

/// The nocked arrow's axis in the bow model's frame (where `bow_string` puts it): its tail at the nock and its tip,
/// so the app can place the flying arrow exactly where the nocked one was.
pub fn bow_nock_axis(look: &crate::bow::BowLook, pull: f32, full: f32) -> ([f32; 3], [f32; 3]) {
    let (_, c) = bow_raw(look);
    let nock = 13.0 + 5.0 * pull.clamp(-0.5, 1.0) + 3.0 * full.clamp(0.0, 1.0);
    let rows = ARROW.len() as f32;
    let at = |x: f32| {
        [
            x * CELL - c[0],
            (8.0 + 0.5) * CELL - c[1],
            0.5 * CELL - c[2],
        ]
    };
    (at(nock.round() + 1.0), at(nock.round() - (rows - 1.0)))
}

const BOW: &[&str] = &[
    "...........MMK..",
    ".........MMMMK..",
    "........MMM..K..",
    ".......MMM...K..",
    ".......MM....K..",
    "......MM.....K..",
    "......MM.....K..",
    "......HH.....K..",
    "......HH.....K..",
    "......MM.....K..",
    "......MM.....K..",
    ".......MM....K..",
    ".......MMM...K..",
    "........MMM..K..",
    ".........MMMMK..",
    "...........MMK..",
];

/// An arrow: a pointed head, a wooden shaft and a tail of feathers (wool tufts), in the bow's colours.
pub fn arrow(head: [u8; 3]) -> Vec<Piece> {
    let sw = Swatch {
        deep: [head[0] / 2, head[1] / 2, head[2] / 2],
        base: head,
        light: head,
        shine: [
            head[0].saturating_add(40),
            head[1].saturating_add(40),
            head[2].saturating_add(40),
        ],
        dark: [0x4E, 0x34, 0x3E],
        handle: [0xB2, 0x7E, 0x4A],
        handle_dark: [0x8A, 0x62, 0x3A],
        // Red fletching, as the arrow in flight has it, so it can be followed against the sky.
        wrap: [0xD8, 0x5E, 0x50],
        wrap_dark: [0xB0, 0x48, 0x40],
        ..*swatch(1)
    };
    extrude(ARROW, &sw)
}

const ARROW: &[&str] = &[
    ".......M........",
    "......MMM.......",
    "......MMM.......",
    ".......H........",
    ".......H........",
    ".......H........",
    ".......H........",
    ".......H........",
    ".......H........",
    ".......H........",
    ".......H........",
    "......WHW.......",
    "......WHW.......",
    ".....WW.WW......",
    ".....W...W......",
];

/// A sickle in iron: a crescent blade on a wrapped handle.
pub fn sickle() -> Vec<Piece> {
    extrude(SICKLE, swatch(3))
}

/// A crafting hammer in iron: a square head with trim bands.
pub fn hammer() -> Vec<Piece> {
    extrude(HAMMER, swatch(3))
}

/// A piece of armour as an icon and drop: 0 helmet, 1 chestplate, 2 leggings, 3 boots, in a tier's metal. Each has a
/// clear front-on silhouette; the alloys add a glow inlay where wood, stone and iron show light metal.
pub fn armour(piece: usize, tier: u8) -> Vec<Piece> {
    let t = tier.clamp(1, 8);
    extrude(ARMOUR[piece.min(3)], swatch(t))
}

const ARMOUR: [&[&str]; 4] = [
    // Helmet: a dome with a crest inlay and a band, then a T-shaped visor: eye slits either side of a nose guard
    // that runs down to an open mouth.
    &[
        "................",
        ".....SSSSSS.....",
        "...SMMMLLMMMS...",
        "..SMMMMGGMMMMS..",
        "..MMMMMMMMMMMM..",
        ".SMMMMMMMMMMMMS.",
        ".AAAAAAAAAAAAAA.",
        ".MMM...MM...MMM.",
        ".MMMM..MM..MMMM.",
        ".MMMMM.MM.MMMMM.",
        ".MMM...MM...MMM.",
        ".RMM...MM...MMR.",
        "..MM........MM..",
        "................",
        "................",
        "................",
    ],
    // Chestplate: broad shoulder plates over a narrower body, a shallow neck, a glowing heart plate and a belt.
    &[
        "................",
        "................",
        ".SSSS......SSSS.",
        ".MMMMSS..SSMMMM.",
        ".MMMMMMSSMMMMMM.",
        ".RMMMMMMMMMMMMR.",
        "...MMMMLLMMMM...",
        "...MMMLGGLMMM...",
        "...MMMMLLMMMM...",
        "...MMMMMMMMMM...",
        "...AAAAAAAAAA...",
        "...MMMMMMMMMM...",
        "....MMMMMMMM....",
        "................",
        "................",
        "................",
    ],
    // Leggings: a waistband over two long greaves with knee inlays and light cuffs.
    &[
        "................",
        "...AAAAAAAAAA...",
        "...MMMMLLMMMM...",
        "...MMMMKKMMMM...",
        "...MMMM..MMMM...",
        "...RMMM..MMMR...",
        "...MMMM..MMMM...",
        "...MGMM..MMGM...",
        "...MMMM..MMMM...",
        "...MMMM..MMMM...",
        "...MMMM..MMMM...",
        "...LLLL..LLLL...",
        "...MMMM..MMMM...",
        "................",
        "................",
        "................",
    ],
    // Boots: a pair in profile, toes forward, gold cuffs, a glowing ankle stud and dark soles.
    &[
        "................",
        "................",
        "................",
        "...SSSS.....SSSS",
        "...AAAA.....AAAA",
        "...MMMM.....MMMM",
        "...MGMM.....MGMM",
        "...RMMM.....RMMM",
        "..MMMMM....MMMMM",
        "MMMMMMM..MMMMMMM",
        "MMMMMMM..MMMMMMM",
        "KKKKKKK..KKKKKKK",
        "................",
        "................",
        "................",
        "................",
    ],
];

/// The leather swatch: saddle-brown hide with a blue-purple dark, dark straps, cream fur trim and a brass buckle.
/// Not a tier of the metal chain, so it is its own constant (leather is tier 1 as armour, `leather_armour`).
pub const LEATHER: Swatch = Swatch {
    deep: [0x5A, 0x34, 0x36],
    base: [0x96, 0x58, 0x3A],
    light: [0xB0, 0x70, 0x48],
    shine: [0xCC, 0x92, 0x62],
    dark: [0x4A, 0x30, 0x40],
    glow: None,
    trim: [0x62, 0x3C, 0x34],
    trim_light: [0x7C, 0x52, 0x40],
    handle: [0xE0, 0xD2, 0xB4],
    handle_dark: [0xB8, 0xA8, 0x8A],
    wrap: [0xEC, 0xE0, 0xC4],
    wrap_dark: [0xC8, 0xB8, 0x98],
    gem: Some([0xD8, 0xA8, 0x4A]),
};

/// A piece of leather armour as an icon and drop: 0 helmet, 1 chestplate, 2 leggings, 3 boots. A fur-brim cap with ear
/// flaps, a laced tunic with a brass buckle, strapped trousers and fur-cuff boots.
pub fn leather_armour(piece: usize) -> Vec<Piece> {
    extrude(LEATHER_ARMOUR[piece.min(3)], &LEATHER)
}

const LEATHER_ARMOUR: [&[&str]; 4] = [
    &[
        "................",
        ".....SSSSSS.....",
        "...SMMMLLMMMS...",
        "..SMMMMLLMMMMS..",
        "..MMMMMMMMMMMM..",
        ".SMMMMMMMMMMMMS.",
        ".WWWWWWWWWWWWWW.",
        ".WWWW......WWWW.",
        ".MMMM......MMMM.",
        ".MMMM......MMMM.",
        ".MMMM......MMMM.",
        "..AA........AA..",
        "..AA........AA..",
        "..KK........KK..",
        "................",
        "................",
    ],
    &[
        "................",
        "................",
        ".SSSS..WW..SSSS.",
        ".MMMMSWWWWSMMMM.",
        ".MMMMMMWWMMMMMM.",
        ".WMMMMMLLMMMMMW.",
        "...MMMMALMMMM...",
        "...MMMMLAMMMM...",
        "...MMMMALMMMM...",
        "...MMMMLAMMMM...",
        "...KKKKKKKKKK...",
        "...AAAEEAAAA....",
        "...MMMMMMMMMM...",
        "....MMMMMMMM....",
        "................",
        "................",
    ],
    &[
        "................",
        "...KKKKKKKKKK...",
        "...AMMMLLMMMA...",
        "...MMMMKKMMMM...",
        "...MMMM..MMMM...",
        "...MLMM..MMLM...",
        "...MMMM..MMMM...",
        "...AAAA..AAAA...",
        "...MMMM..MMMM...",
        "...MMMM..MMMM...",
        "...MMMM..MMMM...",
        "...WWWW..WWWW...",
        "...MMMM..MMMM...",
        "................",
        "................",
        "................",
    ],
    &[
        "................",
        "................",
        "................",
        "...WWWW.....WWWW",
        "...WWWW.....WWWW",
        "...MMMM.....MMMM",
        "...MLMM.....MLMM",
        "...AAAA.....AAAA",
        "..MMMMM....MMMMM",
        "MMMMMMM..MMMMMMM",
        "MMMMMMM..MMMMMMM",
        "KKKKKKK..KKKKKKK",
        "................",
        "................",
        "................",
        "................",
    ],
];

/// A spear of a tier, 1 to 8: a leaf-shaped head on a long wrapped shaft, a half longer than a sword (24 voxels to the
/// sword's 16).
pub fn spear(tier: u8) -> Vec<Piece> {
    extrude(SPEAR, swatch(tier.clamp(1, 8)))
}

const SPEAR: &[&str; 24] = &[
    ".......SS.......",
    "......SMMS......",
    "......MMMM......",
    ".....SMLMMS.....",
    ".....MMLMMM.....",
    ".....MMLMMM.....",
    "......MMMM......",
    "......MMMM......",
    ".....AAAAAA.....",
    ".......HH.......",
    ".......WW.......",
    ".......HH.......",
    ".......WW.......",
    ".......HH.......",
    ".......WW.......",
    ".......HH.......",
    ".......WW.......",
    ".......HH.......",
    ".......WW.......",
    ".......HH.......",
    ".......WW.......",
    ".......HH.......",
    "......AAAA......",
    "................",
];

const SICKLE: &[&str] = &[
    ".....SSSS.......",
    "...SMMMMMS......",
    "..SMM...MMS.....",
    "..SM.....MS.....",
    "..SM............",
    "...SM...........",
    "....SMM.........",
    ".....AAHH.......",
    ".......HH.......",
    ".......WW.......",
    ".......HH.......",
    ".......WW.......",
    ".......HH.......",
    ".......WW.......",
    "......AAAA......",
    "................",
];

const HAMMER: &[&str] = &[
    "................",
    "...SSSSSSSSSS...",
    "...MMAMMMMAMM...",
    "...MMAMMMMAMM...",
    "...MMAMMMMAMM...",
    "...KKKKKKKKKK...",
    "......AHHA......",
    ".......HH.......",
    ".......WW.......",
    ".......HH.......",
    ".......WW.......",
    ".......HH.......",
    ".......WW.......",
    ".......HH.......",
    "......AAAA......",
    "................",
];

/// Pick patterns by tier, upright, row 0 at the top.
const PICK: [&[&str; 16]; 8] = [
    &[
        "................",
        "....MMMMMMMM....",
        "..MMMMMMMMMMMM..",
        ".MMMM.WWWW.MMMM.",
        "S......HH......S",
        "S......HH......S",
        "S......HH......S",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        "................",
    ],
    &[
        "................",
        "...MMMMMMMMM....",
        ".MMMMMMMMMMMMM..",
        "MMMM.WWWW.MMMMM.",
        "S......HH......S",
        "S......HH......S",
        ".......HH.....MM",
        ".......HH......M",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        "................",
    ],
    &[
        "................",
        "...MMMMMMMMMM...",
        ".MMMMMMRRMMMMMM.",
        "MMMM..AAAA..MMMM",
        "S......HH......S",
        "S......HH......S",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        "......AAAA......",
        "................",
    ],
    &[
        "......AAAA......",
        "..MMMAGGGGAMMM..",
        ".MMMMAGGGGAMMMM.",
        "MMM...AAAA...MMM",
        "S......HH......S",
        "S......HH......S",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......WW.......",
        ".......WW.......",
        ".......WW.......",
        ".......WW.......",
        "......AAAA......",
        ".......AA.......",
        "................",
    ],
    &[
        ".......MM.......",
        "......MMMM......",
        "..MMMMMMMMMMMM..",
        ".MGGGGMAAMGGGGM.",
        "MMMM..AAAA..MMMM",
        "S......HH......S",
        "S......WW......S",
        ".......WW.......",
        ".......HH.......",
        ".......WW.......",
        ".......WW.......",
        ".......HH.......",
        ".......WW.......",
        ".......WW.......",
        "......AEEA......",
        ".......AA.......",
    ],
    &[
        "................",
        "..KKKKKKKKKKKK..",
        ".KGGGGGAAGGGGGK.",
        "KKKKKKAEEAKKKKKK",
        "KK....AAAA....KK",
        "K......HH......K",
        ".......HH.......",
        ".......WW.......",
        ".......HH.......",
        ".......WW.......",
        ".......HH.......",
        ".......WW.......",
        ".......HH.......",
        "......AGGA......",
        ".......GG.......",
        "................",
    ],
    &[
        "................",
        "...MMMMMMMMMM...",
        ".MMMGGMAAMGGMMM.",
        "MMMMMMAEEAMMMMMM",
        "MM.MM.AAAA.MM.MM",
        "S......HH......S",
        "S......WW......S",
        ".......WW.......",
        ".......HH.......",
        ".......WW.......",
        ".......WW.......",
        ".......HH.......",
        ".......WW.......",
        "......AWWA......",
        ".......EE.......",
        "................",
    ],
    &[
        "S..............S",
        "MM............MM",
        ".MLMMM.AA.MMMLM.",
        "..MGGMAEEAMGGM..",
        "...MMMAAAAMMM...",
        ".......HH.......",
        "......WHH.......",
        ".......HHW......",
        ".......HH.......",
        "......WHH.......",
        ".......HHW......",
        ".......HH.......",
        "......WHH.......",
        ".......HHW......",
        "......AEEA......",
        ".......AA.......",
    ],
];

/// Sword patterns by tier, upright, row 0 at the top.
const SWORD: [&[&str; 16]; 8] = [
    &[
        ".......MM.......",
        "......MMMM......",
        "......MMMM......",
        "......MMMM......",
        "......MMMM......",
        "......MMMM......",
        "......MMMM......",
        "......MMMM......",
        "......MMMM......",
        "......MMMM......",
        "....HHHHHHHH....",
        ".......WW.......",
        ".......WW.......",
        ".......WW.......",
        "......HHHH......",
        "................",
    ],
    &[
        ".......MM.......",
        "......MMMM......",
        ".......MMM......",
        "......MMMM......",
        "......MMMM......",
        "......MMM.......",
        "......MMMM......",
        "......MMMM......",
        ".......MMM......",
        "......MMMM......",
        "....WWWWWWWW....",
        ".......HH.......",
        ".......WW.......",
        ".......HH.......",
        "......MMMM......",
        "................",
    ],
    &[
        ".......MM.......",
        "......MMMM......",
        "......MKKM......",
        "......MKKM......",
        "......MKKM......",
        "......MKKM......",
        "......MKKM......",
        "......MKKM......",
        "......MMMM......",
        "......MMMM......",
        "...AAAARRAAAA...",
        "....A..WW..A....",
        ".......WW.......",
        ".......WW.......",
        "......AAAA......",
        "................",
    ],
    &[
        ".......MM.......",
        "......MMMM......",
        ".....MMMMMM.....",
        ".....MMMMMM.....",
        ".....MMGGMM.....",
        ".....MMMMMM.....",
        ".....MMGGMM.....",
        ".....MMMMMM.....",
        "......MMMM......",
        "..A..AAAAAA..A..",
        "..AAAAGGGGAAAA..",
        "......AAAA......",
        ".......WW.......",
        ".......WW.......",
        "......AAAA......",
        ".......AA.......",
    ],
    &[
        ".......MM.......",
        "......MMMM......",
        "......MGGM......",
        "......MMMM......",
        "......MGGM......",
        "......MMMM......",
        "......MGGM......",
        "......MMMM......",
        "......MGGM......",
        "A.....MMMM.....A",
        ".AA..AAAAAA..AA.",
        "...AAAAEEAAAA...",
        ".......WW.......",
        ".......WW.......",
        "......AAAA......",
        ".......EE.......",
    ],
    &[
        ".......KK.......",
        "......KSSK......",
        "......KGLK......",
        "......KLGK......",
        "......KGGK......",
        "......KLLK......",
        "......KGLK......",
        "......KLGK......",
        "......KGGK......",
        "......KLLK......",
        "..K.KKAEEAKK.K..",
        "...KK..WW..KK...",
        ".......HH.......",
        ".......WW.......",
        "......AGGA......",
        ".......GG.......",
    ],
    &[
        ".......MM.......",
        "......MGMM......",
        "......MMGM......",
        ".....MMGMMM.....",
        "......MGMM......",
        "......MMGM......",
        ".....MMGMMM.....",
        "......MGMM......",
        "......MMGM......",
        "......MMMM......",
        "..AAAAAEEAAAAA..",
        "..A.A..WW..A.A..",
        "..A....WW....A..",
        ".......WW.......",
        "......AEEA......",
        "................",
    ],
    &[
        ".......SS.......",
        "......SMMS......",
        "......MGMM......",
        ".....MMGLMM.....",
        ".....LMGMML.....",
        ".....MLGLMM.....",
        ".....MMGMLM.....",
        "......LGMM......",
        "......MGMM......",
        "..A....MM....A..",
        "..AA.AAAAAA.AA..",
        "....AAAEEAAA....",
        ".......WW.......",
        "......W.WW......",
        "......AEEA......",
        ".......AA.......",
    ],
];

/// Axe patterns by tier, upright, row 0 at the top.
const AXE: [&[&str; 16]; 8] = [
    &[
        "..SS...HH.......",
        ".SMMM..HH.......",
        ".SMMMMMHH.......",
        "SMMMMMWHHW......",
        "SMMMMMWHHW......",
        "SMMMMMWHHW......",
        "SMMMMMWHHW......",
        ".SMMMMMHH.......",
        ".SMMM..HH.......",
        "..SS...HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
    ],
    &[
        "..SSS..HH.......",
        ".SMMMM.HH.......",
        "..SMMMMHH.......",
        "SMMMMMWHHW......",
        ".SMMMMWHHW......",
        "SMMMMMWHHW......",
        "SMMMMMWHHW......",
        ".SMMMMMHH.......",
        ".SMMMM.HH.......",
        "..SS...HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
    ],
    &[
        ".SSS...HH.......",
        "SMMMM..HH.......",
        "SMMMMMAHHAA.....",
        "SMMMMRAHHAMM....",
        "SMMMMMAHHAMMM...",
        "SMMMMMAHHAMMM...",
        "SMMMMRAHHAMM....",
        "SMMMMMAHHAA.....",
        "SMMMM..HH.......",
        ".SSS...HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        "......AAAA......",
    ],
    &[
        "..SSS...HH......",
        "SMMMMM.HH.......",
        "SMMGMMMHH.......",
        "SMMGMMMHHAW.....",
        "SMMGMMWHHW......",
        "SMMGMMWHHW......",
        "SMMGMMMHHAW.....",
        "SMMGMMMHH.......",
        "SMMMMM.HH.......",
        "..SSS...HH......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        "......AAAA......",
    ],
    &[
        "SS.....HH.......",
        "SMS.SSSHH.......",
        "SMMMMMMHH.......",
        "SMMGMMAHHAA.....",
        "SMMMMMWHHW......",
        "SMMMMMWHHW......",
        "SMMGMMAHHAA.....",
        "SMMMMMMHH.......",
        "SMS.SSSHH.......",
        "SS.....HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        "......AAAA......",
    ],
    &[
        "......SSHH......",
        ".....SGMSHH.....",
        "....SGMMMHH.....",
        "...SMGMMMHH.....",
        "..SMMGMMWHHW....",
        "..SMMGMMWHHW....",
        "...SMGMMMHH.....",
        "....SGMMMHH.....",
        ".....SGMSHH.....",
        "......SSHH......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        "......AAAA......",
    ],
    &[
        "....S.SHH.......",
        "...SMSMHH.......",
        "..SMMGMHH.......",
        ".SMMGMWHHW......",
        "SMMMGMWHHW......",
        "SMMMGMWHHW......",
        ".SMMGMWHHW......",
        "..SMMGMHH.......",
        "...SMSMHH.......",
        "....S.SHH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        "......AAAA......",
    ],
    &[
        "...SS...HH......",
        "..SMMSS.HH......",
        ".SMMGMMSHH......",
        "SMMGGMMMHHAA....",
        "SMGGMMMEHEWA....",
        "SMGGMMMEHEWA....",
        "SMMGGMMMHHAA....",
        ".SMMGMMSHH......",
        "..SMMSS.HH......",
        "...SS...HH......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        "......EEEE......",
    ],
];

/// Shovel patterns by tier, upright, row 0 at the top.
const SHOVEL: [&[&str; 16]; 8] = [
    &[
        ".......SS.......",
        "......SMMS......",
        ".....SMMMMS.....",
        ".....MMMMMM.....",
        ".....MMMMMM.....",
        ".....MMMMMM.....",
        ".....MMMMMM.....",
        "......MMMM......",
        "......WHHW......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".....HHHHHH.....",
        ".....HH..HH.....",
        "................",
    ],
    &[
        "......SSS.......",
        ".....SMMMS......",
        ".....SMMMMS.....",
        "....MMMMMMM.....",
        ".....MMMMMM.....",
        ".....MMMMMMM....",
        ".....MMMMMM.....",
        "......MMMM......",
        "......WHHW......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".....HHHHHH.....",
        ".....HH..HH.....",
        "................",
    ],
    &[
        ".......SS.......",
        "......SMMS......",
        ".....SMMMMS.....",
        ".....MMMMMM.....",
        ".....MMRRMM.....",
        ".....MMMMMM.....",
        ".....MMMMMM.....",
        "......MMMM......",
        "......AAAA......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".....AHHHHA.....",
        ".....AA..AA.....",
        "................",
    ],
    &[
        ".......SS.......",
        "......SMMS......",
        ".....SMGGMS.....",
        ".....MMGGMM.....",
        ".....MMGGMM.....",
        ".....MMGGMM.....",
        ".....MMMMMM.....",
        "......MMMM......",
        "......AAAA......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".....AHHHHA.....",
        ".....AA..AA.....",
        "................",
    ],
    &[
        "......S..S......",
        ".....SMSSMS.....",
        ".....SMMMMS.....",
        ".....MMAAMM.....",
        ".....MMGGMM.....",
        ".....MMMMMM.....",
        ".....SMMMMS.....",
        "......SMMS......",
        "......AAAA......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".....AHHHHA.....",
        ".....AA..AA.....",
        "................",
    ],
    &[
        ".......SS.......",
        "......SGGS......",
        ".....SMGGMS.....",
        ".....MMGGMM.....",
        ".....MMGGMM.....",
        ".....MMGGMM.....",
        ".....MMGGMM.....",
        "......MGGM......",
        "......AAAA......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".....AHHHHA.....",
        ".....AA..AA.....",
        "................",
    ],
    &[
        "......S..S......",
        ".....SS..SS.....",
        ".....SMMMMS.....",
        ".....MMMMMM.....",
        ".....MMMMMM.....",
        ".....SMMMMS.....",
        "......SMMS......",
        ".......MM.......",
        "......AAAA......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".....AHHHHA.....",
        ".....AA..AA.....",
        "................",
    ],
    &[
        ".......SS.......",
        "......SMMS......",
        ".....SMMMMS.....",
        ".....MMEEMM.....",
        ".....MGEEGM.....",
        ".....MMEEMM.....",
        ".....MMGGMM.....",
        "......MGGM......",
        "......EEEE......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".....AHHHHA.....",
        ".....AA..AA.....",
        "................",
    ],
];

/// Hoe patterns by tier, upright, row 0 at the top. Wood, stone and iron (indices 0 to 2) are plain; index 3 is the
/// iron head of the alloys (tiers 4 to 8) with a glowing `G` edge on its blade.
const HOE: [&[&str; 16]; 8] = [
    &[
        "................",
        "................",
        "..SSSSSSS.......",
        ".SMMMMMMMS......",
        "SMMMMMMMMS......",
        ".SMMS..HH.......",
        "..SS...HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
    ],
    &[
        "................",
        "................",
        "..SSSSSSS.......",
        ".SRRRRRRRS......",
        "SMMMMMMMMS......",
        ".SMMS..HH.......",
        "..SS...HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
    ],
    &[
        "................",
        "................",
        "..SSSSSSS.......",
        ".SMMRMMMMS......",
        "SMMMMMMMWS......",
        ".SMMS..HH.......",
        "..SS...HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
    ],
    &[
        "................",
        "................",
        "..AAAAAAAAS.....",
        ".AMMMMGGMMAS....",
        "AMMMMGGGGMMAS...",
        "SMMMMGGHHMS.....",
        ".SAMM..HHS......",
        "..SS...HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
    ],
    &[
        "................",
        "..SS............",
        ".SGMS...........",
        "SGMMMMMMMMS.....",
        "SMMMMMMMMMS.....",
        ".SMMMMMMHHS.....",
        "..SGGMM.HH......",
        "..SS..HH........",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
    ],
    &[
        "................",
        "................",
        "..KKKKKKKKKS....",
        ".KGGGGGMMKKS....",
        "KGGMMMMMMHHKS...",
        "SKMMMMMMHHKS....",
        ".SKKKGG.HHS.....",
        "..SS...HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
    ],
    &[
        "................",
        "..SSSSSSS.......",
        ".SMMGMMMMMS.....",
        "SMGMMMMMGMMS....",
        "SMMMMMMMMHHS....",
        ".SGMMMMMHHS.....",
        "..SSSGGHH.......",
        "........HH......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
    ],
    &[
        "................",
        ".LL.............",
        "LLMMS...........",
        "LMGGMMMMS.......",
        "SMGMMMMHHS......",
        ".SMMGGMHHL......",
        "..LLLSSHH.......",
        ".....LHH........",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
        ".......HH.......",
    ],
];

// ---------------------------------------------------------------------------------------------------------------
// Materials: shapes on the same grid.

/// A small hash for rough edges and flecks, the same on every machine.
fn hash(x: i32, y: i32, z: i32, seed: u32) -> f32 {
    let mut n = (x as u32).wrapping_mul(374_761_393)
        ^ (y as u32).wrapping_mul(668_265_263)
        ^ (z as u32).wrapping_mul(1_442_695_041)
        ^ seed.wrapping_mul(974_711);
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    ((n ^ (n >> 16)) & 0xFFFF) as f32 / 65535.0
}

/// A cast ingot: a stepped bar, a bright top with a shine on its near edges, a deep foot. An alloy has a glowing
/// seam along its top.
pub fn ingot(sw: &Swatch) -> Vec<Piece> {
    let mut v = Vec::new();
    for (y, (len, wid)) in [(12, 6), (11, 5), (10, 4)].into_iter().enumerate() {
        let y = y as i32;
        for x in 0..len {
            for z in 0..wid {
                let top = y == 2;
                let mut rgb = if top { sw.light } else { sw.base };
                let mut glow = false;
                if top && (x == 0 || z == 0) {
                    rgb = sw.shine;
                }
                if y == 0 && (z == wid - 1 || x == len - 1) {
                    rgb = sw.deep;
                }
                if let Some(g) = sw.glow {
                    if top && (2..=len - 3).contains(&x) && (z == 1 || z == 2) {
                        rgb = g;
                        glow = true;
                    }
                }
                // Each step is centred: a step one shorter starts half a voxel in, rounded to the grid.
                let at = [x + (12 - len) / 2, y, z + (6 - wid) / 2];
                v.push(Vox { at, rgb, glow });
            }
        }
    }
    finish(v)
}

/// The Hearth Mark, the village coin: a thick gold disc with a raised rim and a small cairn (three stacked stones)
/// struck in the middle.
pub fn coin() -> Vec<Piece> {
    let sw = &GOLD;
    let mut v = Vec::new();
    let r = 5.6f32;
    for x in 0..12 {
        for z in 0..12 {
            let (dx, dz) = (x as f32 - 5.5, z as f32 - 5.5);
            let d = (dx * dx + dz * dz).sqrt();
            if d > r {
                continue;
            }
            let rim = d > r - 1.2;
            v.push(Vox {
                at: [x, 0, z],
                rgb: if dx + dz > 2.0 { sw.deep } else { sw.base },
                glow: false,
            });
            let top = if rim { sw.light } else { sw.base };
            v.push(Vox {
                at: [x, 1, z],
                rgb: if rim && dx + dz < -3.0 { sw.shine } else { top },
                glow: false,
            });
            if rim {
                v.push(Vox {
                    at: [x, 2, z],
                    rgb: if dx + dz < 0.0 { sw.shine } else { sw.light },
                    glow: false,
                });
            }
        }
    }
    // The cairn: a wide stone, a middle one, a small top one, raised on the face.
    for (row, (x0, x1)) in [(3, (4, 7)), (5, (4, 6)), (7, (5, 6))] {
        for x in x0..=x1 {
            v.push(Vox {
                at: [x, 2, row],
                rgb: sw.shine,
                glow: false,
            });
            v.push(Vox {
                at: [x, 2, row + 1],
                rgb: sw.light,
                glow: false,
            });
        }
    }
    finish(v)
}

/// Bars: three small bars, two side by side and one across them.
pub fn bars(sw: &Swatch) -> Vec<Piece> {
    let mut v = Vec::new();
    let mut bar = |ox: i32, oy: i32, oz: i32, along_x: bool| {
        for (y, (len, wid)) in [(9, 3), (8, 2)].into_iter().enumerate() {
            let y = y as i32;
            for a in 0..len {
                for b in 0..wid {
                    let mut rgb = if y == 1 { sw.light } else { sw.base };
                    if y == 1 && (a == 0 || b == 0) {
                        rgb = sw.shine;
                    }
                    if y == 0 && b == wid - 1 {
                        rgb = sw.deep;
                    }
                    let (aa, bb) = (a + (9 - len) / 2, b);
                    let (x, z) = if along_x { (aa, bb) } else { (bb, aa) };
                    v.push(Vox {
                        at: [ox + x, oy + y, oz + z],
                        rgb,
                        glow: false,
                    });
                }
            }
        }
    };
    bar(0, 0, 0, true);
    bar(0, 0, 5, true);
    bar(3, 2, 0, false);
    finish(v)
}

/// The angle sector of a point about the y axis, of `n`, for alternating facets.
fn sector(x: i32, z: i32, n: i32) -> i32 {
    let a = (z as f32).atan2(x as f32);
    (((a + std::f32::consts::PI) / std::f32::consts::TAU) * n as f32 + 0.5) as i32 % n
}

/// A brilliant-cut gem: a flat table, a crown, a girdle and a pavilion to a point, facets alternating light and
/// dark. Its table's centre and its point glow. `c` is deep, base, light, shine.
pub fn brilliant(c: [Rgb; 4], glow: Rgb) -> Vec<Piece> {
    let [deep, base, light, shine] = c;
    let mut v = Vec::new();
    for (y, r) in [
        (2, 2.0f32),
        (1, 3.2),
        (0, 3.6),
        (-1, 3.0),
        (-2, 2.3),
        (-3, 1.5),
        (-4, 0.7),
    ] {
        for x in -5..=5 {
            for z in -5..=5 {
                if (x * x + z * z) as f32 > r * r + 0.4 {
                    continue;
                }
                let s = sector(x, z, 8) % 2 == 1;
                let (mut rgb, mut glow_on) = match y {
                    2 => (if (x + z) % 2 == 0 { shine } else { light }, false),
                    1 => (if s { light } else { base }, false),
                    0 => (shine, false),
                    _ => (if s { base } else { deep }, false),
                };
                if y >= 1 && x.abs() == z.abs() && x != 0 {
                    rgb = shine;
                }
                if (y == 2 && x == 0 && z == 0) || y == -4 {
                    rgb = glow;
                    glow_on = true;
                }
                v.push(Vox {
                    at: [x, y, z],
                    rgb,
                    glow: glow_on,
                });
            }
        }
    }
    finish(v)
}

/// A long crystal: an eight-sided prism with pointed ends and a glowing heart. `c` is deep, base, light, shine.
pub fn crystal(c: [Rgb; 4], glow: Rgb) -> Vec<Piece> {
    let [deep, base, light, shine] = c;
    let mut v = Vec::new();
    for y in -6..=6i32 {
        let r = if y.abs() <= 3 {
            2.6
        } else {
            2.6 - (y.abs() - 3) as f32 * 0.8
        };
        if r <= 0.2 {
            continue;
        }
        for x in -3..=3i32 {
            for z in -3..=3i32 {
                if x.abs() as f32 + z.abs() as f32 * 0.9 > r * 1.3
                    || x.abs().max(z.abs()) as f32 > r
                {
                    continue;
                }
                let s = sector(x, z, 8) % 2 == 1;
                let mut rgb = if s { light } else { base };
                if y.abs() > 3 {
                    rgb = if y > 0 && s {
                        shine
                    } else if y > 0 {
                        base
                    } else {
                        deep
                    };
                }
                let heart = x == 0 && z == 0 && y.abs() <= 4;
                if heart {
                    rgb = glow;
                }
                v.push(Vox {
                    at: [x, y, z],
                    rgb,
                    glow: heart,
                });
            }
        }
    }
    finish(v)
}

/// A pouch of seed: a tied burlap sack with golden grains heaped at its open mouth and a few spilled in front.
pub fn seed_pouch() -> Vec<Piece> {
    seed_pouch_in(
        [[0x7A, 0x58, 0x2E], [0xA8, 0x82, 0x4C], [0xCC, 0xA6, 0x66]],
        [0x5A, 0x3C, 0x24],
        [[0xC8, 0x96, 0x2E], [0xF2, 0xC2, 0x4A], [0xFF, 0xE8, 0x9A]],
        true,
    )
}

/// Barley seeds: the same pouch in a cooler, greyer linen tied with a dusk-blue cord (the barley bale's twine), with
/// paler, longer husked grains heaped at the mouth, so the two seeds tell apart at a glance in the bag.
pub fn barley_seed_pouch() -> Vec<Piece> {
    seed_pouch_in(
        [[0x6A, 0x62, 0x5A], [0x94, 0x8A, 0x78], [0xBC, 0xB2, 0x98]],
        [0x4A, 0x50, 0x7A],
        [[0xB8, 0x9A, 0x4E], [0xDE, 0xC4, 0x7A], [0xF4, 0xE6, 0xB4]],
        true,
    )
}

/// Rice seeds: a pale linen pouch tied with a green cord (the paddy), with short cream grains heaped at the mouth.
pub fn rice_seed_pouch() -> Vec<Piece> {
    seed_pouch_in(
        [[0x7C, 0x78, 0x62], [0xA8, 0xA2, 0x84], [0xCC, 0xC6, 0xA6]],
        [0x4E, 0x8A, 0x4A],
        [[0xD4, 0xCC, 0xA4], [0xF0, 0xEA, 0xC8], [0xFF, 0xFC, 0xEA]],
        true,
    )
}

/// A sheaf of rice: olive-straw stalks bound at the waist with a green cord, and above the knot the panicles bow over
/// and down, each a hanging string of golden grains with a pale highlight. Rice's look (slender, bowed, dense) against
/// barley's bearded heads and wheat's upright crown.
pub fn rice_sheaf() -> Vec<Piece> {
    const STALK: [Rgb; 3] = [[0x8E, 0x8A, 0x40], [0xB0, 0xAA, 0x52], [0xCE, 0xC8, 0x78]];
    const GRAIN: [Rgb; 3] = [[0xC4, 0x92, 0x34], [0xE8, 0xBE, 0x4C], [0xFA, 0xDC, 0x88]];
    const CORD: [Rgb; 2] = [[0x3A, 0x6E, 0x3A], [0x5C, 0x9A, 0x4E]];
    let mut v = Vec::new();
    let mut put = |x: i32, y: i32, z: i32, rgb: Rgb| {
        v.push(Vox {
            at: [x, y, z],
            rgb,
            glow: false,
        })
    };
    let stalks: [(i32, i32); 9] = [
        (0, 0),
        (1, 0),
        (-1, 0),
        (0, 1),
        (0, -1),
        (1, 1),
        (-1, 1),
        (1, -1),
        (-1, -1),
    ];
    for (i, &(sx, sz)) in stalks.iter().enumerate() {
        let top = 3 + i32::from(i % 3 == 0);
        for y in -6..=top {
            let lean = if y > 0 { (y + 1) / 3 } else { 0 };
            let (x, z) = (sx + sx.signum() * lean, sz + sz.signum() * lean);
            let shade = if (sx + sz + y).rem_euclid(3) == 0 {
                2
            } else {
                usize::from(sx + sz > 0)
            };
            put(x, y, z, STALK[shade]);
        }
        // The panicle: from the tip it arcs out then hangs down, five grains long.
        let (dx, dz) = if (sx, sz) == (0, 0) { (0, 1) } else { (sx, sz) };
        let lean = (top + 1) / 3;
        let (tx, tz) = (sx + sx.signum() * lean, sz + sz.signum() * lean);
        for k in 0..5i32 {
            let out = [0, 1, 1, 2, 2][k as usize];
            let drop = [0, 0, -1, -2, -3][k as usize];
            let c = if k % 2 == 1 {
                GRAIN[2]
            } else if k == 4 {
                GRAIN[0]
            } else {
                GRAIN[1]
            };
            put(
                tx + dx.signum() * out,
                top + 1 + drop,
                tz + dz.signum() * out,
                c,
            );
        }
    }
    // The cord round the waist, two cells wide.
    for (a, b) in [
        (-2, 0),
        (2, 0),
        (0, -2),
        (0, 2),
        (-2, -1),
        (2, 1),
        (-1, -2),
        (1, 2),
    ] {
        put(a, -1, b, CORD[0]);
        put(a, 0, b, CORD[1]);
    }
    finish(v)
}

/// Corn seeds: a warm tan pouch tied with a gold cord, with plump yellow kernels heaped at the mouth.
pub fn corn_seed_pouch() -> Vec<Piece> {
    seed_pouch_in(
        [[0x80, 0x62, 0x3A], [0xB0, 0x8A, 0x52], [0xD2, 0xB0, 0x72]],
        [0xB8, 0x8A, 0x2A],
        [[0xD8, 0xA2, 0x20], [0xF8, 0xCE, 0x3A], [0xFF, 0xEC, 0x8E]],
        true,
    )
}

/// An ear of corn: a plump cob of yellow kernels in tidy rows, a husk of green leaves folded back from the tip at the
/// base, a tuft of dry silk at the top and a short stalk at the foot.
pub fn corn_cob() -> Vec<Piece> {
    const KERNEL: [Rgb; 3] = [[0xD8, 0xA2, 0x20], [0xF8, 0xCE, 0x3A], [0xFF, 0xEC, 0x8E]];
    const HUSK: [Rgb; 3] = [[0x3E, 0x78, 0x3A], [0x62, 0x9E, 0x4C], [0x98, 0xC8, 0x6C]];
    const SILK: Rgb = [0xC8, 0xAE, 0x78];
    let mut v = Vec::new();
    let mut put = |x: i32, y: i32, z: i32, rgb: Rgb| {
        v.push(Vox {
            at: [x, y, z],
            rgb,
            glow: false,
        })
    };
    // The cob: a rounded cylinder, kernel rows shown by alternating light and base round it.
    for y in -4..=5i32 {
        let r2 = if y > 3 { 4 } else { 9 };
        for x in -3..=3i32 {
            for z in -3..=3i32 {
                if x * x + z * z > r2 {
                    continue;
                }
                let edge = x * x + z * z >= r2 - 3;
                let row = (x + z + y).rem_euclid(2) == 0;
                let shade = if !edge {
                    1
                } else if x + z > 0 {
                    0
                } else if row {
                    2
                } else {
                    1
                };
                // The husk wraps the lower third and peels away in leaves.
                let husked = y < -1 && edge;
                put(x, y, z, if husked { HUSK[shade] } else { KERNEL[shade] });
            }
        }
    }
    // Husk leaves folded back at the foot, and the stalk.
    for k in 0..4i32 {
        let (dx, dz) = [(1, 0), (-1, 0), (0, 1), (0, -1)][k as usize];
        for t in 0..4i32 {
            put(
                dx * (3 + t / 2),
                -2 - t,
                dz * (3 + t / 2),
                HUSK[(t % 3) as usize],
            );
        }
    }
    for y in -7..=-5i32 {
        for (x, z) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            put(x - 1, y, z - 1, HUSK[0]);
        }
    }
    // The silk at the tip.
    for (x, z) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
        put(x, 6, z, SILK);
    }
    put(0, 7, 0, SILK);
    finish(v)
}

/// Onion seeds: a grey-brown pouch tied with a green cord, with small dark seeds heaped at the mouth.
pub fn onion_seed_pouch() -> Vec<Piece> {
    seed_pouch_in(
        [[0x6C, 0x60, 0x4C], [0x9A, 0x8C, 0x70], [0xBC, 0xAE, 0x92]],
        [0x56, 0x9E, 0x3C],
        [[0x2E, 0x2A, 0x3A], [0x48, 0x42, 0x58], [0x6E, 0x66, 0x82]],
        true,
    )
}

/// An onion: a round papery gold bulb with darker ribs running down it, a pale neck, a green tuft of quills at the top
/// and a few wispy roots at the foot.
pub fn onion() -> Vec<Piece> {
    const SKIN: [Rgb; 3] = [[0xA8, 0x6A, 0x30], [0xCC, 0x8C, 0x40], [0xEC, 0xB4, 0x60]];
    const QUILL: [Rgb; 3] = [[0x3A, 0x76, 0x36], [0x56, 0x9E, 0x3C], [0x86, 0xC4, 0x4C]];
    const NECK: Rgb = [0xE4, 0xD6, 0x9C];
    const ROOT: Rgb = [0xE8, 0xE0, 0xC0];
    let mut v = Vec::new();
    let mut put = |x: i32, y: i32, z: i32, rgb: Rgb| {
        v.push(Vox {
            at: [x, y, z],
            rgb,
            glow: false,
        })
    };
    // The bulb: a sphere a little squashed, lit from the upper left, ribbed by x/z angle.
    for y in -5..=4i32 {
        for x in -5..=5i32 {
            for z in -5..=5i32 {
                let (fy, fx, fz) = (y as f32 * 1.1, x as f32, z as f32);
                if fx * fx + fy * fy + fz * fz > 27.0 {
                    continue;
                }
                let edge = fx * fx + fy * fy + fz * fz > 19.0;
                let rib = (x * 3 + z * 2).rem_euclid(4) == 0;
                let shade = if x + z + y > 3 {
                    0
                } else if (x + z < 0 && y > 0) || (edge && x + z < 0) {
                    2
                } else if rib {
                    0
                } else {
                    1
                };
                put(x, y, z, SKIN[shade]);
            }
        }
    }
    // The neck and the tuft of quills.
    for y in 5..=7i32 {
        put(0, y, 0, NECK);
    }
    for (k, (dx, dz)) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)]
        .into_iter()
        .enumerate()
    {
        for t in 0..(3 + (k as i32 % 2)) {
            put(dx, 8 + t, dz, QUILL[(t % 3) as usize]);
        }
    }
    // The roots.
    for (x, z) in [(0, 0), (1, 1), (-1, 1), (1, -1), (-1, -1)] {
        put(x, -6, z, ROOT);
    }
    put(0, -7, 0, ROOT);
    finish(v)
}

/// Wheat flour: the same burlap sack, filled and tied with red twine, with a pale cream heap at the mouth.
pub fn wheat_flour_sack() -> Vec<Piece> {
    seed_pouch_in(
        [[0x8A, 0x70, 0x4A], [0xB8, 0x9C, 0x6C], [0xD8, 0xC0, 0x8C]],
        [0x8A, 0x2E, 0x2E],
        [[0xD8, 0xC8, 0xA0], [0xF4, 0xE8, 0xC8], [0xFF, 0xFA, 0xEA]],
        false,
    )
}

/// Barley flour: a greyer sack tied with the dusk-blue cord, with a darker, greyer heap, so the two flours tell apart.
pub fn barley_flour_sack() -> Vec<Piece> {
    seed_pouch_in(
        [[0x5E, 0x5C, 0x58], [0x86, 0x82, 0x78], [0xAC, 0xA8, 0x98]],
        [0x4A, 0x50, 0x7A],
        [[0xA8, 0x9C, 0x84], [0xCC, 0xC2, 0xAA], [0xE6, 0xDE, 0xCA]],
        false,
    )
}

/// Wheat bread: a golden domed loaf with a pale crumb at the base, shaded light on top and deep below, with three
/// diagonal scoring cuts across the crown.
pub fn wheat_bread() -> Vec<Piece> {
    loaf(
        [[0x9C, 0x5A, 0x24], [0xD0, 0x86, 0x3A], [0xEE, 0xB0, 0x5C]],
        [0xF6, 0xDC, 0xA4],
    )
}

/// Barley bread: the same loaf in a darker, greyer-brown crust with a tan crumb.
pub fn barley_bread() -> Vec<Piece> {
    loaf(
        [[0x5E, 0x42, 0x2C], [0x8A, 0x66, 0x42], [0xB0, 0x8A, 0x5C]],
        [0xC8, 0xAE, 0x82],
    )
}

/// A loaf lying lengthwise: a rounded dome (crust deep, base, light) over a flat crumb-coloured cut at the front.
fn loaf(crust: [Rgb; 3], crumb: Rgb) -> Vec<Piece> {
    let mut v = Vec::new();
    for x in -6..=6i32 {
        for y in -3..=3i32 {
            for z in -4..=4i32 {
                let d =
                    (x as f32 / 6.4).powi(2) + (y as f32 / 3.6).powi(2) + (z as f32 / 4.4).powi(2);
                if d > 1.0 || (y < -2) {
                    continue;
                }
                let edge = d > 0.72;
                let mut rgb = if y >= 2 || (x < -2 && y >= 1) {
                    crust[2]
                } else if y <= -1 || x > 3 {
                    crust[0]
                } else {
                    crust[1]
                };
                // Scoring: three diagonal cuts across the top, in the deep crust colour.
                if y >= 2 && (x + z).rem_euclid(4) == 0 && z.abs() <= 2 {
                    rgb = crust[0];
                }
                // The cut end shows the crumb, ringed by crust.
                if z == 4 && !edge {
                    rgb = crumb;
                }
                v.push(Vox {
                    at: [x, y, z],
                    rgb,
                    glow: false,
                });
            }
        }
    }
    finish(v)
}

/// The seed pouch in its colours: cloth deep, base and light; the cord; the grain deep, base and light.
fn seed_pouch_in(cloth: [Rgb; 3], cord: Rgb, grain: [Rgb; 3], spill: bool) -> Vec<Piece> {
    let mut v = Vec::new();
    let mut put = |x: i32, y: i32, z: i32, rgb: Rgb, glow: bool| {
        v.push(Vox {
            at: [x, y, z],
            rgb,
            glow,
        })
    };
    // Belly: an ellipsoid, shaded light on top and left, deep below and right.
    for x in -5..=5i32 {
        for y in -5..=2i32 {
            for z in -5..=5i32 {
                let d = (x as f32 / 4.6).powi(2)
                    + (y as f32 / 3.4 + 0.45).powi(2)
                    + (z as f32 / 4.2).powi(2);
                if d > 1.0 {
                    continue;
                }
                let shade = if y > 0 || x < -2 {
                    2
                } else if y < -2 || x > 2 {
                    0
                } else {
                    1
                };
                put(x, y, z, cloth[shade], false);
            }
        }
    }
    // The neck is gathered and tied with a cord, then flares to an open mouth.
    for x in -2..=2i32 {
        for z in -2..=2i32 {
            if x.abs() + z.abs() <= 3 {
                put(x, 3, z, cord, false);
            }
        }
    }
    for x in -3..=3i32 {
        for z in -3..=3i32 {
            let r = x * x + z * z;
            if (6..=11).contains(&r) {
                put(x, 4, z, cloth[2], false);
                if r >= 8 {
                    put(x, 5, z, cloth[1], false);
                }
            }
        }
    }
    // Grain heaped in the mouth, a glint on some, with a few kernels spilled at the front.
    for x in -2..=2i32 {
        for z in -2..=2i32 {
            if x * x + z * z <= 5 {
                let h = hash(x, 0, z, 41);
                put(x, 4, z, grain[(h * 3.0) as usize % 3], false);
                if x * x + z * z <= 2 {
                    put(x, 5, z, grain[1 + (h * 2.0) as usize % 2], true);
                }
            }
        }
    }
    put(0, 6, 0, grain[2], true);
    for &(x, z) in if spill {
        &[(-1, 5), (1, 6), (3, 5), (-3, 6)][..]
    } else {
        &[][..]
    } {
        put(x, -5, z, grain[1], false);
        put(x, -4, z, grain[2], false);
    }
    finish(v)
}

/// A sheaf of wheat: a handful of golden stalks gathered and bound with a red twine at the waist, cut flat at the
/// bottom and fanning out above the knot into a crown of heavy ears. Tall and upright, so it reads as a bundle and not
/// as the single plant the crop block draws.
pub fn wheat_sheaf() -> Vec<Piece> {
    const STALK: [Rgb; 3] = [[0xB0, 0x86, 0x34], [0xD8, 0xAE, 0x4E], [0xF0, 0xD0, 0x7A]];
    const EAR: [Rgb; 3] = [[0xC8, 0x92, 0x2C], [0xEE, 0xBC, 0x44], [0xFF, 0xE4, 0x8C]];
    const TWINE: [Rgb; 2] = [[0x8A, 0x2E, 0x2E], [0xB8, 0x4A, 0x44]];
    let mut v = Vec::new();
    let mut put = |x: i32, y: i32, z: i32, rgb: Rgb| {
        v.push(Vox {
            at: [x, y, z],
            rgb,
            glow: false,
        })
    };
    // Nine stalks: one in the middle, eight round it. Each leans outward as it rises above the knot.
    let stalks: [(i32, i32); 9] = [
        (0, 0),
        (1, 0),
        (-1, 0),
        (0, 1),
        (0, -1),
        (1, 1),
        (-1, 1),
        (1, -1),
        (-1, -1),
    ];
    for (i, &(sx, sz)) in stalks.iter().enumerate() {
        for y in -6..=6i32 {
            // Below the knot the bundle is a straight cylinder; above it each stalk leans away from the middle.
            let lean = if y > 0 { (y + 1) / 3 } else { 0 };
            let x = sx + sx.signum() * lean;
            let z = sz + sz.signum() * lean;
            let shade = if (sx + sz + y).rem_euclid(3) == 0 {
                2
            } else if sx + sz > 0 {
                1
            } else {
                0
            };
            put(x, y, z, STALK[shade.min(2)]);
        }
        // The ear: four heavy cells at the stalk's tip, a touch longer on every other stalk.
        let lean = (7) / 3;
        let x = sx + sx.signum() * lean;
        let z = sz + sz.signum() * lean;
        let tall = 7 + i32::from(i % 2 == 0);
        for y in 7..=tall + 2 {
            put(x, y, z, EAR[if y % 2 == 0 { 1 } else { 0 }]);
        }
        put(x, tall + 3, z, EAR[2]);
    }
    // The twine: a band two cells tall wrapped round the waist, with a knot sticking out at the front.
    for y in -1..=0i32 {
        for x in -2..=2i32 {
            for z in -2..=2i32 {
                if x.abs().max(z.abs()) == 2 && x.abs() + z.abs() <= 3 {
                    put(x, y, z, TWINE[(y + 1) as usize]);
                }
            }
        }
    }
    put(0, 0, 3, TWINE[1]);
    put(1, -1, 3, TWINE[0]);
    put(-1, -1, 3, TWINE[0]);
    finish(v)
}

/// A sheaf of barley: pale stalks bound at the waist with a dusk-blue twine, and above the knot the heads nod outward
/// and down, each a chequer of amber kernels with long pale awns sweeping up from it. Barley's look (nodding, bearded)
/// against the wheat sheaf's upright golden crown.
pub fn barley_sheaf() -> Vec<Piece> {
    const STALK: [Rgb; 3] = [[0xA8, 0x9A, 0x56], [0xD0, 0xBC, 0x72], [0xEA, 0xDA, 0x9A]];
    const KERNEL: [Rgb; 2] = [[0xC2, 0x7A, 0x34], [0xE8, 0xA6, 0x48]];
    const AWN: Rgb = [0xF6, 0xE6, 0xB0];
    const TWINE: [Rgb; 2] = [[0x3E, 0x44, 0x6E], [0x5C, 0x66, 0x9A]];
    let mut v = Vec::new();
    let mut put = |x: i32, y: i32, z: i32, rgb: Rgb| {
        v.push(Vox {
            at: [x, y, z],
            rgb,
            glow: false,
        })
    };
    // Eight stalks round one middle one, straight below the knot, leaning out above it.
    let stalks: [(i32, i32); 9] = [
        (0, 0),
        (1, 0),
        (-1, 0),
        (0, 1),
        (0, -1),
        (1, 1),
        (-1, 1),
        (1, -1),
        (-1, -1),
    ];
    for (i, &(sx, sz)) in stalks.iter().enumerate() {
        let top = 4 + i32::from(i % 3 == 0);
        for y in -6..=top {
            let lean = if y > 0 { (y + 1) / 3 } else { 0 };
            let x = sx + sx.signum() * lean;
            let z = sz + sz.signum() * lean;
            let shade = if (sx + sz + y).rem_euclid(3) == 0 {
                2
            } else if sx + sz > 0 {
                1
            } else {
                0
            };
            put(x, y, z, STALK[shade.min(2)]);
        }
        // The head nods outward over the stalk's tip (the middle stalk's nods forward), hanging four kernels down
        // and out, with an awn from every other kernel sweeping up and out.
        let (dx, dz) = if (sx, sz) == (0, 0) { (0, 1) } else { (sx, sz) };
        let lean = (top + 1) / 3;
        let (tx, tz) = (sx + sx.signum() * lean, sz + sz.signum() * lean);
        for k in 0..4i32 {
            let out = 1 + k / 2;
            let (x, y, z) = (tx + dx * out, top - k, tz + dz * out);
            put(x, y, z, KERNEL[(k % 2) as usize]);
            if k % 2 == 1 {
                put(x + dx, y + 1, z + dz, AWN);
                put(x + dx * 2, y + 2, z + dz * 2, AWN);
            }
        }
        put(tx + dx, top + 1, tz + dz, STALK[2]);
    }
    for y in -1..=0i32 {
        for x in -2..=2i32 {
            for z in -2..=2i32 {
                if x.abs().max(z.abs()) == 2 && x.abs() + z.abs() <= 3 {
                    put(x, y, z, TWINE[(y + 1) as usize]);
                }
            }
        }
    }
    put(0, 0, 3, TWINE[1]);
    put(1, -1, 3, TWINE[0]);
    put(-1, -1, 3, TWINE[0]);
    finish(v)
}

/// A rough lump of mineral: an ellipsoid with a ragged edge, light on top and deep below, with glints. `fleck`, if
/// given, is a colour scattered through it at `rate` (and whether it glows). `c` is deep, base, light, shine.
pub fn lump(seed: u32, c: [Rgb; 4], fleck: Option<(Rgb, bool, f32)>) -> Vec<Piece> {
    let [deep, base, light, shine] = c;
    let r = [4.2f32, 3.2, 3.6];
    let mut v = Vec::new();
    for x in -6..=6i32 {
        for y in -5..=5i32 {
            for z in -5..=5i32 {
                let d = (x as f32 / r[0]).powi(2)
                    + (y as f32 / r[1]).powi(2)
                    + (z as f32 / r[2]).powi(2);
                if d > 0.78 + 0.4 * hash(x, y, z, seed) {
                    continue;
                }
                let up = y as f32 / r[1];
                let mut rgb = if up > 0.4 {
                    light
                } else if up > -0.35 {
                    base
                } else {
                    deep
                };
                let mut glow = false;
                if hash(x, y, z, seed + 3) > 0.9 && up > -0.2 {
                    rgb = shine;
                }
                if let Some((f, g, rate)) = fleck {
                    if hash(x, y, z, seed + 5) < rate {
                        rgb = f;
                        glow = g;
                    }
                }
                v.push(Vox {
                    at: [x, y, z],
                    rgb,
                    glow,
                });
            }
        }
    }
    finish(v)
}

/// A heap of dust: stacked rings narrowing upward, its grains coloured by height, some glowing, with loose grains
/// at its foot and two sparks above. `c` runs from the foot to the top.
pub fn pile(seed: u32, c: [Rgb; 4], spark: Rgb, rate: f32) -> Vec<Piece> {
    let (r, height) = (5i32, 4i32);
    let mut v = Vec::new();
    for y in 0..height {
        let rr = r as f32 * (1.0 - y as f32 / height as f32) + 0.6;
        for x in -r - 1..=r + 1 {
            for z in -r - 1..=r + 1 {
                if ((x * x + z * z) as f32) > rr * rr - hash(x, y, z, seed) * 2.2 {
                    continue;
                }
                let g = hash(x, y, z + 99, seed) < rate;
                v.push(Vox {
                    at: [x, y, z],
                    rgb: if g { spark } else { c[y.min(3) as usize] },
                    glow: g,
                });
            }
        }
    }
    for (x, y, z) in [
        (-r - 1, 0, 2),
        (r + 1, 0, -2),
        (2, 0, r + 1),
        (-3, 0, -r - 1),
        (-1, height + 1, 1),
        (2, height, -1),
    ] {
        v.push(Vox {
            at: [x, y, z],
            rgb: spark,
            glow: true,
        });
    }
    finish(v)
}

/// A ball of radius `r` voxels, lit from the upper left: shine on the upper-left shoulder, deep underneath.
/// `c` is deep, base, light, shine.
pub fn ball(r: f32, c: [Rgb; 4]) -> Vec<Piece> {
    let [deep, base, light, shine] = c;
    let n = r.ceil() as i32;
    let mut v = Vec::new();
    for x in -n..=n {
        for y in -n..=n {
            for z in -n..=n {
                let (fx, fy, fz) = (x as f32, y as f32, z as f32);
                if fx * fx + fy * fy + fz * fz > r * r + 0.5 {
                    continue;
                }
                let lit = (-fx * 0.45 + fy * 0.8 + fz * 0.4) / r;
                let rgb = if lit > 0.75 {
                    shine
                } else if lit > 0.2 {
                    light
                } else if lit > -0.45 {
                    base
                } else {
                    deep
                };
                v.push(Vox {
                    at: [x, y, z],
                    rgb,
                    glow: false,
                });
            }
        }
    }
    finish(v)
}

/// A drop of sap: a ball at the foot drawn up to a point, amber with a bright highlight.
pub fn drop_of(c: [Rgb; 4]) -> Vec<Piece> {
    let [deep, base, light, shine] = c;
    let mut v = Vec::new();
    for y in -4..=5i32 {
        let r = if y <= 0 {
            (16.0 - (y * y) as f32).max(0.0).sqrt()
        } else {
            4.0 * (1.0 - y as f32 / 6.0)
        };
        for x in -4..=4i32 {
            for z in -4..=4i32 {
                if ((x * x + z * z) as f32) > r * r + 0.3 {
                    continue;
                }
                let rgb = if x == -1 && z >= 1 && (0..=2).contains(&y) {
                    shine
                } else if y >= 1 || x < 0 {
                    light
                } else if y < -2 {
                    deep
                } else {
                    base
                };
                v.push(Vox {
                    at: [x, y, z],
                    rgb,
                    glow: false,
                });
            }
        }
    }
    finish(v)
}

/// A short log lying along x: bark round it with a ridge pattern, cut ends showing rings.
pub fn log() -> Vec<Piece> {
    const BARK: Rgb = [0x5E, 0x42, 0x3A];
    const BARK_LIGHT: Rgb = [0x76, 0x56, 0x46];
    const RING_OUT: Rgb = [0xC4, 0x9A, 0x62];
    const RING_IN: Rgb = [0xA8, 0x7E, 0x50];
    const HEART: Rgb = [0x8A, 0x62, 0x3A];
    let mut v = Vec::new();
    for x in 0..10i32 {
        for y in -3..=3i32 {
            for z in -3..=3i32 {
                let d = (y * y + z * z) as f32;
                if d > 6.5 {
                    continue;
                }
                let end = x == 0 || x == 9;
                let rgb = if end {
                    if d < 1.0 {
                        HEART
                    } else if d <= 2.0 {
                        RING_IN
                    } else if d <= 4.0 {
                        RING_OUT
                    } else {
                        BARK
                    }
                } else if (x + (y + z).rem_euclid(3)) % 4 == 0 {
                    BARK_LIGHT
                } else {
                    BARK
                };
                v.push(Vox {
                    at: [x, y, z],
                    rgb,
                    glow: false,
                });
            }
        }
    }
    finish(v)
}

/// A stick: a thin twig with a knot and a side shoot, held like a tool.
/// The bucket, empty or holding water (`water`): a bevelled pail with a bail handle. The water shows as a gem inlay
/// across the top, so the two read apart at a glance and both keep the Iron tier's metal.
pub fn bucket(water: bool) -> Vec<Piece> {
    let sw = Swatch {
        gem: water.then_some([0x3C, 0x8C, 0xBE]),
        ..SWATCHES[1]
    };
    extrude(if water { BUCKET_WATER } else { BUCKET_EMPTY }, &sw)
}

const BUCKET_EMPTY: &[&str] = &[
    "..HHHHHHHHHHHH..",
    "..H..........H..",
    "................",
    ".KKKKKKKKKKKKKK.",
    ".LLLLLLLLLLLLLL.",
    ".MMMMMMMMMMMMMM.",
    ".MMMMMMMMMMMMMM.",
    "..MMMMMMMMMMMM..",
    "..MMMMMMMMMMMM..",
    "...MMMMMMMMMM...",
    "...MMMMMMMMMM...",
    "....KKKKKKKK....",
];

const BUCKET_WATER: &[&str] = &[
    "..HHHHHHHHHHHH..",
    "..H..........H..",
    "................",
    ".KKKKKKKKKKKKKK.",
    ".EEEEEEEEEEEEEE.",
    ".MMMMMMMMMMMMMM.",
    ".MMMMMMMMMMMMMM.",
    "..MMMMMMMMMMMM..",
    "..MMMMMMMMMMMM..",
    "...MMMMMMMMMM...",
    "...MMMMMMMMMM...",
    "....KKKKKKKK....",
];

/// A fishing rod: a wooden rod rising to the right with a cork grip and reel, and a short line with its hook hanging
/// from the tip (the cast line itself is drawn in the world).
pub fn fishing_rod() -> Vec<Piece> {
    let sw = Swatch {
        base: [0xD8, 0xD6, 0xE4],
        light: [0xEE, 0xEC, 0xF6],
        deep: [0xA8, 0xA6, 0xBC],
        handle: [0xA8, 0x7B, 0x4B],
        handle_dark: [0x8A, 0x62, 0x3A],
        wrap: [0xC9, 0x9A, 0x5E],
        wrap_dark: [0xA8, 0x7C, 0x48],
        gem: Some([0xE8, 0x5A, 0x4A]),
        ..SWATCHES[0]
    };
    extrude(ROD, &sw)
}

const ROD: &[&str] = &[
    ".............HHM",
    "............HH.M",
    "...........HH..M",
    "..........HH...M",
    ".........HH....M",
    "........HH.....M",
    ".......HH......K",
    "......HH........",
    ".....HH.........",
    "....HH..........",
    "...WW...........",
    "..WWK...........",
    ".WW.............",
    ".W..............",
];

/// A fish: body, belly and fins in the given colours; `cooked` browns it and takes the eye's shine away.
pub fn fish(body: [u8; 3], belly: [u8; 3], fin: [u8; 3], cooked: bool) -> Vec<Piece> {
    let mix = |a: [u8; 3], b: [u8; 3], k: f32| {
        [0, 1, 2].map(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * k) as u8)
    };
    let (body, belly, fin) = if cooked {
        (
            mix(body, [0xA8, 0x74, 0x42], 0.7),
            mix(belly, [0xE8, 0xCC, 0x96], 0.7),
            mix(fin, [0x80, 0x58, 0x3A], 0.7),
        )
    } else {
        (body, belly, fin)
    };
    let sw = Swatch {
        deep: [body[0] / 2 + 10, body[1] / 2 + 10, body[2] / 2 + 14],
        base: body,
        light: belly,
        shine: mix(belly, [255, 255, 255], 0.5),
        dark: fin,
        ..SWATCHES[0]
    };
    extrude(FISH, &sw)
}

const FISH: &[&str] = &[
    "................",
    "................",
    "......KKK.......",
    ".....MMMMMM.....",
    "..MMMMMMMMMM..K.",
    ".MMKMMMMMMMMMKKK",
    ".MMMMMMMMMMMMKKK",
    "..LLLLLLLLLL.KK.",
    "....LLLLLL......",
    "................",
];

/// Spring shears: two iron blades joined by a bow at the bottom, with leather-wrapped grips.
pub fn shears() -> Vec<Piece> {
    let sw = Swatch {
        wrap: [0x8A, 0x5A, 0x3E],
        wrap_dark: [0x70, 0x48, 0x34],
        ..*swatch(3)
    };
    extrude(SHEARS, &sw)
}

const SHEARS: &[&str] = &[
    "....M.....M.....",
    "....MM...MM.....",
    "....SM...MS.....",
    "....SM...MS.....",
    "....SM...MS.....",
    "....MM...MM.....",
    "....KK...KK.....",
    "....WW...WW.....",
    "....WW...WW.....",
    "....WW...WW.....",
    "....WW...WW.....",
    "....KW...WK.....",
    ".....KK.KK......",
    "......KKK.......",
];

/// Flint and steel (17 Dec 2026): a C-shaped iron striker and a blue-grey flint above its open side, with a spark
/// caught between them (the spark glows).
pub fn flint_and_steel() -> Vec<Piece> {
    let sw = Swatch {
        trim: [0x4A, 0x4E, 0x68],
        trim_light: [0x8E, 0x94, 0xB0],
        glow: Some([0xFF, 0xB4, 0x4A]),
        ..*swatch(3)
    };
    extrude(FLINT_AND_STEEL, &sw)
}

const FLINT_AND_STEEL: &[&str] = &[
    "..........AAA...",
    ".........AAAAA..",
    "........AAAAAA..",
    "........AAAAA...",
    ".........AAA....",
    ".......G........",
    "......G.G.......",
    ".MMMMMMM........",
    "MKKKKKKKM.......",
    "MK..............",
    "MK..............",
    "MKKKKKKKM.......",
    ".MMMMMMM........",
];

pub fn stick() -> Vec<Piece> {
    let sw = Swatch {
        handle: [0xA8, 0x7B, 0x4B],
        handle_dark: [0x8A, 0x62, 0x3A],
        wrap: [0x8A, 0x62, 0x3A],
        wrap_dark: [0x76, 0x52, 0x34],
        ..SWATCHES[0]
    };
    extrude(STICK, &sw)
}

const STICK: &[&str] = &[
    "........H.......",
    "........H.......",
    ".......HH.......",
    ".......HH..H....",
    ".......HH.H.....",
    ".......HHH......",
    ".......HH.......",
    ".......WW.......",
    ".......HH.......",
    ".......HH.......",
    ".......HH.......",
    "......HH........",
    "......HH........",
    "......HH........",
    "......H.........",
    "................",
];

/// A glowing ember: a rough coal lump split by hot cracks.
pub fn ember() -> Vec<Piece> {
    lump(
        11,
        [
            [0x3A, 0x2A, 0x34],
            [0x4A, 0x30, 0x34],
            [0x5E, 0x3A, 0x36],
            [0xF7, 0xB4, 0x5A],
        ],
        Some(([0xF7, 0x8A, 0x3A], true, 0.22)),
    )
}

/// A honeycomb: a gold slab whose face is a grid of deep cells, a drip of honey at its foot.
pub fn honeycomb() -> Vec<Piece> {
    const HONEY: Rgb = [0xE8, 0xB0, 0x3A];
    const HONEY_LIGHT: Rgb = [0xF7, 0xD2, 0x7A];
    const CELL_DEEP: Rgb = [0xB9, 0x7E, 0x22];
    let mut v = Vec::new();
    for x in 0..11i32 {
        for y in 0..10i32 {
            for z in 0..3i32 {
                // Cells: two voxels square, offset every other row like a comb.
                let shift = if (y / 3) % 2 == 0 { 0 } else { 2 };
                let in_cell = (x + shift) % 4 != 0 && y % 3 != 0;
                if z == 2 && in_cell {
                    continue;
                }
                let rgb = if z == 1 && in_cell {
                    CELL_DEEP
                } else if y == 9 || x == 0 {
                    HONEY_LIGHT
                } else {
                    HONEY
                };
                v.push(Vox {
                    at: [x, y, z],
                    rgb,
                    glow: false,
                });
            }
        }
    }
    for y in [-1, -2] {
        v.push(Vox {
            at: [4, y, 2],
            rgb: HONEY,
            glow: false,
        });
    }
    finish(v)
}

/// A spawn egg: an upright ellipsoid (narrower at the top) in `shell`, shaded light up-left and deep down-right, with a
/// zigzag band and a few speckles in `accent`.
pub fn spawn_egg(shell: Rgb, accent: Rgb) -> Vec<Piece> {
    // Shade toward blue-purple, never black.
    let tone = |c: Rgb, k: f32| -> Rgb {
        const SHADE: [f32; 3] = [0x48 as f32, 0x3C as f32, 0x7A as f32];
        let mut o = [0u8; 3];
        for i in 0..3 {
            o[i] = if k >= 1.0 {
                (c[i] as f32 * k).min(255.0) as u8
            } else {
                let t = (1.0 - k) * 0.9;
                (c[i] as f32 * (1.0 - t) + SHADE[i] * t) as u8
            };
        }
        o
    };
    let mut v = Vec::new();
    for x in -5..=5i32 {
        for y in -7..=7i32 {
            for z in -5..=5i32 {
                // Fuller at the bottom, narrower at the top.
                let r = 4.6 - 0.28 * (y as f32 / 7.0) * 2.6;
                let d = (x as f32 / r).powi(2) + (y as f32 / 7.0).powi(2) + (z as f32 / r).powi(2);
                if d > 1.0 {
                    continue;
                }
                let shell_edge = d > 0.62;
                // Light from up-left-front.
                let lit = -(x as f32) * 0.5 + y as f32 * 0.5 + z as f32 * 0.35;
                let k = if lit > 3.0 {
                    1.14
                } else if lit > -0.5 {
                    1.0
                } else if lit > -3.5 {
                    0.82
                } else {
                    0.66
                };
                let band = (y - 1 + if (x + z).rem_euclid(4) < 2 { 0 } else { 1 }).abs() <= 0;
                let speck = y.abs() >= 3 && hash(x, y, z, 77) > 0.84;
                let rgb = if band || speck {
                    tone(accent, k)
                } else {
                    tone(shell, k)
                };
                if shell_edge {
                    v.push(Vox {
                        at: [x, y, z],
                        rgb,
                        glow: false,
                    });
                }
            }
        }
    }
    finish(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item_look::bounds;

    #[test]
    fn every_pattern_is_sixteen_square_and_uses_known_roles() {
        for p in PICK
            .iter()
            .chain(SWORD.iter())
            .chain(AXE.iter())
            .chain(SHOVEL.iter())
            .chain(HOE.iter())
        {
            for row in p.iter() {
                assert_eq!(row.len(), 16, "{row}");
                assert!(row.bytes().all(|c| b".MKLSGEARHW".contains(&c)), "{row}");
            }
        }
        for p in ARMOUR {
            assert_eq!(p.len(), 16);
            for row in p.iter() {
                assert_eq!(row.len(), 16, "{row}");
                assert!(row.bytes().all(|c| b".MKLSGEARHW".contains(&c)), "{row}");
            }
        }
        for p in LEATHER_ARMOUR {
            assert_eq!(p.len(), 16);
            for row in p.iter() {
                assert_eq!(row.len(), 16, "{row}");
                assert!(row.bytes().all(|c| b".MKLSGEARHWE".contains(&c)), "{row}");
            }
        }
        for p in [SPEAR] {
            assert_eq!(p.len(), 24);
            for row in p.iter() {
                assert_eq!(row.len(), 16, "{row}");
                assert!(row.bytes().all(|c| b".MKLSGEARHW".contains(&c)), "{row}");
            }
        }
        for p in [SICKLE, HAMMER] {
            assert_eq!(p.len(), 16);
            assert!(p.iter().all(|r| r.len() == 16));
        }
    }

    #[test]
    fn tools_are_about_one_unit_and_glow_only_from_tier_four() {
        for t in 1..=8 {
            for m in [pickaxe(t), sword(t), axe(t), shovel(t), hoe(t)] {
                let (lo, hi) = bounds(&m);
                assert!(hi[1] - lo[1] <= 1.01 && hi[0] - lo[0] <= 1.01, "tier {t}");
            }
            let glows = pickaxe(t).iter().any(|p| p.glow)
                || sword(t).iter().any(|p| p.glow)
                || hoe(t).iter().any(|p| p.glow);
            assert_eq!(glows, t >= 4, "tier {t}");
        }
    }

    #[test]
    fn a_spear_is_visibly_longer_than_a_sword_and_as_thin() {
        for t in 1..=8 {
            let (slo, shi) = bounds(&sword(t));
            let (plo, phi) = bounds(&spear(t));
            let (sword_len, spear_len) = (shi[1] - slo[1], phi[1] - plo[1]);
            assert!(
                spear_len >= 1.4 * sword_len,
                "tier {t}: {spear_len} vs {sword_len}"
            );
            assert!(
                phi[0] - plo[0] <= shi[0] - slo[0],
                "tier {t}: a spear is no wider"
            );
        }
    }

    #[test]
    fn models_stay_under_the_drop_outline_limit() {
        // hud::model keeps a per-voxel rim up to 320 boxes; past that a drop falls back to a banded outline.
        let mut all = Vec::new();
        for t in 1..=8 {
            all.extend([pickaxe(t), sword(t), axe(t), shovel(t), hoe(t), spear(t)]);
            all.push(ingot(swatch(t)));
            all.extend((0..4).map(|p| armour(p, t)));
        }
        all.extend((0..4).map(leather_armour));
        all.push(bars(swatch(3)));
        all.push(brilliant([[0; 3]; 4], [0; 3]));
        all.push(crystal([[0; 3]; 4], [0; 3]));
        all.push(lump(3, [[0; 3]; 4], None));
        all.push(pile(5, [[0; 3]; 4], [0; 3], 0.2));
        all.extend([
            ball(3.5, [[1; 3]; 4]),
            drop_of([[1; 3]; 4]),
            log(),
            stick(),
            ember(),
            honeycomb(),
        ]);
        for m in all {
            assert!(!m.is_empty() && m.len() <= 320, "{} voxels", m.len());
        }
    }

    #[test]
    fn no_swatch_colour_is_black() {
        for s in &SWATCHES {
            for c in [
                s.deep,
                s.base,
                s.light,
                s.shine,
                s.dark,
                s.trim,
                s.handle,
                s.handle_dark,
                s.wrap,
                s.wrap_dark,
            ] {
                assert!(c.iter().map(|&v| v as u32).sum::<u32>() > 90, "{c:?}");
            }
        }
    }
}

/// An XP bottle: a round glass flask with a short neck and a cork, full of glowing liquid in `liquid` (deep, base,
/// light, shine). The glass shows as a pale rim round the liquid and a bright highlight on the upper left.
pub fn flask(liquid: [Rgb; 4]) -> Vec<Piece> {
    const GLASS: Rgb = [0xC8, 0xD6, 0xF0];
    const GLASS_SHINE: Rgb = [0xF4, 0xFA, 0xFF];
    const CORK: Rgb = [0x8A, 0x5E, 0x3A];
    const CORK_TOP: Rgb = [0xAE, 0x7E, 0x52];
    let [deep, base, light, shine] = liquid;
    let r = 4.3f32;
    let mut v = Vec::new();
    for x in -5..=5i32 {
        for y in -5..=4i32 {
            for z in -5..=5i32 {
                let (fx, fy, fz) = (x as f32, y as f32 + 0.5, z as f32);
                let d2 = fx * fx + fy * fy + fz * fz;
                if d2 > r * r {
                    continue;
                }
                let rim = d2 > (r - 1.0) * (r - 1.0);
                // The glass is clear: only its highlight streak and the empty top show; elsewhere the liquid shows
                // through, a shade darker at the edge.
                let (rgb, glow) = if rim && x <= -2 && (0..=2).contains(&y) {
                    (GLASS_SHINE, false)
                } else if rim && y >= 2 {
                    (GLASS, false)
                } else if rim {
                    (if y >= 0 { base } else { deep }, true)
                } else if y >= 2 {
                    // A sliver of air above the liquid.
                    (GLASS, false)
                } else if x <= -1 && y >= 0 {
                    (shine, true)
                } else if y >= 0 {
                    (light, true)
                } else if y >= -2 {
                    (base, true)
                } else {
                    (deep, true)
                };
                v.push(Vox {
                    at: [x, y, z],
                    rgb,
                    glow,
                });
            }
        }
    }
    // The neck: a short glass collar, then the cork.
    for y in 5..=6i32 {
        for x in -1..=1i32 {
            for z in -1..=1i32 {
                v.push(Vox {
                    at: [x, y, z],
                    rgb: if x == -1 { GLASS_SHINE } else { GLASS },
                    glow: false,
                });
            }
        }
    }
    for y in 7..=8i32 {
        for x in -1..=1i32 {
            for z in -1..=1i32 {
                v.push(Vox {
                    at: [x, y, z],
                    rgb: if y == 8 { CORK_TOP } else { CORK },
                    glow: false,
                });
            }
        }
    }
    finish(v)
}

/// The colours of a knife blade by its item key (`cooking::KNIVES`), and the glow its icon spills. Iron is the tier-3
/// metal; gold and diamond have swatches of their own.
pub fn knife_swatch(key: &str) -> (Swatch, Rgb) {
    let iron = *swatch(3);
    match key {
        "orvale:gold_knife" => (
            Swatch {
                deep: [0xA0, 0x70, 0x30],
                base: [0xE0, 0xB0, 0x44],
                light: [0xF2, 0xD0, 0x70],
                shine: [0xFF, 0xEC, 0xA8],
                dark: [0x7A, 0x58, 0x58],
                ..iron
            },
            [0xF0, 0xC4, 0x46],
        ),
        "orvale:diamond_knife" => (
            Swatch {
                deep: [0x30, 0x8C, 0xA8],
                base: [0x60, 0xD6, 0xD6],
                light: [0x9A, 0xEE, 0xEC],
                shine: [0xE0, 0xFF, 0xFA],
                dark: [0x38, 0x6C, 0xA0],
                ..iron
            },
            [0x60, 0xE0, 0xE0],
        ),
        _ => (iron, [0xC6, 0xCD, 0xD9]),
    }
}

/// A kitchen knife: a broad blade with a straight dark spine and a curved belly, a small bolster, and a wooden handle
/// angled to the lower left like the other tools.
pub fn knife(sw: &Swatch) -> Vec<Piece> {
    extrude(KNIFE, sw)
}

const KNIFE: &[&str] = &[
    "..............KK",
    ".............KMS",
    "............KMMS",
    "...........KMMMS",
    "..........KMMMMS",
    ".........KMMMMMS",
    "........KMMMMMS.",
    ".......KMMMMMS..",
    "......KMMMMMS...",
    ".....KMMMMS.....",
    "....KAMMMS......",
    "...HAAKK........",
    "..HH............",
    ".HH.............",
];

/// A carrot: a tapering orange root lying on a slant, banded with darker rings, its shoulder lit, and a short tuft of
/// broad green leaves springing from the top, so it reads as the root the carrot crop shows at its foot.
pub fn carrot() -> Vec<Piece> {
    carrot_in(
        [
            [0xC2, 0x56, 0x24],
            [0xE8, 0x7E, 0x2C],
            [0xFA, 0xA6, 0x48],
            [0xFF, 0xCE, 0x84],
        ],
        [[0x3A, 0x76, 0x36], [0x56, 0x9E, 0x3C], [0x86, 0xC4, 0x4C]],
    )
}

/// A golden carrot: the carrot's own shape in gold, its rings a deep bullion gold and its shoulder a bright shine, the tuft
/// left green so it still reads as a carrot.
pub fn golden_carrot() -> Vec<Piece> {
    carrot_in(
        [
            [0xC8, 0x94, 0x0C],
            [0xF4, 0xC4, 0x18],
            [0xFF, 0xE0, 0x40],
            [0xFF, 0xFA, 0xC4],
        ],
        [[0x3A, 0x76, 0x36], [0x56, 0x9E, 0x3C], [0x86, 0xC4, 0x4C]],
    )
}

/// The carrot's shape in `root` colours (deep, base, lit, shine) with a tuft in `leaf` colours.
fn carrot_in(root: [Rgb; 4], leaf: [Rgb; 3]) -> Vec<Piece> {
    let mut v = Vec::new();
    let mut put = |x: i32, y: i32, z: i32, rgb: Rgb| {
        v.push(Vox {
            at: [x, y, z],
            rgb,
            glow: false,
        })
    };
    // The root runs from its tip (k = 0) to the shoulder (k = 11), leaning: one cell across for every two up.
    for k in 0..12i32 {
        let (cx, cy) = (-k / 2 + 3, k - 7);
        let r: i32 = match k {
            0..=2 => 0,
            3..=7 => 1,
            _ => 2,
        };
        for dx in -r..=r {
            for dz in -r..=r {
                if r == 2 && dx.abs() == 2 && dz.abs() == 2 {
                    continue;
                }
                let ring = k % 3 == 1 && (dx.abs() == r || dz.abs() == r) && r > 0;
                let c = if k == 11 && dx == 1 && dz == -1 {
                    root[3]
                } else if ring || dz == r && r > 0 {
                    root[0]
                } else if dx < 0 || k == 11 {
                    root[2]
                } else {
                    root[1]
                };
                put(cx + dx, cy, dz, c);
            }
        }
    }
    // The tuft: five blades from the shoulder's top, fanning up and out, two cells wide near their tips.
    let top = (-11 / 2 + 3, 11 - 7 + 1);
    let blades: [(i32, i32, i32); 5] = [(0, 0, 6), (-1, 0, 5), (1, 0, 5), (0, 1, 4), (0, -1, 4)];
    for (i, &(dx, dz, len)) in blades.iter().enumerate() {
        for k in 0..len {
            let out = k / 2;
            let (x, y, z) = (top.0 + dx * out, top.1 + k, dz * out);
            let c = leaf[(k as usize + i) % 3];
            put(x, y, z, c);
            if k >= len / 2 {
                put(x + dz, y, z + dx, leaf[(k as usize + i + 1) % 3]);
            }
        }
    }
    finish(v)
}

/// A baked potato: the potato's lump in a dark, blistered brown skin, lit toward amber on top.
pub fn baked_potato() -> Vec<Piece> {
    lump(
        41,
        [
            [0x6A, 0x42, 0x32],
            [0x9A, 0x66, 0x38],
            [0xC4, 0x8E, 0x4C],
            [0xE6, 0xBE, 0x78],
        ],
        Some(([0x52, 0x36, 0x3A], false, 0.1)),
    )
}

/// A slice of carrot cake: a wedge of two orange sponge layers round a cream filling, cream cheese on top with one small
/// carrot, lying on its side so the layers show.
pub fn carrot_cake_slice() -> Vec<Piece> {
    const SPONGE: [Rgb; 3] = [[0xB4, 0x62, 0x34], [0xDC, 0x8A, 0x42], [0xEC, 0xA2, 0x58]];
    const CREAM: Rgb = [0xF6, 0xE9, 0xD2];
    let mut v = Vec::new();
    // A wedge: it is 5 deep at the back (z = -4) and narrows to the point at the front (z = 4); layers by height.
    for z in -4..=4i32 {
        let half = (4 - z) / 2;
        for x in -half..=half {
            for y in -3..=3i32 {
                let rgb = match y {
                    -3 => SPONGE[0],
                    -2 | 1 => SPONGE[1],
                    -1 => CREAM,
                    0 => SPONGE[2],
                    2 => CREAM,
                    _ => [0xFF, 0xF6, 0xE6],
                };
                v.push(Vox {
                    at: [x, y, z],
                    rgb,
                    glow: false,
                });
            }
        }
    }
    // The carrot: a small orange root with a green tip on the top, toward the wide end.
    for (at, rgb) in [
        ([0, 4, -2], [0xF2, 0x8C, 0x2E]),
        ([0, 4, -1], [0xD2, 0x6C, 0x28]),
        ([0, 5, -2], [0x6E, 0xB2, 0x4A]),
    ] {
        v.push(Vox {
            at,
            rgb,
            glow: false,
        });
    }
    finish(v)
}

/// A slice of cherry pie: a wedge with a crust floor and rim round dark cherry filling, a strip of lattice and a cherry on top.
pub fn cherry_pie_slice() -> Vec<Piece> {
    const CRUST: [Rgb; 3] = [[0xA8, 0x6A, 0x3C], [0xD2, 0x98, 0x58], [0xEA, 0xBA, 0x76]];
    const FILLING: [Rgb; 2] = [[0x6C, 0x1E, 0x42], [0x8E, 0x26, 0x46]];
    let mut v = Vec::new();
    for z in -4..=4i32 {
        let half = (4 - z) / 2;
        for x in -half..=half {
            for y in -2..=1i32 {
                let rim = x.abs() == half && half > 0 || z == -4;
                let rgb = if y == -2 {
                    CRUST[0]
                } else if rim {
                    CRUST[1]
                } else if y == 1 {
                    if (x + z).rem_euclid(3) == 0 {
                        CRUST[2]
                    } else {
                        FILLING[1]
                    }
                } else {
                    FILLING[(y + 1) as usize % 2]
                };
                v.push(Vox {
                    at: [x, y, z],
                    rgb,
                    glow: false,
                });
            }
        }
    }
    for (at, rgb) in [
        ([0, 2, -2], [0xC8, 0x32, 0x4C]),
        ([0, 2, -1], [0xC8, 0x32, 0x4C]),
        ([0, 3, -2], [0xF0, 0x7A, 0x84]),
    ] {
        v.push(Vox {
            at,
            rgb,
            glow: false,
        });
    }
    finish(v)
}

/// A wheat pretzel: a ring of golden-brown dough with its two ends crossed over the bottom and pressed to the sides,
/// flecked with coarse salt.
pub fn wheat_pretzel() -> Vec<Piece> {
    const DOUGH: [Rgb; 3] = [[0x7E, 0x44, 0x22], [0xA8, 0x62, 0x2A], [0xCC, 0x86, 0x3E]];
    const SALT: Rgb = [0xF6, 0xF0, 0xE6];
    let mut v = Vec::new();
    for x in -8..=8i32 {
        for y in -6..=6i32 {
            let d = (x as f32 / 7.5).powi(2) + (y as f32 / 5.5).powi(2);
            let ring = (0.5..=1.0).contains(&d);
            // The two ends cross low and run up to the sides of the ring.
            let (u, w) = (x as f32, y as f32);
            let arm_a = (w - (-0.8 * u - 1.0)).abs() < 1.1 && u.abs() <= 5.0 && w <= 2.0;
            let arm_b = (w - (0.8 * u - 1.0)).abs() < 1.1 && u.abs() <= 5.0 && w <= 2.0;
            if !(ring || arm_a || arm_b) {
                continue;
            }
            for z in -1..=0i32 {
                let tone = if z < 0 {
                    0
                } else if (x + y).rem_euclid(3) == 0 {
                    1
                } else {
                    2
                };
                let mut rgb = DOUGH[tone];
                if z == 0 && (x * 3 + y * 7).rem_euclid(11) == 0 {
                    rgb = SALT;
                }
                v.push(Vox {
                    at: [x, y, z],
                    rgb,
                    glow: false,
                });
            }
        }
    }
    finish(v)
}

/// A honey biscuit: two round biscuits, one set on the other and turned, each with a fluted baked edge, a golden-brown
/// crown flecked with crumbs, a lattice of honey drizzle and a glossy pool of honey in the middle running down one side.
pub fn honey_biscuit() -> Vec<Piece> {
    const EDGE: Rgb = [0x94, 0x56, 0x2C];
    const SIDE: Rgb = [0xB8, 0x78, 0x3C];
    const CROWN: [Rgb; 2] = [[0xD8, 0xA0, 0x54], [0xCC, 0x94, 0x48]];
    const CRUMB: Rgb = [0xE8, 0xBC, 0x74];
    const HONEY: Rgb = [0xF2, 0xB4, 0x1C];
    const HONEY_DEEP: Rgb = [0xCC, 0x84, 0x10];
    const SHINE: Rgb = [0xFF, 0xE6, 0x7A];
    let mut v = Vec::new();
    // (centre x, centre z, bottom y, radius, turn): the lower biscuit, then the upper one set back and turned.
    for (cx, cz, y0, r, turn) in [(0i32, 1i32, -3i32, 6.2f32, 0.0f32), (-1, -1, -1, 5.2, 0.4)] {
        for x in -8..=8i32 {
            for z in -8..=8i32 {
                let (dx, dz) = ((x - cx) as f32, (z - cz) as f32);
                let ang = dz.atan2(dx) + turn;
                // The edge is fluted: the radius swells and dips eight times round.
                let reach = r + 0.55 * (ang * 8.0).sin();
                let d = (dx * dx + dz * dz).sqrt();
                if d > reach {
                    continue;
                }
                for y in y0..=y0 + 1 {
                    let top = y == y0 + 1;
                    let mut rgb = if !top {
                        if d > reach - 1.0 {
                            EDGE
                        } else {
                            SIDE
                        }
                    } else if d > reach - 1.2 {
                        SIDE
                    } else {
                        CROWN[usize::from((x + z).rem_euclid(2) == 0)]
                    };
                    if top && d < reach - 1.2 {
                        // A lattice of drizzle running across the crown, a pool of honey in the middle.
                        if d < 2.2 {
                            rgb = if (x + z).rem_euclid(3) == 0 {
                                SHINE
                            } else {
                                HONEY
                            };
                        } else if (x * 2 + z).rem_euclid(6) == 0 || (x * 2 - z).rem_euclid(6) == 0 {
                            rgb = HONEY;
                        } else if (x * 5 + z * 3).rem_euclid(13) == 0 {
                            rgb = CRUMB;
                        }
                    }
                    v.push(Vox {
                        at: [x, y, z],
                        rgb,
                        glow: false,
                    });
                }
            }
        }
    }
    // A run of honey down the side of the lower biscuit, and a bead where it stops.
    for (at, rgb) in [
        ([4, -2, 3], HONEY),
        ([5, -2, 3], HONEY_DEEP),
        ([5, -3, 3], HONEY),
        ([5, -4, 3], SHINE),
    ] {
        v.push(Vox {
            at,
            rgb,
            glow: false,
        });
    }
    finish(v)
}

/// A potato: a plump, lumpy oval of sandy tan, lit on top, with a scatter of dark eyes.
pub fn potato() -> Vec<Piece> {
    lump(
        23,
        [
            [0xA6, 0x7C, 0x4A],
            [0xD2, 0xA8, 0x66],
            [0xEC, 0xCA, 0x88],
            [0xF6, 0xDE, 0xA6],
        ],
        Some(([0x8A, 0x62, 0x40], false, 0.06)),
    )
}
