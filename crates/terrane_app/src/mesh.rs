//! Turns the mesher's quads into the vertices the GPU draws. The world worker calls `expand`
//! for every chunk it meshes; the renderer reads the `Vertex` layout that `pool` expects.
use crate::ground_color;
use crate::pool::{self, Ranges};
use terrane_core::block::BlockId;
use terrane_core::{mesh::Mesh, ChunkPos};

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub(crate) pos: [f32; 3],
    pub(crate) color: [u8; 4],
} // color.a: bits 0-2 the face direction 0..5, bits 3-5 the leaf mode, bits 6-7 the ambient occlusion level 0..3
const _: () = assert!(std::mem::size_of::<Vertex>() as u64 == pool::VERTEX_BYTES);

/// How the leaf pass treats a face. Carried in the vertex alpha above the face number (bits 3 and up),
/// read again by `fs_leaf` in shader.wgsl: 0 solid, 1 holes in the face, 2 holes in an inner face,
/// 3 a bushy shell standing off the face, 4 a second, sparser shell farther out, 5 a leaf block's own face (hidden
/// near the camera, where the leaf cards stand in for it), 6 unused, 7 a leaf card (see `push_cards`).
/// Alpha mode for a seam wall: the shader reads it and shades the face as ground (shader.wgsl `fs_main`).
const SEAM_WALL_MODE: u8 = 6;
/// Mode of a side face of a bottom slab: the shader hangs the turf fringe from the slab's top edge (shader.wgsl `low`).
const SLAB_SIDE_MODE: u8 = 7;
const LEAF_HOLES: u8 = 1;
const LEAF_INNER: u8 = 2;
const LEAF_SHELL: u8 = 3;
const LEAF_SHELL2: u8 = 4;
const LEAF_BLOCK: u8 = 5;
/// A leaf card (both card styles). Drawn without extra close-range holes (`fs_leaf`).
const LEAF_CARD_SOFT: u8 = 6;
/// A bushy fin (`push_fins`): the shader thins it toward its outer edge, as the packs' ragged "bush" texture does.
const LEAF_FIN: u8 = 7;
/// Leaf cards: `CARDS_PER_CELL` small quads per exposed leaf cell, each offset within the cell and tilted about the
/// face's tangent axis, so a cell becomes a loose cluster of leaves that sticks out past its edges. A card is
/// `CARD_HALF` blocks from its centre (a 0.6-block square), and its centre stands `CARD_OUT` off the face. The
/// holes come from the shader's texel mask, as on leaf faces.
const CARDS_PER_CELL: u32 = 4;
/// Cards per cell and the tilt range (radians) of more, flatter cards read as a mass of
/// leaves instead of sheared shards, and there are no extra holes near the eye.
const SOFT_CARDS_PER_CELL: u32 = 6;
const SOFT_TILT: (f32, f32) = (0.2, 0.4);

/// How leaves stand out of their blocks on the finest ring (quality 2 and up).
#[derive(Clone, Copy, PartialEq, Eq)]
enum LeafStyle {
    /// Opt-in: bushy fins after the "bushy leaves" resource packs (see `push_fins`). The leaf block keeps its
    /// own holed faces and each exposed face grows one or two thin fins that reach half a block out.
    Bushy,
    /// The default: six flat cards per exposed cell in place of the block's face (Nate's pick of 9 Dec).
    Soft,
    /// The first cards: four per cell, tilt 0.5 to 1.1 rad.
    Classic,
}

/// `TERRANE_CARD_STYLE=bushy` turns on the fins (opt-in until checked on a GPU), `classic` the first cards; soft otherwise. Read once.
fn leaf_style() -> LeafStyle {
    static STYLE: std::sync::OnceLock<LeafStyle> = std::sync::OnceLock::new();
    *STYLE.get_or_init(|| match std::env::var("TERRANE_CARD_STYLE").as_deref() {
        Ok("bushy") => LeafStyle::Bushy,
        Ok("classic") => LeafStyle::Classic,
        _ => LeafStyle::Soft,
    })
}
fn card_soft() -> bool {
    leaf_style() != LeafStyle::Classic
}
const CARD_HALF: f32 = 0.30;
const CARD_OUT: f32 = 0.15;

