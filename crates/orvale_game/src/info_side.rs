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
//! Icons are Nate's glyphs (`orvale_core::glyphs`), values are Micro 5 (`look::number_font`), names Spectral, section
//! titles Marcellus. The window calls `Game::info_side_ui` with the profile and the frame's `HudFeed`.
use std::cell::RefCell;
use std::collections::HashMap;

use egui::{Align2, Context, Id, LayerId, Order, Painter, Pos2, Rect, Shape, Stroke, Vec2};
use orvale_core::buttons::Skill;
use orvale_core::gameplay::companion;
use orvale_core::gameplay::profile::Profile;
use orvale_core::hub::{accent, quests, skills::HubSkill};
use orvale_core::theme::{self, Rgb, EMBER};
use orvale_core::{biome_names, glyphs, seasons};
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
/// Height of a one-line row, a section title, the quest row, and the space between sections, in points.
const ROW: f32 = 24.0;
const TITLE: f32 = 22.0;
const QUEST: f32 = 58.0;
const SECTION_GAP: f32 = 6.0;
const PAD: f32 = 12.0;
/// Size of a glyph's pixel, in points: a 14 pixel glyph is 14 points across.
const GLYPH_PX: f32 = 1.0;
/// Size of the pixel face for values. Micro 5 snaps to a multiple of 11 (`look::number_font`).
const VALUE: f32 = 22.0;
/// Seconds a row takes to appear or leave, and a number to count.
const SLIDE: f32 = 0.32;
const COUNT: f32 = 0.7;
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
const SECTIONS: [&str; 4] = ["WORLD", "PLACES", "QUEST", "SESSION"];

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
    /// The quest read, kept half a second so the board is not rebuilt every frame.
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
}

impl InfoSide {
    /// Capture presets: `hud_info_side` poses session gains, a bed and a companion's level by hand.
    pub fn preset(&mut self, name: &str) {
        if name.split('+').next() == Some("hud_info_side") {
            self.demo = true;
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
        for s in &slots {
            if let Some(spec) = &s.spec {
                st.last.insert(s.key, spec.clone());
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
        let width = column.width().max(MIN_W);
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
        for (i, title) in SECTIONS.iter().enumerate() {
            let sec = section_t[i];
            if sec < 0.002 {
                continue;
            }
            if !first {
                y += sec * SECTION_GAP;
            }
            first = false;
            // The title: ember small caps with a fading line, sliding in with its section.
            let th = sec * TITLE;
            let slide = (1.0 - sec) * TRAVEL;
            let cy = y + th * 0.5;
            let clip = Rect::from_min_size(Pos2::new(rect.left(), y), Vec2::new(rect.width(), th));
            let tp = painter.with_clip_rect(clip.intersect(rect));
            plate::text(
                &tp,
                Pos2::new(x0 + slide, cy),
                Align2::LEFT_CENTER,
                title,
                look::display_font(12.0),
                EMBER,
                sec,
            );
            let tw = plate::measure(&tp, title, look::display_font(12.0));
            title_line(&tp, x0 + tw + 8.0 + slide, x1 + slide, cy, sec);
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
                draw_row(ctx, &row, s.key, spec, at, x1 + (1.0 - t) * TRAVEL, t);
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
        let next = (feed.season + 1) % 4;
        let nc = bright(seasons::COLOURS[next as usize], 0.3);
        put(
            0,
            "season",
            Some(Spec::Line {
                glyph: "E03F",
                label: format!("{} in", seasons::NAMES[next as usize]),
                value: Val::Count {
                    n: feed.season_days_left as f32,
                    pre: "",
                    suf: if feed.season_days_left == 1 {
                        " day"
                    } else {
                        " days"
                    }
                    .to_string(),
                },
                ghue: nc,
                vhue: nc,
            }),
        );
        let sun_hue = if feed.sun_up { theme::GLOW } else { DAWN };
        put(
            0,
            "sun",
            Some(Spec::Line {
                glyph: "E020",
                label: if feed.sun_up {
                    "Sunset in"
                } else {
                    "Sunrise in"
                }
                .to_string(),
                value: if feed.turn_minutes.is_finite() {
                    Val::Count {
                        n: feed.turn_minutes,
                        pre: if feed.turn_minutes < 1.0 { "<" } else { "" },
                        suf: " min".to_string(),
                    }
                } else {
                    Val::Text("Paused".to_string())
                },
                ghue: sun_hue,
                vhue: sun_hue,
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
        put(2, "quest", quest);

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

fn draw_row(ctx: &Context, p: &Painter, key: &'static str, spec: &Spec, at: Pos2, x1: f32, t: f32) {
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
                look::number_font(VALUE),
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
                look::number_font(VALUE),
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
            let cw = plate::measure(p, &count, look::number_font(VALUE));
            plate::text(
                p,
                Pos2::new(x1, cy2),
                Align2::RIGHT_CENTER,
                &count,
                look::number_font(VALUE),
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
                Pos2::new(at.x + 22.0, cy2 + 14.0),
                Pos2::new(x1, cy2 + 20.0),
            );
            bar_fill(p, bar, frac * smooth(t), t);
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

/// A bar: a carved track and a fill with a light top edge.
fn bar_fill(painter: &Painter, r: Rect, frac: f32, fade: f32) {
    painter.rect_filled(r, 0.0, look::alpha(theme::SHADE, fade));
    painter.rect_stroke(
        r,
        0.0,
        Stroke::new(1.0_f32, look::alpha(theme::RULE, fade)),
        egui::StrokeKind::Outside,
    );
    let fill = Rect::from_min_size(
        r.min,
        Vec2::new(r.width() * frac.clamp(0.0, 1.0), r.height()),
    );
    painter.rect_filled(fill, 0.0, look::alpha(GREEN, fade));
    painter.rect_filled(
        Rect::from_min_size(fill.min, Vec2::new(fill.width(), 2.0)),
        0.0,
        look::alpha([255, 255, 255], 0.3 * fade),
    );
}

/// The line after a section title: ember at its start, fading to nothing.
fn title_line(painter: &Painter, x0: f32, x1: f32, y: f32, fade: f32) {
    if x1 - x0 < 6.0 {
        return;
    }
    let mut mesh = egui::Mesh::default();
    let (a, b) = (look::alpha(EMBER, 0.55 * fade), look::alpha(EMBER, 0.0));
    for (x, c) in [(x0, a), (x1, b)] {
        mesh.colored_vertex(Pos2::new(x, y - 0.5), c);
        mesh.colored_vertex(Pos2::new(x, y + 0.5), c);
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 2, 3);
    painter.add(Shape::mesh(mesh));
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
    fn a_new_profile_has_an_open_quest_and_no_gains() {
        let side = InfoSide::default();
        let p = Profile::default();
        assert!(side.quest(&p, 2, 0.0).is_some());
        assert!(side.gains(&p).is_empty());
    }
}
