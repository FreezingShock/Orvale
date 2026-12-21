//! The wild flowers: sixteen species, each in three models picked per cell (21 Dec 2026).
//!
//! Decisions (Nate, 21 Dec: "overhaul all flower models ... good techniques, smart modelling", with references of
//! thin-stemmed flowers whose heads have a clear shape):
//! - Each flower is one flat drawing on a 15 grid (about one block-art pixel to a cell), stood up twice as two
//!   crossed cards (`cards`). Only the two broad faces of a card are meshed, both on the middle plane, so a detailed
//!   flower costs less than the old solid ten-grid model. The odd grid puts the stem in the exact middle of the block,
//!   so a potted flower stands in the middle of its pot.
//! - Few colours in long runs, so the greedy mesher merges them.
//! - Three models a species (`FAMILIES`, looked up through `grass_models::variant`): other heights, and one mirrored,
//!   so a patch does not repeat. Model 0 is the icon and keeps the plain name.
use crate::grass_models::Family;
use crate::sprites::{Rgb, DUSK};
use terrane_core::fine::{coarse, mesh_greedy_box, Vert, Voxel};

/// Cells per block edge.
pub const GRID: u8 = 15;
const N: i32 = GRID as i32;
/// The middle column.
const M: i32 = 7;

const STEM: Rgb = [0x5A, 0x8C, 0x38];
const LEAF: Rgb = [0x4F, 0x83, 0x34];
const LEAF_L: Rgb = [0x84, 0xAE, 0x48];
const WHITE: Rgb = [0xF6, 0xF0, 0xDE];
const SHADE_W: Rgb = [0xC6, 0xC4, 0xDA];
const GOLD: Rgb = [0xF4, 0xC0, 0x3C];
const GOLD_L: Rgb = [0xFC, 0xDD, 0x6A];
const AMBER: Rgb = [0xD9, 0x86, 0x2A];
const ORANGE: Rgb = [0xEC, 0x7E, 0x28];
const ORANGE_D: Rgb = [0xB8, 0x52, 0x2A];
const RED: Rgb = [0xD6, 0x3A, 0x30];
const RED_L: Rgb = [0xEE, 0x66, 0x44];
const RED_D: Rgb = [0x96, 0x24, 0x34];
const ROSE: Rgb = [0xC2, 0x3E, 0x62];
const ROSE_L: Rgb = [0xE4, 0x72, 0x8C];
const ROSE_D: Rgb = [0x84, 0x22, 0x46];
const PINK: Rgb = [0xEC, 0x9A, 0xB6];
const PINK_L: Rgb = [0xF8, 0xC6, 0xD6];
const PINK_D: Rgb = [0xC0, 0x66, 0x92];
const VIOLET: Rgb = [0x80, 0x62, 0xC2];
const VIOLET_D: Rgb = [0x5C, 0x44, 0x96];
const LILAC: Rgb = [0xB4, 0x9C, 0xE4];
const BLUE: Rgb = [0x4E, 0x72, 0xD8];
const BLUE_L: Rgb = [0x84, 0xA6, 0xF0];
const BELL: Rgb = [0x66, 0x96, 0xE0];
const BELL_D: Rgb = [0x48, 0x6C, 0xBC];
const BELL_L: Rgb = [0xAC, 0xD0, 0xF6];
const CREAM: Rgb = [0xEC, 0xDC, 0xA6];
const SEED: Rgb = [0x5A, 0x3A, 0x30];

/// The species, each drawn by `draw`. The order is the sprite table's order for the extra models.
pub const SPECIES: [&str; 16] = [
    "daisy_white",
    "daisy_pink",
    "marigold",
    "aster",
    "poppy_red",
    "poppy_orange",
    "heather",
    "sunflower",
    "cornflower",
    "lavender",
    "buttercup",
    "foxglove",
    "rose",
    "clover",
    "yarrow",
    "bluebell",
];

macro_rules! family {
    ($n:literal) => {
        Family {
            name: $n,
            variants: &[($n, 1), (concat!($n, "_2"), 1), (concat!($n, "_3"), 1)],
        }
    };
}

