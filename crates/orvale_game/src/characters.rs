//! The character screen: after a world is chosen, the player's characters stand round the forge fire in the hall, the
//! chosen one in front and the rest smaller and greyed to each side. New flies the camera through the corridor to the
//! founding chamber, where the five races stand round the plinth and one is picked and named. The staging (where the
//! figures and the camera are) is `orvale_core::character_stage`; this file is the state, the egui over the scene, and
//! the conversion to the window's generic `Scene`.

use egui::{Align2, Color32, Context, CornerRadius, Pos2, Rect, Sense, Stroke, Vec2};
use orvale_core::character::Kind;
use orvale_core::character_pose;
use orvale_core::character_stage::{Stage, PUSH_SECONDS};
use orvale_core::gameplay::profile::Profile;
use orvale_core::race::{self, Race};
use orvale_core::stats;
use terrane_app::game::{Act, Scene, SceneFigure, SceneLight};
use terrane_app::menu::look;
use terrane_app::menu::widgets::{self, Tone};

/// A character as the list shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    /// The character's id in the characters folder (0 for a sample).
    pub id: u64,
    pub name: String,
    pub kind: Kind,
    pub level: u32,
}

/// Seconds the cover holds, then fades.
const COVER_HOLD: f32 = 0.5;
const COVER_FADE: f32 = 0.45;

/// The longest a character's name may be.
const NAME_MAX: usize = 16;

/// The hall's own light, whatever the world's hour or weather: a deep night sky through the oculus, a soft high moon
/// for ambient, and lanterns at full glow, so the fire and braziers are the warm light of the room.
const HALL_LIGHT: SceneLight = SceneLight {
    hour: 22.0,
    direction: [-0.35, 0.82, 0.3],
    strength: 0.2,
    moon: 0.7,
    night: 1.0,
};

/// The colour a greyed figure is pulled towards.
const GREY: [u8; 3] = [120, 116, 135];

pub struct Select {
    stage: Stage,
    cards: Vec<Card>,
    /// The clock the idle animations and the camera sway run on.
    t: f32,
    last: Option<std::time::Instant>,
    scene: Scene,
    /// The name being typed in the creation view.
    name: String,
    /// When Play was pressed (clock time): the screen leaves once the push-in has finished.
    play_at: Option<f32>,
    /// Seconds since the screen opened: a black cover hides the first frames, before the hall has meshed.
    age: f32,
    /// A fade in from black the first frames, and the screen's own entrance, 0 to 1.
    shown: f32,
    /// Where the characters folder lives (the saves folder). None in a capture: nothing is read or written.
    root: Option<std::path::PathBuf>,
    /// The character chosen to play, once Play or Create was pressed.
    pub active: Option<u64>,
    /// A fixed camera (eye, look) instead of the stage's, for captures that prove what lies outside the hall.
    fixed: Option<([f32; 3], [f32; 3])>,
    /// Back was pressed on the carousel: the caller closes the screen.
    pub back: bool,
}

fn skill_key(skill: orvale_core::hub::skills::HubSkill) -> String {
    format!("skill_{}", skill.key())
}

impl Select {
    /// The screen for the characters saved under `root`.
    pub fn open(root: &std::path::Path) -> Select {
        let cards = orvale_core::save::characters::list(root)
            .into_iter()
            .map(|m| Card {
                id: m.id,
                name: m.name,
                kind: m.kind,
                level: m.level,
            })
            .collect();
        let mut s = Select::new(cards);
        s.root = Some(root.to_path_buf());
        s
    }

    pub fn new(cards: Vec<Card>) -> Select {
        let stage = Stage::new(cards.iter().map(|c| c.kind).collect());
        let mut s = Select {
            stage,
            cards,
            t: 0.0,
            last: None,
            scene: Scene {
                eye: [0.0; 3],
                look: [0.0; 3],
                anchor: None,
                light: Some(HALL_LIGHT),
                figures: Vec::new(),
            },
            name: String::new(),
            play_at: None,
            shown: 0.0,
            age: 0.0,
            back: false,
            fixed: None,
            root: None,
            active: None,
        };
        s.rebuild();
        s
    }

    /// A capture's resting frame: motions settled, the entrance finished.
    pub fn settle(&mut self) {
        self.stage.settle();
        self.shown = 1.0;
        self.age = 9.0;
        self.t = 1.7;
        self.rebuild();
    }

    pub fn stage_mut(&mut self) -> &mut Stage {
        &mut self.stage
    }

