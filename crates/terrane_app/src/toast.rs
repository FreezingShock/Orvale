//! Toasts: the notices at the top of the screen. Each is a card in the tooltip plate (`menu::plate`), so it
//! matches the menus: a bevelled frame in the notice's colour, a glyph in its own well, a small label, the title,
//! and, when there is more to say, wrapped lines and stat chips. Colours are the 16 chat colours. The rules (how
//! many show, how long each holds, how the gap closes) are in `terrane_core::toast`; the kinds are in
//! `orvale_core::notice`; the call is in `docs/game/TOASTS.md`.
use crate::menu::look::{self, display_font};
use crate::menu::plate::{self, BEVEL};
use crate::menu::sprite::draw_mono_centred;
use crate::menu::tooltip::AMOUNT_SIZE;
use egui::{
    Align2, Color32, Context, FontFamily, FontId, Id, LayerId, Order, Pos2, Rect, Stroke, Vec2,
};
use orvale_core::chat_palette::Chat;
use orvale_core::notice;
use orvale_core::theme;
use terrane_core::toast::{Card, Stack, View};

/// Top of the first toast, from the top of the screen: under the season pill.
const TOP: f32 = 62.0;
/// The narrowest card.
const MIN_W: f32 = 340.0;
/// Padding inside a card.
const PAD: f32 = 14.0;
/// The glyph's well, and the gap between it and the text.
const WELL: f32 = 44.0;
const WELL_GAP: f32 = 14.0;
/// The label and title block, one line of body text, and the chips' row.
const HEAD: f32 = 44.0;
const LINE: f32 = 19.0;
const CHIP_H: f32 = 26.0;
const TITLE_SIZE: f32 = 22.0;
const TAG_SIZE: f32 = 13.0;
const BODY_SIZE: f32 = 14.0;
/// Characters in a line of body text, and the most lines a card shows.
pub const BODY_COLS: usize = 52;
pub const BODY_LINES: usize = 4;

/// How tall a card is with `lines` of body text and, maybe, chips. The stack places cards by this.
pub fn height(lines: usize, chips: bool) -> f32 {
    let body = if lines > 0 {
        8.0 + lines as f32 * LINE
    } else {
        0.0
    };
    let chips = if chips { 8.0 + CHIP_H } else { 0.0 };
    PAD + HEAD + body + chips + PAD
}

fn body_font() -> FontId {
    FontId::new(BODY_SIZE, FontFamily::Name("tip".into()))
}

/// Draw the stack for this frame at `now`, centred at the top of the screen.
pub fn show(ctx: &Context, stack: &Stack, now: f32) {
    if stack.is_empty() {
        return;
    }
    let screen = ctx.content_rect();
    let painter = ctx.layer_painter(LayerId::new(Order::Foreground, Id::unique("toasts")));
    let views = stack.views(now);
    // On a short window a tall stack would cover the middle of the view: leave out the oldest ones that do not
    // fit and move the rest up. The newest always shows.
    let room = (screen.height() * 0.66 - TOP).max(0.0);
    let end = views
        .iter()
        .map(|v| v.y + v.toast.card.height)
        .fold(0.0_f32, f32::max);
    let newest = views.iter().map(|v| v.toast.id).max();
    let fits = |v: &View| Some(v.toast.id) == newest || end - v.y <= room;
    let skipped = views
        .iter()
        .filter(|v| fits(v))
        .map(|v| v.y)
        .fold(f32::MAX, f32::min);
    for view in views.iter().filter(|v| fits(v)) {
        draw_one(&painter, screen, *view, view.y - skipped);
    }
}

/// Ease out with a small overshoot, for the unfold and the mark's pop.
fn back_out(p: f32) -> f32 {
    let q = p.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.4 * q * q * q + 1.4 * q * q
}

/// Where `p` is between `a` and `b`, 0 to 1.
fn part(p: f32, a: f32, b: f32) -> f32 {
    ((p - a) / (b - a)).clamp(0.0, 1.0)
}

/// The chat colour of a card's accent.
fn accent_of(card: &Card) -> Chat {
    notice::nearest(card.accent)
}

