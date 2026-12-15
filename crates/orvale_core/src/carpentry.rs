//! Carpentry: the slabs and fences of the block table (`blocks::SLABS`, `blocks::FENCES`).
//!
//! **Slabs** are half-height cubes: a bottom and a top state for each block in `blocks::SLABS`, so a slab can sit on
//! the floor of its cell or hang from the ceiling. A third state, the double slab, is the full block itself: a slab
//! placed onto a slab of the same kind (the other half of the cell) turns the cell back into the base block. The
//! mesher draws slabs (`terrane_core::mesh`, the faces are cut at the half), so they take the base block's art, its
//! biome colour and its seasons: a grass slab is the grass of its biome. A slab holds nothing up and needs nothing
//! under it. The bottom slab is the item (what the bag holds, what a break drops).
//!
//! **Walls** are the stone twin of the fences: one block id per stone (`blocks::WALLS`), drawn the same way (a post and
//! an arm toward each neighbour that joins it) and joining fences, walls and whole solid cubes. A wall is a thicker,
//! lower stone post and arm; it collides like a fence. Every table here is indexed by "joiner": the fences first, then
//! the walls.
//!
//! **Fences** are one block id per wood. What a fence looks like depends on what stands beside it, so it is drawn as
//! a post plus a rail prop toward each neighbour that joins it: a fence or a whole solid cube to the east, west, south
//! or north, and a fence on a diagonal (a rail running corner to corner) when neither cell between the two is a
//! fence already. The post and every rail are fine-voxel sprites on the 16 grid (`models::GRID`); the wood colours are
//! the plank's own palette (`block_art`). The body collides with a post a little wider than it is drawn and
//! 1.5 blocks tall, so a fence cannot be stepped or jumped over.
//!
//! The engine's part is generic (`terrane_core::block` slabs and colliders, `terrane_core::model` states): nothing
//! there names a block.
use crate::blocks::{self, FENCES, POLISH_SLABS, SLABS, TERRAIN2_SLABS, TERRAIN_SLABS, WALLS};

/// Every slab the engine knows: the carpentry set, the two terrain sets', then the dressed stones'.
fn all_slabs() -> impl Iterator<Item = &'static (&'static str, &'static str, &'static str)> {
    SLABS
        .iter()
        .chain(TERRAIN_SLABS.iter())
        .chain(TERRAIN2_SLABS.iter())
        .chain(POLISH_SLABS.iter())
}
use crate::models::GRID;
use terrane_core::block::BlockId;
use terrane_core::{
    block::{is_leaf, is_water, mark_slab_block, SlabHalf, GLASS},
    fine::{Prop, Voxel},
    model::{Attach, StateDef},
};

type Rgb = [u8; 3];

/// The pieces of a fence's drawing, in the order of `FENCE_SPRITES` rows: the post, four rails (east, west, south,
/// north) and four diagonal rails (north-east, south-east, south-west, north-west; `(dx, dz)` of (1,-1), (1,1),
/// (-1,1), (-1,-1)).
pub const PIECES: usize = 9;
const POST: usize = 0;
const RAILS: [([i32; 2], usize); 4] = [([1, 0], 1), ([-1, 0], 2), ([0, 1], 3), ([0, -1], 4)];
const DIAGS: [([i32; 2], usize); 4] = [([1, -1], 5), ([1, 1], 6), ([-1, 1], 7), ([-1, -1], 8)];

macro_rules! fence_sprites {
    ($w:literal) => {
        [
            concat!("model_fence_", $w, "_post"),
            concat!("model_fence_", $w, "_rail_e"),
            concat!("model_fence_", $w, "_rail_w"),
            concat!("model_fence_", $w, "_rail_s"),
            concat!("model_fence_", $w, "_rail_n"),
            concat!("model_fence_", $w, "_diag_ne"),
            concat!("model_fence_", $w, "_diag_se"),
            concat!("model_fence_", $w, "_diag_sw"),
            concat!("model_fence_", $w, "_diag_nw"),
        ]
    };
}

macro_rules! wall_sprites {
    ($w:literal) => {
        [
            concat!("wall_", $w, "_post"),
            concat!("wall_", $w, "_rail_e"),
            concat!("wall_", $w, "_rail_w"),
            concat!("wall_", $w, "_rail_s"),
            concat!("wall_", $w, "_rail_n"),
            concat!("wall_", $w, "_diag_ne"),
            concat!("wall_", $w, "_diag_se"),
            concat!("wall_", $w, "_diag_sw"),
            concat!("wall_", $w, "_diag_nw"),
        ]
    };
}

/// How many things join like a fence: the fences, then the walls. Index `i` of every table below is a joiner.
pub const JOINERS: usize = FENCES.len() + WALLS.len();

/// The (made of, name) of joiner `i`: a fence of `FENCES`, then a wall of `WALLS`.
fn joiner(i: usize) -> (&'static str, &'static str) {
    if i < FENCES.len() {
        FENCES[i]
    } else {
        WALLS[i - FENCES.len()]
    }
}

/// Whether joiner `i` is a wall (stone) and not a fence (wood).
pub fn is_wall_index(i: usize) -> bool {
    i >= FENCES.len()
}

/// The sprite names of each joiner's pieces, in `blocks::FENCES` then `blocks::WALLS` order.
pub const FENCE_SPRITES: [[&str; PIECES]; JOINERS] = [
    fence_sprites!("plank"),
    fence_sprites!("birch_plank"),
    fence_sprites!("dark_plank"),
    fence_sprites!("spruce_plank"),
    fence_sprites!("maple_plank"),
    fence_sprites!("acacia_plank"),
    fence_sprites!("willow_plank"),
    fence_sprites!("palm_plank"),
    fence_sprites!("cherry_plank"),
    wall_sprites!("cobble"),
    wall_sprites!("mossy_cobble"),
    wall_sprites!("stone"),
    wall_sprites!("dark_stone"),
    wall_sprites!("granite"),
    wall_sprites!("andesite"),
    wall_sprites!("slate"),
    wall_sprites!("diorite"),
    wall_sprites!("calcite"),
    wall_sprites!("sandstone"),
    wall_sprites!("brick"),
    wall_sprites!("stone_brick"),
    wall_sprites!("polished_andesite"),
    wall_sprites!("polished_granite"),
    wall_sprites!("polished_diorite"),
    wall_sprites!("basalt"),
    wall_sprites!("smooth_basalt"),
    wall_sprites!("deepslate"),
    wall_sprites!("smooth_deepslate"),
    wall_sprites!("deepslate_tiles"),
    wall_sprites!("deepslate_bricks"),
    wall_sprites!("tuff"),
    wall_sprites!("polished_tuff"),
    wall_sprites!("tuff_bricks"),
    wall_sprites!("gravel_bricks"),
    wall_sprites!("smooth_sandstone"),
    wall_sprites!("sandstone_tiles"),
    wall_sprites!("sandstone_bricks"),
    wall_sprites!("mossy_stone_brick"),
    wall_sprites!("red_sandstone"),
    wall_sprites!("smooth_red_sandstone"),
    wall_sprites!("red_sandstone_tiles"),
    wall_sprites!("red_sandstone_bricks"),
];

