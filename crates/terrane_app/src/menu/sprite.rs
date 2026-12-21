//! Pixel sprites drawn on a painter: a 12 by 12 grid, one character per pixel, in the palette the menus pass in.
//! Each is drawn with a dark outline, a lit top-left edge and a shaded bottom-right edge, so none reads flat. The
//! profile page and the Pack's gear slots both draw their art through `draw`, so an empty slot looks the same on both.
use super::plate::col;
use egui::{Color32, Painter, Pos2, Rect, Vec2};

/// One sprite: twelve rows of twelve characters. `.` is clear; `color` says what each other character draws.
pub type Grid = [&'static str; 12];
/// One one-colour glyph of any size: rows of equal length, `X` main, `x` light, `d` shade, `.` clear. A `Grid` is one.
pub type Mono = [&'static str];
/// The colour of a sprite character, or None for clear.
pub type Palette = fn(char) -> Option<Rgb>;

type Rgb = [u8; 3];

/// The pixel size of a sprite drawn `px` points a pixel, outline included.
pub fn size(px: f32) -> f32 {
    14.0 * px
}

/// Draws the sprite `s` with its outline at `at` (top-left), each pixel `px` points. `grey` dims it, as an empty
/// slot's silhouette is drawn.
pub fn draw(p: &Painter, s: &Grid, palette: Palette, at: Pos2, px: f32, grey: bool) {
    let on = |x: i32, y: i32| -> bool {
        (0..12).contains(&x) && (0..12).contains(&y) && s[y as usize].as_bytes()[x as usize] != b'.'
    };
    let cell = |x: i32, y: i32| {
        Rect::from_min_size(
            at + Vec2::new((x + 1) as f32 * px, (y + 1) as f32 * px),
            Vec2::splat(px),
        )
    };
    // Outline: every clear pixel next to a filled one.
    for y in -1..13 {
        for x in -1..13 {
            if !on(x, y) && (on(x - 1, y) || on(x + 1, y) || on(x, y - 1) || on(x, y + 1)) {
                p.rect_filled(
                    cell(x, y),
                    0.0,
                    Color32::from_rgba_unmultiplied(12, 14, 26, 235),
                );
            }
        }
    }
    for y in 0..12 {
        for x in 0..12 {
            let Some(c) = palette(s[y as usize].as_bytes()[x as usize] as char) else {
                continue;
            };
            let c = if grey { grey_of(c) } else { c };
            // Light from the top left: lit where the top or left edge is open, shaded at the bottom or right.
            let c = if !on(x, y - 1) || !on(x - 1, y) {
                lerp(c, [255, 250, 220], 0.28)
            } else if !on(x, y + 1) || !on(x + 1, y) {
                lerp(c, [20, 18, 40], 0.32)
            } else {
                c
            };
            p.rect_filled(cell(x, y), 0.0, col(c, 1.0));
        }
    }
}

/// A straight blend of two colours: `t` of the way from `a` to `b`.
fn lerp(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let mix = |i: usize| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t).round() as u8;
    [mix(0), mix(1), mix(2)]
}

/// The dimmed version of a colour, for an empty slot's silhouette.
fn grey_of(c: Rgb) -> Rgb {
    let l = (c[0] as u32 * 3 + c[1] as u32 * 6 + c[2] as u32) / 10;
    let l = (l as f32 * 0.6) as u8;
    [l, l, l.saturating_add(16)]
}

/// Draws a one-colour glyph: `X` is `main`, `x` a light edge toward white, `d` a shade. Under it, the same glyph in a
/// dark version of `main` sits one cell down and right: a hard 1 cell drop shadow. Every cell is a whole number of
/// points at an integer `px`, with no outline and no smoothing, so the edges stay crisp.
/// Draws `s` so the centre of its ink (the set pixels, not the whole 14 by 14 grid) sits on `centre`. A glyph whose
/// art sits to one side of its grid (General's figure, Foraging's axe) then looks centred in its slot. The offset is
/// in whole cells, so the pixels stay crisp; the one-cell drop shadow is not counted.
pub fn draw_mono_centred(p: &Painter, s: &Mono, main: Rgb, centre: Pos2, px: f32) {
    let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0usize, 0usize);
    for (y, row) in s.iter().enumerate() {
        for (x, ch) in row.bytes().enumerate() {
            if ch != b'.' {
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x);
                y1 = y1.max(y);
            }
        }
    }
    if x0 > x1 || y0 > y1 {
        return draw_mono(p, s, main, centre, px);
    }
    // Ink centre in cells from the grid's top left: the middle of the lit range, edges included.
    let cx = (x0 + x1 + 1) as f32 / 2.0;
    let cy = (y0 + y1 + 1) as f32 / 2.0;
    let origin = centre - Vec2::new(cx * px, cy * px);
    let origin = Pos2::new(origin.x.round(), origin.y.round());
    draw_mono(p, s, main, origin, px);
}