/// Each species' three models, equally weighted: the blockstate of the flower (`grass_models::variant`).
pub const FAMILIES: &[Family] = &[
    family!("daisy_white"),
    family!("daisy_pink"),
    family!("marigold"),
    family!("aster"),
    family!("poppy_red"),
    family!("poppy_orange"),
    family!("heather"),
    family!("sunflower"),
    family!("cornflower"),
    family!("lavender"),
    family!("buttercup"),
    family!("foxglove"),
    family!("rose"),
    family!("clover"),
    family!("yarrow"),
    family!("bluebell"),
];

/// One flat drawing: `px[y][x]`, y up.
struct Art {
    px: [[Option<Rgb>; N as usize]; N as usize],
    /// The heads and buds off the middle column: each gets a card of its own across the drawing (`cross`).
    crosses: Vec<Cross>,
}

/// A piece of the drawing that is stood up a second time, at right angles, through its own column `x`.
struct Cross {
    x: i32,
    cells: Vec<(i32, i32, Rgb)>,
}

impl Art {
    /// Cells outside the card are dropped.
    fn put(&mut self, x: i32, y: i32, col: Rgb) {
        if (0..N).contains(&x) && (0..N).contains(&y) {
            self.px[y as usize][x as usize] = Some(col);
        }
    }

    /// A stamp of pixel art centred on `x`, its first row at height `top`. `.` is empty.
    fn stamp(&mut self, x: i32, top: i32, mask: &[&str], pal: &[(char, Rgb)]) {
        for (r, row) in mask.iter().enumerate() {
            let wide = row.len() as i32;
            for (i, ch) in row.chars().enumerate() {
                if let Some(&(_, col)) = pal.iter().find(|p| p.0 == ch) {
                    self.put(x - wide / 2 + i as i32, top - r as i32, col);
                }
            }
        }
    }

    /// A one-cell stem from height `from` to `to`, in column `x`.
    fn stem(&mut self, x: i32, from: i32, to: i32) {
        for y in from..=to {
            self.put(x, y, STEM);
        }
    }

    /// A side stem: it leaves the main stem at height `from`, runs out to column `x` and climbs to `to`.
    fn branch(&mut self, from: i32, x: i32, to: i32) {
        let step = (x - M).signum();
        let mut at = M;
        while at != x {
            at += step;
            self.put(at, from, STEM);
        }
        self.stem(x, from, to);
    }

    /// A leaf of two short flat runs leaving the stem at height `y` toward `dir` (-1 or 1), its tip raised.
    fn leaf(&mut self, y: i32, dir: i32, len: i32) {
        for i in 1..=len {
            let up = (i > len / 2) as i32;
            self.put(M + dir * i, y + up, if i == len { LEAF_L } else { LEAF });
        }
    }

    /// Gives the head or bud drawn round column `x` (and `x - 1`, `x + 1`), rows `from` to `to`, depth from the
    /// side: without this it is a single card there and thins to a line seen edge-on.
    fn cross(&mut self, x: i32, from: i32, to: i32) {
        let mut cells = Vec::new();
        for y in from.max(0)..=to.min(N - 1) {
            // Stems and leaves stay flat: only the bloom needs the depth, and green cells cost vertices.
            let row: Vec<(i32, Rgb)> = ((x - 1).max(0)..=(x + 1).min(N - 1))
                .filter_map(|i| self.px[y as usize][i as usize].map(|col| (i, col)))
                .filter(|(_, col)| ![STEM, LEAF, LEAF_L].contains(col))
                .collect();
            // Each row of the extra card is one solid run in the row's main colour: one quad, and no holes to see
            // through edge-on.
            let Some(&(_, col)) = row
                .iter()
                .max_by_key(|a| row.iter().filter(|b| b.1 == a.1).count())
            else {
                continue;
            };
            for i in row[0].0..=row[row.len() - 1].0 {
                cells.push((i, y, col));
            }
        }
        self.crosses.push(Cross { x, cells });
    }

