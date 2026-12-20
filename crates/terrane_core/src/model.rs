//! Model blocks: blocks that are drawn as a small model (fine voxels, see `fine`) instead of a cube, and that come in
//! several states. A lantern is the first: it stands on the ground, hangs from a ceiling, or is mounted on a wall
//! with a facing. Later pieces (fences, signs, torches, doors) use the same machinery.
//!
//! How it works, in one paragraph. Block ids stay one byte, so each state of a model is its own id (a *state block*),
//! and the states of one model form a *group*. The first id of a group is its *base*: the id the item places, the id
//! a break drops as, and the one the registry lists as the model's name. The game registers its groups once at start
//! (`register`). Everything else reads the table:
//!
//! - placement: `choose` picks the state from the face that was clicked and what supports each state;
//! - support: `Attach::support_offset` says which neighbour a state hangs on, `dependents` lists the state blocks
//!   next to a cell that lean on it, so a break can drop them when their support goes;
//! - targeting: `bounds` is the state's box in block units, and `ray_box` tests a ray against it, so aiming at a
//!   wall lantern does not select the whole cell;
//! - drawing: the game draws each state block as a prop of its own (`PlantContent::placed`), the mesher treats
//!   it as air (`block::is_prop_block`), and the body walks through it.
//!
//! Pure data and functions. No dependencies, no graphics, and nothing here names a game or a block.
use crate::block::BlockId;
use std::sync::OnceLock;

/// One of the four horizontal directions. `East` is +x and `South` is +z, the way the world's axes run.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Dir {
    East,
    West,
    South,
    North,
}

impl Dir {
    pub const ALL: [Dir; 4] = [Dir::East, Dir::West, Dir::South, Dir::North];

    /// The step in x and z.
    pub fn step(self) -> [i32; 2] {
        match self {
            Dir::East => [1, 0],
            Dir::West => [-1, 0],
            Dir::South => [0, 1],
            Dir::North => [0, -1],
        }
    }

    pub fn opposite(self) -> Dir {
        match self {
            Dir::East => Dir::West,
            Dir::West => Dir::East,
            Dir::South => Dir::North,
            Dir::North => Dir::South,
        }
    }

    /// The direction a face normal points, or `None` for a vertical or zero normal.
    pub fn from_normal(n: [i32; 3]) -> Option<Dir> {
        match n {
            [1, 0, 0] => Some(Dir::East),
            [-1, 0, 0] => Some(Dir::West),
            [0, 0, 1] => Some(Dir::South),
            [0, 0, -1] => Some(Dir::North),
            _ => None,
        }
    }

    /// A short lowercase key (`e`, `w`, `s`, `n`), for block names.
    pub fn key(self) -> &'static str {
        match self {
            Dir::East => "e",
            Dir::West => "w",
            Dir::South => "s",
            Dir::North => "n",
        }
    }
}

/// Where a model block is held. `Wall(d)` is mounted on the wall that lies toward `d` from the block's own cell, so the
/// model reaches out from that wall the other way.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Attach {
    /// Stands on the block below.
    Floor,
    /// Hangs from the block above.
    Ceiling,
    /// Mounted on the block that lies toward the direction.
    Wall(Dir),
}

impl Attach {
    /// Every state, in the order `index` numbers them.
    pub const ALL: [Attach; 6] = [
        Attach::Floor,
        Attach::Ceiling,
        Attach::Wall(Dir::East),
        Attach::Wall(Dir::West),
        Attach::Wall(Dir::South),
        Attach::Wall(Dir::North),
    ];

    pub fn index(self) -> usize {
        match self {
            Attach::Floor => 0,
            Attach::Ceiling => 1,
            Attach::Wall(Dir::East) => 2,
            Attach::Wall(Dir::West) => 3,
            Attach::Wall(Dir::South) => 4,
            Attach::Wall(Dir::North) => 5,
        }
    }

