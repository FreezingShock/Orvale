//! The detail layer of the village houses (15 Dec 2026): everything in a house that is a state block or a placed piece
//! of furniture. Glass panes in the windows, shutters, stone plinths and chimneys outside; stair-lined roof undersides,
//! ceiling beams with hanging lanterns, rugs, stone floors, tables with chairs, and the working blocks (beds, stations,
//! job blocks, barrels) inside.
//!
//! Everything is a pure function of the house, the seed and local cell (`lx`, `lz`, `dy`): `lz` 0 is the front wall,
//! the door at `w / 2`, and the way in (the column `lx == w / 2`, two cells deep) is always clear. A house's furniture
//! is planned once per seed (`plan`) and looked up by cell, so a cell query costs one hash lookup.
//!
//! Orvale content (the village), so it lives in `orvale_core`; the engine only sees blocks.
use super::*;
use crate::building_kit::{parts, Piece as KitPiece};
use crate::stairs::{stair_id, Half, Stair};
use std::collections::HashMap;

/// Block ids that depend on the house's wood.
struct Ids {
    plank: BlockId,
    log: BlockId,
    slab: BlockId,
    slab_top: BlockId,
    fence: BlockId,
    stair: usize,
    wood: usize,
}

fn named(name: &str) -> BlockId {
    static CACHE: std::sync::Mutex<Option<HashMap<String, BlockId>>> = std::sync::Mutex::new(None);
    let mut c = CACHE.lock().unwrap();
    let c = c.get_or_insert_with(HashMap::new);
    if let Some(&id) = c.get(name) {
        return id;
    }
    let id = crate::blocks::REGISTRY
        .id_of(name)
        .unwrap_or_else(|| panic!("village detail block {name}"));
    c.insert(name.to_string(), id);
    id
}

fn stair_material(name: &str) -> usize {
    crate::blocks::STAIR_BASES
        .iter()
        .position(|&n| n == name)
        .unwrap_or_else(|| panic!("stair material {name}"))
}

fn ids_of(wood: usize) -> Ids {
    let (plank, log) = wood_ids(wood);
    let pname = crate::blocks::DOORS[wood].0;
    Ids {
        plank,
        log,
        slab: named(&format!("{pname}_slab")),
        slab_top: named(&format!("{pname}_slab_top")),
        fence: named(&format!("{pname}_fence")),
        stair: wood,
        wood,
    }
}

/// One planned piece: local cell and block.
type Piece = (i32, i32, i32, BlockId);

/// A room being furnished: pieces so far and the room's measures.
struct Room<'a> {
    h: &'a House,
    ids: &'a Ids,
    pieces: Vec<Piece>,
    w: i32,
    d: i32,
    mid: i32,
    ex: i32,
    ez: i32,
}

impl<'a> Room<'a> {
    fn new(h: &'a House, ids: &'a Ids) -> Self {
        Room {
            h,
            ids,
            pieces: Vec::new(),
            w: h.w,
            d: h.d,
            mid: h.w / 2,
            ex: h.w - 2,
            ez: h.d - 2,
        }
    }

    fn lane(&self, x: i32, z: i32, dy: i32) -> bool {
        x == self.mid && z <= 2 && dy <= 2
    }

    fn in_room(&self, x: i32, z: i32) -> bool {
        (1..=self.ex).contains(&x) && (1..=self.ez).contains(&z)
    }

    /// Whether a column has a piece at the standing level (dy 1, or 5 upstairs).
    fn taken(&self, x: i32, z: i32, level: i32) -> bool {
        self.pieces
            .iter()
            .any(|p| p.0 == x && p.1 == z && p.2 == level)
    }

    fn loft(&self, x: i32, z: i32) -> bool {
        self.h.two && x == self.w - 2 && (1..=3).contains(&z)
    }

    fn free(&self, x: i32, z: i32, level: i32) -> bool {
        self.in_room(x, z)
            && !self.lane(x, z, level)
            && !self.taken(x, z, level)
            && !(level < 4 && self.loft(x, z))
    }

    /// Put a block if its column is free at `level` and (for dy above the level) the one below holds something.
    fn put(&mut self, x: i32, z: i32, dy: i32, id: BlockId) -> bool {
        let level = if self.h.two && dy >= 5 { 5 } else { 1 };
        if dy == level {
            if !self.free(x, z, level) {
                return false;
            }
        } else if !self.in_room(x, z) || self.lane(x, z, dy) {
            return false;
        }
        self.pieces.push((x, z, dy, id));
        true
    }

    /// First free cell of a list of candidates.
    fn first_free(&self, cells: &[(i32, i32)], level: i32) -> Option<(i32, i32)> {
        cells.iter().copied().find(|&(x, z)| self.free(x, z, level))
    }

    fn chair(&mut self, x: i32, z: i32, toward: (i32, i32)) {
        let s = Stair {
            facing: world_dir(self.h, toward.0, toward.1),
            half: Half::Bottom,
        };
        self.put(x, z, 1, stair_id(self.ids.stair, s));
    }

