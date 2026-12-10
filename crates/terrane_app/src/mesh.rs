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
/// with fins: dense, few holes, like the bushy packs' solid cube), 6 unused, 7 a bushy fin (see `push_fins`).
/// Alpha mode for a seam wall: the shader reads it and shades the face as ground (shader.wgsl `fs_main`).
const SEAM_WALL_MODE: u8 = 6;
/// Mode of a side face of a bottom slab: the shader hangs the turf fringe from the slab's top edge (shader.wgsl `low`).
const SLAB_SIDE_MODE: u8 = 7;
const LEAF_HOLES: u8 = 1;
const LEAF_INNER: u8 = 2;
const LEAF_SHELL: u8 = 3;
const LEAF_SHELL2: u8 = 4;
const LEAF_BLOCK: u8 = 5;
/// A bushy fin (`push_fins`): the shader thins it toward its outer edge, as the packs' ragged "bush" texture does.
const LEAF_FIN: u8 = 7;

/// Bushy fins on the finest ring at leaf quality 2 and up (the default). `TERRANE_LEAF_FINS=0` turns them off for an
/// A/B: the leaf faces then keep the plain holes of quality 1. Read once.
pub(crate) fn fins_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("TERRANE_LEAF_FINS").as_deref() != Ok("0"))
}

