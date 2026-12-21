//! Orvale's model blocks: the lantern first. The engine's rules are in `terrane_core::model` (states, placement,
//! support, targeting); this file is the game's part: which block ids are the lantern's states, what each looks like,
//! and what can hold one.
//!
//! The lantern comes in six states, each its own block id (`blocks::DEFS`): standing on a block (`lantern`, the id the
//! item places), hanging from a block above (`lantern_hanging`) and mounted on the side of a block, one id for each
//! of the four directions the wall lies in (`lantern_wall_e`, `_w`, `_s`, `_n`). Each is a fine-voxel model on a
//! 16 grid (a sixteenth of a block per cell, finer than the tenth-block props, so a lantern's frame, glass bars and
//! glowing core read at a size of about a third of a block). Colours are flat palette values: a blue-slate frame, a
//! copper stepped cap, orange glass with a pale-gold core. No textures.
//!
//! Pictures: the `lantern_*` presets (`docs/REFERENCE.md`) and `cargo run --release -p orvale_core --bin spritesheet`.
use crate::blocks;
use std::collections::BTreeMap;
use terrane_core::block::BlockId;
use terrane_core::{
    block::{is_leaf, is_water, GLASS},
    fine::Voxel,
    model::{self, Attach, Dir, StateDef},
};

/// Cells per block edge of a lantern model.
pub const GRID: u8 = 16;
const G: i32 = GRID as i32;

type Rgb = [u8; 3];

/// Blue-slate iron: the frame, the cap and the handle. The shade is blue-purple, never black.
const FRAME: Rgb = [0x2C, 0x35, 0x54];
const FRAME_L: Rgb = [0x3E, 0x4A, 0x70];
const FRAME_D: Rgb = [0x26, 0x2E, 0x4A];
/// Copper: the corner bars and the band under the cap.
const COPPER: Rgb = [0x9A, 0x4E, 0x2A];
/// The glass: orange, darker at its top and bottom edge.
const PANE: Rgb = [0xE0, 0x7A, 0x2C];
const PANE_D: Rgb = [0xB8, 0x58, 0x24];
const EMBER: Rgb = [0xF7, 0xB4, 0x5A];
/// The flame behind the glass, pale gold.
pub const CORE: Rgb = [0xFD, 0xF0, 0x9A];

/// The lantern's states: block name, how it is held, sprite name. The first is the base: the id the item places.
pub const LANTERN: [(&str, Attach, &str); 6] = [
    ("lantern", Attach::Floor, "model_lantern_floor"),
    ("lantern_hanging", Attach::Ceiling, "model_lantern_hanging"),
    (
        "lantern_wall_e",
        Attach::Wall(Dir::East),
        "model_lantern_wall_e",
    ),
    (
        "lantern_wall_w",
        Attach::Wall(Dir::West),
        "model_lantern_wall_w",
    ),
    (
        "lantern_wall_s",
        Attach::Wall(Dir::South),
        "model_lantern_wall_s",
    ),
    (
        "lantern_wall_n",
        Attach::Wall(Dir::North),
        "model_lantern_wall_n",
    ),
];

/// The lantern state a block id is, if it is one.
pub fn attach_of(id: BlockId) -> Option<Attach> {
    let name = blocks::def(id)?.name;
    LANTERN
        .iter()
        .find(|(n, _, _)| *n == name)
        .map(|&(_, a, _)| a)
}

/// The block id of the lantern in a state. These are the ids of `LANTERN`'s entries in `blocks::DEFS` (a test checks).
pub const fn lantern_id(attach: Attach) -> BlockId {
    match attach {
        Attach::Floor => 16,
        Attach::Ceiling => 80,
        Attach::Wall(Dir::East) => 81,
        Attach::Wall(Dir::West) => 82,
        Attach::Wall(Dir::South) => 83,
        Attach::Wall(Dir::North) => 84,
    }
}

/// Voxels under construction: later writes replace earlier ones. A write outside the grid panics, so a mistake shows
/// in the tests and is not clipped.
#[derive(Default)]
pub(crate) struct Canvas {
    cells: BTreeMap<(u8, u8, u8), Rgb>,
}

impl Canvas {
    pub(crate) fn set(&mut self, x: i32, y: i32, z: i32, c: Rgb) {
        for v in [x, y, z] {
            assert!((0..G).contains(&v), "voxel outside grid: {x},{y},{z}");
        }
        self.cells.insert((x as u8, y as u8, z as u8), c);
    }

    /// An inclusive box.
    pub(crate) fn fill(&mut self, x: (i32, i32), y: (i32, i32), z: (i32, i32), c: Rgb) {
        for yy in y.0..=y.1 {
            for zz in z.0..=z.1 {
                for xx in x.0..=x.1 {
                    self.set(xx, yy, zz, c);
                }
            }
        }
    }

    /// The same model turned about the cell's vertical axis, so one wall lantern serves every direction. The model
    /// is drawn with its wall at the low-z edge (north); `quarter` turns carry that edge to east (1), south (2) or
    /// west (3).
    pub(crate) fn turned(&self, quarter: u8) -> Canvas {
        let mut out = Canvas::default();
        for (&(x, y, z), &c) in &self.cells {
            let (x, z) = (x as i32, z as i32);
            let (nx, nz) = match quarter % 4 {
                0 => (x, z),
                // wall edge z = 0 goes to x = 15
                1 => (G - 1 - z, x),
                2 => (G - 1 - x, G - 1 - z),
                _ => (z, G - 1 - x),
            };
            out.set(nx, y as i32, nz, c);
        }
        out
    }

    pub(crate) fn done(self) -> Vec<Voxel> {
        self.cells
            .into_iter()
            .map(|((x, y, z), rgb)| Voxel { x, y, z, rgb })
            .collect()
    }
}

