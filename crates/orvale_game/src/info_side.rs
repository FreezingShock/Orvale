//! The info sidebar (Nate's pick A, 13 Dec 2026; reworked the same night): a plate on the right of the screen, centred
//! on its middle, with titled sections of what the HUD does not already show. WORLD (biome, season countdown, time to
//! sunset or sunrise, the moon at night, weather), PLACES (nearest waypoint and bearing, respawn bed), QUEST (the open
//! quest and its goal bar) and SESSION (XP gained, the companion at your side).
//!
//! Everything moves. A row exists only while it has something to say: it slides in from the right and fades up as it
//! appears, folds away as it leaves, and the plate grows and shrinks around the middle of the screen. Numbers count to
//! their value, and a changed value flashes. All of it is egui's own animation (`animate_bool_with_time_and_easing`,
//! `animate_value_with_time`), keyed by stable ids, so nothing here keeps a timeline of its own.
//!
//! Icons are Nate's glyphs (`orvale_core::glyphs`); values are a readable face (`ValueFace`, Chakra Petch SemiBold by
//! default; Nate picks from the captures in /mnt/project-files/info-sidebar/), names Spectral, and section titles the
//! tooltips' centred `[ TITLE ]` divider (17 Dec). The window calls `Game::info_side_ui` with the profile and the
//! frame's `HudFeed`.
use std::cell::RefCell;
use std::collections::HashMap;

use egui::{Align2, Context, Id, LayerId, Order, Painter, Pos2, Rect, Shape, Vec2};
use orvale_core::buttons::Skill;
use orvale_core::gameplay::companion;
use orvale_core::gameplay::profile::Profile;
use orvale_core::hub::{accent, quests, skills::HubSkill};
use orvale_core::theme::{self, Rgb, EMBER};
use orvale_core::{biome_names, glyphs, seasons};
use terrane_app::game::HudFeed;
use terrane_app::menu::{look, plate, sprite};

/// The plate's width, in points, right-aligned under the minimap block (Nate, 17 Dec: roomy rows, less width).
const WIDTH: f32 = 196.0;
/// Gap under the minimap block, in points.
const GAP: f32 = 14.0;
/// Space kept clear at the bottom: the bottom-right buttons (top at 109 points up, `book::hud_buttons`) and 24 more.
const BUTTONS_CLEAR: f32 = 109.0 + 24.0;
/// Windows shorter than this leave out the XP lines.
const GAINS_MIN_HEIGHT: f32 = 800.0;
/// Height of a one-line row, a section title, the quest row, and the space between sections, in points.
const ROW: f32 = 24.0;
/// A section title is the tooltips' centred `[ TITLE ]` divider, whose row is 26 high (`hud_tip_bar::heading_divider`).
const TITLE: f32 = 26.0;
const QUEST: f32 = 62.0;
const SECTION_GAP: f32 = 6.0;
const PAD: f32 = 12.0;
/// Size of a glyph's pixel, in points: a 14 pixel glyph is 14 points across.
const GLYPH_PX: f32 = 1.0;
/// Size of the value face. The default face is Chakra Petch SemiBold (the tooltips' bold), see `ValueFace`.
const VALUE: f32 = 14.5;
/// Seconds a row takes to appear or leave, and a number to count.
const SLIDE: f32 = 0.32;
const COUNT: f32 = 0.3;
/// How far a row travels in from the right, in points.
const TRAVEL: f32 = 26.0;
/// Seconds a changed value stays lit.
const FLASH: f32 = 0.9;

const DAWN: Rgb = [183, 156, 240];
const RAIN: Rgb = [94, 216, 232];
const SNOW: Rgb = [200, 228, 255];
const GREEN: Rgb = [143, 212, 106];
const ROSE: Rgb = [232, 138, 160];
const SKY: Rgb = [140, 190, 245];
const PANEL_BG: Rgb = theme::PANEL;
/// A glyph per season from the unused weather range of Nate's set: a sprouting bud, the sun, a falling leaf, a snowflake.
const SEASON_GLYPHS: [&str; 4] = ["E09A", "E09F", "E09C", "E09E"];

/// What a row says at its right (or, for the biome, in place of a label).
#[derive(Clone, Debug, PartialEq)]
enum Val {
    /// Words, drawn as they are.
    Text(String),
    /// A count: drawn as `pre`, the animated number, then `suf`.
    Count {
        n: f32,
        pre: &'static str,
        suf: String,
    },
}

/// One row's content. Kept after the row leaves so it can fold away showing what it showed.
#[derive(Clone, Debug, PartialEq)]
enum Spec {
    /// Glyph, label, value, and the glyph's and value's colours.
    Line {
        glyph: &'static str,
        label: String,
        value: Val,
        ghue: Rgb,
        vhue: Rgb,
    },
    /// The glyph and one big coloured name (the biome).
    Name {
        glyph: &'static str,
        name: String,
        hue: Rgb,
    },
    /// The open quest: its name, the goal's label, and the goal's count with a bar.
    Quest {
        name: &'static str,
        goal: String,
        have: u32,
        need: u32,
    },
}

