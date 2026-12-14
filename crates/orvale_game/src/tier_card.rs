//! The collection level-up card, on Orvale's side: a plate at the top middle of the screen that winds up, unfolds,
//! fills the new tier's pip and lists what the tier grants (permanent buffs, then recipes as an item slot and a
//! name). The rules and timings are in `orvale_core::tier_card`. The engine calls the `Game` hooks and draws the card
//! in the chat's egui pass through `tier_card_ui`, the way it does the biome card.
use std::cell::RefCell;

use egui::{Align2, Context, Id, LayerId, Order, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2};
use orvale_core::chat_palette::Chat;
use orvale_core::gameplay::{rarity, recipe};
use orvale_core::tier_card::{self as rules, Queue, Timeline, Unlock};
use orvale_core::{glyphs, theme, theme::Rgb};
use terrane_app::menu::{look, plate, sprite};

/// Top of the plate, from the top of the screen: under the season pill.
const TOP: f32 = 64.0;
/// Width of the plate, in points.
const W: f32 = 400.0;
const PAD: f32 = 20.0;
/// Heights of the parts, in points.
const HEAD_H: f32 = 34.0;
const ITEM_H: f32 = 58.0;
const PIPS_H: f32 = 26.0;
const LABEL_H: f32 = 26.0;
const ROW_H: f32 = 36.0;
const FOOT_H: f32 = 36.0;
const SLOT: f32 = 44.0;
const ROW_SLOT: f32 = 30.0;

/// The card's queue behind a cell, so drawing can advance it.
#[derive(Default)]
pub struct TierCard {
    queue: RefCell<Queue>,
    /// The creature of the last Bestiary card answered, so the book key opens its page.
    last_beast: std::cell::Cell<Option<orvale_core::creatures::Kind>>,
}

impl TierCard {
    /// A tier of a collection was claimed.
    pub fn tier_up(&mut self, key: &str, tier: u32, now: f32) {
        if let Some(u) = Unlock::for_tier(key, tier) {
            self.queue.get_mut().push(u, now);
        }
    }

    /// A creature reached a Bestiary tier: the same card, with its glyph and the tier's bonuses.
    pub fn beast_up(&mut self, kind: orvale_core::creatures::Kind, tier: u32, now: f32) {
        if let Some(u) = Unlock::for_beast(kind, tier) {
            self.queue.get_mut().push(u, now);
        }
    }

    /// The creature of the Bestiary card the book key last answered (None for a collection card).
    pub fn last_beast(&self) -> Option<orvale_core::creatures::Kind> {
        self.last_beast.get()
    }

    /// True while a card is on screen at all, armed or not. Toasts stay hidden then.
    pub fn showing(&self, now: f32) -> bool {
        self.queue.borrow().live(now).is_some()
    }

    /// True while an armed card is on screen, so the next click or the Collections key answers it.
    pub fn answerable(&self, now: f32) -> bool {
        self.queue.borrow().answerable(now)
    }

    /// Dismisses the card. True when there was one.
    pub fn dismiss(&mut self, now: f32) -> bool {
        let beast = self
            .queue
            .borrow()
            .live(now)
            .and_then(|(l, _)| l.unlock.beast);
        self.last_beast.set(beast);
        self.queue.get_mut().dismiss(now)
    }

    /// Capture presets: `tier_card` (settled), `tier_card_wind` (the light line), `tier_card_open` (burst and
    /// unfolding), `tier_card_rows` (rows arriving), `tier_card_exit` (leaving), `tier_card_iron` (a second item).
    pub fn preset(&mut self, name: &str, now: f32) {
        let base = name.split('+').next().unwrap_or(name);
        let (key, tier, age) = match base {
            "tier_card" => ("cobble", 3, 3.5),
            "tier_card_wind" => ("cobble", 3, 0.2),
            "tier_card_open" => ("cobble", 3, 0.5),
            "tier_card_rows" => ("cobble", 3, 1.15),
            "tier_card_exit" => ("cobble", 3, rules::HOLD + 0.2),
            "tier_card_iron" => ("orvale:iron_bars", 4, 3.5),
            "tier_card_beast" => {
                // A Bestiary tier: the Zombie's tier IV, settled.
                if let Some(u) = Unlock::for_beast(orvale_core::creatures::Kind::Zombie, 4) {
                    self.queue.get_mut().set_preset(u, now, 3.5);
                }
                return;
            }
            _ => return,
        };
        if let Some(u) = Unlock::for_tier(key, tier) {
            self.queue.get_mut().set_preset(u, now, age);
        }
    }