    fn mirror(&mut self) {
        for row in &mut self.px {
            row.reverse();
        }
        for c in &mut self.crosses {
            c.x = N - 1 - c.x;
            for cell in &mut c.cells {
                cell.0 = N - 1 - cell.0;
            }
        }
    }
}

fn daisy(a: &mut Art, v: i32, petal: Rgb, shade: Rgb) {
    let top = 11 - [0, 0, 2][v as usize];
    let pal = [('p', petal), ('s', shade), ('g', GOLD), ('a', AMBER)];
    a.stem(M, 0, top - 4);
    a.leaf(0, 1, 4);
    a.leaf(1, -1, 3);
    a.stamp(
        M,
        top + 2,
        &[".ppp.", "ppppp", "ppggp", "ppgap", "sppps", ".sss."][..if v == 1 { 6 } else { 5 }],
        &pal,
    );
    a.branch(3, M + 4, 5);
    a.stamp(M + 4, 7, &[".p.", "pgp"], &pal);
    a.cross(M + 4, 3, 7);
}

fn marigold(a: &mut Art, v: i32) {
    let top = 8 - [0, 0, 2][v as usize];
    let pal = [('o', ORANGE), ('d', ORANGE_D), ('g', GOLD)];
    a.stem(M, 0, top - 2);
    a.leaf(0, -1, 4);
    a.leaf(2, 1, 3);
    a.stamp(
        M,
        top + 2,
        &[".ggg.", "goooog", "ooooo", "ddddd", ".ddd."],
        &pal,
    );
    a.branch(1, M + 5 - v.min(1), 2);
    a.stamp(M + 5 - v.min(1), 4, &["ggg", "ooo"], &pal);
    a.cross(M + 5 - v.min(1), 1, 4);
}

fn aster(a: &mut Art, v: i32) {
    let top = 11 - [0, 2, 1][v as usize];
    let pal = [('v', VIOLET), ('l', LILAC), ('g', GOLD)];
    a.stem(M, 0, top - 3);
    a.leaf(1, 1, 3);
    a.leaf(3, -1, 3);
    a.stamp(
        M,
        top + 2,
        &["l.l.l", ".vvv.", "lvgvl", ".vvv.", "l.l.l"],
        &pal,
    );
    a.branch(4, M - 4, 6);
    a.stamp(M - 4, 8, &["lvl", "vgv"], &pal);
    a.cross(M - 4, 4, 8);
}

fn poppy(a: &mut Art, v: i32, petal: Rgb, lit: Rgb, deep: Rgb) {
    let top = 11 - [0, 0, 2][v as usize];
    let pal = [('p', petal), ('l', lit), ('d', deep), ('k', DUSK)];
    a.stem(M, 0, top - 3);
    a.leaf(0, -1, 4);
    a.leaf(1, 1, 3);
    a.stamp(
        M,
        top + 1,
        &["ll.ll", "lllllll", "ppkkkpp", ".ddddd.", "..ddd.."],
        &pal,
    );
    // A nodding bud.
    a.branch(4, M + 4, 5);
    a.stamp(
        M + 5,
        5,
        &[".g.", "ppp", "ppp"],
        &[('g', STEM), ('p', petal)],
    );
    a.cross(M + 5, 3, 5);
}

fn spike(a: &mut Art, x: i32, top: i32, tall: i32, col: [Rgb; 3]) {
    a.stem(x, 0, top - tall);
    // Florets alternate either side of the stalk.
    for (i, y) in (top - tall + 1..=top).enumerate() {
        a.put(x, y, col[1]);
        if y < top {
            let side = if (i / 2) % 2 == 0 { -1 } else { 1 };
            a.put(x + side, y, col[if i % 4 < 2 { 0 } else { 2 }]);
        }
    }
    if x != M {
        a.cross(x, top - tall - 1, top);
    }
}

fn heather(a: &mut Art, v: i32) {
    let cols = [PINK_D, PINK, VIOLET];
    spike(a, M, 11 - v, 5, cols);
    spike(a, 3, 8 + v % 2, 4, cols);
    spike(a, 11, 9 - v % 2, 4, cols);
}