impl Spec {
    fn height(&self) -> f32 {
        match self {
            Spec::Quest { .. } => QUEST,
            _ => ROW,
        }
    }
}

/// Sections in drawing order, with the title each one carries.
/// Each is drawn through `hud_tip_bar::heading_divider`, so the colour codes are chat codes: `&6` is gold.
const SECTIONS: [&str; 4] = ["&6WORLD", "&6PLACES", "&6QUEST", "&6SESSION"];

/// The face values and the biome name are set in. Nate asked for a readable face in place of the pixel one (17 Dec);
/// a capture preset suffix `+font_<name>` picks one so the choices can be shot side by side in one launch, and
/// `ORVALE_SIDE_FONT=<name>` does the same in a normal run. Every face here is already bundled (SIL OFL).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ValueFace {
    /// Chakra Petch SemiBold, the tooltips' bold.
    #[default]
    ChakraBold,
    /// Chakra Petch Regular, the tooltips' body.
    Chakra,
    /// Spectral SemiBold, the body serif's bold.
    SpectralBold,
    /// Spectral Regular, as the labels.
    Spectral,
    /// Marcellus, the display face.
    Marcellus,
    /// Micro 5, the old pixel face.
    Micro5,
}

impl ValueFace {
    pub const ALL: [ValueFace; 6] = [
        ValueFace::ChakraBold,
        ValueFace::Chakra,
        ValueFace::SpectralBold,
        ValueFace::Spectral,
        ValueFace::Marcellus,
        ValueFace::Micro5,
    ];

    pub fn key(self) -> &'static str {
        match self {
            ValueFace::ChakraBold => "chakra_bold",
            ValueFace::Chakra => "chakra",
            ValueFace::SpectralBold => "spectral_bold",
            ValueFace::Spectral => "spectral",
            ValueFace::Marcellus => "marcellus",
            ValueFace::Micro5 => "micro5",
        }
    }

    pub fn from_key(k: &str) -> Option<ValueFace> {
        ValueFace::ALL.into_iter().find(|f| f.key() == k)
    }

    fn font(self, size: f32) -> egui::FontId {
        let fam = |n: &str| egui::FontFamily::Name(n.into());
        match self {
            ValueFace::ChakraBold => egui::FontId::new(size, fam("tip-bold")),
            ValueFace::Chakra => egui::FontId::new(size, fam("tip")),
            ValueFace::SpectralBold => egui::FontId::new(size + 1.0, fam("bold")),
            ValueFace::Spectral => look::body_font(size + 1.0),
            ValueFace::Marcellus => look::display_font(size + 0.5),
            ValueFace::Micro5 => look::number_font(22.0),
        }
    }
}

/// A row for this frame: its section, a key that never changes, and what it says now (None: nothing to say).
struct Slot {
    section: usize,
    key: &'static str,
    spec: Option<Spec>,
}

#[derive(Default)]
struct State {
    /// The first frame draws nothing so everything slides in once the plate has been seen.
    warm: bool,
    /// What each row last said, so it can fold away.
    last: HashMap<&'static str, Spec>,
    /// The skill XP when the session began.
    base: Option<[u64; 6]>,
    /// The quest read, kept a quarter second so the board is not rebuilt every frame.
    quest: Option<(f32, Option<QuestLine>)>,
}

#[derive(Clone, Debug, PartialEq)]
struct QuestLine {
    name: &'static str,
    goal: String,
    have: u32,
    need: u32,
}

#[derive(Default)]
pub struct InfoSide {
    state: RefCell<State>,
    /// A capture preset sets this: made-up gains, bed and companion, so the shot shows every section.
    demo: bool,
    /// The face for values (`ValueFace`).
    face: ValueFace,
}

impl InfoSide {
    /// Capture presets: `hud_info_side` poses session gains, a bed and a companion's level by hand.
    /// `+font_<face>` picks the value face for the shot (`ValueFace::key`).
    pub fn preset(&mut self, name: &str) {
        let mut parts = name.split('+');
        if parts.next() == Some("hud_info_side") {
            self.demo = true;
            // Drop the cached quest: a capture's clock can stand still, so the cache would never expire.
            self.state.get_mut().quest = None;
            for p in parts {
                if let Some(f) = p.strip_prefix("font_").and_then(ValueFace::from_key) {
                    self.face = f;
                }
            }
        }
    }

    /// The face from `ORVALE_SIDE_FONT`, read once; a preset's choice wins.
    fn face(&self) -> ValueFace {
        static ENV: std::sync::OnceLock<Option<ValueFace>> = std::sync::OnceLock::new();
        let env = *ENV.get_or_init(|| {
            std::env::var("ORVALE_SIDE_FONT")
                .ok()
                .and_then(|k| ValueFace::from_key(&k))
        });
        if self.face != ValueFace::default() {
            self.face
        } else {
            env.unwrap_or_default()
        }
    }