fn draw_one(p: &egui::Painter, screen: Rect, v: View, y: f32) {
    let t = v.toast;
    let card = &t.card;
    let accent = card.accent;
    let deep = notice::deep(accent_of(card)).rgb();
    let white = Chat::White.rgb();

    let title_w = plate::measure(p, &card.text, display_font(TITLE_SIZE));
    let count = (t.count > 1).then(|| format!("x{}", t.count));
    let tag_w =
        plate::measure(p, &card.tag, display_font(TAG_SIZE)) + count.as_ref().map_or(0.0, |_| 56.0);
    let body_w = card
        .body
        .iter()
        .map(|l| plate::measure(p, l, body_font()))
        .fold(0.0_f32, f32::max);
    let chip_w = |c: &terrane_core::toast::Chip| {
        let text = look::digit_runs_width(p, &[(c.text.clone(), Color32::WHITE)], AMOUNT_SIZE);
        9.0 + 15.0 + 7.0 + text + 10.0
    };
    let chips_w: f32 = card.chips.iter().map(|c| chip_w(c) + 6.0).sum::<f32>() - 6.0;
    let text_w = title_w.max(tag_w).max(body_w).max(chips_w);
    let width = (PAD + WELL + WELL_GAP + text_w + PAD + 8.0)
        .max(MIN_W)
        .min(screen.width() - 24.0)
        .round();
    let h = card.height;

    // Entrance: the card drops in as a narrow plate and springs open. Exit: the inside fades, the plate draws in
    // and lifts away.
    let gone = v.exit;
    let open = 0.3 + 0.7 * back_out(part(v.enter, 0.0, 0.85));
    let shut = part(gone, 0.3, 1.0);
    let wide = width * open * (1.0 - 0.6 * shut * shut);
    let drop = 24.0 * (1.0 - back_out(v.enter)) + 16.0 * gone * gone;
    // A repeat gives the card a small hop.
    let hop = if t.count > 1 {
        (1.0 - part(v.since, 0.0, 0.22)) * 4.0
    } else {
        0.0
    };
    let fade = part(v.enter, 0.0, 0.35) * (1.0 - gone * gone);
    if fade <= 0.0 {
        return;
    }
    let inner_fade = part(v.enter, 0.3, 0.9) * (1.0 - part(gone, 0.0, 0.45));

    let top = (screen.top() + TOP + y - drop - hop).round();
    let cx = screen.center().x.round();
    let full = Rect::from_min_size(
        Pos2::new(cx - (width * 0.5).round(), top),
        Vec2::new(width, h),
    );
    let r = Rect::from_center_size(full.center(), Vec2::new(wide, h));
    let mut p = p.clone();
    p.multiply_opacity(fade);

    // A soft glow of the accent around the frame, brightest as it lands.
    let glow = 0.10 + 0.35 * (1.0 - part(v.since, 0.2, 0.8));
    for (grow, a) in [(2.0_f32, 1.0_f32), (4.0, 0.55), (7.0, 0.25)] {
        look::chamfer_line(
            &p,
            r.expand(grow),
            BEVEL + grow,
            Stroke::new(2.0_f32, look::alpha(accent, glow * a)),
        );
    }
    plate::tooltip_plate(&p, r, 1.0, accent, accent);
    // Colour washing in from the mark's side.
    wash(&p, r.shrink(5.0), deep, 0.55);
    // The frame flashes white as it opens.
    let flash = 1.0 - part(v.enter, 0.35, 1.0);
    if flash > 0.0 {
        plate::stroke_bevel(&p, r, BEVEL, look::alpha(white, 0.9 * flash));
    }
    // Diamonds where the frame's top and bottom edges meet the middle, and at the two sides.
    for at in [r.center_top(), r.center_bottom()] {
        plate::diamond(&p, at, 5.0, look::color(theme::NIGHT));
        plate::diamond(&p, at, 3.5, look::color(accent));
    }
    for at in [r.left_center(), r.right_center()] {
        plate::diamond(&p, at, 4.0, look::color(accent));
    }

    let mut q = p.with_clip_rect(r.shrink(2.0));
    q.multiply_opacity(inner_fade);

    // The mark: a well in the accent's deep colour, with the glyph centred by its ink.
    let pop = back_out(part(v.enter, 0.25, 1.0));
    let well = Rect::from_min_size(
        Pos2::new(full.left() + PAD, full.top() + PAD),
        Vec2::splat(WELL),
    );
    let shown = Rect::from_center_size(well.center(), well.size() * pop.max(0.0));
    look::chamfer_fill(&q, shown, 6.0, look::color(theme::NIGHT));
    look::chamfer_fill(&q, shown, 6.0, look::alpha(deep, 0.55));
    look::chamfer_line(&q, shown, 6.0, Stroke::new(2.0_f32, look::color(accent)));
    if pop > 0.6 {
        draw_mono_centred(
            &q,
            orvale_core::glyphs::glyph(&card.icon),
            white,
            well.center(),
            2.0,
        );
    }

    // The words slide in from the mark.
    let x = well.right() + WELL_GAP - 10.0 * (1.0 - part(v.enter, 0.3, 1.0));
    let head = full.top() + PAD;
    let shadowed = |at: Pos2, anchor: Align2, s: &str, font: FontId, c: [u8; 3]| {
        plate::text(
            &q,
            at + Vec2::new(1.0, 2.0),
            anchor,
            s,
            font.clone(),
            [0, 0, 0],
            0.7,
        );
        plate::text(&q, at, anchor, s, font, c, 1.0)
    };
    let tag = shadowed(
        Pos2::new(x, head + 8.0),
        Align2::LEFT_CENTER,
        &card.tag,
        display_font(TAG_SIZE),
        accent,
    );
    if let Some(count) = &count {
        let w = look::digits_width(&q, count, AMOUNT_SIZE, Color32::WHITE) + 12.0;
        let pill = Rect::from_min_size(Pos2::new(tag.right() + 8.0, head), Vec2::new(w, 17.0));
        look::chamfer_fill(&q, pill, 4.0, look::color(accent));
        look::paint_digits(
            &q,
            pill.center(),
            Align2::CENTER_CENTER,
            count,
            AMOUNT_SIZE,
            look::color([0, 0, 0]),
        );
    }
    shadowed(
        Pos2::new(x, head + 30.0),
        Align2::LEFT_CENTER,
        &card.text,
        display_font(TITLE_SIZE),
        white,
    );

    let mut row = head + HEAD;
    if !card.body.is_empty() {
        // A thin rule in the accent between the title and the rest.
        q.hline(
            x..=full.right() - PAD,
            row + 3.0,
            Stroke::new(1.0_f32, look::alpha(accent, 0.45)),
        );
        row += 8.0;
        for line in &card.body {
            shadowed(
                Pos2::new(x, row + LINE * 0.5),
                Align2::LEFT_CENTER,
                line,
                body_font(),
                Chat::Gray.rgb(),
            );
            row += LINE;
        }
    }
    if !card.chips.is_empty() {
        row += 8.0;
        let mut cx = x;
        for c in &card.chips {
            let w = chip_w(c);
            let pill =
                Rect::from_min_size(Pos2::new(cx.round(), row.round()), Vec2::new(w, CHIP_H));
            look::chamfer_fill(&q, pill, 5.0, look::color(theme::NIGHT));
            look::chamfer_line(
                &q,
                pill,
                5.0,
                Stroke::new(1.0_f32, look::alpha(c.icon_rgb, 0.8)),
            );
            draw_mono_centred(
                &q,
                orvale_core::glyphs::glyph(&c.icon),
                c.icon_rgb,
                Pos2::new(pill.left() + 9.0 + 7.0, pill.center().y),
                1.0,
            );
            look::paint_digits(
                &q,
                Pos2::new(pill.left() + 9.0 + 15.0 + 7.0, pill.center().y),
                Align2::LEFT_CENTER,
                &c.text,
                AMOUNT_SIZE,
                look::color(c.text_rgb),
            );
            cx += w + 6.0;
        }
    }

    // A light that sweeps across once, just after the card lands.
    let sweep = part(v.age, 0.3, 0.75);
    if sweep > 0.0 && sweep < 1.0 {
        let sx = r.left() - 40.0 + (r.width() + 80.0) * sweep;
        for (dx, a) in [(0.0_f32, 0.16_f32), (9.0, 0.08), (-9.0, 0.08)] {
            q.line_segment(
                [
                    Pos2::new(sx + dx + 14.0, r.top()),
                    Pos2::new(sx + dx - 14.0, r.bottom()),
                ],
                Stroke::new(9.0_f32, look::alpha(white, a)),
            );
        }
    }

    // Time left: a line along the bottom that drains towards the middle.
    let half = (r.width() * 0.5 - BEVEL - 6.0).max(0.0) * v.left;
    let bar = Rect::from_center_size(
        Pos2::new(r.center().x, r.bottom() - 6.5),
        Vec2::new(half * 2.0, 2.0),
    );
    q.rect_filled(bar, 0.0, look::color(accent));
}

