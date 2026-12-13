//! Doors of every wood: the table, the art and the props. The rules (shapes, swing, double doors, walking out of a
//! closing door) are `terrane_core::door`; this file says which block ids are which door and draws them.
//!
//! A door is two cells tall. Each cell holds the same block (one of eight shapes of one wood); the cell whose lower
//! neighbour is a door is the top half. The bottom half is the solid half, the top half has the window. Every wood has
//! its own design, drawn in code on a 16 by 32 face, with 4 voxel thick edges (hinge, handle, top and bottom).
use crate::blocks::{self, DOORS};
use crate::models::GRID;
use std::sync::OnceLock;
use terrane_core::block::{BlockId, AIR};
use terrane_core::door::Door;
use terrane_core::fine::{Prop, Voxel};
use terrane_core::model::{Attach, StateDef};

type Rgb = [u8; 3];
const G: i32 = GRID as i32;
const THICK: i32 = 4;

/// The block id of shape `shape` of wood `wood`.
pub fn door_id(wood: usize, shape: usize) -> BlockId {
    ids()[wood * 8 + shape]
}

fn ids() -> &'static Vec<BlockId> {
    static IDS: OnceLock<Vec<BlockId>> = OnceLock::new();
    IDS.get_or_init(|| {
        DOORS
            .iter()
            .flat_map(|(_, names)| names.iter())
            .map(|n| blocks::REGISTRY.id_of(n).expect("door block"))
            .collect()
    })
}

/// Which door a block is: its wood and its shape.
pub fn door_of(id: BlockId) -> Option<(usize, Door)> {
    let i = ids().iter().position(|&d| d == id)?;
    Some((i / 8, Door::from_index(i % 8)?))
}

pub fn is_door(id: BlockId) -> bool {
    door_of(id).is_some()
}

/// The item a door drops and places: shape 0 of its wood.
pub fn base_of(wood: usize) -> BlockId {
    door_id(wood, 0)
}

/// Whether the cell below holds a door of the same wood (so this cell is the top half).
pub fn is_top(wood: usize, below: BlockId) -> bool {
    door_of(below).is_some_and(|(w, _)| w == wood)
}

// ---- art ----------------------------------------------------------------------------------------------------------

fn hx(s: &str) -> Rgb {
    let n = |i| u8::from_str_radix(&s[i..i + 2], 16).unwrap();
    [n(1), n(3), n(5)]
}

#[derive(Clone, Copy)]
enum Style {
    Panes,
    Arch,
    Straps,
    Slats,
    Diamond,
    Round,
    Louver,
    Panels,
    Blossom,
}

/// Per wood: base, light, dark, glass glint, style. In `DOORS` order.
const LOOKS: [(&str, &str, &str, &str, Style); 9] = [
    ("#b8894e", "#cfa468", "#8a6234", "#7fa9c4", Style::Panes),
    ("#d9cfae", "#ece4c8", "#a89f80", "#9fb7d6", Style::Arch),
    ("#4b3426", "#614633", "#2d1f17", "#a58cc8", Style::Panels),
    ("#6e4c2e", "#86603b", "#4a3120", "#6f88b0", Style::Straps),
    ("#b5593a", "#cd7248", "#82402b", "#c9833f", Style::Slats),
    ("#c9733f", "#de8b52", "#954f2b", "#d9a45a", Style::Diamond),
    ("#7d8a52", "#97a468", "#58633a", "#8fb7a0", Style::Round),
    ("#d6b577", "#e8cc90", "#a8895a", "#6fb8b4", Style::Louver),
    ("#eaa898", "#f6c4b4", "#b0706c", "#c79ac8", Style::Blossom),
];
/// A wood's base, light and dark colours, shared by the trapdoors of the same wood.
pub(crate) fn palette(wood: usize) -> (Rgb, Rgb, Rgb) {
    let (b, l, d, _, _) = LOOKS[wood];
    (hx(b), hx(l), hx(d))
}
const IRON: Rgb = [58, 63, 85];
const BRASS: Rgb = [232, 176, 74];

/// A 16 by 32 face: `face[y][x]`, y from the top, x from the hinge. `None` is see-through.
type Face = [[Option<Rgb>; 16]; 32];