/// The lantern itself, from its base up, on Nate's Blockbench proportions (`template_lantern.json`, 17 Dec 2026): a 6
/// by 6 body seven rows tall on cells 5 to 10 and a 4 by 4 cap two rows tall, `oy` up and `oz` along.
///
/// - y 0: base plate. y 1 to 5: four copper corner bars round four panes of glass, orange at the rim and pale gold
///   at the core. y 6: top frame. y 7: copper band. y 8: the cap's lid.
///
/// What sits on the cap depends on the state: a knob turned 45 degrees (standing), a short turned chain (hanging), both
/// drawn as their own props (`chains::more_props`), or a handle loop (on a wall bracket, `handle_loop`).
fn body(c: &mut Canvas, oy: i32, oz: i32) {
    let (lo, hi) = (5, 10);
    let z = |v: i32| v + oz;
    c.fill((lo, hi), (oy, oy), (z(lo), z(hi)), FRAME_D);
    // The glow inside: hidden, but it keeps the model solid so no gap shows between the panes.
    c.fill(
        (lo + 1, hi - 1),
        (oy + 1, oy + 5),
        (z(lo + 1), z(hi - 1)),
        CORE,
    );
    for yy in 1..=5 {
        for u in lo + 1..=hi - 1 {
            // The pane across the face: dark orange at the rim, bright orange between, the pale core in the middle.
            let k = u - (lo + 1); // 0 to 3 along the face
            let pane = match (yy, k) {
                (1 | 5, _) => PANE_D,
                (2, 1 | 2) => EMBER,
                (3 | 4, 1 | 2) => CORE,
                _ => PANE,
            };
            c.set(u, oy + yy, z(lo), pane);
            c.set(u, oy + yy, z(hi), pane);
            c.set(lo, oy + yy, z(u), pane);
            c.set(hi, oy + yy, z(u), pane);
        }
    }
    for yy in 1..=5 {
        for (x, zz) in [(lo, lo), (lo, hi), (hi, lo), (hi, hi)] {
            c.set(x, oy + yy, z(zz), COPPER);
        }
    }
    c.fill((lo, hi), (oy + 6, oy + 6), (z(lo), z(hi)), FRAME);
    c.fill((6, 9), (oy + 7, oy + 7), (z(6), z(9)), COPPER);
    c.fill((6, 9), (oy + 8, oy + 8), (z(6), z(9)), FRAME);
}

/// The handle loop of a lantern on a wall bracket, on its cap (`body` at `oy`, `oz`), in the x-y plane: a boss, a
/// bottom bar, two posts and a top bar, open in the middle so the bracket's arm passes through.
fn handle_loop(c: &mut Canvas, oy: i32, oz: i32) {
    let z = |v: i32| v + oz;
    c.fill((7, 8), (oy + 9, oy + 9), (z(7), z(8)), FRAME_L);
    c.fill((6, 9), (oy + 10, oy + 10), (z(7), z(8)), FRAME_L);
    c.fill((6, 6), (oy + 11, oy + 12), (z(7), z(8)), FRAME_L);
    c.fill((9, 9), (oy + 11, oy + 12), (z(7), z(8)), FRAME_L);
    c.fill((6, 9), (oy + 13, oy + 13), (z(7), z(8)), FRAME_L);
}

/// The lantern standing on a block. Its knob is drawn turned, as its own prop.
fn floor() -> Vec<Voxel> {
    let mut c = Canvas::default();
    body(&mut c, 0, 0);
    c.done()
}

/// The lantern hanging from the block above: one row up, so its turned chain (its own prop, rows 10 to 15) reaches the
/// top of the cell, as in Nate's `template_hanging_lantern.json`.
fn hanging() -> Vec<Voxel> {
    let mut c = Canvas::default();
    body(&mut c, 1, 0);
    c.done()
}

/// A lantern as an item shows it: standing, with its knob (not turned, so it reads as a plus in the hand).
pub fn item_voxels() -> Vec<Voxel> {
    let mut v = floor();
    v.extend(crate::chains::knob_voxels());
    v
}

/// The lantern on a bracket arm, drawn against the wall at the low-z edge: a plate on the wall, an arm that reaches
/// out over the lantern, a diagonal brace under it, and the lantern hanging from the arm by its handle.
fn wall_north() -> Canvas {
    let mut c = Canvas::default();
    body(&mut c, 0, 1);
    handle_loop(&mut c, 0, 1);
    // The plate on the wall.
    c.fill((6, 9), (8, 15), (0, 1), FRAME);
    c.fill((7, 8), (9, 14), (0, 0), FRAME_D);
    // The arm, out over the handle.
    c.fill((7, 8), (14, 15), (2, 9), FRAME);
    // The brace: from the plate up to the arm.
    for (zz, yy) in [(2, 9), (3, 10), (4, 11), (5, 12), (6, 13)] {
        c.fill((7, 8), (yy, yy), (zz, zz), FRAME);
    }
    c
}

/// The model of one state, by sprite name.
pub fn voxels_of(sprite: &str) -> Option<Vec<Voxel>> {
    Some(match sprite {
        "model_lantern_floor" => floor(),
        "model_lantern_hanging" => hanging(),
        "model_lantern_wall_n" => wall_north().done(),
        "model_lantern_wall_e" => wall_north().turned(1).done(),
        "model_lantern_wall_s" => wall_north().turned(2).done(),
        "model_lantern_wall_w" => wall_north().turned(3).done(),
        "model_anvil_x" => anvil().done(),
        "model_anvil_z" => anvil().turned(1).done(),
        "model_enchanting_table" => crate::enchant_table::table().done(),
        _ if sprite.starts_with("model_barrel") => return crate::barrel::voxels(sprite),
        _ if sprite.starts_with("model_cutting_board") => return crate::cooking::voxels(sprite),
        _ if crate::villagers::stations::SPRITES.contains(&sprite) => {
            return crate::villagers::stations::voxels(sprite)
        }
        _ if sprite.starts_with("model_chain") => return crate::chains::voxels(sprite),
        _ if sprite.starts_with("wax_") => return crate::candles::voxels(sprite),
        _ if sprite.starts_with("model_torch") => return crate::torch::voxels_of(sprite),
        _ if sprite.starts_with("cake_") => return crate::cake::voxels(sprite),
        _ if sprite.starts_with("garden_") => return crate::garden_blocks::voxels(sprite),
        _ if sprite.starts_with("plate_") => return crate::plates::voxels(sprite),
        _ if sprite.starts_with("pot_") => return crate::flower_pots::voxels(sprite),
        _ if sprite.starts_with("model_ladder") => return crate::ladder::voxels(sprite),
        _ if sprite.starts_with("model_chest") => {
            let (_, i) = CHEST
                .iter()
                .zip(0usize..)
                .find(|((_, sp), _)| *sp == sprite)?;
            let (q, open) = ((i % 4) as u8, i >= 4);
            let c = if open {
                crate::chest_model::open_body()
            } else {
                crate::chest_model::closed()
            };
            c.turned(q).done()
        }
        _ => return None,
    })
}

