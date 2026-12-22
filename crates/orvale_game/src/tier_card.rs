//! The collection level-up card, on Orvale's side: a plate at the top middle of the screen that winds up, unfolds,
//! fills the new tier's pip and lists what the tier grants (permanent buffs, then recipes as an item slot and a
//! name). A newer card replaces the one showing; a card leaves on its own after a few seconds, so nothing needs a
//! click. Any mechanic can push a card (see `Unlock::custom`). The rules and timings are in `orvale_core::tier_card`. The engine calls the `Game` hooks and draws the card
//! in the chat's egui pass through `tier_card_ui`, the way it does the biome card.
use std::cell::RefCell;

use egui::{Align2, Context, Id, LayerId, Order, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2};
use orvale_core::chat_palette::Chat;
use orvale_core::gameplay::{rarity, recipe};
use orvale_core::notice;
use orvale_core::tier_card::{self as rules, Queue, Timeline, Unlock};
use orvale_core::{glyphs, theme, theme::Rgb};
use terrane_app::menu::{look, plate, sprite};

/// Top of the plate, from the top of the screen: under the season pill.
const TOP: f32 = 64.0;
/// Width of the plate, in points.
const W: f32 = 440.0;
const PAD: f32 = 24.0;
/// Heights of the parts, in points.
const HEAD_H: f32 = 30.0;
const ROW1_H: f32 = 60.0;
const TIER_H: f32 = 24.0;
const PIPS_H: f32 = 30.0;
/// The room under the track for the counts each tier starts at (collection cards).
const COUNTS_H: f32 = 14.0;
const NEXT_H: f32 = 22.0;
const DIV_H: f32 = 22.0;
const ROW_H: f32 = 40.0;
const REC_H: f32 = 38.0;
const FOOT_H: f32 = 36.0;
const SLOT: f32 = 46.0;
const ROW_SLOT: f32 = 32.0;
/// The well a row's glyph sits in.
const WELL: f32 = 34.0;
/// The key badge in the footer: a square.
const SQUARE: f32 = 28.0;