    pub fn ui(&self, ctx: &Context, profile: &Profile, feed: &HudFeed, column: Rect, now: f32) {
        let screen = ctx.content_rect();
        let slots = self.slots(profile, feed, screen.height(), now);

        // Where the plate may sit: under the minimap block, above the buttons.
        let top_min = if column.height() > 0.0 {
            column.bottom() + GAP
        } else {
            screen.top() + 16.0
        };
        let max_h = (screen.bottom() - BUTTONS_CLEAR - top_min).max(0.0);
        let slots = fit(slots, max_h);

        let mut st = self.state.borrow_mut();
        let warm = st.warm;
        st.warm = true;
        // Only a changed row is copied into the map: a settled plate clones nothing (perf audit, 17 Dec).
        for s in &slots {
            if let Some(spec) = &s.spec {
                if st.last.get(s.key) != Some(spec) {
                    st.last.insert(s.key, spec.clone());
                }
            }
        }

        // Presence of each row and section, eased.
        let mut present = Vec::with_capacity(slots.len());
        for s in &slots {
            let t = ctx.animate_bool_with_time_and_easing(
                Id::unique(("side-row", s.key)),
                warm && s.spec.is_some(),
                SLIDE,
                egui::emath::easing::cubic_out,
            );
            present.push(t);
        }
        let mut section_t = [0.0_f32; SECTIONS.len()];
        for (i, t) in section_t.iter_mut().enumerate() {
            let any = warm && slots.iter().any(|s| s.section == i && s.spec.is_some());
            *t = ctx.animate_bool_with_time_and_easing(
                Id::unique(("side-section", i)),
                any,
                SLIDE,
                egui::emath::easing::cubic_out,
            );
        }

        // The plate's height from the eased parts.
        let mut body = 0.0_f32;
        let mut shown_sections = 0;
        for (i, &sec) in section_t.iter().enumerate() {
            if sec < 0.002 {
                continue;
            }
            shown_sections += 1;
            body += sec * (TITLE + if shown_sections > 1 { SECTION_GAP } else { 0.0 });
            for (s, &t) in slots.iter().zip(&present) {
                if s.section == i && t > 0.002 {
                    if let Some(spec) = st.last.get(s.key) {
                        body += t * spec.height();
                    }
                }
            }
        }
        if shown_sections == 0 {
            return;
        }
        let height = body + 2.0 * (PAD - 2.0);
        let width = WIDTH;
        let right = if column.width() > 0.0 {
            column.right()
        } else {
            screen.right() - 16.0
        };
        // Centred on the screen's middle, kept between the minimap block and the buttons.
        let top = (screen.center().y - height * 0.5)
            .min(screen.bottom() - BUTTONS_CLEAR - height)
            .max(top_min);
        let rect = Rect::from_min_size(Pos2::new(right - width, top), Vec2::new(width, height));
        let painter = ctx.layer_painter(LayerId::new(Order::Foreground, Id::unique("info-side")));
        plate::panel(&painter, rect, 1.0);

        let (x0, x1) = (rect.left() + PAD, rect.right() - PAD);
        let mut y = rect.top() + PAD - 2.0;
        let mut first = true;
        let face = self.face();
        for (i, title) in SECTIONS.iter().enumerate() {
            let sec = section_t[i];
            if sec < 0.002 {
                continue;
            }
            if !first {
                y += sec * SECTION_GAP;
            }
            first = false;
            // The title: the tooltips' centred `[ TITLE ]` divider, fading in and unfolding with its section.
            let th = sec * TITLE;
            let clip = Rect::from_min_size(Pos2::new(rect.left(), y), Vec2::new(rect.width(), th));
            let tp = painter.with_clip_rect(clip.intersect(rect));
            crate::hud_tip_bar::heading_divider(
                &tp,
                rect.left() + 4.0,
                rect.right() - 4.0,
                y - (1.0 - sec) * TITLE * 0.5,
                title,
                EMBER,
                sec,
            );
            y += th;

            for (s, &t) in slots.iter().zip(&present) {
                if s.section != i || t < 0.002 {
                    continue;
                }
                let Some(spec) = st.last.get(s.key) else {
                    continue;
                };
                let h = t * spec.height();
                // A row folding away is clipped to its shrinking box so it does not overlap the next one.
                let clip = Rect::from_min_size(
                    Pos2::new(rect.left(), y),
                    Vec2::new(rect.width(), h.max(0.0)),
                );
                let row = painter.with_clip_rect(clip.intersect(rect));
                let at = Pos2::new(x0 + (1.0 - t) * TRAVEL, y);
                draw_row(ctx, &row, s.key, spec, at, x1 + (1.0 - t) * TRAVEL, t, face);
                y += h;
            }
        }
    }

    /// Every row this frame, in order, each with what it says or None.
    fn slots(&self, profile: &Profile, feed: &HudFeed, screen_h: f32, now: f32) -> Vec<Slot> {
        let mut v: Vec<Slot> = Vec::new();
        let mut put = |section: usize, key: &'static str, spec: Option<Spec>| {
            v.push(Slot { section, key, spec })
        };