fn lavender(a: &mut Art, v: i32) {
    let cols = [VIOLET_D, VIOLET, LILAC];
    spike(a, M, 14 - v, 6, cols);
    spike(a, 3, 11 - v % 2, 5, cols);
    spike(a, 11, 10 + v % 2, 5, cols);
    a.leaf(0, 1, 3);
    a.leaf(0, -1, 3);
}

fn sunflower(a: &mut Art, v: i32) {
    let top = 13 - v;
    let pal = [('g', GOLD), ('a', AMBER), ('s', SEED)];
    a.stem(M, 0, top - 6);
    a.leaf(2, 1, 5);
    a.leaf(4, -1, 5);
    a.stamp(
        M,
        top + 1,
        &[
            "..g.g..", ".ggggg.", "ggaaagg", ".gassag.", "ggassagg", ".gaaaag.", "..ggg..",
        ],
        &pal,
    );
}

fn cornflower(a: &mut Art, v: i32) {
    let top = 11 - [0, 2, 1][v as usize];
    let pal = [('b', BLUE), ('l', BLUE_L), ('v', VIOLET_D)];
    a.stem(M, 0, top - 2);
    a.leaf(0, -1, 4);
    a.leaf(3, 1, 3);
    a.stamp(
        M,
        top + 1,
        &["l.l.l.l", "bbbbbbb", ".bbbbb.", "..vvv.."],
        &pal,
    );
    a.branch(3, M - 5, 5);
    a.stamp(M - 5, 7, &["l.l", "bbb"], &pal);
    a.cross(M - 5, 3, 7);
}

fn buttercup(a: &mut Art, v: i32) {
    let pal = [('g', GOLD), ('l', GOLD_L), ('a', AMBER)];
    let cup = ["l.l", "gag"];
    a.stem(M, 0, 6 + v % 2);
    a.stamp(M, 8 + v % 2, &cup, &pal);
    a.branch(2, M - 4, 3 + v % 2);
    a.stamp(M - 4, 5 + v % 2, &cup, &pal);
    a.cross(M - 4, 2, 5 + v % 2);
    a.branch(1, M + 4, 4 - v);
    a.stamp(M + 4, 6 - v, &cup, &pal);
    a.cross(M + 4, 1, 6 - v);
    a.leaf(0, 1, 3);
    a.leaf(0, -1, 3);
}

fn foxglove(a: &mut Art, v: i32) {
    let top = 14 - v;
    a.stem(M, 0, top);
    // Bells down both sides, a step apart, each with a pale lip; small buds at the tip.
    for (i, y) in (5..=top - 2).rev().step_by(2).enumerate() {
        let side = if (i as i32 + v) % 2 == 0 { -1 } else { 1 };
        for side in [side, -side] {
            let y = y + (side > 0) as i32;
            a.put(M + side, y, PINK_D);
            if i > 0 {
                a.put(M + 2 * side, y, PINK);
                a.put(M + 2 * side, y - 1, PINK_L);
            }
        }
    }
    a.put(M, top, PINK);
    a.leaf(0, 1, 5);
    a.leaf(1, -1, 5);
}

fn rose(a: &mut Art, v: i32) {
    let top = 10 - [0, 0, 2][v as usize];
    let pal = [('p', ROSE), ('l', ROSE_L), ('d', ROSE_D), ('s', STEM)];
    a.stem(M, 0, top - 3);
    a.leaf(2, 1, 3);
    a.leaf(3, -1, 3);
    a.stamp(
        M,
        top + 2,
        &[".lll.", "lpddl", "ppppp", "ddddd", ".sss."],
        &pal,
    );
    a.branch(1, M + 4, 3);
    a.stamp(M + 4, 5, &["pp", "dd"], &pal);
    a.cross(M + 4, 1, 5);
}

