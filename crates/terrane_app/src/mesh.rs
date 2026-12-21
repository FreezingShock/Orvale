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
const LEAF_CARD: u8 = 7;
/// A card of the soft style (`card_soft`): drawn like a card but without the extra close-range holes (`fs_leaf`).
const LEAF_CARD_SOFT: u8 = 6;
/// Leaf cards: `CARDS_PER_CELL` small quads per exposed leaf cell, each offset within the cell and tilted about the
/// face's tangent axis, so a cell becomes a loose cluster of leaves that sticks out past its edges. A card is
/// `CARD_HALF` blocks from its centre (a 0.32-block square), and its centre stands `CARD_OUT` off the face. The
/// holes come from the shader's texel mask, as on leaf faces.
const CARDS_PER_CELL: u32 = 4;
/// Cards per cell and the tilt range (radians) of more, flatter cards read as a mass of
/// leaves instead of sheared shards, and there are no extra holes near the eye.
const SOFT_CARDS_PER_CELL: u32 = 8;
const SOFT_TILT: (f32, f32) = (0.2, 0.4);

/// The soft style is the default (Nate's pick, 9 Dec); `TERRANE_CARD_STYLE=classic` brings back the earlier cards
/// (4 per cell, tilt 0.5 to 1.1 rad, extra holes near the eye). Read once.
fn card_soft() -> bool {
    static SOFT: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *SOFT.get_or_init(|| std::env::var("TERRANE_CARD_STYLE").map_or(true, |v| v != "classic"))
}
const CARD_HALF: f32 = 0.16;
const CARD_OUT: f32 = 0.18;

/// The inner leaf faces and offset shells of quality 3: off by default because they made Fancy canopies read as
/// solid walls and flat plates (Nate, 10 Dec). `TERRANE_LEAF_SHELLS=1` brings both back.
pub(crate) fn legacy_layers() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("TERRANE_LEAF_SHELLS").as_deref() == Ok("1"))
}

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