/// Which log each tree species grows, as text for the gencache key: the generated trees depend on it, and it is not in
/// the block table.
pub fn woods_source() -> String {
    blocks::WOODS
        .iter()
        .map(|w| w.0)
        .collect::<Vec<_>>()
        .join(",")
}

/// Gives each tree species its own log (`blocks::WOODS`): the world grows spruce, maple, acacia, willow and palm
/// trees from their own wood, not from the oak log. Called with `ground::mark_prop_blocks`, before any chunk exists.
pub fn register_woods() {
    use terrane_core::tree::{set_wood_id, Species};
    let species = [
        Species::Spruce,
        Species::Maple,
        Species::Acacia,
        Species::Willow,
        Species::Palm,
        Species::Cherry,
    ];
    for (&(log, ..), species) in blocks::WOODS.iter().zip(species) {
        let id = blocks::REGISTRY.id_of(log).expect("wood log block");
        set_wood_id(species, id);
        terrane_core::block::mark_tree_wood(id);
    }
    // The giant spruce is spruce wood too.
    set_wood_id(
        Species::GiantSpruce,
        blocks::REGISTRY.id_of("spruce_log").expect("spruce log"),
    );
    // The birch, the acacia and the willow grow leaves of their own (`blocks::LEAF_DEFS`).
    for (species, base, shade) in [
        (Species::Birch, "birch_leaf", "birch_leaf_light"),
        (Species::Acacia, "acacia_leaf", "acacia_leaf_light"),
        (Species::Willow, "willow_leaf", "willow_leaf_light"),
    ] {
        let (base, shade) = (
            blocks::REGISTRY.id_of(base).expect("leaf block"),
            blocks::REGISTRY.id_of(shade).expect("leaf shade block"),
        );
        terrane_core::tree::set_species_leaves(species, base, shade);
        // Birch leaves followed the seasons while they were oak leaves, and keep doing so; the acacia and the willow
        // keep one colour all year.
        if species == Species::Birch {
            terrane_core::block::mark_seasonal_block(base);
            terrane_core::block::mark_seasonal_block(shade);
        }
    }
    // Every shade and spare block of a tree's leaves breaks as the tree's one leaf item (`leaf_types`).
    for f in &crate::leaf_types::FAMILIES {
        let item = blocks::REGISTRY.id_of(f.item).expect("leaf item block");
        for key in f.same_as.iter().copied().chain([f.shade]) {
            let id = blocks::REGISTRY.id_of(key).expect("leaf block");
            if id != item {
                terrane_core::model::mark_drop_base(id, item);
            }
        }
    }
    // The maple-spruce maples and the cherry trees grow the game's own red and pink leaves. The engine draws them with
    // its two spare leaf blocks, which keep their old colours for saves (`legacy_ids_keep_their_colours`).
    use terrane_core::block::Block;
    terrane_core::tree::set_leaf_id(
        Block::AutumnLeaf,
        blocks::REGISTRY.id_of("maple_leaf").expect("maple leaf"),
    );
    terrane_core::tree::set_leaf_id(
        Block::GoldLeaf,
        blocks::REGISTRY.id_of("cherry_leaf").expect("cherry leaf"),
    );
}

/// The aim box of a fence (a little wider than the post), and the box the body collides with: 0.6 wide, so two
/// fences in a row, or on a corner, leave no gap the body fits through, and 1.5 tall.
const FENCE_AIM: [f32; 6] = [0.3, 0.0, 0.3, 0.7, 1.0, 0.7];
const FENCE_COLLIDE: [f32; 6] = [0.2, 0.0, 0.2, 0.8, 1.5, 0.8];

/// What the mesher asks of a block id again and again, worked out once: which fence it is, whether a fence joins it
/// as a whole solid cube, and each fence's sprite ids (the post and every rail), so a fence cell costs table reads
/// and no string compares or hash lookups. `TERRANE_STATE_TABLES=off` goes back to the lookups by name (the bench's
/// "before", and a way to compare if a table is ever suspected).
struct Tables {
    fence: Vec<u8>,
    joinable: Vec<bool>,
    props: [[Option<u32>; PIECES]; JOINERS],
}

const NO_FENCE: u8 = 255;

fn tables() -> Option<&'static Tables> {
    static T: std::sync::OnceLock<Option<Tables>> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        if std::env::var("TERRANE_STATE_TABLES").is_ok_and(|v| v == "off") {
            return None;
        }
        let mut t = Tables {
            fence: vec![NO_FENCE; terrane_core::block::ID_SPACE],
            joinable: vec![false; terrane_core::block::ID_SPACE],
            props: [[None; PIECES]; JOINERS],
        };
        for id in 0..=BlockId::MAX {
            t.fence[id as usize] = fence_index_by_name(id).map_or(NO_FENCE, |i| i as u8);
            t.joinable[id as usize] = is_joinable_by_name(id);
        }
        let index = crate::ground::sprites();
        for (i, row) in FENCE_SPRITES.iter().enumerate() {
            for (k, name) in row.iter().enumerate() {
                t.props[i][k] = index.get(name, None, 1);
            }
        }
        Some(t)
    })
    .as_ref()
}

fn fence_index_by_name(id: BlockId) -> Option<usize> {
    let name = blocks::def(id)?.name;
    (0..JOINERS).find(|&i| joiner(i).1 == name)
}

/// Which joiner (a fence or a wall) a block id is: its index in `blocks::FENCES` then `blocks::WALLS`.
#[inline]
pub fn fence_index(id: BlockId) -> Option<usize> {
    match tables() {
        Some(t) => Some(t.fence[id as usize])
            .filter(|&i| i != NO_FENCE)
            .map(usize::from),
        None => fence_index_by_name(id),
    }
}

/// Whether a block is a fence or a wall (anything that stands as a post with arms).
pub fn is_fence(id: BlockId) -> bool {
    fence_index(id).is_some()
}

/// The block id of fence number `i` of `FENCES`.
pub fn fence_id(i: usize) -> BlockId {
    blocks::REGISTRY.id_of(joiner(i).1).expect("fence block")
}

/// A whole solid cube a fence joins: stone, wood, earth. Not water, plants, leaves, glass, slabs, fences or other
/// models.
#[inline]
pub fn is_joinable_cube(id: BlockId) -> bool {
    match tables() {
        Some(t) => t.joinable[id as usize],
        None => is_joinable_by_name(id),
    }
}

fn is_joinable_by_name(id: BlockId) -> bool {
    blocks::def(id).is_some_and(|d| {
        d.solid
            && d.shape == terrane_core::registry::Shape::Cube
            && !is_water(id)
            && !is_leaf(id)
            && id != GLASS
    })
}

