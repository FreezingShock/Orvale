//! The info sidebar (Nate's pick A, 13 Dec 2026): one bevelled plate under the minimap with what the HUD does not already
//! show. Time to dusk and the weather, the open quest with its progress bar, XP gained this session, and the companion
//! at your side. The season, day, clock, biome, coordinates and the vitals are elsewhere, so they are not repeated.
//!
//! Every icon is one of Nate's glyphs (`orvale_core::glyphs`), drawn in the colour of the thing it marks. Names are
//! Spectral; every value is Micro 5, the pixel face (`look::number_font`). The window calls `Game::info_side_ui` with the
//! profile and this frame's sky (`terrane_app::game::HudFeed`).
use std::cell::RefCell;

use egui::{Align2, Context, Id, LayerId, Order, Pos2, Rect, Shape, Stroke, Vec2};
use orvale_core::buttons::Skill;
use orvale_core::gameplay::companion;
use orvale_core::gameplay::profile::Profile;
use orvale_core::hub::{accent, quests, skills::HubSkill};
use orvale_core::theme::{self, Rgb};
use orvale_core::{glyphs, theme::EMBER};
use terrane_app::game::HudFeed;
use terrane_app::menu::{look, plate, sprite};

/// The narrowest the plate goes, in points. It is as wide as the minimap block above it when that is wider.
const MIN_W: f32 = 200.0;
/// Gap under the minimap block, in points.
const GAP: f32 = 14.0;
/// Space kept clear at the bottom: the bottom-right buttons (top at 109 points up, `book::hud_buttons`) and 24 more.
const BUTTONS_CLEAR: f32 = 109.0 + 24.0;
/// Windows shorter than this leave out the XP lines.
const GAINS_MIN_HEIGHT: f32 = 800.0;
/// Height of a text row, in points.
const ROW: f32 = 24.0;
/// Size of a glyph's pixel, in points: a 14 pixel glyph is 14 points across.
const GLYPH_PX: f32 = 1.0;
/// Size of the pixel face for values. Micro 5 snaps to a multiple of 11 (`look::number_font`).
const VALUE: f32 = 22.0;
const PAD: f32 = 12.0;

const DAWN: Rgb = [183, 156, 240];
const RAIN: Rgb = [94, 216, 232];
const SNOW: Rgb = [200, 228, 255];
const GREEN: Rgb = [143, 212, 106];
const ROSE: Rgb = [232, 138, 160];

/// One XP gained: the skill's glyph code, name, hue and amount.
#[derive(Clone, Debug, PartialEq)]
struct Gain {
    code: &'static str,
    name: &'static str,
    hue: Rgb,
    xp: u64,
}

/// What the sidebar remembers between frames: the skill XP when the session began, and a quest read kept for half a
/// second so the board is not rebuilt every frame.
#[derive(Default)]
pub struct InfoSide {
    state: RefCell<State>,
    /// A capture preset sets this: made-up session gains, so the shot shows the section.
    demo: bool,
}

#[derive(Default)]
struct State {
    base: Option<[u64; 6]>,
    quest: Option<(f32, Option<QuestLine>)>,
}

#[derive(Clone, Debug, PartialEq)]
struct QuestLine {
    name: &'static str,
    goal: String,
    have: u32,
    need: u32,
}

/// One drawn row.
enum Row {
    /// Glyph, label, value, and the colours of the glyph and the value.
    Line(&'static str, String, String, Rgb, Rgb),
    /// The quest's name beside the quest glyph.
    Title(&'static str, &'static str, Rgb),
    /// The goal's label with its count, then a bar under it.
    Goal(String, u32, u32),
    /// A hairline with a diamond in the middle.
    Rule,
}

impl Row {
    fn height(&self) -> f32 {
        match self {
            Row::Line(..) | Row::Title(..) => ROW,
            Row::Goal(..) => ROW + 10.0,
            Row::Rule => 14.0,
        }
    }
}

impl InfoSide {
    /// Capture presets: `hud_info_side` poses the session gains and a companion's level by hand.
    pub fn preset(&mut self, name: &str) {
        if matches!(name.split('+').next(), Some("hud_info_side" | "hud_full")) {
            self.demo = true;
        }
    }