/// A deterministic 0..1 value from a block's world coordinates and a salt, so a cell gets the same cards from every
/// chunk and every load order (integer hash, no state).
fn unit_hash(key: [i32; 3], salt: u32) -> f32 {
    let mut h = (key[0] as u32).wrapping_mul(0x9E37_79B1)
        ^ (key[1] as u32).wrapping_mul(0x85EB_CA77)
        ^ (key[2] as u32).wrapping_mul(0xC2B2_AE3D)
        ^ salt.wrapping_mul(0x27D4_EB2F);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h >> 8) as f32 / 16_777_216.0
}
/// How far a bushy shell stands out from its leaf face, and how far it reaches past the face's edges (blocks).
const SHELL_OUT: f32 = 0.3;
const SHELL_GROW: f32 = 0.3;
const SHELL2_OUT: f32 = 0.6;
const SHELL2_GROW: f32 = 0.2;

/// Whether a leaf face gets the second, sparser shell: not under the canopy, and about every other face,
/// picked from the face's own position so it is the same every time the chunk is meshed.
fn shell2_wanted(q: u64) -> bool {
    (q >> 28) & 7 != 3 && ((q ^ (q >> 7) ^ (q >> 13)) & 1) == 0
}

/// Whether lanterns in the coarser LODs light the world (TERRANE_LAMP_FAR=0 keeps the old finest-only rule).
/// A coarse lantern sits at its cell's centre, up to half a cell from the block it came from, which is well inside
/// the lantern's own pool of light, so the far glow reads as the lantern's.
pub(crate) fn lamp_far_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("TERRANE_LAMP_FAR").as_deref() != Ok("0"))
}

/// World positions of a chunk's lanterns, at the centre of each block. Finest chunks keep them exactly. Coarser
/// levels (when `lamp_far_on`) keep them at their cell's centre, so lanterns light the far ground too.
pub(crate) fn lamp_points(pos: ChunkPos, lamps: &[[u8; 3]]) -> Vec<[f32; 3]> {
    if pos.lod != 0 && !lamp_far_on() {
        return Vec::new();
    }
    let (ox, oy, oz) = pos.origin();
    let cell = pos.cell() as f32;
    lamps
        .iter()
        .map(|l| {
            [
                ox as f32 + (l[0] as f32 + 0.5) * cell,
                oy as f32 + (l[1] as f32 + 0.5) * cell,
                oz as f32 + (l[2] as f32 + 0.5) * cell,
            ]
        })
        .collect()
}