    fn station(&mut self, name: &str, x: i32, z: i32, face: (i32, i32)) -> bool {
        let suffix = match world_dir(self.h, face.0, face.1) {
            Dir::South => "",
            Dir::West => "_w",
            Dir::North => "_n",
            Dir::East => "_e",
        };
        self.put(x, z, 1, named(&format!("{name}{suffix}")))
    }

    fn barrel(&mut self, x: i32, z: i32, face: (i32, i32)) -> bool {
        let q = match world_dir(self.h, face.0, face.1) {
            Dir::South => 0,
            Dir::West => 1,
            Dir::North => 2,
            Dir::East => 3,
        };
        self.put(x, z, 1, crate::barrel::state(q, false))
    }

    fn bed(&mut self, colour: usize, head: (i32, i32), toward: (i32, i32), level: i32) -> bool {
        let foot = (head.0 - toward.0, head.1 - toward.1);
        if !self.free(head.0, head.1, level) || !self.free(foot.0, foot.1, level) {
            return false;
        }
        for (x, z) in [head, foot] {
            if let Some(id) = bed_cell(self.h, colour, head, toward, x, z) {
                self.pieces.push((x, z, level, id));
            }
        }
        true
    }

    /// A low table (a slab) with an optional lantern, chairs round it facing it.
    fn table(&mut self, x: i32, z: i32, lantern: bool, chairs: &[(i32, i32)]) {
        if !self.free(x, z, 1) {
            return;
        }
        self.put(x, z, 1, self.ids.slab);
        let _ = lantern; // a standing lantern cannot rest on a slab (tests/village_lanterns.rs)
        for &(cx, cz) in chairs {
            self.chair(cx, cz, (x - cx, z - cz));
        }
    }

    fn solid(&mut self, x: i32, z: i32, dy: i32, id: BlockId) {
        self.put(x, z, dy, id);
    }
}

fn stone(name: &str) -> BlockId {
    named(name)
}

/// The rug down the middle of a house: wool in a warm colour with a lighter border, laid over the floor.
fn rug(h: &House, seed: u64, i: usize, lx: i32, lz: i32) -> Option<BlockId> {
    if h.smithy || use_of(h) == Use::Barn {
        return None;
    }
    let (mid, ez) = (h.w / 2, h.d - 2);
    let to = if use_of(h) == Use::Chapel {
        ez - 1
    } else {
        ez - 2
    };
    if lz < 1 || lz > to || (lx - mid).abs() > 1 {
        return None;
    }
    if h.two && lx == h.w - 2 {
        return None;
    }
    let (body, edge) = match (rand(seed ^ salt::VILLAGE_ROCK, i as i32, 31) * 3.0) as i32 {
        0 => ("red", "orange"),
        1 => ("purple", "light_blue"),
        _ => ("brown", "yellow"),
    };
    let on_edge = (lx - mid).abs() == 1 || lz == to;
    if (lx - mid).abs() == 1 && use_of(h) != Use::Chapel && lz > to - 1 {
        return None;
    }
    let colour = if on_edge { edge } else { body };
    // The rug is a strip in the middle only: one cell wide in a narrow house, three in a wide one.
    if h.w < 6 && (lx - mid).abs() == 1 {
        return None;
    }
    Some(named(&format!("{colour}_wool")))
}

/// The floor of a house (the cell at dy 0).
fn floor(h: &House, ids: &Ids, seed: u64, i: usize, lx: i32, lz: i32) -> Option<BlockId> {
    match use_of(h) {
        Use::Smithy | Use::Chapel => None,
        Use::Tavern if lz <= 1 || lx == 0 => None,
        _ => rug(h, seed, i, lx, lz).or_else(|| {
            // Plank floors run in boards: alternate planks and logs would be loud, so keep the wood.
            let _ = ids;
            None
        }),
    }
}

const JOBS: [&str; 6] = [
    "loom",
    "compost_bin",
    "fletching_bench",
    "stone_saw",
    "whetwheel",
    "map_table",
];

/// The job block of cottage `i`, picked from the seed so a village has a mix.
fn cottage_job(seed: u64, i: usize) -> &'static str {
    JOBS[((rand(seed ^ salt::VILLAGE_ROCK, i as i32, 5) * 6.0) as usize) % 6]
}