    pub fn ui(&self, ctx: &Context, profile: &Profile, sky: &HudFeed, column: Rect, now: f32) {
        let screen = ctx.content_rect();
        // Under the minimap block, with its right edge and its width (never narrower than the rows need).
        let top = column.bottom() + GAP;
        let width = column.width().max(MIN_W);
        // Stops one margin above the bottom-right buttons.
        let max_h = screen.bottom() - BUTTONS_CLEAR - top;
        let mut rows: Vec<Row> = Vec::new();
        rows.push(Row::Line(
            "E020",
            if sky.sun_up {
                "Sunset in"
            } else {
                "Sunrise in"
            }
            .to_string(),
            minutes(sky.turn_minutes),
            if sky.sun_up { theme::GLOW } else { DAWN },
            if sky.sun_up { theme::GLOW } else { DAWN },
        ));
        let (code, word, hue) = weather(sky);
        rows.push(Row::Line(
            code,
            "Weather".to_string(),
            word.to_string(),
            hue,
            hue,
        ));
        let bed = if self.demo {
            Some(212.0)
        } else {
            sky.bed_blocks
        };
        rows.push(match bed {
            Some(d) => Row::Line(
                "E067",
                "Bed".to_string(),
                format!("{} blocks", thousands(d.round() as u64)),
                ROSE,
                GREEN,
            ),
            None => Row::Line(
                "E067",
                "Bed".to_string(),
                "Not set".to_string(),
                theme::FAINT,
                theme::FAINT,
            ),
        });

        let mut quest_g: Vec<Row> = Vec::new();
        if let Some(q) = self.quest(profile, sky.season, now) {
            quest_g.push(Row::Rule);
            quest_g.push(Row::Title("E03E", q.name, theme::EMBER));
            quest_g.push(Row::Goal(q.goal, q.have, q.need));
        }

        let mut tail: Vec<Row> = Vec::new();
        // Short windows leave out the XP lines.
        if screen.height() >= GAINS_MIN_HEIGHT {
            for g in self.gains(profile) {
                tail.push(Row::Line(
                    g.code,
                    g.name.to_string(),
                    format!("+{} XP", thousands(g.xp)),
                    g.hue,
                    g.hue,
                ));
            }
        }
        if let Some((name, level)) = self.companion(profile) {
            tail.push(Row::Line("E041", name, format!("Lv {level}"), ROSE, ROSE));
        }
        let mut tail_g: Vec<Row> = Vec::new();
        if !tail.is_empty() {
            tail_g.push(Row::Rule);
            tail_g.extend(tail);
        }

        // Whatever still does not fit above the buttons goes, last section first.
        let pad2 = 2.0 * (PAD - 2.0);
        let total = |rows: &[Row], a: &[Row], b: &[Row]| -> f32 {
            rows.iter().chain(a).chain(b).map(Row::height).sum::<f32>() + pad2
        };
        if total(&rows, &quest_g, &tail_g) > max_h {
            tail_g.clear();
        }
        if total(&rows, &quest_g, &tail_g) > max_h {
            quest_g.clear();
        }
        rows.extend(quest_g);
        rows.extend(tail_g);

        let body: f32 = rows.iter().map(Row::height).sum();
        let rect = Rect::from_min_size(
            Pos2::new(column.right() - width, top),
            Vec2::new(width, body + pad2),
        );
        let painter = ctx.layer_painter(LayerId::new(Order::Foreground, Id::unique("info-side")));
        plate::panel(&painter, rect, 1.0);

        let (x0, x1) = (rect.left() + PAD, rect.right() - PAD);
        let mut y = rect.top() + PAD - 2.0;
        for row in &rows {
            let h = row.height();
            let cy = y + ROW * 0.5;
            match row {
                Row::Line(code, label, value, ghue, vhue) => {
                    glyph(&painter, code, *ghue, Pos2::new(x0, cy));
                    plate::text(
                        &painter,
                        Pos2::new(x0 + 22.0, cy),
                        Align2::LEFT_CENTER,
                        label,
                        look::body_font(14.0),
                        theme::MUTED,
                        1.0,
                    );
                    plate::text(
                        &painter,
                        Pos2::new(x1, cy),
                        Align2::RIGHT_CENTER,
                        value,
                        look::number_font(VALUE),
                        *vhue,
                        1.0,
                    );
                }
                Row::Title(code, name, hue) => {
                    glyph(&painter, code, *hue, Pos2::new(x0, cy));
                    let room = x1 - (x0 + 22.0);
                    plate::text(
                        &painter,
                        Pos2::new(x0 + 22.0, cy),
                        Align2::LEFT_CENTER,
                        &fit(&painter, name, room),
                        look::body_font(15.0),
                        *hue,
                        1.0,
                    );
                }
                Row::Goal(label, have, need) => {
                    let count = format!("{have}/{need}");
                    let cw = plate::measure(&painter, &count, look::number_font(VALUE));
                    plate::text(
                        &painter,
                        Pos2::new(x1, cy - 1.0),
                        Align2::RIGHT_CENTER,
                        &count,
                        look::number_font(VALUE),
                        GREEN,
                        1.0,
                    );
                    plate::text(
                        &painter,
                        Pos2::new(x0 + 22.0, cy - 1.0),
                        Align2::LEFT_CENTER,
                        &fit(&painter, label, x1 - cw - 8.0 - (x0 + 22.0)),
                        look::body_font(13.0),
                        theme::MUTED,
                        1.0,
                    );
                    let bar = Rect::from_min_max(
                        Pos2::new(x0 + 22.0, y + ROW + 1.0),
                        Pos2::new(x1, y + ROW + 7.0),
                    );
                    bar_fill(&painter, bar, *have as f32 / (*need).max(1) as f32);
                }
                Row::Rule => rule(&painter, x0, x1, y + h * 0.5),
            }
            y += h;
        }
    }