/// A wash of `rgb` over `r`, strongest at the left and gone by two thirds across.
fn wash(p: &egui::Painter, r: Rect, rgb: [u8; 3], strength: f32) {
    let on = look::alpha(rgb, strength);
    let off = look::alpha(rgb, 0.0);
    let mid = r.left() + r.width() * 0.68;
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(r.left_top(), on);
    mesh.colored_vertex(Pos2::new(mid, r.top()), off);
    mesh.colored_vertex(Pos2::new(mid, r.bottom()), off);
    mesh.colored_vertex(r.left_bottom(), on);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    p.add(egui::Shape::mesh(mesh));
}

#[cfg(test)]
mod bench {
    use super::*;
    use egui::{Pos2 as P, RawInput, Vec2 as V};
    use std::time::Instant;

    /// Headless draw cost of the toast stack under a constant stream: a new toast every 0.4 seconds, the
    /// stack updated and drawn each frame, and tessellated as the window does. Prints the average per frame.
    /// Run: `cargo test --release -p terrane_app toast_draw_cost -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn toast_draw_cost() {
        let ctx = Context::default();
        crate::menu::look::apply(&ctx);
        let mut stack = Stack::default();
        let frames = 600;
        let (mut run, mut tess) = (0.0f64, 0.0f64);
        let mut max_visible = 0;
        for f in 0..frames + 10 {
            let now = f as f32 / 60.0;
            if f % 24 == 0 {
                let kind = notice::Kind::ALL[(f / 24) % notice::Kind::ALL.len()];
                let body = notice::wrap(
                    "A longer line that wraps under the title of the card.",
                    BODY_COLS,
                    BODY_LINES,
                );
                stack.push(
                    Card {
                        tag: kind.tag().into(),
                        text: format!("Level {f} reached"),
                        height: height(body.len(), false),
                        body,
                        icon: kind.glyph().into(),
                        accent: kind.colour().rgb(),
                        chips: Vec::new(),
                    },
                    now,
                );
            }
            stack.update(now);
            max_visible = max_visible.max(stack.visible());
            let input = RawInput {
                screen_rect: Some(egui::Rect::from_min_size(P::ZERO, V::new(1280.0, 800.0))),
                ..Default::default()
            };
            let t0 = Instant::now();
            let out = ctx.run_ui(input, |ui| show(ui.ctx(), &stack, now));
            let t1 = Instant::now();
            let _ = ctx.tessellate(out.shapes, out.pixels_per_point);
            let t2 = Instant::now();
            if f >= 10 {
                run += (t1 - t0).as_secs_f64();
                tess += (t2 - t1).as_secs_f64();
            }
        }
        assert!(max_visible <= terrane_core::toast::MAX_VISIBLE);
        println!(
            "toast_draw_cost stream: run {:.3} ms, tessellate {:.3} ms per frame, most visible {max_visible}",
            run * 1000.0 / frames as f64,
            tess * 1000.0 / frames as f64
        );
    }
}