    /// Draws the card at `now`, if one is on screen. `hub_key` is the label of the Hearthbook key.
    pub fn ui(&self, ctx: &Context, now: f32, hub_key: &str) {
        self.queue.borrow_mut().step(now);
        let q = self.queue.borrow();
        let Some((live, t)) = q.live(now) else { return };
        ctx.request_repaint();
        let age = now - live.started;
        let painter = ctx.layer_painter(LayerId::new(Order::Foreground, Id::unique("tier-card")));
        draw(
            &painter,
            ctx.content_rect(),
            &live.unlock,
            t,
            age,
            q.answerable(now),
            hub_key,
        );
    }
}

/// The plate's full height for a card.
fn full_height(u: &Unlock) -> f32 {
    let mut h = HEAD_H + ITEM_H + PIPS_H + 10.0;
    if !u.buffs.is_empty() {
        h += LABEL_H + u.buffs.len() as f32 * ROW_H;
    }
    if !u.recipes.is_empty() {
        h += LABEL_H + u.recipes.len() as f32 * ROW_H;
    }
    h + FOOT_H + 14.0
}

fn glyph_named(name: &str) -> &'static glyphs::Glyph {
    glyphs::GLYPHS
        .iter()
        .find(|(_, n, _)| *n == name)
        .map_or(&glyphs::GLYPHS[0].2, |(_, _, g)| g)
}

fn lerp(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    [f(a[0], b[0]), f(a[1], b[1]), f(a[2], b[2])]
}

