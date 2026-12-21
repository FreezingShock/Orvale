//! Label tooltips for UI controls: the creative tabs, the Pack's face buttons and its crafting button. They are drawn
//! with the item tooltips' pieces (the plate, the chat-palette tagged text, the pointer placement) so every hover in
//! the game reads as one kind (Nate, 10 Dec), but carry only what a control needs: a coloured title, a key hint, and
//! a line or two. The engine asks for them through `terrane_app::hud::LabelTips`, registered in `Builtin::new`.

use crate::hud_tip::tagged_galley;
use crate::hud_tip_bar::{tip_progress, tip_progress_height};
use egui::{pos2, vec2, Color32, Context, Id, LayerId, Order, Pos2, Rect, Stroke};
use orvale_core::theme;
use terrane_app::hud::{colour, display, LabelTip, LabelTips};
use terrane_app::menu::plate::tooltip_plate;
use terrane_app::menu::tooltip::{follow_pos, mix, pill, pill_width};

/// The game's label tooltips, as the engine HUD's source.
pub struct GameLabelTips;

/// The source the game hands the HUD at start.
pub static LABEL_TIPS: GameLabelTips = GameLabelTips;

impl LabelTips for GameLabelTips {
    fn label(&self, ctx: &Context, tip: &LabelTip, pointer: Pos2) {
        draw(ctx, tip, pointer);
    }
}

const PAD: f32 = 14.0;
const TITLE_SIZE: f32 = 18.0;
const LINE_SIZE: f32 = terrane_app::menu::tooltip::LINE_SIZE;
const LINE_GAP: f32 = 4.0;
const RULE_GAP: f32 = 8.0;
const MIN_W: f32 = 180.0;
const MAX_TEXT_W: f32 = 380.0;
const KEY_H: f32 = 20.0;
/// How far the tip sits from the pointer, as the item tooltips do.
const OFFSET: f32 = 18.0;

fn draw(ctx: &Context, tip: &LabelTip, pointer: Pos2) {
    let p = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::unique("label_tip")));
    let title = p.layout_no_wrap(
        tip.title.to_string(),
        display(TITLE_SIZE),
        colour(tip.title_rgb),
    );
    let key_w = tip.key.map_or(0.0, |k| pill_width(&p, k, false));
    let lines: Vec<_> = tip
        .lines
        .iter()
        .map(|l| match crate::hud_tip_bar::marked_cta(l) {
            Some(cta) => tagged_galley(
                &p,
                &format!("&e&l{}", crate::hud_tip_bar::cta_text(cta)),
                LINE_SIZE,
                MAX_TEXT_W,
                theme::FAINT,
            ),
            None => tagged_galley(&p, l, LINE_SIZE, MAX_TEXT_W, theme::FAINT),
        })
        .collect();
    let ctas: Vec<bool> = tip
        .lines
        .iter()
        .map(|l| crate::hud_tip_bar::marked_cta(l).is_some())
        .collect();
    let text_w = lines.iter().map(|g| g.size().x).fold(0.0, f32::max);
    let head_w = title.size().x + if key_w > 0.0 { key_w + 16.0 } else { 0.0 };
    let min_w = if tip.bar.is_some() {
        MIN_W + 80.0
    } else {
        MIN_W
    };
    let width = (head_w.max(text_w) + 2.0 * PAD).max(min_w);
    let lines_h: f32 = lines.iter().map(|g| g.size().y).sum::<f32>()
        + LINE_GAP * (lines.len().saturating_sub(1)) as f32;
    let head_h = title.size().y.max(KEY_H);
    let bar_h = tip.bar.as_ref().map_or(0.0, |b| tip_progress_height(b));
    let height = PAD + head_h + 2.0 * RULE_GAP + lines_h + bar_h + PAD;
    let at = follow_pos(
        ctx,
        Id::unique("label_tip_pos"),
        pointer,
        vec2(width, height),
        vec2(OFFSET, OFFSET),
    );
    let r = Rect::from_min_size(at, vec2(width, height));
    tooltip_plate(&p, r, 1.0, tip.accent, tip.accent);

    // The title in its own colour, with the key as a small pill at the right in the accent.
    let x = r.left() + PAD;
    let mut y = r.top() + PAD;
    let title_y = y + (head_h - title.size().y) / 2.0;
    p.galley(pos2(x, title_y), title, Color32::WHITE);
    if let Some(k) = tip.key {
        let kr = Rect::from_min_size(
            pos2(r.right() - PAD - key_w, y + (head_h - KEY_H) / 2.0),
            vec2(key_w, KEY_H),
        );
        pill(
            &p,
            kr,
            k,
            tip.accent,
            [0xFF, 0xFF, 0x55],
            mix(tip.accent, theme::SHADE, 0.75),
        );
    }
    y += head_h + RULE_GAP;
    // A rule in the accent, brightest at the left, fading toward the right edge.
    let x1 = r.right() - PAD;
    let steps = 12;
    for i in 0..steps {
        let t0 = i as f32 / steps as f32;
        let t1 = (i + 1) as f32 / steps as f32;
        p.line_segment(
            [pos2(x + (x1 - x) * t0, y), pos2(x + (x1 - x) * t1, y)],
            Stroke::new(
                1.0_f32,
                colour(tip.accent).gamma_multiply(0.8 * (1.0 - t0 * 0.85)),
            ),
        );
    }
    y += RULE_GAP;
    for (g, cta) in lines.into_iter().zip(ctas) {
        let h = g.size().y;
        if cta {
            // The shared CTA row: bold yellow, centred (see `hud_tip_bar::draw_cta`).
            let text = g.text().trim_end_matches('!').to_owned();
            crate::hud_tip_bar::draw_cta(&p, (x + x1) / 2.0, y + h / 2.0, &text, 1.0);
        } else {
            p.galley(pos2(x, y), g, Color32::WHITE);
        }
        y += h + LINE_GAP;
    }
    if let Some(bar) = &tip.bar {
        // A stable id: the bar's animation is keyed on it.
        #[allow(deprecated)]
        let id = Id::new(("label_tip_bar", tip.title));
        tip_progress(&p, ctx, id, pos2(x, y - LINE_GAP), x1 - x, bar);
    }
}