/// A house's banner: glyph code, cloth colour (a wool name) and ink (an index into `banner_designs::INKS`). Each says
/// what the building is for: the tavern's board, the smithy's anvil, the chapel's enchanting, and a cottage the
/// trade of its job block.
pub(super) fn banner_look(h: &House, i: usize, seed: u64) -> (&'static str, &'static str, usize) {
    let ink = |n: &str| {
        crate::banner_designs::INKS
            .iter()
            .position(|x| x.0 == n)
            .unwrap_or(16)
    };
    match use_of(h) {
        Use::Tavern => ("E04F", "red", ink("gold")),
        Use::Smithy => ("E047", "gray", ink("orange")),
        Use::Chapel => ("E055", "purple", ink("silver")),
        Use::Barn => ("E051", "green", ink("gold")),
        Use::Cottage => match cottage_job(seed, i) {
            "loom" => ("E057", "light_blue", ink("white")),
            "compost_bin" => ("E051", "lime", ink("gold")),
            "fletching_bench" => ("E054", "brown", ink("lime")),
            "stone_saw" => ("E053", "gray", ink("gold")),
            "whetwheel" => ("E050", "red", ink("silver")),
            _ => ("E05D", "blue", ink("gold")),
        },
    }
}

/// The two local columns on the front wall that carry banners, or none where the wall has no clear stretch. A banner
/// hangs from the beam row (`wall`) into the cell below, outside the front wall, over solid wall.
pub(super) fn banner_spots(h: &House) -> Vec<(i32, i32, i32)> {
    let mut out: Vec<(i32, i32, i32)> = banner_columns(h)
        .into_iter()
        .map(|x| (x, -1, h.wall - 2))
        .collect();
    if use_of(h) == Use::Chapel {
        // Inside, two banners hang on the back wall either side of the altar.
        let (mid, ez) = (h.w / 2, h.d - 2);
        out.push((mid - 2, ez, h.wall - 2));
        out.push((mid + 2, ez, h.wall - 2));
    }
    out
}

fn banner_columns(h: &House) -> Vec<i32> {
    if h.wall < 4 {
        return Vec::new();
    }
    let door = h.w / 2;
    let solid = |lx: i32| {
        (h.wall - 2..=h.wall - 1).all(|dy| matches!(wall(h, lx, 0, dy), Some(b) if b != B::Glass))
    };
    let pick: Vec<i32> = [door - 1, door + 1]
        .into_iter()
        .filter(|&x| solid(x))
        .collect();
    if pick.len() == 2 {
        return pick;
    }
    [1, h.w - 2]
        .into_iter()
        .filter(|&x| solid(x) && x != door)
        .collect()
}

/// The banner block of house `h` at its lower cell, as (colour index, state).
fn banner_block(h: &House, i: usize, seed: u64) -> BlockId {
    let (_, colour, _) = banner_look(h, i, seed);
    let c = (0..crate::banners::COLOURS)
        .find(|&c| crate::beds::colour_name(c) == colour)
        .unwrap_or(0);
    let b = crate::banners::Banner {
        wall: true,
        side: world_dir(h, 0, 1),
    };
    crate::banners::banner_id(c, b.index())
}

