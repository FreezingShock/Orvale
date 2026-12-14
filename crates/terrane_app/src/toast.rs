//! Toasts: the short notices at the top of the screen. They wear the mode toast's look from `switcher.rs`
//! (Mode toast, #130), in the plate style (`docs/game/PLATE_STYLE.md`): a dark plate with cut corners and a
//! shadow, a lined border with a gold inner line, a gold diamond between the tag and the text, and Marcellus
//! type. The rules (how many show, how each enters, leaves and closes the gap) are in `terrane_core::toast`,
//! and the call is in `docs/game/TOASTS.md`.
use crate::menu::look::{self, body_font, display_font};
use crate::menu::plate;
use crate::menu::sprite::draw_mono;
use crate::menu::tooltip::AMOUNT_SIZE;
use egui::{Align2, Color32, Context, Id, LayerId, Order, Pos2, Rect, Shape, Stroke, Vec2};
use orvale_core::theme::{self, Rgb};
use terrane_core::toast::{Stack, Tone, View};

/// Top of the first toast, from the top of the screen. The same height as the mode toast.
const TOP: f32 = 58.0;
/// Height of one toast, in points. The mode toast's height.
const H: f32 = 46.0;
/// Gap between two toasts, in points.
const GAP: f32 = 8.0;
/// How far a toast drops in as it enters, in points. The mode toast drops 10.
const DROP: f32 = 10.0;
/// Padding inside a toast, at the left and right, in points. The mode toast's.
const PAD: f32 = 26.0;
/// Gap either side of the gold diamond, in points. The mode toast's.
const SEP: f32 = 14.0;
/// A chip's icon width, and the gap before each chip.
const CHIP_ICON: f32 = 14.0;
const CHIP_GAP: f32 = 14.0;
/// The line that says a longer breakdown is in the chat.
const DETAIL: &str = "details in chat";

/// Under this height in points the stack shows two toasts, not three.
const SHORT_SCREEN: f32 = 800.0;

/// Draw the stack for this frame at `now`, centred at the top of the screen.
pub fn show(ctx: &Context, stack: &Stack, now: f32) {
    if stack.is_empty() {
        return;
    }
    let screen = ctx.content_rect();
    let painter = ctx.layer_painter(LayerId::new(Order::Foreground, Id::unique("toasts")));
    let views = stack.views(now);
    // On a short window the full stack would cover the creature nameplates: show the newest two, the older ones
    // fading out as they glide up.
    let cap = (screen.height() < SHORT_SCREEN).then_some(2.0_f32);
    let last = views.iter().map(|v| v.slot).fold(0.0_f32, f32::max);
    for mut view in views {
        if let Some(cap) = cap {
            view.alpha *= (view.slot - (last - cap)).clamp(0.0, 1.0);
        }
        draw_one(&painter, screen, view);
    }
}

/// The diamond's colour and the tag's colour. Warnings use Cream for the tag, because Rose text on the plate
/// does not reach 4.5 to 1.
fn accent(tone: Tone) -> (Rgb, Rgb) {
    match tone {
        Tone::Plain => (theme::EMBER, theme::EMBER),
        Tone::Gain => (theme::GLOW, theme::GLOW),
        Tone::Warn => (theme::ROSE, theme::CREAM),
        Tone::Tinted(c) => (c, c),
        // A rare find wears the light purple of luck (chat code d).
        Tone::Rare => ([0xFF, 0x55, 0xFF], [0xFF, 0x55, 0xFF]),
    }
}