/// Unpack the mesher's rectangles into triangles in world space. Opaque first, then the leaf pass:
/// outer leaves, inner leaves, and at quality 3 the bushy shells (the finest ring only, see `world::mesh_seams`).
pub(crate) fn expand(
    pos: ChunkPos,
    mesh: &Mesh,
    gen: &terrane_core::gen::Generator,
    leaf: u8,
    color_of: fn(BlockId) -> [u8; 3],
    light: Option<&[u8]>,
) -> (Vec<Vertex>, Ranges, Vec<[u32; 2]>) {
    let cell = pos.cell() as f32;
    let (ox, oy, oz) = pos.origin();
    let origin = [ox as f32, oy as f32, oz as f32];
    // Holes apply at every level. On the finest ring, quality 2 and up draws leaf cards for every exposed leaf cell
    // (see `push_cards`) and hides the leaf block's own face near the camera (`fs_leaf`, kind 5). Quality 3 adds
    // the inner faces (the second layer behind a hole) and the flat shells. The coarser rings keep the holed faces.
    // `leaf` is the leaf quality: 0 solid, 1 holes, 2 cards, 3 adds inner faces and shells.
    let cards = pos.lod == 0 && leaf >= 2;
    let shells = pos.lod == 0 && leaf >= 3;
    let mut out = Vec::with_capacity((mesh.quads.len() + mesh.cutout.len() * 2) * 6);
    let mut ground = ground_color::GroundColor::new(gen, pos);
    // Per solid quad, the fringe's two table words (see `Page::fringe`): the mask word and the grass tint. The tint is
    // the same biome colour the plain grass tops take, sampled at the quad's centre, so a blended grass edge matches.
    // Computed before `emit` borrows `ground`, so the two uses never overlap.
    let fringe_words: Vec<[u32; 2]> = mesh
        .quads
        .iter()
        .enumerate()
        .map(|(i, &q)| {
            let word = fringe_flags(mesh.fringe[i]);
            let tint = if word & (1 << 24) != 0 {
                quad_tint(&mut ground, q)
            } else {
                0
            };
            [word, tint]
        })
        .collect();
    // One rectangle as two triangles. `mode` 0 is a plain face; `out_by` pushes it out along its normal and
    // `grow` widens it on all sides (both in blocks, for bushy shells). The colour is taken at the face's
    // own corners, so shells match the leaf blocks and the biome blend exactly.
    let mut emit = |out: &mut Vec<Vertex>, q: u64, mode: u8, out_by: f32, grow: f32| {
        // A seam wall (a solid side quad on a walled LOD edge) takes mode 6, which the shader shades as ground.
        let mode = if mode == 0 && (q >> terrane_core::world::SEAM_WALL_BIT) & 1 == 1 {
            SEAM_WALL_MODE
        } else {
            mode
        };
        // A bottom slab's side faces (the cell's lower half) take mode 7.
        let mode = if mode == 0
            && (q >> terrane_core::mesh::SLAB_BIT) & 1 == 1
            && (q >> terrane_core::mesh::SLAB_TOP_BIT) & 1 == 0
            && (q >> 28 & 7) / 2 != 1
        {
            SLAB_SIDE_MODE
        } else {
            mode
        };
        let mut base = [
            (q & 63) as f32,
            ((q >> 6) & 63) as f32,
            ((q >> 12) & 63) as f32,
        ];
        let (w, h) = ((((q >> 18) & 31) + 1) as f32, (((q >> 23) & 31) + 1) as f32);
        let face = ((q >> 28) & 7) as usize;
        let mut block = ((q >> 32) & 255) as usize;
        // A slab face (one cell, cut to its half below) wears its base block's art, biome colour and season.
        let slab = (q >> terrane_core::mesh::SLAB_BIT) & 1 == 1;
        // The cut span of a slab-style block, in cell units: `lo` the bottom, `hi` the top (slab 0..0.5 or 0.5..1,
        // a tilled dirt block 0..15/16). A whole cell is 0..1.
        let (lo, hi) = match terrane_core::block::slab_info(block as BlockId) {
            Some(s) if slab => (f32::from(s.lo) / 16.0, f32::from(s.hi) / 16.0),
            _ => (0.0, 1.0),
        };
        if slab {
            block = terrane_core::block::look_of(block as BlockId) as usize;
        }
        // Occlusion key from the mesher: two bits per corner, corner index ca + 2 cb (see mesh::ao in terrane_core).
        let key = ((q >> 48) & 255) as u8;
        let d = face / 2;
        let (u, v) = ((d + 1) % 3, (d + 2) % 3);
        let sign = if face % 2 == 0 { 1.0 } else { -1.0 };
        if face % 2 == 0 {
            base[d] += 1.0;
        }
        if slab && d == 1 {
            // The flat faces of a slab: the outer one is the cell's own top or bottom, the inner one is at the half.
            base[1] = (q >> 6 & 63) as f32 + if face % 2 == 0 { hi } else { lo };
        }
        let grass = ground_color::is_blended(block);
        // Bits 6-7 of the alpha byte: 1 follows the seasons, 2 takes snow in winter only (atmosphere.wgsl).
        let seasonal = season_mode(block);
        let mut corner = |a: f32, b: f32| {
            let mut p = base;
            p[u] += w * a;
            p[v] += h * b;
            if slab && d != 1 {
                // A side face is cut to its span: `lo` to `hi` up the cell (a slab's half, or a shaved top).
                let t = if u == 1 { a } else { b };
                p[1] = base[1] + lo + (hi - lo) * t;
            }
            // Baked block light (TERRANE_BLOCK_LIGHT=1): the four cells touching this corner on the air side of the face.
            let glow = light.map(|l| corner_light(l, base, u, v, d, face % 2 == 0, p[u], p[v]));
            // Blended ground carries its biome colour (tint mode), with the light baked in; every other block
            // carries its id and its light level, and the shader takes its colours and pattern from the art table
            // and applies the light (see `surface` and `vs_main`).
            let rgb = if grass {
                let c = ground.corner_rgb(p);
                tinted(glow.map_or(c, |lv| lit(c, lv)))
            } else {
                by_id(block as BlockId, glow.unwrap_or(0))
            };
            p[u] += grow * (2.0 * a - 1.0);
            p[v] += grow * (2.0 * b - 1.0);
            p[d] += sign * out_by;
            let level = (key >> (2 * (usize::from(a > 0.5) + 2 * usize::from(b > 0.5)))) & 3;
            let color = [
                rgb[0],
                rgb[1],
                // The low two bits of blue carry the season mode (at most 3/255 off the palette).
                (rgb[2] & !3) | seasonal,
                face as u8 | (mode << 3) | (level << 6),
            ];
            Vertex {
                pos: [
                    origin[0] + p[0] * cell,
                    origin[1] + p[1] * cell,
                    origin[2] + p[2] * cell,
                ],
                color,
            }
        };
        // Two triangles per rectangle. Split along the diagonal whose corners are darker in sum, so the
        // occlusion gradient follows the crease rather than cutting across it. Both splits cover the same area.
        let level = |a: usize, b: usize| (key >> (2 * (a + 2 * b))) & 3;
        let first = out.len();
        if level(0, 0) + level(1, 1) >= level(1, 0) + level(0, 1) {
            out.extend_from_slice(&[
                corner(0.0, 0.0),
                corner(1.0, 0.0),
                corner(1.0, 1.0),
                corner(0.0, 0.0),
                corner(1.0, 1.0),
                corner(0.0, 1.0),
            ]);
        } else {
            out.extend_from_slice(&[
                corner(1.0, 0.0),
                corner(1.0, 1.0),
                corner(0.0, 1.0),
                corner(1.0, 0.0),
                corner(0.0, 1.0),
                corner(0.0, 0.0),
            ]);
        }
        // The corners above wind counter-clockwise seen from the plus side. A minus face (odd `face`) has its
        // normal the other way, so its triangles are reversed here. Otherwise its front side faces inward and
        // back-face culling (see `render::make_pipeline`) would drop the faces a viewer on the minus side sees.
        if face % 2 == 1 {
            for tri in out[first..].chunks_exact_mut(3) {
                tri.swap(1, 2);
            }
        }
    };
    for &q in &mesh.quads {
        emit(&mut out, q, 0, 0.0, 0.0);
    }
    // Stairs and other shaped blocks: their faces wear the block's own art, cut to their boxes. Only the finest ring
    // draws them; a coarse ring samples the stair as one block of its own cells, so it gets no step.
    if pos.lod == 0 {
        for f in &mesh.shaped {
            push_shape_face(&mut out, origin, cell, f);
        }
    }
    let solid = out.len() as u32;
    let bushy = cards && leaf_style() == LeafStyle::Bushy;
    let outer_mode = if cards && !bushy {
        LEAF_BLOCK
    } else if leaf >= 1 {
        LEAF_HOLES
    } else {
        0
    };
    for &q in &mesh.cutout {
        emit(&mut out, q, outer_mode, 0.0, 0.0);
    }
    let shadow = out.len() as u32;
    for &q in &mesh.inner {
        emit(&mut out, q, LEAF_INNER, 0.0, 0.0);
    }
    if bushy {
        for &q in &mesh.cutout {
            push_fins(&mut out, q, origin, cell, color_of);
        }
    } else if cards {
        for &q in &mesh.cutout {
            push_cards(&mut out, q, origin, cell, color_of);
        }
    }
    if shells {
        // Never under the canopy: nobody sees a shell hanging below a face that looks down.
        for &q in mesh.cutout.iter().filter(|&&q| (q >> 28) & 7 != 3) {
            emit(&mut out, q, LEAF_SHELL, SHELL_OUT, SHELL_GROW);
        }
        // The sparser outer shell goes on the sun-facing and side faces only (not under the canopy).
        for &q in mesh.cutout.iter().filter(|&&q| shell2_wanted(q)) {
            emit(&mut out, q, LEAF_SHELL2, SHELL2_OUT, SHELL2_GROW);
        }
    }
    let total = out.len() as u32;
    (
        out,
        Ranges {
            solid,
            shadow,
            total,
        },
        fringe_words,
    )
}

