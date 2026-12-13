//! Tooltip text with inline attribute icons. Any attribute word in tagged text ("Strength", "Damage", "Mana",
//! "Cooldown"...) is drawn in its attribute's colour with its 14 by 14 icon just before it, in the same colour, so a
//! reader can match the word to the stat at a glance. Damage reads as Strength (red) and Mana as Intelligence (aqua).
//!
//! Reusable for any tooltip row (abilities, enchantments): lay out with `rich`, draw with `paint`. `reveal` draws
//! only the first N characters, with the rest laid out but invisible, so typed-in text never reflows.

use egui::text::{CCursor, LayoutJob, TextFormat};
use egui::{pos2, Color32, Painter, Pos2};
use orvale_core::chat_palette::{self, Chat};
use orvale_core::glyphs::Glyph;
use orvale_core::stats::Stat;
use terrane_app::hud::{colour, tip_body as body, tip_bold as body_bold};

/// Room left before an iconed word: the 14-point icon and a small gap.
pub const ICON_ROOM: f32 = 17.0;

/// One word that gets an icon: the word, the icon's glyph code and the colour of both.
struct Word {
    text: &'static str,
    glyph: &'static str,
    rgb: [u8; 3],
}

fn stat_word(text: &'static str, stat: Stat) -> Word {
    let glyph = orvale_core::stats::ICONS
        .iter()
        .find(|(s, _)| *s == stat)
        .map(|(_, g)| *g)
        .expect("every Stat has an icon");
    Word {
        text,
        glyph,
        rgb: orvale_core::stats::colour(stat),
    }
}

/// The words that get icons, longest first so "Crit Damage" wins over "Damage".
fn words() -> &'static [Word] {
    use std::sync::OnceLock;
    static W: OnceLock<Vec<Word>> = OnceLock::new();
    W.get_or_init(|| {
        let mut w = vec![
            stat_word("Crit Damage", Stat::CritDamage),
            stat_word("Crit Chance", Stat::CritChance),
            stat_word("Attack Speed", Stat::AttackSpeed),
            stat_word("Mining Speed", Stat::MiningSpeed),
            stat_word("Mining Fortune", Stat::MiningFortune),
            stat_word("Breaking Power", Stat::BreakingPower),
            stat_word("Magic Find", Stat::MagicFind),
            stat_word("Intelligence", Stat::Intelligence),
            stat_word("Mana", Stat::Intelligence),
            stat_word("Strength", Stat::Strength),
            stat_word("Damage", Stat::Strength),
            stat_word("Defense", Stat::Defense),
            stat_word("Health", Stat::Health),
            stat_word("Speed", Stat::Speed),
            Word {
                text: "Cooldown",
                glyph: "E020",
                rgb: Chat::Green.rgb(),
            },
        ];
        w.sort_by_key(|w| std::cmp::Reverse(w.text.len()));
        w
    })
}

/// The word starting at byte `i` of `s`, when it is a whole word in the table.
fn word_at(s: &str, i: usize) -> Option<&'static Word> {
    let before_ok = s[..i]
        .chars()
        .next_back()
        .is_none_or(|c| !c.is_alphanumeric());
    if !before_ok {
        return None;
    }
    words().iter().find(|w| {
        s[i..].starts_with(w.text)
            && s[i + w.text.len()..]
                .chars()
                .next()
                .is_none_or(|c| !c.is_alphanumeric())
    })
}

/// The length in bytes of a value starting at byte `i` ("9", "1,200", "40%", "3s", "+25"), drawn in the pixel
/// number font. A unit "s" counts only when no letter follows it.
fn number_at(s: &str, i: usize) -> Option<usize> {
    let b = s.as_bytes();
    if i > 0 && b[i - 1].is_ascii_alphabetic() {
        return None;
    }
    let mut j = i;
    if j < b.len() && (b[j] == b'+' || b[j] == b'-') && b.get(j + 1).is_some_and(u8::is_ascii_digit)
    {
        j += 1;
    }
    if !b.get(j).is_some_and(u8::is_ascii_digit) {
        return None;
    }
    while j < b.len()
        && (b[j].is_ascii_digit()
            || ((b[j] == b',' || b[j] == b'.') && b.get(j + 1).is_some_and(u8::is_ascii_digit)))
    {
        j += 1;
    }
    if j < b.len() && b[j] == b'%' {
        j += 1;
    } else if j < b.len() && b[j] == b's' && !b.get(j + 1).is_some_and(u8::is_ascii_alphabetic) {
        j += 1;
    }
    Some(j - i)
}