        // WORLD
        let biome = feed.biome.map(|b| Spec::Name {
            glyph: "E067",
            name: biome_names::name(b).to_string(),
            hue: bright(biome_names::color(b), 0.45),
        });
        put(0, "biome", biome);
        // The season (Nate, 17 Dec): its name, its own glyph and colour, and the days it has left.
        let season = (feed.season % 4) as usize;
        let sc = bright(seasons::COLOURS[season], 0.3);
        let days = feed.season_days_left;
        put(
            0,
            "season",
            Some(Spec::Line {
                glyph: SEASON_GLYPHS[season],
                label: seasons::NAMES[season].to_string(),
                value: Val::Count {
                    n: days as f32,
                    pre: "",
                    suf: if days == 1 { " day left" } else { " days left" }.to_string(),
                },
                ghue: sc,
                vhue: sc,
            }),
        );
        let moon = (!feed.sun_up).then(|| {
            let lit = (1.0 - (std::f32::consts::TAU * feed.moon_phase).cos()) * 0.5;
            Spec::Line {
                glyph: "E029",
                label: moon_name(feed.moon_phase).to_string(),
                value: Val::Count {
                    n: (lit * 100.0).round(),
                    pre: "",
                    suf: "%".to_string(),
                },
                ghue: SKY,
                vhue: SKY,
            }
        });
        put(0, "moon", moon);
        let (code, word, hue) = weather(feed);
        put(
            0,
            "weather",
            Some(Spec::Line {
                glyph: code,
                label: "Weather".to_string(),
                value: Val::Text(word.to_string()),
                ghue: hue,
                vhue: hue,
            }),
        );

        // PLACES
        let place = feed.place.as_ref().map(|p| {
            let d = p.dx.hypot(p.dz);
            Spec::Line {
                glyph: "E067",
                label: p.name.clone(),
                value: if d < 6.0 {
                    Val::Text("Here".to_string())
                } else {
                    Val::Count {
                        n: d.round(),
                        pre: "",
                        suf: format!(" {}", compass(p.dx, p.dz)),
                    }
                },
                ghue: EMBER,
                vhue: theme::GLOW,
            }
        });
        put(1, "place", place);
        let bed = if self.demo {
            Some(212.0)
        } else {
            feed.bed_blocks
        };
        put(
            1,
            "bed",
            Some(match bed {
                Some(d) => Spec::Line {
                    glyph: "E067",
                    label: "Bed".to_string(),
                    value: Val::Count {
                        n: d.round(),
                        pre: "",
                        suf: " blocks".to_string(),
                    },
                    ghue: ROSE,
                    vhue: GREEN,
                },
                None => Spec::Line {
                    glyph: "E067",
                    label: "Bed".to_string(),
                    value: Val::Text("Not set".to_string()),
                    ghue: theme::FAINT,
                    vhue: theme::FAINT,
                },
            }),
        );

        // QUEST
        let quest = self.quest(profile, feed.season, now).map(|q| Spec::Quest {
            name: q.name,
            goal: q.goal,
            have: q.have,
            need: q.need,
        });
        // The capture pose counts under its own key, so its bar shows full value at once rather than easing up from
        // the real count seen before the preset.
        put(2, if self.demo { "quest_demo" } else { "quest" }, quest);