/// World positions of a chunk's light sources, at the centre of each block, with each one's level in the fourth place. Finest chunks keep them exactly. Coarser
/// levels (when `lamp_far_on`) keep them at their cell's centre, so lanterns light the far ground too.
pub(crate) fn lamp_points(pos: ChunkPos, lamps: &[[u8; 4]]) -> Vec<[f32; 4]> {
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
                l[3] as f32,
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
    near: bool,
) -> (Vec<Vertex>, Ranges, Vec<[u32; 4]>) {
    let cell = pos.cell() as f32;
    let (ox, oy, oz) = pos.origin();
    let origin = [ox as f32, oy as f32, oz as f32];
    // Holes apply at every level. On the finest ring, quality 2 and up draws leaf cards for every exposed leaf cell
    // (see `push_cards`) and hides the leaf block's own face near the camera (`fs_leaf`, kind 5). Quality 3 adds
    // the inner faces (the second layer behind a hole) and the flat shells. The coarser rings keep the holed faces.
    // `leaf` is the leaf quality: 0 solid, 1 holes, 2 cards, 3 adds inner faces and shells.
    // `near` false (lazy cards, `lazy_cards.rs`): the chunk is too far for the eye to reach its cards or inner planes
    // (gpu_cull.wgsl trims both), so they are not built; the chunk is meshed again when the eye comes near.
    let cards = pos.lod == 0 && leaf >= 2 && near;
    // The offset shells (face copies pushed out 0.3 and 0.6 block) made canopies look fat and flat (Nate, 10 Dec):
    // off unless TERRANE_LEAF_SHELLS=1.
    let shells = pos.lod == 0 && leaf >= 3 && legacy_layers();
    let mut out = Vec::with_capacity((mesh.quads.len() + mesh.cutout.len() * 2) * 6);
    let mut ground = ground_color::GroundColor::new(gen, pos);
    // Per solid quad, the fringe's four table words (see `Page::fringe`): the U-axis mask and spill word, its grass
    // tint, the V-axis spill word, and its grass tint. Each tint is the biome colour the plain grass takes at the
    // neighbour that edge borrows from, so a blended edge matches its own neighbour's shade. Computed before `emit`
    // borrows `ground`, so the uses never overlap.
    use terrane_core::blend::{
        CORNER_NXNZ, CORNER_NXPZ, CORNER_PXNZ, CORNER_PXPZ, SIDE_NX, SIDE_NZ, SIDE_PX, SIDE_PZ,
    };
    // The solid quads, then the stair treads (finest ring only, as `push_shape_face` is): a tread's table slot follows
    // the quads', like its vertices do. A tread's synthetic quad is its whole cell face, which is what the tint
    // sample and the band's cell grid both read.
    let shaped_items = mesh
        .shaped
        .iter()
        .zip(mesh.shaped_fringe.iter())
        .filter(|_| pos.lod == 0)
        .map(|(f, &fr)| {
            let q = terrane_core::mesh::pack(
                f.cell[0] as usize,
                f.cell[1] as usize,
                f.cell[2] as usize,
                1,
                1,
                f.face as usize,
                f.block,
            );
            (q, fr)
        });
    let fringe_words: Vec<[u32; 4]> = mesh
        .quads
        .iter()
        .zip(mesh.fringe.iter())
        .map(|(&q, &fr)| (q, fr))
        .chain(shaped_items)
        .map(|(q, fr)| {
            let mask = fr as u8;
            if mask == 0 {
                return [0; 4];
            }
            // Selector bit n (slot +x, -x, +z, -z) says whether that edge reads source B. A corner reads the slot of
            // the side `CORNER_SLOT` names. `slot_b` is the mask bits drawn from B, `slot_a` the rest.
            let sel = ((fr >> 8) & 15) as u32;
            let (a, b) = (((fr >> 12) & 0x3fff) as u32, ((fr >> 26) & 0x3fff) as u32);
            let mut slot_b = 0u8;
            for (k, bit) in [SIDE_PX, SIDE_NX, SIDE_PZ, SIDE_NZ].into_iter().enumerate() {
                if mask & bit != 0 && sel >> k & 1 == 1 {
                    slot_b |= bit;
                }
            }
            for (k, bit) in [CORNER_PXPZ, CORNER_NXPZ, CORNER_PXNZ, CORNER_NXNZ]
                .into_iter()
                .enumerate()
            {
                if mask & bit != 0 && sel >> terrane_core::blend::CORNER_SLOT[k] & 1 == 1 {
                    slot_b |= bit;
                }
            }
            let slot_a = mask & !slot_b;
            // Word 0: mask in bits 0-7, source A block in 8-23, bit 24 when A follows the seasons, selector in 28-31.
            let word = fringe_flags(mask as u32 | a << 8) | sel << 28;
            let tint = if word & (1 << 24) != 0 && slot_a != 0 {
                quad_tint(&mut ground, q, slot_a)
            } else {
                0
            };
            // Word 2: source B block, with bit 16 set when it follows the seasons (grass).
            let v = if b != 0 && season_mode(b as usize) == 1 {
                b | 1 << 16
            } else {
                b
            };
            let vtint = if v & (1 << 16) != 0 && slot_b != 0 {
                quad_tint(&mut ground, q, slot_b)
            } else {
                0
            };
            [word, tint, v, vtint]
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
        let mut block = ((q >> 32) & 0xffff) as usize;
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
            // Blended ground carries its biome colour (tint mode) and its light level in the colour's low bits; every
            // other block carries its id and its light level, and the shader takes its colours and pattern from the
            // art table. Either way the shader adds the light (see `vs_main` and atmosphere.wgsl `block_light`).
            let rgb = if grass {
                let c = ground.corner_rgb(p);
                tinted_lit(c, glow.unwrap_or(0))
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
        // Each corner is built once: a quad has four, the two triangles share two of them.
        let (c00, c10, c11, c01) = (
            corner(0.0, 0.0),
            corner(1.0, 0.0),
            corner(1.0, 1.0),
            corner(0.0, 1.0),
        );
        if level(0, 0) + level(1, 1) >= level(1, 0) + level(0, 1) {
            out.extend_from_slice(&[c00, c10, c11, c00, c11, c01]);
        } else {
            out.extend_from_slice(&[c10, c11, c01, c10, c01, c00]);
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
            push_shape_face(&mut out, origin, cell, f, light);
        }
    }
    let solid = out.len() as u32;
    // The leaf block's own face stays drawn under the cards (ordinary holes), so Fancy shows the leaf cube like Fast
    // with the cards on top (Nate, 10 Dec). TERRANE_LEAF_HIDE_FACE=1 brings back the old hidden face near the eye.
    let outer_mode = if cards && std::env::var("TERRANE_LEAF_HIDE_FACE").as_deref() == Ok("1") {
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
    // Order matters for the leaf-range trim (gpu_cull.wgsl): faces, then cards, then inner planes, so a far chunk
    // draws only a prefix of its leaf range.
    let far = out.len() as u32;
    if cards {
        for &q in &mesh.cutout {
            push_cards(&mut out, q, origin, cell, color_of);
        }
    }
    let mid = out.len() as u32;
    if near {
        for &q in &mesh.inner {
            emit(&mut out, q, LEAF_INNER, 0.0, 0.0);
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
            // Shells (legacy) are drawn to 110 blocks: no trim then.
            far: if shells { total } else { far },
            mid: if shells { total } else { mid },
            dry: false,
        },
        fringe_words,
    )
}

/// The biome grass colour (packed 0xBBGGRR) at the centre of a solid quad's face, as the grass tops take it.
///
/// The sample is taken in the spilling neighbour's cell (the side or corner the `mask` names), not the receiving
/// block's, so the fringe carries the grass colour of the grass it comes from.
fn quad_tint(ground: &mut ground_color::GroundColor, q: u64, mask: u8) -> u32 {
    use terrane_core::blend::{
        spill_axes, CORNER_NXNZ, CORNER_NXPZ, CORNER_PXNZ, CORNER_PXPZ, SIDE_NX, SIDE_NZ, SIDE_PX,
        SIDE_PZ,
    };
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
    // Which way the spilling neighbour lies, along the blend's two axes (sides win over corners).
    let m = mask;
    let su: f32 =
        if m & (SIDE_PX | CORNER_PXPZ | CORNER_PXNZ) != 0 && m & SIDE_PX != 0 || m & SIDE_PX != 0 {
            1.0
        } else if m & SIDE_NX != 0 {
            -1.0
        } else if m & (CORNER_PXPZ | CORNER_PXNZ) != 0 {
            1.0
        } else if m & (CORNER_NXPZ | CORNER_NXNZ) != 0 {
            -1.0
        } else {
            0.0
        };
    let sv: f32 = if m & SIDE_PZ != 0 {
        1.0
    } else if m & SIDE_NZ != 0 {
        -1.0
    } else if m & (CORNER_PXPZ | CORNER_NXPZ) != 0 {
        1.0
    } else if m & (CORNER_PXNZ | CORNER_NXNZ) != 0 {
        -1.0
    } else {
        0.0
    };
    let (ua, va) = spill_axes(d);
    // Half a cell past the quad's own edge, so the sample lands in the neighbouring cell.
    let reach = |ax: usize| {
        if ax == u {
            w * 0.5 + 0.5
        } else {
            h * 0.5 + 0.5
        }
    };
    if su != 0.0 {
        base[ua] += su * reach(ua);
    }
    if sv != 0.0 {
        base[va] += sv * reach(va);
    }
    // The same bytes a plain grass top takes in `expand` (`tinted`), so the blended edge matches it.
    let c = tinted(ground.corner_rgb(base));
    c[0] as u32 | (c[1] as u32) << 8 | (c[2] as u32) << 16
}

/// Leaf cards for one merged leaf rectangle: `CARDS_PER_CELL` quads per cell, each placed and tilted from the cell's
/// block coordinates (see `unit_hash`), so they fan out past the cell's edges and the cube outline is lost. Corners
/// are in block units and the shader cuts the holes, as on leaf faces. The colour is the leaf's own flat palette colour and the season mode is the
/// same, so a card matches the biome's leaves. Cards are double-sided (the leaf pipeline draws without culling).
/// Stores a card's 9-bit thinning key in the three lowest mantissa bits of each coordinate (a shift of at most 7 ulp,
/// about 0.0002 blocks at 256). `vs_main` reads it back, so which far cards thin does not depend on where the chunk
/// sits in the pool or on the vertex layout (it used `vertex_index`, which differed between layouts).
fn card_key_bits(p: [f32; 3], key: u32) -> [f32; 3] {
    let f = |v: f32, bits: u32| f32::from_bits((v.to_bits() & !7) | (bits & 7));
    [f(p[0], key), f(p[1], key >> 3), f(p[2], key >> 6)]
}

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
    let block = ((q >> 32) & 0xffff) as usize;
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
    let alpha = face as u8 | ((if soft { LEAF_CARD_SOFT } else { LEAF_CARD }) << 3) | (3 << 6);
    // Odd cards carry occlusion level 2 instead of 3: vs_main reads that as "extra card" (cards have no occlusion
    // anyway) and drops it past about 24 blocks, so far crowns draw half the cards (perf pass 2, 10 Dec).
    let extra = alpha & !(1 << 6);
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
                let du = (unit_hash(key, salt) - 0.5) * 0.9;
                let dv = (unit_hash(key, salt + 1) - 0.5) * 0.9;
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
                // The card's thinning key, 9 bits (`card_key_bits`), the same for all its corners and for any layout.
                let thin = (unit_hash(key, salt + 3) * 512.0) as u32 & 511;
                for ix in [0usize, 1, 2, 0, 2, 3] {
                    let p = corner[ix];
                    out.push(Vertex {
                        pos: card_key_bits(
                            [
                                origin[0] + p[0] * cell,
                                origin[1] + p[1] * cell,
                                origin[2] + p[2] * cell,
                            ],
                            thin,
                        ),
                        color: {
                            let t = tinted(rgb);
                            [
                                t[0],
                                t[1],
                                (t[2] & !3) | seasonal,
                                if k % 2 == 1 { extra } else { alpha },
                            ]
                        },
                    });
                }
            }
        }
    }
}