    pub fn set_name(&mut self, name: &str) {
        self.name = name.to_string();
    }

    pub fn scene(&self) -> &Scene {
        &self.scene
    }

    /// Whether the creation view is up or the camera is flying there.
    fn creating(&self) -> bool {
        self.stage.in_chamber() || self.stage.travelling()
    }

    /// Advance the clock and the stage.
    pub fn tick(&mut self, now: std::time::Instant) {
        let dt = self
            .last
            .map_or(0.0, |l| now.saturating_duration_since(l).as_secs_f32());
        self.last = Some(now);
        self.t += dt;
        self.age += dt;
        self.shown = (self.shown + dt / 0.6).min(1.0);
        self.stage.step(dt);
        self.rebuild();
    }

    fn rebuild(&mut self) {
        let v = self.stage.view(self.t);
        let figures = v
            .figs
            .iter()
            .map(|f| SceneFigure {
                body: Kind::ALL.iter().position(|&k| k == f.kind).unwrap_or(0),
                at: f.at,
                pose: character_pose::idle(f.kind, self.t + f.phase, f.facing, f.size),
                tint: GREY,
                tint_amount: f.grey,
                holds: Some(character_pose::held_key(f.kind).to_string()),
            })
            .collect();
        let (eye, look) = self.fixed.unwrap_or((v.eye, v.look));
        self.scene = Scene {
            eye,
            look,
            anchor: Some(v.anchor),
            light: Some(HALL_LIGHT),
            figures,
        };
    }