/// The anvil, long axis along x: a stepped foot, a narrow waist, a wide face and a tapering horn on the low-x end.
fn anvil() -> Canvas {
    const BODY: Rgb = [0x4A, 0x50, 0x6E];
    const BODY_D: Rgb = [0x36, 0x3B, 0x58];
    const FACE: Rgb = [0x8C, 0x94, 0xB8];
    const EDGE: Rgb = [0x66, 0x6E, 0x92];
    let mut c = Canvas::default();
    c.fill((2, 13), (0, 2), (3, 12), BODY_D);
    c.fill((2, 13), (2, 2), (3, 12), BODY);
    c.fill((4, 11), (3, 4), (5, 10), BODY);
    c.fill((5, 10), (5, 9), (5, 10), BODY_D);
    c.fill((4, 11), (10, 10), (4, 11), BODY);
    // The face: full width over the waist, the horn narrowing toward x = 0.
    c.fill((4, 15), (11, 15), (3, 12), BODY);
    c.fill((2, 3), (12, 15), (4, 11), BODY);
    c.fill((0, 1), (13, 15), (6, 9), BODY);
    c.fill((4, 15), (15, 15), (3, 12), FACE);
    c.fill((2, 3), (15, 15), (4, 11), FACE);
    c.fill((0, 1), (15, 15), (6, 9), FACE);
    c.fill((4, 15), (15, 15), (3, 3), EDGE);
    c.fill((4, 15), (15, 15), (12, 12), EDGE);
    c
}

/// The anvil's two sprites, long axis along x and along z (`blocks::STATION_DEFS`).
pub const ANVIL: [(&str, &str); 2] = [("anvil", "model_anvil_x"), ("anvil_z", "model_anvil_z")];

/// The enchanting table's sprite (`enchant_table::table`); the book above it is drawn live (`enchant_table`).
pub const TABLE_MODEL: (&str, &str) = ("enchanting_table", "model_enchanting_table");

/// The chest's two states: the whole chest with its lid shut, and the body alone while the lid is up
/// (`chest_model`; the lid is drawn live).
pub const CHEST: [(&str, &str); 8] = [
    ("chest", "model_chest"),
    ("chest_w", "model_chest_w"),
    ("chest_n", "model_chest_n"),
    ("chest_e", "model_chest_e"),
    ("chest_open", "model_chest_open"),
    ("chest_open_w", "model_chest_open_w"),
    ("chest_open_n", "model_chest_open_n"),
    ("chest_open_e", "model_chest_open_e"),
];

/// The chest state facing `quarter` (0 south, 1 west, 2 north, 3 east: where its clasp points), lid shut or `open`.
pub fn chest_state(quarter: u8, open: bool) -> BlockId {
    let i = (quarter % 4) as usize + if open { 4 } else { 0 };
    blocks::REGISTRY.id_of(CHEST[i].0).expect("chest block")
}

/// Which way a chest block faces (0 south, 1 west, 2 north, 3 east), and `None` for any other block.
pub fn chest_quarter(id: BlockId) -> Option<u8> {
    let name = blocks::def(id)?.name;
    CHEST
        .iter()
        .position(|(n, _)| *n == name)
        .map(|i| (i % 4) as u8)
}

/// The chest a player placing it while looking along `look` gets: the clasp faces them.
pub fn chest_for_look(look: [f32; 3]) -> BlockId {
    let q = if look[0].abs() >= look[2].abs() {
        if look[0] > 0.0 {
            1
        } else {
            3
        }
    } else if look[2] > 0.0 {
        2
    } else {
        0
    };
    chest_state(q, false)
}

/// Every model sprite, in a fixed order, for the sprite table (`sprites::all`).
pub fn sprites() -> Vec<(&'static str, Vec<Voxel>)> {
    LANTERN
        .iter()
        .map(|&(_, _, sprite)| (sprite, voxels_of(sprite).expect("lantern sprite")))
        .chain(
            ANVIL
                .iter()
                .map(|&(_, sprite)| (sprite, voxels_of(sprite).expect("anvil sprite"))),
        )
        .chain(std::iter::once((
            TABLE_MODEL.1,
            voxels_of(TABLE_MODEL.1).expect("table sprite"),
        )))
        .chain(
            CHEST
                .iter()
                .map(|&(_, sprite)| (sprite, voxels_of(sprite).expect("chest sprite"))),
        )
        .chain(
            crate::barrel::BARREL
                .iter()
                .map(|&(_, sprite)| (sprite, voxels_of(sprite).expect("barrel sprite"))),
        )
        .chain(
            crate::ladder::LADDER
                .iter()
                .map(|&(_, _, sprite)| (sprite, voxels_of(sprite).expect("ladder sprite"))),
        )
        .chain(
            crate::chains::CHAIN
                .iter()
                .map(|&(_, _, sprite)| (sprite, voxels_of(sprite).expect("chain sprite"))),
        )
        .chain(crate::candles::sprites())
        .chain(crate::torch::sprites())
        .chain(crate::cake::sprites())
        .chain(crate::plates::sprites())
        .chain(crate::orchard::sprites())
        .chain(crate::garden_blocks::sprites())
        .chain(crate::flower_pots::sprites())
        .chain(
            crate::cooking::BOARD_SPRITES
                .iter()
                .map(|&sprite| (sprite, voxels_of(sprite).expect("board sprite"))),
        )
        .chain(
            crate::villagers::stations::SPRITES
                .iter()
                .map(|&sprite| (sprite, voxels_of(sprite).expect("job station sprite"))),
        )
        .collect()
}

/// The sprite a model state block is drawn with, by block id. `None` for any other block.
pub fn sprite_of(block: BlockId) -> Option<&'static str> {
    // One table read: the lantern's states are looked up by name once (the mesher asks for every placed prop).
    static TABLE: std::sync::OnceLock<Vec<Option<&'static str>>> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| {
        let mut t = vec![None; terrane_core::block::ID_SPACE];
        for id in 0..=BlockId::MAX {
            if let Some(def) = blocks::def(id) {
                t[id as usize] = LANTERN
                    .iter()
                    .find(|(n, _, _)| *n == def.name)
                    .map(|&(_, _, sprite)| sprite)
                    .or_else(|| {
                        ANVIL
                            .iter()
                            .find(|(n, _)| *n == def.name)
                            .map(|&(_, sprite)| sprite)
                    })
                    .or((def.name == TABLE_MODEL.0).then_some(TABLE_MODEL.1))
                    .or_else(|| {
                        CHEST
                            .iter()
                            .find(|(n, _)| *n == def.name)
                            .map(|&(_, sprite)| sprite)
                    })
                    .or_else(|| {
                        crate::barrel::BARREL
                            .iter()
                            .find(|(n, _)| *n == def.name)
                            .map(|&(_, sprite)| sprite)
                    })
                    .or_else(|| {
                        crate::ladder::LADDER
                            .iter()
                            .find(|(n, _, _)| *n == def.name)
                            .map(|&(_, _, sprite)| sprite)
                    })
                    .or_else(|| {
                        crate::chains::CHAIN
                            .iter()
                            .find(|(n, _, _)| *n == def.name)
                            .map(|&(_, _, sprite)| sprite)
                    })
                    .or_else(|| crate::candles::sprite(def.name))
                    .or_else(|| crate::cake::sprite(def.name))
                    .or_else(|| crate::plates::sprite(def.name))
                    .or_else(|| crate::orchard::sprite(def.name))
                    .or_else(|| crate::garden_blocks::sprite(def.name))
                    .or_else(|| crate::flower_pots::sprite(def.name))
                    .or_else(|| crate::torch::sprite_of(id))
                    .or_else(|| crate::cooking::board_sprite(def.name))
                    .or_else(|| crate::villagers::stations::sprite(def.name));
            }
        }
        t
    })[block as usize]
}

