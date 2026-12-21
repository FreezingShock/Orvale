//! The wild flowers: sixteen species, each in three models picked per cell (21 Dec 2026).
//!
//! Decisions (Nate, 21 Dec: "overhaul all flower models ... good techniques, smart modelling", with references of
//! thin-stemmed flowers whose heads have a clear shape):
//! - A 15 grid (about one block-art pixel to a cell), so a stem is one thin cell and a head has room for petals,
//!   a heart and a shaded underside. The odd grid puts the main stem in the exact middle of the block, so a potted
//!   flower stands in the middle of its pot.
//! - Heads are pixel art: small layered masks (`layers`), a tilted face for daisy-like blooms (`tilted`) so the face
//!   shows both from above and from the front, and an upright face for the sunflower (`upright`).
//! - No per-voxel colour jitter. Every colour is a deliberate region, so the greedy mesher merges it and a detailed
//!   flower stays cheap.
//! - Three models a species (`FAMILIES`, looked up through `grass_models::variant`): other heights and bud places,
//!   then turned a quarter or a half turn, so a patch does not repeat. Model 0 is the icon and keeps the plain name.
use crate::grass_models::Family;
use crate::sprites::{Canvas, Rgb, DUSK};
use terrane_core::fine::Voxel;

/// Cells per block edge.
pub const GRID: u8 = 15;
const N: i32 = GRID as i32;
/// The middle column.
const M: i32 = 7;

const STEM_D: Rgb = [0x3E, 0x6A, 0x32];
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
const SEED_L: Rgb = [0x82, 0x56, 0x34];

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

/// Cells outside the block are dropped, so a head near the edge is trimmed, not an error.
fn put(c: &mut Canvas, x: i32, y: i32, z: i32, col: Rgb) {
    if (0..N).contains(&x) && (0..N).contains(&y) && (0..N).contains(&z) {
        c.set(x, y, z, col);
    }
}

/// A one-cell stem from the ground at `foot` to `top`, bending more the higher it climbs. The lowest cells are darker.
fn stem(c: &mut Canvas, foot: (i32, i32), top: (i32, i32, i32)) {
    let h = top.1.max(1);
    for y in 0..=top.1 {
        let t = (y as f32 / h as f32).powi(2);
        let x = foot.0 + ((top.0 - foot.0) as f32 * t).round() as i32;
        let z = foot.1 + ((top.2 - foot.1) as f32 * t).round() as i32;
        put(c, x, y, z, if y < 2 { STEM_D } else { STEM });
    }
}

/// A leaf leaving `from` in direction `dir`: flat for its first half, then one step up, with one side cell to widen it
/// and a light tip. Long runs on one level keep it to a few faces.
fn leaf(c: &mut Canvas, from: (i32, i32, i32), dir: (i32, i32), len: i32) {
    let side = (-dir.1, dir.0);
    for i in 1..=len {
        let y = from.1 + (i > len / 2) as i32;
        let (x, z) = (from.0 + dir.0 * i, from.2 + dir.1 * i);
        put(c, x, y, z, if i == len { LEAF_L } else { LEAF });
        if i == len / 2 + 1 && len > 3 {
            put(c, x + side.0, y, z + side.1, LEAF);
        }
    }
}

/// Stacked masks, lowest first, centred on (`cx`, `cz`): a mask's rows run along z and its letters along x. `.` is
/// empty; every other letter is looked up in `pal`.
fn layers(c: &mut Canvas, at: (i32, i32, i32), masks: &[&[&str]], pal: &[(char, Rgb)]) {
    for (dy, mask) in masks.iter().enumerate() {
        tilted(c, (at.0, at.1 + dy as i32, at.2), mask, &[], pal);
    }
}

/// One mask laid flat, with each row lifted or lowered by `tilt` (empty: level), so a flat bloom faces the front.
fn tilted(c: &mut Canvas, at: (i32, i32, i32), mask: &[&str], tilt: &[i32], pal: &[(char, Rgb)]) {
    let deep = mask.len() as i32;
    for (r, row) in mask.iter().enumerate() {
        let wide = row.len() as i32;
        for (i, ch) in row.chars().enumerate() {
            if let Some(&(_, col)) = pal.iter().find(|p| p.0 == ch) {
                put(
                    c,
                    at.0 - wide / 2 + i as i32,
                    at.1 + tilt.get(r).copied().unwrap_or(0),
                    at.2 - deep / 2 + r as i32,
                    col,
                );
            }
        }
    }
}

