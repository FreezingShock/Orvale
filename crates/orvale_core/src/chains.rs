//! The chain (16 Dec 2026, rebuilt 17 Dec from Nate's Blockbench model): a model block that hangs a lantern. One group
//! of six states, picked by the face a click lands on (`model::choose`):
//!
//! - `chain` (the item) hangs from the block above: click the underside of a block;
//! - `chain_floor` stands on the block below: click the top of a block;
//! - `chain_wall_e`/`_w` run east-west and `chain_wall_s`/`_n` run north-south, held by the block at that end: click
//!   the side of a block and the chain reaches out from it through the MIDDLE of its cell.
//!
//! The links are Nate's `chain.json` (Blockbench, 16 units a block) box for box: thin links three voxels across with a
//! one-voxel eye, alternating between the x-y and the z-y plane, each link's end bar shared with the next so they
//! interlock, the whole column turned 45 degrees about the vertical (Blockbench's `rotation: y 45`). The prop layer
//! turns it (`place_of`), so the model stays on the voxel grid and the turn is exact. The model's half-voxel centre
//! (Blockbench's 7.5 to 8.5) is the voxel column 7 moved half a voxel by the same placement. A column fills its cell
//! from bottom to top and repeats every cell, so a stack of chains is one unbroken chain.
//!
//! A lying chain is the same column laid along its axis through the middle of the cell. The prop layer can only turn a
//! prop about the vertical, so a lying chain is not turned about its own axis: its links lie flat and upright in turn.
//!
//! Turned pieces drawn beside other blocks (`more_props`): a lantern's top knob and its hanging chain (`models`), and
//! the hook that carries a hanging lantern or chain up into a lying chain above it.
use crate::models::Canvas;
use terrane_core::block::BlockId;
use terrane_core::fine::{Place, Prop, Voxel};
use terrane_core::model::{Attach, Dir};

type Rgb = [u8; 3];

/// Blue-slate iron (the lantern's frame family), with a lit tone for the bars where two links meet and a darker one
/// for the ends of a link's sides, so each ring reads on its own. Never black.
const IRON: Rgb = [0x2C, 0x35, 0x54];
const IRON_L: Rgb = [0x40, 0x4C, 0x72];
const IRON_D: Rgb = [0x26, 0x2E, 0x4A];

/// The chain's states: block name, how it is held, sprite name. The first is the base: the id the item places.
pub const CHAIN: [(&str, Attach, &str); 6] = [
    ("chain", Attach::Ceiling, "model_chain_hanging"),
    ("chain_floor", Attach::Floor, "model_chain_floor"),
    (
        "chain_wall_e",
        Attach::Wall(Dir::East),
        "model_chain_wall_e",
    ),
    (
        "chain_wall_w",
        Attach::Wall(Dir::West),
        "model_chain_wall_w",
    ),
    (
        "chain_wall_s",
        Attach::Wall(Dir::South),
        "model_chain_wall_s",
    ),
    (
        "chain_wall_n",
        Attach::Wall(Dir::North),
        "model_chain_wall_n",
    ),
];

/// The voxel column the model is centred on in x and z (Blockbench 7.5 to 8.5, moved half a voxel by `turned`).
const C: i32 = 7;

/// One Blockbench box of a link, in voxels: its side (`-1`, `0` or `1` from the centre column) along x and z, and the
/// rows it covers (inclusive). `dx != 0` is a side of a link in the x-y plane; `dz != 0`, the z-y plane; both 0, a
/// bar where two links meet.
type LinkBox = (i32, i32, i32, i32);