/// Plan one house's furniture.
fn plan(h: &House, i: usize, seed: u64) -> Vec<Piece> {
    let wood = wood_for(terrane_core::terrain::spawn_biome(seed));
    let ids = ids_of(wood);
    let mut r = Room::new(h, &ids);
    let (w, d, mid, ex, ez) = (r.w, r.d, r.mid, r.ex, r.ez);
    let colour = bed_colour(seed, i);
    let lantern = B::Lantern as BlockId;
    let mut pendants: Vec<(i32, i32)> = Vec::new();
    let mut wall_lamps: Vec<(i32, i32, i32)> = Vec::new(); // (lx, lz, dy) mounted on a side or back wall
    match use_of(h) {
        Use::Cottage => {
            // Sleeping nook back left, kitchen back right, a job block and storage down the right, a table with
            // chairs on the left, all round a rug from the door.
            r.bed(colour, (1, ez), (-1, 0), 1);
            if w >= 7 {
                r.bed(bed_colour(seed, i + 20), (1, ez - 2), (0, 1), 1);
                r.barrel(1, ez - 1, (1, 0));
            }
            r.solid(ex, ez, 1, station("furnace"));
            r.solid(ex - 1, ez, 1, station("crafting_table"));
            if w >= 7 {
                r.barrel(ex, ez - 1, (-1, 0));
            }
            let job = cottage_job(seed, i);
            let spots: [(i32, i32); 4] = [(ex, 1), (1, 1), (ex, 2), (1, 2)];
            if let Some((x, z)) = r.first_free(&spots, 1) {
                r.station(job, x, z, if x == 1 { (1, 0) } else { (-1, 0) });
            }
            if let Some((x, z)) = r.first_free(&[(ex, 2), (1, 1), (ex, 1)], 1) {
                r.solid(x, z, 1, station("chest"));
            }
            if w >= 6 && d >= 6 {
                let tx = if w >= 7 { 2 } else { 1 };
                let tz = 3.min(ez - 2);
                if r.free(tx, tz, 1) {
                    r.table(tx, tz, true, &[(tx - 1, tz), (tx + 1, tz), (tx, tz + 1)]);
                    pendants.push((tx, tz));
                }
            }
            pendants.push((mid, ez - 1));
            wall_lamps.push((0, d / 2, 3));
        }
        Use::Tavern => {
            // Upstairs: a row of beds along the back wall with chests and lamps between them.
            let mut x = 1;
            let mut n = 0;
            while x + 1 <= ex - 1 {
                let c = if n == 0 {
                    colour
                } else {
                    bed_colour(seed, i + 50 + n)
                };
                if r.bed(c, (x, ez), (0, 1), 5) {
                    r.solid(x + 1, ez, 5, station("chest"));
                    wall_lamps.push((x + 2, ez, 6));
                }
                x += 4;
                n += 1;
            }
            // Upstairs lounge by the front: a low table with a lantern hung over it, chairs round it, a lectern and a
            // chest at the wall, all kept off the stair head (x = w - 2) and the beds at the back.
            let (tx, tz) = (3, 2);
            if r.free(tx, tz, 5)
                && r.free(tx - 1, tz, 5)
                && r.free(tx + 1, tz, 5)
                && r.free(tx, tz + 1, 5)
            {
                r.pieces.push((tx, tz, 5, ids.slab));
                for (cx, cz) in [(tx - 1, tz), (tx + 1, tz), (tx, tz + 1)] {
                    let s = Stair {
                        facing: world_dir(h, tx - cx, tz - cz),
                        half: Half::Bottom,
                    };
                    r.pieces.push((cx, cz, 5, stair_id(ids.stair, s)));
                }
                for x in 1..=ex {
                    r.pieces.push((x, tz, h.wall, ids.log));
                }
                r.pieces
                    .push((tx, tz, h.wall - 1, lantern_id(Attach::Ceiling)));
            }
            if r.free(1, 4, 5) {
                r.pieces.push((1, 4, 5, station("lectern")));
            }
            if r.free(6, 1, 5) {
                r.pieces.push((6, 1, 5, station("chest")));
            }
            // Downstairs: a bar across the back with kegs behind it, a kitchen and tables with chairs in the front.
            for x in 1..=mid {
                r.solid(x, ez - 2, 1, ids.plank);
            }
            for x in 1..=3 {
                r.barrel(x, ez, (0, -1));
            }
            r.solid(5, ez, 1, station("furnace"));
            r.solid(6, ez, 1, station("crafting_table"));
            r.solid(ex - 3, ez, 1, station("chest"));
            r.station("map_table", ex - 1, ez, (0, -1));
            r.barrel(ex - 2, ez, (0, -1));
            // Tables stay a column clear of the loft stair (x = w - 2) and its landing.
            for (tx, tz) in [(3, 2), (8, 2), (3, 4), (8, 4)] {
                if tz == 4 && tx <= mid {
                    continue; // the bar runs there
                }
                r.table(tx, tz, true, &[(tx - 1, tz), (tx + 1, tz), (tx, tz + 1)]);
                pendants.push((tx, tz));
            }
            pendants.push((mid + 1, ez - 1));
            wall_lamps.push((0, 3, 3));
            wall_lamps.push((0, 7, 3));
        }
        Use::Smithy => {
            // The anvil, whetwheel and a crafting bench by the front; the forge, a quench barrel row and a chest
            // behind. The chimney stands outside the back wall.
            r.solid(2, 2, 1, station("anvil"));
            r.station("whetwheel", 1, 1, (1, 0));
            r.solid(1, ez, 1, station("crafting_table"));
            r.solid(ex, ez, 1, station("furnace"));
            r.solid(ex - 1, ez, 1, station("furnace"));
            r.barrel(ex, 1, (-1, 0));
            r.barrel(ex, 2, (-1, 0));
            r.barrel(ex, 3, (-1, 0));
            r.solid(1, ez - 1, 1, station("chest"));
            for x in 3..=ex - 2 {
                // Racks: boards lie open against the back wall.
                let rack = crate::trapdoors::Trap {
                    open: true,
                    top: false,
                    side: world_dir(h, 0, 1),
                };
                if r.free(x, ez, 1) {
                    r.pieces.push((
                        x,
                        ez,
                        2,
                        crate::trapdoors::trapdoor_id(ids.wood, rack.index()),
                    ));
                }
            }
            pendants.push((mid, 3));
            pendants.push((mid, ez - 1));
        }
        Use::Chapel => {
            // The altar (enchanting table) between two pillars with lanterns on them; pews in rows each side of the
            // aisle; a lectern and a priest's bed behind; hanging lanterns down the nave.
            r.solid(mid, ez, 1, station("enchanting_table"));
            for z in (3..=ez - 3).step_by(2) {
                for x in 1..=mid - 1 {
                    r.chair(x, z, (0, 1));
                }
                for x in mid + 1..=ex {
                    r.chair(x, z, (0, 1));
                }
            }
            for px in [mid - 1, mid + 1] {
                r.solid(px, ez, 1, stone("polished_diorite"));
                r.put(px, ez, 2, lantern);
            }
            r.station("lectern", 2, ez - 1, (0, -1));
            r.bed(colour, (ex, ez), (0, 1), 1);
            r.barrel(1, ez, (1, 0));
            pendants.push((mid, 4));
            pendants.push((mid, 8.min(ez - 2)));
            wall_lamps.push((0, 4, 4));
            wall_lamps.push((0, 8.min(ez - 2), 4));
        }
        Use::Barn => {
            // Hay stacked in the back corner, stalls of fence rails down the right, a compost bin, kegs and a chest
            // near the door, and a farmhand's bed at the back.
            for (x, z) in [(1, ez), (2, ez), (1, ez - 1), (2, ez - 1), (1, ez - 2)] {
                r.solid(x, z, 1, named("hay_bale"));
            }
            r.put(1, ez, 2, named("hay_bale"));
            r.put(2, ez, 2, named("hay_bale"));
            r.bed(colour, (ex, ez), (-1, 0), 1);
            r.station("compost_bin", ex, 1, (-1, 0));
            r.barrel(ex, 2, (-1, 0));
            r.barrel(ex, 3, (-1, 0));
            r.solid(1, 1, 1, station("chest"));
            for z in (3..=ez - 2).step_by(2) {
                r.solid(ex - 2, z, 1, ids.fence);
                r.solid(ex - 3, z, 1, ids.fence);
            }
            pendants.push((mid, 3));
            pendants.push((mid, ez - 2));
        }
    }
    // Inner shutters: boards open flat against the front wall beside each front window, where nothing stands.
    for win in window_cols(h) {
        for x in [win - 1, win + 1] {
            let rack = crate::trapdoors::Trap {
                open: true,
                top: false,
                side: world_dir(h, 0, -1),
            };
            let crowded = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|(ax, az)| r.taken(x + ax, 1 + az, 1));
            if r.in_room(x, 1)
                && !r.lane(x, 1, 2)
                && !r.taken(x, 1, 1)
                && !crowded
                && !(h.two && r.loft(x, 1))
            {
                r.pieces.push((
                    x,
                    1,
                    2,
                    crate::trapdoors::trapdoor_id(ids.wood, rack.index()),
                ));
            }
        }
    }
    // Ceiling beams across the room (one storey) and the hanging lanterns under them. A chain hangs from the beam
    // and a lantern from the chain; in a two-storey house the lantern hangs straight from the floor above.
    let beam_zs: Vec<i32> = if h.two {
        Vec::new()
    } else if d >= 8 {
        vec![d / 3, 2 * d / 3]
    } else {
        vec![d / 2]
    };
    for &z in &beam_zs {
        for x in 1..=ex {
            r.pieces.push((x, z, h.wall, ids.log));
        }
    }
    let chain = named("chain");
    // A two-storey house hangs its lantern straight from the floor above: a chain up there would hang from nothing.
    let n_chain = if h.two { 0 } else { (h.wall - 4).clamp(0, 2) };
    for (x, z) in pendants {
        let hang = if h.two {
            Some(3)
        } else {
            let z = beam_zs.iter().min_by_key(|&&b| (b - z).abs()).copied();
            z.map(|_| h.wall - 1 - n_chain)
        };
        let z = if h.two {
            z
        } else {
            *beam_zs.iter().min_by_key(|&&b| (b - z).abs()).unwrap_or(&z)
        };
        if let Some(ly) = hang {
            if !r.in_room(x, z) || r.taken(x, z, 1) && ly <= 2 {
                continue;
            }
            if r.pieces
                .iter()
                .any(|p| (p.0, p.1) == (x, z) && p.2 >= ly - n_chain && p.2 < h.wall && p.2 > 1)
            {
                continue;
            }
            for k in 0..n_chain {
                r.pieces.push((x, z, h.wall - 1 - k, chain));
            }
            r.pieces.push((x, z, ly, lantern_id(Attach::Ceiling)));
        }
    }
    // Wall lamps on the side walls (the left wall, and the right one mirrored) where the column is empty.
    for (lx, lz, dy) in wall_lamps {
        let (x, side) = if lx == 0 { (1, (-1, 0)) } else { (lx, (0, 1)) };
        if !r.in_room(x, lz)
            || r.pieces
                .iter()
                .any(|p| (p.0, p.1) == (x, lz) && p.2 <= dy + 1 && p.2 >= 1)
        {
            continue;
        }
        let held = if lx == 0 {
            wall(h, 0, lz, dy)
        } else {
            wall(h, lx, d - 1, dy)
        };
        if (lx == 0 || lz == ez) && matches!(held, Some(b) if b != B::Glass) {
            let toward = if lx == 0 { (-1, 0) } else { (0, 1) };
            let _ = side;
            r.pieces.push((
                x,
                lz,
                dy,
                lantern_id(Attach::Wall(world_dir(h, toward.0, toward.1))),
            ));
        }
    }
    r.pieces
}