        // SESSION: one row per skill, each present only after it has gained.
        let gains = if screen_h >= GAINS_MIN_HEIGHT {
            self.gains(profile)
        } else {
            Vec::new()
        };
        for (key, skill) in [
            ("gain_general", Skill::General),
            ("gain_farming", Skill::Farming),
            ("gain_foraging", Skill::Foraging),
            ("gain_mining", Skill::Mining),
            ("gain_combat", Skill::Combat),
            ("gain_fishing", Skill::Fishing),
        ] {
            let spec = gains.iter().find(|g| g.0 == skill).map(|&(s, xp)| {
                let (code, hue) = skill_look(s);
                Spec::Line {
                    glyph: code,
                    label: s.name().to_string(),
                    value: Val::Count {
                        n: xp as f32,
                        pre: "+",
                        suf: " XP".to_string(),
                    },
                    ghue: hue,
                    vhue: hue,
                }
            });
            put(3, key, spec);
        }
        let comp = self.companion(profile).map(|(name, level)| Spec::Line {
            glyph: "E041",
            label: name,
            value: Val::Count {
                n: level as f32,
                pre: "Lv ",
                suf: String::new(),
            },
            ghue: ROSE,
            vhue: ROSE,
        });
        put(3, "companion", comp);
        v
    }

    /// The first goal still open on the first open quest, cached for a quarter second.
    fn quest(&self, profile: &Profile, season: u32, now: f32) -> Option<QuestLine> {
        let mut st = self.state.borrow_mut();
        if let Some((at, q)) = &st.quest {
            if now >= *at && now - *at < 0.25 {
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
        // A capture preset shows the bar part filled.
        let q = q.map(|mut q| {
            if self.demo {
                q.have = q.need * 3 / 5;
            }
            q
        });
        st.quest = Some((now, q.clone()));
        q
    }

    /// Skill XP gained since the first frame. A capture preset shows made-up gains.
    fn gains(&self, profile: &Profile) -> Vec<(Skill, u64)> {
        if self.demo {
            return vec![
                (Skill::Mining, 1240),
                (Skill::Foraging, 380),
                (Skill::Farming, 95),
            ];
        }
        let now = profile.buttons.skill_xp;
        let mut st = self.state.borrow_mut();
        let base = st.base.get_or_insert(now);
        // A different save has less XP than the baseline: start the count again from it.
        for (b, n) in base.iter_mut().zip(now) {
            *b = (*b).min(n);
        }
        Skill::ALL
            .iter()
            .filter_map(|&s| {
                let d = now[s.index()] - base[s.index()];
                (d > 0).then_some((s, d))
            })
            .collect()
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

/// Drops whole sections from the bottom until what is shown fits in `max_h` (the rows' full heights, as if settled).
fn fit(mut slots: Vec<Slot>, max_h: f32) -> Vec<Slot> {
    let height = |slots: &[Slot]| -> f32 {
        let mut total = 2.0 * (PAD - 2.0);
        for i in 0..SECTIONS.len() {
            let rows: f32 = slots
                .iter()
                .filter(|s| s.section == i)
                .filter_map(|s| s.spec.as_ref().map(Spec::height))
                .sum();
            if rows > 0.0 {
                total += TITLE + SECTION_GAP + rows;
            }
        }
        total
    };
    // Last section first; WORLD is never dropped.
    for section in [3, 2, 1] {
        if height(&slots) <= max_h {
            break;
        }
        for s in slots.iter_mut().filter(|s| s.section == section) {
            s.spec = None;
        }
    }
    slots
}

#[allow(clippy::too_many_arguments)]
fn draw_row(
    ctx: &Context,
    p: &Painter,
    key: &'static str,
    spec: &Spec,
    at: Pos2,
    x1: f32,
    t: f32,
    face: ValueFace,
) {
    let cy = at.y + ROW * 0.5;
    match spec {
        Spec::Line {
            glyph: code,
            label,
            value,
            ghue,
            vhue,
        } => {
            glyph(p, code, *ghue, Pos2::new(at.x, cy), t);
            plate::text(
                p,
                Pos2::new(at.x + 22.0, cy),
                Align2::LEFT_CENTER,
                label,
                look::body_font(14.0),
                theme::MUTED,
                t,
            );
            let (text, flash) = value_text(ctx, key, value, t);
            plate::text(
                p,
                Pos2::new(x1, cy),
                Align2::RIGHT_CENTER,
                &text,
                face.font(VALUE),
                mix(*vhue, [255, 255, 255], flash * 0.65),
                t,
            );
        }
        Spec::Name {
            glyph: code,
            name,
            hue,
        } => {
            glyph(p, code, *hue, Pos2::new(at.x, cy), t);
            let (_, flash) = value_text(ctx, key, &Val::Text(name.clone()), t);
            plate::text(
                p,
                Pos2::new(at.x + 22.0, cy),
                Align2::LEFT_CENTER,
                name,
                face.font(VALUE),
                mix(*hue, [255, 255, 255], flash * 0.65),
                t,
            );
        }
        Spec::Quest {
            name,
            goal,
            have,
            need,
        } => {
            glyph(p, "E03E", EMBER, Pos2::new(at.x, cy), t);
            plate::text(
                p,
                Pos2::new(at.x + 22.0, cy),
                Align2::LEFT_CENTER,
                &trim(p, name, x1 - (at.x + 22.0), 15.0),
                look::body_font(15.0),
                EMBER,
                t,
            );
            let cy2 = cy + ROW - 2.0;
            let (count, flash) = value_text(
                ctx,
                key,
                &Val::Count {
                    n: *have as f32,
                    pre: "",
                    suf: format!("/{need}"),
                },
                t,
            );
            let cw = plate::measure(p, &count, face.font(VALUE));
            plate::text(
                p,
                Pos2::new(x1, cy2),
                Align2::RIGHT_CENTER,
                &count,
                face.font(VALUE),
                mix(GREEN, [255, 255, 255], flash * 0.65),
                t,
            );
            plate::text(
                p,
                Pos2::new(at.x + 22.0, cy2),
                Align2::LEFT_CENTER,
                &trim(p, goal, x1 - cw - 8.0 - (at.x + 22.0), 13.0),
                look::body_font(13.0),
                theme::MUTED,
                t,
            );
            let frac = ctx.animate_value_with_time(
                Id::unique(("side-bar", key)),
                *have as f32 / (*need).max(1) as f32,
                COUNT,
            );
            let bar = Rect::from_min_max(
                Pos2::new(at.x + 22.0, cy2 + 15.0),
                Pos2::new(x1, cy2 + 23.0),
            );
            let lit = flash;
            bar_fill(p, bar, frac * smooth(t), t, lit);
        }
    }
}

/// The text a value shows this frame (a count's number eased toward its target and, as the row slides in, up from
/// zero), and how lit it is: 1 just after the value changed, fading to 0 over `FLASH` seconds.
fn value_text(ctx: &Context, key: &'static str, v: &Val, t: f32) -> (String, f32) {
    let target = match v {
        Val::Text(s) => hash_f32(s),
        Val::Count { n, .. } => *n,
    };
    let flash = flash(ctx, key, target);
    let out = match v {
        Val::Text(s) => s.clone(),
        Val::Count { n, pre, suf } => {
            let eased = ctx.animate_value_with_time(Id::unique(("side-count", key)), *n, COUNT);
            // The number also rises from zero while the row is arriving.
            let shown = (eased * smooth(t)).round();
            format!("{pre}{}{suf}", thousands(shown.max(0.0) as u64))
        }
    };
    (out, flash)
}

/// 1 right after `target` changes for this row, easing to 0; 0 the first time it is seen.
fn flash(ctx: &Context, key: &'static str, target: f32) -> f32 {
    let id = Id::unique(("side-flash", key));
    let time = ctx.input(|i| i.time);
    let (_, since) = ctx.data_mut(|d| {
        let e = d.get_temp_mut_or_insert_with::<(f32, f64)>(id, || (target, f64::NEG_INFINITY));
        if (e.0 - target).abs() > f32::EPSILON {
            *e = (target, time);
        }
        *e
    });
    let age = (time - since) as f32;
    if age < FLASH {
        ctx.request_repaint();
        (1.0 - age / FLASH).clamp(0.0, 1.0).powi(2)
    } else {
        0.0
    }
}

/// A stable number for a word, so a changed word flashes like a changed count.
fn hash_f32(s: &str) -> f32 {
    s.bytes()
        .fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(u32::from(b))) as f32
        % 100_000.0
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    [0, 1, 2].map(|i| (f32::from(a[i]) + (f32::from(b[i]) - f32::from(a[i])) * t).round() as u8)
}

/// A colour lifted toward white, for hues that are muted for slot edges.
fn bright(c: Rgb, by: f32) -> Rgb {
    mix(c, [255, 255, 255], by)
}

fn skill_look(s: Skill) -> (&'static str, Rgb) {
    let (code, hue) = match s {
        Skill::General => ("E05A", accent::NEUTRAL),
        Skill::Farming => ("E051", accent::of(HubSkill::Farming)),
        Skill::Foraging => ("E054", accent::of(HubSkill::Foraging)),
        Skill::Mining => ("E053", accent::of(HubSkill::Mining)),
        Skill::Combat => ("E050", accent::of(HubSkill::Combat)),
        Skill::Fishing => ("E052", accent::of(HubSkill::Fishing)),
    };
    (code, bright(hue, 0.4))
}

/// The weather's glyph, word and colour from the sky: snow, storm, rain (light, plain, heavy), cloud, wind or clear.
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
    } else if sky.wind > 0.7 {
        ("E029", "Windy", SKY)
    } else if sky.sun_up {
        ("E029", "Clear", theme::GLOW)
    } else {
        ("E029", "Clear", DAWN)
    }
}