fn draw(p: &Painter, screen: Rect, u: &Unlock, t: Timeline, age: f32, armed: bool, hub_key: &str) {
    let accent = u.accent();
    let a = t.alpha;
    let cx = screen.center().x;
    let lift = -14.0 * t.lift;
    let top = screen.top() + TOP + lift;
    let full = full_height(u);
    let h = (full * t.open).max(2.0);
    let r = Rect::from_min_size(Pos2::new(cx - W * 0.5, top), Vec2::new(W, h));
    let opened = t.open > 0.02;

    // The wind-up: a light line grows from the middle, and stays as the plate's top rule.
    let line_w = W * t.line;
    if !opened {
        let ln = Rect::from_center_size(Pos2::new(cx, top + 1.0), Vec2::new(line_w, 2.0));
        p.rect_filled(
            ln.expand2(Vec2::new(0.0, 3.0)),
            1.0,
            look::alpha(accent, 0.18 * a),
        );
        p.rect_filled(ln, 0.0, look::alpha(lerp(accent, [255, 255, 255], 0.6), a));
    }

    if opened {
        // A soft halo: three rings that thin out, brightest as the plate opens.
        for (i, k) in [(1.0, 0.16), (2.0, 0.09), (3.5, 0.04)]
            .into_iter()
            .enumerate()
        {
            let _ = i;
            let g = r.expand(k.0 * 2.0);
            look::chamfer_line(
                p,
                g,
                plate::BEVEL + k.0 * 2.0,
                Stroke::new(2.0_f32, look::alpha(accent, k.1 * t.glow * a)),
            );
        }
        look::chamfer_fill(
            p,
            r.translate(Vec2::new(0.0, 5.0)),
            plate::BEVEL,
            look::alpha(theme::SHADE, 0.5 * a),
        );
        plate::fill_bevel(p, r, plate::BEVEL, look::alpha(theme::NIGHT, 0.95 * a));
        // A faint wash of the accent fading down from the top edge.
        let mut wash = egui::Mesh::default();
        let wh = r.height().min(70.0);
        let (c0, c1) = (look::alpha(accent, 0.16 * a), look::alpha(accent, 0.0));
        wash.colored_vertex(Pos2::new(r.left() + 2.0, r.top() + 2.0), c0);
        wash.colored_vertex(Pos2::new(r.right() - 2.0, r.top() + 2.0), c0);
        wash.colored_vertex(Pos2::new(r.right() - 2.0, r.top() + wh), c1);
        wash.colored_vertex(Pos2::new(r.left() + 2.0, r.top() + wh), c1);
        wash.add_triangle(0, 1, 2);
        wash.add_triangle(0, 2, 3);
        p.add(egui::Shape::mesh(wash));
        plate::stroke_bevel(p, r, plate::BEVEL, look::alpha(accent, 0.95 * a));
        p.rect_stroke(
            r.shrink(plate::LINE_INSET),
            0.0,
            Stroke::new(
                1.0_f32,
                look::alpha(lerp(accent, theme::EMBER, 0.5), 0.4 * a),
            ),
            StrokeKind::Inside,
        );
        // The top rule glows brighter than the border for the first moments.
        let rule = Rect::from_min_size(
            Pos2::new(r.left() + 10.0, r.top()),
            Vec2::new(W - 20.0, 2.0),
        );
        p.rect_filled(
            rule,
            0.0,
            look::alpha(
                lerp(accent, [255, 255, 255], 0.55),
                (0.35 + 0.65 * t.glow) * a,
            ),
        );
    }

    if opened {
        let cp = p.with_clip_rect(r.shrink(2.0));
        content(&cp, r, u, t, age, armed, hub_key, accent);
    }

    // The burst: pixel sparks fan out and up from the top rule, then fall.
    let cols = [
        accent,
        theme::GLOW,
        theme::CREAM,
        lerp(accent, [255, 255, 255], 0.5),
    ];
    for i in 0..rules::SPARKS {
        if let Some((off, size, o)) = rules::spark(i, age) {
            let at = Pos2::new(cx + off[0], top + off[1]);
            p.rect_filled(
                Rect::from_center_size(at, Vec2::splat(size)),
                0.0,
                look::alpha(cols[i % 4], o * a),
            );
        }
    }
    // Embers drift up off the lower edge while it holds.
    if opened {
        for i in 0..9 {
            if let Some((x, rise, o)) = rules::ember(i, 9, age) {
                // They climb from under the plate and fade out at its lower edge.
                let at = Pos2::new(
                    r.left() + 14.0 + x * (W - 28.0),
                    r.bottom() + 30.0 - rise * 0.65,
                );
                p.rect_filled(
                    Rect::from_center_size(at, Vec2::splat(2.0)),
                    0.0,
                    look::alpha(cols[(i + 1) % 4], o * a * t.open.min(1.0)),
                );
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn content(
    p: &Painter,
    r: Rect,
    u: &Unlock,
    t: Timeline,
    age: f32,
    armed: bool,
    hub_key: &str,
    accent: Rgb,
) {
    let a = t.alpha;
    let tt = t.title;
    let cx = r.center().x;
    let mut y = r.top() + 6.0;

    // Header: the label between two diamonds, which spread as it appears.
    let label = if u.beast.is_some() {
        "BESTIARY TIER UP"
    } else {
        "COLLECTION LEVEL UP"
    };
    let lf = look::display_font(14.0);
    let lw = plate::measure(p, label, lf.clone());
    let hy = y + HEAD_H * 0.5 + 1.0;
    plate::text(
        p,
        Pos2::new(cx, hy),
        Align2::CENTER_CENTER,
        label,
        lf,
        accent,
        a * tt,
    );
    let spread = 14.0 + 10.0 * (1.0 - tt);
    for s in [-1.0_f32, 1.0] {
        plate::diamond(
            p,
            Pos2::new(cx + s * (lw * 0.5 + spread), hy),
            3.5,
            look::alpha(accent, a * tt),
        );
    }
    y += HEAD_H;

    // The item: its slot, its name, and the big tier numeral.
    let slot = Rect::from_min_size(
        Pos2::new(r.left() + PAD, y + (ITEM_H - SLOT) * 0.5),
        Vec2::splat(SLOT),
    );
    let slide = (1.0 - tt) * -12.0;
    let slot = slot.translate(Vec2::new(slide, 0.0));
    plate::fill_bevel(
        p,
        slot,
        4.0,
        look::alpha(lerp(accent, theme::SHADE, 0.82), a * tt),
    );
    plate::stroke_bevel(p, slot, 4.0, look::alpha(accent, a * tt));
    let icon = slot.shrink(7.0);
    if let Some(kind) = u.beast {
        // A creature's card shows its Bestiary glyph in its own colour.
        let e = orvale_core::gameplay::bestiary::entry(kind);
        if let Some(code) = glyphs::bestiary_code(e.sprite) {
            let mut q = p.clone();
            q.multiply_opacity(a * tt);
            sprite::draw_mono_centred(&q, glyphs::glyph(code), e.colour.rgb(), icon.center(), 2.0);
        }
    } else {
        let stack = orvale_core::hub::viewer::stack_of(u.item);
        // `paint_icon` takes no tint, so the icon waits until the slot is mostly in.
        if a * tt > 0.55 {
            terrane_app::hud::model::paint_icon(&p.with_clip_rect(r), icon, &stack);
        }
    }
    plate::text(
        p,
        Pos2::new(slot.right() + 14.0, y + ITEM_H * 0.5 - 8.0),
        Align2::LEFT_CENTER,
        u.name,
        look::display_font(24.0),
        theme::CREAM,
        a * tt,
    );
    plate::text(
        p,
        Pos2::new(slot.right() + 14.0, y + ITEM_H * 0.5 + 15.0),
        Align2::LEFT_CENTER,
        &format!("Tier {} of {}", u.tier, u.of),
        look::body_font(13.0),
        theme::FAINT,
        a * tt,
    );
    // The numeral lands with a little drop and scale.
    let nf = look::display_font(36.0 + 8.0 * (1.0 - t.pips));
    plate::text(
        p,
        Pos2::new(
            r.right() - PAD,
            y + ITEM_H * 0.5 - 2.0 - 6.0 * (1.0 - t.pips),
        ),
        Align2::RIGHT_CENTER,
        rules::roman(u.tier),
        nf,
        lerp(accent, [255, 255, 255], 0.25 * (1.0 - t.pips)),
        a * t.pips,
    );
    y += ITEM_H;

    // The pips: filled ones in the accent, the new one last, with a flash as it lights.
    let n = u.of as usize;
    let (pw, pg) = (30.0, 6.0);
    let total = n as f32 * pw + (n as f32 - 1.0) * pg;
    let x0 = cx - total * 0.5;
    for i in 0..n {
        let rect = Rect::from_min_size(
            Pos2::new(x0 + i as f32 * (pw + pg), y + 8.0),
            Vec2::new(pw, 8.0),
        );
        let done = (i as u32) < u.tier;
        let newest = (i as u32 + 1) == u.tier;
        // Earlier pips fill left to right as `pips` runs; the new one waits for the end.
        let reach = t.pips * (u.tier as f32);
        let on = done && reach > i as f32 + if newest { 0.6 } else { 0.0 };
        let fill = if on {
            accent
        } else {
            lerp(theme::NIGHT, theme::STROKE, 0.25)
        };
        p.rect_filled(rect, 0.0, look::alpha(fill, a));
        p.rect_stroke(
            rect,
            0.0,
            Stroke::new(
                1.0_f32,
                look::alpha(
                    if on {
                        lerp(accent, [255, 255, 255], 0.5)
                    } else {
                        theme::STROKE
                    },
                    0.8 * a,
                ),
            ),
            StrokeKind::Inside,
        );
        if newest && on {
            let k = ((reach - i as f32 - 0.6) / 0.4).clamp(0.0, 1.0);
            p.rect_filled(
                rect.expand(2.0 + 8.0 * (1.0 - k)),
                0.0,
                look::alpha(accent, 0.35 * (1.0 - k) * a),
            );
            p.rect_filled(
                rect,
                0.0,
                look::alpha([255, 255, 255], 0.55 * (1.0 - k) * a),
            );
        }
    }
    y += PIPS_H;

    // A rule, then the rewards.
    p.rect_filled(
        Rect::from_min_size(
            Pos2::new(r.left() + PAD, y + 4.0),
            Vec2::new(W - 2.0 * PAD, 1.0),
        ),
        0.0,
        look::alpha(accent, 0.35 * a * tt),
    );
    y += 10.0;
    let mut idx = 0usize;
    if !u.buffs.is_empty() {
        let k = rules::row_in(age, idx);
        plate::text(
            p,
            Pos2::new(r.left() + PAD, y + LABEL_H * 0.5 + 2.0),
            Align2::LEFT_CENTER,
            &match u.beast {
                Some(k) => format!("BONUSES AGAINST {}S", k.name().to_uppercase()),
                None => "PERMANENT BUFFS".to_string(),
            },
            look::display_font(12.0),
            Chat::Green.rgb(),
            a * k,
        );
        y += LABEL_H;
        for b in &u.buffs {
            let k = rules::row_in(age, idx);
            idx += 1;
            let off = (1.0 - k) * 16.0;
            let x = r.left() + PAD + off;
            let mid = y + ROW_H * 0.5;
            let g = glyph_named(b.icon);
            // A flash on the row as it lands, in the buff's colour.
            let flash = (1.0 - ((age - rules::row_start(idx - 1)) / 0.5).clamp(0.0, 1.0)).powi(2);
            if flash > 0.0 && k > 0.0 {
                p.rect_filled(
                    Rect::from_min_size(
                        Pos2::new(r.left() + 6.0, y + 2.0),
                        Vec2::new(W - 12.0, ROW_H - 4.0),
                    ),
                    0.0,
                    look::alpha(b.colour, 0.16 * flash * a),
                );
            }
            // The glyph has no fade of its own, so it waits until its row is mostly in.
            if a * k > 0.6 {
                sprite::draw_mono(p, &g[..], b.colour, Pos2::new(x, mid - 14.0), 2.0);
            }
            let nx = x + 28.0 + 12.0;
            let nr = plate::text(
                p,
                Pos2::new(nx, mid),
                Align2::LEFT_CENTER,
                b.name,
                look::body_font(17.0),
                b.colour,
                a * k,
            );
            // The value counts up as the row lands.
            let shown = (b.amount as f32 * k).round() as u32;
            let amount = if b.percent {
                format!("+{shown}%")
            } else {
                format!("+{shown}")
            };
            let vr = plate::text(
                p,
                Pos2::new(r.right() - PAD, mid),
                Align2::RIGHT_CENTER,
                &amount,
                look::display_font(20.0),
                b.colour,
                a * k,
            );
            let mut dx = (nr.right() + 8.0).round();
            while dx < vr.left() - 8.0 {
                p.rect_filled(
                    Rect::from_min_size(Pos2::new(dx, mid + 6.0), Vec2::splat(2.0)),
                    0.0,
                    look::alpha(theme::FAINT, 0.45 * a * k),
                );
                dx += 6.0;
            }
            y += ROW_H;
        }
    }
    if !u.recipes.is_empty() {
        let k = rules::row_in(age, idx);
        plate::text(
            p,
            Pos2::new(r.left() + PAD, y + LABEL_H * 0.5 + 2.0),
            Align2::LEFT_CENTER,
            "RECIPES UNLOCKED",
            look::display_font(12.0),
            Chat::Gold.rgb(),
            a * k,
        );
        y += LABEL_H;
        for key in &u.recipes {
            let k = rules::row_in(age, idx);
            idx += 1;
            let off = (1.0 - k) * 16.0;
            let Some(rec) = recipe::by_key(key) else {
                y += ROW_H;
                continue;
            };
            let stack = rec.output();
            let col = rarity::of(&stack).colour();
            let slot = Rect::from_min_size(
                Pos2::new(r.left() + PAD + off, y + (ROW_H - ROW_SLOT) * 0.5),
                Vec2::splat(ROW_SLOT),
            );
            plate::fill_bevel(
                p,
                slot,
                3.0,
                look::alpha(lerp(col, theme::SHADE, 0.85), a * k),
            );
            plate::stroke_bevel(p, slot, 3.0, look::alpha(col, 0.9 * a * k));
            let icon = slot.shrink(4.0);
            if a * k > 0.55 {
                terrane_app::hud::model::paint_icon(&p.with_clip_rect(r), icon, &stack);
            }
            plate::text(
                p,
                Pos2::new(slot.right() + 12.0, slot.center().y),
                Align2::LEFT_CENTER,
                rec.name,
                look::body_font(17.0),
                col,
                a * k,
            );
            y += ROW_H;
        }
    }

    // The footer: the Collections key and a click, fading in once every row is down and the card is armed.
    let fk = rules::row_in(age, idx).min(if armed { 1.0 } else { 0.5 });
    let fy = r.bottom() - FOOT_H * 0.5 - 4.0;
    p.rect_filled(
        Rect::from_min_size(
            Pos2::new(r.left() + PAD, fy - FOOT_H * 0.5 - 2.0),
            Vec2::new(W - 2.0 * PAD, 1.0),
        ),
        0.0,
        look::alpha(accent, 0.25 * a * fk),
    );
    let key = if hub_key.is_empty() { "M" } else { hub_key };
    let pulse = 0.75 + 0.25 * (age * 3.0).sin();
    let f = look::display_font(13.0);
    let book_word = if u.beast.is_some() {
        "Bestiary"
    } else {
        "Collections"
    };
    let (w1, w2) = (
        plate::measure(p, book_word, f.clone()),
        plate::measure(p, "Dismiss", f.clone()),
    );
    let total = 44.0 + 8.0 + w1 + 26.0 + 44.0 + 8.0 + w2;
    let mut x = cx - total * 0.5;
    plate::key_badge(p, Pos2::new(x + 22.0, fy), key, a * fk * pulse);
    x += 52.0;
    plate::text(
        p,
        Pos2::new(x, fy),
        Align2::LEFT_CENTER,
        book_word,
        f.clone(),
        theme::MUTED,
        a * fk,
    );
    x += w1 + 26.0;
    plate::key_badge(p, Pos2::new(x + 22.0, fy), "CLICK", a * fk * pulse);
    x += 52.0;
    plate::text(
        p,
        Pos2::new(x, fy),
        Align2::LEFT_CENTER,
        "Dismiss",
        f,
        theme::MUTED,
        a * fk,
    );
}