/// The biome grass colour (packed 0xBBGGRR) at the centre of a solid quad's face, as the grass tops take it.
fn quad_tint(ground: &mut ground_color::GroundColor, q: u64) -> u32 {
    let mut base = [
        (q & 63) as f32,
        ((q >> 6) & 63) as f32,
        ((q >> 12) & 63) as f32,
    ];
    let (w, h) = ((((q >> 18) & 31) + 1) as f32, (((q >> 23) & 31) + 1) as f32);
    let face = ((q >> 28) & 7) as usize;
    let d = face / 2;
    let (u, v) = ((d + 1) % 3, (d + 2) % 3);
    if face % 2 == 0 {
        base[d] += 1.0;
    }
    base[u] += w * 0.5;
    base[v] += h * 0.5;
    // The same bytes a plain grass top takes in `expand` (`tinted`), so the blended edge matches it.
    let c = tinted(ground.corner_rgb(base));
    c[0] as u32 | (c[1] as u32) << 8 | (c[2] as u32) << 16
}

/// Leaf cards for one merged leaf rectangle: `CARDS_PER_CELL` quads per cell, each placed and tilted from the cell's
/// block coordinates (see `unit_hash`), so they fan out past the cell's edges and the cube outline is lost. Corners
/// are in block units and the shader cuts the holes, as on leaf faces. The colour is the leaf's own flat palette colour and the season mode is the
/// same, so a card matches the biome's leaves. Cards are double-sided (the leaf pipeline draws without culling).
fn push_cards(
    out: &mut Vec<Vertex>,
    q: u64,
    origin: [f32; 3],
    cell: f32,
    color_of: fn(BlockId) -> [u8; 3],
) {
    let mut base = [
        (q & 63) as f32,
        ((q >> 6) & 63) as f32,
        ((q >> 12) & 63) as f32,
    ];
    let (w, h) = (
        (((q >> 18) & 31) + 1) as usize,
        (((q >> 23) & 31) + 1) as usize,
    );
    let face = ((q >> 28) & 7) as usize;
    let block = ((q >> 32) & 255) as usize;
    let d = face / 2;
    let (u, v) = ((d + 1) % 3, (d + 2) % 3);
    let sign = if face % 2 == 0 { 1.0 } else { -1.0 };
    if face % 2 == 0 {
        base[d] += 1.0;
    }
    let mut n = [0.0f32; 3];
    n[d] = sign;
    let mut vdir = [0.0f32; 3];
    vdir[v] = 1.0;
    let rgb = color_of(block as BlockId);
    let seasonal = season_mode(block);
    // Level 3 in the alpha byte: no occlusion on cards (they are thin and sit in open air).
    let soft = card_soft();
    let alpha = face as u8 | (LEAF_CARD_SOFT << 3) | (3 << 6);
    for j in 0..h {
        for i in 0..w {
            let mut cc = base;
            cc[u] += i as f32 + 0.5;
            cc[v] += j as f32 + 0.5;
            // The cell's world block coordinates: the same for every chunk that meshes it, so the cards are too.
            let key = [
                origin[0] as i32 + cc[0].floor() as i32,
                origin[1] as i32 + cc[1].floor() as i32,
                origin[2] as i32 + cc[2].floor() as i32,
            ];
            for k in 0..(if soft {
                SOFT_CARDS_PER_CELL
            } else {
                CARDS_PER_CELL
            }) {
                let salt = k * 4 + d as u32 * 16;
                let du = (unit_hash(key, salt) - 0.5) * 0.7;
                let dv = (unit_hash(key, salt + 1) - 0.5) * 0.7;
                // Tilt 0.5 to 1.1 radians, alternating sides, so the cards fan out in both directions.
                let (lo, span) = if soft {
                    (SOFT_TILT.0, SOFT_TILT.1)
                } else {
                    (0.5, 0.6)
                };
                let tilt =
                    (lo + span * unit_hash(key, salt + 2)) * if k % 2 == 0 { 1.0 } else { -1.0 };
                let mut c = cc;
                c[u] += du;
                c[v] += dv;
                let (s, co) = tilt.sin_cos();
                // The card's in-plane direction that is not along `u`: perpendicular to its normal co*n + s*v.
                let mut t = [0.0f32; 3];
                for a in 0..3 {
                    t[a] = -s * n[a] + co * vdir[a];
                }
                let mut corner = [[0.0f32; 3]; 4];
                for (idx, (su, st)) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                    .into_iter()
                    .enumerate()
                {
                    let mut p = [0.0f32; 3];
                    for a in 0..3 {
                        let along_u = if a == u { su * CARD_HALF } else { 0.0 };
                        p[a] = c[a] + n[a] * CARD_OUT + along_u + st * CARD_HALF * t[a];
                    }
                    corner[idx] = p;
                }
                for ix in [0usize, 1, 2, 0, 2, 3] {
                    let p = corner[ix];
                    out.push(Vertex {
                        pos: [
                            origin[0] + p[0] * cell,
                            origin[1] + p[1] * cell,
                            origin[2] + p[2] * cell,
                        ],
                        color: {
                            let t = tinted(rgb);
                            [t[0], t[1], (t[2] & !3) | seasonal, alpha]
                        },
                    });
                }
            }
        }
    }
}