/// One mask standing up in the plane z = `at.2`, its first row at the top.
fn upright(c: &mut Canvas, at: (i32, i32, i32), mask: &[&str], pal: &[(char, Rgb)]) {
    let tall = mask.len() as i32;
    for (r, row) in mask.iter().enumerate() {
        let wide = row.len() as i32;
        for (i, ch) in row.chars().enumerate() {
            if let Some(&(_, col)) = pal.iter().find(|p| p.0 == ch) {
                put(
                    c,
                    at.0 - wide / 2 + i as i32,
                    at.1 + tall / 2 - r as i32,
                    at.2,
                    col,
                );
            }
        }
    }
}

/// A closed bud on its own short stem.
fn bud(c: &mut Canvas, foot: (i32, i32), top: (i32, i32, i32), col: Rgb, tip: Rgb) {
    stem(c, foot, top);
    put(c, top.0, top.1 + 1, top.2, col);
    put(c, top.0, top.1 + 2, top.2, tip);
}

/// The two ground leaves most flowers share.
fn foot_leaves(c: &mut Canvas, v: i32) {
    leaf(c, (M, 0, M), (1, 0), 4);
    leaf(c, (M, 0, M), (-1, 0), 3 + v % 2);
}

fn daisy(c: &mut Canvas, v: i32, petal: Rgb, shade: Rgb) {
    let top = 8 + [0, 1, -1][v as usize];
    foot_leaves(c, v);
    stem(c, (M, M), (M, top, M));
    const FACE: &[&str] = &[
        "..s.s..", ".spppp.", "sppaaps", ".pagga.", "pppaapp", ".ppppp.", "..p.p..",
    ];
    let pal = [('p', petal), ('s', shade), ('a', AMBER), ('g', GOLD_L)];
    tilted(c, (M, top, M), FACE, &[2, 2, 1, 1, 0, 0, -1], &pal);
    put(c, M, top + 2, M, GOLD);
    // A smaller second bloom lower down, and on the third model a bud.
    let (sx, sz) = [(3, 10), (11, 9), (3, 4)][v as usize];
    stem(c, (M, M), (sx, top - 4, sz));
    tilted(
        c,
        (sx, top - 3, sz),
        &[".p.", "pgp", ".p."],
        &[1, 0, 0],
        &pal,
    );
    if v == 2 {
        bud(c, (M, M), (11, top - 4, 10), STEM, petal);
    }
}

fn marigold(c: &mut Canvas, v: i32) {
    let top = 6 + [0, 1, -1][v as usize];
    foot_leaves(c, v);
    stem(c, (M, M), (M, top, M));
    let pal = [('o', ORANGE), ('d', ORANGE_D), ('g', GOLD), ('l', GOLD_L)];
    layers(
        c,
        (M, top, M),
        &[
            &[".ddd.", "dddd.", "ddddd", ".dddd", ".ddd."],
            &[".g.g.", "goooo", ".ooo.", "oooog", ".g.g."],
            &["o.o", ".g.", "o.o"],
            &["l"],
        ],
        &pal,
    );
    let (sx, sz) = [(11, 10), (3, 9), (10, 3)][v as usize];
    stem(c, (M, M), (sx, top - 3, sz));
    layers(
        c,
        (sx, top - 2, sz),
        &[&["odo", "ddd", "odo"], &[".g.", "gog", ".g."]],
        &pal,
    );
}

fn aster(c: &mut Canvas, v: i32) {
    let top = 9 + [0, -1, 1][v as usize];
    foot_leaves(c, v);
    stem(c, (M, M), (M, top, M));
    leaf(c, (M, 3, M), (0, 1), 3);
    const RAYS: &[&str] = &[
        "...l...", ".lvvvl.", ".vvvvv.", "lvvggvl", ".vvvvv.", ".lvvvl.", "...l...",
    ];
    let pal = [('v', VIOLET), ('l', LILAC), ('g', GOLD)];
    tilted(c, (M, top, M), RAYS, &[1, 1, 0, 0, 0, 0, -1], &pal);
    // A raised inner ring round the eye, so the head is a dome and not a plate.
    tilted(c, (M, top + 1, M), &[".l.", "lgl", ".l."], &[], &pal);
    let (sx, sz) = [(11, 4), (3, 4), (11, 10)][v as usize];
    stem(c, (M, M), (sx, top - 3, sz));
    tilted(c, (sx, top - 2, sz), &["lvl", "vgv", "lvl"], &[], &pal);
    put(c, sx, top - 3, sz, VIOLET_D);
}

