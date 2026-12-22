//! Pressure plates (17 Dec 2026): flat plates on the floor that open the doors, trapdoors and fence gates beside them for
//! a moment while something stands on them.
//!
//! Decisions (Nate, 17 Dec: plates "that activate adjacent trapdoors and doors for a second or so", wood plates only for
//! "nice mobs, villagers, players", stone plates for everyone, plus gold and iron):
//! - One item per material, two block ids each: the plate up (the item) and pressed (`_down`, which breaks into the
//!   item). Nine woods, every stone of the walls (`blocks::WALLS`), gold and iron.
//! - Who sets one off (`Kind::accepts`): wood plates the player, villagers and animals that are not hostile; stone plates
//!   anything; iron plates only players and villagers; gold plates anything and hold the doors open longest.
//! - A plate is pressed while someone stands on it and for `Kind::hold` seconds after they step off. Pressing it swings
//!   every shut door, trapdoor and fence gate on its four sides open; letting go swings them shut again, unless someone
//!   turned them by hand meanwhile. Two plates beside one door keep it open until both are let go (`Tracker`).
//! - The rules are `Tracker`, which reads and writes the world through `PlateWorld`, so a test can run them with no world.
//! - Art is code (`voxels`): a 14 by 14 plate two voxels high, one voxel when pressed, in the colour of its material.
use crate::blocks;
use crate::models::Canvas;
use std::collections::HashMap;
use std::sync::OnceLock;
use terrane_core::block::BlockId;
use terrane_core::fine::Voxel;
use terrane_core::model::{Attach, StateDef};

type Rgb = [u8; 3];

macro_rules! plate {
    ($base:literal, $n:literal) => {
        (
            $base,
            concat!($n, "_pressure_plate"),
            concat!($n, "_pressure_plate_down"),
        )
    };
}

/// Every plate: the block its colour and recipe come from, its (up) name, its pressed name. Woods first, then the stones
/// in the order of `blocks::WALLS`, then gold and iron. Block ids follow this order, two each.
pub const PLATES: [(&str, &str, &str); 44] = [
    plate!("plank", "oak"),
    plate!("birch_plank", "birch"),
    plate!("dark_plank", "dark_oak"),
    plate!("spruce_plank", "spruce"),
    plate!("maple_plank", "maple"),
    plate!("acacia_plank", "acacia"),
    plate!("willow_plank", "willow"),
    plate!("palm_plank", "palm"),
    plate!("cherry_plank", "cherry"),
    plate!("cobble", "cobble"),
    plate!("mossy_cobble", "mossy_cobble"),
    plate!("stone", "stone"),
    plate!("dark_stone", "dark_stone"),
    plate!("granite", "granite"),
    plate!("andesite", "andesite"),
    plate!("slate", "slate"),
    plate!("diorite", "diorite"),
    plate!("calcite", "calcite"),
    plate!("sandstone", "sandstone"),
    plate!("brick", "brick"),
    plate!("stone_brick", "stone_brick"),
    plate!("polished_andesite", "polished_andesite"),
    plate!("polished_granite", "polished_granite"),
    plate!("polished_diorite", "polished_diorite"),
    plate!("basalt", "basalt"),
    plate!("smooth_basalt", "smooth_basalt"),
    plate!("deepslate", "deepslate"),
    plate!("smooth_deepslate", "smooth_deepslate"),
    plate!("deepslate_tiles", "deepslate_tiles"),
    plate!("deepslate_bricks", "deepslate_bricks"),
    plate!("tuff", "tuff"),
    plate!("polished_tuff", "polished_tuff"),
    plate!("tuff_bricks", "tuff_bricks"),
    plate!("gravel_bricks", "gravel_bricks"),
    plate!("smooth_sandstone", "smooth_sandstone"),
    plate!("sandstone_tiles", "sandstone_tiles"),
    plate!("sandstone_bricks", "sandstone_bricks"),
    plate!("mossy_stone_brick", "mossy_stone_brick"),
    plate!("red_sandstone", "red_sandstone"),
    plate!("smooth_red_sandstone", "smooth_red_sandstone"),
    plate!("red_sandstone_tiles", "red_sandstone_tiles"),
    plate!("red_sandstone_bricks", "red_sandstone_bricks"),
    plate!("gold_block", "gold"),
    plate!("iron_block", "iron"),
];

/// How many plates are woods, and where gold and iron stand.
pub const WOODS: usize = 9;
pub const GOLD: usize = 42;
pub const IRON: usize = 43;

/// Block ids a plate uses: two per plate.
pub const COUNT: usize = PLATES.len() * 2;

/// What a plate is made of, which says who sets it off and how long it holds.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Wood,
    Stone,
    Gold,
    Iron,
}