/// Bushy fins for one merged leaf rectangle, after the "bushy leaves" resource packs (Optimized Bushy Leaves'
/// `base_bushy_leaves1..4` models: a full leaf cube plus eight double-sided "bush" planes, each culled with the face
/// it grows from). Per exposed cell:
/// - a side face grows one vertical fin, a spoke from half a block to a full block out from the cell's centre, turned
///   12.5 to 22.5 degrees off the face normal about the vertical (the packs turn theirs -22.5, -67.5 and -77.5);
/// - a top face grows two crossed vertical planes through the centre, half a block tall, about 100 degrees apart
///   (the packs' 22.5 and -77.5), stretched by 1/cos(22.5) so they span the cell as the packs' `rescale` does;
/// - a bottom face hangs the same pair below.
/// The angles come from the cell's world coordinates (`unit_hash`), as the packs' four random variants do, so every
/// chunk and load order gives the same fins. Colour and season are the leaf's own, as on cards; the shader cuts the
/// holes and thins each fin toward its tip (`fs_leaf`, kind 7). Fins are double-sided like cards.
fn push_fins(
    out: &mut Vec<Vertex>,
    q: u64,
    origin: [f32; 3],
    cell: f32,
    color_of: fn(BlockId) -> [u8; 3],
) {
    let base = [
        (q & 63) as f32,
        ((q >> 6) & 63) as f32,
        ((q >> 12) & 63) as f32,
    ];
    let (w, h) = (
        (((q >> 18) & 31) + 1) as usize,
        (((q >> 23) & 31) + 1) as usize,
    );
    let face = ((q >> 28) & 7) as usize;
    let block = ((q >> 32) & 255) as usize;
    let d = face / 2;
    let (u, v) = ((d + 1) % 3, (d + 2) % 3);
    let sign = if face % 2 == 0 { 1.0f32 } else { -1.0 };
    let rgb = color_of(block as BlockId);
    let seasonal = season_mode(block);
    let alpha = face as u8 | (LEAF_FIN << 3) | (3 << 6);
    let t = tinted(rgb);
    let color = [t[0], t[1], (t[2] & !3) | seasonal, alpha];
    let mut push = |corner: [[f32; 3]; 4]| {
        for ix in [0usize, 1, 2, 0, 2, 3] {
            let p = corner[ix];
            out.push(Vertex {
                pos: [
                    origin[0] + p[0] * cell,
                    origin[1] + p[1] * cell,
                    origin[2] + p[2] * cell,
                ],
                color,
            });
        }
    };
    const DEG: f32 = std::f32::consts::PI / 180.0;
    // Stretch of a crossed top plane so it spans the cell at 22.5 degrees (the packs' `rescale`).
    let span = 0.5 / (22.5 * DEG).cos();
    for j in 0..h {
        for i in 0..w {
            // The cell's centre in chunk block units (the rectangle's base sits on the cell's low corner).
            let mut cc = base;
            cc[u] += i as f32 + 0.5;
            cc[v] += j as f32 + 0.5;
            cc[d] += 0.5;
            let key = [
                origin[0] as i32 + cc[0].floor() as i32,
                origin[1] as i32 + cc[1].floor() as i32,
                origin[2] as i32 + cc[2].floor() as i32,
            ];
            let r = unit_hash(key, 101 + face as u32);
            if d == 1 {
                // Top or bottom: two crossed vertical planes, from the face out half a block.
                let y0 = cc[1] + sign * 0.5;
                let y1 = y0 + sign * 0.5;
                let a0 = (22.5 + 90.0 * (r * 4.0).floor()) * DEG;
                for a in [a0, a0 - 100.0 * DEG] {
                    let (s, c) = a.sin_cos();
                    let (dx, dz) = (c * span, s * span);
                    push([
                        [cc[0] - dx, y0, cc[2] - dz],
                        [cc[0] + dx, y0, cc[2] + dz],
                        [cc[0] + dx, y1, cc[2] + dz],
                        [cc[0] - dx, y1, cc[2] - dz],
                    ]);
                }
            } else {
                // Side: one vertical spoke, 0.5 to 1.0 block from the centre, turned off the face normal.
                let turn = (12.5 + 10.0 * unit_hash(key, 117 + face as u32))
                    * if r < 0.5 { 1.0 } else { -1.0 }
                    * DEG;
                let (s, c) = turn.sin_cos();
                // The outward normal in the horizontal plane, turned about the vertical.
                let mut nx = [0.0f32; 2]; // (x, z)
                if d == 0 {
                    nx = [sign, 0.0];
                } else {
                    nx[1] = sign;
                }
                let dir = [nx[0] * c - nx[1] * s, nx[0] * s + nx[1] * c];
                let (ylo, yhi) = (cc[1] - 0.5, cc[1] + 0.5);
                let (p0, p1) = (
                    [cc[0] + dir[0] * 0.5, cc[2] + dir[1] * 0.5],
                    [cc[0] + dir[0] * 1.0, cc[2] + dir[1] * 1.0],
                );
                push([
                    [p0[0], ylo, p0[1]],
                    [p1[0], ylo, p1[1]],
                    [p1[0], yhi, p1[1]],
                    [p0[0], yhi, p0[1]],
                ]);
            }
        }
    }
}

