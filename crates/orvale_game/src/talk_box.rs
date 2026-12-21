//! The talk box (20 Dec 2026, Nate): a villager's words and three numbered choices, low in the middle of the screen
//! above the hotbar. Built on the shared tooltip plate, pill and rule (docs/kb/PATTERNS.md), in the Orvale look:
//! Marcellus name in ember, cream words typing out, gold key pills.
//!
//! The rules live in `orvale_core::villagers::dialogue`; this only draws `Hud::talk`.
use egui::{pos2, vec2, Align2, Context, FontId, Id, LayerId, Order, Rect, Stroke};
use orvale_core::theme;
use orvale_core::villagers::dialogue::{Choice, Talk};
use terrane_app::hud::{colour, display};
use terrane_app::menu::look::alpha;
use terrane_app::menu::plate::{diamond, tooltip_plate};
use terrane_app::menu::tooltip::{pill, rule};

const WIDTH: f32 = 560.0;
/// Space kept under the box for the hotbar and the health row.
const ABOVE_BOTTOM: f32 = 150.0;
const PAD: f32 = 18.0;
const BODY: f32 = 18.0;
const CHOICE: f32 = 16.0;
const ROW: f32 = 28.0;

/// The glyph and colour before a choice: the Quests tile's glyph in gold for a quest (and the story's questline, in
/// light purple), the bag in aqua when the shop will open. Plain talk and goodbye have none.
fn choice_glyph(c: Choice, shop: bool) -> Option<(&'static str, theme::Rgb)> {
    use orvale_core::chat_palette::Chat;
    let quests = orvale_core::glyphs::tile_code("quests")?;
    match c {
        Choice::Ask | Choice::HandIn => Some((quests, Chat::Gold.rgb())),
        Choice::Story => Some((quests, Chat::LightPurple.rgb())),
        Choice::Shop if shop => Some(("E05E", Chat::Aqua.rgb())),
        _ => None,
    }
}

/// Width and height of the speaker's portrait tab beside the box.
const PIC: f32 = 76.0;

/// The speaker's head and shoulders in a small bevelled tab, hung off the box's left edge. It breathes slowly, and
/// bobs a pixel in time with the typing while they speak, so the box has someone in it.
fn portrait(p: &egui::Painter, box_rect: Rect, t: &Talk, fade: f32) {
    use orvale_core::villagers::look::{portrait, tunic, VillagerKey};
    let key = VillagerKey {
        job: t.job,
        face: t.face % orvale_core::villagers::look::FACES.len() as u8,
    };
    let pic = portrait(key);
    let tab = Rect::from_min_size(
        pos2((box_rect.left() - PIC - 8.0).max(8.0), box_rect.top()),
        vec2(PIC, PIC),
    );
    let tint = tunic(t.job);
    let mix = |a: theme::Rgb, b: theme::Rgb, k: f32| -> theme::Rgb {
        let f = |i: usize| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * k) as u8;
        [f(0), f(1), f(2)]
    };
    tooltip_plate(p, tab, fade, mix(theme::EMBER, tint, 0.35), theme::STROKE);
    let inner = tab.shrink(6.0);
    let cell = (inner.width() / pic.w as f32)
        .min(inner.height() / pic.h as f32)
        .floor()
        .max(1.0);
    let size = vec2(cell * pic.w as f32, cell * pic.h as f32);
    // Breathing: a pixel's rise every few seconds; speaking: a quick nod with each few letters typed.
    let breathe = if (t.age * 0.9).sin() > 0.92 {
        -1.0
    } else {
        0.0
    };
    let talk = if t.speaking() && (t.age * 11.0).sin() > 0.3 {
        -1.0
    } else {
        0.0
    };
    let o = pos2(
        inner.center().x - size.x / 2.0,
        inner.bottom() - size.y + breathe + talk,
    )
    .round();
    let clip = p.with_clip_rect(inner.expand(1.0));
    for row in 0..pic.h {
        for col in 0..pic.w {
            if let Some(rgb) = pic.px[row * pic.w + col] {
                let c = Rect::from_min_size(
                    o + vec2(col as f32 * cell, row as f32 * cell),
                    vec2(cell, cell),
                );
                clip.rect_filled(c, 0.0, alpha(rgb, fade));
            }
        }
    }
}