/// Who is standing on a plate.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Who {
    Player,
    Villager,
    /// An animal that does not attack.
    Gentle,
    /// A zombie, a skeleton: anything that attacks.
    Hostile,
}

impl Kind {
    pub fn of(plate: usize) -> Kind {
        match plate {
            i if i < WOODS => Kind::Wood,
            GOLD => Kind::Gold,
            IRON => Kind::Iron,
            _ => Kind::Stone,
        }
    }

    /// Whether `who` sets this kind off.
    pub fn accepts(self, who: Who) -> bool {
        match self {
            Kind::Wood => who != Who::Hostile,
            Kind::Stone | Kind::Gold => true,
            Kind::Iron => matches!(who, Who::Player | Who::Villager),
        }
    }

    /// Seconds a plate stays pressed after the last one stepped off.
    pub fn hold(self) -> f32 {
        match self {
            Kind::Gold => 4.0,
            _ => 1.0,
        }
    }
}

/// The ids of every plate state: `ids()[2 * plate + pressed]`.
fn ids() -> &'static Vec<BlockId> {
    static IDS: OnceLock<Vec<BlockId>> = OnceLock::new();
    IDS.get_or_init(|| {
        PLATES
            .iter()
            .flat_map(|&(_, up, down)| [up, down])
            .map(|n| blocks::REGISTRY.id_of(n).expect("plate block"))
            .collect()
    })
}

/// Which plate a block is, and whether it is pressed. `None` for any other block.
pub fn plate_of(id: BlockId) -> Option<(usize, bool)> {
    let i = ids().iter().position(|&d| d == id)?;
    Some((i / 2, i % 2 == 1))
}

pub fn is_plate(id: BlockId) -> bool {
    plate_of(id).is_some()
}

/// The block of `plate`, up or pressed.
pub fn plate_id(plate: usize, pressed: bool) -> BlockId {
    ids()[plate * 2 + pressed as usize]
}

/// The item name of a state's name (`oak_pressure_plate_down` -> `oak_pressure_plate`), for the family lists.
pub fn base_name(name: &str) -> Option<&'static str> {
    PLATES.iter().find(|p| p.2 == name).map(|&(_, up, _)| up)
}

/// The sprite of each state: `plate_<n>_up` and `plate_<n>_down` (block names are too long for a sprite name).
pub fn sprite_name(plate: usize, pressed: bool) -> &'static str {
    static NAMES: OnceLock<Vec<&'static str>> = OnceLock::new();
    NAMES.get_or_init(|| {
        (0..PLATES.len() * 2)
            .map(|i| {
                let s = format!("plate_{}_{}", i / 2, if i % 2 == 1 { "down" } else { "up" });
                &*Box::leak(s.into_boxed_str())
            })
            .collect()
    })[plate * 2 + pressed as usize]
}

// ---- art ------------------------------------------------------------------------------------------------------------

fn hash(x: i32, z: i32, k: i32) -> u32 {
    let mut h = (x as u32).wrapping_mul(73_856_093)
        ^ (z as u32).wrapping_mul(83_492_791)
        ^ (k as u32).wrapping_mul(19_349_663);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^ (h >> 15)
}

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    [0, 1, 2].map(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t).round() as u8)
}

/// The colour a plate's material is drawn from: its source block's flat colour.
fn base_color(plate: usize) -> Rgb {
    let id = blocks::REGISTRY
        .id_of(PLATES[plate].0)
        .expect("plate source");
    blocks::color(id)
}

/// One state's model. The foot is a dark frame; the pad on it is lighter and, pressed, sunk to the frame's height.
fn model(plate: usize, pressed: bool) -> Canvas {
    let base = base_color(plate);
    // Shade is blue-purple, never black.
    let dark = mix(base, [52, 46, 96], 0.5);
    let light = mix(base, [255, 244, 226], 0.22);
    let kind = Kind::of(plate);
    let mut c = Canvas::default();
    for x in 1..=14 {
        for z in 1..=14 {
            let rim = x == 1 || x == 14 || z == 1 || z == 14;
            c.set(x, 0, z, if rim { dark } else { mix(base, dark, 0.35) });
        }
    }
    // The pad: inside the rim, two voxels from the edge, one voxel up (none when pressed: it lies level with the frame).
    for x in 2..=13 {
        for z in 2..=13 {
            let edge = x == 2 || x == 13 || z == 2 || z == 13;
            let mut rgb = if edge { light } else { base };
            match kind {
                Kind::Wood => {
                    // Boards along z: a seam every four columns, a nail in each corner.
                    if !edge && (x - 2) % 4 == 3 {
                        rgb = dark;
                    }
                    if matches!((x, z), (3, 3) | (12, 3) | (3, 12) | (12, 12)) {
                        rgb = mix(dark, [255, 235, 200], 0.2);
                    }
                }
                Kind::Stone => {
                    let h = hash(x, z, plate as i32) % 11;
                    if !edge && h == 0 {
                        rgb = dark;
                    } else if !edge && h == 1 {
                        rgb = light;
                    }
                }
                Kind::Gold | Kind::Iron => {
                    // A bolt in each corner, a diagonal shine across the face.
                    if matches!((x, z), (3, 3) | (12, 3) | (3, 12) | (12, 12)) {
                        rgb = dark;
                    } else if !edge && (x + z) % 9 == 0 {
                        rgb = mix(light, [255, 255, 255], 0.5);
                    }
                }
            }
            if pressed {
                // Sunk: the pad is the frame's own layer, a little darker for the shadow of the rim.
                rgb = mix(rgb, dark, 0.2);
                c.set(x, 0, z, rgb);
            } else {
                c.set(x, 1, z, rgb);
            }
        }
    }
    c
}