/// The slab (base id, half) a block id is, from the table (the engine's mark must agree: a test checks).
pub fn slab_of(id: BlockId) -> Option<(BlockId, SlabHalf)> {
    let name = blocks::def(id)?.name;
    all_slabs().find_map(|&(base, bottom, top)| {
        let half = if name == bottom {
            SlabHalf::Bottom
        } else if name == top {
            SlabHalf::Top
        } else {
            return None;
        };
        Some((blocks::REGISTRY.id_of(base)?, half))
    })
}

/// The slab of a base block in a half, if the block has slabs.
pub fn slab_id(base: BlockId, half: SlabHalf) -> Option<BlockId> {
    let name = blocks::def(base)?.name;
    all_slabs()
        .find(|s| s.0 == name)
        .and_then(|&(_, bottom, top)| {
            blocks::REGISTRY.id_of(match half {
                SlabHalf::Bottom => bottom,
                SlabHalf::Top => top,
            })
        })
}

/// The block whose art and colour a block is drawn with: a slab's base, a fence's plank, else the block itself.
pub fn art_block(id: BlockId) -> BlockId {
    if let Some((base, _)) = slab_of(id) {
        return base;
    }
    if let Some(i) = fence_index(id) {
        return blocks::REGISTRY.id_of(joiner(i).0).unwrap_or(id);
    }
    // A snow layer is cut from the snow block.
    if crate::snow_layers::is_layer(id) {
        return blocks::REGISTRY.id_of("snow").unwrap_or(id);
    }
    id
}

/// The model groups for `terrane_core::model::register`: one group per slab (bottom, top) and one per fence. Also
/// marks every slab for the engine (`mark_slab_block`).
pub fn groups() -> Vec<Vec<StateDef>> {
    let mut out = Vec::new();
    for &(base, bottom, top) in all_slabs() {
        let id = |n: &str| blocks::REGISTRY.id_of(n).expect("slab block");
        let (base_id, b, t) = (id(base), id(bottom), id(top));
        mark_slab_block(b, base_id, SlabHalf::Bottom);
        mark_slab_block(t, base_id, SlabHalf::Top);
        let state = |id, attach, bounds| StateDef {
            id,
            attach,
            bounds,
            collide: None,
            free: true,
            prop: false,
            joins: false,
            base_override: None,
        };
        out.push(vec![
            state(b, Attach::Floor, [0.0, 0.0, 0.0, 1.0, 0.5, 1.0]),
            state(t, Attach::Ceiling, [0.0, 0.5, 0.0, 1.0, 1.0, 1.0]),
        ]);
    }
    for i in 0..JOINERS {
        out.push(vec![StateDef {
            id: fence_id(i),
            attach: Attach::Floor,
            bounds: FENCE_AIM,
            collide: Some(FENCE_COLLIDE),
            free: true,
            prop: true,
            joins: true,
            base_override: None,
        }]);
    }
    out
}

/// The fence post for a placed fence block, at its cell. A wall has no post in the middle of a straight run (two
/// arms on opposite sides, nothing else, nothing stacked above): the arms run through the cell as one wall. Posts
/// stand only at the ends, corners, junctions and diagonals.
pub fn post_prop(
    block: BlockId,
    x: i32,
    y: i32,
    z: i32,
    near: &dyn Fn(i32, i32, i32) -> BlockId,
) -> Option<Prop> {
    let i = fence_index(block)?;
    if is_wall_index(i) && straight_run(connections(near)) && !is_fence(near(0, 1, 0)) {
        return None;
    }
    Some(Prop::at(x, y, z, piece_id(i, POST)?))
}

/// Whether a connection mask (`connections`) is exactly two arms in a line: east and west, or south and north.
fn straight_run(mask: u8) -> bool {
    mask == 0b0011 || mask == 0b1100
}

/// The sprite id of piece `piece` of fence `i`.
#[inline]
fn piece_id(i: usize, piece: usize) -> Option<u32> {
    match tables() {
        Some(t) => t.props[i][piece],
        None => crate::ground::sprites().get(FENCE_SPRITES[i][piece], None, 1),
    }
}

/// Which rails a fence at the centre of `near` draws: a bit per entry of `RAILS` then `DIAGS`.
pub fn connections(near: &dyn Fn(i32, i32, i32) -> BlockId) -> u8 {
    let mut mask = 0u8;
    for (n, &([dx, dz], _)) in RAILS.iter().enumerate() {
        let b = near(dx, 0, dz);
        if is_fence(b) || is_joinable_cube(b) || crate::fence_gates::joins(b, dx != 0) {
            mask |= 1 << n;
        }
    }
    for (n, &([dx, dz], _)) in DIAGS.iter().enumerate() {
        // A corner rail only where no fence stands in either cell between (those rails already join the two).
        if is_fence(near(dx, 0, dz)) && !is_fence(near(dx, 0, 0)) && !is_fence(near(0, 0, dz)) {
            mask |= 1 << (4 + n);
        }
    }
    mask
}

/// The rail props of a placed fence block, pushed to `out`.
pub fn rail_props(
    block: BlockId,
    x: i32,
    y: i32,
    z: i32,
    near: &dyn Fn(i32, i32, i32) -> BlockId,
    out: &mut Vec<Prop>,
) {
    let Some(i) = fence_index(block) else {
        return;
    };
    let mask = connections(near);
    for (n, &(_, piece)) in RAILS.iter().chain(DIAGS.iter()).enumerate() {
        if mask & (1 << n) != 0 {
            if let Some(id) = piece_id(i, piece) {
                out.push(Prop::at(x, y, z, id));
            }
        }
    }
}

/// The wood palette of a fence: the plank's base, its grain and its seam colour.
pub(crate) fn palette(i: usize) -> [Rgb; 3] {
    let plank = blocks::REGISTRY.id_of(joiner(i).0).expect("plank block");
    let a = crate::block_art::art(plank);
    [a.base, a.accent2, a.accent]
}

pub(crate) fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    std::array::from_fn(|k| (a[k] as f32 + (b[k] as f32 - a[k] as f32) * t).round() as u8)
}

const G: i32 = GRID as i32;

fn vox(out: &mut Vec<Voxel>, x: i32, y: i32, z: i32, rgb: Rgb) {
    if (0..G).contains(&x) && (0..G).contains(&y) && (0..G).contains(&z) {
        out.push(Voxel {
            x: x as u8,
            y: y as u8,
            z: z as u8,
            rgb,
        });
    }
}

/// The post: four voxels square, the full height of the cell, with a thin cap. Grain runs up its sides, the foot is in
/// the seam colour so it reads as standing on the ground, and a dark band under each rail's height ties the rails to
/// it. The cap is one voxel thick (a lid one voxel wider than the post, a lighter top inside it), so the top stays slim.
fn post(pal: [Rgb; 3]) -> Vec<Voxel> {
    let [base, grain, seam] = pal;
    let mut v = Vec::new();
    for y in 0..G - 1 {
        for x in 6..=9 {
            for z in 6..=9 {
                let edge = x == 6 || x == 9 || z == 6 || z == 9;
                let band = y == RAIL_ROWS[0][0] - 1 || y == RAIL_ROWS[1][0] - 1;
                let c = if y == 0 || band {
                    seam
                } else if edge && (x + z + y / 3) % 2 == 0 {
                    grain
                } else {
                    base
                };
                vox(&mut v, x, y, z, c);
            }
        }
    }
    // The cap: one voxel thick, one voxel wider all round.
    for x in 5..=10 {
        for z in 5..=10 {
            let ring = x == 5 || x == 10 || z == 5 || z == 10;
            vox(
                &mut v,
                x,
                G - 1,
                z,
                if ring {
                    mix(base, seam, 0.3)
                } else {
                    mix(base, [255, 236, 200], 0.28)
                },
            );
        }
    }
    v
}

