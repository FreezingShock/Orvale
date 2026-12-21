//! The biome entry card, on Orvale's side. The engine calls the `Game` trait with each biome sample and each capture
//! preset (see `terrane_app::game`), and draws the card in the chat's egui pass through `biome_card_ui`. The rules
//! (dwell, cooldown, gap and the card's timeline) are in `orvale_core::biome_entry`, the names and colours in
//! `orvale_core::biome_names`. The plate is the sharp beveled plate (`terrane_app::menu::plate`).
use egui::{Align2, Context, Id, LayerId, Order, Pos2, Rect, Stroke, StrokeKind, Vec2};
use orvale_core::biome_entry::{Card, Turn};
use orvale_core::{biome_names, theme, theme::Rgb};
use terrane_app::menu::{look, plate};
use terrane_core::terrain::Biome;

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

/// The biome card's state: its turn at the top middle (the rules live in `orvale_core::biome_entry`).
#[derive(Default)]
pub struct BiomeCard {
    turn: std::cell::RefCell<Turn>,
}

impl BiomeCard {
    /// One biome sample, at `now` on the app's clock.
    pub fn sampled(&mut self, biome: Biome, now: f32) {
        self.turn.get_mut().sampled(biome, now);
    }

    /// Once a frame: `busy` while a card, a popup or a menu holds the top middle.
    pub fn step(&self, now: f32, busy: bool) {
        self.turn.borrow_mut().step(now, busy);
    }

    /// Capture presets. `biome_card` shows a settled card (Autumn Woods), 1.6 s in. `biome_card_enter` shows one
    /// 0.42 s in, so the reveal and the lines are partway out.
    pub fn preset(&mut self, name: &str, now: f32) {
        let base = name.split('+').next().unwrap_or(name);
        let age = match base {
            "biome_card" | "block_info_biome" => 1.6,
            "biome_card_enter" => 0.42,
            // A biome walked into while a level card is up: it has to wait.
            "top_middle" => return self.turn.get_mut().queue(Biome::Autumn),
            _ => return,
        };
        self.turn.get_mut().set(Card {
            biome: Biome::Autumn,
            shown_at: now - age,
        });
    }

    /// How shown the card is at `now`, 0 to 1 (0 when there is none). The block info panel steps below it.
    pub fn alpha(&self, now: f32) -> f32 {
        self.turn.borrow().live(now).map_or(0.0, |(_, t)| t.alpha)
    }

    /// Draws the card at `now` on the app's clock, if it is on screen. Runs in the chat's egui pass.
    pub fn ui(&self, ctx: &Context, now: f32) {
        let Some((card, t)) = self.turn.borrow().live(now) else {
            return;
        };
        let screen = ctx.content_rect();
        let painter = ctx.layer_painter(LayerId::new(Order::Foreground, Id::unique("biome-card")));
        let color = biome_names::color(card.biome);
        let name = biome_names::name(card.biome);
        let font = look::display_font(NAME_SIZE);
        let name_w = plate::measure(&painter, name, font.clone());
        let width = name_w + 2.0 * (PAD + LINE_GAP + LINE_LEN);
        let r = Rect::from_min_size(
            Pos2::new(
                screen.center().x - width * 0.5,
                screen.top() + TOP + orvale_core::thinway::bar_extra(),
            ),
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