/// Nate's `chain.json`, element for element (Blockbench y from..to becomes rows from..to - 1).
const CHAIN_JSON: [LinkBox; 20] = [
    (0, 1, 14, 15),
    (0, 0, 14, 14),
    (0, 0, 12, 12),
    (0, 0, 9, 9),
    (0, 0, 6, 6),
    (0, 0, 1, 1),
    (0, 0, 3, 3),
    (0, -1, 14, 15),
    (0, 1, 0, 1),
    (0, -1, 0, 1),
    (0, 1, 3, 6),
    (0, -1, 3, 6),
    (-1, 0, 6, 9),
    (1, 0, 6, 9),
    (-1, 0, 12, 14),
    (1, 0, 12, 14),
    (-1, 0, 1, 3),
    (1, 0, 1, 3),
    (0, 1, 9, 12),
    (0, -1, 9, 12),
];

/// The links of Nate's `template_hanging_lantern.json` above the lantern's cap: a short chain from the cap (row 10)
/// to the top of the cell, drawn from row 0 of its own sprite and lifted `LANTERN_CHAIN_LIFT`.
const LANTERN_CHAIN_JSON: [LinkBox; 8] = [
    (-1, 0, 11, 14),
    (1, 0, 11, 14),
    (0, 1, 10, 11),
    (0, -1, 10, 11),
    (0, 0, 11, 11),
    (0, 1, 14, 15),
    (0, 0, 14, 14),
    (0, -1, 14, 15),
];
/// Where the hanging lantern's chain starts.
pub const LANTERN_CHAIN_LIFT: i32 = 10;

/// The knob on a standing lantern's cap in Nate's `template_lantern.json`: a plus, two rows tall, turned 45 degrees.
const LANTERN_KNOB_JSON: [LinkBox; 3] = [(-1, 0, 0, 1), (1, 0, 0, 1), (0, 0, 0, 1)];
/// How high the knob sits: on the lantern's two-row cap at rows 7 and 8.
pub const LANTERN_KNOB_LIFT: i32 = 9;

/// The rows of the chain that the hook into a lying chain above shows: up to the bar where the third link closes,
/// which meets the lying chain's lowest voxels (rows 6 to 8, lifted half a voxel).
const HOOK_TOP: i32 = 6;

/// Draws link boxes, lowered by `drop` rows and cut above row `top`: link sides in iron with darker ends, the bars where
/// links meet lit (drawn last so a side never covers one).
fn draw(c: &mut Canvas, boxes: &[LinkBox], drop: i32, top: i32) {
    for &(dx, dz, y0, y1) in boxes {
        for y in y0..=y1.min(top) {
            let rgb = if y == y0 || y == y1 { IRON_D } else { IRON };
            c.set(C + dx, y - drop, C + dz, rgb);
        }
    }
    for &(dx, dz, y0, y1) in boxes {
        if dx == 0 && dz == 0 {
            for y in y0..=y1.min(top) {
                c.set(C, y - drop, C, IRON_L);
            }
        }
    }
}

/// The upright chain: Nate's model, not yet turned (the prop layer turns it).
fn upright() -> Canvas {
    let mut c = Canvas::default();
    draw(&mut c, &CHAIN_JSON, 0, 15);
    c
}

/// The upright chain laid along an axis through the middle of its cell: (x, y, z) -> along, up, across.
fn lying(along_x: bool) -> Canvas {
    let mut c = Canvas::default();
    for v in upright().done() {
        let (x, y, z) = (v.x as i32, v.y as i32, v.z as i32);
        let (nx, ny, nz) = if along_x { (y, x, z) } else { (x, z, y) };
        c.set(nx, ny, nz, v.rgb);
    }
    c
}

/// The model of one chain state, by sprite name (`models::voxels_of` calls this for the chain's sprites).
pub fn voxels(sprite: &str) -> Option<Vec<Voxel>> {
    let (_, attach, _) = CHAIN.iter().find(|(_, _, s)| *s == sprite)?;
    Some(
        match attach {
            Attach::Ceiling | Attach::Floor => upright(),
            Attach::Wall(Dir::East | Dir::West) => lying(true),
            Attach::Wall(Dir::South | Dir::North) => lying(false),
        }
        .done(),
    )
}