/// A deterministic 0..1 value from a block's world coordinates and a salt, so a cell gets the same fins from every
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
    // Holes apply at every level. On the finest ring, quality 2 and up draws bushy fins for every exposed leaf cell
    // (see `push_fins`) and draws the leaf block's own face dense (`fs_leaf`, kind 5). Quality 3 adds
    // the inner faces and flat shells only with TERRANE_LEAF_FINS=0: with fins they made Fancy leaves read as solid
    // walls between leaf blocks (Nate, 10 Dec). The coarser rings keep the holed faces.
    // `leaf` is the leaf quality: 0 solid, 1 holes, 2 fins, 3 adds inner faces and shells.
    let cards = pos.lod == 0 && leaf >= 2;
    // The shells are copies of the leaf face pushed 0.3 and 0.6 block out: with fins they made the canopy look
    // fat and flat (Nate, 10 Dec), so they only come back with TERRANE_LEAF_FINS=0.
    let shells = pos.lod == 0 && leaf >= 3 && !fins_on();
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
    let bushy = cards && fins_on();
    let outer_mode = if bushy {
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
        // No tufts under the canopy (faces looking down): they are rarely seen and cost as much as any other.
        for &q in mesh.cutout.iter().filter(|&&q| (q >> 28) & 7 != 3) {
            push_fins(&mut out, q, origin, cell, color_of);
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

/// How far a tuft sits off its face before it is hinged (Bushy Leaves Enhanced: 1.75/16 block).
const TUFT_LIFT: f32 = 0.109;

/// Leaf tufts for one merged leaf rectangle, after Bushy Leaves Enhanced (Doomed_Artemis, MIT; models
/// `broad_0..2` etc. in github.com/DoomedArtemis/ResourcePacksManager). That pack keeps the full leaf cube and gives each
/// face two tufts. A tuft is a panel about 11/16 block square plus a 2/16 strip along one edge (so its outline is
/// stepped, not square), set 1.75/16 off the face and hinged 45 degrees about a line on the face, one tuft about each
/// of the face's two axes. Half of each panel dips into the block and half sticks out, so the face gets loose leafy
/// flaps instead of a flat copy of itself. Each face here takes two tufts with its own random spot, size (0.55 to
/// 0.75), hinge angle (30 to 55 degrees, either way) and strip side, from the cell's world coordinates (`unit_hash`),
/// so every chunk and load order gives the same tufts and no two cells match. Colour and season are the leaf's own;
/// the shader cuts the holes and thins each tuft toward its tip (`fs_leaf`, kind 7). Double-sided, as in the pack.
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

    // Each tuft takes its own shade of the leaf colour (0.86 to 1.08), warmer when lighter and cooler when darker,
    // as the leaf texels do, so a canopy reads as many leaf clusters catching the light differently.
    let shade = |k: f32| {
        let f = |c: u8, m: f32| (c as f32 * k * m).round().clamp(0.0, 255.0) as u8;
        let c = tinted([
            f(rgb[0], 1.0 + 0.3 * (k - 1.0)),
            f(rgb[1], 1.0),
            f(rgb[2], 1.0 - 0.5 * (k - 1.0)),
        ]);
        [c[0], c[1], (c[2] & !3) | seasonal, alpha]
    };
    let mut push = |corner: [[f32; 3]; 4], color: [u8; 4]| {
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
            let rnd = |salt: u32| unit_hash(key, salt + 16 * face as u32);
            // A quad from its centre and two half-extent vectors.
            let mut quad = |c: [f32; 3], a: [f32; 3], b: [f32; 3], color: [u8; 4]| {
                let at = |sa: f32, sb: f32| {
                    [
                        c[0] + sa * a[0] + sb * b[0],
                        c[1] + sa * a[1] + sb * b[1],
                        c[2] + sa * a[2] + sb * b[2],
                    ]
                };
                push(
                    [at(-1.0, -1.0), at(1.0, -1.0), at(1.0, 1.0), at(-1.0, 1.0)],
                    color,
                );
            };
            // Face-local frame: n out of the face, the two face axes u and v.
            let mut n = [0.0f32; 3];
            n[d] = sign;
            let mut eu = [0.0f32; 3];
            eu[u] = 1.0;
            let mut ev = [0.0f32; 3];
            ev[v] = 1.0;
            // The face's centre.
            let fc = [cc[0] + n[0] * 0.5, cc[1] + n[1] * 0.5, cc[2] + n[2] * 0.5];
            for k in 0..2u32 {
                // Tuft k hinges about the face's v axis (k 0) or u axis (k 1), as the pack's pair does.
                let (hinge, across) = if k == 0 { (ev, eu) } else { (eu, ev) };
                let size = 0.55 + 0.20 * rnd(130 + k);
                let half = 0.5 * size;
                // The hinge line's spot on the face, kept inside it.
                let ph = (rnd(132 + k) - 0.5) * (1.0 - size);
                let pa = (rnd(134 + k) - 0.5) * 0.5;
                let angle = (30.0 + 25.0 * rnd(136 + k))
                    * DEG
                    * if rnd(138 + k) < 0.5 { 1.0 } else { -1.0 };
                let (sa, ca) = angle.sin_cos();
                // The panel's direction across the hinge, tilted out of the face, and its lift (1.75/16).
                let tilt = [
                    across[0] * ca + n[0] * sa,
                    across[1] * ca + n[1] * sa,
                    across[2] * ca + n[2] * sa,
                ];
                let lift = TUFT_LIFT;
                let pivot = [
                    fc[0] + hinge[0] * ph + across[0] * pa + n[0] * lift,
                    fc[1] + hinge[1] * ph + across[1] * pa + n[1] * lift,
                    fc[2] + hinge[2] * ph + across[2] * pa + n[2] * lift,
                ];
                let ha = [hinge[0] * half, hinge[1] * half, hinge[2] * half];
                let ta = [tilt[0] * half, tilt[1] * half, tilt[2] * half];
                let col = shade(0.86 + 0.22 * rnd(150 + k));
                quad(pivot, ha, ta, col);
                // Only the first tuft takes a strip: three quads a face instead of four, and one stepped edge is
                // enough to break the square outline.
                if k == 1 {
                    continue;
                }
                // The strip: 2/16 wide along one hinge-side edge, 0.6 of the panel long, so the outline steps.
                let es = if rnd(140 + k) < 0.5 { 1.0 } else { -1.0 };
                let sw = 0.0625;
                let sl = 0.6 * half;
                let off = es * (half + sw);
                let shift = (rnd(142 + k) - 0.5) * (half - sl);
                let sc = [
                    pivot[0] + hinge[0] * off + tilt[0] * shift,
                    pivot[1] + hinge[1] * off + tilt[1] * shift,
                    pivot[2] + hinge[2] * off + tilt[2] * shift,
                ];
                quad(
                    sc,
                    [hinge[0] * sw, hinge[1] * sw, hinge[2] * sw],
                    [tilt[0] * sl, tilt[1] * sl, tilt[2] * sl],
                    col,
                );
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