    /// From the cell of the block to its support: the neighbour the state leans on.
    pub fn support_offset(self) -> [i32; 3] {
        match self {
            Attach::Floor => [0, -1, 0],
            Attach::Ceiling => [0, 1, 0],
            Attach::Wall(d) => {
                let [x, z] = d.step();
                [x, 0, z]
            }
        }
    }

    /// The cell that supports a block of this state placed at `cell`.
    pub fn support_cell(self, cell: [i32; 3]) -> [i32; 3] {
        let o = self.support_offset();
        [cell[0] + o[0], cell[1] + o[1], cell[2] + o[2]]
    }

    /// The state a click on a face asks for. `normal` is the face's outward normal: the top of a block asks for a
    /// block standing on it, the underside for one hanging from it, a side for one mounted on that side.
    pub fn from_face(normal: [i32; 3]) -> Option<Attach> {
        match normal {
            [0, 1, 0] => Some(Attach::Floor),
            [0, -1, 0] => Some(Attach::Ceiling),
            n => Dir::from_normal(n).map(|d| Attach::Wall(d.opposite())),
        }
    }
}

/// One state of a model: its block id, how it is held, and its box in block units from the cell's corner
/// (`[min x, min y, min z, max x, max y, max z]`), which is what the aim hits.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct StateDef {
    pub id: BlockId,
    pub attach: Attach,
    pub bounds: [f32; 6],
    /// The box the body collides with, when the model is not walk-through (a fence). `None` walks through.
    pub collide: Option<[f32; 6]>,
    /// Stands anywhere and needs nothing to hold it (fences, slabs): a break next to it never drops it.
    pub free: bool,
    /// Drawn by the prop layer (`block::mark_prop_block`). `false` for a block the mesher draws itself (a slab): it
    /// is in the table only for its box, its base and its states.
    pub prop: bool,
    /// Joins its neighbours (a fence): the aim also covers an arm toward each side that holds the same model group or
    /// a whole solid block, so a rail can be pointed at.
    pub joins: bool,
    /// Names another block as this state's base (what it drops and what its item is), for a shape that is its own
    /// group but belongs to a family (a door's eight shapes). `None`: the first id of the group.
    pub base_override: Option<BlockId>,
}

impl StateDef {
    /// A walk-through prop state that needs a support: the lantern's kind.
    pub const fn held(id: BlockId, attach: Attach, bounds: [f32; 6]) -> StateDef {
        StateDef {
            id,
            attach,
            bounds,
            collide: None,
            free: false,
            prop: true,
            joins: false,
            base_override: None,
        }
    }
}

/// What the table knows about a state block.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Info {
    /// The base id of the model's group.
    pub base: BlockId,
    pub attach: Attach,
    pub bounds: [f32; 6],
    /// Needs no support (see `StateDef::free`).
    pub free: bool,
    /// See `StateDef::joins`.
    pub joins: bool,
}

struct Table {
    by_id: Vec<Option<Info>>,
    /// For each group (by base id), the id of each state, in `Attach::index` order.
    states: Vec<(BlockId, [Option<BlockId>; 6])>,
}

static TABLE: OnceLock<Table> = OnceLock::new();

/// Registers the game's model groups, once, before anything is meshed or placed. The first state of a group is its
/// base. Every state id is marked as a prop block (`block::mark_prop_block`). A second call is ignored, so a tool and
/// the game can both call it. Panics on a group with no state, a repeated id or a repeated state, which is a
/// mistake in the game's table.
pub fn register(groups: &[&[StateDef]]) {
    TABLE.get_or_init(|| {
        let mut table = Table {
            by_id: vec![None; crate::block::ID_SPACE],
            states: Vec::new(),
        };
        for group in groups {
            let first = group.first().expect("a model group needs a state");
            let base = first.base_override.unwrap_or(first.id);
            let mut states = [None; 6];
            for s in group.iter() {
                assert!(
                    table.by_id[s.id as usize].is_none(),
                    "model state id {} used twice",
                    s.id
                );
                assert!(
                    states[s.attach.index()].is_none(),
                    "model group {base} has {:?} twice",
                    s.attach
                );
                states[s.attach.index()] = Some(s.id);
                table.by_id[s.id as usize] = Some(Info {
                    base,
                    attach: s.attach,
                    bounds: s.bounds,
                    free: s.free,
                    joins: s.joins,
                });
                if s.prop {
                    crate::block::mark_prop_block(s.id);
                }
                if let Some(c) = s.collide {
                    crate::block::mark_collider(s.id, c);
                }
            }
            table.states.push((base, states));
        }
        table
    });
}