/// The colour bytes of a vertex that carries its own colour (tint mode): the low bit of green is set, so the shader
/// knows to use the colour as it is. At most 1/255 off the colour.
/// One rectangle of a shaped block's face (see `terrane_core::mesh::ShapeFace`). It takes the block's id, so the
/// shader draws its art from the world position, as it does for a full face. Light is not baked into it, and it
/// keeps the full-light occlusion level, so it reads like an unshadowed face of the same block.
fn push_shape_face(
    out: &mut Vec<Vertex>,
    origin: [f32; 3],
    cell: f32,
    f: &terrane_core::mesh::ShapeFace,
) {
    let block = f.block as usize;
    let d = usize::from(f.face / 2);
    let (u, v) = ((d + 1) % 3, (d + 2) % 3);
    let rgb = by_id(f.block, 0);
    let seasonal = season_mode(block);
    let corner = |a: f32, b: f32| {
        let mut p = [
            f32::from(f.cell[0]),
            f32::from(f.cell[1]),
            f32::from(f.cell[2]),
        ];
        p[d] += f32::from(f.at) / 16.0;
        p[u] += (f32::from(f.rect[0]) + a * f32::from(f.rect[2] - f.rect[0])) / 16.0;
        p[v] += (f32::from(f.rect[1]) + b * f32::from(f.rect[3] - f.rect[1])) / 16.0;
        Vertex {
            pos: [
                origin[0] + p[0] * cell,
                origin[1] + p[1] * cell,
                origin[2] + p[2] * cell,
            ],
            color: [rgb[0], rgb[1], (rgb[2] & !3) | seasonal, f.face | (3 << 6)],
        }
    };
    let first = out.len();
    out.extend_from_slice(&[
        corner(0.0, 0.0),
        corner(1.0, 0.0),
        corner(1.0, 1.0),
        corner(0.0, 0.0),
        corner(1.0, 1.0),
        corner(0.0, 1.0),
    ]);
    // A minus face is wound the other way, as in `expand`, so back-face culling keeps the side a viewer sees.
    if f.face % 2 == 1 {
        for tri in out[first..].chunks_exact_mut(3) {
            tri.swap(1, 2);
        }
    }
}