fn clover(a: &mut Art, v: i32) {
    let pink = [('t', PINK_L), ('b', PINK)];
    let white = [('t', WHITE), ('b', SHADE_W)];
    let head = [".t.", "ttt", "tbt", ".b."];
    let heads = [(M, 7), (3, 4), (11, 5)];
    for (i, &(x, h)) in heads.iter().enumerate() {
        let h = h + (i as i32 + v) % 3;
        a.stem(x, 0, h - 4);
        let pal = if (i == 0) != (v == 1) { &pink } else { &white };
        a.stamp(x, h, &head, pal);
        if x != M {
            a.cross(x, h - 4, h);
        }
    }
    // Three-lobed leaves between the stalks.
    for x in [1, 5, 9, 13] {
        a.stamp(x, 1 + (x + v) % 2, &["l.l", ".l."], &[('l', LEAF)]);
    }
}

fn yarrow(a: &mut Art, v: i32) {
    let top = 11 - [0, 2, 1][v as usize];
    let pal = [('w', WHITE), ('c', CREAM)];
    a.stem(M, 0, top - 2);
    a.leaf(1, -1, 3);
    a.leaf(3, 1, 3);
    a.stamp(M, top, &[".w.w.w.", "wwwwwww", ".ccccc."], &pal);
    for (x, y) in [(3, top - 3), (11, top - 2)] {
        a.branch(y - 3, x, y - 2);
        a.stamp(x, y, &["w.w", "www", ".c."], &pal);
        a.cross(x, y - 3, y);
    }
}

fn bluebell(a: &mut Art, v: i32) {
    let top = 12 - v;
    let pal = [('d', BELL_D), ('m', BELL), ('l', BELL_L)];
    a.stem(4, 0, top - 1);
    for x in 5..=11 {
        a.put(x, top - (x == 11) as i32, STEM);
    }
    for (x, drop) in [(7, 1), (11, 2)] {
        a.stamp(x, top - drop, &[".d.", "mmm", "l.l"], &pal);
    }
    a.stamp(8, top - 5, &[".d.", "mmm", "l.l"], &pal);
    a.stem(8, top - 4, top - 1);
    a.cross(7, top - 3, top);
    a.cross(11, top - 4, top - 1);
    a.cross(8, top - 7, top - 5);
    for i in 1..=3 {
        a.put(4 - i, i, LEAF);
        a.put(4 + i, i - 1, if i == 3 { LEAF_L } else { LEAF });
    }
}

/// Model `v` (0 to 2) of a species, as its flat drawing.
fn draw(species: &str, v: i32) -> Art {
    let mut a = Art {
        px: [[None; N as usize]; N as usize],
        crosses: Vec::new(),
    };
    match species {
        "daisy_white" => daisy(&mut a, v, WHITE, SHADE_W),
        "daisy_pink" => daisy(&mut a, v, PINK_L, PINK),
        "marigold" => marigold(&mut a, v),
        "aster" => aster(&mut a, v),
        "poppy_red" => poppy(&mut a, v, RED, RED_L, RED_D),
        "poppy_orange" => poppy(&mut a, v, ORANGE, GOLD, ORANGE_D),
        "heather" => heather(&mut a, v),
        "sunflower" => sunflower(&mut a, v),
        "cornflower" => cornflower(&mut a, v),
        "lavender" => lavender(&mut a, v),
        "buttercup" => buttercup(&mut a, v),
        "foxglove" => foxglove(&mut a, v),
        "rose" => rose(&mut a, v),
        "clover" => clover(&mut a, v),
        "yarrow" => yarrow(&mut a, v),
        "bluebell" => bluebell(&mut a, v),
        other => unreachable!("no flower {other}"),
    }
    if v == 1 {
        a.mirror();
    }
    a
}

/// The two crossed cards of a drawing, a cell thick: the first faces along z, the second along x.
fn planes(a: &Art) -> [(usize, Vec<Voxel>); 2] {
    let mut along_x = Vec::new();
    let mut along_z = Vec::new();
    for (y, row) in a.px.iter().enumerate() {
        for (i, cell) in row.iter().enumerate() {
            if let &Some(rgb) = cell {
                let (i, y, m) = (i as u8, y as u8, M as u8);
                along_x.push(Voxel { x: i, y, z: m, rgb });
                along_z.push(Voxel { x: m, y, z: i, rgb });
            }
        }
    }
    [(2, along_x), (0, along_z)]
}