fn draw_one(p: &egui::Painter, screen: Rect, v: View) {
    if v.alpha <= 0.0 {
        return;
    }
    let t = v.toast;
    let a = v.alpha;
    let tag_font = display_font(theme::SIZE_LABEL);
    let text_font = display_font(theme::SIZE_HEADING);
    let tag_w = plate::measure(p, &t.tag, tag_font.clone());
    let text_w = plate::measure(p, &t.text, text_font.clone());
    let detail_w = if t.has_detail {
        SEP + plate::measure(p, DETAIL, body_font(13.0))
    } else {
        0.0
    };
    let chip_font =
        |t: &str| look::digit_runs_width(p, &[(t.to_string(), Color32::WHITE)], AMOUNT_SIZE);
    let chips_w: f32 = t
        .chips
        .iter()
        .map(|c| CHIP_GAP + CHIP_ICON + 3.0 + chip_font(&c.text))
        .sum();
    let width = PAD + tag_w + SEP + text_w + chips_w + detail_w + PAD;
    // The mode toast's entrance: it drops into place while it fades in.
    let top = screen.top() + TOP - v.slide * DROP + v.slot * (H + GAP);
    let r = Rect::from_min_size(
        Pos2::new(screen.center().x - width * 0.5, top),
        Vec2::new(width, H),
    );
    let (mark, tag) = accent(t.tone);
    let c = theme::PANEL_CHAMFER;

    // The mode toast's layers: a shadow, the plate, the outline, then the gold inner line.
    look::chamfer_fill(
        p,
        r.translate(Vec2::new(0.0, 4.0)),
        c,
        look::alpha(theme::SHADE, 0.5 * a),
    );
    look::chamfer_fill(p, r, c, look::alpha(theme::NIGHT, 0.92 * a));
    look::chamfer_line(
        p,
        r,
        c,
        Stroke::new(1.0_f32, look::alpha(theme::STROKE, 0.8 * a)),
    );
    look::chamfer_line(
        p,
        r.shrink(theme::PANEL_FRAME_INSET),
        c * 0.6,
        Stroke::new(1.0_f32, look::alpha(theme::EMBER, 0.45 * a)),
    );

    let cy = r.center().y;
    let x_tag = r.left() + PAD;
    plate::text(
        p,
        Pos2::new(x_tag, cy),
        Align2::LEFT_CENTER,
        &t.tag,
        tag_font,
        tag,
        a,
    );
    // A small gold diamond between the tag and the text.
    let dx = x_tag + tag_w + SEP * 0.5;
    p.add(Shape::convex_polygon(
        vec![
            Pos2::new(dx, cy - 3.5),
            Pos2::new(dx + 3.5, cy),
            Pos2::new(dx, cy + 3.5),
            Pos2::new(dx - 3.5, cy),
        ],
        look::alpha(mark, a),
        Stroke::NONE,
    ));
    plate::text(
        p,
        Pos2::new(x_tag + tag_w + SEP, cy),
        Align2::LEFT_CENTER,
        &t.text,
        text_font,
        theme::CREAM,
        a,
    );
    let mut cx = x_tag + tag_w + SEP + text_w;
    for c in &t.chips {
        cx += CHIP_GAP;
        // The icon fades into the plate as the toast does.
        let night = theme::NIGHT;
        let rgb = [0, 1, 2].map(|i| {
            (night[i] as f32 + (c.icon_rgb[i] as f32 - night[i] as f32) * a).round() as u8
        });
        draw_mono(
            p,
            orvale_core::glyphs::glyph(&c.icon),
            rgb,
            Pos2::new(cx, cy - CHIP_ICON * 0.5),
            1.0,
        );
        cx += CHIP_ICON + 3.0;
        let col = Color32::from_rgba_unmultiplied(
            c.text_rgb[0],
            c.text_rgb[1],
            c.text_rgb[2],
            (255.0 * a) as u8,
        );
        let runs = [(c.text.clone(), col)];
        let dark = [(
            c.text.clone(),
            Color32::from_rgba_unmultiplied(0, 0, 0, (160.0 * a) as u8),
        )];
        look::paint_digit_runs(
            p,
            Pos2::new(cx + 1.0, cy + 1.0 - 2.0),
            &dark,
            AMOUNT_SIZE,
            None,
        );
        look::paint_digit_runs(p, Pos2::new(cx, cy - 2.0), &runs, AMOUNT_SIZE, None);
        cx += chip_font(&c.text);
    }
    if t.has_detail {
        plate::text(
            p,
            Pos2::new(r.right() - PAD, cy),
            Align2::RIGHT_CENTER,
            DETAIL,
            body_font(13.0),
            theme::FAINT,
            a,
        );
    }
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
                let tone = [Tone::Plain, Tone::Gain, Tone::Warn][(f / 24) % 3];
                stack.push("LEVEL UP", "Level 4 reached", tone, f % 48 == 0, now);
            }
            stack.update(now);
            max_visible = max_visible.max(stack.visible());
            let input = RawInput {
                screen_rect: Some(egui::Rect::from_min_size(P::ZERO, V::new(1280.0, 720.0))),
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