/// The turned pieces drawn beside other blocks: the hook into a lying chain, the lantern's knob and its chain.
const EXTRA: [&str; 3] = [
    "model_chain_hook",
    "model_lantern_knob",
    "model_lantern_chain",
];
/// How many sprites `extra_sprites` adds.
pub const EXTRA_SPRITES: usize = EXTRA.len();

/// The turned pieces, for the sprite library. Each stands on its sprite's floor; its prop lifts it.
pub fn extra_sprites() -> Vec<(&'static str, Vec<Voxel>)> {
    let mut hook = Canvas::default();
    draw(&mut hook, &CHAIN_JSON, 0, HOOK_TOP);
    let mut knob = Canvas::default();
    draw(&mut knob, &LANTERN_KNOB_JSON, 0, 15);
    let mut chain = Canvas::default();
    draw(&mut chain, &LANTERN_CHAIN_JSON, LANTERN_CHAIN_LIFT, 15);
    vec![
        (EXTRA[0], hook.done()),
        (EXTRA[1], knob.done()),
        (EXTRA[2], chain.done()),
    ]
}

/// The knob at its height on the cap, not turned: for the lantern's item model, where it reads as a plus.
pub fn knob_voxels() -> Vec<Voxel> {
    let mut knob = Canvas::default();
    draw(&mut knob, &LANTERN_KNOB_JSON, -LANTERN_KNOB_LIFT, 15);
    knob.done()
}

/// The chain as an item shows it: three links of the column (rows 1 to 9), so the icon is large enough to read the
/// rings, a step lighter than in the world so it stands out on a dark slot.
pub fn item_voxels() -> Vec<Voxel> {
    let mut c = Canvas::default();
    draw(&mut c, &CHAIN_JSON, 0, 9);
    c.done()
        .into_iter()
        .filter(|v| v.y >= 1)
        .map(|mut v| {
            v.rgb = v.rgb.map(|k| k.saturating_add(0x16));
            v
        })
        .collect()
}

/// The placement that turns a piece drawn on column `C` 45 degrees about the cell's middle and centres it, lifted
/// `lift` voxels. The prop layer turns about (0.5, 0.5); the column's centre is half a voxel short of it in x and z,
/// so the offset is that half voxel, turned, taken back.
pub fn turned(lift: i32) -> Place {
    let turn = std::f32::consts::FRAC_PI_4;
    let half = (C as f32 + 0.5) / 16.0 - 0.5;
    let (s, c) = turn.sin_cos();
    Place {
        dx: -(half * c - half * s),
        dz: -(half * s + half * c),
        turn,
        scale: 1.0,
        dy: lift as f32 / 16.0,
    }
}

/// How the prop layer places a chain state: upright chains turned 45 degrees, lying ones moved half a voxel so they run
/// through the exact middle of the cell. `None` for any other block.
pub fn place_of(id: BlockId) -> Option<Place> {
    let half = 0.5 / 16.0;
    Some(match attach_of(id)? {
        Attach::Ceiling | Attach::Floor => turned(0),
        Attach::Wall(Dir::East | Dir::West) => Place {
            dy: half,
            dz: half,
            ..Place::IDENTITY
        },
        Attach::Wall(Dir::South | Dir::North) => Place {
            dx: half,
            dy: half,
            ..Place::IDENTITY
        },
    })
}