fn face(wood: usize) -> Face {
    let (b, l, d, glass, style) = LOOKS[wood];
    let (base, light, dark, glass) = (hx(b), hx(l), hx(d), hx(glass));
    let mut f: Face = [[Some(base); 16]; 32];
    let rect = |f: &mut Face, x0: usize, y0: usize, x1: usize, y1: usize, c: Option<Rgb>| {
        for y in y0..=y1 {
            for x in x0..=x1 {
                f[y][x] = c;
            }
        }
    };
    for x in 0..16 {
        f[0][x] = Some(dark);
        f[15][x] = Some(dark);
        f[16][x] = Some(dark);
        f[31][x] = Some(dark);
    }
    for y in 0..32 {
        f[y][0] = Some(dark);
        f[y][15] = Some(dark);
    }
    for y in [1, 17] {
        rect(&mut f, 1, y, 14, y, Some(light));
    }
    // The window, cut clean through.
    let win = |f: &mut Face, x0: usize, y0: usize, x1: usize, y1: usize| {
        for y in y0..=y1 {
            for x in x0..=x1 {
                f[y][x] = None;
            }
        }
    };
    let _ = glass;
    match style {
        Style::Panes => {
            // One pixel wider all round (Nate, 9 Dec): five-pixel panes round a two-pixel cross.
            win(&mut f, 2, 2, 13, 13);
            rect(&mut f, 7, 2, 8, 13, Some(dark));
            rect(&mut f, 2, 7, 13, 8, Some(dark));
        }
        Style::Arch => {
            win(&mut f, 4, 5, 11, 13);
            win(&mut f, 5, 4, 10, 4);
            win(&mut f, 6, 3, 9, 3);
            rect(&mut f, 7, 5, 8, 13, Some(light));
        }
        Style::Straps => {
            win(&mut f, 5, 4, 10, 11);
            for y in [5, 12, 21, 27] {
                rect(&mut f, 1, y, 14, y, Some(IRON));
            }
            for x in [4, 8, 12] {
                rect(&mut f, x, 18, x, 30, Some(dark));
            }
        }
        Style::Slats => {
            // Three slits, each a pixel wider than the old two-pixel ones (Nate, 9 Dec).
            for x in [3, 7, 11] {
                win(&mut f, x, 3, x + 2, 13);
            }
        }
        Style::Diamond => {
            for i in 1..5 {
                win(&mut f, 8 - i, 3 + i, 7 + i, 3 + i);
                win(&mut f, 8 - i, 14 - i, 7 + i, 14 - i);
            }
        }
        Style::Round => {
            win(&mut f, 5, 4, 10, 12);
            win(&mut f, 4, 5, 11, 11);
            rect(&mut f, 7, 4, 8, 12, Some(dark));
        }
        Style::Louver => {
            for y in [3, 6, 9, 12] {
                win(&mut f, 3, y, 12, y);
                rect(&mut f, 3, y + 1, 12, y + 1, Some(dark));
            }
        }
        Style::Blossom => {
            // A five-petal flower cut through the upper half: four petals round a centre, the fifth on top.
            win(&mut f, 6, 3, 9, 5);
            win(&mut f, 3, 6, 6, 9);
            win(&mut f, 9, 6, 12, 9);
            win(&mut f, 4, 10, 7, 12);
            win(&mut f, 8, 10, 11, 12);
            rect(&mut f, 7, 7, 8, 8, Some(light));
        }
        Style::Panels => {
            rect(&mut f, 3, 3, 12, 13, Some(dark));
            win(&mut f, 4, 4, 6, 12);
            win(&mut f, 9, 4, 11, 12);
        }
    }
    // The lower half: raised panels or planks.
    match style {
        Style::Panels | Style::Panes | Style::Arch | Style::Blossom => {
            rect(&mut f, 3, 19, 12, 29, Some(light));
            rect(&mut f, 4, 20, 11, 28, Some(base));
        }
        Style::Diamond => {
            rect(&mut f, 3, 19, 12, 29, Some(dark));
            rect(&mut f, 4, 20, 11, 28, Some(base));
            rect(&mut f, 7, 20, 8, 28, Some(light));
        }
        Style::Straps => {}
        _ => {
            for x in [4, 8, 12] {
                rect(&mut f, x, 18, x, 30, Some(dark));
            }
        }
    }
    for y in [3, 13, 19, 29] {
        rect(&mut f, 0, y, 0, y + 1, Some(IRON));
    }
    let handle = if matches!(style, Style::Panels | Style::Diamond) {
        BRASS
    } else {
        IRON
    };
    rect(&mut f, 13, 22, 14, 23, Some(handle));
    f
}