/// The colours every card shares, so a row looks the same whichever mechanic raised it.
mod pal {
    use orvale_core::chat_palette::Chat;
    use orvale_core::theme::Rgb;
    /// Words that are not a name or a value.
    pub fn faint() -> Rgb {
        Chat::Gray.rgb()
    }
    /// The parts of a track or a leader not reached yet.
    pub fn dim() -> Rgb {
        Chat::DarkGray.rgb()
    }
    /// Plain bright text.
    pub fn white() -> Rgb {
        Chat::White.rgb()
    }
    /// A gain (the bobbing arrow).
    pub fn up() -> Rgb {
        Chat::Green.rgb()
    }
    /// Small gray tags and the dim "before" values.
    pub fn tag() -> Rgb {
        Chat::Gray.rgb()
    }
}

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

    /// A pad skill (`skill` indexes `buttons::Skill::ALL`) reached `level`: its level-up card.
    pub fn skill_up(&mut self, skill: usize, level: u32, now: f32) {
        use orvale_core::buttons::Skill;
        use orvale_core::hub::skills::HubSkill;
        let hub = match Skill::ALL.get(skill) {
            Some(Skill::Farming) => HubSkill::Farming,
            Some(Skill::Foraging) => HubSkill::Foraging,
            Some(Skill::Mining) => HubSkill::Mining,
            Some(Skill::Combat) => HubSkill::Combat,
            Some(Skill::Fishing) => HubSkill::Fishing,
            _ => return,
        };
        if let Some(u) = Unlock::for_skill(hub, level) {
            self.show(u, now);
        }
    }

    /// The Hearth Level reached `level`: its level-up card, in its title's colour.
    pub fn hearth_up(&mut self, level: u32, now: f32) {
        if let Some(u) = Unlock::for_hearth(level) {
            self.show(u, now);
        }
    }

    /// The creature of the Bestiary card the book key last answered (None for a collection card).
    pub fn last_beast(&self) -> Option<orvale_core::creatures::Kind> {
        self.last_beast.get()
    }

    /// Chat lines for the cards shown since the last call.
    pub fn take_chat(&mut self) -> Vec<String> {
        self.queue.get_mut().take_chat()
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

    /// Pushes a card of any mechanic (a level, a quest, a festival; see `Unlock::custom`). It replaces the one showing.
    pub fn show(&mut self, unlock: Unlock, now: f32) {
        self.queue.get_mut().push(unlock, now);
    }

    /// Capture presets: `tier_card` (settled), `tier_card_wind` (the light line), `tier_card_open` (burst and
    /// unfolding), `tier_card_rows` (rows arriving), `tier_card_exit` and `tier_card_fold` (leaving),
    /// `tier_card_iron` (a second item), `tier_card_first`, `tier_card_beast`, `tier_card_custom` (no ladder).
    pub fn preset(&mut self, name: &str, now: f32) {
        let base = name.split('+').next().unwrap_or(name);
        let (key, tier, age) = match base {
            "tier_card" => ("cobble", 3, 3.5),
            "tier_card_wind" => ("cobble", 3, 0.2),
            "tier_card_open" => ("cobble", 3, 0.5),
            "tier_card_rows" => ("cobble", 3, 1.15),
            "tier_card_exit" | "tier_card_fold" => {
                let u = Unlock::for_tier("cobble", 3);
                let hold = u.as_ref().map_or(5.0, |u| rules::hold_for(u.rows()));
                let into = if base == "tier_card_exit" { 0.12 } else { 0.3 };
                ("cobble", 3, hold + into * rules::EXIT)
            }
            "tier_card_skill" | "tier_card_hearth" | "top_middle" => {
                let u = if base == "tier_card_skill" {
                    Unlock::for_skill(orvale_core::hub::skills::HubSkill::Mining, 10)
                } else {
                    Unlock::for_hearth(10)
                };
                if let Some(u) = u {
                    self.queue.get_mut().set_preset(u, now, 3.5);
                }
                return;
            }
            // Seven Hearth Levels at once: one card, one chat message.
            "tier_card_run" => {
                for level in 19..=25 {
                    self.hearth_up(level, now - 2.5);
                }
                return;
            }
            "tier_card_custom" => {
                let u = Unlock::custom("SKILL LEVEL UP", "Mining 12", "E05A", 0, 0)
                    .with_stat(orvale_core::stats::Stat::MiningSpeed, 12, Some(8))
                    .with_stat(orvale_core::stats::Stat::Health, 20, Some(15))
                    .with_xp(10);
                self.queue.get_mut().set_preset(u, now, 3.5);
                return;
            }
            "tier_card_iron" => ("orvale:iron_bars", 4, 3.5),
            "tier_card_first" => ("cobble", 1, 3.5),
            "tier_card_beast" => {
                // A Bestiary tier: the Zombie's tier IV, settled.
                if let Some(u) = Unlock::for_beast(orvale_core::creatures::Kind::Zombie, 4) {
                    self.queue.get_mut().set_preset(u, now, 3.5);
                }
                return;
            }
            _ => return,
        };
        if let Some(mut u) = Unlock::for_tier(key, tier) {
            // A made-up count just past the milestone, so the capture shows the live count.
            u.count = orvale_core::gameplay::collection::tiers_for(key)
                .get(tier as usize - 1)
                .map(|n| n + 37);
            self.queue.get_mut().set_preset(u, now, age);
        }
    }

    /// Draws the card at `now`, if one is on screen. `hub_key` is the label of the Hearthbook key.
    pub fn ui(
        &self,
        ctx: &Context,
        now: f32,
        hub_key: &str,
        profile: &orvale_core::gameplay::profile::Profile,
    ) {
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
            live.leave.at,
            hub_key,
            // The live count: a collection's lifetime count as it is now, so it climbs while the card holds.
            match profile.collections.count(live.unlock.item) {
                0 => live.unlock.count,
                n => Some(n),
            },
        );
    }
}

/// True when the card has a ladder to show (a tier line and a track).
fn has_tier(u: &Unlock) -> bool {
    u.of > 0
}

/// True when the card says what the Hearthbook key opens (a collection or a Bestiary card).
fn has_book(u: &Unlock) -> bool {
    u.beast.is_some() || !u.item.is_empty()
}