pub(crate) fn tinted(rgb: [u8; 3]) -> [u8; 3] {
    [rgb[0], rgb[1] | 1, rgb[2]]
}

/// The colour bytes of a vertex that names its block (art mode): red is the block id and green is 0 (low bit clear),
/// so the shader reads the block's colours and pattern from the art table. Green's bits 1-4 carry the baked block
/// light level (0 to LIGHT_MAX), which the shader turns into the same warm gain as `lit`. Blue keeps only the
/// season bits, which `emit` adds.
pub(crate) fn by_id(block: terrane_core::block::BlockId, light: u8) -> [u8; 3] {
    // The id's high byte rides in green's bits 5-6 (its low two bits) and blue's bits 2-7 (the rest). `emit` keeps
    // blue's bits 2-7 and sets its low two bits to the season mode.
    let hi = (block >> 8) as u8;
    [
        block as u8,
        (light.min(terrane_core::light::LIGHT_MAX) << 1) | ((hi & 3) << 5),
        (hi >> 2) << 2,
    ]
}

/// A fringe word with bit 24 set when the spilling block follows the seasons (grass), so the shader recolours the
/// fringe with the season like the grass it stands for. Zero stays zero.
pub(crate) fn fringe_flags(fr: u32) -> u32 {
    if fr & 255 == 0 {
        return 0;
    }
    let spill = ((fr >> 8) & 0xffff) as usize;
    if season_mode(spill) == 1 {
        fr | 1 << 24
    } else {
        fr
    }
}