    /// The first goal still open on the first open quest, cached for half a second.
    fn quest(&self, profile: &Profile, season: u32, now: f32) -> Option<QuestLine> {
        let mut st = self.state.borrow_mut();
        if let Some((at, q)) = &st.quest {
            if now >= *at && now - *at < 0.5 {
                return q.clone();
            }
        }
        let q = quests::board(profile, season)
            .into_iter()
            .find(|v| v.state == quests::State::Active)
            .and_then(|v| {
                let g = v.goals.iter().find(|g| !g.done()).or(v.goals.last())?;
                Some(QuestLine {
                    name: v.quest.name,
                    goal: g.label.clone(),
                    have: g.have,
                    need: g.need,
                })
            });
        st.quest = Some((now, q.clone()));
        q
    }

    /// Skill XP gained since the first frame, the top three, biggest first. A capture preset shows made-up gains.
    fn gains(&self, profile: &Profile) -> Vec<Gain> {
        if self.demo {
            return vec![
                gain(Skill::Mining, 1240),
                gain(Skill::Foraging, 380),
                gain(Skill::Farming, 95),
            ];
        }
        let now = profile.buttons.skill_xp;
        let mut st = self.state.borrow_mut();
        let base = st.base.get_or_insert(now);
        // A different save has less XP than the baseline: start the count again from it.
        for (b, n) in base.iter_mut().zip(now) {
            *b = (*b).min(n);
        }
        let mut out: Vec<Gain> = Skill::ALL
            .iter()
            .filter_map(|&s| {
                let d = now[s.index()] - base[s.index()];
                (d > 0).then(|| gain(s, d))
            })
            .collect();
        out.sort_by_key(|g| std::cmp::Reverse(g.xp));
        out.truncate(3);
        out
    }