fn poppy(c: &mut Canvas, v: i32, petal: Rgb, lit: Rgb, deep: Rgb) {
    let top = 9 + [0, 1, -1][v as usize];
    // Poppies have ragged low leaves and a bare hairy stem.
    leaf(c, (M, 0, M), (1, 1), 3);
    leaf(c, (M, 0, M), (-1, 0), 4);
    leaf(c, (M, 1, M), (0, -1), 3);
    stem(c, (M, M), (M, top, M));
    let pal = [('p', petal), ('l', lit), ('d', deep), ('k', DUSK)];
    // A wide shallow cup: the dark base, four broad petals opening out, the black heart in the middle.
    layers(
        c,
        (M, top, M),
        &[
            &[".d.", "ddd", ".d."],
            &[".ppp.", "pdddp", "pdkdp", "pdddp", ".ppp."],
            &[
                "..lll..", ".......", "l.....p", "l..k..p", "l.....p", ".......", "..ppp..",
            ],
            &[
                "..lll..", ".......", ".......", ".......", ".......", ".......", ".......",
            ],
        ],
        &pal,
    );
    // A nodding bud beside it.
    let (bx, bz) = [(11, 9), (3, 9), (10, 3)][v as usize];
    stem(c, (M, M), (bx, top - 3, bz));
    put(c, bx + 1, top - 3, bz, STEM);
    put(c, bx + 1, top - 4, bz, petal);
    put(c, bx + 1, top - 5, bz, deep);
}

fn heather(c: &mut Canvas, v: i32) {
    let spikes: [(i32, i32, i32); 4] = [(7, 7, 11), (3, 9, 8), (10, 4, 9), (11, 10, 6)];
    for (i, &(x, z, h)) in spikes.iter().enumerate() {
        let h = h + (i as i32 + v) % 3 - 1;
        let foot = (M + (x - M) / 2, M + (z - M) / 2);
        stem(c, foot, (x, h - 4, z));
        // Little bells hugging the spike, two to a level, turning as they climb.
        for y in (h - 4)..=h {
            let col = [PINK_D, PINK, VIOLET, PINK][((y + i as i32) % 4) as usize];
            put(c, x, y, z, col);
            if y < h {
                let (dx, dz) = [(1, 0), (0, 1), (-1, 0), (0, -1)][((y + v) % 4) as usize];
                put(c, x + dx, y, z + dz, col);
            }
        }
        put(c, x, h + 1, z, PINK_L);
    }
}

fn sunflower(c: &mut Canvas, v: i32) {
    let top = 10 - v % 2;
    let x = M;
    stem(c, (x, M), (x, top, M));
    // Big broad leaves at two heights.
    let turn = if v == 2 { -1 } else { 1 };
    leaf(c, (x, 1, M), (turn, 0), 5);
    leaf(c, (x, 3, M), (-turn, 0), 5);
    leaf(c, (x, 4, M), (0, -1), 4);
    const HEAD: &[&str] = &[
        "...l.l...",
        "..lgggl..",
        ".lgaaagl.",
        "lgasksag.",
        ".gakskag.",
        "lgasksagl",
        ".gaaaaag.",
        "..agggal.",
        "...a.a...",
    ];
    let pal = [
        ('l', GOLD_L),
        ('g', GOLD),
        ('a', AMBER),
        ('s', SEED),
        ('k', SEED_L),
    ];
    upright(c, (M, top, M + 1), HEAD, &pal);
    // The seed cushion stands proud of the face; a green back holds it to the stem.
    upright(c, (M, top, M + 2), &[".s.", "sks", ".s."], &pal);
    upright(c, (M, top, M), &[".g.", "ggg", ".g."], &[('g', STEM_D)]);
}