/// The edge of the door at depth `t` (0 to 3) and height `v` (0 at the top of the whole door), on the hinge side
/// (`hinge`) or the handle side.
fn edge_px(wood: usize, hinge: bool, t: i32, v: usize) -> Rgb {
    let (b, l, d, _, style) = LOOKS[wood];
    let (base, light, dark) = (hx(b), hx(l), hx(d));
    if v == 0 || v == 16 || v == 31 || v == 15 {
        return dark;
    }
    if hinge && [3, 4, 13, 14, 19, 20, 29, 30].contains(&v) {
        return IRON;
    }
    if !hinge && (22..=23).contains(&v) {
        return if matches!(style, Style::Panels | Style::Diamond) {
            BRASS
        } else {
            IRON
        };
    }
    match t {
        0 => light,
        3 => dark,
        _ => base,
    }
}

/// The wood grain on the top and bottom end of the door, at depth `t` and along the door `u`.
fn end_px(wood: usize, t: i32, u: i32) -> Rgb {
    let (b, l, d, _, _) = LOOKS[wood];
    if t == 1 || t == 2 {
        return if u % 4 == 0 { hx(d) } else { hx(b) };
    }
    hx(l)
}

/// The voxels of one half (`top`) of door shape `door` of `wood`, on the 16 grid.
fn half_voxels(wood: usize, door: Door, top: bool) -> Vec<Voxel> {
    use terrane_core::model::Dir;
    let f = face(wood);
    let [ex, ez] = door.edge.step();
    let [tx, tz] = door.toward.step();
    let mut out = Vec::new();
    for yy in 0..G {
        // `v` is the row in the whole door's 32 rows; the top half is rows 0..16.
        let v = if top { yy } else { 16 + yy };
        let y = G - 1 - yy;
        for u in 0..G {
            for t in 0..THICK {
                // `t` counts in from the edge's outside: 0 is the cell's own edge.
                let (x, z) = {
                    let a = if tx + tz > 0 { u } else { G - 1 - u }; // along the slab
                    let d = if ex + ez < 0 { t } else { G - 1 - t }; // across it
                    if ex != 0 {
                        (d, a)
                    } else {
                        (a, d)
                    }
                };
                let c = if u == 0 {
                    Some(edge_px(wood, true, t, v as usize))
                } else if u == G - 1 {
                    Some(edge_px(wood, false, t, v as usize))
                } else if yy == 0 && top {
                    Some(end_px(wood, t, u))
                } else if yy == G - 1 && !top {
                    Some(end_px(wood, t, u))
                } else if t == 0 || t == THICK - 1 {
                    f[v as usize][u as usize]
                } else if f[v as usize][u as usize].is_some() {
                    // The inside of the thickness: the wood's body, so an edge on a window shows wood.
                    f[v as usize][u as usize]
                } else {
                    None
                };
                if let Some(rgb) = c {
                    out.push(Voxel {
                        x: x as u8,
                        y: y as u8,
                        z: z as u8,
                        rgb,
                    });
                }
            }
        }
    }
    let _ = Dir::East;
    out
}

fn sprite_name(wood: usize, shape: usize, top: bool) -> &'static str {
    static NAMES: OnceLock<Vec<&'static str>> = OnceLock::new();
    NAMES.get_or_init(|| {
        let mut v = Vec::new();
        for w in 0..DOORS.len() {
            for s in 0..8 {
                for half in ["bottom", "top"] {
                    v.push(&*Box::leak(
                        format!("model_{}_{half}", DOORS[w].1[s]).into_boxed_str(),
                    ));
                }
            }
        }
        v
    })[(wood * 8 + shape) * 2 + top as usize]
}