    fn companion(&self, profile: &Profile) -> Option<(String, u32)> {
        if self.demo {
            return Some(("Pip".to_string(), 7));
        }
        let key = profile.companions.active_key()?;
        let c = companion::of(key)?;
        Some((
            companion::name(c).to_string(),
            profile.companions.level_of(key),
        ))
    }
}

fn gain(s: Skill, xp: u64) -> Gain {
    let (code, hue) = match s {
        Skill::General => ("E05A", accent::NEUTRAL),
        Skill::Farming => ("E051", accent::of(HubSkill::Farming)),
        Skill::Foraging => ("E054", accent::of(HubSkill::Foraging)),
        Skill::Mining => ("E053", accent::of(HubSkill::Mining)),
        Skill::Combat => ("E050", accent::of(HubSkill::Combat)),
        Skill::Fishing => ("E052", accent::of(HubSkill::Fishing)),
    };
    Gain {
        code,
        name: s.name(),
        hue: brighten(hue),
        xp,
    }
}

/// The skill accents are muted for slot edges; as text and glyph colour on the dark plate they need a lift.
fn brighten(c: Rgb) -> Rgb {
    [0, 1, 2].map(|i| (u16::from(c[i]) + (255 - u16::from(c[i])) * 2 / 5) as u8)
}

/// The weather's glyph, word and colour from the sky: snow, storm, rain (light, plain, heavy), cloud or clear.
fn weather(sky: &HudFeed) -> (&'static str, &'static str, Rgb) {
    if sky.snow > 0.05 {
        (
            "E006",
            if sky.snow > 0.6 { "Heavy snow" } else { "Snow" },
            SNOW,
        )
    } else if sky.rain > 0.85 {
        ("E01D", "Storm", DAWN)
    } else if sky.rain > 0.6 {
        ("E01D", "Heavy rain", RAIN)
    } else if sky.rain > 0.3 {
        ("E01D", "Rain", RAIN)
    } else if sky.rain > 0.03 {
        ("E01D", "Light rain", RAIN)
    } else if sky.overcast > 0.45 {
        ("E029", "Cloudy", theme::MUTED)
    } else if sky.sun_up {
        ("E029", "Clear", theme::GLOW)
    } else {
        ("E029", "Clear", DAWN)
    }
}

/// Real minutes as "6 min", "1 min", or "under 1 min"; a held clock reads "Paused".
fn minutes(m: f32) -> String {
    if !m.is_finite() {
        "Paused".to_string()
    } else if m < 1.0 {
        "<1 min".to_string()
    } else {
        format!("{} min", m.round() as u32)
    }
}

/// 1240 as "1,240".
fn thousands(n: u64) -> String {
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

/// `text` cut with an ellipsis so it fits in `room` points.
fn fit(painter: &egui::Painter, text: &str, room: f32) -> String {
    let font = look::body_font(14.0);
    if plate::measure(painter, text, font.clone()) <= room {
        return text.to_string();
    }
    let mut s: String = text.to_string();
    while !s.is_empty() && plate::measure(painter, &format!("{s}…"), font.clone()) > room {
        s.pop();
    }
    format!("{}…", s.trim_end())
}

/// A glyph with its centre `at.x + 7`, so the 14 point glyph sits in a 22 point label column.
fn glyph(painter: &egui::Painter, code: &str, hue: Rgb, at: Pos2) {
    let g = glyphs::glyph(code);
    sprite::draw_mono(
        painter,
        &g[..],
        hue,
        at - Vec2::new(0.0, 7.0 * GLYPH_PX),
        GLYPH_PX,
    );
}

/// A bar: a carved track and a fill with a light top edge.
fn bar_fill(painter: &egui::Painter, r: Rect, frac: f32) {
    painter.rect_filled(r, 0.0, look::alpha(theme::SHADE, 1.0));
    painter.rect_stroke(
        r,
        0.0,
        Stroke::new(1.0_f32, look::alpha(theme::RULE, 1.0)),
        egui::StrokeKind::Outside,
    );
    let fill = Rect::from_min_size(
        r.min,
        Vec2::new(r.width() * frac.clamp(0.0, 1.0), r.height()),
    );
    painter.rect_filled(fill, 0.0, look::alpha(GREEN, 1.0));
    painter.rect_filled(
        Rect::from_min_size(fill.min, Vec2::new(fill.width(), 2.0)),
        0.0,
        look::alpha([255, 255, 255], 0.3),
    );
}

/// A hairline that fades out toward both ends, with an ember diamond in the middle.
fn rule(painter: &egui::Painter, x0: f32, x1: f32, y: f32) {
    let mid = (x0 + x1) * 0.5;
    for side in [-1.0_f32, 1.0] {
        let end = if side < 0.0 { x0 } else { x1 };
        let mut mesh = egui::Mesh::default();
        let near = Pos2::new(mid + side * 8.0, y);
        let far = Pos2::new(end, y);
        let c_near = look::alpha(EMBER, 0.6);
        let c_far = look::alpha(EMBER, 0.0);
        let a = mesh.vertices.len() as u32;
        for (p, c) in [(near, c_near), (far, c_far)] {
            mesh.colored_vertex(p + Vec2::new(0.0, -0.5), c);
            mesh.colored_vertex(p + Vec2::new(0.0, 0.5), c);
        }
        mesh.add_triangle(a, a + 1, a + 2);
        mesh.add_triangle(a + 1, a + 2, a + 3);
        painter.add(Shape::mesh(mesh));
    }
    plate::diamond(painter, Pos2::new(mid, y), 3.0, look::alpha(EMBER, 1.0));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thousands_get_commas() {
        assert_eq!(thousands(5), "5");
        assert_eq!(thousands(1240), "1,240");
        assert_eq!(thousands(1_234_567), "1,234,567");
    }

    #[test]
    fn minutes_read_plainly() {
        assert_eq!(minutes(6.2), "6 min");
        assert_eq!(minutes(0.4), "<1 min");
        assert_eq!(minutes(f32::INFINITY), "Paused");
    }

    #[test]
    fn weather_follows_the_sky() {
        let mut s = HudFeed {
            sun_up: true,
            ..HudFeed::default()
        };
        assert_eq!(weather(&s).1, "Clear");
        s.overcast = 0.7;
        assert_eq!(weather(&s).1, "Cloudy");
        s.rain = 0.2;
        assert_eq!(weather(&s).1, "Light rain");
        s.rain = 0.9;
        assert_eq!(weather(&s).1, "Storm");
        s.rain = 0.0;
        s.snow = 0.9;
        assert_eq!(weather(&s).1, "Heavy snow");
    }

    #[test]
    fn a_new_profile_has_an_open_quest_and_no_gains() {
        let side = InfoSide::default();
        let p = Profile::default();
        assert!(side.quest(&p, 2, 0.0).is_some());
        assert!(side.gains(&p).is_empty());
    }
}