/// The plate's full height for a card.
fn full_height(u: &Unlock) -> f32 {
    let mut h = HEAD_H + ROW1_H + DIV_H + u.buffs.len() as f32 * ROW_H;
    if has_tier(u) {
        h += TIER_H + PIPS_H;
        if !u.item.is_empty() {
            h += COUNTS_H;
        }
    }
    if !u.recipes.is_empty() {
        h += DIV_H + u.recipes.len() as f32 * REC_H;
    }
    h + if has_book(u) { FOOT_H + 18.0 } else { 22.0 }
}

/// A wash of `rgb` falling from the top of `r` to nothing `depth` points down.
fn fall(p: &Painter, r: Rect, depth: f32, rgb: Rgb, strength: f32) {
    let low = (r.top() + depth).min(r.bottom());
    gradient(
        p,
        [
            r.left_top(),
            r.right_top(),
            Pos2::new(r.right(), low),
            Pos2::new(r.left(), low),
        ],
        [strength, strength, 0.0, 0.0],
        rgb,
    );
}

/// A wash of `rgb` fading from the left of `r` to nothing at its right.
fn wash(p: &Painter, r: Rect, rgb: Rgb, strength: f32) {
    gradient(
        p,
        [
            r.left_top(),
            r.right_top(),
            r.right_bottom(),
            r.left_bottom(),
        ],
        [strength, 0.0, 0.0, strength],
        rgb,
    );
}