/// The model of a sprite by name, `None` for any other sprite.
pub fn voxels(sprite: &str) -> Option<Vec<Voxel>> {
    let rest = sprite.strip_prefix("plate_")?;
    let (n, state) = rest.split_once('_')?;
    let plate: usize = n.parse().ok().filter(|&p| p < PLATES.len())?;
    let pressed = match state {
        "up" => false,
        "down" => true,
        _ => return None,
    };
    Some(model(plate, pressed).done())
}

/// Every sprite, for the sprite table.
pub fn sprites() -> Vec<(&'static str, Vec<Voxel>)> {
    (0..PLATES.len())
        .flat_map(|p| [false, true].map(|d| (p, d)))
        .map(|(p, d)| (sprite_name(p, d), model(p, d).done()))
        .collect()
}

/// The sprite a block is drawn with, by block name.
pub fn sprite(block_name: &str) -> Option<&'static str> {
    PLATES.iter().enumerate().find_map(|(i, &(_, up, down))| {
        (block_name == up || block_name == down).then(|| sprite_name(i, block_name == down))
    })
}

/// Tells the engine about the plates: each state a walk-through floor model; a pressed plate breaks into its item.
pub fn groups() -> Vec<Vec<StateDef>> {
    (0..PLATES.len())
        .flat_map(|p| [false, true].map(|d| (p, d)))
        .map(|(p, down)| {
            let id = plate_id(p, down);
            let v = model(p, down).done();
            vec![StateDef {
                base_override: down.then(|| plate_id(p, false)),
                ..StateDef::held(id, Attach::Floor, crate::models::bounds_pub(&v))
            }]
        })
        .collect()
}

// ---- rules ----------------------------------------------------------------------------------------------------------

/// What the plates need of the world: read a block, write one, and swing a door, trapdoor or fence gate. `from` is the
/// plate's cell. `swing` turns the one at `cell` and returns every cell it turned (a door is two cells, a double door
/// four), or `None` when it is not one of those or already stands as asked.
pub trait PlateWorld {
    fn get(&mut self, cell: [i32; 3]) -> BlockId;
    fn set(&mut self, cell: [i32; 3], id: BlockId);
    /// Opens the door, trapdoor or gate at `cell` (when `open`) or shuts it.
    fn swing(&mut self, cell: [i32; 3], from: [i32; 3], open: bool) -> Option<Vec<[i32; 3]>>;
    /// The cells of the door, trapdoor or gate at `cell` when it already stands open, else `None`.
    fn standing_open(&mut self, cell: [i32; 3], from: [i32; 3]) -> Option<Vec<[i32; 3]>>;
}

/// The four cells beside a plate.
pub fn sides(cell: [i32; 3]) -> [[i32; 3]; 4] {
    let [x, y, z] = cell;
    [[x + 1, y, z], [x - 1, y, z], [x, y, z + 1], [x, y, z - 1]]
}

struct Held {
    until: f32,
    /// The doors it opened.
    doors: Vec<[i32; 3]>,
}

/// The plates that are pressed now, and the doors they have opened.
#[derive(Default)]
pub struct Tracker {
    held: HashMap<[i32; 3], Held>,
    /// Each door opened by a plate, under the cell the plate reached it by: the block that cell became, and how many
    /// pressed plates hold it open.
    opened: HashMap<[i32; 3], (BlockId, u32)>,
    /// Every cell of an opened door (both halves, both leaves of a double door) to its key in `opened`, so a second
    /// plate beside another leaf shares the door instead of swinging it shut.
    mates: HashMap<[i32; 3], [i32; 3]>,
}

impl Tracker {
    pub fn is_empty(&self) -> bool {
        self.held.is_empty()
    }