/// Laid-out rich text: the galley, each icon (its character index, glyph and colour), and the visible length.
pub struct Rich {
    pub galley: std::sync::Arc<egui::Galley>,
    icons: Vec<(usize, &'static Glyph, [u8; 3])>,
    /// Characters in the text, for a typing reveal.
    pub chars: usize,
    /// The box width the text is centred in, when it was laid out centred.
    centred_in: Option<f32>,
}

impl Rich {
    pub fn height(&self) -> f32 {
        self.galley.size().y
    }
}

/// Lays out tagged text with icons. `base` colours untagged text; `reveal` hides every character from that index on
/// (None shows all). The layout is the same whatever `reveal` is.
pub fn rich(
    p: &Painter,
    src: &str,
    size: f32,
    wrap_w: f32,
    base: [u8; 3],
    reveal: Option<usize>,
) -> Rich {
    rich_aligned(p, src, size, wrap_w, base, reveal, false)
}

/// `rich`, with every line centred in `wrap_w` when `centred`. Draw it at the box's left edge.
pub fn rich_aligned(
    p: &Painter,
    src: &str,
    size: f32,
    wrap_w: f32,
    base: [u8; 3],
    reveal: Option<usize>,
    centred: bool,
) -> Rich {
    let mut job = LayoutJob::default();
    job.wrap.max_width = wrap_w;
    if centred {
        job.halign = egui::Align::Center;
    }
    let mut icons = Vec::new();
    let mut n = 0usize;
    let shown = reveal.unwrap_or(usize::MAX);
    let push = |job: &mut LayoutJob,
                text: &str,
                rgb: [u8; 3],
                bold: bool,
                num: bool,
                lead: f32,
                n: &mut usize| {
        // Split at the reveal point so the hidden tail keeps its layout but draws transparent.
        let len = text.chars().count();
        let cut = shown.saturating_sub(*n).min(len);
        let font = if num {
            terrane_app::menu::look::number_font(size)
        } else if bold {
            body_bold(size)
        } else {
            body(size)
        };
        let (a, b) = text.split_at(text.char_indices().nth(cut).map_or(text.len(), |(i, _)| i));
        let mut lead = lead;
        for (part, vis) in [(a, true), (b, false)] {
            if part.is_empty() {
                continue;
            }
            let color = if vis {
                colour(rgb)
            } else {
                Color32::TRANSPARENT
            };
            job.append(
                part,
                lead,
                TextFormat {
                    font_id: font.clone(),
                    color,
                    valign: egui::Align::Center,
                    ..Default::default()
                },
            );
            lead = 0.0;
        }
        *n += len;
    };
    for run in chat_palette::parse(src) {
        let rgb = run.colour.map_or(base, |k| k.rgb());
        let t = run.text.as_str();
        let mut plain = 0;
        let mut i = 0;
        while i < t.len() {
            if let Some(w) = word_at(t, i) {
                push(&mut job, &t[plain..i], rgb, run.bold, false, 0.0, &mut n);
                icons.push((n, orvale_core::glyphs::glyph(w.glyph), w.rgb));
                push(&mut job, w.text, w.rgb, run.bold, false, ICON_ROOM, &mut n);
                i += w.text.len();
                plain = i;
            } else if let Some(len) = number_at(t, i) {
                push(&mut job, &t[plain..i], rgb, run.bold, false, 0.0, &mut n);
                push(&mut job, &t[i..i + len], rgb, run.bold, true, 0.0, &mut n);
                i += len;
                plain = i;
            } else {
                i += t[i..].chars().next().map_or(1, char::len_utf8);
            }
        }
        push(&mut job, &t[plain..], rgb, run.bold, false, 0.0, &mut n);
    }
    Rich {
        galley: p.layout_job(job),
        icons,
        chars: n,
        centred_in: centred.then_some(wrap_w),
    }
}

/// Draws `r` from `at`: the text, then each icon whose word has been revealed, just left of its word.
pub fn paint(p: &Painter, at: Pos2, r: &Rich, reveal: Option<usize>) {
    // Centred text is placed by its own rectangle, so it sits in the middle of its box whichever side egui anchors.
    let at = match r.centred_in {
        Some(w) => pos2(at.x + w / 2.0 - r.galley.rect.center().x, at.y),
        None => at,
    };
    p.galley(at, r.galley.clone(), Color32::WHITE);
    let shown = reveal.unwrap_or(usize::MAX);
    for (idx, glyph, rgb) in &r.icons {
        if *idx >= shown {
            continue;
        }
        let g = r.galley.pos_from_cursor(CCursor::new(*idx));
        let y = at.y + g.center().y - 7.0;
        terrane_app::menu::sprite::draw_mono(
            p,
            *glyph,
            *rgb,
            pos2(at.x + g.min.x - ICON_ROOM + 1.0, y),
            1.0,
        );
    }
}

/// One-line helper: lays out and draws in one go. Returns the width drawn.
pub fn paint_line(p: &Painter, at: Pos2, src: &str, size: f32, base: [u8; 3]) -> f32 {
    let r = rich(p, src, size, f32::INFINITY, base, None);
    paint(p, at, &r, None);
    r.galley.size().x
}