/// Model blocks whose aimed outline is the box of their bounds, not their silhouette: solid cuboids (a trough, a chest)
/// whose silhouette would cut a notch from a box the eye reads as one block. Nothing is marked by default.
static BOX_OUTLINE: [std::sync::atomic::AtomicU64; crate::block::ID_WORDS] =
    [const { std::sync::atomic::AtomicU64::new(0) }; crate::block::ID_WORDS];

/// Marks model block `id` as outlined by the box of its bounds (see `BOX_OUTLINE`).
pub fn mark_box_outline(id: BlockId) {
    BOX_OUTLINE[(id >> 6) as usize]
        .fetch_or(1u64 << (id & 63), std::sync::atomic::Ordering::Relaxed);
}

/// Whether the aimed outline of `id` is its bounds box (see `mark_box_outline`).
#[inline]
pub fn box_outline(id: BlockId) -> bool {
    BOX_OUTLINE[(id >> 6) as usize].load(std::sync::atomic::Ordering::Relaxed) & (1u64 << (id & 63))
        != 0
}

/// The table's entry for a block, or `None` when the block is not a model state (or nothing is registered).
#[inline]
pub fn info(id: BlockId) -> Option<Info> {
    TABLE.get().and_then(|t| t.by_id[id as usize])
}

#[inline]
pub fn is_model(id: BlockId) -> bool {
    info(id).is_some()
}

/// Blocks that are not model states but break, and drop, as another block: `mark_drop_base`.
static DROP_BASES: std::sync::RwLock<Option<std::collections::HashMap<BlockId, BlockId>>> =
    std::sync::RwLock::new(None);

/// Makes block `id` break as (and drop) block `base`, for a block that is not a model state (a stair's states all
/// drop the one stair the bag holds). Nothing is marked by default.
pub fn mark_drop_base(id: BlockId, base: BlockId) {
    DROP_BASES
        .write()
        .unwrap()
        .get_or_insert_with(Default::default)
        .insert(id, base);
}

/// The base id of a block's group: the block itself when it is not a model state (or a marked drop block).
#[inline]
pub fn base(id: BlockId) -> BlockId {
    if let Some(i) = info(id) {
        return i.base;
    }
    DROP_BASES
        .read()
        .unwrap()
        .as_ref()
        .and_then(|m| m.get(&id).copied())
        .unwrap_or(id)
}

/// The id of the state `attach` in the group of `id`, if the group has that state.
pub fn state_id(id: BlockId, attach: Attach) -> Option<BlockId> {
    let b = base(id);
    TABLE
        .get()?
        .states
        .iter()
        .find(|(base, _)| *base == b)
        .and_then(|(_, s)| s[attach.index()])
}

/// The state to place for a click. `normal` is the clicked face's outward normal, `look` the way the player looks
/// (only its x and z are used) and `supported` says whether a state has something to hold it at the target cell.
/// The clicked face's own state wins when the group has it and it is supported. Otherwise the others are tried:
/// floor, then ceiling, then the walls, nearest to the way the player faces first. `None` when nothing holds it.
pub fn choose(
    id: BlockId,
    normal: [i32; 3],
    look: [f32; 3],
    supported: impl Fn(Attach) -> bool,
) -> Option<BlockId> {
    let mut order: Vec<Attach> = Vec::with_capacity(7);
    order.extend(Attach::from_face(normal));
    order.extend([Attach::Floor, Attach::Ceiling]);
    let mut walls = Dir::ALL;
    // A wall in the direction the player faces first: the larger the look's dot with the step, the earlier.
    walls.sort_by(|a, b| {
        let dot = |d: &Dir| {
            let [x, z] = d.step();
            -(look[0] * x as f32 + look[2] * z as f32)
        };
        dot(a).total_cmp(&dot(b))
    });
    order.extend(walls.map(Attach::Wall));
    order
        .into_iter()
        .find_map(|a| state_id(id, a).filter(|_| supported(a)))
}