/// Every door sprite (8 woods, 8 shapes, 2 halves), for the sprite table.
pub fn sprites() -> Vec<(&'static str, Vec<Voxel>)> {
    let mut out = Vec::new();
    for w in 0..DOORS.len() {
        for s in 0..8 {
            for top in [false, true] {
                out.push((
                    sprite_name(w, s, top),
                    half_voxels(w, Door::from_index(s).unwrap(), top),
                ));
            }
        }
    }
    out
}

/// The prop of a placed door cell. `below` is the block in the cell under it.
pub fn prop(block: BlockId, x: i32, y: i32, z: i32, below: BlockId) -> Option<Prop> {
    let (wood, door) = door_of(block)?;
    let top = is_top(wood, below);
    let id = crate::ground::sprites().get(sprite_name(wood, door.index(), top), None, 1)?;
    Some(Prop::at(x, y, z, id))
}

/// The model groups of the doors, for `model::register`: each shape is its own group whose base is its wood's door.
pub fn groups() -> Vec<Vec<StateDef>> {
    let mut out = Vec::new();
    for w in 0..DOORS.len() {
        for s in 0..8 {
            let bounds = Door::from_index(s).unwrap().bounds();
            out.push(vec![StateDef {
                id: door_id(w, s),
                attach: Attach::Floor,
                bounds,
                collide: Some(bounds),
                free: true,
                prop: true,
                joins: false,
                base_override: Some(base_of(w)),
            }]);
            terrane_core::block::mark_soft_collider(door_id(w, s));
        }
    }
    out
}

/// The door as an item shows it: both halves stacked, on a 32 grid so the whole door fits one cell, turned to show its face.
pub fn item_voxels(wood: usize) -> Vec<Voxel> {
    use terrane_core::model::Dir;
    let d = Door::new(Dir::West, Dir::North).unwrap();
    let mut out = Vec::new();
    for (top, lift) in [(false, 0), (true, 16)] {
        for v in half_voxels(wood, d, top) {
            out.push(Voxel {
                x: v.x + 8,
                y: v.y + lift,
                z: v.z + 8,
                rgb: v.rgb,
            });
        }
    }
    out
}

/// The swing of the door whose bottom half is at `cell` and which is `block` now: the whole door as it is, turning
/// about its hinge corner to where a toggle puts it. `None` when `block` is no door.
pub fn swing(cell: [i32; 3], block: BlockId) -> Option<terrane_core::swing::Swing> {
    use std::collections::HashSet;
    use terrane_core::swing::{Swing, SwingBox};
    let (wood, door) = door_of(block)?;
    let [ex, ez] = door.edge.step();
    let [hx, hz] = door.toward.opposite().step();
    // The hinge is the corner where the door's edge meets the end opposite its handle.
    // It is the middle of the slab's thickness at that corner, so the slab turns onto the new edge exactly.
    let half = terrane_core::door::THICK / 2.0;
    let corner = |v: i32| if v > 0 { 1.0 - half } else { half };
    let pivot = [corner(ex + hx), corner(ez + hz)];
    // The handle end of the slab swings round to the cell's middle: a quarter turn about +y takes (x, z) to (z, -x), and
    // the right one takes the way to the handle onto the way back from the old edge.
    let [tx, tz] = door.toward.step();
    let angle = if (tz, -tx) == (-ex, -ez) {
        std::f32::consts::FRAC_PI_2
    } else {
        -std::f32::consts::FRAC_PI_2
    };
    let mut voxels = Vec::new();
    for (top, lift) in [(false, 0u8), (true, 16u8)] {
        for v in half_voxels(wood, door, top) {
            voxels.push(Voxel { y: v.y + lift, ..v });
        }
    }
    let at: HashSet<[i32; 3]> = voxels
        .iter()
        .map(|v| [v.x as i32, v.y as i32, v.z as i32])
        .collect();
    let u = 1.0 / G as f32;
    let boxes = voxels
        .iter()
        .map(|v| {
            let p = [v.x as i32, v.y as i32, v.z as i32];
            // Faces against another voxel of the door are never seen.
            let mut faces = 0u8;
            for (f, n) in [
                [1, 0, 0],
                [-1, 0, 0],
                [0, 1, 0],
                [0, -1, 0],
                [0, 0, 1],
                [0, 0, -1],
            ]
            .iter()
            .enumerate()
            {
                if !at.contains(&[p[0] + n[0], p[1] + n[1], p[2] + n[2]]) {
                    faces |= 1 << f;
                }
            }
            let min = [p[0] as f32 * u, p[1] as f32 * u, p[2] as f32 * u];
            SwingBox {
                min,
                max: [min[0] + u, min[1] + u, min[2] + u],
                rgb: v.rgb,
                faces,
            }
        })
        .collect();
    Some(Swing {
        cell,
        pivot,
        angle,
        boxes,
    })
}