/// How a block takes the seasons: 1 for green grass (meadow, forest, pine wood and marsh) and the leaves of the
/// oak and birch (full recolour); 2 for blocks that keep their colour all year but take snow in winter (the
/// autumn wood, steppe grass and wheat, worn village grass, pine and willow needles); 0 for everything else
/// (desert, beach, palms, stone, buildings).
/// Whether block light is baked into the vertex colours (TERRANE_BLOCK_LIGHT=1). Off by default: the per-pixel
/// lantern path stays the default until the bench and the GPU check say otherwise.
pub(crate) fn block_light_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("TERRANE_BLOCK_LIGHT").as_deref() == Ok("1"))
}

/// How strongly a full-bright cell warms and brightens its colour. Multiplies the albedo, so it never darkens.
const BAKE_GAIN: f32 = 1.2;

/// A vertex colour brightened by block light `level` (0 to LIGHT_MAX). Warm: red rises most, blue least.
pub(crate) fn lit(rgb: [u8; 3], level: u8) -> [u8; 3] {
    let f = level as f32 / terrane_core::light::LIGHT_MAX as f32;
    const WARM: [f32; 3] = [1.0, 0.74, 0.5];
    std::array::from_fn(|k| (rgb[k] as f32 * (1.0 + BAKE_GAIN * f * WARM[k])).min(255.0) as u8)
}

/// Smooth block light at a corner of a face. `base` is the rectangle's first cell, `u` and `v` the face's plane
/// axes, `d` its normal axis; `pu` and `pv` are the corner's coordinates on those axes. The air cell in front of
/// the face sits one cell out along `d` (`base[d]` already includes the +1 of a plus face).
pub(crate) fn corner_light(
    light: &[u8],
    base: [f32; 3],
    u: usize,
    v: usize,
    d: usize,
    plus: bool,
    pu: f32,
    pv: f32,
) -> u8 {
    let front = if plus { base[d] } else { base[d] - 1.0 };
    let (cu, cv, cf) = (pu as i32, pv as i32, front as i32);
    let cell = |du: i32, dv: i32| {
        let mut c = [0i32; 3];
        c[u] = cu + du;
        c[v] = cv + dv;
        c[d] = cf;
        c
    };
    terrane_core::light::corner_level(light, [cell(-1, -1), cell(0, -1), cell(-1, 0), cell(0, 0)])
}

#[cfg(test)]
mod light_tests {
    use super::lit;

    #[test]
    fn baked_light_never_darkens_and_warms() {
        let rgb = [90, 120, 160];
        assert_eq!(lit(rgb, 0), rgb, "no light leaves the colour alone");
        let full = lit(rgb, 15);
        for k in 0..3 {
            assert!(full[k] >= rgb[k], "channel {k} brightens");
        }
        // Warm: the red gain is larger than the blue gain.
        assert!(full[0] - rgb[0] > full[2] - rgb[2]);
    }
}

fn season_mode(block: usize) -> u8 {
    use terrane_core::block::Block as B;
    if follows_seasons(block) {
        return 1;
    }
    let winter_only = [
        B::LeafOlive,
        B::LeafOliveLight,
        B::AutumnLeaf,
        B::GoldLeaf,
        B::WornGrass,
        B::Wheat,
        B::LeafPine,
        B::LeafPineLight,
    ]
    .iter()
    .any(|&b| b as usize == block);
    if winter_only {
        2
    } else {
        0
    }
}

fn follows_seasons(block: usize) -> bool {
    use terrane_core::block::Block as B;
    [
        B::Grass,
        B::ForestGrass,
        B::ForestLight,
        B::PineGrass,
        B::PineLight,
        B::Leaf,
        B::LightLeaf,
        B::LeafMeadow,
        B::LeafForest,
        B::LeafForestLight,
    ]
    .iter()
    .any(|&b| b as usize == block)
}