/// The box of a sprite's voxels (tests).
#[cfg(test)]
pub(crate) fn bounds_of_sprite(sprite: &str) -> [f32; 6] {
    bounds(&voxels_of(sprite).expect("sprite"))
}

/// `bounds` for the model modules (candles).
pub(crate) fn bounds_pub(voxels: &[Voxel]) -> [f32; 6] {
    bounds(voxels)
}

/// The box of a model's voxels in block units from the cell corner: what the aim hits.
pub(crate) fn bounds(voxels: &[Voxel]) -> [f32; 6] {
    let mut b = [f32::MAX, f32::MAX, f32::MAX, f32::MIN, f32::MIN, f32::MIN];
    for v in voxels {
        for (a, p) in [v.x, v.y, v.z].into_iter().enumerate() {
            b[a] = b[a].min(p as f32 / GRID as f32);
            b[a + 3] = b[a + 3].max((p as f32 + 1.0) / GRID as f32);
        }
    }
    b
}

/// Tells the engine the game's model groups, and which of their blocks give light. Called with the prop blocks
/// (`ground::mark_prop_blocks`), once before the world is meshed. A second call changes nothing.
pub fn register() {
    let lantern: Vec<StateDef> = LANTERN
        .iter()
        .map(|&(name, attach, sprite)| {
            StateDef::held(
                blocks::REGISTRY.id_of(name).expect("lantern block"),
                attach,
                bounds(&voxels_of(sprite).expect("lantern sprite")),
            )
        })
        .collect();
    // The slabs and fences are model groups too (their boxes, their states, what a break drops).
    let carpentry = crate::carpentry::groups();
    let doors = crate::doors::groups();
    let beds = crate::beds::groups();
    crate::farming::register();
    let anvils = anvil_groups();
    let table = table_group();
    let mut groups: Vec<&[StateDef]> = vec![&lantern];
    groups.extend(anvils.iter().map(|g| g.as_slice()));
    groups.push(&table);
    let torch = crate::torch::group();
    groups.push(&torch);
    let chests = chest_groups();
    groups.extend(chests.iter().map(|g| g.as_slice()));
    let barrels = barrel_groups();
    groups.extend(barrels.iter().map(|g| g.as_slice()));
    let ladders = ladder_groups();
    groups.extend(ladders.iter().map(|g| g.as_slice()));
    let chains = chain_groups();
    groups.extend(chains.iter().map(|g| g.as_slice()));
    let bars = crate::iron_bars::group();
    if !bars.is_empty() {
        groups.push(&bars);
    }
    let boards = board_groups();
    groups.extend(boards.iter().map(|g| g.as_slice()));
    let jobs = job_station_groups();
    groups.extend(jobs.iter().map(|g| g.as_slice()));
    groups.extend(carpentry.iter().map(|g| g.as_slice()));
    // The stairs: prop blocks with a collision rule, and each state drops the bag's stair (not a model group).
    crate::stairs::register_shapes();
    crate::panes::register_shapes();
    crate::iron_bars::register_shapes();
    groups.extend(doors.iter().map(|g| g.as_slice()));
    groups.extend(beds.iter().map(|g| g.as_slice()));
    let trapdoors = crate::trapdoors::groups();
    groups.extend(trapdoors.iter().map(|g| g.as_slice()));
    let gates = crate::fence_gates::groups();
    groups.extend(gates.iter().map(|g| g.as_slice()));
    let signs = crate::signs::groups();
    groups.extend(signs.iter().map(|g| g.as_slice()));
    let banners = crate::banners::groups();
    groups.extend(banners.iter().map(|g| g.as_slice()));
    let cactus = crate::cactus::groups();
    groups.extend(cactus.iter().map(|g| g.as_slice()));
    let cane = crate::sugarcane::groups();
    groups.extend(cane.iter().map(|g| g.as_slice()));
    let bush = crate::cherry_bush::groups();
    groups.extend(bush.iter().map(|g| g.as_slice()));
    let saplings = crate::saplings::groups();
    groups.extend(saplings.iter().map(|g| g.as_slice()));
    let snow = crate::snow_layers::groups();
    groups.extend(snow.iter().map(|g| g.as_slice()));
    // The candles: one group per state, lit states marked as light sources (`candles::groups`).
    let candles = crate::candles::groups();
    groups.extend(candles.iter().map(|g| g.as_slice()));
    // The carrot cake: four floor models, the whole one the base (`cake::groups`).
    let cakes = crate::cake::groups();
    groups.extend(cakes.iter().map(|g| g.as_slice()));
    // The pressure plates: an up and a pressed state each, the pressed one breaking into the item (`plates::groups`).
    let plates = crate::plates::groups();
    groups.extend(plates.iter().map(|g| g.as_slice()));
    // The Garden's fixtures: sprinkler, scarecrow, trellis, hedge, bridge, compost heap, seed bin, weeds, thornbush.
    let garden = crate::garden_blocks::groups();
    groups.extend(garden.iter().map(|g| g.as_slice()));
    // The flower pots: the empty pot and each potted plant, floor models that collide with the pot (`flower_pots::groups`).
    let pots = crate::flower_pots::groups();
    groups.extend(pots.iter().map(|g| g.as_slice()));
    // The orchard's hanging fruit and the stalks picked fruit leave (`orchard::groups`).
    let orchard = crate::orchard::groups();
    groups.extend(orchard.iter().map(|g| g.as_slice()));
    model::register(&groups);
    crate::crop_models::register_aim_boxes();
    // Solid cuboids are aimed by their box, not their silhouette: the irrigation trough would otherwise be outlined
    // with a notch cut from its top, and a chest or barrel with its lid line. Crops and plants keep the silhouette.
    for id in 0..=terrane_core::block::BlockId::MAX {
        if terrane_core::model::is_model(id)
            && (crate::irrigation::is_channel(id)
                || blocks::def(id).is_some_and(|d| CHEST.iter().any(|(n, _)| *n == d.name))
                || crate::barrel::is_barrel(id)
                || blocks::def(id).is_some_and(|d| {
                    matches!(d.name, "compost_heap" | "seed_bin" | "shipping_crate")
                        || crate::villagers::stations::FACING_NAMES.contains(&d.name)
                        || d.name.starts_with(crate::cooking::BOARD_NAME)
                }))
        {
            terrane_core::model::mark_box_outline(id);
        }
    }
    // The irrigation channel's aimed outline follows its stone (`edge_outline`): the trough, the lips and the drains,
    // the same dry or wet.
    for (sprite, along_z) in [
        ("garden_irrigation_channel", false),
        ("garden_irrigation_channel_z", true),
    ] {
        let ids: Vec<_> = crate::irrigation::channel_ids(along_z);
        let voxels = crate::garden_blocks::voxels(sprite).unwrap_or_default();
        terrane_core::edge_outline::register(
            &ids,
            terrane_core::edge_outline::Shape::from_voxels(voxels.iter().map(|v| [v.x, v.y, v.z])),
        );
    }
    terrane_core::flames::register(crate::candles::flames());
    // Every block table entry with a `light` level is a light source at that level (lanterns, the burning furnace in
    // every facing, glow stone, and any later source such as candles): one place, so a new source needs only its
    // table line. The light flood (`terrane_core::light`) reads the level.
    register_lights();
    // Lantern states share the lantern's level: their table entries carry it, this only makes sure of it.
    for d in &lantern {
        let level = blocks::REGISTRY.get(d.id).map_or(0, |b| b.light);
        terrane_core::block::mark_light(d.id, level.max(1));
    }
}