    /// One tick at time `now` (seconds): `steppers` are the cells things stand in (the cell their feet are in) and who.
    /// Presses the plates under them, lets go of the ones whose time is up or that are gone. Returns whether any block
    /// changed, so the caller can mesh.
    pub fn step(
        &mut self,
        now: f32,
        steppers: &[([i32; 3], Who)],
        world: &mut impl PlateWorld,
    ) -> bool {
        let mut changed = false;
        for &(cell, who) in steppers {
            let id = world.get(cell);
            let Some((plate, pressed)) = plate_of(id) else {
                continue;
            };
            let kind = Kind::of(plate);
            if !kind.accepts(who) {
                continue;
            }
            let until = now + kind.hold();
            if let Some(h) = self.held.get_mut(&cell) {
                h.until = h.until.max(until);
                continue;
            }
            // Pressed in the world but not held here: left over from a save made while something stood on it. Its
            // doors may still stand open, so this press takes them over and shuts them when it lets go.
            let stale = pressed;
            if !pressed {
                world.set(cell, plate_id(plate, true));
            }
            let mut doors = Vec::new();
            for side in sides(cell) {
                if let Some(&key) = self.mates.get(&side) {
                    if doors.contains(&key) {
                        continue;
                    }
                    if let Some((after, n)) = self.opened.get_mut(&key) {
                        // Already open for another plate: it waits for this one too. Shut by hand since: open it again.
                        *n += 1;
                        doors.push(key);
                        if world.get(key) != *after && world.swing(key, cell, true).is_some() {
                            *after = world.get(key);
                        }
                    }
                    continue;
                }
                let turned = world
                    .swing(side, cell, true)
                    .or_else(|| stale.then(|| world.standing_open(side, cell)).flatten());
                if let Some(cells) = turned {
                    self.opened.insert(side, (world.get(side), 1));
                    self.mates.extend(cells.into_iter().map(|c| (c, side)));
                    doors.push(side);
                }
            }
            self.held.insert(cell, Held { until, doors });
            changed = true;
        }
        let due: Vec<[i32; 3]> = self
            .held
            .iter()
            .filter(|(&cell, h)| h.until <= now || !is_plate(world.get(cell)))
            .map(|(&c, _)| c)
            .collect();
        for cell in due {
            let Some(h) = self.held.remove(&cell) else {
                continue;
            };
            if let Some((plate, true)) = plate_of(world.get(cell)) {
                world.set(cell, plate_id(plate, false));
            }
            for door in h.doors {
                let Some((after, n)) = self.opened.get_mut(&door) else {
                    continue;
                };
                *n -= 1;
                if *n > 0 {
                    continue;
                }
                let after = *after;
                self.opened.remove(&door);
                self.mates.retain(|_, key| *key != door);
                // Shut it only if it is still as the plate left it: a hand that turned it meanwhile has the last word.
                if world.get(door) == after {
                    world.swing(door, cell, false);
                }
            }
            changed = true;
        }
        changed
    }
}

/// Whether the shut door `door` at `cell` lies across a way that runs along z (its edge is north or south). The way is
/// read from the frame: walls (or the other leaf) at both sides of x mean it runs along z, and the other way round. With
/// no frame to read, it is the way from the plate at `from` to the door.
fn way_is_z(cell: [i32; 3], from: [i32; 3], get: &mut impl FnMut([i32; 3]) -> BlockId) -> bool {
    let [x, y, z] = cell;
    let mut framed = |c: [i32; 3]| {
        let id = get(c);
        terrane_core::player::is_solid(id) || crate::doors::is_door(id)
    };
    let along_x = u8::from(framed([x - 1, y, z])) + u8::from(framed([x + 1, y, z]));
    let along_z = u8::from(framed([x, y, z - 1])) + u8::from(framed([x, y, z + 1]));
    match along_x.cmp(&along_z) {
        std::cmp::Ordering::Greater => true,
        std::cmp::Ordering::Less => false,
        std::cmp::Ordering::Equal => from[2] != z,
    }
}

/// The real world behind `PlateWorld`: reads and writes blocks, re-meshes each cell it changes, and swings doors the way
/// a use does (their pictures are queued for `door_edits::take_swings` and `take_held`).
pub struct Live<'a> {
    pub world: &'a mut terrane_core::world::World,
    pub remesh: &'a mut dyn FnMut([i32; 3]),
}