/// The turned pieces a placed block draws besides its own model, pushed to `out`: a standing lantern's knob, a hanging
/// lantern's chain, and, on a lying chain with a hanging lantern or chain under it, the hook that carries it.
pub fn more_props(
    block: BlockId,
    x: i32,
    y: i32,
    z: i32,
    near: &dyn Fn(i32, i32, i32) -> BlockId,
    out: &mut Vec<Prop>,
) {
    let piece = |k: usize, lift: i32| {
        let id = crate::ground::sprites().get(EXTRA[k], None, 1)?;
        Some(Prop {
            place: turned(lift),
            ..Prop::at(x, y, z, id)
        })
    };
    let found = match crate::models::attach_of(block) {
        Some(Attach::Floor) => piece(1, LANTERN_KNOB_LIFT),
        Some(Attach::Ceiling) => piece(2, LANTERN_CHAIN_LIFT),
        Some(Attach::Wall(_)) => None,
        None => match attach_of(block) {
            Some(Attach::Wall(_)) => {
                let below = near(0, -1, 0);
                let hangs = crate::models::attach_of(below) == Some(Attach::Ceiling)
                    || attach_of(below) == Some(Attach::Ceiling);
                if hangs {
                    piece(0, 0)
                } else {
                    None
                }
            }
            _ => None,
        },
    };
    out.extend(found);
}

/// How a chain state is held, if the block is one.
pub fn attach_of(id: BlockId) -> Option<Attach> {
    let name = crate::blocks::def(id)?.name;
    CHAIN
        .iter()
        .find(|(n, _, _)| *n == name)
        .map(|&(_, a, _)| a)
}

/// Whether a block is a chain state.
pub fn is_chain(id: BlockId) -> bool {
    attach_of(id).is_some()
}

/// The chain state that Shift + right-click with a chain (`held`) puts off the face of a chain (`clicked`) whose outward
/// normal is `normal`: the state that face asks for, held by the clicked chain whatever its own direction. Off the side
/// of an upright chain, or the side of a lying one, that is a lying chain running away from it, square to it (Nate,
/// 17 Dec 2026). `None` unless both are chains.
pub fn sideways(held: BlockId, clicked: BlockId, normal: [i32; 3]) -> Option<BlockId> {
    if !is_chain(held) || !is_chain(clicked) {
        return None;
    }
    let want = Attach::from_face(normal)?;
    let (name, _, _) = CHAIN.iter().find(|(_, a, _)| *a == want)?;
    crate::blocks::REGISTRY.id_of(name)
}