/// The cell of the other half of the door at `cell`, given `block_at` for the world.
pub fn other_half(cell: [i32; 3], block_at: &dyn Fn([i32; 3]) -> BlockId) -> Option<[i32; 3]> {
    let (wood, door) = door_of(block_at(cell))?;
    let same = |p: [i32; 3]| door_of(block_at(p)).is_some_and(|(w, d)| w == wood && d == door);
    let (up, down) = (
        [cell[0], cell[1] + 1, cell[2]],
        [cell[0], cell[1] - 1, cell[2]],
    );
    if same(down) {
        Some(down)
    } else if same(up) {
        Some(up)
    } else {
        None
    }
}

/// The cells a toggle at `cell` turns: both halves of this door and of its double-door partner, each with its new
/// block. Empty when `cell` is no door. `block_at` reads the world.
pub fn toggle(cell: [i32; 3], block_at: &dyn Fn([i32; 3]) -> BlockId) -> Vec<([i32; 3], BlockId)> {
    let Some((wood, door)) = door_of(block_at(cell)) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let flip = |at: [i32; 3], w: usize, d: Door, out: &mut Vec<([i32; 3], BlockId)>| {
        out.push((at, door_id(w, d.toggled().index())));
        if let Some(o) = other_half(at, block_at) {
            out.push((o, door_id(w, d.toggled().index())));
        }
    };
    flip(cell, wood, door, &mut out);
    for ([dx, dz], mate) in door.partners() {
        // The partner's bottom half sits level with this cell's bottom half, whichever half was aimed.
        let at = [cell[0] + dx, cell[1], cell[2] + dz];
        if door_of(block_at(at)).is_some_and(|(w, d)| w == wood && d == mate) {
            flip(at, wood, mate, &mut out);
            break;
        }
    }
    let _ = AIR;
    out
}

/// What a door needs to be placed at `cell` (its bottom half): both cells free and a solid block under the bottom.
pub fn can_place(cell: [i32; 3], block_at: &dyn Fn([i32; 3]) -> BlockId) -> bool {
    let free = |p: [i32; 3]| {
        let b = block_at(p);
        b == AIR
            || blocks::def(b)
                .is_some_and(|d| !d.solid && !is_door(b) && d.hardness.is_some_and(|h| h <= 0.0))
    };
    let below = block_at([cell[0], cell[1] - 1, cell[2]]);
    free(cell)
        && free([cell[0], cell[1] + 1, cell[2]])
        && !is_door(below)
        && crate::models::supports(below, Attach::Floor)
}

/// The door lab: a floating stone platform at `LAB_BASE` with a row of all eight woods, a double door, an open door and
/// a doorway in a wall, for captures and the swing script (`TERRANE_DOOR_LAB`).
pub const LAB_BASE: [i32; 3] = [1024, 180, 1100];