fn cornflower(c: &mut Canvas, v: i32) {
    let top = 9 + [0, 1, -1][v as usize];
    foot_leaves(c, v);
    stem(c, (M, M), (M, top, M));
    let pal = [('b', BLUE), ('l', BLUE_L), ('v', VIOLET_D), ('k', DUSK)];
    // A ragged crown of forked petals over a violet cup.
    layers(
        c,
        (M, top, M),
        &[
            &[".v.", "vvv", ".v."],
            &[
                "...b...", ".bbbbb.", ".bbvbb.", "bbvkvbb", ".bbvbb.", ".bbbbb.", "...b...",
            ],
            &[
                "...l...", ".l...l.", ".......", "l.....l", ".......", ".l...l.", "...l...",
            ],
        ],
        &pal,
    );
    let (sx, sz) = [(11, 9), (3, 5), (10, 3)][v as usize];
    stem(c, (M, M), (sx, top - 3, sz));
    layers(
        c,
        (sx, top - 2, sz),
        &[&[".v.", "vvv", ".v."], &["lbl", "bbb", "lbl"]],
        &pal,
    );
}

fn lavender(c: &mut Canvas, v: i32) {
    let spikes: [(i32, i32, i32); 5] =
        [(7, 7, 13), (4, 9, 11), (10, 5, 12), (11, 10, 9), (4, 4, 10)];
    for (i, &(x, z, h)) in spikes.iter().enumerate() {
        let h = h - (i as i32 * 2 + v) % 3;
        let foot = (M + (x - M) / 3, M + (z - M) / 3);
        stem(c, foot, (x, h - 5, z));
        for y in (h - 5)..h {
            let whorl = (h - y) % 2 == 0;
            put(c, x, y, z, if whorl { VIOLET } else { VIOLET_D });
            if whorl {
                put(c, x + 1, y, z, LILAC);
                put(c, x, y, z + 1, VIOLET);
            }
        }
        put(c, x, h, z, LILAC);
    }
    leaf(c, (M, 0, M), (1, -1), 3);
    leaf(c, (M, 0, M), (-1, 1), 3);
}

fn buttercup(c: &mut Canvas, v: i32) {
    let cups: [(i32, i32, i32); 4] = [(7, 7, 6), (3, 9, 3), (11, 5, 4), (10, 11, 2)];
    let pal = [('g', GOLD), ('l', GOLD_L), ('a', AMBER)];
    for (i, &(x, z, h)) in cups.iter().take(3).enumerate() {
        let h = h + (i as i32 + v) % 2;
        stem(c, (M + (x - M) / 2, M + (z - M) / 2), (x, h, z));
        // Five glossy petals round an amber heart, their edges turned up.
        layers(
            c,
            (x, h + 1, z),
            &[
                &["ggg", "ggg", "ggg"],
                &[".lll.", "lgggl", "lgagl", "lgggl", ".lll."],
            ],
            &pal,
        );
    }
    leaf(c, (M, 0, M), (-1, -1), 4);
    leaf(c, (M, 0, M), (1, 0), 3);
    leaf(c, (M, 0, M), (0, 1), 3);
}

fn foxglove(c: &mut Canvas, v: i32) {
    let top = 14 - v % 2;
    stem(c, (M, M), (M, top - 1, M));
    // Hanging bells spiralling up, widest at the bottom, closing to buds at the tip.
    let dirs = [(1, 0), (0, 1), (-1, 0), (0, -1)];
    for (i, y) in (5..=top - 2).enumerate() {
        let (dx, dz) = dirs[(i + v as usize) % 4];
        let side = (-dz, dx);
        put(c, M + dx, y, M + dz, PINK_D);
        put(c, M + 2 * dx, y, M + 2 * dz, PINK);
        put(c, M + 2 * dx, y - 1, M + 2 * dz, PINK_L);
        if y < top - 4 {
            put(c, M + 2 * dx + side.0, y - 1, M + 2 * dz + side.1, PINK);
            put(c, M + 3 * dx, y - 1, M + 3 * dz, PINK_L);
        }
        // A second bell opposite, one cell higher.
        put(c, M - dx, y + 1, M - dz, PINK_D);
        if y < top - 4 {
            put(c, M - 2 * dx, y, M - 2 * dz, PINK);
        }
    }
    put(c, M, top, M, PINK);
    leaf(c, (M, 0, M), (1, 1), 4);
    leaf(c, (M, 0, M), (-1, 0), 5);
    leaf(c, (M, 1, M), (0, -1), 4);
}