pub fn draw_mono(p: &Painter, s: &Mono, main: Rgb, at: Pos2, px: f32) {
    let light = lerp(main, [255, 255, 255], 0.35);
    let shade = lerp(main, [0, 0, 0], 0.55);
    let ink = lerp(main, [0, 0, 0], 0.7);
    // One mesh of plain quads, not a rect_filled per cell: egui's rectangle path drops a cell of one point or less,
    // which erased the 28 pixel icons drawn at a point a pixel.
    let mut mesh = egui::Mesh::default();
    // A run of same-coloured cells in a row is one quad, not one per cell: the same pixels, about a third of the
    // vertices (perf audit, 17 Dec). `TERRANE_SPRITE_RUNS=0` draws a quad per cell again, for a before-and-after check.
    let runs = sprite_runs();
    let mut quad = |x0: usize, x1: usize, y: usize, off: f32, c: Rgb| {
        mesh.add_colored_rect(
            Rect::from_min_size(
                at + Vec2::new(x0 as f32 * px + off, y as f32 * px + off),
                Vec2::new((x1 - x0) as f32 * px, px),
            ),
            col(c, 1.0),
        );
    };
    let pass =
        |row: &[u8], tone: &dyn Fn(u8) -> Option<Rgb>, emit: &mut dyn FnMut(usize, usize, Rgb)| {
            let mut x = 0;
            while x < row.len() {
                let Some(c) = tone(row[x]) else {
                    x += 1;
                    continue;
                };
                let mut end = x + 1;
                while runs && end < row.len() && tone(row[end]) == Some(c) {
                    end += 1;
                }
                emit(x, end, c);
                x = end;
            }
        };
    let shadow = |ch: u8| (ch != b'.').then_some(ink);
    let face = |ch: u8| match ch {
        b'X' => Some(main),
        b'x' => Some(light),
        b'd' => Some(shade),
        _ => None,
    };
    for (y, row) in s.iter().enumerate() {
        pass(row.as_bytes(), &shadow, &mut |a, b, c| quad(a, b, y, px, c));
    }
    for (y, row) in s.iter().enumerate() {
        pass(row.as_bytes(), &face, &mut |a, b, c| quad(a, b, y, 0.0, c));
    }
    p.add(egui::Shape::mesh(mesh));
}

/// Whether `draw_mono` merges runs of cells (default on; `TERRANE_SPRITE_RUNS=0` turns it off). Read once.
fn sprite_runs() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("TERRANE_SPRITE_RUNS").as_deref() != Ok("0"))
}

/// A soft colour halo centred on `centre`, fading smoothly to nothing at `radius`. It is a fan of rings of vertex
/// colours, not a texture or a blur, so it costs one small mesh a frame. The alpha follows a quadratic falloff
/// (`strength` at the centre, 0 at the edge) across four rings, so no ring edge shows. `strength` is 0 to 1.
pub fn draw_glow(p: &Painter, centre: Pos2, radius: f32, main: Rgb, strength: f32) {
    use egui::epaint::Vertex;
    // egui meshes take premultiplied colours. `col` gives unmultiplied ones, which read as too bright and spread the
    // colour over the whole tile. Premultiply here so the halo fades into the slot instead of tinting it.
    let glow = |a: f32| {
        let a = a.clamp(0.0, 1.0);
        let k = |c: u8| (c as f32 * a).round() as u8;
        Color32::from_rgba_premultiplied(
            k(main[0]),
            k(main[1]),
            k(main[2]),
            (a * 255.0).round() as u8,
        )
    };
    const SEGS: usize = 40;
    // Fraction of the radius and the share of `strength` at each ring, from the centre out. The alpha is (1 - t)^2.
    const RINGS: [(f32, f32); 4] = [(0.25, 0.56), (0.5, 0.25), (0.75, 0.0625), (1.0, 0.0)];
    let uv = Pos2::ZERO;
    let mut mesh = egui::Mesh::default();
    mesh.vertices.push(Vertex {
        pos: centre,
        uv,
        color: glow(strength),
    });
    for (frac, a) in RINGS {
        for i in 0..SEGS {
            let t = i as f32 / SEGS as f32 * std::f32::consts::TAU;
            let (s, c) = t.sin_cos();
            mesh.vertices.push(Vertex {
                pos: centre + Vec2::new(c, s) * (radius * frac),
                uv,
                color: glow(strength * a),
            });
        }
    }
    let ring = |r: usize, i: usize| 1 + (r * SEGS + i % SEGS) as u32;
    for i in 0..SEGS {
        mesh.indices
            .extend_from_slice(&[0, ring(0, i), ring(0, i + 1)]);
    }
    for r in 0..RINGS.len() - 1 {
        for i in 0..SEGS {
            let (a0, a1, b0, b1) = (
                ring(r, i),
                ring(r, i + 1),
                ring(r + 1, i),
                ring(r + 1, i + 1),
            );
            mesh.indices.extend_from_slice(&[a0, b0, b1, a0, b1, a1]);
        }
    }
    p.add(egui::Shape::mesh(mesh));
}