/// The colour bytes of a vertex that carries its own colour (tint mode): the low bit of green is set, so the shader
/// knows to use the colour as it is. At most 1/255 off the colour.
/// One rectangle of a shaped block's face (see `terrane_core::mesh::ShapeFace`). It takes the block's id, so the
/// shader draws its art from the world position, as it does for a full face. Block light is baked at each corner
/// (`shape_light`). Its
/// occlusion level at each corner is the cell face's four corner levels (`ShapeFace::ao`) weighed by where the corner
/// sits in the cell, so a stair's tread darkens where it meets a wall and an open one stays as bright as before.
fn push_shape_face(
    out: &mut Vec<Vertex>,
    origin: [f32; 3],
    cell: f32,
    f: &terrane_core::mesh::ShapeFace,
    light: Option<&[u8]>,
) {
    let block = f.block as usize;
    let d = usize::from(f.face / 2);
    let (u, v) = ((d + 1) % 3, (d + 2) % 3);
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
        let rgb = by_id(f.block, light.map_or(0, |l| shape_light(l, f, p[u], p[v])));
        Vertex {
            pos: [
                origin[0] + p[0] * cell,
                origin[1] + p[1] * cell,
                origin[2] + p[2] * cell,
            ],
            color: [
                rgb[0],
                rgb[1],
                (rgb[2] & !3) | seasonal,
                f.face | (shape_level(f, p[u], p[v], f.cell, u, v) << 6),
            ],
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

/// Block light at a point on a shaped face (`pu`, `pv` are its cell-space coordinates on the face's two axes).
/// The air side of a face on the cell's edge is the neighbour cell; a face inside the cell (a step's tread or
/// riser) reads the block's own cell, which the flood fill lights since a shaped block does not stop light. The
/// cell face's four corner levels are smoothed like a full face's and blended by the point's place in the cell,
/// so a stair meets the blocks beside it without a seam and a solid block (level 0) passes nothing through.
pub(crate) fn shape_light(light: &[u8], f: &terrane_core::mesh::ShapeFace, pu: f32, pv: f32) -> u8 {
    let d = usize::from(f.face / 2);
    let (u, v) = ((d + 1) % 3, (d + 2) % 3);
    let cell = f.cell.map(i32::from);
    let front = cell[d]
        + match (f.face % 2, f.at) {
            (0, 16) => 1,
            (1, 0) => -1,
            _ => 0,
        };
    let at = |a: i32, b: i32| {
        let near = |du: i32, dv: i32| {
            let mut c = [0i32; 3];
            c[u] = cell[u] + a + du;
            c[v] = cell[v] + b + dv;
            c[d] = front;
            c
        };
        f32::from(terrane_core::light::corner_level(
            light,
            [near(-1, -1), near(0, -1), near(-1, 0), near(0, 0)],
        ))
    };
    let fu = (pu - cell[u] as f32).clamp(0.0, 1.0);
    let fv = (pv - cell[v] as f32).clamp(0.0, 1.0);
    let low = at(0, 0) * (1.0 - fu) + at(1, 0) * fu;
    let high = at(0, 1) * (1.0 - fu) + at(1, 1) * fu;
    (low * (1.0 - fv) + high * fv).round() as u8
}

/// The occlusion level (0 dark to 3 open) at a point on a shaped face: the cell face's four corner levels, blended by
/// the point's place in the cell and rounded. `pu` and `pv` are the point's cell-space coordinates on the face's
/// two axes.
fn shape_level(
    f: &terrane_core::mesh::ShapeFace,
    pu: f32,
    pv: f32,
    cell: [u8; 3],
    u: usize,
    v: usize,
) -> u8 {
    if f.ao == 0xFF {
        return 3;
    }
    let (fu, fv) = (
        (pu - f32::from(cell[u])).clamp(0.0, 1.0),
        (pv - f32::from(cell[v])).clamp(0.0, 1.0),
    );
    let lv = |c: usize| f32::from((f.ao >> (2 * c)) & 3);
    let low = lv(0) * (1.0 - fu) + lv(1) * fu;
    let high = lv(2) * (1.0 - fu) + lv(3) * fu;
    (low * (1.0 - fv) + high * fv).round() as u8
}

pub(crate) fn tinted(rgb: [u8; 3]) -> [u8; 3] {
    tinted_lit(rgb, 0)
}

/// `tinted` with a baked block light level (0 to LIGHT_MAX) in the colour's low bits: red's bits 0-1 hold the level's
/// low two bits and green's bits 1-2 its high two (green's bit 0 is the tint flag). The colour moves at most 3/255 in
/// red and 6/255 in green, under the per-block brightness jitter. The shader adds the light (atmosphere.wgsl
/// `block_light`), the same as for an art-mode vertex, so ground and blocks share one pool.
pub(crate) fn tinted_lit(rgb: [u8; 3], level: u8) -> [u8; 3] {
    let l = level.min(terrane_core::light::LIGHT_MAX);
    [
        (rgb[0] & !3) | (l & 3),
        (rgb[1] & !7) | ((l >> 2) << 1) | 1,
        rgb[2],
    ]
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
/// Whether block light is baked into the vertex colours: on by default (light overhaul, 17 Dec 2026), so every light
/// source lights the world through the flood fill (`terrane_core::light`), walls stop it, and the shader skips the
/// per-pixel lantern search on blocks. `TERRANE_BLOCK_LIGHT=0` (or `TERRANE_LIGHTING=old`) brings back the
/// per-pixel lantern path of the 16 nearest lanterns for an A/B.
pub(crate) fn block_light_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        !crate::look::old_lighting()
            && crate::look::on_unless_off(std::env::var("TERRANE_BLOCK_LIGHT").ok().as_deref())
    })
}