/// Marks every block whose table entry gives off light (`BlockDef::light` above 0) as a light source at that level.
pub fn register_lights() {
    for id in 0..blocks::REGISTRY.len() {
        let Ok(id) = terrane_core::block::BlockId::try_from(id) else {
            break;
        };
        if let Some(d) = blocks::REGISTRY.get(id) {
            if d.light > 0 {
                terrane_core::block::mark_light(id, d.light);
            }
        }
    }
}

/// The anvil's two orientations as model groups: each stands anywhere, has a body-sized collider, and breaks into
/// the `anvil` item.
fn anvil_groups() -> Vec<Vec<StateDef>> {
    let base = blocks::REGISTRY.id_of("anvil").expect("anvil block");
    ANVIL
        .iter()
        .map(|&(name, sprite)| {
            let id = blocks::REGISTRY.id_of(name).expect("anvil block");
            let b = bounds(&voxels_of(sprite).expect("anvil sprite"));
            vec![StateDef {
                id,
                attach: Attach::Floor,
                bounds: b,
                collide: Some(b),
                free: true,
                prop: true,
                joins: false,
                base_override: (id != base).then_some(base),
            }]
        })
        .collect()
}

/// The enchanting table: one state, stands anywhere, body-sized collider.
fn table_group() -> Vec<StateDef> {
    let id = blocks::REGISTRY.id_of(TABLE_MODEL.0).expect("table block");
    let b = bounds(&voxels_of(TABLE_MODEL.1).expect("table sprite"));
    vec![StateDef {
        id,
        attach: Attach::Floor,
        bounds: b,
        collide: Some(b),
        free: true,
        prop: true,
        joins: false,
        base_override: None,
    }]
}

/// The chest's two states: stand anywhere, a body-sized collider, and both break into the `chest` item.
fn chest_groups() -> Vec<Vec<StateDef>> {
    let base = blocks::REGISTRY.id_of(CHEST[0].0).expect("chest block");
    let b = bounds(&voxels_of(CHEST[0].1).expect("chest sprite"));
    CHEST
        .iter()
        .map(|&(name, _)| {
            let id = blocks::REGISTRY.id_of(name).expect("chest block");
            vec![StateDef {
                id,
                attach: Attach::Floor,
                bounds: b,
                collide: Some(b),
                free: true,
                prop: true,
                joins: false,
                base_override: (id != base).then_some(base),
            }]
        })
        .collect()
}

/// The barrel's eight states: each its own group, like the chest's (the whole barrel is one model on the floor).
fn barrel_groups() -> Vec<Vec<StateDef>> {
    let base = blocks::REGISTRY
        .id_of(crate::barrel::BARREL[0].0)
        .expect("barrel block");
    let b = bounds(&voxels_of(crate::barrel::BARREL[0].1).expect("barrel sprite"));
    crate::barrel::BARREL
        .iter()
        .map(|&(name, _)| {
            let id = blocks::REGISTRY.id_of(name).expect("barrel block");
            vec![StateDef {
                id,
                attach: Attach::Floor,
                bounds: b,
                collide: Some(b),
                free: true,
                prop: true,
                joins: false,
                base_override: (id != base).then_some(base),
            }]
        })
        .collect()
}

/// The villager job blocks (`villagers::stations`): each facing its own group, standing on any floor, solid to the
/// body within its model's bounds.
fn job_station_groups() -> Vec<Vec<StateDef>> {
    use crate::villagers::stations::{FACING_NAMES, SPRITES, STATIONS};
    FACING_NAMES
        .iter()
        .zip(SPRITES)
        .enumerate()
        .map(|(i, (name, sprite))| {
            let id = blocks::REGISTRY.id_of(name).expect("job station block");
            let base = blocks::REGISTRY
                .id_of(STATIONS[i / 4].name)
                .expect("job station block");
            let b = bounds(&voxels_of(sprite).expect("job station sprite"));
            vec![StateDef {
                id,
                attach: Attach::Floor,
                bounds: b,
                collide: Some(b),
                free: true,
                prop: true,
                joins: false,
                base_override: (id != base).then_some(base),
            }]
        })
        .collect()
}

/// The cutting board's four facings: each its own group, like the barrel's, standing on any floor.
fn board_groups() -> Vec<Vec<StateDef>> {
    let base = blocks::REGISTRY
        .id_of(crate::cooking::BOARD_NAME)
        .expect("cutting board block");
    let b = bounds(&voxels_of(crate::cooking::BOARD_SPRITES[0]).expect("board sprite"));
    crate::cooking::BOARD_SPRITES
        .iter()
        .zip(["", "_w", "_n", "_e"])
        .map(|(_, suffix)| {
            let name = format!("{}{suffix}", crate::cooking::BOARD_NAME);
            let id = blocks::REGISTRY.id_of(&name).expect("cutting board block");
            vec![StateDef {
                id,
                attach: Attach::Floor,
                bounds: b,
                collide: Some(b),
                free: true,
                prop: true,
                joins: false,
                base_override: (id != base).then_some(base),
            }]
        })
        .collect()
}

/// The ladder on each wall: a held wall model the body walks through. Its states are marked as climb blocks, so the
/// body climbs in them (`terrane_core::player`).
fn ladder_groups() -> Vec<Vec<StateDef>> {
    // One group for all four walls: `model::choose` picks the wall the player clicks, as it does for the lantern.
    let base = blocks::REGISTRY
        .id_of(crate::ladder::LADDER[0].0)
        .expect("ladder block");
    let group = crate::ladder::LADDER
        .iter()
        .map(|&(name, attach, sprite)| {
            let id = blocks::REGISTRY.id_of(name).expect("ladder block");
            terrane_core::block::mark_climb_block(id);
            StateDef {
                base_override: (id != base).then_some(base),
                ..StateDef::held(
                    id,
                    attach,
                    bounds(&voxels_of(sprite).expect("ladder sprite")),
                )
            }
        })
        .collect();
    vec![group]
}