/// The three y rows of each rail (lower rail first), so a rail is three voxels tall and two thick.
pub(crate) const RAIL_ROWS: [[i32; 3]; 2] = [[10, 11, 12], [4, 5, 6]];

/// The colour of a rail voxel, `k` along its length from the post: a shaded underside, the board, a lit top edge, and
/// seams every fourth voxel.
pub(crate) fn rail_colour(pal: [Rgb; 3], k: i32, row: usize) -> Rgb {
    let [base, grain, seam] = pal;
    if k % 4 == 3 {
        seam
    } else {
        match row {
            0 => mix(base, seam, 0.4),
            1 => base,
            _ => mix(grain, [255, 236, 200], 0.2),
        }
    }
}

/// A rail from the post to the cell's east edge (`quarter` 0), turned about the cell for the other sides.
fn rail(pal: [Rgb; 3], quarter: u8) -> Vec<Voxel> {
    let mut v = Vec::new();
    for rows in RAIL_ROWS.iter() {
        for (row, &y) in rows.iter().enumerate() {
            for x in 10..G {
                for z in 7..=8 {
                    let (tx, tz) = turn(x, z, quarter);
                    vox(&mut v, tx, y, tz, rail_colour(pal, x - 10, row));
                }
            }
        }
    }
    v
}

/// A cell coordinate turned `quarter` quarter-turns about the cell's vertical axis: 0 east, 1 south, 2 west, 3 north
/// (the east rail drawn at x >= 10 goes to the side its quarter names).
fn turn(x: i32, z: i32, quarter: u8) -> (i32, i32) {
    match quarter % 4 {
        0 => (x, z),
        1 => (G - 1 - z, x),
        2 => (G - 1 - x, G - 1 - z),
        _ => (z, G - 1 - x),
    }
}

/// A rail from the post to the corner toward (`sx`, `sz`), each 1 or -1: a staircase of two-voxel squares.
fn diagonal(pal: [Rgb; 3], sx: i32, sz: i32) -> Vec<Voxel> {
    let mut v = Vec::new();
    let at = |s: i32, k: i32| if s > 0 { 10 + k } else { 5 - k };
    for rows in RAIL_ROWS.iter() {
        for (row, &y) in rows.iter().enumerate() {
            for k in 0..=5 {
                for (a, b) in [(k, k), (k + 1, k), (k, k + 1)] {
                    vox(
                        &mut v,
                        at(sx, a.min(5)),
                        y,
                        at(sz, b.min(5)),
                        rail_colour(pal, k, row),
                    );
                }
            }
        }
    }
    v
}

/// The voxels of piece `piece` of fence `i`.
pub fn piece_voxels(i: usize, piece: usize) -> Vec<Voxel> {
    let pal = palette(i);
    if is_wall_index(i) {
        return wall_piece(pal, piece);
    }
    match piece {
        POST => post(pal),
        // The rails are listed east, west, south, north; `rail` takes east 0, south 1, west 2, north 3.
        1 => rail(pal, 0),
        2 => rail(pal, 2),
        3 => rail(pal, 1),
        4 => rail(pal, 3),
        p => {
            let [dx, dz] = DIAGS[p - 5].0;
            diagonal(pal, dx, dz)
        }
    }
}

/// Every fence sprite, for the sprite table (`sprites::all`), in a fixed order.
pub fn sprites() -> Vec<(&'static str, Vec<Voxel>)> {
    let mut out = Vec::new();
    for (i, row) in FENCE_SPRITES.iter().enumerate() {
        for (piece, name) in row.iter().enumerate() {
            out.push((*name, piece_voxels(i, piece)));
        }
    }
    out
}

/// A wall's top voxel at (`x`, `z`) in a cap spanning `lo..=hi` on both axes (a post's) or `z` across an arm's cap: a
/// lit rim, a shadowed groove inside it, and a centre panel in the stone's own courses, so the top reads as a slab
/// with a bevel, not a flat lid. `along` runs along an arm (a joint every eight voxels), or is `x + z` on a post.
fn wall_top(pal: [Rgb; 3], rim: i32, groove: i32, along: i32, post: bool) -> Rgb {
    let [base, grain, seam] = pal;
    let cream = [255, 236, 200];
    if rim == 0 {
        mix(base, cream, 0.18)
    } else if rim == 1 {
        mix(seam, base, 0.45)
    } else if post {
        // The post's panel: two tones in a quiet checker.
        mix(if (along / 2) % 2 == 0 { base } else { grain }, cream, 0.06)
    } else if groove == 0 {
        // Across an arm's panel: a joint every eight voxels.
        mix(seam, base, 0.5)
    } else {
        mix(
            if (along.div_euclid(8)) % 2 == 0 {
                base
            } else {
                grain
            },
            cream,
            0.08,
        )
    }
}

/// The wall's post: eight voxels square and the full height of the cell, courses of stone every four voxels, a
/// wider two-voxel cap that overhangs it with a bevelled top, and a plinth two voxels high, a little wider than the
/// shaft, at the foot.
fn wall_post(pal: [Rgb; 3]) -> Vec<Voxel> {
    let [base, _grain, seam] = pal;
    let mut v = Vec::new();
    for y in 0..G {
        let (lo, hi) = if y >= G - 2 || y < 2 {
            (3, 12)
        } else {
            (4, 11)
        };
        for x in lo..=hi {
            for z in lo..=hi {
                let c = if y == G - 1 {
                    let rim = (x - lo).min(hi - x).min(z - lo).min(hi - z);
                    wall_top(pal, rim, 1, x + z, true)
                } else if y == G - 2 {
                    mix(seam, base, 0.35)
                } else if y >= G - 4 {
                    // The cap's two rows and the course under them: lit stone with a seam below.
                    if y == G - 3 {
                        seam
                    } else {
                        base
                    }
                } else if y == 0 {
                    seam
                } else if y == 1 {
                    mix(base, [255, 236, 200], 0.10)
                } else {
                    wall_colour(pal, x + z, y)
                };
                vox(&mut v, x, y, z, c);
            }
        }
    }
    v
}

/// The height of a wall's arms in voxels: a little under the post.
const WALL_ARM: i32 = 14;