/// A colour faded toward the box's night fill (the glyph painter takes a plain colour, not an alpha).
fn dim(c: theme::Rgb, a: f32) -> theme::Rgb {
    let n = theme::NIGHT;
    let f = |i: usize| (n[i] as f32 + (c[i] as f32 - n[i] as f32) * a.clamp(0.0, 1.0)) as u8;
    [f(0), f(1), f(2)]
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// Draws the open conversation.
pub fn show(ctx: &Context, t: &Talk) {
    let screen = ctx.content_rect();
    let p = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("talk_box")));
    let open = ease(t.age / terrane_ui::motion::BASE);
    let fade = open;
    let width = WIDTH.min(screen.width() - 32.0);
    let inner = width - PAD * 2.0;

    // Words: the whole page sets the height, so the box does not grow as it types.
    let full = p.layout(
        t.page_text().to_string(),
        FontId::proportional(BODY),
        colour(theme::CREAM),
        inner,
    );
    let shown = p.layout(
        t.visible().to_string(),
        FontId::proportional(BODY),
        alpha(theme::CREAM, fade),
        inner,
    );
    let text_h = full.size().y.max(BODY * 1.3);
    let choices_h = if t.leaving() { 0.0 } else { ROW * 3.0 + 10.0 };
    let height = PAD + 26.0 + 12.0 + text_h + 14.0 + choices_h + PAD;
    let bottom = screen.bottom() - ABOVE_BOTTOM + (1.0 - open) * 14.0;
    let r = Rect::from_min_size(
        pos2(screen.center().x - width * 0.5, bottom - height),
        vec2(width, height),
    );
    tooltip_plate(&p, r, fade, theme::EMBER, theme::STROKE);
    portrait(&p, r, t, fade);

    // Name and trade.
    let mut y = r.top() + PAD;
    let x = r.left() + PAD;
    let name = p.layout_no_wrap(t.name.clone(), display(22.0), alpha(theme::EMBER, fade));
    let name_w = name.size().x;
    p.galley(pos2(x, y), name, colour(theme::EMBER));
    let role = match t.role {
        Some(orvale_core::villagers::garden::Role::Quest(_)) => "Quest giver",
        Some(orvale_core::villagers::garden::Role::Story) => "Keeper of the Garden",
        Some(orvale_core::villagers::garden::Role::Stall) => "Market stall",
        _ => t.job.name(),
    };
    p.text(
        pos2(x + name_w + 10.0, y + 15.0),
        Align2::LEFT_CENTER,
        role,
        FontId::proportional(14.0),
        alpha(theme::MUTED, fade * 0.9),
    );
    let (page, pages) = t.page_of();
    if pages > 1 {
        p.text(
            pos2(r.right() - PAD, y + 15.0),
            Align2::RIGHT_CENTER,
            format!("{page}/{pages}"),
            FontId::proportional(13.0),
            alpha(theme::FAINT, fade * 0.8),
        );
    }
    y += 30.0;
    rule(&p, x, y, inner, alpha(theme::RULE, fade));
    y += 12.0;

    // The words, typing out.
    p.galley(pos2(x, y), shown, colour(theme::CREAM));
    y += text_h + 14.0;

    // A Shift hint while there is more to read; it pulses gently.
    let typing = t.visible().len() < t.page_text().len();
    if typing || t.more() {
        let pulse = 0.55 + 0.35 * (t.age * 4.0).sin();
        let hint = if typing { "Shift  skip" } else { "Shift  next" };
        p.text(
            pos2(
                r.right() - PAD,
                r.bottom() - PAD + 2.0 - if t.leaving() { 0.0 } else { choices_h },
            ),
            Align2::RIGHT_BOTTOM,
            hint,
            FontId::proportional(13.0),
            alpha(theme::GLOW, fade * pulse),
        );
    }
    if t.leaving() {
        return;
    }

    // The three choices: a gold key pill, then the words. Dim until the last page has typed.
    let ready = t.ready();
    let live = if ready { 1.0 } else { 0.35 };
    for (i, (choice, label)) in t.choices.iter().enumerate() {
        let row_y = y + i as f32 * ROW;
        // Each row rises in a little after the one before when the choices come up.
        let flash = t
            .picked
            .filter(|(k, _)| *k == i)
            .map_or(0.0, |(_, s)| (1.0 - s / 0.35).max(0.0));
        if flash > 0.0 {
            let band =
                Rect::from_min_size(pos2(x - 6.0, row_y - 2.0), vec2(inner + 12.0, ROW - 2.0));
            p.rect_filled(band, 0.0, alpha(theme::EMBER, 0.18 * flash * fade));
        }
        let key = Rect::from_min_size(pos2(x, row_y + 2.0), vec2(22.0, 20.0));
        pill(
            &p,
            key,
            &(i + 1).to_string(),
            theme::EMBER,
            theme::NIGHT,
            theme::EMBER_PRESSED,
        );
        // A coloured glyph before a choice that gives a quest or opens a menu (Nate, 20 Dec).
        let mut text_x = key.right() + 10.0;
        if let Some((code, hue)) = choice_glyph(*choice, t.shop_open) {
            let g = orvale_core::glyphs::glyph(code);
            let at = pos2(text_x + 9.0, key.center().y);
            terrane_app::menu::sprite::draw_mono_centred(&p, g, dim(hue, fade * live), at, 1.0);
            text_x += 24.0;
        }
        p.text(
            pos2(text_x, key.center().y),
            Align2::LEFT_CENTER,
            label,
            FontId::proportional(CHOICE),
            alpha(theme::CREAM, fade * live),
        );
        if i < 2 {
            let ry = row_y + ROW - 2.0;
            p.line_segment(
                [pos2(key.right() + 10.0, ry), pos2(x + inner, ry)],
                Stroke::new(1.0, alpha(theme::RULE, fade * 0.35)),
            );
        }
    }
    // A small diamond by the name marks a villager with a quest waiting to be handed in.
    if t.choices[0].0 == Choice::HandIn {
        diamond(
            &p,
            pos2(r.left() + PAD - 9.0, r.top() + PAD + 13.0),
            3.5,
            alpha(theme::GLOW, fade),
        );
    }
}