/// How strongly a full-bright cell warms and brightens its colour. Multiplies the albedo, so it never darkens.
const BAKE_GAIN: f32 = 1.2;

/// A vertex colour brightened by block light `level` (0 to LIGHT_MAX). Warm: red rises most, blue least.
pub(crate) fn lit(rgb: [u8; 3], level: u8) -> [u8; 3] {
    let f = level as f32 / terrane_core::light::LIGHT_MAX as f32;
    const WARM: [f32; 3] = [1.0, 0.74, 0.5];
    std::array::from_fn(|k| (rgb[k] as f32 * (1.0 + BAKE_GAIN * f * WARM[k])).min(255.0) as u8)
}

/// Splits the merged solid quads whose baked light is not the same at every cell corner back into single cells, so a
/// light's pool shows on a floor the greedy mesher merged into one big rectangle (a merged quad only carries light at
/// its four corners). `fringe` is the mesh's per-quad fringe word list, kept in step: a split quad's cells each take
/// its word. A quad with a ground-blend fringe is left whole (its fringe belongs to the quad's outer edges). Quads
/// with even light everywhere stay merged, so only the faces inside a pool cost more.
pub(crate) fn split_lit(quads: &mut Vec<u64>, fringe: &mut Vec<u64>, light: &[u8]) {
    let mut q_out = Vec::with_capacity(quads.len());
    let mut f_out = Vec::with_capacity(fringe.len());
    let has_fringe = fringe.len() == quads.len();
    for (i, &q) in quads.iter().enumerate() {
        let fr = if has_fringe { fringe[i] } else { 0 };
        let (w, h) = (((q >> 18) & 31) + 1, ((q >> 23) & 31) + 1);
        let keep = |q_out: &mut Vec<u64>, f_out: &mut Vec<u64>, q: u64| {
            q_out.push(q);
            if has_fringe {
                f_out.push(fr);
            }
        };
        if (w == 1 && h == 1) || fr & 255 != 0 {
            keep(&mut q_out, &mut f_out, q);
            continue;
        }
        let face = ((q >> 28) & 7) as usize;
        let d = face / 2;
        let (u, v) = ((d + 1) % 3, (d + 2) % 3);
        let plus = face % 2 == 0;
        let cell = [q & 63, (q >> 6) & 63, (q >> 12) & 63];
        let mut base = cell.map(|c| c as f32);
        if plus {
            base[d] += 1.0;
        }
        let at = |a: u64, b: u64| {
            corner_light(
                light,
                base,
                u,
                v,
                d,
                plus,
                base[u] + a as f32,
                base[v] + b as f32,
            )
        };
        let (wu, hu) = (w as usize, h as usize);
        let grid: Vec<u8> = (0..=h)
            .flat_map(|b| (0..=w).map(move |a| (a, b)))
            .map(|(a, b)| at(a, b))
            .collect();
        let first = grid[0];
        if grid.iter().all(|&l| l == first) {
            keep(&mut q_out, &mut f_out, q);
            continue;
        }
        // Re-merge inside the quad: a cell whose four corners share one level joins its neighbours of the same
        // level into rectangles (the dark rim and the bright core of a pool stay large), and only the cells the
        // light changes across are drawn one by one. Bits 0-17 hold the cell, 18-22 the width less one (along u),
        // 23-27 the height less one (along v).
        let flat = |a: usize, b: usize| -> Option<u8> {
            let g = |a: usize, b: usize| grid[a + b * (wu + 1)];
            let l = g(a, b);
            (g(a + 1, b) == l && g(a, b + 1) == l && g(a + 1, b + 1) == l).then_some(l)
        };
        let rest = q & !((1u64 << 28) - 1);
        let mut used = vec![false; wu * hu];
        for b in 0..hu {
            for a in 0..wu {
                if used[a + b * wu] {
                    continue;
                }
                let (mut rw, mut rh) = (1, 1);
                if let Some(l) = flat(a, b) {
                    let same = |x: usize, y: usize, used: &[bool]| {
                        !used[x + y * wu] && flat(x, y) == Some(l)
                    };
                    while a + rw < wu && same(a + rw, b, &used) {
                        rw += 1;
                    }
                    while b + rh < hu && (a..a + rw).all(|x| same(x, b + rh, &used)) {
                        rh += 1;
                    }
                }
                for y in b..b + rh {
                    for x in a..a + rw {
                        used[x + y * wu] = true;
                    }
                }
                let mut c = cell;
                c[u] += a as u64;
                c[v] += b as u64;
                let size = ((rw as u64 - 1) << 18) | ((rh as u64 - 1) << 23);
                keep(
                    &mut q_out,
                    &mut f_out,
                    rest | size | c[0] | c[1] << 6 | c[2] << 12,
                );
            }
        }
    }
    *quads = q_out;
    if has_fringe {
        *fringe = f_out;
    }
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
mod id_tests {
    /// A quad carries its block id in bits 32-47 (`terrane_core::mesh::pack`). Reading only the low byte drew every
    /// block past id 255 (diorite, calcite, wool) with the art of the block 256 below it (logs, planks).
    #[test]
    fn quads_are_read_with_the_whole_block_id() {
        let src = include_str!("mesh.rs");
        let bad = ["(q >> 32) &", " 255) as usize"].concat();
        assert!(!src.contains(&bad), "a quad's block id is cut to one byte");
        // The vertex keeps all 16 bits: red the low byte, green bits 5-6 and blue bits 2-7 the high byte.
        for id in [5u16, 255, 256, 412, 555, 4095] {
            let [r, g, b] = super::by_id(id, 3);
            let hi = ((g >> 5) & 3) as u16 | (((b >> 2) & 63) as u16) << 2;
            assert_eq!(r as u16 + hi * 256, id);
        }
    }
}

#[cfg(test)]
mod light_tests {
    use super::{lit, tinted_lit};

    /// The shader's decode of a tint-mode level (shader.wgsl `vs_main`).
    fn level_of(c: [u8; 3]) -> u8 {
        (c[0] & 3) | (((c[1] >> 1) & 3) << 2)
    }

    #[test]
    fn a_merged_floor_splits_where_its_light_varies() {
        use terrane_core::light::{flood, PADDED_LEN};
        use terrane_core::mesh::{pidx, P};
        // A lantern above the middle of a 4 by 4 top face (face 2, +y) at cell y = 10: the face's light varies, so it
        // becomes 16 cells; the same face far from any light stays one quad.
        let mut blocks = vec![0 as terrane_core::block::BlockId; PADDED_LEN];
        let c = P / 2;
        blocks[pidx(c + 1, 12, c + 1)] =
            terrane_core::block::Block::Lantern as terrane_core::block::BlockId;
        let mut light = vec![0u8; PADDED_LEN];
        flood(&blocks, &mut light);
        let quad =
            |x: u64, y: u64, z: u64| x | y << 6 | z << 12 | 3 << 18 | 3 << 23 | 2 << 28 | 4 << 32;
        let (cx, cz) = ((c - 2) as u64, (c - 2) as u64);
        let mut quads = vec![quad(cx, 10, cz), quad(0, 1, 0)];
        let mut fringe = vec![0u64, 7];
        super::split_lit(&mut quads, &mut fringe, &light);
        assert_eq!(quads.len(), 17, "16 lit cells and the dark quad");
        assert_eq!(fringe.len(), 17);
        assert_eq!(fringe[16], 7, "the fringe word follows its quad");
        assert!(
            quads[..16].iter().all(|q| (q >> 18) & 1023 == 0),
            "single cells"
        );
        assert!(
            quads[..16].iter().all(|q| q >> 28 == 2 | 4 << 4),
            "face and block kept"
        );
    }

    #[test]
    fn a_wide_floor_splits_only_where_the_light_changes_and_covers_every_cell_once() {
        use terrane_core::light::{flood, PADDED_LEN};
        use terrane_core::mesh::{pidx, P};
        // A 32 by 32 top face at y = 10 with a lantern near one corner: the far, dark part and the cells under the
        // brightest level stay merged, and the pieces tile the face exactly.
        let mut blocks = vec![0 as terrane_core::block::BlockId; PADDED_LEN];
        blocks[pidx(4, 12, 4)] =
            terrane_core::block::Block::Lantern as terrane_core::block::BlockId;
        let mut light = vec![0u8; PADDED_LEN];
        flood(&blocks, &mut light);
        let q = 31u64 << 18 | 31 << 23 | 2 << 28 | 4 << 32 | 10 << 6;
        let mut quads = vec![q];
        let mut fringe = Vec::new();
        super::split_lit(&mut quads, &mut fringe, &light);
        assert!(quads.len() > 1, "the light varies, so the face splits");
        assert!(
            quads.len() < 32 * 32 / 4,
            "but far fewer pieces than cells: {}",
            quads.len()
        );
        let mut seen = [[0u8; 32]; 32];
        for p in &quads {
            let (x, z) = ((p & 63) as usize, ((p >> 12) & 63) as usize);
            let (w, h) = (((p >> 18) & 31) as usize + 1, ((p >> 23) & 31) as usize + 1);
            assert_eq!((p >> 6) & 63, 10);
            // Face 2 (+y): u is z, v is x.
            for a in 0..w {
                for b in 0..h {
                    seen[x + b][z + a] += 1;
                }
            }
        }
        assert!(
            seen.iter().flatten().all(|&n| n == 1),
            "every cell drawn once"
        );
    }

    #[test]
    fn a_tinted_vertex_carries_its_level_and_keeps_its_colour() {
        let rgb = [201, 157, 88];
        for level in 0..=15u8 {
            let c = tinted_lit(rgb, level);
            assert_eq!(level_of(c), level);
            assert_eq!(c[1] & 1, 1, "tint flag");
            assert!(rgb[0].abs_diff(c[0]) <= 3 && rgb[1].abs_diff(c[1]) <= 7 && c[2] == rgb[2]);
        }
        assert_eq!(level_of(tinted_lit(rgb, 99)), 15, "clamped");
    }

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
    terrane_core::block::is_seasonal_marked(block as terrane_core::block::BlockId)
        || [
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

#[cfg(test)]
mod shape_light_tests {
    use super::shape_light;
    use terrane_core::mesh::{pidx, ShapeFace, P};

    fn face(face: u8, at: u8) -> ShapeFace {
        ShapeFace {
            cell: [5, 5, 5],
            face,
            at,
            rect: [0, 0, 16, 16],
            block: 1,
            ao: 0xFF,
        }
    }

    /// Light of 10 everywhere on one side of the plane x = 5 (chunk cells), 0 on the other.
    fn half(lit: impl Fn(i32) -> bool) -> Vec<u8> {
        let mut l = vec![0u8; P * P * P];
        for y in 0..P {
            for z in 0..P {
                for x in 0..P {
                    if lit(x as i32 - 1) {
                        l[pidx(x, y, z)] = 10;
                    }
                }
            }
        }
        l
    }

    #[test]
    fn a_face_on_the_cell_edge_takes_the_neighbour_and_an_inner_one_its_own_cell() {
        // +x face on the edge: lit by the cell at x = 6 only.
        let beyond = half(|x| x == 6);
        assert_eq!(shape_light(&beyond, &face(0, 16), 5.5, 5.5), 10);
        assert_eq!(shape_light(&beyond, &face(0, 8), 5.5, 5.5), 0);
        // A step's inner face, either way round, reads the block's own cell.
        let own = half(|x| x == 5);
        assert_eq!(shape_light(&own, &face(0, 8), 5.5, 5.5), 10);
        assert_eq!(shape_light(&own, &face(1, 8), 5.5, 5.5), 10);
        // -x face on the edge: the cell at x = 4.
        assert_eq!(shape_light(&half(|x| x == 4), &face(1, 0), 5.5, 5.5), 10);
    }

    #[test]
    fn light_behind_a_wall_does_not_reach_a_shaped_face() {
        // The wall is the unlit cell at x = 6; the light is beyond it.
        let l = half(|x| x >= 7);
        for (pu, pv) in [(5.0, 5.0), (5.5, 5.5), (6.0, 6.0)] {
            assert_eq!(shape_light(&l, &face(0, 16), pu, pv), 0);
        }
    }
}