fn rose(c: &mut Canvas, v: i32) {
    let top = 8 + [0, 1, -1][v as usize];
    let pal = [('p', ROSE), ('l', ROSE_L), ('d', ROSE_D), ('s', STEM_D)];
    stem(c, (M, M), (M, top, M));
    // Paired leaves up the woody stem.
    for (y, dir) in [(2, (1, 0)), (3, (-1, 0)), (5, (0, 1))] {
        leaf(c, (M, y, M), dir, 3);
    }
    // A cupped bloom: sepals, a swelling ring of petals, curled rims and a dark folded heart.
    layers(
        c,
        (M, top, M),
        &[
            &["s...s", ".ddd.", ".ddd.", ".ddd.", "s...s"],
            &[".ppp.", "pdddp", "pdddp", "pdddp", ".ppp."],
            &[".lll.", "lp.pp", "l.d.p", "lp.pp", ".ppp."],
            &["...", ".p.", "..."],
        ],
        &pal,
    );
    // A lower, smaller bloom and a bud.
    let (sx, sz) = [(3, 10), (11, 10), (11, 4)][v as usize];
    stem(c, (M, M), (sx, top - 4, sz));
    layers(
        c,
        (sx, top - 3, sz),
        &[
            &["ddd", "ddd", "ddd"],
            &["lpp", "p.p", "ppp"],
            &["...", ".d.", "..."],
        ],
        &pal,
    );
    let (bx, bz) = [(11, 3), (3, 4), (3, 10)][v as usize];
    bud(c, (M, M), (bx, top - 3, bz), STEM, ROSE);
}

fn clover(c: &mut Canvas, v: i32) {
    // A low mat of three-lobed leaves.
    let mat: [(i32, i32, i32); 5] = [(3, 3, 1), (10, 3, 2), (4, 10, 2), (11, 8, 1), (6, 12, 1)];
    for (i, &(x, z, y)) in mat.iter().enumerate() {
        put(c, x, 0, z, STEM_D);
        if y > 1 {
            put(c, x, 1, z, STEM_D);
        }
        let turn = (i as i32 + v) % 2;
        for (dx, dz) in [(-1, 0), (1, 0), (0, 1 - 2 * turn)] {
            put(c, x + dx, y, z + dz, LEAF);
        }
        put(c, x, y, z, LEAF_L);
    }
    let heads: [(i32, i32, i32, bool); 3] = [(7, 7, 6, true), (3, 6, 4, false), (11, 10, 5, false)];
    for (i, &(x, z, h, pink)) in heads.iter().enumerate() {
        let h = h + (i as i32 + v) % 2;
        stem(c, (x, z), (x, h - 1, z));
        let pal = if pink != (v == 1) {
            [('t', PINK_L), ('b', PINK_D), ('m', PINK)]
        } else {
            [('t', WHITE), ('b', SHADE_W), ('m', CREAM)]
        };
        // A round head of florets.
        layers(
            c,
            (x, h, z),
            &[
                &[".b.", "bbb", ".b."],
                &["mtm", "tmt", "mtm"],
                &[".t.", "ttt", ".t."],
            ],
            &pal,
        );
    }
}

fn yarrow(c: &mut Canvas, v: i32) {
    let top = 10 + [0, -1, 1][v as usize];
    stem(c, (M, M), (M, top - 1, M));
    // Feathery leaves.
    for (y, dir) in [(1, (1, 0)), (2, (-1, 0)), (4, (0, 1)), (5, (0, -1))] {
        for i in 1..=3 {
            put(c, M + dir.0 * i, y + i / 2, M + dir.1 * i, LEAF);
        }
        put(
            c,
            M + dir.0 * 2 + dir.1,
            y + 1,
            M + dir.1 * 2 + dir.0,
            LEAF_L,
        );
    }
    let pal = [('w', WHITE), ('c', CREAM), ('g', GOLD)];
    // Flat plates of tiny florets on forked stalks, the middle one highest.
    let plates = [(M, M, top), (3, 9, top - 2), (11, 5, top - 2)];
    for (i, &(x, z, y)) in plates.iter().enumerate() {
        if i > 0 {
            stem(c, (M, M), (x, y - 1, z));
        }
        tilted(
            c,
            (x, y, z),
            &[".ccc.", "ccccc", "ccgcc", "ccccc", ".ccc."],
            &[],
            &pal,
        );
        tilted(c, (x, y + 1, z), &["w.w", ".w.", "w.w"], &[], &pal);
    }
}