/// Both cards as voxels: the item icon and anything else that wants solid cells.
fn voxels(a: &Art) -> Vec<Voxel> {
    let [(_, mut first), (_, second)] = planes(a);
    first.extend(
        second
            .into_iter()
            .filter(|p| p.x as i32 != M || p.z as i32 != M),
    );
    first
}

/// The faces of a card of cells that look along `axis`, both moved to the middle of cell `at`: a sheet with no
/// thickness.
fn sheet(cells: &[Voxel], grid: u8, axis: usize, at: i32) -> impl Iterator<Item = Vert> {
    let middle = (at as f32 + 0.5) / GRID as f32;
    mesh_greedy_box(cells, grid, grid)
        .into_iter()
        .filter(move |v| v.face as usize / 2 == axis)
        .map(move |mut v| {
            v.pos[axis] = middle;
            // Lit as a top face on both sides, so petals keep their own colour whichever way the card is turned.
            v.face = 2;
            v
        })
}

/// The cards standing across the drawing for one `Cross`: one through each of the two main cards' copies of it.
fn across(c: &Cross) -> [(usize, Vec<Voxel>); 2] {
    let (mut on_x, mut on_z) = (Vec::new(), Vec::new());
    for &(i, y, rgb) in &c.cells {
        let (side, at, y) = ((M + i - c.x) as u8, c.x as u8, y as u8);
        on_x.push(Voxel {
            x: at,
            y,
            z: side,
            rgb,
        });
        on_z.push(Voxel {
            x: side,
            y,
            z: at,
            rgb,
        });
    }
    [(0, on_x), (2, on_z)]
}

/// The world meshes of a flower model, full and half detail, or `None` when the name is not a flower's. The half
/// mesh is only seen far away, where the extra cards of `across` would not show, so it leaves them out.
pub fn meshes(model: &str) -> Option<(Vec<Vert>, Vec<Vert>)> {
    let family = FAMILIES
        .iter()
        .find(|f| f.variants.iter().any(|v| v.0 == model))?;
    let v = family.variants.iter().position(|v| v.0 == model)?;
    let art = draw(family.name, v as i32);
    let (mut full, mut half) = (Vec::new(), Vec::new());
    for (axis, cells) in planes(&art) {
        full.extend(sheet(&cells, GRID, axis, M));
        // The half grid's middle cell is not quite the block's middle, so its cards are moved there.
        half.extend(sheet(&coarse(&cells), GRID.div_ceil(2), axis, M));
    }
    for c in &art.crosses {
        for (axis, cells) in across(c) {
            full.extend(sheet(&cells, GRID, axis, c.x));
        }
    }
    Some((full, half))
}

/// The first model of a species: the block's own sprite.
pub fn first(species: &str) -> Vec<Voxel> {
    voxels(&draw(species, 0))
}