/// The colour of a wall voxel `k` along its length from the post at row `y`: courses of ashlar four voxels tall and
/// eight long in running bond (mortar between them), a lit lip on each course, some blocks in the grain colour, and a
/// lit capstone on top.
fn wall_colour(pal: [Rgb; 3], k: i32, y: i32) -> Rgb {
    let [base, grain, seam] = pal;
    if y == WALL_ARM - 1 {
        return mix(base, [255, 236, 200], 0.14);
    }
    if y == WALL_ARM - 2 {
        return mix(seam, base, 0.35);
    }
    let course = y / 4;
    let along = k + (course & 1) * 4;
    if y == 0 || y % 4 == 3 || along.rem_euclid(8) == 7 {
        return seam;
    }
    let block = along.div_euclid(8) * 7 + course * 3;
    let c = if block.rem_euclid(3) == 0 {
        grain
    } else {
        base
    };
    if y % 4 == 2 || y == 1 {
        mix(c, [255, 236, 200], 0.10)
    } else {
        c
    }
}

/// The wall's arm east of the post, turned about the cell for the other sides: six voxels wide with a capstone that
/// overhangs by two voxels (as wide as the post's cap) and a plinth at the foot a voxel wider each side. It starts
/// inside the post (x = 5), and its colours follow the position along the cell, not the distance from the post: so the
/// arms on both sides of a cell with no post between them paint the same voxels the same colour, and a straight run
/// is one unbroken wall.
fn wall_arm(pal: [Rgb; 3], quarter: u8) -> Vec<Voxel> {
    let mut v = Vec::new();
    for y in 0..WALL_ARM {
        let (z0, z1) = if y == WALL_ARM - 1 {
            (3, 12)
        } else if y < 2 {
            (4, 11)
        } else {
            (5, 10)
        };
        for x in 5..G {
            for z in z0..=z1 {
                let (tx, tz) = turn(x, z, quarter);
                let along = if quarter % 2 == 0 { tx } else { tz };
                let c = if y == WALL_ARM - 1 {
                    let rim = (z - 3).min(12 - z);
                    wall_top(pal, rim, along.rem_euclid(8) - 7, along, false)
                } else if y == 1 {
                    mix(pal[0], [255, 236, 200], 0.10)
                } else {
                    wall_colour(pal, along, y)
                };
                vox(&mut v, tx, y, tz, c);
            }
        }
    }
    v
}

/// The wall's corner arm toward (`sx`, `sz`): a staircase of two-voxel squares, so two walls meeting on a diagonal
/// touch across the cell's corner.
fn wall_diagonal(pal: [Rgb; 3], sx: i32, sz: i32) -> Vec<Voxel> {
    let mut v: Vec<Voxel> = Vec::new();
    let at = |s: i32, k: i32| if s > 0 { 12 + k } else { 3 - k };
    for y in 0..WALL_ARM {
        for k in 0..=3 {
            for (a, b) in [(k, k), (k + 1, k), (k, k + 1)] {
                for (ox, oz) in [(0, 0), (-sx, 0), (0, -sz), (-sx, -sz)] {
                    let (x, z) = (at(sx, a.min(3)) + ox, at(sz, b.min(3)) + oz);
                    if !v
                        .iter()
                        .any(|p| (p.x as i32, p.y as i32, p.z as i32) == (x, y, z))
                    {
                        vox(&mut v, x, y, z, wall_colour(pal, k + 2, y));
                    }
                }
            }
        }
    }
    v
}

/// The voxels of piece `piece` of a wall (the same piece order as a fence's).
fn wall_piece(pal: [Rgb; 3], piece: usize) -> Vec<Voxel> {
    match piece {
        POST => wall_post(pal),
        1 => wall_arm(pal, 0),
        2 => wall_arm(pal, 2),
        3 => wall_arm(pal, 1),
        4 => wall_arm(pal, 3),
        p => {
            let [dx, dz] = DIAGS[p - 5].0;
            wall_diagonal(pal, dx, dz)
        }
    }
}

/// The fence as an item shows it: the post with a rail east and a rail west, one model.
pub fn item_voxels(i: usize) -> Vec<Voxel> {
    let mut v = piece_voxels(i, POST);
    v.extend(piece_voxels(i, 1));
    v.extend(piece_voxels(i, 2));
    v
}

/// The carpentry lab: a floating platform that shows the fences (runs, corners, diagonals, a lamppost, a fence against
/// stone) and the slabs (each wood, top and bottom, double, a path of ground slabs and a step up), for captures and
/// scripted placement (`TERRANE_CARPENTRY_LAB`, see `docs/REFERENCE.md`). It is built into a world that never saves.
pub const LAB_BASE: [i32; 3] = [1024, 180, 1024];

