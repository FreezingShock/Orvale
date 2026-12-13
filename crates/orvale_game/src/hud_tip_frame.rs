//! The rarity frame of an item tooltip: corner ornaments drawn on the plate's 2 pt grid, and a crest on the top edge
//! (and the bottom edge from Legendary). Higher rarity gets bigger corners. `X` is the rarity colour, `o` a light tint,
//! `d` a dark tint. Mockup approved by Nate, 10 Dec 2026.

use egui::{pos2, vec2, Painter, Rect};
use orvale_core::gameplay::rarity::Rarity;
use terrane_app::hud::colour;
use terrane_app::menu::tooltip::mix;

/// One cell of an ornament, in points.
const CELL: f32 = 2.0;

/// The top-left corner of each rarity, mirrored to the other three.
fn corner(rar: Rarity) -> &'static [&'static str] {
    match rar {
        Rarity::Common => &["XXXXXX", "X.....", "X....."],
        Rarity::Uncommon => &["XXXXXXX", "X......", "X.X....", "X......"],
        Rarity::Rare => &["XXXXXXXX", "X.......", "X.XXXX..", "X.X.....", "X.X....."],
        Rarity::Epic => &[
            "XXXXXXXXX",
            "XoooooooX",
            "Xo.......",
            "Xo.XXXX..",
            "Xo.X.....",
            "Xo.X.X...",
            "X........",
        ],
        Rarity::Legendary => &[
            "XXXXXXXXXX..",
            "XoooooooXX..",
            "Xo.....X....",
            "Xo..XX......",
            "Xo..XoX.....",
            "Xo...X......",
            "XX..........",
            "X.X.........",
            "X...........",
        ],
        Rarity::Mythic => &[
            "XXXXXXXXXXXXX",
            "XoooooooooooX",
            "Xo.XXXXXXX.X.",
            "Xo.X.........",
            "Xo.X.XX......",
            "Xo...XoX.....",
            "Xo...XX......",
            "XX...........",
            "X.X..........",
            "X.X..........",
        ],
        Rarity::Divine => &[
            "XXXXXXXXXXXXXXX",
            "XoooooooooooooX",
            "Xo.XXXXXXXXX.XX",
            "Xo.XoooooX.....",
            "Xo.Xo...........",
            "Xo.X..XX.......",
            "Xo...XoX..X....",
            "XX...XXX.XoX...",
            "X.X...X...X....",
            "X.XX..........",
            "X.X...........",
        ],
    }
}

/// The crest on the top edge, centred, for the rarities that have one.
fn crest(rar: Rarity) -> Option<&'static [&'static str]> {
    Some(match rar {
        Rarity::Epic => &[".X.", "XXX", ".X."],
        Rarity::Legendary => &["...X...", "..XXX..", ".XXoXX.", "..XXX..", "...X..."],
        Rarity::Mythic => &[
            "....X....",
            "...XXX...",
            "..XXoXX..",
            ".XXXoXXX.",
            "..XXXXX..",
            "...XXX...",
            "....X....",
        ],
        Rarity::Divine => &[
            "....X....",
            "..X.XXX.X.",
            ".XXXXoXXX.",
            "XXXXXoXXXXX",
            ".XXXXoXXX.",
            "..X.XXX.X.",
            "....X....",
        ],
        _ => return None,
    })
}

/// Paints `grid` with its top-left at `at`, optionally mirrored. The two cells at the very corner are skipped on the
/// corner pieces, because the plate's chamfer cuts them off.
fn paint_grid(
    p: &Painter,
    grid: &[&str],
    at: egui::Pos2,
    rgb: [u8; 3],
    mirror: (bool, bool),
    skip_chamfer: bool,
) {
    let gh = grid.len();
    let gw = grid.iter().map(|r| r.len()).max().unwrap_or(0);
    let light = mix(rgb, [255, 255, 255], 0.55);
    let dark = mix(rgb, [0, 0, 0], 0.45);
    for (j, row) in grid.iter().enumerate() {
        for (i, ch) in row.bytes().enumerate() {
            let c = match ch {
                b'X' => rgb,
                b'o' => light,
                b'd' => dark,
                _ => continue,
            };
            if skip_chamfer && i + j < 2 {
                continue;
            }
            let ii = if mirror.0 { gw - 1 - i } else { i };
            let jj = if mirror.1 { gh - 1 - j } else { j };
            let r = Rect::from_min_size(
                at + vec2(ii as f32 * CELL, jj as f32 * CELL),
                vec2(CELL, CELL),
            );
            p.rect_filled(r, 0.0, colour(c));
        }
    }
}

/// Draws the corner ornaments (and crest) of `rar` on the plate `r`.
pub fn ornaments(p: &Painter, r: Rect, rar: Rarity) {
    let rgb = rar.colour();
    let grid = corner(rar);
    let gw = grid.iter().map(|row| row.len()).max().unwrap_or(0) as f32 * CELL;
    let gh = grid.len() as f32 * CELL;
    let (l, t, rt, b) = (r.left(), r.top(), r.right(), r.bottom());
    paint_grid(p, grid, pos2(l, t), rgb, (false, false), true);
    paint_grid(p, grid, pos2(rt - gw, t), rgb, (true, false), true);
    paint_grid(p, grid, pos2(l, b - gh), rgb, (false, true), true);
    paint_grid(p, grid, pos2(rt - gw, b - gh), rgb, (true, true), true);
    if let Some(cg) = crest(rar) {
        let cw = cg.iter().map(|row| row.len()).max().unwrap_or(0) as f32 * CELL;
        let ch = cg.len() as f32 * CELL;
        let x = (r.center().x - cw / 2.0).round();
        paint_grid(
            p,
            cg,
            pos2(x, t - ch / 2.0 + 1.0),
            rgb,
            (false, false),
            false,
        );
        if rar >= Rarity::Legendary {
            paint_grid(
                p,
                cg,
                pos2(x, b - ch / 2.0 - 1.0),
                rgb,
                (false, true),
                false,
            );
        }
    }
}