/// The chain's six states as one group: `model::choose` takes the clicked face's state, so the top of a block asks for
/// a chain standing on it, the underside for one hanging from it, and a side for a chain running out from that wall.
fn chain_groups() -> Vec<Vec<StateDef>> {
    let base = blocks::REGISTRY
        .id_of(crate::chains::CHAIN[0].0)
        .expect("chain block");
    let group = crate::chains::CHAIN
        .iter()
        .map(|&(name, attach, sprite)| {
            let id = blocks::REGISTRY.id_of(name).expect("chain block");
            StateDef {
                base_override: (id != base).then_some(base),
                ..StateDef::held(
                    id,
                    attach,
                    bounds(&voxels_of(sprite).expect("chain sprite")),
                )
            }
        })
        .collect();
    vec![group]
}

/// Whether `id` is only a state of another block: a chest turned or open, the anvil's second orientation, a burning
/// furnace. Such a block is what a placement or the app's swap makes, never an item of its own.
pub fn is_variant(id: BlockId) -> bool {
    blocks::def(id).is_some_and(|d| {
        d.name == "anvil_z"
            || (crate::furnace_face::is_furnace(id) && d.name != "furnace")
            || (crate::barrel::is_barrel(id) && d.name != "barrel")
            || (crate::ladder::is_ladder(id) && d.name != "ladder")
            || (crate::chains::is_chain(id) && d.name != "chain")
            || crate::cooking::is_variant(id)
            || crate::irrigation::is_fall(id)
            || (crate::irrigation::is_channel(id) && d.name != "irrigation_channel")
            || crate::cake::base_name(d.name).is_some_and(|b| b != d.name)
            || crate::plates::base_name(d.name).is_some()
            || crate::flower_pots::is_potted(id)
            || CHEST.iter().skip(1).any(|(n, _)| *n == d.name)
    })
}

/// Whether `id` is the chest with its lid shut (the one a player places).
pub fn is_chest(id: BlockId) -> bool {
    blocks::def(id).is_some_and(|d| d.name == CHEST[0].0)
}

/// Whether `id` is the enchanting table.
pub fn is_table(id: BlockId) -> bool {
    blocks::def(id).is_some_and(|d| d.name == TABLE_MODEL.0)
}

/// The anvil block that fits a player looking along `look`: its long axis lies across the view, as in Minecraft.
pub fn anvil_for_look(look: [f32; 3]) -> BlockId {
    let name = if look[0].abs() >= look[2].abs() {
        "anvil_z"
    } else {
        "anvil"
    };
    blocks::REGISTRY.id_of(name).expect("anvil block")
}

/// Whether `id` is either orientation of the anvil.
pub fn is_anvil(id: BlockId) -> bool {
    blocks::def(id).is_some_and(|d| ANVIL.iter().any(|(n, _)| *n == d.name))
}

/// Whether `support` (the block in the cell a model state leans on) can hold it. A whole solid cube can: stone, wood,
/// earth. Air, water, plants, leaves, glass and other models cannot, so a lantern never hangs from a leaf or stands on
/// a flower. Fence posts and slabs hold it on their flat faces (below), so a lamppost can hang its lantern from a fence.
pub fn supports(support: BlockId, attach: Attach) -> bool {
    // A slab holds what touches its flat face: a lantern stands on a top slab (its top is the cell's top) and hangs
    // from a bottom slab (its underside is the cell's bottom). A fence post holds a lantern on its top and under it.
    if let Some((_, half)) = crate::carpentry::slab_of(support) {
        return matches!(
            (attach, half),
            (Attach::Floor, terrane_core::block::SlabHalf::Top)
                | (Attach::Ceiling, terrane_core::block::SlabHalf::Bottom)
        );
    }
    if crate::carpentry::is_fence(support) {
        return matches!(attach, Attach::Floor | Attach::Ceiling);
    }
    // A stair has one whole flat face: the underside of a bottom stair and the top of a top one (the rest is stepped).
    if let Some((_, stair)) = crate::stairs::stair_of(support) {
        return matches!(
            (attach, stair.half),
            (Attach::Ceiling, crate::stairs::Half::Bottom)
                | (Attach::Floor, crate::stairs::Half::Top)
        );
    }
    // A chain holds what touches its ends: a lantern or another chain hangs from the underside of any chain (a
    // horizontal one is drawn along the bottom of its cell, a standing one reaches the bottom of the cell above), a
    // standing chain or lantern rests on the top of an upright one, and a chain runs on from the end of one that
    // points the same way.
    if let Some(a) = crate::chains::attach_of(support) {
        let upright = matches!(a, Attach::Floor | Attach::Ceiling);
        return match attach {
            Attach::Ceiling => true,
            Attach::Floor => upright,
            Attach::Wall(d) => !upright && crate::chains::same_axis(a, d),
        };
    }
    // A cactus grows on a cactus: a stem stands on its own kind.
    if attach == Attach::Floor && crate::cactus::is_cactus(support) {
        return true;
    }
    // Sugarcane grows on sugarcane too.
    if attach == Attach::Floor && crate::sugarcane::is_cane(support) {
        return true;
    }
    blocks::def(support).is_some_and(|d| {
        d.solid
            && d.shape == terrane_core::registry::Shape::Cube
            && !is_water(support)
            && !is_leaf(support)
            && support != GLASS
    })
}

/// The lantern lab: a floating stone platform that shows every state of the lantern (and the way each is held), for
/// captures and scripted placement (`TERRANE_LANTERN_LAB`, see `docs/REFERENCE.md`). It is built into a world that
/// never saves. It sits on the chunk borders x = 512 and z = 512 on purpose: the pillar's two wall lanterns on each side
/// lean across a border, so the shots and the checks cover blocks that span chunks.
pub const LAB_BASE: [i32; 3] = [512, 180, 512];