/// The blocks of the lab, by world cell.
pub fn lab_cells() -> Vec<([i32; 3], BlockId)> {
    let id = |n: &str| blocks::REGISTRY.id_of(n).expect(n);
    let [bx, by, bz] = LAB_BASE;
    let at = |x: i32, y: i32, z: i32| [bx + x, by + y, bz + z];
    let slab = |n: &str, top: bool| id(&format!("{n}_slab{}", if top { "_top" } else { "" }));
    let mut out: Vec<([i32; 3], BlockId)> = Vec::new();
    for x in -10..=10 {
        for z in -10..=10 {
            out.push((at(x, 0, z), id("cobble")));
        }
    }
    // Fence runs: an oak run with a corner, a birch ring with a gate gap, a dark run against a stone wall.
    for x in -9..=-3 {
        out.push((at(x, 1, -8), fence_id(0)));
    }
    for z in -7..=-5 {
        out.push((at(-3, 1, z), fence_id(0)));
    }
    let ring = [
        (0, -8),
        (1, -8),
        (3, -8),
        (4, -8),
        (0, -7),
        (0, -6),
        (0, -5),
    ]
    .into_iter()
    .chain([(1, -5), (2, -5), (3, -5), (4, -5), (4, -6), (4, -7)]);
    for (x, z) in ring {
        out.push((at(x, 1, z), fence_id(1)));
    }
    for x in 7..=9 {
        for y in 1..=2 {
            out.push((at(x, y, -2), id("stone")));
        }
    }
    for z in -8..=-3 {
        out.push((at(8, 1, z), fence_id(2)));
    }
    // Diagonals: a staircase of birch fences that touch only at their corners, and an oak corner where the rule keeps
    // the rail between the two fences and skips the diagonal.
    for k in 0..6 {
        out.push((at(-9 + k, 1, -3 + k), fence_id(1)));
    }
    for (x, z) in [(-9, 4), (-8, 4), (-8, 5)] {
        out.push((at(x, 1, z), fence_id(0)));
    }
    // The lamppost, as the village builds it: four fences, an arm and a lantern under it.
    for y in 1..=4 {
        out.push((at(8, y, 4), fence_id(0)));
    }
    out.push((at(7, 4, 4), fence_id(0)));
    out.push((at(7, 3, 4), crate::models::lantern_id(Attach::Ceiling)));
    // Each wood: a bottom slab, a top slab (half a block up, nothing under it) and the double, which is the plank.
    for (i, w) in ["plank", "birch_plank", "dark_plank"].iter().enumerate() {
        let z = 2 * i as i32 - 1;
        out.push((at(1, 1, z), slab(w, false)));
        out.push((at(2, 1, z), slab(w, true)));
        out.push((at(3, 1, z), id(w)));
    }
    // The species woods, along the far edge: a log, its plank, its bottom slab and its fence, one wood after another.
    for (i, &(log, plank, ..)) in blocks::WOODS.iter().enumerate() {
        let x = -9 + 4 * i as i32;
        out.push((at(x, 1, 10), id(log)));
        out.push((at(x + 1, 1, 10), id(plank)));
        out.push((at(x + 2, 1, 10), slab(plank, false)));
        out.push((at(x + 3, 1, 10), id(&format!("{plank}_fence"))));
    }
    // A path of ground slabs, two wide, one half block above the platform.
    let path = [
        "grass",
        "dirt",
        "path",
        "gravel",
        "sand",
        "snow",
        "cobble",
        "stone",
        "packed_earth",
        "clay",
    ];
    for (i, n) in path.iter().enumerate() {
        out.push((at(-9 + i as i32, 1, 7), slab(n, false)));
        out.push((at(-9 + i as i32, 1, 8), slab(n, false)));
    }
    // Walls: a cobble run turning a corner, a polished diorite run against a stone brick block, a staircase of polished
    // granite walls that touch only at their corners, and a lone andesite wall.
    let wall = |n: &str| id(&format!("{n}_wall"));
    for x in -7..=-2 {
        out.push((at(x, 1, 5), wall("cobble")));
    }
    for z in 3..=4 {
        out.push((at(-2, 1, z), wall("cobble")));
    }
    for x in 6..=9 {
        out.push((at(x, 1, 6), wall("polished_diorite")));
    }
    out.push((at(10, 1, 6), id("stone_brick")));
    out.push((at(10, 2, 6), id("stone_brick")));
    for k in 0..4 {
        out.push((at(k, 1, 3 + k), wall("polished_granite")));
    }
    out.push((at(5, 1, 3), wall("polished_andesite")));
    // Fence gates (`fence_gates`): shut and open ones in the oak run, one in the birch ring's gap, a sideways one in the
    // corner run, a spruce gate in the cobble wall and an open dark-oak gate in the polished diorite wall.
    let gate = |w: usize, s: usize| crate::fence_gates::gate_id(w, s);
    out.push((at(-6, 1, -8), gate(0, 0)));
    out.push((at(-4, 1, -8), gate(0, 2)));
    out.push((at(2, 1, -8), gate(1, 0)));
    out.push((at(-3, 1, -6), gate(0, 1)));
    out.push((at(-5, 1, 5), gate(3, 0)));
    out.push((at(8, 1, 6), gate(2, 3)));
    // A stair: slab, block, slab.
    out.push((at(5, 1, 7), slab("plank", false)));
    out.push((at(6, 1, 7), id("plank")));
    out.push((at(6, 2, 7), slab("plank", false)));
    out
}

/// Where the wood showcase stands (`TERRANE_CARPENTRY_LAB=woods`): away from the carpentry and door labs.
pub const SHOWCASE_BASE: [i32; 3] = [1024, 180, 1180];

/// The wood showcase: for each named wood, a row on a grass platform with its upright log, a log lying down, planks,
/// a bottom and a top slab, stairs (a straight pair and a corner), a fence run, a door and two blocks of its leaves.
pub fn wood_showcase_cells(woods: &[(&str, &str, &str)]) -> Vec<([i32; 3], BlockId)> {
    let id = |n: &str| blocks::REGISTRY.id_of(n).expect(n);
    let [bx, by, bz] = SHOWCASE_BASE;
    let at = |x: i32, y: i32, z: i32| [bx + x, by + y, bz + z];
    let mut out: Vec<([i32; 3], BlockId)> = Vec::new();
    let rows = woods.len() as i32;
    for x in -2..=20 {
        for z in -2..=rows * 5 + 4 {
            out.push((at(x, 0, z), id("grass")));
        }
    }
    for (r, &(log, plank, leaf)) in woods.iter().enumerate() {
        let z = r as i32 * 5 + 1;
        out.push((at(0, 1, z), id(log)));
        out.push((at(0, 2, z), id(log)));
        out.push((at(1, 1, z), id(&format!("{log}_x"))));
        out.push((at(2, 1, z), id(&format!("{log}_x"))));
        out.push((at(4, 1, z), id(plank)));
        out.push((at(4, 2, z), id(plank)));
        out.push((at(5, 1, z), id(plank)));
        out.push((at(6, 1, z), id(&format!("{plank}_slab"))));
        out.push((at(7, 1, z), id(&format!("{plank}_slab_top"))));
        out.push((at(9, 1, z), id(&format!("{plank}_stair_west"))));
        out.push((at(10, 1, z), id(&format!("{plank}_stair_west"))));
        out.push((at(10, 1, z + 1), id(&format!("{plank}_stair_north"))));
        for x in 12..=15 {
            out.push((at(x, 1, z), id(&format!("{plank}_fence"))));
        }
        out.push((at(15, 1, z + 1), id(&format!("{plank}_fence"))));
        let w = blocks::DOORS
            .iter()
            .position(|d| d.0 == plank)
            .expect("door wood");
        let d = crate::doors::door_id(w, 0);
        out.push((at(17, 1, z), d));
        out.push((at(17, 2, z), d));
        out.push((at(19, 1, z), id(leaf)));
        out.push((at(19, 2, z), id(leaf)));
        out.push((at(19, 1, z + 1), id(leaf)));
    }
    // The ground row: each carpet kind in its four stages, then a moss block with a moss carpet beside it.
    let z = rows * 5 + 2;
    for (k, stages) in crate::carpets::KINDS.iter().enumerate() {
        for (s, name) in stages.iter().enumerate() {
            out.push((at(k as i32 * 5 + s as i32, 1, z), id(name)));
        }
    }
    out.push((at(11, 1, z), id("moss_block")));
    out.push((at(12, 1, z), id("moss_block")));
    out.push((at(12, 2, z), id("moss_carpet")));
    out.push((at(14, 1, z), id("moss_carpet")));
    out.push((at(15, 1, z), id("moss_carpet")));
    out
}