fn gradient(p: &Painter, at: [Pos2; 4], alpha: [f32; 4], rgb: Rgb) {
    let mut mesh = egui::Mesh::default();
    for (pos, a) in at.into_iter().zip(alpha) {
        mesh.colored_vertex(pos, look::alpha(rgb, a));
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    p.add(egui::Shape::mesh(mesh));
}

/// `1234` as `1,234`.
fn grouped(n: u32) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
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

/// The name's colour: the item's rarity lightened, as the Collections tooltip's title (cream for other cards).
fn title_colour(u: &Unlock) -> Rgb {
    match frame_of(u).1 {
        Some(r) => terrane_app::menu::tooltip::mix(r.colour(), [255, 255, 255], 0.38),
        None => pal::white(),
    }
}

/// The frame colour of a card and the item rarity whose corner ornaments it wears: a collection card takes its
/// item's rarity (as its tooltip does), any other card its own accent and no ornaments.
fn frame_of(u: &Unlock) -> (Rgb, Option<rarity::Rarity>) {
    // Every frame colour is one of the 16 chat colours.
    let snap = |c: Rgb| notice::nearest(c).rgb();
    if u.item.is_empty() {
        return (snap(u.accent()), None);
    }
    let r = rarity::of(&orvale_core::hub::viewer::stack_of(u.item));
    (snap(r.colour()), Some(r))
}

/// The darker partner of a frame colour, for fills.
fn deep_of(c: Rgb) -> Rgb {
    notice::deep(notice::nearest(c)).rgb()
}

#[allow(clippy::too_many_arguments)]
fn draw(
    p: &Painter,
    screen: Rect,
    u: &Unlock,
    t: Timeline,
    age: f32,
    armed: bool,
    hold: f32,
    hub_key: &str,
    count: Option<u32>,
) {
    let accent = frame_of(u).0;
    let a = t.alpha;
    let cx = screen.center().x;
    let top = screen.top() + TOP + orvale_core::thinway::bar_extra();
    let full = full_height(u);
    let h = (full * t.open).max(2.0);
    // The plate widens a little as it unfolds, and draws in again as it leaves.
    let wide = (W * (0.86 + 0.14 * t.open)).round();
    let r = Rect::from_min_size(
        Pos2::new((cx - wide * 0.5).round(), top),
        Vec2::new(wide, h),
    );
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
        // The shared tooltip frame (`plate::tooltip_plate`, the one the Collections tooltip and every item tooltip use):
        // a chamfered night plate with a drop shade, an outline and a lined border in the item's rarity colour, and the
        // rarity's corner ornaments once it is open.
        let (frame, rar) = frame_of(u);
        // A steady glow, quieter than a popup toast's.
        plate::glow(p, r, frame, 0.16 * a * t.plate);
        plate::tooltip_plate(p, r, a * t.plate, frame, frame);
        // Colour falling from the top, behind the header and the name's row.
        fall(
            p,
            r.shrink(5.0),
            (HEAD_H + ROW1_H + 14.0).min(h),
            deep_of(frame),
            // White's partner is grey, which turns muddy at full strength.
            if deep_of(frame) == Chat::Gray.rgb() {
                0.22
            } else {
                0.42
            } * a
                * t.plate,
        );
        plate::stroke_bevel(p, r, plate::BEVEL, look::alpha(frame, a * t.plate));
        if t.open > 0.9 {
            plate::studs(p, r, frame, a * t.content);
        }
        if let Some(rar) = rar {
            if t.open > 0.98 {
                let mut q = p.clone();
                q.multiply_opacity(a * t.content * t.plate);
                crate::hud_tip_frame::ornaments(&q, r, rar);
            }
        }
    }

    if opened {
        let cp = p.with_clip_rect(r.shrink(2.0));
        content(&cp, r, u, t, age, armed, hold, hub_key, accent, count);
        // One soft light across the card once it is open.
        plate::sweep(&cp, r, (age - 0.75) / 0.7, 0.07 * a);
        // The time left: a thin line along the bottom edge that drains, so the card says when it will go.
        let left = (1.0 - (age - 0.6) / (hold - 0.6)).clamp(0.0, 1.0);
        let bar = Rect::from_min_size(
            Pos2::new(r.left() + 12.0, r.bottom() - 5.0),
            Vec2::new((W - 24.0) * left, 2.0),
        );
        p.rect_filled(
            bar,
            0.0,
            look::alpha(accent, 0.55 * a * t.content * t.open.min(1.0)),
        );
    }

    // The burst: pixel sparks fan out and up from the top rule, then fall.
    let cols = [accent, Chat::Yellow.rgb(), pal::white(), deep_of(accent)];
    for i in 0..rules::SPARKS {
        if let Some((off, size, o)) = rules::spark(i, age) {
            let at = Pos2::new(cx + off[0], top + off[1]);
            p.rect_filled(
                Rect::from_center_size(at, Vec2::splat(size)),
                0.0,
                look::alpha(cols[i % 4], o * a * t.content),
            );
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
    hold: f32,
    hub_key: &str,
    accent: Rgb,
    count: Option<u32>,
) {
    let _ = hold;
    let a = t.alpha * t.content;
    let tt = t.title.max(0.0);
    let cx = r.center().x;
    let mut y = r.top() + 6.0;

    // Header: the tooltip's section heading, `[ LABEL ]` with a rule fading out either side, in the frame's colour.
    if a * tt > 0.02 {
        crate::hud_tip_bar::heading_divider_in(
            p,
            r.left() + PAD,
            r.right() - PAD,
            y + 2.0,
            u.label,
            accent,
            a * tt,
            title_colour(u),
        );
    }
    y += HEAD_H;

    // One row: the item's slot, its name, and on the right the live count in the pixel font (collections) or a line
    // such as "Level 12" (other cards). Everything wears the frame's colour.
    let left = r.left() + PAD;
    let mid = y + ROW1_H * 0.5;
    let drop = (1.0 - tt) * -8.0;
    let slot = Rect::from_center_size(Pos2::new(left + SLOT * 0.5, mid + drop), Vec2::splat(SLOT));
    plate::fill_bevel(p, slot, 6.0, look::alpha(theme::NIGHT, a * tt));
    plate::fill_bevel(p, slot, 6.0, look::alpha(deep_of(accent), 0.55 * a * tt));
    look::chamfer_line(
        p,
        slot,
        6.0,
        Stroke::new(2.0_f32, look::alpha(accent, a * tt)),
    );
    let icon = slot.shrink(7.0);
    if let Some(kind) = u.beast {
        let e = orvale_core::gameplay::bestiary::entry(kind);
        if let Some(code) = glyphs::bestiary_code(e.sprite) {
            let mut q = p.clone();
            q.multiply_opacity(a * tt);
            sprite::draw_mono_centred(
                &q,
                glyphs::glyph(code),
                notice::nearest(e.colour.rgb()).rgb(),
                icon.center(),
                2.0,
            );
        }
    } else if u.item.is_empty() {
        if !u.glyph.is_empty() {
            let mut q = p.clone();
            q.multiply_opacity(a * tt);
            sprite::draw_mono_centred(&q, glyphs::glyph(u.glyph), pal::white(), icon.center(), 2.0);
        }
    } else {
        let stack = orvale_core::hub::viewer::stack_of(u.item);
        // `paint_icon` takes no tint, so the icon waits until the slot is mostly in.
        if a * tt > 0.55 {
            terrane_app::hud::model::paint_icon(&p.with_clip_rect(r), icon, &stack);
        }
    }
    let right = r.right() - PAD;
    // A long "Level 19 to 25 · Gatherer" goes under the name instead of beside it.
    let under = count.is_none()
        && !u.sub.is_empty()
        && slot.right()
            + 14.0
            + plate::measure(p, u.name, look::display_font(26.0))
            + 12.0
            + plate::measure(p, &u.sub, look::display_font(18.0))
            > right;
    let name_r = plate::text(
        p,
        Pos2::new(
            slot.right() + 14.0,
            mid + drop - if under { 10.0 } else { 0.0 },
        ),
        Align2::LEFT_CENTER,
        u.name,
        look::display_font(26.0),
        title_colour(u),
        a * tt,
    );
    if let Some(n) = count {
        // The count: pixel font, in the rarity colour, with a small word under it. It climbs while the card holds.
        let shown = grouped(n);
        let nf = look::number_font(30.0);
        let nr = plate::text(
            p,
            Pos2::new(right, mid - 7.0),
            Align2::RIGHT_CENTER,
            &shown,
            nf,
            accent,
            a * tt,
        );
        plate::text(
            p,
            Pos2::new(right, mid + 14.0),
            Align2::RIGHT_CENTER,
            "collected",
            look::body_font(12.0),
            pal::faint(),
            a * tt,
        );
        let _ = (nr, name_r);
    } else if !u.sub.is_empty() {
        let (at, anchor) = if under {
            (
                Pos2::new(slot.right() + 14.0, mid + 15.0),
                Align2::LEFT_CENTER,
            )
        } else {
            (Pos2::new(right, mid), Align2::RIGHT_CENTER)
        };
        plate::text(
            p,
            at,
            anchor,
            &u.sub,
            look::display_font(18.0),
            accent,
            a * tt,
        );
    }
    y += ROW1_H;

    if has_tier(u) {
        // One line: "Milestone III of V" on the left, what comes next on the right.
        let words = look::body_font(14.0);
        let num = look::number_font(26.0);
        let cy = y + TIER_H * 0.5;
        let l = Align2::LEFT_CENTER;
        let mut x = left;
        let r1 = plate::text(
            p,
            Pos2::new(x, cy),
            l,
            "Milestone",
            words.clone(),
            pal::faint(),
            a * tt,
        );
        x = r1.right() + 7.0;
        let r2 = plate::text(
            p,
            Pos2::new(x, cy),
            l,
            rules::roman(u.tier),
            num,
            accent,
            a * tt,
        );
        // "of V": the serif "of", then the top rung's numeral in the pixel font and the rarity colour.
        let r3 = plate::text(
            p,
            Pos2::new(r2.right() + 7.0, cy),
            l,
            "of",
            words.clone(),
            pal::faint(),
            a * tt,
        );
        plate::text(
            p,
            Pos2::new(r3.right() + 7.0, cy),
            l,
            rules::roman(u.of),
            look::number_font(26.0),
            accent,
            a * tt,
        );
        if !u.item.is_empty() {
            // The next count in the pixel font and the rarity colour, with a small serif "Next at" before it. On the
            // top rung the whole line is pixel font: "Final milestone".
            let pf = look::number_font(24.0);
            match u.next_at {
                Some(n) => {
                    let nr = plate::text(
                        p,
                        Pos2::new(right, cy),
                        Align2::RIGHT_CENTER,
                        &grouped(n),
                        pf,
                        accent,
                        a * t.pips,
                    );
                    plate::text(
                        p,
                        Pos2::new(nr.left() - 6.0, cy),
                        Align2::RIGHT_CENTER,
                        "Next at",
                        words,
                        pal::faint(),
                        a * t.pips,
                    );
                }
                None => {
                    plate::text(
                        p,
                        Pos2::new(right, cy),
                        Align2::RIGHT_CENTER,
                        "Final milestone",
                        pf,
                        accent,
                        a * t.pips,
                    );
                }
            }
        }
        y += TIER_H;

        // The tier track: a line through one diamond per tier, filling to the new tier as the card opens; reached
        // tiers are solid, the new one is larger and flashes as it lights, the rest are hollow.
        let n = u.of as usize;
        let step = if n > 1 {
            (W - 2.0 * PAD - 40.0) / (n as f32 - 1.0)
        } else {
            0.0
        };
        let step = step.min(52.0);
        let total = step * (n as f32 - 1.0);
        let x0 = cx - total * 0.5;
        let cy = y + PIPS_H * 0.5 + 1.0;
        let reach = (t.pips * u.tier as f32).min(u.tier as f32);
        let dim = pal::dim();
        p.rect_filled(
            Rect::from_min_max(Pos2::new(x0, cy - 1.0), Pos2::new(x0 + total, cy + 1.0)),
            0.0,
            look::alpha(dim, a),
        );
        let fill_to = ((reach - 1.0).max(0.0) * step).min(total.max(0.0));
        p.rect_filled(
            Rect::from_min_max(Pos2::new(x0, cy - 1.0), Pos2::new(x0 + fill_to, cy + 1.0)),
            0.0,
            look::alpha(accent, a),
        );
        // Past the new tier, a thinner fill shows how far the live count has come towards the next one.
        let tiers = if u.item.is_empty() {
            &[][..]
        } else {
            orvale_core::gameplay::collection::tiers_for(u.item)
        };
        if let (Some(have), Some(next)) = (count, u.next_at) {
            let from = tiers.get(u.tier as usize - 1).copied().unwrap_or(0);
            if next > from && (u.tier as usize) < n {
                let k = (have.saturating_sub(from) as f32 / (next - from) as f32).clamp(0.0, 1.0);
                let a0 = x0 + (u.tier - 1) as f32 * step;
                p.rect_filled(
                    Rect::from_min_max(
                        Pos2::new(a0, cy - 1.0),
                        Pos2::new(a0 + step * k * t.pips, cy + 1.0),
                    ),
                    0.0,
                    look::alpha(deep_of(accent), a),
                );
            }
        }
        for i in 0..n {
            let at = Pos2::new(x0 + i as f32 * step, cy);
            // The count each tier starts at, under its diamond.
            if let Some(&at_count) = tiers.get(i) {
                let reached = (i as u32) < u.tier;
                plate::text(
                    p,
                    Pos2::new(at.x, cy + 17.0),
                    Align2::CENTER_CENTER,
                    &grouped(at_count),
                    look::number_font(22.0),
                    if reached { accent } else { pal::faint() },
                    a * t.pips,
                );
            }
            let done = (i as u32) < u.tier;
            let newest = (i as u32 + 1) == u.tier;
            let on = done && reach > i as f32 + if newest { 0.6 } else { 0.0 };
            let rad = if newest { 6.0 } else { 4.0 };
            if on {
                plate::diamond(p, at, rad, look::alpha(accent, a));
            } else {
                plate::diamond(p, at, rad, look::alpha(theme::NIGHT, a));
                plate::diamond(p, at, rad - 1.5, look::alpha(dim, a));
            }
            if newest && on {
                let k = ((reach - i as f32 - 0.6) / 0.4).clamp(0.0, 1.0);
                plate::diamond(
                    p,
                    at,
                    rad + 3.0 + 9.0 * k,
                    look::alpha(accent, 0.30 * (1.0 - k) * a),
                );
                plate::diamond(
                    p,
                    at,
                    rad,
                    look::alpha([255, 255, 255], 0.7 * (1.0 - k) * a),
                );
            }
        }
        y += PIPS_H;
        if !u.item.is_empty() {
            y += COUNTS_H;
        }
    }

    // Divider, then one row per reward: glyph, name, dotted leader, then previous, a bobbing arrow, now.
    let gold = accent;
    let div_k = rules::row_in(age, 0);
    crate::hud_tip_bar::heading_divider_in(
        p,
        r.left() + PAD,
        r.right() - PAD,
        y,
        "REWARDS",
        gold,
        a * div_k,
        pal::faint(),
    );
    y += DIV_H;
    let bob = ((age * 5.0).sin() * 1.5).round();
    let mut idx = 0usize;
    for b in &u.buffs {
        let k = rules::row_in(age, idx);
        let start = rules::row_start(idx);
        idx += 1;
        let x = r.left() + PAD + (1.0 - k) * 16.0;
        let mid = y + ROW_H * 0.5;
        let flash = (1.0 - ((age - start) / 0.5).clamp(0.0, 1.0)).powi(2);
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
        // A band in the row's colour, then the glyph in its own well, centred by its ink.
        let hue = notice::nearest(b.colour).rgb();
        let band = Rect::from_min_max(
            Pos2::new(r.left() + 12.0, y + 2.0),
            Pos2::new(r.right() - 12.0, y + ROW_H - 2.0),
        );
        wash(p, band, deep_of(hue), 0.30 * a * k);
        let well = Rect::from_center_size(Pos2::new(x + WELL * 0.5, mid), Vec2::splat(WELL));
        plate::fill_bevel(p, well, 5.0, look::alpha(theme::NIGHT, a * k));
        plate::fill_bevel(p, well, 5.0, look::alpha(deep_of(hue), 0.45 * a * k));
        plate::stroke_bevel(p, well, 5.0, look::alpha(hue, 0.9 * a * k));

        if a * k > 0.6 {
            let g = if b.code.is_empty() {
                glyph_named(b.icon)
            } else {
                glyphs::glyph(b.code)
            };
            sprite::draw_mono_centred(p, &g[..], b.colour, well.center(), 2.0);
        }
        let nr = plate::text(
            p,
            Pos2::new(well.right() + 12.0, mid),
            Align2::LEFT_CENTER,
            b.name,
            look::body_font(19.0),
            b.colour,
            a * k,
        );
        if b.line {
            if b.times > 1 {
                plate::text(
                    p,
                    Pos2::new(r.right() - PAD, mid - 1.0),
                    Align2::RIGHT_CENTER,
                    &format!("x{}", b.times),
                    look::number_font(24.0),
                    b.colour,
                    a * k,
                );
            }
            y += ROW_H;
            continue;
        }
        // The value, right to left: the amount now, the arrow, the amount before.
        let vf = look::number_font(28.0);
        let right = r.right() - PAD;
        let left_edge;
        if !b.text.is_empty() {
            let w = plate::text(
                p,
                Pos2::new(right, mid - 1.0),
                Align2::RIGHT_CENTER,
                b.text,
                look::display_font(19.0),
                b.colour,
                a * k,
            );
            left_edge = w.left();
        } else if b.xp {
            let amt = plate::text(
                p,
                Pos2::new(right, mid - 1.0),
                Align2::RIGHT_CENTER,
                &b.amount.to_string(),
                vf.clone(),
                b.colour,
                a * k,
            );
            let pl = plate::text(
                p,
                Pos2::new(amt.left() - 2.0, mid - 1.0),
                Align2::RIGHT_CENTER,
                "+",
                vf,
                b.colour,
                a * k,
            );
            left_edge = pl.left();
        } else {
            // The percent sign is set in the serif beside the number.
            let mut right = right;
            if b.percent {
                let pc = plate::text(
                    p,
                    Pos2::new(right, mid),
                    Align2::RIGHT_CENTER,
                    "%",
                    look::display_font(20.0),
                    b.colour,
                    a * k,
                );
                right = pc.left() - 2.0;
            }
            let now = plate::text(
                p,
                Pos2::new(right, mid - 1.0),
                Align2::RIGHT_CENTER,
                &format!("+{}", b.amount),
                vf.clone(),
                b.colour,
                a * k,
            );
            left_edge = match b.before {
                Some(old) => {
                    let ax = now.left() - 10.0 - 14.0;
                    if a * k > 0.6 {
                        sprite::draw_mono(
                            p,
                            &glyphs::glyph("E062")[..],
                            pal::up(),
                            Pos2::new(ax, mid - 6.0 + bob),
                            1.0,
                        );
                    }
                    let o = plate::text(
                        p,
                        Pos2::new(ax - 8.0, mid - 1.0),
                        Align2::RIGHT_CENTER,
                        &format!("+{old}"),
                        vf,
                        lerp(b.colour, theme::NIGHT, 0.4),
                        a * k,
                    );
                    o.left()
                }
                None => now.left(),
            };
        }
        let mut dx = (nr.right() + 8.0).round();
        while dx < left_edge - 8.0 {
            p.rect_filled(
                Rect::from_min_size(Pos2::new(dx, mid), Vec2::splat(2.0)),
                0.0,
                look::alpha(pal::dim(), a * k),
            );
            dx += 6.0;
        }
        y += ROW_H;
    }

    // Recipes: a divider, then the slot, the name in serif and a gray "RECIPE", centred.
    if !u.recipes.is_empty() {
        let k0 = rules::row_in(age, idx);
        crate::hud_tip_bar::heading_divider_in(
            p,
            r.left() + PAD,
            r.right() - PAD,
            y,
            "UNLOCKED",
            gold,
            a * k0,
            pal::faint(),
        );
        y += DIV_H;
        for key in &u.recipes {
            let k = rules::row_in(age, idx);
            idx += 1;
            let Some(rec) = recipe::by_key(key) else {
                y += REC_H;
                continue;
            };
            let stack = rec.output();
            let col = rarity::of(&stack).colour();
            let nf = look::body_font(19.0);
            let tf = look::display_font(13.0);
            let (nw, tw) = (
                plate::measure(p, rec.name, nf.clone()),
                plate::measure(p, "RECIPE", tf.clone()),
            );
            let total = ROW_SLOT + 12.0 + nw + 12.0 + tw;
            let x = cx - total * 0.5 + (1.0 - k) * 12.0;
            let mid = y + REC_H * 0.5;
            let slot =
                Rect::from_min_size(Pos2::new(x, mid - ROW_SLOT * 0.5), Vec2::splat(ROW_SLOT));
            plate::fill_bevel(
                p,
                slot,
                3.0,
                look::alpha(lerp(col, theme::SHADE, 0.85), a * k),
            );
            plate::stroke_bevel(p, slot, 3.0, look::alpha(col, 0.9 * a * k));
            if a * k > 0.55 {
                terrane_app::hud::model::paint_icon(&p.with_clip_rect(r), slot.shrink(4.0), &stack);
            }
            let nr = plate::text(
                p,
                Pos2::new(slot.right() + 12.0, mid),
                Align2::LEFT_CENTER,
                rec.name,
                nf,
                col,
                a * k,
            );
            plate::text(
                p,
                Pos2::new(nr.right() + 12.0, mid + 1.0),
                Align2::LEFT_CENTER,
                "RECIPE",
                tf,
                pal::tag(),
                a * k,
            );
            y += REC_H;
        }
    }

    // The footer: the book key opens the page. It fades in once every row is down. No click is needed to dismiss.
    if !has_book(u) {
        return;
    }
    let fk = rules::row_in(age, idx).min(if armed { 1.0 } else { 0.5 });
    let fy = r.bottom() - FOOT_H * 0.5 - 8.0;
    let key = if hub_key.is_empty() { "M" } else { hub_key };
    let pulse = 0.75 + 0.25 * (age * 3.0).sin();
    let f = look::display_font(13.0);
    let book_word = if u.beast.is_some() {
        "Open Bestiary"
    } else {
        "Open Collections"
    };
    let w1 = plate::measure(p, book_word, f.clone());
    // A one-letter key is a square, the same margin on every side; a longer one is a pill just wide enough.
    let single = key.chars().count() == 1;
    let bw = if single {
        SQUARE
    } else {
        (plate::measure(p, key, f.clone()) + 18.0).max(SQUARE)
    };
    let total = bw + 10.0 + w1;
    let x = cx - total * 0.5;
    let badge = Rect::from_center_size(Pos2::new(x + bw * 0.5, fy), Vec2::new(bw, SQUARE));
    plate::fill_bevel(p, badge, 4.0, look::alpha(deep_of(accent), 0.5 * a * fk));
    plate::stroke_bevel(p, badge, 4.0, look::alpha(accent, a * fk * pulse));
    plate::text(
        p,
        badge.center(),
        Align2::CENTER_CENTER,
        key,
        look::display_font(15.0),
        pal::white(),
        a * fk * pulse,
    );
    plate::text(
        p,
        Pos2::new(badge.right() + 10.0, fy),
        Align2::LEFT_CENTER,
        book_word,
        f,
        pal::faint(),
        a * fk,
    );
}
