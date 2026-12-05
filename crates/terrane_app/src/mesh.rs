//! Turns the mesher's quads into the vertices the GPU draws. The world worker calls `expand`
//! for every chunk it meshes; the renderer reads the `Vertex` layout that `pool` expects.
use crate::ground_color;
use crate::pool::{self, Ranges};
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
/// 3 a bushy shell standing off the face, 4 a second, sparser shell farther out, 5 a volumetric leaf face
/// (a cloud of voxels inside the block, near rings), 6 a volumetric inner face (the same, between two leaves).
const LEAF_HOLES: u8 = 1;
const LEAF_INNER: u8 = 2;
const LEAF_SHELL: u8 = 3;
const LEAF_SHELL2: u8 = 4;
const LEAF_VOLUME: u8 = 5;
const LEAF_VOLUME_INNER: u8 = 6;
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

/// World positions of a chunk's lanterns, at the centre of each block. Only the finest level keeps them:
/// coarser levels sample blocks at cell centres, so their lanterns are not where the blocks stand.
pub(crate) fn lamp_points(pos: ChunkPos, lamps: &[[u8; 3]]) -> Vec<[f32; 3]> {
    if pos.lod != 0 {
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
    color_of: fn(u8) -> [u8; 3],
) -> (Vec<Vertex>, Ranges) {
    let cell = pos.cell() as f32;
    let (ox, oy, oz) = pos.origin();
    let origin = [ox as f32, oy as f32, oz as f32];
    // Holes apply at every level. The finest ring gets volumetric leaves at quality 2 and up: each leaf block is a
    // cloud drawn inside its own cube (see `fs_leaf`), so its outer and inner faces are the only leaf geometry. Shells
    // are the flat panels this replaces, so they stay only at quality 3 (fancy), which also keeps them off the
    // coarser rings.
    // `leaf` is the leaf quality: 0 solid, 1 holes, 2 volumetric leaves, 3 adds the flat shells as well.
    let volume = pos.lod == 0 && leaf >= 2;
    let shells = pos.lod == 0 && leaf >= 3;
    let mut out = Vec::with_capacity((mesh.quads.len() + mesh.cutout.len() * 2) * 6);
    let mut ground = ground_color::GroundColor::new(gen, pos);
    // One rectangle as two triangles. `mode` 0 is a plain face; `out_by` pushes it out along its normal and
    // `grow` widens it on all sides (both in blocks, for bushy shells). The colour is taken at the face's
    // own corners, so shells match the leaf blocks and the biome blend exactly.
    let mut emit = |out: &mut Vec<Vertex>, q: u64, mode: u8, out_by: f32, grow: f32| {
        let mut base = [
            (q & 63) as f32,
            ((q >> 6) & 63) as f32,
            ((q >> 12) & 63) as f32,
        ];
        let (w, h) = ((((q >> 18) & 31) + 1) as f32, (((q >> 23) & 31) + 1) as f32);
        let face = ((q >> 28) & 7) as usize;
        let block = ((q >> 32) & 255) as usize;
        // Occlusion key from the mesher: two bits per corner, corner index ca + 2 cb (see mesh::ao in terrane_core).
        let key = ((q >> 48) & 255) as u8;
        let d = face / 2;
        let (u, v) = ((d + 1) % 3, (d + 2) % 3);
        let sign = if face % 2 == 0 { 1.0 } else { -1.0 };
        if face % 2 == 0 {
            base[d] += 1.0;
        }
        let rgb = color_of(block as u8);
        let grass = ground_color::is_blended(block);
        // Bits 6-7 of the alpha byte: 1 follows the seasons, 2 takes snow in winter only (atmosphere.wgsl).
        let seasonal = season_mode(block);
        let mut corner = |a: f32, b: f32| {
            let mut p = base;
            p[u] += w * a;
            p[v] += h * b;
            let rgb = if grass { ground.corner_rgb(p) } else { rgb };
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
    let solid = out.len() as u32;
    let outer_mode = if volume {
        LEAF_VOLUME
    } else if leaf >= 1 {
        LEAF_HOLES
    } else {
        0
    };
    for &q in &mesh.cutout {
        emit(&mut out, q, outer_mode, 0.0, 0.0);
    }
    let shadow = out.len() as u32;
    let inner_mode = if volume {
        LEAF_VOLUME_INNER
    } else {
        LEAF_INNER
    };
    for &q in &mesh.inner {
        emit(&mut out, q, inner_mode, 0.0, 0.0);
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
    )
}

/// How a block takes the seasons: 1 for green grass (meadow, forest, pine wood and marsh) and the leaves of the
/// oak and birch (full recolour); 2 for blocks that keep their colour all year but take snow in winter (the
/// autumn wood, steppe grass and wheat, worn village grass, pine and willow needles); 0 for everything else
/// (desert, beach, palms, stone, buildings).
fn season_mode(block: usize) -> u8 {
    use terrane_core::block::Block as B;
    if follows_seasons(block) {
        return 1;
    }
    let winter_only = [
        B::OliveGrass,
        B::OliveLight,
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