    fn race_in_front(&self) -> &'static Race {
        race::of(Kind::ALL[self.stage.race().min(Kind::ALL.len() - 1)])
    }

    /// The egui over the scene. Returns the acts it asks for (`Resume` when the player goes in).
    pub fn ui(&mut self, ctx: &Context, profile: &mut Profile) -> Vec<Act> {
        // Solid stone plates, never glass: over the lit floor a glass button washes out and reads as disabled.
        terrane_app::menu::liquid::begin(ctx, false);
        let mut acts = Vec::new();
        let screen = ctx.content_rect();
        let creating = self.creating();
        let settled = self.shown >= 1.0;
        let fade = ease(self.shown);
        // The keyboard: arrows turn the carousel, Enter chooses.
        let (left, right, enter) = ctx.input(|i| {
            (
                i.key_pressed(egui::Key::ArrowLeft),
                i.key_pressed(egui::Key::ArrowRight),
                i.key_pressed(egui::Key::Enter),
            )
        });
        let typing = ctx.egui_wants_keyboard_input();
        let busy = self.stage.travelling() || self.play_at.is_some();
        let step = |s: &mut Select, d: isize| {
            if s.creating() {
                s.stage.step_race(d);
            } else {
                s.stage.step_card(d);
            }
        };
        if !busy && !typing {
            if left {
                step(self, -1);
            }
            if right {
                step(self, 1);
            }
        }

        egui::Area::new(egui::Id::new("character_screen"))
            .order(egui::Order::Foreground)
            .fixed_pos(Pos2::ZERO)
            .show(ctx, |ui| {
                ui.set_clip_rect(screen);
                let p = ui.painter().clone();
                let (accent, title, sub) = if creating {
                    let r = self.race_in_front();
                    (r.colour(), "Choose your race", r.title)
                } else {
                    let skill_col = self
                        .cards
                        .get(self.stage.card())
                        .map(|c| race::of(c.kind).colour())
                        .unwrap_or([236, 228, 206]);
                    (
                        skill_col,
                        "Choose your character",
                        if self.cards.is_empty() {
                            "Nobody yet. Press New to make the first."
                        } else {
                            "Each one keeps its own skills and pack."
                        },
                    )
                };
                // A dark band under the header and over the buttons keeps the type readable on the lit hall.
                let band = |top: f32, h: f32, up: bool| {
                    let r = Rect::from_min_size(
                        Pos2::new(screen.min.x, top),
                        Vec2::new(screen.width(), h),
                    );
                    let n = 14;
                    for i in 0..n {
                        let k = i as f32 / n as f32;
                        let a = if up { 1.0 - k } else { k };
                        let seg = Rect::from_min_size(
                            Pos2::new(r.min.x, r.min.y + h * k),
                            Vec2::new(r.width(), h / n as f32 + 1.0),
                        );
                        p.rect_filled(
                            seg,
                            0.0,
                            Color32::from_black_alpha((150.0 * a * a * fade) as u8),
                        );
                    }
                };
                band(screen.min.y, 130.0, true);
                band(screen.max.y - 200.0, 200.0, false);
                // The cover: black while the hall's first chunks mesh, then a fade out. The UI fades in behind it.
                let cover = (1.0 - ((self.age - COVER_HOLD) / COVER_FADE).clamp(0.0, 1.0)).powi(2);
                if cover > 0.0 {
                    ui.ctx()
                        .layer_painter(egui::LayerId::new(
                            egui::Order::Background,
                            egui::Id::new("char_cover"),
                        ))
                        .rect_filled(
                            screen,
                            0.0,
                            Color32::from_black_alpha((255.0 * cover) as u8),
                        );
                }
                let slide = (1.0 - fade) * 18.0;
                p.text(
                    Pos2::new(screen.center().x, screen.min.y + 46.0 - slide),
                    Align2::CENTER_CENTER,
                    title,
                    look::display_font(34.0),
                    look::color([244, 234, 208]).gamma_multiply(fade),
                );
                p.text(
                    Pos2::new(screen.center().x, screen.min.y + 80.0 - slide),
                    Align2::CENTER_CENTER,
                    sub,
                    look::body_font(16.0),
                    look::color(accent).gamma_multiply(fade),
                );
                // A thin rule in the accent under the title, drawn out from the middle.
                let w = 150.0 * fade;
                p.line_segment(
                    [
                        Pos2::new(screen.center().x - w, screen.min.y + 100.0),
                        Pos2::new(screen.center().x + w, screen.min.y + 100.0),
                    ],
                    Stroke::new(2.0, look::color(accent).gamma_multiply(0.7 * fade)),
                );

                if settled && self.play_at.is_none() {
                    self.stats_panel(ui, screen, accent);
                }
                if settled && !self.stage.travelling() && self.play_at.is_none() {
                    self.arrows(ui, screen, creating);
                }
                self.buttons(ui, screen, creating, profile, &mut acts, fade);
            });
        // Enter is Play on the carousel, and Create (with a name typed) in the creation view. The name field does not
        // take Enter on the carousel, so a stale text focus never blocks it.
        if enter && !busy {
            if creating {
                if !self.name.trim().is_empty() {
                    self.create(&mut acts, profile);
                }
            } else if !self.cards.is_empty() {
                self.play(&mut acts, profile);
            }
        }
        // Going in: once the push-in has finished the screen hands over to the world.
        if let Some(at) = self.play_at {
            if self.t >= at + PUSH_SECONDS * 0.9 {
                acts.push(Act::Resume);
                self.play_at = None;
            }
        }
        acts
    }

    /// The panel with the figure in front: name, race, level and the buffs.
    fn stats_panel(&self, ui: &mut egui::Ui, screen: Rect, accent: [u8; 3]) {
        let p = ui.painter();
        let (race, name, level) = if self.creating() {
            (self.race_in_front(), String::new(), 1)
        } else {
            let Some(card) = self.cards.get(self.stage.card()) else {
                return;
            };
            (race::of(card.kind), card.name.clone(), card.level)
        };
        let w = 330.0;
        let rows = race.buffs.len() as f32;
        let perk = p.layout(
            race.perk.to_string(),
            look::body_font(14.0),
            look::color([170, 164, 190]),
            w - 44.0,
        );
        let kit_text = format!(
            "Starts with {}",
            race.gear
                .iter()
                .map(|k| item_name(k))
                .collect::<Vec<_>>()
                .join(", ")
        );
        let kit = p.layout(
            kit_text,
            look::body_font(14.0),
            look::color(accent),
            w - 44.0,
        );
        let kit_h = if self.creating() {
            kit.size().y + 14.0
        } else {
            0.0
        };
        let h = 130.0 + rows * 26.0 + perk.size().y + kit_h;
        let r = Rect::from_min_size(
            Pos2::new(screen.max.x - w - 40.0, screen.center().y - h / 2.0 - 20.0),
            Vec2::new(w, h),
        );
        panel(p, r, accent);
        let x = r.min.x + 22.0;
        let mut y = r.min.y + 28.0;
        let key = skill_key(race.skill);
        if let Some(g) = orvale_core::glyphs::skill_glyph(&key) {
            terrane_app::menu::sprite::draw_glow(
                p,
                Pos2::new(x + 14.0, y + 2.0),
                30.0,
                accent,
                0.9,
            );
            terrane_app::menu::sprite::draw_mono_centred(
                p,
                g,
                accent,
                Pos2::new(x + 14.0, y + 2.0),
                2.0,
            );
        }
        if let Some(g) = race
            .also
            .and_then(|a| orvale_core::glyphs::skill_glyph(&skill_key(a)))
        {
            let c = look_accent(race.also);
            terrane_app::menu::sprite::draw_mono_centred(
                p,
                g,
                c,
                Pos2::new(x + 50.0, y + 2.0),
                2.0,
            );
        }
        let head = if name.is_empty() {
            race.name.to_string()
        } else {
            name
        };
        let hx = x + if race.also.is_some() { 76.0 } else { 44.0 };
        p.text(
            Pos2::new(hx, y + 2.0),
            Align2::LEFT_CENTER,
            head,
            look::display_font(24.0),
            look::color([244, 234, 208]),
        );
        let line = if self.creating() {
            race.title.to_string()
        } else {
            format!("{} \u{b7} Level {}", race.name, level)
        };
        p.text(
            Pos2::new(x, y + 38.0),
            Align2::LEFT_CENTER,
            line,
            look::body_font(14.0),
            look::color(accent),
        );
        y += 62.0;
        p.line_segment(
            [Pos2::new(x, y), Pos2::new(r.max.x - 22.0, y)],
            Stroke::new(1.0, look::color(accent).gamma_multiply(0.45)),
        );
        y += 16.0;
        for (stat, value) in race.buffs {
            let col = stats::colour(*stat);
            p.text(
                Pos2::new(x, y + 8.0),
                Align2::LEFT_CENTER,
                stat.name(),
                look::body_font(16.0),
                look::color([226, 220, 206]),
            );
            // The value in the pixel number face and the stat's colour, with the stat's own glyph in front of it.
            let text = stats::amount_text(*stat, *value);
            let ink = look::color(col);
            let width = look::digits_width(p, &text, 33.0, ink);
            look::paint_digits(
                p,
                Pos2::new(r.max.x - 22.0, y + 8.0),
                Align2::RIGHT_CENTER,
                &text,
                33.0,
                ink,
            );
            terrane_app::menu::sprite::draw_mono_centred(
                p,
                stat.icon(),
                col,
                Pos2::new(r.max.x - 22.0 - width - 14.0, y + 8.0),
                1.0,
            );
            y += 26.0;
        }
        y += 6.0;
        let perk_h = perk.size().y;
        p.galley(Pos2::new(x, y), perk, Color32::WHITE);
        if self.creating() {
            y += perk_h + 14.0;
            p.galley(Pos2::new(x, y), kit, Color32::WHITE);
        }
    }

    /// Arrows beside the front figure: click to turn the carousel, and click a neighbour's side too.
    fn arrows(&mut self, ui: &mut egui::Ui, screen: Rect, creating: bool) {
        let count = if creating {
            Kind::ALL.len()
        } else {
            self.cards.len()
        };
        if count < 2 {
            return;
        }
        let y = screen.max.y - 92.0 + 28.0;
        for (dir, x) in [
            (-1isize, screen.center().x - 330.0),
            (1, screen.center().x + 330.0),
        ] {
            let r = Rect::from_center_size(Pos2::new(x, y), Vec2::splat(54.0));
            let resp = ui.interact(r, egui::Id::new(("char_arrow", dir)), Sense::click());
            let hot = ui.ctx().animate_bool_with_time(
                egui::Id::new(("char_arrow_hot", dir)),
                resp.hovered(),
                0.12,
            );
            let p = ui.painter();
            let rr = r.shrink(6.0 - 3.0 * hot);
            p.rect_filled(
                rr,
                10.0,
                Color32::from_black_alpha(120 + (50.0 * hot) as u8),
            );
            p.rect_stroke(
                rr,
                10.0,
                Stroke::new(
                    1.5,
                    look::color([214, 176, 96]).gamma_multiply(0.5 + 0.5 * hot),
                ),
                egui::StrokeKind::Inside,
            );
            let c = rr.center();
            let s = 9.0;
            let d = dir as f32;
            let pts = vec![
                Pos2::new(c.x - d * s * 0.5, c.y - s),
                Pos2::new(c.x + d * s * 0.7, c.y),
                Pos2::new(c.x - d * s * 0.5, c.y + s),
            ];
            p.add(egui::Shape::convex_polygon(
                pts,
                look::color([244, 234, 208]),
                Stroke::NONE,
            ));
            if resp.clicked() {
                if creating {
                    self.stage.step_race(dir);
                } else {
                    self.stage.step_card(dir);
                }
            }
        }
    }

    /// Back, Play and New along the bottom; in the creation view the name field, Create and Back.
    fn buttons(
        &mut self,
        ui: &mut egui::Ui,
        screen: Rect,
        creating: bool,
        profile: &mut Profile,
        acts: &mut Vec<Act>,
        fade: f32,
    ) {
        if self.shown < 1.0 || self.stage.travelling() || self.play_at.is_some() {
            return;
        }
        let w = 170.0;
        let gap = 18.0;
        let base_y = screen.max.y - 92.0 + (1.0 - fade) * 30.0;
        let mut act: Option<&'static str> = None;
        if creating {
            // The name field above the buttons.
            let field = Rect::from_center_size(
                Pos2::new(screen.center().x, base_y - 52.0),
                Vec2::new(300.0, 38.0),
            );
            let accent = self.race_in_front().colour();
            ui.painter()
                .rect_filled(field, 8.0, Color32::from_black_alpha(160));
            ui.painter().rect_stroke(
                field,
                8.0,
                Stroke::new(1.5, look::color(accent).gamma_multiply(0.8)),
                egui::StrokeKind::Inside,
            );
            let mut name = self.name.clone();
            let mut edit = ui.put(
                field.shrink2(Vec2::new(10.0, 4.0)),
                egui::TextEdit::singleline(&mut name)
                    .font(look::display_font(20.0))
                    .hint_text("Name your character")
                    .frame(egui::Frame::NONE)
                    .horizontal_align(egui::Align::Center)
                    .char_limit(NAME_MAX),
            );
            if edit.changed() {
                self.name = name;
            }
            let _ = &mut edit;
        }
        let labels: &[(&'static str, Tone)] = if creating {
            &[("Back", Tone::Stone), ("Create", Tone::Primary)]
        } else if self.cards.is_empty() {
            &[("Back", Tone::Stone), ("New", Tone::Primary)]
        } else {
            &[
                ("Back", Tone::Stone),
                ("Play", Tone::Primary),
                ("New", Tone::Stone),
            ]
        };
        let total = labels.len() as f32 * w + (labels.len() as f32 - 1.0) * gap;
        let mut x = screen.center().x - total / 2.0;
        for (label, tone) in labels {
            let slot = Rect::from_min_size(Pos2::new(x, base_y), Vec2::new(w, 56.0));
            let enabled = *label != "Create" || !self.name.trim().is_empty();
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(slot)
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            let resp = widgets::button(&mut child, label, *tone, w, enabled, None);
            if resp.clicked() {
                act = Some(label);
            }
            x += w + gap;
        }
        match act {
            Some("Back") if creating => {
                self.stage.go_pick();
            }
            Some("Back") => {
                // Back to the world list: the world screens own that page, so this only leaves the select.
                self.play_at = None;
                self.name.clear();
                self.back = true;
            }
            Some("New") => {
                self.name.clear();
                self.stage.go_create();
            }
            Some("Play") => self.play(acts, profile),
            Some("Create") => self.create(acts, profile),
            _ => {}
        }
    }

    /// Choose the character in front: the camera pushes in, and the screen leaves with it.
    fn play(&mut self, _acts: &mut Vec<Act>, profile: &mut Profile) {
        let Some(card) = self.cards.get(self.stage.card()) else {
            return;
        };
        let (id, kind, name) = (card.id, card.kind, card.name.clone());
        // The character brings its own skills and pack into whichever world was chosen.
        if let Some(saved) = self
            .root
            .as_deref()
            .and_then(|r| orvale_core::save::characters::read_profile(r, id))
        {
            *profile = saved;
        }
        profile.race = Some(kind);
        profile.name = name;
        self.active = Some(id);
        self.stage.push_in();
        self.play_at = Some(self.t);
    }

    /// Make a character of the race in front, with its kit, and go in.
    fn create(&mut self, _acts: &mut Vec<Act>, profile: &mut Profile) {
        let kind = Kind::ALL[self.stage.race().min(Kind::ALL.len() - 1)];
        let name = self.name.trim().to_string();
        if name.is_empty() {
            return;
        }
        // A new character starts clean, with its race's kit and pouch.
        let mut fresh = Profile::default();
        race::give_kit(&mut fresh, kind);
        fresh.race = Some(kind);
        fresh.name = name.clone();
        let mut id = 0;
        if let Some(root) = self.root.as_deref() {
            match orvale_core::save::characters::create(root, &fresh) {
                Ok(new) => id = new,
                Err(e) => eprintln!("character not saved: {e}"),
            }
        }
        *profile = fresh;
        self.active = Some(id);
        let at = self.cards.len();
        self.cards.push(Card {
            id,
            name,
            kind,
            level: 1,
        });
        self.stage.add_card(kind, at);
        self.stage.select_card(at);
        self.stage.push_in();
        self.play_at = Some(self.t);
    }
}