/// The lab's capture views: name, eye, yaw and pitch (each looks from an eye at a target, in lab cells).
/// The stress fixture (`TERRANE_CARPENTRY_LAB=stress`): a 96 by 96 platform with a chequerboard fence grid (every post
/// has rails and diagonals, across several chunk borders and corners), a field of slabs of mixed kinds and halves, and
/// lantern posts, all within a few chunks of `LAB_BASE`. It is for timing the mesher (see the carpentry bench).
pub fn stress_cells() -> Vec<([i32; 3], BlockId)> {
    let id = |n: &str| blocks::REGISTRY.id_of(n).expect(n);
    let [bx, by, bz] = LAB_BASE;
    let at = |x: i32, y: i32, z: i32| [bx + x, by + y, bz + z];
    let mut out = Vec::new();
    let floor = id("cobble");
    for x in -48i32..48 {
        for z in -48..48 {
            out.push((at(x, 0, z), floor));
        }
    }
    // North half: fences on a chequerboard, two woods.
    for x in -48i32..48 {
        for z in -48..0 {
            if (x + z).rem_euclid(2) == 0 {
                out.push((
                    at(x, 1, z),
                    fence_id(((x / 3 + z / 3).rem_euclid(2)) as usize),
                ));
            }
        }
    }
    // South half: slabs of every kind in both halves, with lantern posts every sixth cell.
    let kinds: Vec<_> = SLABS.iter().collect();
    for x in -48i32..48 {
        for z in 0..48 {
            let k = kinds[(x * 7 + z * 13).rem_euclid(kinds.len() as i32) as usize];
            let top = (x + z).rem_euclid(3) == 0;
            out.push((at(x, 1, z), id(if top { k.2 } else { k.1 })));
            if x % 6 == 0 && z % 6 == 0 {
                for y in 2..=5 {
                    out.push((at(x, y, z), fence_id(0)));
                }
                out.push((at(x + 1, 5, z), fence_id(0)));
                out.push((at(x + 1, 4, z), crate::models::lantern_id(Attach::Ceiling)));
            }
        }
    }
    out
}

pub fn lab_views() -> Vec<(&'static str, [f32; 3], f32, f32)> {
    let [bx, by, bz] = LAB_BASE;
    let look = |name, e: [f32; 3], t: [f32; 3]| {
        let (dx, dy, dz) = (t[0] - e[0], t[1] - e[1], t[2] - e[2]);
        let eye = [bx as f32 + e[0], by as f32 + e[1], bz as f32 + e[2]];
        (name, eye, dz.atan2(dx), dy.atan2(dx.hypot(dz)))
    };
    vec![
        look("carpentry_lab_fences", [-5.0, 3.2, -2.5], [-6.0, 1.5, -8.0]),
        look("carpentry_lab_ring", [4.0, 3.4, -2.0], [3.0, 1.5, -7.0]),
        look(
            "carpentry_lab_diagonal",
            [-12.0, 3.6, 4.5],
            [-6.5, 1.6, -0.5],
        ),
        look("carpentry_lab_lamppost", [3.5, 3.0, 9.5], [7.5, 3.0, 4.0]),
        look("carpentry_lab_woods", [-1.5, 2.8, 5.5], [2.0, 1.3, 1.0]),
        look(
            "carpentry_lab_species",
            [-1.0, 4.2, 15.0],
            [-1.0, 1.0, 10.0],
        ),
        look("carpentry_lab_walls", [-1.0, 3.2, 9.0], [-1.0, 1.3, 4.0]),
        look("carpentry_lab_walls_east", [4.0, 3.0, 9.5], [7.5, 1.3, 5.0]),
        look("carpentry_lab_gates", [-5.0, 2.6, -4.0], [-5.0, 1.3, -8.0]),
        look(
            "carpentry_lab_gate_ring",
            [3.5, 2.8, -2.5],
            [2.5, 1.3, -7.5],
        ),
        look(
            "carpentry_lab_gate_wall",
            [-5.0, 2.6, 9.0],
            [-5.0, 1.3, 5.0],
        ),
        look("carpentry_lab_path", [-11.0, 3.0, 5.0], [-5.0, 1.0, 7.5]),
        look("carpentry_lab_step", [3.5, 2.8, 10.0], [5.5, 1.5, 7.0]),
    ]
}

#[cfg(test)]
mod tests {
    #[test]
    fn each_tree_species_grows_from_its_own_log() {
        use terrane_core::tree::Species;
        register_woods();
        for (sp, log) in [
            (Species::Spruce, "spruce_log"),
            (Species::Maple, "maple_log"),
            (Species::Acacia, "acacia_log"),
            (Species::Willow, "willow_log"),
            (Species::Palm, "palm_log"),
        ] {
            let id = blocks::REGISTRY.id_of(log).unwrap();
            assert_eq!(sp.wood_id(), id, "{log}");
            assert!(
                terrane_core::block::is_tree(id),
                "{log} counts as a tree on the map"
            );
        }
        // Oak, birch and the small shrubs keep the original logs.
        assert_eq!(
            Species::Oak.wood_id(),
            terrane_core::block::Block::Trunk as BlockId
        );
        assert_eq!(
            Species::Birch.wood_id(),
            terrane_core::block::Block::Birch as BlockId
        );
        assert_eq!(
            Species::Bush.wood_id(),
            terrane_core::block::Block::Trunk as BlockId
        );
    }

    #[test]
    fn every_wood_has_a_log_recipe_a_slab_and_a_fence() {
        use crate::gameplay::data;
        for &(log, plank, ..) in blocks::WOODS.iter() {
            let r = data::BLOCK_RECIPES.iter().find(|r| r.key == plank).unwrap();
            assert_eq!(r.ingredients, &[(log, 1)], "{plank}");
            assert!(SLABS.iter().any(|s| s.0 == plank), "{plank} slab");
            assert!(FENCES.iter().any(|f| f.0 == plank), "{plank} fence");
            for suffix in ["_slab", "_fence"] {
                let key = format!("{plank}{suffix}");
                assert!(data::BLOCK_RECIPES.iter().any(|r| r.key == key), "{key}");
            }
        }
    }

    use super::*;

    fn id(n: &str) -> BlockId {
        blocks::REGISTRY.id_of(n).expect(n)
    }

    #[test]
    fn every_wood_has_planks_a_fence_and_both_slab_halves() {
        for plank in ["plank", "birch_plank", "dark_plank"] {
            assert!(blocks::REGISTRY.id_of(plank).is_some());
            assert!(slab_id(id(plank), SlabHalf::Bottom).is_some(), "{plank}");
            assert!(slab_id(id(plank), SlabHalf::Top).is_some(), "{plank}");
            assert!(FENCES.iter().any(|f| f.0 == plank), "{plank}");
        }
    }

    #[test]
    fn slabs_are_cut_from_their_base() {
        for &(base, bottom, top) in SLABS.iter() {
            let (b, bs, ts) = (
                blocks::def(id(base)).unwrap(),
                blocks::def(id(bottom)).unwrap(),
                blocks::def(id(top)).unwrap(),
            );
            for s in [bs, ts] {
                assert_eq!(s.color, b.color, "{}", s.name);
                assert_eq!(s.hardness, b.hardness, "{}", s.name);
                assert_eq!(s.material, b.material, "{}", s.name);
            }
            assert_eq!(slab_of(id(bottom)), Some((id(base), SlabHalf::Bottom)));
            assert_eq!(slab_of(id(top)), Some((id(base), SlabHalf::Top)));
            assert_eq!(art_block(id(top)), id(base));
        }
    }

    #[test]
    fn the_ground_has_slabs_for_paths() {
        for name in [
            "grass", "dirt", "sand", "snow", "path", "gravel", "stone", "cobble",
        ] {
            assert!(slab_id(id(name), SlabHalf::Bottom).is_some(), "{name}");
        }
    }