/// Whether a chain held as `held` runs the same way as one that a wall toward `d` would hold (both along x, or both
/// along z).
pub fn same_axis(held: Attach, d: Dir) -> bool {
    let along_x = |dir: Dir| matches!(dir, Dir::East | Dir::West);
    matches!(held, Attach::Wall(h) if along_x(h) == along_x(d))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_state_has_a_model_inside_the_grid() {
        for (_, _, sprite) in CHAIN {
            let v = voxels(sprite).expect("chain sprite");
            assert!(!v.is_empty());
            assert!(v.iter().all(|p| p.x < 16 && p.y < 16 && p.z < 16));
        }
    }

    #[test]
    fn the_states_are_blocks() {
        for (name, _, _) in CHAIN {
            assert!(crate::blocks::REGISTRY.id_of(name).is_some(), "{name}");
        }
    }

    #[test]
    fn an_upright_chain_fills_the_cell_so_a_stack_is_one_chain() {
        let b = crate::models::bounds_of_sprite("model_chain_hanging");
        assert_eq!((b[1], b[4]), (0.0, 1.0));
        // The column is three voxels across, on 6 to 8, in both x and z.
        assert_eq!((b[0], b[3], b[2], b[5]), (0.375, 0.5625, 0.375, 0.5625));
    }

    #[test]
    fn a_lying_chain_runs_through_the_middle_of_its_cell() {
        for (sprite, name) in [
            ("model_chain_wall_e", "chain_wall_e"),
            ("model_chain_wall_s", "chain_wall_s"),
        ] {
            let b = crate::models::bounds_of_sprite(sprite);
            let p = place_of(crate::blocks::REGISTRY.id_of(name).unwrap()).unwrap();
            // Rows 6 to 8, lifted half a voxel: centred on the cell's middle, across too.
            assert!(
                ((b[1] + b[4]) / 2.0 + p.dy - 0.5).abs() < 1e-6,
                "{sprite} {b:?}"
            );
            let across = if name.ends_with('e') {
                (b[2] + b[5]) / 2.0 + p.dz
            } else {
                (b[0] + b[3]) / 2.0 + p.dx
            };
            assert!((across - 0.5).abs() < 1e-6, "{sprite} {b:?}");
        }
        let b = crate::models::bounds_of_sprite("model_chain_wall_e");
        assert_eq!((b[0], b[3]), (0.0, 1.0));
    }

    #[test]
    fn the_turn_centres_the_column_on_the_cell() {
        let p = turned(0);
        let (lx, lz) = (7.5 / 16.0 - 0.5, 7.5 / 16.0 - 0.5);
        let (s, c) = p.turn.sin_cos();
        let x = 0.5 + lx * c - lz * s + p.dx;
        let z = 0.5 + lx * s + lz * c + p.dz;
        assert!((x - 0.5).abs() < 1e-6 && (z - 0.5).abs() < 1e-6, "{x} {z}");
    }

    #[test]
    fn links_alternate_planes_and_share_their_end_bars() {
        let v = voxels("model_chain_hanging").unwrap();
        let at = |x: u8, y: u8, z: u8| v.iter().any(|p| (p.x, p.y, p.z) == (x, y, z));
        // A link in the x-y plane (sides at x 6 and 8) and one in the z-y plane (sides at z 6 and 8).
        assert!(at(6, 7, 7) && at(8, 7, 7) && at(7, 4, 6) && at(7, 4, 8));
        // The bars where they meet, in the middle column.
        assert!(at(7, 6, 7) && at(7, 9, 7));
        // The z-y link runs over the border, so a stack of chains is one chain.
        assert!(at(7, 15, 6) && at(7, 0, 6));
    }

    #[test]
    fn the_extra_pieces_stand_on_their_sprites_floor() {
        for (name, v) in extra_sprites() {
            assert!(v.iter().any(|p| p.y == 0), "{name}");
            assert!(v.iter().all(|p| p.y < 16), "{name}");
        }
    }

    #[test]
    fn shift_clicking_a_chain_side_runs_a_new_chain_square_off_it() {
        let id = |n| crate::blocks::REGISTRY.id_of(n).unwrap();
        let chain = id("chain");
        // The east side of an upright chain: a chain lying east-west, held by the chain to its west.
        let s = sideways(chain, id("chain"), [1, 0, 0]).unwrap();
        assert_eq!(attach_of(s), Some(Attach::Wall(Dir::West)));
        // The south side of a chain lying east-west: one lying north-south.
        let s = sideways(chain, id("chain_wall_w"), [0, 0, 1]).unwrap();
        assert!(matches!(
            attach_of(s),
            Some(Attach::Wall(Dir::North | Dir::South))
        ));
        // The top of a lying chain: an upright one standing on it.
        assert_eq!(
            attach_of(sideways(chain, id("chain_wall_e"), [0, 1, 0]).unwrap()),
            Some(Attach::Floor)
        );
        // Only chain on chain.
        assert!(sideways(chain, id("stone"), [1, 0, 0]).is_none());
        assert!(sideways(id("stone"), chain, [1, 0, 0]).is_none());
    }

    #[test]
    fn a_chain_holds_a_hanging_lantern_and_the_next_chain() {
        use crate::models::supports;
        let id = |n| crate::blocks::REGISTRY.id_of(n).unwrap();
        for n in ["chain", "chain_floor", "chain_wall_e", "chain_wall_n"] {
            assert!(supports(id(n), Attach::Ceiling), "{n}");
        }
        assert!(supports(id("chain"), Attach::Floor));
        assert!(!supports(id("chain_wall_e"), Attach::Floor));
        assert!(supports(id("chain_wall_e"), Attach::Wall(Dir::West)));
        assert!(!supports(id("chain_wall_e"), Attach::Wall(Dir::South)));
    }
}