/// The state blocks next to `cell` that lean on it: for each of the six neighbours, the neighbour's cell and its
/// state, when `block_at` says that neighbour is a model state whose support cell is `cell`. A break of `cell` calls
/// this to find what must fall (`block_at` reads the world).
pub fn dependents(
    cell: [i32; 3],
    mut block_at: impl FnMut([i32; 3]) -> BlockId,
) -> Vec<([i32; 3], BlockId)> {
    let mut out = Vec::new();
    for o in [
        [1, 0, 0],
        [-1, 0, 0],
        [0, 1, 0],
        [0, -1, 0],
        [0, 0, 1],
        [0, 0, -1],
    ] {
        let at = [cell[0] + o[0], cell[1] + o[1], cell[2] + o[2]];
        let id = block_at(at);
        if let Some(i) = info(id) {
            if !i.free && i.attach.support_cell(at) == cell {
                out.push((at, id));
            }
        }
    }
    out
}

/// Where a ray meets a box, in the box's own coordinates. `origin` and `dir` are in block units from the cell corner.
/// Returns the distance along `dir` (a unit vector) and the outward normal of the face entered, or `None` on a miss.
/// An origin inside the box gives distance 0 and a zero normal (the same as a ray that starts inside a cube). A
/// ray that only grazes an edge or a corner counts as a miss; parallel rays outside a slab miss.
pub fn ray_box(origin: [f64; 3], dir: [f64; 3], bounds: [f32; 6]) -> Option<(f64, [i32; 3])> {
    let mut t_near = f64::NEG_INFINITY;
    let mut t_far = f64::INFINITY;
    let mut normal = [0i32; 3];
    for a in 0..3 {
        let (lo, hi) = (bounds[a] as f64, bounds[a + 3] as f64);
        if dir[a].abs() < 1e-12 {
            if origin[a] <= lo || origin[a] >= hi {
                return None;
            }
            continue;
        }
        let (mut t0, mut t1) = ((lo - origin[a]) / dir[a], (hi - origin[a]) / dir[a]);
        // The face entered is the low face when the ray runs up the axis, the high face when it runs down.
        let n = if dir[a] > 0.0 { -1 } else { 1 };
        if t0 > t1 {
            std::mem::swap(&mut t0, &mut t1);
        }
        if t0 > t_near {
            t_near = t0;
            normal = [0; 3];
            normal[a] = n;
        }
        t_far = t_far.min(t1);
        if t_near >= t_far {
            return None;
        }
    }
    if t_far <= 0.0 {
        return None;
    }
    if t_near <= 0.0 {
        return Some((0.0, [0; 3]));
    }
    Some((t_near, normal))
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOX: [f32; 6] = [0.3, 0.0, 0.3, 0.7, 0.6, 0.7];

    fn setup() {
        let st = |id, attach| StateDef::held(id, attach, BOX);
        register(&[&[
            st(200, Attach::Floor),
            st(201, Attach::Ceiling),
            st(202, Attach::Wall(Dir::East)),
            st(203, Attach::Wall(Dir::West)),
            st(204, Attach::Wall(Dir::South)),
            st(205, Attach::Wall(Dir::North)),
        ]]);
    }

    #[test]
    fn a_click_asks_for_the_state_that_fits_the_face() {
        assert_eq!(Attach::from_face([0, 1, 0]), Some(Attach::Floor));
        assert_eq!(Attach::from_face([0, -1, 0]), Some(Attach::Ceiling));
        // The east face of a block: the new block sits east of it, so its wall is to its west.
        assert_eq!(Attach::from_face([1, 0, 0]), Some(Attach::Wall(Dir::West)));
        assert_eq!(Attach::from_face([0; 3]), None);
    }

    #[test]
    fn the_support_cell_is_the_neighbour_the_state_leans_on() {
        let c = [5, 10, -3];
        assert_eq!(Attach::Floor.support_cell(c), [5, 9, -3]);
        assert_eq!(Attach::Ceiling.support_cell(c), [5, 11, -3]);
        assert_eq!(Attach::Wall(Dir::East).support_cell(c), [6, 10, -3]);
        assert_eq!(Attach::Wall(Dir::North).support_cell(c), [5, 10, -4]);
    }

    #[test]
    fn choose_takes_the_clicked_face_then_falls_back() {
        setup();
        let look = [0.0, 0.0, 1.0];
        assert_eq!(choose(200, [0, 1, 0], look, |_| true), Some(200));
        assert_eq!(choose(204, [0, -1, 0], look, |_| true), Some(201));
        assert_eq!(choose(200, [1, 0, 0], look, |_| true), Some(203));
        // The clicked face has nothing to hold it: floor is tried next, then the ceiling.
        assert_eq!(
            choose(200, [1, 0, 0], look, |a| a == Attach::Ceiling),
            Some(201)
        );
        // Only a wall is supported: the one the player faces comes first.
        let walls = |a: Attach| matches!(a, Attach::Wall(_));
        assert_eq!(choose(200, [0, 1, 0], [0.0, 0.0, 1.0], walls), Some(204));
        assert_eq!(choose(200, [0, 1, 0], [-1.0, 0.0, 0.0], walls), Some(203));
        assert_eq!(choose(200, [0, 1, 0], look, |_| false), None);
        // Any state of a group names the group.
        assert_eq!(base(205), 200);
        assert_eq!(base(7), 7);
    }

    #[test]
    fn dependents_are_the_states_that_lean_on_a_cell() {
        setup();
        let world = |p: [i32; 3]| match p {
            [0, 1, 0] => 200,  // standing on the cell
            [0, -1, 0] => 200, // standing on the cell below that one, not on ours
            [1, 0, 0] => 203,  // mounted on the wall to its west: ours
            [0, 0, 1] => 205,  // mounted on the wall to its north: ours
            [-1, 0, 0] => 203, // mounted on the wall to ITS west, (-2, 0, 0): not ours
            _ => 0,
        };
        let mut got = dependents([0, 0, 0], world);
        got.sort();
        assert_eq!(
            got,
            vec![([0, 0, 1], 205), ([0, 1, 0], 200), ([1, 0, 0], 203)]
        );
    }

    #[test]
    fn a_ray_meets_the_box_not_the_cell() {
        // From the west along +x at mid height: enters the box's west face at x = 0.3.
        let hit = ray_box([-1.0, 0.3, 0.5], [1.0, 0.0, 0.0], BOX).unwrap();
        assert!((hit.0 - 1.3).abs() < 1e-6);
        assert_eq!(hit.1, [-1, 0, 0]);
        // Straight down onto the top: normal +y.
        let hit = ray_box([0.5, 2.0, 0.5], [0.0, -1.0, 0.0], BOX).unwrap();
        assert!((hit.0 - 1.4).abs() < 1e-6);
        assert_eq!(hit.1, [0, 1, 0]);
        // A ray through the empty corner of the cell misses.
        assert!(ray_box([-1.0, 0.3, 0.1], [1.0, 0.0, 0.0], BOX).is_none());
        // Pointing away misses; starting inside is distance 0 with no face.
        assert!(ray_box([2.0, 0.3, 0.5], [1.0, 0.0, 0.0], BOX).is_none());
        assert_eq!(
            ray_box([0.5, 0.3, 0.5], [1.0, 0.0, 0.0], BOX),
            Some((0.0, [0; 3]))
        );
    }
}
