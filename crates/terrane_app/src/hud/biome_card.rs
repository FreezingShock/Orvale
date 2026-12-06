//! The biome entry card: a themed plate under the season pill that names the biome the player has walked into.
//! The name reveals from the centre outward, and two flanking lines reach out from either side of it and fade
//! through a transparency gradient. The plate is the sharp beveled plate (`menu/plate.rs`). The timing is in
//! `orvale_core::biome_entry`, the names and colours in `orvale_core::biome_names`, and the card's state in
//! `app/biome.rs`.
use crate::menu::look::{self, display_font};
use crate::menu::plate;
use egui::{Align2, Context, Id, LayerId, Order, Pos2, Rect, Stroke, StrokeKind, Vec2};
use orvale_core::biome_entry::{timeline, Card};
use orvale_core::{biome_names, theme, theme::Rgb};

/// Top of the plate, from the top of the screen: below the season pill (top 16, height 34) with a gap.
const TOP: f32 = 60.0;
/// Height of the plate, in points.
const H: f32 = 44.0;
/// Padding at each end of the plate, in points.
const PAD: f32 = 22.0;
/// Gap between the name and the start of each flanking line, in points.
const LINE_GAP: f32 = 14.0;
/// Full length of each flanking line, in points.
const LINE_LEN: f32 = 110.0;
/// Pieces in each flanking line. The colour fades per vertex across them.
const SEGS: usize = 24;
/// Thickness of each flanking line, in points.
const LINE_WIDTH: f32 = 1.5;
/// Size of the name, in points.
const NAME_SIZE: f32 = 24.0;

/// Draw the card at `now` on the app's clock, if it is on screen. Runs in the chat's egui pass.
pub fn show(ctx: &Context, card: Option<Card>, now: f32) {
    let Some(card) = card else { return };
    let Some(t) = timeline(now - card.shown_at) else {
        return;
    };
    let screen = ctx.screen_rect();
    let painter = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("biome-card")));
    let color = biome_names::color(card.biome);
    let name = biome_names::name(card.biome);
    let font = display_font(NAME_SIZE);
    let name_w = plate::measure(&painter, name, font.clone());
    let width = name_w + 2.0 * (PAD + LINE_GAP + LINE_LEN);
    let r = Rect::from_min_size(
        Pos2::new(screen.center().x - width * 0.5, screen.top() + TOP),
        Vec2::new(width, H),
    );
    let a = t.alpha;
    let cy = r.center().y;
    let cx = r.center().x;

    // The plate: a dark bevelled face, a biome-coloured border and a fine inner rule.
    plate::fill_bevel(
        &painter,
        r,
        plate::BEVEL,
        look::alpha(theme::NIGHT, 0.92 * a),
    );
    plate::stroke_bevel(&painter, r, plate::BEVEL, look::alpha(color, 0.9 * a));
    painter.rect_stroke(
        r.shrink(plate::LINE_INSET),
        0.0,
        Stroke::new(1.0_f32, look::alpha(color, 0.35 * a)),
        StrokeKind::Inside,
    );

    // The name reveals from the centre outward: the clip grows, and the text stays put.
    let shown_w = name_w * t.reveal + 2.0;
    let clip = Rect::from_center_size(Pos2::new(cx, cy), Vec2::new(shown_w, H));
    let name_painter = painter.with_clip_rect(clip);
    plate::text(
        &name_painter,
        Pos2::new(cx, cy),
        Align2::CENTER_CENTER,
        name,
        font,
        color,
        a,
    );

    // The flanking lines reach out from either side of the name. Each is a run of pieces that get fainter
    // as they go, so the line is solid by the name and gone at its far end.
    let reach = LINE_LEN * t.lines;
    if reach > 0.5 {
        for side in [-1.0_f32, 1.0] {
            let start_x = cx + side * (name_w * 0.5 + LINE_GAP);
            painter.add(egui::Shape::mesh(flank(start_x, side, reach, cy, color, a)));
        }
    }
}

/// One flanking line as a single mesh: a thin strip whose colour fades from solid at the name to clear at its far
/// end. One mesh, not a run of strokes, so the fade has no seams between pieces.
fn flank(start_x: f32, side: f32, reach: f32, cy: f32, color: Rgb, a: f32) -> egui::Mesh {
    let mut mesh = egui::Mesh::default();
    let half = LINE_WIDTH * 0.5;
    for i in 0..=SEGS {
        let f = i as f32 / SEGS as f32;
        let x = start_x + side * reach * f;
        let fade = (1.0 - f).clamp(0.0, 1.0);
        let c = look::alpha(color, a * fade);
        mesh.colored_vertex(Pos2::new(x, cy - half), c);
        mesh.colored_vertex(Pos2::new(x, cy + half), c);
    }
    for i in 0..SEGS as u32 {
        let (t0, b0) = (2 * i, 2 * i + 1);
        let (t1, b1) = (2 * i + 2, 2 * i + 3);
        mesh.add_triangle(t0, b0, t1);
        mesh.add_triangle(b0, b1, t1);
    }
    mesh
}