impl PlateWorld for Live<'_> {
    fn get(&mut self, c: [i32; 3]) -> BlockId {
        self.world.get_block(c[0], c[1], c[2])
    }

    fn set(&mut self, c: [i32; 3], id: BlockId) {
        self.world.set_block(c[0], c[1], c[2], id);
        (self.remesh)(c);
    }

    fn swing(&mut self, c: [i32; 3], from: [i32; 3], open: bool) -> Option<Vec<[i32; 3]>> {
        let here = self.get(c);
        if crate::fence_gates::is_gate(here) {
            if crate::fence_gates::gate_of(here)?.1.open == open {
                return None;
            }
            crate::fence_gates::toggle(self.world, &mut *self.remesh, c, None)?;
            Some(vec![c])
        } else if crate::trapdoors::is_trapdoor(here) {
            if crate::trapdoors::trapdoor_of(here)?.1.open == open {
                return None;
            }
            crate::trapdoors::toggle(self.world, &mut *self.remesh, c)?;
            Some(vec![c])
        } else if crate::doors::is_door(here) {
            if open && self.standing_open(c, from).is_some() {
                return None;
            }
            let cells = self.door_cells(c);
            crate::door_edits::toggle(self.world, &mut *self.remesh, c)?;
            Some(cells)
        } else {
            None
        }
    }

    fn standing_open(&mut self, c: [i32; 3], from: [i32; 3]) -> Option<Vec<[i32; 3]>> {
        let here = self.get(c);
        if crate::fence_gates::is_gate(here) {
            crate::fence_gates::gate_of(here)?.1.open.then(|| vec![c])
        } else if crate::trapdoors::is_trapdoor(here) {
            crate::trapdoors::trapdoor_of(here)?.1.open.then(|| vec![c])
        } else {
            // A door's shape does not say whether it is open: its frame does (`way_is_z`).
            let (_, door) = crate::doors::door_of(here)?;
            let across_z = door.edge.step()[1] != 0;
            let shut = way_is_z(c, from, &mut |p| self.get(p)) == across_z;
            (!shut).then(|| self.door_cells(c))
        }
    }
}

impl Live<'_> {
    /// Every cell a toggle of the door at `c` turns.
    fn door_cells(&mut self, c: [i32; 3]) -> Vec<[i32; 3]> {
        let world = std::cell::RefCell::new(&mut *self.world);
        crate::doors::toggle(c, &|p| world.borrow_mut().get_block(p[0], p[1], p[2]))
            .into_iter()
            .map(|(at, _)| at)
            .collect()
    }
}

// ---- lab ------------------------------------------------------------------------------------------------------------

/// The plate lab (`TERRANE_PLATE_LAB`): a stone floor with every wood's plate in a row, a few stones, gold and iron, and
/// a pressed one, with an oak door and a trapdoor beside the first. Cells relative to `LAB_BASE`.
pub const LAB_BASE: [i32; 3] = [1792, 180, 1920];

fn id_of(n: &str) -> BlockId {
    blocks::REGISTRY.id_of(n).expect(n)
}

pub fn lab_cells() -> Vec<([i32; 3], BlockId)> {
    let floor = id_of("stone_brick");
    let [bx, by, bz] = LAB_BASE;
    let at = |x: i32, y: i32, z: i32| [bx + x, by + y, bz + z];
    let mut out = Vec::new();
    for x in -2..=24 {
        for z in -4..=16 {
            out.push((at(x, 0, z), floor));
        }
    }
    for p in 0..WOODS {
        out.push((at(p as i32 * 2, 1, 0), plate_id(p, false)));
    }
    for (i, p) in [9usize, 11, 13, 16, 24, 26, 30, 38].into_iter().enumerate() {
        out.push((at(i as i32 * 2, 1, 3), plate_id(p, false)));
    }
    out.push((at(0, 1, 6), plate_id(GOLD, false)));
    out.push((at(2, 1, 6), plate_id(IRON, false)));
    out.push((at(4, 1, 6), plate_id(0, true)));
    out.push((at(6, 1, 6), plate_id(11, true)));
    // A doorway for the walk-on test (`plate_step.input`): a shut oak door with a plate on each side and a trapdoor
    // beside the near one, and the same door standing open next to a pressed plate.
    use terrane_core::door::Door;
    use terrane_core::model::Dir;
    let door = Door::new(Dir::North, Dir::East).expect("door");
    for (x, d) in [(12, door), (18, door.toggled())] {
        let id = crate::doors::door_id(0, d.index());
        out.push((at(x, 1, 10), id));
        out.push((at(x, 2, 10), id));
        // Walls either side so the doorway reads.
        for y in 1..=3 {
            for dx in [-1, 1] {
                out.push((at(x + dx, y, 10), id_of("stone_brick")));
            }
        }
    }
    // A wall across the far side, so a walk through the doorway stops on the lab instead of going off its edge (a
    // long walk on a fast machine fell to the ground below and was knocked out).
    for x in 11..=13 {
        for y in 1..=3 {
            out.push((at(x, y, 5), id_of("stone_brick")));
        }
    }
    out.push((at(12, 1, 11), plate_id(0, false)));
    out.push((at(12, 1, 9), plate_id(11, false)));
    out.push((at(18, 1, 11), plate_id(0, true)));
    out.push((at(18, 1, 9), plate_id(11, true)));
    let trap = crate::trapdoors::Trap {
        open: false,
        top: false,
        side: Dir::North,
    };
    out.push((
        at(14, 1, 11),
        crate::trapdoors::trapdoor_id(0, trap.index()),
    ));
    out.push((at(13, 1, 11), plate_id(GOLD, false)));
    out
}