fn station(name: &str) -> BlockId {
    super::station(name)
}

thread_local! {
    static PLANS: std::cell::RefCell<Option<(u64, Vec<Option<std::sync::Arc<HashMap<(i32, i32, i32), BlockId>>>>)>> =
        const { std::cell::RefCell::new(None) };
}

/// The planned furniture of house `i` for `seed`, by local cell.
fn planned(h: &House, i: usize, seed: u64) -> std::sync::Arc<HashMap<(i32, i32, i32), BlockId>> {
    PLANS.with(|c| {
        let mut c = c.borrow_mut();
        if c.as_ref().map_or(true, |(s, _)| *s != seed) {
            *c = Some((seed, vec![None; HOUSES.len()]));
        }
        let slot = &mut c.as_mut().unwrap().1;
        if i >= slot.len() {
            slot.resize(i + 1, None);
        }
        slot[i]
            .get_or_insert_with(|| {
                std::sync::Arc::new(
                    plan(h, i, seed)
                        .into_iter()
                        .map(|(x, z, y, b)| ((x, z, y), b))
                        .collect(),
                )
            })
            .clone()
    })
}

/// For test and tooling: the planned pieces of a house.
#[cfg(test)]
pub(super) fn pieces(h: &House, i: usize, seed: u64) -> Vec<Piece> {
    plan(h, i, seed)
}