/// The blocks of the lab, by world cell: stone platform, a pillar with a wall lantern on every side, floor lanterns, a
/// beam and a lamppost with hanging lanterns, and a wall under a roof overhang with a hanging lantern and two wall ones.
pub fn lab_cells() -> Vec<([i32; 3], BlockId)> {
    let id = |n: &str| blocks::REGISTRY.id_of(n).expect(n);
    let (stone, cobble, trunk, plank) = (id("stone"), id("cobble"), id("trunk"), id("plank"));
    let l = |a: Attach| lantern_id(a);
    let [bx, by, bz] = LAB_BASE;
    let at = |x: i32, y: i32, z: i32| [bx + x, by + y, bz + z];
    let mut out: Vec<([i32; 3], BlockId)> = Vec::new();
    for x in -8..=8 {
        for z in -8..=8 {
            out.push((at(x, 0, z), cobble));
        }
    }
    // The pillar on the corner of four chunks: x 0 to 1, z -1 to 0, four blocks tall.
    for x in 0..=1 {
        for z in -1..=0 {
            for y in 1..=4 {
                out.push((at(x, y, z), stone));
            }
        }
    }
    out.push((at(-1, 3, -1), l(Attach::Wall(Dir::East))));
    out.push((at(-1, 3, 0), l(Attach::Wall(Dir::East))));
    out.push((at(2, 3, -1), l(Attach::Wall(Dir::West))));
    out.push((at(0, 3, -2), l(Attach::Wall(Dir::South))));
    out.push((at(1, 3, 1), l(Attach::Wall(Dir::North))));
    // Standing lanterns: one on the platform, one on top of the pillar.
    out.push((at(-4, 1, -4), l(Attach::Floor)));
    out.push((at(0, 5, -1), l(Attach::Floor)));
    // A beam on two posts, with two lanterns hanging under it.
    for x in [4, 8] {
        for y in 1..=3 {
            out.push((at(x, y, -4), trunk));
        }
    }
    for x in 4..=8 {
        out.push((at(x, 4, -4), plank));
    }
    out.push((at(5, 3, -4), l(Attach::Ceiling)));
    out.push((at(7, 3, -4), l(Attach::Ceiling)));
    // A lamppost: a trunk post, a plank arm and a lantern hanging from the arm.
    for y in 1..=5 {
        out.push((at(4, y, 3), trunk));
    }
    out.push((at(5, 5, 3), plank));
    out.push((at(5, 4, 3), l(Attach::Ceiling)));
    // A wall with a roof that overhangs three blocks: a hanging lantern under it and two on the wall.
    for x in -8..=-2 {
        for y in 1..=4 {
            out.push((at(x, y, 7), stone));
        }
        for z in 4..=7 {
            out.push((at(x, 5, z), plank));
        }
    }
    out.push((at(-5, 4, 5), l(Attach::Ceiling)));
    out.push((at(-7, 3, 6), l(Attach::Wall(Dir::South))));
    out.push((at(-3, 3, 6), l(Attach::Wall(Dir::South))));
    // Torches (`torch`): floor ones in a row on the platform, wall ones on the stone wall beside the lanterns.
    for x in [-6, -4, -2] {
        out.push((at(x, 1, 3), id("torch")));
        out.push((at(x, 2, 6), id("torch_wall_s")));
    }
    out.push((at(2, 3, 0), id("torch_wall_w")));
    out.push((at(0, 3, 1), id("torch_wall_n")));
    out
}

/// The light stress field (`TERRANE_LANTERN_LAB=stress`, light overhaul, 17 Dec 2026), beside the lab: hundreds of
/// light sources at once. A 48 by 48 platform with a standing lantern every third block (256), a row of glow stone
/// pillars, a packed block of 64 lanterns side by side (the worst crowd: their light must not add up past one), and a
/// closed plank cabin with a doorway, two lanterns and a lit furnace for the cosy interior look.
pub const STRESS_BASE: [i32; 3] = [560, 180, 512];

pub fn stress_cells() -> Vec<([i32; 3], BlockId)> {
    let id = |n: &str| blocks::REGISTRY.id_of(n).expect(n);
    let (cobble, glow, plank, trunk, furnace) = (
        id("cobble"),
        id("glow_stone"),
        id("plank"),
        id("trunk"),
        id("furnace_lit"),
    );
    let floor = lantern_id(Attach::Floor);
    let hang = lantern_id(Attach::Ceiling);
    let [bx, by, bz] = STRESS_BASE;
    let at = |x: i32, y: i32, z: i32| [bx + x, by + y, bz + z];
    let mut out: Vec<([i32; 3], BlockId)> = Vec::new();
    for x in -24..24 {
        for z in -24..24 {
            out.push((at(x, 0, z), cobble));
        }
    }
    // The grid of standing lanterns over the south half.
    for x in (-24..24).step_by(3) {
        for z in (0..24).step_by(3) {
            out.push((at(x, 1, z), floor));
        }
    }
    // Glow stone pillars along the north edge, two blocks tall.
    for x in (-22..24).step_by(4) {
        out.push((at(x, 1, -23), glow));
        out.push((at(x, 2, -23), glow));
    }
    // 64 lanterns packed into an 8 by 8 square.
    for x in -20..-12 {
        for z in -16..-8 {
            out.push((at(x, 1, z), floor));
        }
    }
    // The cabin: plank walls 9 by 9, three high, a doorway on its south side, a plank roof, trunk corners.
    let (cx, cz): (i32, i32) = (8, -14);
    for x in cx - 4..=cx + 4 {
        for z in cz - 4..=cz + 4 {
            let edge = (x - cx).abs() == 4 || (z - cz).abs() == 4;
            let corner = (x - cx).abs() == 4 && (z - cz).abs() == 4;
            for y in 1..=3 {
                let door = z == cz + 4 && x == cx && y <= 2;
                if edge && !door {
                    out.push((at(x, y, z), if corner { trunk } else { plank }));
                }
            }
            out.push((at(x, 4, z), plank));
        }
    }
    out.push((at(cx - 2, 3, cz - 2), hang));
    out.push((at(cx + 2, 3, cz + 1), hang));
    out.push((at(cx, 1, cz - 3), furnace));
    out
}

/// The stress field's capture views (`lantern_lab_stress`): the whole field from above, the packed block close up and
/// the cabin from its doorway.
pub fn stress_views() -> Vec<(&'static str, [f32; 3], f32, f32)> {
    let [bx, by, bz] = STRESS_BASE;
    let p = |x: f32, y: f32, z: f32| [bx as f32 + x, by as f32 + y, bz as f32 + z];
    vec![
        (
            "lantern_lab_stress_field",
            p(0.0, 22.0, 40.0),
            -std::f32::consts::FRAC_PI_2,
            -0.55,
        ),
        (
            "lantern_lab_stress_packed",
            p(-16.0, 5.0, 0.0),
            -std::f32::consts::FRAC_PI_2,
            -0.35,
        ),
        (
            "lantern_lab_stress_cabin",
            p(8.5, 2.6, -11.0),
            -std::f32::consts::FRAC_PI_2,
            -0.12,
        ),
    ]
}