/// The second and third models of every species, with their names.
pub fn extras() -> Vec<(&'static str, Vec<Voxel>)> {
    FAMILIES
        .iter()
        .flat_map(|f| {
            f.variants
                .iter()
                .enumerate()
                .skip(1)
                .map(|(v, &(name, _))| (name, voxels(&draw(f.name, v as i32))))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_species_has_three_different_models_that_stand_on_the_ground() {
        assert_eq!(FAMILIES.len(), SPECIES.len());
        for (f, s) in FAMILIES.iter().zip(SPECIES) {
            assert_eq!(f.name, s);
            let models: Vec<_> = (0..3).map(|v| voxels(&draw(s, v))).collect();
            assert_ne!(models[0], models[1], "{s}");
            assert_ne!(models[1], models[2], "{s}");
            assert_ne!(models[0], models[2], "{s}");
            for m in &models {
                assert!(m.iter().any(|p| p.y == 0), "{s} floats");
            }
        }
    }

    /// A patch of petal colour that keeps clear of the middle (the middle cards cross there) must have a card across
    /// it, or it is a line seen from one side.
    #[test]
    fn no_head_or_bud_is_a_single_card() {
        let green = [STEM, LEAF, LEAF_L];
        for f in FAMILIES {
            for v in 0..3 {
                let a = draw(f.name, v);
                let bloom = |x: i32, y: i32| {
                    (0..N).contains(&x)
                        && (0..N).contains(&y)
                        && a.px[y as usize][x as usize].is_some_and(|c| !green.contains(&c))
                };
                let mut seen = std::collections::HashSet::new();
                for y in 0..N {
                    for x in 0..N {
                        if !bloom(x, y) || !seen.insert((x, y)) {
                            continue;
                        }
                        let mut patch = vec![(x, y)];
                        let mut i = 0;
                        while i < patch.len() {
                            let (px, py) = patch[i];
                            for (dx, dy) in (-1..=1).flat_map(|dx| (-1..=1).map(move |dy| (dx, dy)))
                            {
                                let n = (px + dx, py + dy);
                                if bloom(n.0, n.1) && seen.insert(n) {
                                    patch.push(n);
                                }
                            }
                            i += 1;
                        }
                        if patch.iter().all(|p| (p.0 - M).abs() > 2) {
                            for p in patch {
                                assert!(
                                    a.crosses
                                        .iter()
                                        .any(|c| c.cells.iter().any(|q| (q.0, q.1) == p)),
                                    "{} model {v}: {p:?} is a single card",
                                    f.name
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    /// The old solid flowers averaged 646 greedy vertices a model; the cards must stay under that.
    #[test]
    fn flowers_cost_no_more_than_the_old_solid_models() {
        let (mut full, mut half, mut n) = (0, 0, 0);
        for f in FAMILIES {
            for &(name, _) in f.variants {
                let (a, b) = meshes(name).unwrap();
                assert!(!a.is_empty() && !b.is_empty(), "{name}");
                full += a.len();
                half += b.len();
                n += 1;
            }
        }
        assert!(full / n <= 646, "mean full {}", full / n);
        assert!(half / n <= 280, "mean half {}", half / n);
    }
}

/// The flower lab (`TERRANE_FLOWER_LAB`): a grass floor with each species in a clump of three, four clumps to a row.
pub const LAB_BASE: [i32; 3] = [1984, 180, 1792];

/// The lab's cells, relative to `LAB_BASE`.
pub fn lab_cells() -> Vec<([i32; 3], terrane_core::block::BlockId)> {
    let id = |n: &str| crate::blocks::REGISTRY.id_of(n).expect(n);
    let [bx, by, bz] = LAB_BASE;
    let at = |x: i32, y: i32, z: i32| [bx + x, by + y, bz + z];
    let mut out = Vec::new();
    for x in -2..=18 {
        for z in -3..=10 {
            out.push((at(x, 0, z), id("grass")));
        }
    }
    for (i, s) in SPECIES.iter().enumerate() {
        // The block wearing a species' sprite has its name, but for the three older flowers.
        let block = id(match *s {
            "buttercup" => "flower_yellow",
            "cornflower" => "flower_blue",
            "poppy_red" => "poppy",
            other => other,
        });
        for k in 0..3 {
            let (x, z) = (i as i32 % 4 * 5 + k, i as i32 / 4 * 2);
            out.push((at(x, 1, z), block));
        }
    }
    out
}

/// The lab's capture views: name, eye, yaw and pitch (`yaw = atan2(dz, dx)`).
pub fn lab_views() -> Vec<(&'static str, [f32; 3], f32, f32)> {
    let [bx, by, bz] = LAB_BASE;
    let p = |x: f32, y: f32, z: f32| [bx as f32 + x, by as f32 + y, bz as f32 + z];
    let north = -std::f32::consts::FRAC_PI_2;
    vec![
        ("flower_lab_all", p(9.0, 5.6, 11.5), north, -0.55),
        ("flower_lab_near", p(4.0, 2.7, 8.6), north, -0.42),
        ("flower_lab_far", p(14.0, 2.7, 8.6), north, -0.42),
        ("flower_lab_back", p(9.0, 2.9, 3.4), north, -0.55),
        // The crosshair on a bluebell, for the aimed outline.
        ("flower_lab_aim", p(16.5, 2.6, 8.4), north, -0.52),
    ]
}