/// The lab's capture views: name, eye, yaw and pitch (`yaw = atan2(dz, dx)`).
pub fn lab_views() -> Vec<(&'static str, [f32; 3], f32, f32)> {
    let [bx, by, bz] = LAB_BASE;
    let p = |x: f32, y: f32, z: f32| [bx as f32 + x, by as f32 + y, bz as f32 + z];
    let north = -std::f32::consts::FRAC_PI_2;
    vec![
        ("plate_lab_woods", p(8.5, 3.0, 3.6), north, -0.62),
        ("plate_lab_stones", p(7.5, 3.0, 6.6), north, -0.62),
        ("plate_lab_metals", p(3.5, 2.2, 8.4), north, -0.7),
        ("plate_lab_close", p(0.5, 1.9, 2.6), north, -0.85),
        ("plate_lab_doorway", p(15.0, 2.6, 14.5), north, -0.5),
        ("plate_lab_doorway_open", p(18.5, 2.4, 14.0), north, -0.45),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use terrane_core::door::Door;
    use terrane_core::model::Dir;
    use terrane_core::world::World;

    /// A tiny world: blocks by cell, with doors that just flip between two ids.
    #[derive(Default)]
    struct Mock {
        blocks: HashMap<[i32; 3], BlockId>,
        swings: u32,
    }
    const SHUT: BlockId = 60001;
    const OPEN: BlockId = 60002;
    impl PlateWorld for Mock {
        fn get(&mut self, cell: [i32; 3]) -> BlockId {
            self.blocks.get(&cell).copied().unwrap_or(0)
        }
        fn set(&mut self, cell: [i32; 3], id: BlockId) {
            self.blocks.insert(cell, id);
        }
        fn standing_open(&mut self, cell: [i32; 3], _: [i32; 3]) -> Option<Vec<[i32; 3]>> {
            (self.get(cell) == OPEN).then(|| vec![cell])
        }
        fn swing(&mut self, cell: [i32; 3], _: [i32; 3], open: bool) -> Option<Vec<[i32; 3]>> {
            let b = self.get(cell);
            let to = match (b, open) {
                (SHUT, true) => OPEN,
                (OPEN, false) => SHUT,
                _ => return None,
            };
            self.swings += 1;
            self.blocks.insert(cell, to);
            Some(vec![cell])
        }
    }

    fn lay(m: &mut Mock, plate: usize, cell: [i32; 3]) {
        m.set(cell, plate_id(plate, false));
        m.set([cell[0] + 1, cell[1], cell[2]], SHUT);
    }

    #[test]
    fn who_sets_off_what() {
        let (oak, stone, gold, iron) = (0, 11, GOLD, IRON);
        for who in [Who::Player, Who::Villager, Who::Gentle] {
            assert!(Kind::of(oak).accepts(who));
        }
        assert!(!Kind::of(oak).accepts(Who::Hostile));
        assert!(Kind::of(stone).accepts(Who::Hostile));
        assert!(Kind::of(gold).accepts(Who::Hostile));
        assert!(Kind::of(iron).accepts(Who::Villager));
        assert!(!Kind::of(iron).accepts(Who::Gentle));
        assert!(!Kind::of(iron).accepts(Who::Hostile));
        assert!(Kind::of(gold).hold() > Kind::of(stone).hold());
    }

    #[test]
    fn a_plate_opens_its_door_while_stood_on_and_a_second_after() {
        let mut w = Mock::default();
        let c = [0, 5, 0];
        lay(&mut w, 0, c);
        let mut t = Tracker::default();
        assert!(t.step(0.0, &[(c, Who::Player)], &mut w));
        assert_eq!(w.get([1, 5, 0]), OPEN);
        assert_eq!(plate_of(w.get(c)), Some((0, true)));
        // Still there: nothing changes, and the hold is renewed.
        assert!(!t.step(0.5, &[(c, Who::Player)], &mut w));
        // Gone: still open for a second.
        assert!(!t.step(1.0, &[], &mut w));
        assert_eq!(w.get([1, 5, 0]), OPEN);
        assert!(t.step(1.6, &[], &mut w));
        assert_eq!(w.get([1, 5, 0]), SHUT);
        assert_eq!(plate_of(w.get(c)), Some((0, false)));
        assert!(t.is_empty());
    }

    #[test]
    fn a_wood_plate_ignores_a_zombie_and_a_stone_one_does_not() {
        let mut w = Mock::default();
        lay(&mut w, 0, [0, 5, 0]);
        lay(&mut w, 11, [10, 5, 0]);
        let mut t = Tracker::default();
        assert!(!t.step(0.0, &[([0, 5, 0], Who::Hostile)], &mut w));
        assert_eq!(w.get([1, 5, 0]), SHUT);
        assert!(t.step(0.0, &[([10, 5, 0], Who::Hostile)], &mut w));
        assert_eq!(w.get([11, 5, 0]), OPEN);
    }

    #[test]
    fn two_plates_keep_one_door_open_until_both_let_go() {
        let mut w = Mock::default();
        // Two plates either side of one door.
        w.set([1, 5, 0], SHUT);
        w.set([0, 5, 0], plate_id(0, false));
        w.set([2, 5, 0], plate_id(0, false));
        let mut t = Tracker::default();
        t.step(
            0.0,
            &[([0, 5, 0], Who::Player), ([2, 5, 0], Who::Villager)],
            &mut w,
        );
        assert_eq!(w.get([1, 5, 0]), OPEN);
        assert_eq!(w.swings, 1);
        // One steps off: the other still holds it.
        t.step(0.5, &[([2, 5, 0], Who::Villager)], &mut w);
        t.step(2.0, &[([2, 5, 0], Who::Villager)], &mut w);
        assert_eq!(w.get([1, 5, 0]), OPEN);
        t.step(4.0, &[], &mut w);
        assert_eq!(w.get([1, 5, 0]), SHUT);
    }

    #[test]
    fn a_door_turned_by_hand_is_left_alone() {
        let mut w = Mock::default();
        let c = [0, 5, 0];
        lay(&mut w, 0, c);
        let mut t = Tracker::default();
        t.step(0.0, &[(c, Who::Player)], &mut w);
        // The player shuts it by hand, then someone swaps it for something else.
        w.set([1, 5, 0], 7);
        t.step(3.0, &[], &mut w);
        assert_eq!(w.get([1, 5, 0]), 7);
        assert_eq!(plate_of(w.get(c)), Some((0, false)));
    }

    #[test]
    fn a_broken_plate_lets_go_of_its_door() {
        let mut w = Mock::default();
        let c = [0, 5, 0];
        lay(&mut w, 0, c);
        let mut t = Tracker::default();
        t.step(0.0, &[(c, Who::Player)], &mut w);
        w.set(c, 0);
        assert!(t.step(0.1, &[], &mut w));
        assert_eq!(w.get([1, 5, 0]), SHUT);
        assert!(t.is_empty());
    }

    #[test]
    fn every_state_is_a_block_and_a_pressed_one_breaks_into_its_item() {
        for p in 0..PLATES.len() {
            for down in [false, true] {
                let id = plate_id(p, down);
                assert_eq!(plate_of(id), Some((p, down)));
                assert!(!voxels(&sprite_name(p, down)).unwrap().is_empty());
            }
            assert_eq!(base_name(PLATES[p].2), Some(PLATES[p].1));
        }
        assert_eq!(WOODS + 33 + 2, PLATES.len());
        assert_eq!(Kind::of(GOLD), Kind::Gold);
        assert_eq!(Kind::of(IRON), Kind::Iron);
        assert_eq!(Kind::of(WOODS), Kind::Stone);
    }

    /// A flat stone floor high in a real world, with a wall along x at z = 0 that has a gap `doors` cells wide from x = 0
    /// holding oak doors, and oak plates in front of (z = 1) and behind (z = -1) each.
    fn doorway(doors: i32) -> (World, [i32; 3]) {
        // The doors' colliders.
        crate::models::register();
        let mut w = World::new(7, 64 << 20, None);
        let [bx, by, bz] = [64, 200, 64];
        for x in -2..=3 {
            for z in -2..=2 {
                w.set_block(bx + x, by - 1, bz + z, id_of("stone"));
            }
            for y in 0..2 {
                let wall = x < 0 || x >= doors;
                w.set_block(bx + x, by + y, bz, if wall { id_of("stone") } else { 0 });
            }
        }
        for x in 0..doors {
            let toward = if x == 0 { Dir::East } else { Dir::West };
            let toward = if doors == 1 { Dir::East } else { toward };
            let id = crate::doors::door_id(0, Door::new(Dir::North, toward).unwrap().index());
            w.set_block(bx + x, by, bz, id);
            w.set_block(bx + x, by + 1, bz, id);
            for z in [-1, 1] {
                w.set_block(bx + x, by, bz + z, plate_id(0, false));
            }
        }
        (w, [bx, by, bz])
    }

    fn step(t: &mut Tracker, w: &mut World, now: f32, on: &[[i32; 3]]) {
        let who: Vec<_> = on.iter().map(|&c| (c, Who::Player)).collect();
        t.step(
            now,
            &who,
            &mut Live {
                world: w,
                remesh: &mut |_| {},
            },
        );
        crate::door_edits::release(&mut |_| {}, &crate::door_edits::take_held());
        crate::door_edits::take_swings(w);
    }

    fn blocks_of(w: &mut World, b: [i32; 3], doors: i32) -> Vec<BlockId> {
        (0..doors)
            .flat_map(|x| [0, 1].map(|y| [b[0] + x, b[1] + y, b[2]]))
            .map(|c| w.get_block(c[0], c[1], c[2]))
            .collect()
    }

    #[test]
    fn a_double_door_stays_open_while_either_leafs_plate_is_down() {
        let (mut w, b) = doorway(2);
        let shut = blocks_of(&mut w, b, 2);
        let mut t = Tracker::default();
        let (near, far) = ([b[0], b[1], b[2] + 1], [b[0] + 1, b[1], b[2] + 1]);
        step(&mut t, &mut w, 0.0, &[near]);
        let open = blocks_of(&mut w, b, 2);
        assert!(shut.iter().zip(&open).all(|(a, b)| a != b));
        step(&mut t, &mut w, 0.2, &[far]);
        assert_eq!(blocks_of(&mut w, b, 2), open, "the second plate shut it");
        step(&mut t, &mut w, 1.1, &[far]);
        assert_eq!(blocks_of(&mut w, b, 2), open);
        step(&mut t, &mut w, 3.0, &[]);
        assert_eq!(blocks_of(&mut w, b, 2), shut);
    }

    #[test]
    fn a_door_opened_by_hand_is_not_shut_by_stepping_on_its_plate() {
        for doors in [1, 2] {
            let (mut w, b) = doorway(doors);
            crate::door_edits::toggle(&mut w, &mut |_| {}, b);
            crate::door_edits::release(&mut |_| {}, &crate::door_edits::take_held());
            let open = blocks_of(&mut w, b, doors);
            let mut t = Tracker::default();
            step(&mut t, &mut w, 0.0, &[[b[0], b[1], b[2] + 1]]);
            assert_eq!(blocks_of(&mut w, b, doors), open);
            step(&mut t, &mut w, 3.0, &[]);
            assert_eq!(blocks_of(&mut w, b, doors), open, "the hand's choice stays");
        }
    }

    #[test]
    fn a_plate_saved_while_pressed_still_shuts_its_door_later() {
        let (mut w, b) = doorway(1);
        let shut = blocks_of(&mut w, b, 1);
        let near = [b[0], b[1], b[2] + 1];
        step(&mut Tracker::default(), &mut w, 0.0, &[near]);
        // The world is loaded again: the plate is still down, the door still open, and nothing remembers why.
        let mut t = Tracker::default();
        step(&mut t, &mut w, 10.0, &[near]);
        assert_ne!(
            blocks_of(&mut w, b, 1),
            shut,
            "it must not swing shut under them"
        );
        step(&mut t, &mut w, 13.0, &[]);
        assert_eq!(blocks_of(&mut w, b, 1), shut);
        assert_eq!(
            plate_of(w.get_block(near[0], near[1], near[2])),
            Some((0, false))
        );
    }

    /// Walk from one side of the doorway to the other down the middle of the cell, as the player does.
    #[test]
    fn a_body_walks_down_the_middle_of_an_open_doorway() {
        use terrane_core::player::{Input, Player};
        let (mut w, b) = doorway(1);
        let mut p = Player::new([b[0] as f32 + 0.5, b[1] as f32, b[2] as f32 + 2.5]);
        let mut t = Tracker::default();
        let mut now = 0.0;
        for _ in 0..180 {
            let f = p.feet;
            let cell = [
                f[0].floor() as i32,
                (f[1] + 0.05).floor() as i32,
                f[2].floor() as i32,
            ];
            step(&mut t, &mut w, now, &[cell]);
            p.step(
                &mut w,
                // Face -z, through the doorway.
                Input {
                    wish: [0.0, 0.0, -1.0],
                    ..Input::default()
                },
                1.0 / 60.0,
            );
            now += 1.0 / 60.0;
        }
        assert!(p.feet[2] < b[2] as f32 - 0.5, "stopped at {:?}", p.feet);
    }

    #[test]
    fn pressed_is_lower_than_up() {
        for p in [0, 11, GOLD, IRON] {
            let top = |down| {
                voxels(&sprite_name(p, down))
                    .unwrap()
                    .iter()
                    .map(|v| v.y)
                    .max()
                    .unwrap()
            };
            assert!(top(false) > top(true));
        }
    }
}