fn bluebell(c: &mut Canvas, v: i32) {
    // The stem climbs on the left, arches right and droops at the tip.
    let top = 12 - v % 2;
    for y in 0..=top - 2 {
        put(c, 4, y, M, if y < 2 { STEM_D } else { STEM });
    }
    for &(x, y) in &[
        (5, top - 1),
        (6, top),
        (7, top),
        (8, top),
        (9, top),
        (10, top - 1),
    ] {
        put(c, x, y, M, STEM);
    }
    // Long strap leaves.
    for &(dx, dz) in &[(-1, 0), (1, 1), (0, -1)] {
        for i in 1..=4 {
            let col = if i == 4 { LEAF_L } else { LEAF };
            put(c, 4 + dx * i, i.min(3) + i / 4, M + dz * i, col);
        }
    }
    // Bells hang in a row, alternately before and behind the stem, each flaring to a pale lip.
    let pal = [('d', BELL_D), ('m', BELL), ('l', BELL_L)];
    for (k, &(x, y)) in [(5, top - 3), (7, top - 2), (9, top - 2), (11, top - 4)]
        .iter()
        .enumerate()
    {
        let z = M + if (k as i32 + v) % 2 == 0 { -2 } else { 2 };
        put(c, x, y + 1, (M + z) / 2, STEM);
        layers(
            c,
            (x, y - 2, z),
            &[&[".l.", "l.l", ".l."], &[".m.", "mmm", ".m."], &["d"]],
            &pal,
        );
        put(c, x, y + 1, z, BELL_D);
    }
}

/// Model `v` (0 to 2) of a species.
fn draw(species: &str, v: i32) -> Vec<Voxel> {
    let mut c = Canvas::with_grid(N);
    match species {
        "daisy_white" => daisy(&mut c, v, WHITE, SHADE_W),
        "daisy_pink" => daisy(&mut c, v, PINK_L, PINK),
        "marigold" => marigold(&mut c, v),
        "aster" => aster(&mut c, v),
        "poppy_red" => poppy(&mut c, v, RED, RED_L, RED_D),
        "poppy_orange" => poppy(&mut c, v, ORANGE, GOLD, ORANGE_D),
        "heather" => heather(&mut c, v),
        "sunflower" => sunflower(&mut c, v),
        "cornflower" => cornflower(&mut c, v),
        "lavender" => lavender(&mut c, v),
        "buttercup" => buttercup(&mut c, v),
        "foxglove" => foxglove(&mut c, v),
        "rose" => rose(&mut c, v),
        "clover" => clover(&mut c, v),
        "yarrow" => yarrow(&mut c, v),
        "bluebell" => bluebell(&mut c, v),
        other => unreachable!("no flower {other}"),
    }
    // The second model is turned a quarter turn, the third a half turn.
    let mut out = c.flat();
    for p in &mut out {
        let (x, z) = (p.x, p.z);
        (p.x, p.z) = match v {
            1 => (GRID - 1 - z, x),
            2 => (GRID - 1 - x, GRID - 1 - z),
            _ => (x, z),
        };
    }
    out
}

/// The first model of a species: the block's own sprite.
pub fn first(species: &str) -> Vec<Voxel> {
    draw(species, 0)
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
                .map(|(v, &(name, _))| (name, draw(f.name, v as i32)))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use terrane_core::fine::mesh_greedy_box;

    #[test]
    fn every_species_has_three_different_models_that_stand_on_the_ground() {
        assert_eq!(FAMILIES.len(), SPECIES.len());
        for (f, s) in FAMILIES.iter().zip(SPECIES) {
            assert_eq!(f.name, s);
            let models: Vec<_> = (0..3).map(|v| draw(s, v)).collect();
            assert_ne!(models[0], models[1], "{s}");
            assert_ne!(models[1], models[2], "{s}");
            assert_ne!(models[0], models[2], "{s}");
            for m in &models {
                assert!(m.iter().any(|p| p.y == 0), "{s} floats");
                assert!(m.iter().all(|p| p.x < GRID && p.y < GRID && p.z < GRID));
            }
        }
    }

    #[test]
    fn a_flower_stays_cheap() {
        let mut total = 0;
        for s in SPECIES {
            for v in 0..3 {
                let n = mesh_greedy_box(&draw(s, v), GRID, GRID).len();
                assert!(n < 2400, "{s} model {v}: {n} vertices");
                total += n;
            }
        }
        assert!(total / 48 < 1600, "mean {}", total / 48);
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
    ]
}