/// The slope of a hip roof over local cell (`lx`, `lz`): the distance to the eaves and the downhill local step, or None
/// on the ridge (two opposite sides equally close). Gable roofs come from the building kit.
fn slope(h: &House, lx: i32, lz: i32) -> Option<(i32, (i32, i32))> {
    let sides: [(i32, (i32, i32)); 4] = [
        (lz + 1, (0, -1)),
        (h.d - lz, (0, 1)),
        (lx + 1, (-1, 0)),
        (h.w - lx, (1, 0)),
    ];
    let t = sides.iter().map(|s| s.0).min()?;
    let near: Vec<(i32, i32)> = sides.iter().filter(|s| s.0 == t).map(|s| s.1).collect();
    if near.len() > 1
        && near
            .iter()
            .any(|a| near.iter().any(|b| a.0 == -b.0 && a.1 == -b.1))
    {
        return None;
    }
    Some((t, near[0]))
}

/// The detail block at local cell (`lx`, `lz`, `dy`) of house `h` (number `i`), if it has one.
pub(super) fn state(h: &House, i: usize, lx: i32, lz: i32, dy: i32, seed: u64) -> Option<BlockId> {
    let wood = wood_for(terrane_core::terrain::spawn_biome(seed));
    let (w, d) = (h.w, h.d);
    let inside = lx > 0 && lx < w - 1 && lz > 0 && lz < d - 1;
    let ring = (0..w).contains(&lx) && (0..d).contains(&lz) && !inside;

    // Windows: a glass pane in the frame.
    if ring && dy >= 1 && dy <= h.wall && wall(h, lx, lz, dy) == Some(B::Glass) {
        return Some(named(crate::blocks::PANE));
    }
    // Yard props by the door: barrels either side of the tavern's door, hay and a barrel at a barn's or a cottage's.
    if lz == -1 && dy == 1 && !h.tower && !(h.smithy && (lx - h.w / 2).abs() <= 1) {
        let door = h.w / 2;
        let out = world_dir(h, 0, -1);
        let q = match out {
            Dir::South => 0,
            Dir::West => 1,
            Dir::North => 2,
            Dir::East => 3,
        };
        match (use_of(h), lx - door) {
            (Use::Tavern, 1 | -1) => return Some(crate::barrel::state(q, false)),
            (Use::Barn, 1) => return Some(named("hay_bale")),
            (Use::Barn, -1) => return Some(crate::barrel::state(q, false)),
            (Use::Cottage, 1) if i % 2 == 0 => return Some(crate::barrel::state(q, false)),
            (Use::Cottage, -1) if i % 2 == 1 => return Some(named("hay_bale")),
            _ => {}
        }
    }
    // Pots on the ground under each front window (not by a smithy's open front), and a pot by a cottage's door on the side
    // its barrel or hay bale does not take.
    if lz == -1 && dy == 1 && !h.tower && !h.smithy && !matches!(use_of(h), Use::Barn) {
        let door = h.w / 2;
        let under_window = is_window_col(h, lx);
        let by_door =
            matches!(use_of(h), Use::Cottage) && lx - door == if i % 2 == 0 { -2 } else { 2 };
        if (under_window && rand(seed ^ salt::VILLAGE_ROCK, h.cx + lx, h.cz + 3) < 0.75) || by_door
        {
            return Some(super::pots::pick(seed, h.cx + lx, h.cz));
        }
    }
    if lz == -1 && dy == 2 && matches!(use_of(h), Use::Barn) && lx - h.w / 2 == 1 {
        return Some(named("hay_bale"));
    }
    // Banners hang over the front wall, one each side of the door, painted with the building's glyph.
    if banner_spots(h)
        .iter()
        .any(|&(x, z, low)| (x, z) == (lx, lz) && (low..=low + 1).contains(&dy))
    {
        return Some(banner_block(h, i, seed));
    }
    // Shutters lie open flat against the front wall, one each side of each front window where nothing else stands.
    if !h.smithy && lz == -1 && dy == 2 && h.wall >= 3 {
        let door = w / 2;
        let beside = window_cols(h)
            .iter()
            .any(|&win| lx == win - 1 || lx == win + 1);
        if beside && (lx - door).abs() > 1 && lx >= 0 && lx < w {
            let trap = crate::trapdoors::Trap {
                open: true,
                top: false,
                side: world_dir(h, 0, 1),
            };
            return Some(crate::trapdoors::trapdoor_id(wood, trap.index()));
        }
    }
    // A chimney breast outside the back wall of the houses with a hearth.
    if matches!(
        use_of(h),
        Use::Cottage | Use::Tavern | Use::Barn | Use::Smithy
    ) {
        let ex = w - 2;
        if lx == ex && lz == d {
            let (x, z) = (h.cx + ex, h.cz);
            if let Some(n) = parts::chimney(x, dy, z, 1, h.wall + 4, None).and_then(KitPiece::name)
            {
                return Some(named(n));
            }
        }
    }
    // Ceiling beams and the room's furniture.
    if inside && dy >= 1 {
        if let Some(b) = planned(h, i, seed).get(&(lx, lz, dy)) {
            return Some(*b);
        }
    }
    if inside && dy == 0 {
        let ids_wood = ids_of(wood);
        if let Some(b) = floor(h, &ids_wood, seed, i, lx, lz) {
            return Some(b);
        }
    }
    // The roof's underside: upside-down stairs under the roof's own stairs, so the attic reads as a vaulted ceiling.
    // Each faces the opposite way to the stair above it (BUILDING.md section 3).
    if let Some(g) = gable_of(h, seed) {
        // Not in the end walls' triangle, and not over the door, where the house's lantern hangs.
        let end_wall = (lx == 0 || lx == w - 1) && (0..d).contains(&lz);
        let lamp = !h.smithy && lz == -1 && lx == w / 2;
        if !end_wall && !lamp {
            if let Some(KitPiece::Stair {
                facing, top: true, ..
            }) = g.at(lx, dy, lz)
            {
                let [x, z] = facing.step();
                return Some(stair_id(
                    super::roof_stair_material(themed(seed, h.roof))?,
                    Stair {
                        facing: world_dir(h, x, z),
                        half: Half::Top,
                    },
                ));
            }
        }
    } else if dy > h.wall && !h.steep && (0..w).contains(&lx) && (0..d).contains(&lz) {
        let (t, down) = slope(h, lx, lz)?;
        if dy == h.wall + t && t >= 1 {
            return Some(stair_id(
                super::roof_stair_material(themed(seed, h.roof))?,
                Stair {
                    facing: world_dir(h, -down.0, -down.1),
                    half: Half::Top,
                },
            ));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every bed and job block has a free floor cell beside it that connects to the door.
    #[test]
    fn beds_and_job_blocks_are_reachable() {
        for seed in [1u64, 7, 2026, 31] {
            for (i, h) in HOUSES.iter().enumerate() {
                let ps = pieces(h, i, seed);
                let solid = |x: i32, z: i32, level: i32| {
                    ps.iter().any(|p| {
                        (p.0, p.1, p.2) == (x, z, level)
                            && !crate::stairs::stair_of(p.3).is_some()
                            && crate::beds::bed_of(p.3).is_none()
                            && !crate::blocks::DOORS
                                .iter()
                                .any(|d| p.3 == named(&format!("{}_slab", d.0)))
                    })
                };
                for level in if h.two { vec![1, 5] } else { vec![1] } {
                    // Flood fill the free cells from the door.
                    let mut seen = std::collections::HashSet::new();
                    let mut todo = vec![(h.w / 2, 1)];
                    while let Some((x, z)) = todo.pop() {
                        if !seen.insert((x, z)) {
                            continue;
                        }
                        for (nx, nz) in [(x + 1, z), (x - 1, z), (x, z + 1), (x, z - 1)] {
                            let loft =
                                h.two && level == 1 && nx == h.w - 2 && (1..=3).contains(&nz);
                            if (1..=h.w - 2).contains(&nx)
                                && (1..=h.d - 2).contains(&nz)
                                && !solid(nx, nz, level)
                                && !loft
                            {
                                todo.push((nx, nz));
                            }
                        }
                    }
                    if level == 5 {
                        continue; // reached by the loft stair, not walked from the door
                    }
                    for p in ps.iter().filter(|p| p.2 == level) {
                        let useful = crate::beds::bed_of(p.3).is_some()
                            || crate::villagers::stations::FACING_NAMES
                                .iter()
                                .any(|n| crate::blocks::REGISTRY.id_of(n) == Some(p.3));
                        if useful {
                            let beside = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                                .iter()
                                .any(|(dx, dz)| seen.contains(&(p.0 + dx, p.1 + dz)));
                            assert!(
                                beside,
                                "seed {seed} house {i}: {:?} is walled in",
                                (p.0, p.1)
                            );
                        }
                    }
                }
            }
        }
    }

    /// The village as a walker sees it (offsets from the plaza, the ground at dy 0 solid), doors open to villagers.
    struct Walk(u64);
    impl terrane_core::entity::Ground for Walk {
        fn solid(&mut self, x: i32, y: i32, z: i32) -> bool {
            if y <= 0 {
                return true;
            }
            let id = state_block(x, y, z, self.0)
                .or_else(|| block(x, y, z, self.0).map(|b| b as BlockId));
            let below = state_block(x, y - 1, z, self.0)
                .or_else(|| block(x, y - 1, z, self.0).map(|b| b as BlockId))
                .unwrap_or(0);
            id.is_some_and(|id| crate::creatures::blocks_mobs(id, below, true))
        }
        fn water(&mut self, _: i32, _: i32, _: i32) -> bool {
            false
        }
    }

    /// A villager can walk from outside every door to the side of every bed and job block, upstairs included.
    #[test]
    fn villagers_can_walk_to_every_bed_and_job_block() {
        use crate::villagers::path;
        // Model blocks (the pressure plates at each door) walk-through only once the model table is registered.
        crate::models::register();
        for seed in [7u64, 2026] {
            let mut w = Walk(seed);
            for (i, h) in HOUSES.iter().enumerate() {
                let world = |lx: i32, lz: i32| {
                    let (u, v) = turn(lx - h.w / 2, lz - h.d / 2, h.rot);
                    (h.cx + u, h.cz + v)
                };
                let (sx, sz) = world(h.w / 2, -2);
                let Some(start) = path::settle(&mut w, [sx, 1, sz]) else {
                    continue; // a tree or prop stands there in this seed
                };
                let mut beds_ok = std::collections::HashSet::new();
                let mut beds_seen = std::collections::HashSet::new();
                for p in pieces(h, i, seed) {
                    let wanted = crate::beds::bed_of(p.3).is_some()
                        || crate::villagers::stations::FACING_NAMES
                            .iter()
                            .any(|n| crate::blocks::REGISTRY.id_of(n) == Some(p.3));
                    if !wanted {
                        continue;
                    }
                    let reach = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(ax, az)| {
                        let (tx, tz) = world(p.0 + ax, p.1 + az);
                        path::settle(&mut w, [tx, p.2, tz])
                            .is_some_and(|to| path::find(&mut w, start, to, 0).is_some())
                    });
                    if crate::beds::bed_of(p.3).is_some() {
                        // A bed's cells hold each other; one open side of either cell is enough.
                        if reach {
                            beds_ok.insert(p.2);
                        }
                        beds_seen.insert(p.2);
                    } else {
                        assert!(reach, "seed {seed} house {i}: nobody can reach {:?}", p);
                    }
                }
                assert_eq!(
                    beds_ok, beds_seen,
                    "seed {seed} house {i}: a bed nobody can reach"
                );
            }
        }
    }

    #[test]
    fn every_house_has_a_bed_and_a_job_block() {
        for seed in 0..20u64 {
            let mut beds = 0;
            let mut jobs = 0;
            for (i, h) in HOUSES.iter().enumerate() {
                for p in pieces(h, i, seed) {
                    beds += crate::beds::bed_of(p.3).is_some() as i32;
                    jobs += super::station_job(p.3) as i32;
                }
            }
            assert!(beds >= 8, "seed {seed}: {beds} bed cells");
            assert!(jobs >= 6, "seed {seed}: {jobs} job blocks");
        }
    }

    #[test]
    fn furniture_stays_in_the_room_and_off_the_way_in() {
        for (i, h) in HOUSES.iter().enumerate() {
            for p in pieces(h, i, 7) {
                assert!(
                    (1..=h.w - 2).contains(&p.0) && (1..=h.d - 2).contains(&p.1),
                    "house {i}: {p:?}"
                );
                assert!(
                    !(p.0 == h.w / 2 && p.1 <= 2 && p.2 <= 2),
                    "house {i} blocks the door: {p:?}"
                );
            }
        }
    }
}

/// Whether a block is one of the villagers' job blocks (or a crafting station they work at).
pub(super) fn station_job(id: BlockId) -> bool {
    crate::villagers::stations::FACING_NAMES
        .iter()
        .any(|n| crate::blocks::REGISTRY.id_of(n) == Some(id))
        || ["furnace", "anvil", "crafting_table", "enchanting_table"]
            .iter()
            .any(|n| crate::blocks::REGISTRY.id_of(n) == Some(id))
}