fn look_accent(skill: Option<orvale_core::hub::skills::HubSkill>) -> [u8; 3] {
    skill
        .map(orvale_core::hub::accent::of)
        .unwrap_or([236, 228, 206])
}

fn item_name(key: &str) -> String {
    let bare = key.rsplit(':').next().unwrap_or(key).replace('_', " ");
    let mut c = bare.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => bare,
    }
}

fn ease(t: f32) -> f32 {
    let x = t.clamp(0.0, 1.0);
    1.0 - (1.0 - x).powi(3)
}

/// A bevelled dark panel with an accent edge: a lit top and left edge, a shaded bottom and right, and a glow strip.
fn panel(p: &egui::Painter, r: Rect, accent: [u8; 3]) {
    let round = CornerRadius::same(10);
    p.rect_filled(
        r.translate(Vec2::new(0.0, 5.0)),
        round,
        Color32::from_black_alpha(90),
    );
    p.rect_filled(r, round, Color32::from_rgba_unmultiplied(22, 18, 34, 226));
    p.rect_stroke(
        r,
        round,
        Stroke::new(1.5, look::color(accent).gamma_multiply(0.85)),
        egui::StrokeKind::Inside,
    );
    let inner = r.shrink(5.0);
    p.rect_stroke(
        inner,
        CornerRadius::same(7),
        Stroke::new(1.0, Color32::from_white_alpha(18)),
        egui::StrokeKind::Inside,
    );
    // The accent strip along the top.
    let strip = Rect::from_min_size(
        r.min + Vec2::new(14.0, 0.0),
        Vec2::new(r.width() - 28.0, 3.0),
    );
    p.rect_filled(strip, 1.5, look::color(accent));
}