/// The moon's name for a phase, 0 new through 0.5 full and back.
fn moon_name(phase: f32) -> &'static str {
    let p = phase.rem_euclid(1.0);
    match (p * 8.0 + 0.5) as u32 % 8 {
        0 => "New moon",
        1 => "Waxing crescent",
        2 => "First quarter",
        3 => "Waxing gibbous",
        4 => "Full moon",
        5 => "Waning gibbous",
        6 => "Last quarter",
        _ => "Waning crescent",
    }
}

/// The compass point from the player toward (dx east, dz south): north is toward lower z, as on the map.
fn compass(dx: f32, dz: f32) -> &'static str {
    const NAMES: [&str; 8] = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];
    let deg = dx.atan2(-dz).to_degrees().rem_euclid(360.0);
    NAMES[((deg / 45.0).round() as usize) % 8]
}

/// 1240 as "1,240".
fn thousands(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// `text` cut with an ellipsis so it fits in `room` points at body size `size`.
fn trim(p: &Painter, text: &str, room: f32, size: f32) -> String {
    let font = look::body_font(size);
    if plate::measure(p, text, font.clone()) <= room {
        return text.to_string();
    }
    let mut s: String = text.to_string();
    while !s.is_empty() && plate::measure(p, &format!("{s}…"), font.clone()) > room {
        s.pop();
    }
    format!("{}…", s.trim_end())
}

/// A glyph centred on `at.y`, faded toward the plate's colour by `fade` (the glyph painter has no alpha).
fn glyph(painter: &Painter, code: &str, hue: Rgb, at: Pos2, fade: f32) {
    let g = glyphs::glyph(code);
    sprite::draw_mono(
        painter,
        &g[..],
        mix(PANEL_BG, hue, fade),
        at - Vec2::new(0.0, 7.0 * GLYPH_PX),
        GLYPH_PX,
    );
}

/// The quest bar (17 Dec): a carved track with tick marks at each quarter, a fill that runs from deep moss to bright
/// green with a light top edge and a bright leading edge, and a sweep of light across the fill just after it grows.
/// A full bar turns gold. One mesh, a few dozen vertices.
fn bar_fill(painter: &Painter, r: Rect, frac: f32, fade: f32, lit: f32) {
    let frac = frac.clamp(0.0, 1.0);
    let done = frac >= 0.999;
    let (deep, top) = if done {
        ([150, 104, 40], theme::GLOW)
    } else {
        ([46, 98, 52], GREEN)
    };
    let mut m = egui::Mesh::default();
    let quad = |m: &mut egui::Mesh, r: Rect, l: egui::Color32, rgt: egui::Color32| {
        let i = m.vertices.len() as u32;
        m.colored_vertex(r.left_top(), l);
        m.colored_vertex(r.right_top(), rgt);
        m.colored_vertex(r.right_bottom(), rgt);
        m.colored_vertex(r.left_bottom(), l);
        m.add_triangle(i, i + 1, i + 2);
        m.add_triangle(i, i + 2, i + 3);
    };
    let flat = |m: &mut egui::Mesh, r: Rect, c: egui::Color32| quad(m, r, c, c);
    // Track: a rule-coloured frame, the dark well, a shadow along its top.
    flat(&mut m, r.expand(1.0), look::alpha(theme::RULE, fade));
    flat(&mut m, r, look::alpha(theme::SHADE, fade));
    flat(
        &mut m,
        Rect::from_min_size(r.min, Vec2::new(r.width(), 2.0)),
        look::alpha([0, 0, 0], 0.25 * fade),
    );
    let w = (r.width() * frac).round();
    if w >= 1.0 {
        let f = Rect::from_min_size(r.min, Vec2::new(w, r.height()));
        let end = mix(deep, top, frac.max(0.35));
        let start = look::mix(deep, top, 0.15);
        quad(
            &mut m,
            f,
            start.gamma_multiply(fade),
            look::color(end).gamma_multiply(fade),
        );
        // Light top edge and a darker bottom edge give the fill a bevel.
        flat(
            &mut m,
            Rect::from_min_size(f.min, Vec2::new(w, 2.0)),
            look::alpha([255, 255, 255], 0.28 * fade),
        );
        flat(
            &mut m,
            Rect::from_min_max(Pos2::new(f.left(), f.bottom() - 1.0), f.max),
            look::alpha([0, 0, 0], 0.22 * fade),
        );
        // The leading edge.
        if !done {
            flat(
                &mut m,
                Rect::from_min_max(Pos2::new(f.right() - 2.0, f.top()), f.right_bottom()),
                look::alpha([235, 255, 220], 0.75 * fade),
            );
        }
        // A sweep of light across the fill while a new count is lit.
        if lit > 0.01 {
            let x = f.left() + (1.0 - lit) * (w + 24.0) - 12.0;
            let a = look::alpha([255, 255, 255], 0.45 * lit * fade);
            let z = look::alpha([255, 255, 255], 0.0);
            let l = Rect::from_min_max(
                Pos2::new((x - 12.0).max(f.left()), f.top()),
                Pos2::new(x.clamp(f.left(), f.right()), f.bottom()),
            );
            let rr = Rect::from_min_max(
                Pos2::new(x.clamp(f.left(), f.right()), f.top()),
                Pos2::new((x + 12.0).min(f.right()), f.bottom()),
            );
            if l.width() > 0.0 {
                quad(&mut m, l, z, a);
            }
            if rr.width() > 0.0 {
                quad(&mut m, rr, a, z);
            }
        }
    }
    // Ticks at each quarter, carved over track and fill alike.
    for q in 1..4 {
        let x = (r.left() + r.width() * q as f32 / 4.0).round();
        flat(
            &mut m,
            Rect::from_min_max(Pos2::new(x, r.top() + 2.0), Pos2::new(x + 1.0, r.bottom())),
            look::alpha(theme::NIGHT, 0.55 * fade),
        );
    }
    painter.add(Shape::mesh(m));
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
    fn weather_follows_the_sky() {
        let mut s = HudFeed {
            sun_up: true,
            ..HudFeed::default()
        };
        assert_eq!(weather(&s).1, "Clear");
        s.overcast = 0.7;
        assert_eq!(weather(&s).1, "Cloudy");
        s.overcast = 0.0;
        s.wind = 0.9;
        assert_eq!(weather(&s).1, "Windy");
        s.rain = 0.2;
        assert_eq!(weather(&s).1, "Light rain");
        s.rain = 0.9;
        assert_eq!(weather(&s).1, "Storm");
        s.rain = 0.0;
        s.snow = 0.9;
        assert_eq!(weather(&s).1, "Heavy snow");
    }

    #[test]
    fn the_compass_points_north_toward_lower_z() {
        assert_eq!(compass(0.0, -10.0), "N");
        assert_eq!(compass(10.0, 0.0), "E");
        assert_eq!(compass(0.0, 10.0), "S");
        assert_eq!(compass(-10.0, -10.0), "NW");
    }

    #[test]
    fn the_moon_has_eight_names() {
        assert_eq!(moon_name(0.0), "New moon");
        assert_eq!(moon_name(0.5), "Full moon");
        assert_eq!(moon_name(0.99), "New moon");
        assert_eq!(moon_name(0.25), "First quarter");
    }

    #[test]
    fn a_crowded_plate_drops_the_last_sections_first() {
        let line = || {
            Some(Spec::Line {
                glyph: "E029",
                label: String::new(),
                value: Val::Text(String::new()),
                ghue: [0; 3],
                vhue: [0; 3],
            })
        };
        let slots = vec![
            Slot {
                section: 0,
                key: "a",
                spec: line(),
            },
            Slot {
                section: 1,
                key: "b",
                spec: line(),
            },
            Slot {
                section: 3,
                key: "c",
                spec: line(),
            },
        ];
        let kept = fit(
            slots,
            2.0 * (PAD - 2.0) + 2.0 * (TITLE + SECTION_GAP + ROW) + 1.0,
        );
        let shown: Vec<_> = kept
            .iter()
            .filter(|s| s.spec.is_some())
            .map(|s| s.key)
            .collect();
        assert_eq!(shown, vec!["a", "b"]);
    }

    #[test]
    fn the_capture_pose_fills_the_quest_bar_part_way() {
        let mut side = InfoSide::default();
        let p = Profile::default();
        let _ = side.quest(&p, 2, 0.0);
        side.preset("hud_info_side+font_spectral");
        assert_eq!(side.face, ValueFace::Spectral);
        let q = side.quest(&p, 2, 0.0).unwrap();
        assert!(q.have > 0 && q.have < q.need, "{q:?}");
    }

    #[test]
    fn a_new_profile_has_an_open_quest_and_no_gains() {
        let side = InfoSide::default();
        let p = Profile::default();
        assert!(side.quest(&p, 2, 0.0).is_some());
        assert!(side.gains(&p).is_empty());
    }
    /// Bench (ignored in normal runs): `cargo test --release -p orvale_game info_side_bench -- --ignored --nocapture`.
    /// Draws the full demo plate for 600 frames in a headless egui context and prints CPU time per frame (layout and
    /// painting, then tessellation) and the vertex count the plate hands the GPU.
    #[test]
    #[ignore]
    fn info_side_bench() {
        let ctx = Context::default();
        terrane_app::menu::look::apply(&ctx);
        let mut side = InfoSide::default();
        side.preset("hud_info_side");
        let p = Profile::default();
        let feed = HudFeed {
            season: 3,
            sun_up: true,
            turn_minutes: 12.4,
            bed_blocks: Some(212.0),
            biome: Some(terrane_core::terrain::Biome::Forest),
            moon_phase: 0.3,
            season_days_left: 4,
            place: Some(terrane_app::game::HudPlace {
                name: "Spawn".into(),
                dx: 40.0,
                dz: -90.0,
            }),
            ..Default::default()
        };
        let column = Rect::from_min_size(Pos2::new(1060.0, 16.0), Vec2::new(204.0, 230.0));
        let input = |t: f64| egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 900.0))),
            time: Some(t),
            ..Default::default()
        };
        // Warm up: fonts load and every row slides in and settles.
        for i in 0..120 {
            let _ = ctx.run_ui(input(i as f64 / 60.0), |ui| {
                side.ui(ui.ctx(), &p, &feed, column, i as f32 / 60.0)
            });
        }
        let n = 600;
        let (mut run, mut tess, mut verts) = (0.0_f64, 0.0_f64, 0usize);
        for i in 120..120 + n {
            let t = i as f64 / 60.0;
            let a = std::time::Instant::now();
            let out = ctx.run_ui(input(t), |ui| {
                side.ui(ui.ctx(), &p, &feed, column, t as f32)
            });
            let b = std::time::Instant::now();
            let prims = ctx.tessellate(out.shapes, out.pixels_per_point);
            let c = std::time::Instant::now();
            run += (b - a).as_secs_f64();
            tess += (c - b).as_secs_f64();
            verts = prims
                .iter()
                .map(|p| match &p.primitive {
                    egui::epaint::Primitive::Mesh(m) => m.vertices.len(),
                    _ => 0,
                })
                .sum();
        }
        println!(
            "info_side_bench: run {:.1} us/frame, tessellate {:.1} us/frame, {} vertices",
            run / n as f64 * 1e6,
            tess / n as f64 * 1e6,
            verts
        );
    }
}