/// The lab's capture views: name, eye, yaw and pitch (`yaw = atan2(dz, dx)`), each looking at one group of lanterns.
pub fn lab_views() -> Vec<(&'static str, [f32; 3], f32, f32)> {
    let [bx, by, bz] = LAB_BASE;
    let p = |x: f32, y: f32, z: f32| [bx as f32 + x, by as f32 + y, bz as f32 + z];
    vec![
        ("lantern_lab_pillar_se", p(5.0, 4.6, 4.8), -2.30, -0.22),
        ("lantern_lab_pillar_nw", p(-4.5, 4.6, -4.8), 0.74, -0.20),
        ("lantern_lab_floor", p(-7.0, 2.6, -7.0), 0.79, -0.22),
        (
            "lantern_lab_beam",
            p(6.5, 3.6, -8.5),
            std::f32::consts::FRAC_PI_2,
            -0.04,
        ),
        (
            "lantern_lab_lamppost",
            p(4.6, 4.4, -1.2),
            std::f32::consts::FRAC_PI_2,
            -0.05,
        ),
        (
            "torch_lab",
            p(-4.0, 2.4, -1.0),
            std::f32::consts::FRAC_PI_2,
            -0.12,
        ),
        (
            "lantern_lab_house",
            p(-5.0, 3.8, -1.5),
            std::f32::consts::FRAC_PI_2,
            -0.05,
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_state_block_exists_and_is_a_model() {
        for &(name, _, sprite) in &LANTERN {
            let id = blocks::REGISTRY.id_of(name).expect(name);
            let d = blocks::def(id).unwrap();
            assert_eq!(d.shape, terrane_core::registry::Shape::Model, "{name}");
            assert!(!d.solid && d.light > 0, "{name}");
            assert_eq!(sprite_of(id), Some(sprite));
        }
        assert_eq!(blocks::REGISTRY.id_of("lantern"), Some(16));
    }

    #[test]
    fn the_lantern_ids_are_the_table_ids() {
        for &(name, attach, _) in &LANTERN {
            assert_eq!(
                blocks::REGISTRY.id_of(name),
                Some(lantern_id(attach)),
                "{name}"
            );
        }
    }

    #[test]
    fn the_models_fit_the_grid_and_differ() {
        let all = sprites();
        for (name, v) in &all {
            assert!(!v.is_empty(), "{name}");
            assert!(v.iter().all(|v| v.x < 16 && v.y < 16 && v.z < 16), "{name}");
            // Shade is blue-purple, never black.
            assert!(v
                .iter()
                .all(|v| v.rgb.iter().map(|&c| c as u32).sum::<u32>() >= 150));
        }
        let mut seen: Vec<&Vec<Voxel>> = Vec::new();
        for (name, v) in &all {
            // A chain looks the same hanging and standing, and lying east or west (Nate's one model, 17 Dec 2026).
            if name.starts_with("model_chain") {
                continue;
            }
            assert!(!seen.contains(&v), "{name} repeats another state");
            seen.push(v);
        }
    }

    #[test]
    fn the_hanging_lantern_reaches_the_ceiling_and_the_floor_one_the_floor() {
        let top = |s: &str| voxels_of(s).unwrap().iter().map(|v| v.y).max().unwrap();
        let bottom = |s: &str| voxels_of(s).unwrap().iter().map(|v| v.y).min().unwrap();
        assert_eq!(bottom("model_lantern_floor"), 0);
        // The body's cap ends at row 9, and its turned chain (`chains`) runs from row 10 to the top of the cell.
        assert_eq!(top("model_lantern_hanging"), 9);
        let chain = crate::chains::extra_sprites()
            .into_iter()
            .find(|(n, _)| *n == "model_lantern_chain")
            .unwrap()
            .1;
        let (lo, hi) = (
            chain.iter().map(|v| v.y).min().unwrap() as i32,
            chain.iter().map(|v| v.y).max().unwrap() as i32,
        );
        assert_eq!(lo + crate::chains::LANTERN_CHAIN_LIFT, 10);
        assert_eq!(hi + crate::chains::LANTERN_CHAIN_LIFT, 15);
    }

    #[test]
    fn a_wall_lantern_touches_its_wall_edge_and_not_the_others() {
        let edge =
            |s: &str, f: fn(&Voxel) -> u8, v: u8| voxels_of(s).unwrap().iter().any(|vx| f(vx) == v);
        assert!(
            edge("model_lantern_wall_n", |v| v.z, 0) && !edge("model_lantern_wall_n", |v| v.z, 15)
        );
        assert!(
            edge("model_lantern_wall_s", |v| v.z, 15) && !edge("model_lantern_wall_s", |v| v.z, 0)
        );
        assert!(
            edge("model_lantern_wall_e", |v| v.x, 15) && !edge("model_lantern_wall_e", |v| v.x, 0)
        );
        assert!(
            edge("model_lantern_wall_w", |v| v.x, 0) && !edge("model_lantern_wall_w", |v| v.x, 15)
        );
    }

    #[test]
    fn registration_gives_boxes_inside_the_cell_and_marks_the_lamps() {
        register();
        for &(name, attach, _) in &LANTERN {
            let id = blocks::REGISTRY.id_of(name).unwrap();
            let info = model::info(id).expect(name);
            assert_eq!(info.attach, attach);
            assert_eq!(info.base, 16);
            assert!(info.bounds.iter().all(|v| (0.0..=1.0).contains(v)));
            assert!(terrane_core::block::is_prop_block(id) && terrane_core::block::is_lamp(id));
        }
    }

    #[test]
    fn every_lab_lantern_has_something_to_hold_it() {
        let cells = lab_cells();
        let id_at = |p: [i32; 3]| {
            cells
                .iter()
                .rev()
                .find(|(c, _)| *c == p)
                .map_or(0, |&(_, b)| b)
        };
        let mut n = 0;
        for &(cell, id) in &cells {
            if let Some(a) = attach_of(id) {
                n += 1;
                let s = a.support_cell(cell);
                assert!(supports(id_at(s), a), "{a:?} at {cell:?} has no support");
            }
        }
        assert!(n >= 12, "{n} lanterns in the lab");
        // The pillar's lanterns lean across a chunk border (x and z of 512).
        assert!(cells
            .iter()
            .any(|&(c, id)| c[0] == 511 && attach_of(id).is_some()));
    }

    #[test]
    fn only_whole_solid_cubes_hold_a_lantern() {
        let id = |n: &str| blocks::REGISTRY.id_of(n).unwrap();
        for ok in ["stone", "trunk", "plank", "grass", "tile"] {
            assert!(supports(id(ok), Attach::Floor), "{ok}");
        }
        for no in [
            "air",
            "water",
            "leaf",
            "glass",
            "rose",
            "lantern",
            "flowing_water_3",
        ] {
            assert!(!supports(id(no), Attach::Floor), "{no}");
        }
    }
}