pub fn lab_cells() -> Vec<([i32; 3], BlockId)> {
    use terrane_core::model::Dir;
    let [bx, by, bz] = LAB_BASE;
    let at = |x: i32, y: i32, z: i32| [bx + x, by + y, bz + z];
    let stone = blocks::REGISTRY.id_of("stone").expect("stone");
    let mut out = Vec::new();
    for x in -12..=12 {
        for z in -8..=22 {
            out.push((at(x, 0, z), stone));
        }
    }
    let door = |wood: usize, edge: Dir, toward: Dir| {
        door_id(wood, Door::new(edge, toward).unwrap().index())
    };
    // The eight woods in a row, facing south, each hung from the east.
    for w in 0..crate::blocks::DOORS.len() {
        let id = door(w, Dir::North, Dir::East);
        let x = w as i32 * 2 - 8;
        out.push((at(x, 1, -4), id));
        out.push((at(x, 2, -4), id));
    }
    // A double door in a stone wall at x 7, 8: two oak leaves that meet in the middle.
    for x in 5..=10 {
        for y in 1..=3 {
            if !((x == 7 || x == 8) && y <= 2) {
                out.push((at(x, y, 2), stone));
            }
        }
    }
    for (x, toward) in [(7, Dir::East), (8, Dir::West)] {
        let id = door(0, Dir::North, toward);
        out.push((at(x, 1, 2), id));
        out.push((at(x, 2, 2), id));
    }
    // A door standing open (swung to the west edge) and one in a single doorway.
    let open = Door::new(Dir::North, Dir::East).unwrap().toggled();
    for y in 1..=2 {
        out.push((at(-6, y, 2), door_id(3, open.index())));
    }
    // The trapdoors: a row shut on the floor (z 6), the same woods standing open (z 8), and a pair hung from a stone
    // roof (z 10, one shut, one open).
    use crate::trapdoors::{trapdoor_id, Trap};
    for w in 0..8 {
        let x = w as i32 * 2 - 8;
        for (z, open, top) in [(6, false, false), (8, true, false)] {
            let t = Trap {
                open,
                top,
                side: Dir::North,
            };
            out.push((at(x, 1, z), trapdoor_id(w, t.index())));
        }
    }
    // The signs: a row of standing signs (z 13), facing south, and wall signs on the stone wall's south face.
    use crate::signs::{sign_id, Sign};
    for w in 0..crate::blocks::SIGNS.len() {
        let st = Sign {
            wall: false,
            side: Dir::South,
        };
        out.push((at(w as i32 * 2 - 8, 1, 13), sign_id(w, st.index())));
    }
    for (i, x) in (5..=10).enumerate() {
        let st = Sign {
            wall: true,
            side: Dir::North,
        };
        out.push((at(x, 3, 3), sign_id(i, st.index())));
    }
    // The banners: eight colours standing (z 17) and eight on a stone wall (z 21), all facing north.
    use crate::banners::{banner_id, cells, Banner};
    for x in -10..=10 {
        for y in 1..=4 {
            out.push((at(x, y, 21), stone));
        }
    }
    for i in 0..8 {
        let x = i as i32 * 2 - 8;
        let stand = Banner {
            wall: false,
            side: Dir::North,
        };
        for c in cells(at(x, 1, 17), stand) {
            out.push((c, banner_id(i * 2 + 1, stand.index())));
        }
        let wall = Banner {
            wall: true,
            side: Dir::South,
        };
        for c in cells(at(x, 3, 20), wall) {
            out.push((c, banner_id(i * 2, wall.index())));
        }
    }
    for (x, open) in [(-8, false), (-6, true)] {
        out.push((at(x, 3, 10), stone));
        out.push((at(x, 3, 11), stone));
        let t = Trap {
            open,
            top: true,
            side: Dir::North,
        };
        out.push((at(x, 2, 10), trapdoor_id(5, t.index())));
        let t = Trap {
            open,
            top: true,
            side: Dir::East,
        };
        out.push((at(x, 2, 11), trapdoor_id(0, t.index())));
    }
    out
}