fn hall_point(local: [f32; 3]) -> [f32; 3] {
    orvale_core::character_hall::world(local)
}

/// The capture presets: `characters_pick` (the carousel, with sample characters), `characters_pick_2` (the third in
/// front), `characters_new` (the creation view) and `characters_new_2` (a different race in front).
pub fn preset(name: &str) -> Option<Select> {
    let sample = vec![
        Card {
            id: 0,
            name: "Brann".into(),
            kind: Kind::Delver,
            level: 14,
        },
        Card {
            id: 0,
            name: "Hild".into(),
            kind: Kind::Warden,
            level: 9,
        },
        Card {
            id: 0,
            name: "Odo".into(),
            kind: Kind::Elder,
            level: 22,
        },
        Card {
            id: 0,
            name: "Marrow".into(),
            kind: Kind::Tidewalker,
            level: 5,
        },
        Card {
            id: 0,
            name: "Tess".into(),
            kind: Kind::Forgewright,
            level: 11,
        },
    ];
    let mut s = Select::new(sample);
    match name {
        "characters_empty" => s = Select::new(Vec::new()),
        "characters_pick" => {}
        // From beyond the hall's east end: looking away over empty space, and looking back at the hall standing alone.
        "characters_outside" => {
            s.fixed = Some((
                hall_point([150.0, 30.0, 64.0]),
                hall_point([200.0, 28.0, 64.0]),
            ));
        }
        "characters_outside_back" => {
            s.fixed = Some((
                hall_point([190.0, 45.0, 120.0]),
                hall_point([70.0, 25.0, 64.0]),
            ));
        }
        "characters_loop" => {
            // The last card in front: the first stands beside it, the list loops.
            s.stage.select_card(4);
        }
        "characters_pick_2" => s.stage.select_card(2),
        "characters_new" => {
            s.stage.go_create();
            s.name = "Ysolde".into();
        }
        "characters_new_2" => {
            s.stage.go_create();
            s.stage.select_race(3);
            s.name = "Ysolde".into();
        }
        _ => return None,
    }
    s.settle();
    Some(s)
}