    #[test]
    fn the_engine_marks_agree_with_the_table() {
        crate::models::register();
        for &(base, bottom, top) in SLABS.iter() {
            for (n, half) in [(bottom, SlabHalf::Bottom), (top, SlabHalf::Top)] {
                let info = terrane_core::block::slab_info(id(n)).expect(n);
                assert_eq!((info.base, info.half), (id(base), half), "{n}");
                assert!(!terrane_core::block::is_prop_block(id(n)), "{n}");
                assert!(terrane_core::block::collider(id(n)).is_some(), "{n}");
            }
            // Either half names the same group: a break drops the bottom slab.
            assert_eq!(terrane_core::model::base(id(top)), id(bottom));
        }
        for &(_, fence) in FENCES.iter().chain(WALLS.iter()) {
            let f = id(fence);
            assert!(terrane_core::block::is_prop_block(f), "{fence}");
            let c = terrane_core::block::collider(f).expect(fence);
            assert!(c[4] > 1.0, "a fence is taller than a block to the body");
        }
    }

    fn row(pieces: &[(i32, i32, BlockId)]) -> impl Fn(i32, i32, i32) -> BlockId + '_ {
        move |dx, dy, dz| {
            pieces
                .iter()
                .find(|&&(x, z, _)| (x, z) == (dx, dz) && dy == 0)
                .map_or(0, |&(_, _, b)| b)
        }
    }

    #[test]
    fn a_lone_fence_has_no_rails_and_neighbours_join_it() {
        let f = fence_id(0);
        let stone = id("stone");
        assert_eq!(connections(&row(&[])), 0);
        assert_eq!(connections(&row(&[(1, 0, f)])), 0b0001);
        assert_eq!(connections(&row(&[(-1, 0, f), (0, 1, stone)])), 0b0110);
        // Leaves, water and slabs do not join.
        assert_eq!(
            connections(&row(&[(1, 0, id("leaf")), (0, 1, id("water"))])),
            0
        );
        assert_eq!(connections(&row(&[(1, 0, id("plank_slab"))])), 0);
    }

    #[test]
    fn a_diagonal_neighbour_gets_a_corner_rail_only_when_nothing_joins_them_already() {
        let f = fence_id(0);
        // North-east is (1, -1): bit 4.
        assert_eq!(connections(&row(&[(1, -1, f)])), 1 << 4);
        // A fence on a cell between the two already joins them: no corner rail.
        assert_eq!(connections(&row(&[(1, -1, f), (1, 0, f)])), 0b0001);
        assert_eq!(connections(&row(&[(1, -1, f), (0, -1, f)])), 0b1000);
        // Four diagonals, four corner rails.
        let corners = [(1, -1, f), (1, 1, f), (-1, 1, f), (-1, -1, f)];
        assert_eq!(connections(&row(&corners)), 0b1111_0000);
    }

    #[test]
    fn fence_pieces_fit_the_cell_and_differ() {
        let all = sprites();
        assert_eq!(all.len(), JOINERS * PIECES);
        let mut seen: Vec<&Vec<Voxel>> = Vec::new();
        for (name, v) in &all {
            assert!(!v.is_empty(), "{name}");
            assert!(v
                .iter()
                .all(|v| (v.x as i32) < G && (v.y as i32) < G && (v.z as i32) < G));
            assert!(!seen.contains(&v), "{name} repeats another piece");
            seen.push(v);
        }
    }

    #[test]
    fn rails_reach_their_cell_edge_and_the_post_the_top() {
        let edge =
            |i: usize, f: fn(&Voxel) -> u8, at: u8| piece_voxels(0, i).iter().any(|v| f(v) == at);
        assert!(edge(1, |v| v.x, 15) && !edge(1, |v| v.x, 0));
        assert!(edge(2, |v| v.x, 0) && !edge(2, |v| v.x, 15));
        assert!(edge(3, |v| v.z, 15) && !edge(3, |v| v.z, 0));
        assert!(edge(4, |v| v.z, 0) && !edge(4, |v| v.z, 15));
        // A corner rail reaches the corner it points to.
        let ne = piece_voxels(0, 5);
        assert!(ne.iter().any(|v| v.x == 15 && v.z == 0));
        assert!(edge(0, |v| v.y, 15) && edge(0, |v| v.y, 0));
    }

    #[test]
    fn two_halves_of_a_diagonal_meet_at_the_shared_corner() {
        // The north-east rail ends at (15, 0) of its cell; the cell to the north-east draws its south-west rail from
        // (0, 15): the two touch across the corner, so the rail is unbroken.
        let ne = piece_voxels(0, 5);
        let sw = piece_voxels(0, 7);
        assert!(ne.iter().any(|v| v.x == 15 && v.z == 0));
        assert!(sw.iter().any(|v| v.x == 0 && v.z == 15));
    }

    #[test]
    fn a_wall_joins_walls_fences_and_stone_and_is_one_item_per_stone() {
        let w = fence_id(FENCES.len());
        assert!(is_fence(w) && is_wall_index(fence_index(w).unwrap()));
        assert!(!is_wall_index(fence_index(fence_id(0)).unwrap()));
        let stone = id("stone");
        assert_eq!(connections(&row(&[(1, 0, w), (0, -1, stone)])), 0b1001);
        assert_eq!(connections(&row(&[(-1, 0, fence_id(0))])), 0b0010);
        assert_eq!(art_block(id("cobble_wall")), id("cobble"));
        for &(base, name) in WALLS.iter() {
            assert!(blocks::REGISTRY.id_of(base).is_some(), "{base}");
            assert!(is_fence(id(name)), "{name}");
        }
    }

    #[test]
    fn wall_arms_are_lower_than_the_post_and_reach_the_cell_edge() {
        let i = FENCES.len();
        let top = |p: usize| piece_voxels(i, p).iter().map(|v| v.y).max().unwrap();
        assert_eq!(top(0), 15);
        assert!(top(1) < 15);
        assert!(piece_voxels(i, 1).iter().any(|v| v.x == 15));
        assert!(piece_voxels(i, 5).iter().any(|v| v.x == 15 && v.z == 0));
        assert!(piece_voxels(i, 7).iter().any(|v| v.x == 0 && v.z == 15));
    }

    #[test]
    fn every_slab_block_is_an_engine_slab_with_its_base() {
        crate::models::register();
        let mut n = 0;
        for d in blocks::DEFS.iter() {
            if !matches!(d.shape, terrane_core::registry::Shape::Slab { .. }) {
                continue;
            }
            n += 1;
            let info = terrane_core::block::slab_info(id(d.name))
                .unwrap_or_else(|| panic!("{} has no slab_info", d.name));
            assert_eq!(
                slab_of(id(d.name)).map(|s| s.0),
                Some(info.base),
                "{}",
                d.name
            );
        }
        assert!(n >= 70, "only {n} slab blocks found");
        for name in blocks::DEFS
            .iter()
            .map(|d| d.name)
            .filter(|n| n.ends_with("_slab"))
        {
            assert!(terrane_core::block::slab_info(id(name)).is_some(), "{name}");
        }
    }
}