/// The lab banners' paintings (by lower cell), so a capture shows glyphs on the cloth: one glyph per banner, inks
/// cycling through the palette.
pub fn lab_banner_designs() -> Vec<([i32; 3], crate::banner_designs::Design)> {
    use crate::banners::Banner;
    use terrane_core::model::Dir;
    let [bx, by, bz] = LAB_BASE;
    let codes = [
        "E05A", "E050", "E000", "E053", "E054", "E051", "E052", "E055",
    ];
    let mut out = Vec::new();
    for i in 0..8 {
        let x = bx + i as i32 * 2 - 8;
        let stand = Banner {
            wall: false,
            side: Dir::North,
        }
        .index();
        let wall = Banner {
            wall: true,
            side: Dir::South,
        }
        .index();
        for (cell, state, ink, code) in [
            ([x, by + 1, bz + 17], stand, 16 + i % 2, codes[i]),
            ([x, by + 2, bz + 20], wall, (i * 5 + 3) % 16, codes[7 - i]),
        ] {
            out.push((
                cell,
                crate::banner_designs::Design {
                    glyph: crate::banner_designs::known_glyph(code).unwrap_or("E000"),
                    ink,
                    state,
                },
            ));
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
        look("door_lab_row", [-1.0, 3.0, 2.0], [-1.0, 2.0, -4.0]),
        look("door_lab_double", [7.5, 2.8, 8.0], [7.5, 2.0, 2.0]),
        look("door_lab_open", [-6.0, 2.8, 8.0], [-6.0, 2.0, 2.0]),
        look("door_lab_trapdoors", [-1.0, 8.0, 11.0], [-1.0, 1.0, 6.5]),
        look("door_lab_signs", [-1.0, 3.0, 20.0], [-1.0, 1.5, 13.0]),
        look("door_lab_banners", [-1.0, 3.5, 9.0], [-1.0, 2.5, 19.0]),
        look(
            "door_lab_banners_close",
            [-4.0, 2.6, 15.0],
            [-4.0, 2.2, 20.0],
        ),
        look("door_lab_wall_signs", [7.5, 3.0, 9.0], [7.5, 3.0, 3.0]),
        look(
            "door_lab_trapdoor_roof",
            [-7.0, 1.2, 14.0],
            [-7.0, 2.4, 10.0],
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_door_is_a_block_with_a_sprite() {
        let sprites = sprites();
        assert_eq!(sprites.len(), DOORS.len() * 16);
        for (_, v) in &sprites {
            assert!(!v.is_empty());
        }
        for w in 0..DOORS.len() {
            for s in 0..8 {
                let (ww, d) = door_of(door_id(w, s)).unwrap();
                assert_eq!((ww, d.index()), (w, s));
            }
        }
    }

    #[test]
    fn the_eight_woods_are_drawn_differently() {
        let a: Vec<_> = (0..8)
            .map(|w| format!("{:?}", face(w).iter().flatten().collect::<Vec<_>>()))
            .collect();
        let mut b = a.clone();
        b.sort();
        b.dedup();
        assert_eq!(b.len(), 8);
    }

    #[test]
    fn a_toggle_turns_both_halves_and_the_partner() {
        let (a, b) = (
            Door::new(
                terrane_core::model::Dir::North,
                terrane_core::model::Dir::East,
            )
            .unwrap(),
            Door::new(
                terrane_core::model::Dir::North,
                terrane_core::model::Dir::West,
            )
            .unwrap(),
        );
        let world = |p: [i32; 3]| match p {
            [0, 5, 0] | [0, 6, 0] => door_id(0, a.index()),
            [1, 5, 0] | [1, 6, 0] => door_id(0, b.index()),
            _ => AIR,
        };
        let t = toggle([0, 6, 0], &world);
        assert_eq!(t.len(), 4);
        assert!(t.contains(&([0, 5, 0], door_id(0, a.toggled().index()))));
        assert!(t.contains(&([1, 6, 0], door_id(0, b.toggled().index()))));
    }

    #[test]
    fn a_swing_turns_the_old_slab_onto_the_new_one() {
        for s in 0..8 {
            let d = Door::from_index(s).unwrap();
            let sw = swing([0, 5, 0], door_id(0, s)).unwrap();
            let [x0, _, z0, x1, _, z1] = d.bounds();
            let n = d.toggled().bounds();
            let (cx, cz) = ((x0 + x1) / 2.0 - sw.pivot[0], (z0 + z1) / 2.0 - sw.pivot[1]);
            let (c, sn) = (sw.angle.cos(), sw.angle.sin());
            // glam's rotation about +y: x' = x cos + z sin, z' = -x sin + z cos.
            let (rx, rz) = (
                cx * c + cz * sn + sw.pivot[0],
                -cx * sn + cz * c + sw.pivot[1],
            );
            assert!(
                (rx - (n[0] + n[3]) / 2.0).abs() < 1e-4,
                "shape {s}: x {rx} want {} edge {:?} toward {:?} pivot {:?} ang {}",
                (n[0] + n[3]) / 2.0,
                d.edge,
                d.toward,
                sw.pivot,
                sw.angle
            );
            assert!((rz - (n[2] + n[5]) / 2.0).abs() < 1e-4, "shape {s}: z {rz}");
        }
    }
}
