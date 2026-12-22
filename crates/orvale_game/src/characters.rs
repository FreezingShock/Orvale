//! The character screen: after a world is chosen, the player's characters stand round the forge fire in the hall, the
//! chosen one in front and the rest smaller and greyed to each side. New flies the camera through the corridor to the
//! founding chamber, where the five races stand round the plinth and one is picked and named. The staging (where the
//! figures and the camera are) is `orvale_core::character_stage`; this file is the state, the egui over the scene, and
//! the conversion to the window's generic `Scene`.

use egui::{Align2, Color32, Context, CornerRadius, Pos2, Rect, Sense, Stroke, Vec2};
use orvale_core::character::Kind;
use orvale_core::character_pose;
use orvale_core::character_stage::{Stage, PUSH_SECONDS};
use orvale_core::gameplay::inventory::Stack;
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
/// The colour the chosen figure is warmed towards: firelight.
const WARM: [u8; 3] = [255, 226, 170];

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
    /// How visible the buttons are, 0 to 1: they fade in with the screen and fade out while the camera travels or Play pushes in.
    btn: f32,
    /// Seconds the last tick advanced.
    dt: f32,
    /// Where the characters folder lives (the saves folder). None in a capture: nothing is read or written.
    root: Option<std::path::PathBuf>,
    /// The character chosen to play, once Play was pressed.
    pub active: Option<u64>,
    /// A fixed camera (eye, look) instead of the stage's, for captures that prove what lies outside the hall.
    fixed: Option<([f32; 3], [f32; 3])>,
    /// Back was pressed on the carousel: the caller closes the screen.
    pub back: bool,
    /// The figures of the carousel for the nameplates: card slot, feet, size and how far greyed.
    plates: Vec<(usize, [f32; 3], f32, f32)>,
    /// Every figure on screen: its slot and feet, for working out which way a turn goes.
    figs: Vec<(usize, [f32; 3])>,
}

/// The world x that divides the rotunda's carousel from the chamber's ring of races.
fn race_split() -> f32 {
    orvale_core::character_hall::world([80.0, 0.0, 0.0])[0]
}

fn skill_key(skill: orvale_core::hub::skills::HubSkill) -> String {
    format!("skill_{}", skill.key())
}

/// A race's colour as small text: lifted well toward cream, since the bare hue on the night sky read at under 3 to 1.
fn words(accent: [u8; 3]) -> Color32 {
    look::mix(accent, orvale_core::theme::CREAM, 0.55)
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
            .take(orvale_core::character_stage::MAX_CARDS)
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
            btn: 0.0,
            dt: 0.0,
            age: 0.0,
            back: false,
            fixed: None,
            root: None,
            active: None,
            plates: Vec::new(),
            figs: Vec::new(),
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
        self.dt = dt;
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
                // The chosen figure is warmed towards firelight; the others are pulled towards grey.
                tint: {
                    let t = (f.grey / 0.15).clamp(0.0, 1.0);
                    let mix = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t) as u8;
                    [
                        mix(WARM[0], GREY[0]),
                        mix(WARM[1], GREY[1]),
                        mix(WARM[2], GREY[2]),
                    ]
                },
                tint_amount: f.grey.max(0.07 * (1.0 - (f.grey / 0.15).clamp(0.0, 1.0))),
                holds: Some(character_pose::held_key(f.kind).to_string()),
            })
            .collect();
        self.figs = v.figs.iter().map(|f| (f.slot, f.at)).collect();
        self.plates = v
            .figs
            .iter()
            .filter(|f| f.at[0] < race_split())
            .map(|f| (f.slot, f.at, f.size, f.grey))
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
    pub fn ui(&mut self, ctx: &Context, profile: &mut Profile, fov_deg: f32) -> Vec<Act> {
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
        let step = |s: &mut Select, d: isize| s.turn(d);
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
                            "Each one keeps its own skills and pack. The hall holds eight."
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
                    words(accent).gamma_multiply(fade),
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

                // Clicking the left or right side of the screen turns the carousel. The zones are registered first, so
                // the panel, the arrows and the buttons (registered after) take their own clicks.
                if settled && !busy && self.play_at.is_none() {
                    self.side_zones(ui, screen, creating);
                }
                if settled && self.play_at.is_none() {
                    let panel = self.stats_panel(ui, screen, accent, profile);
                    if !creating && !self.stage.travelling() && !busy {
                        if let Some(slot) = self.nameplates(ui, screen, fov_deg, fade, panel) {
                            self.stage.select_card(slot);
                        }
                    }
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
    fn stats_panel(
        &self,
        ui: &mut egui::Ui,
        screen: Rect,
        accent: [u8; 3],
        profile: &Profile,
    ) -> Option<Rect> {
        let p = ui.painter();
        let (race, name, level) = if self.creating() {
            (self.race_in_front(), String::new(), 1)
        } else {
            let Some(card) = self.cards.get(self.stage.card()) else {
                return None;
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
        // The starting kit as a row of real slots: the gear first, then the pouch, in order.
        let kit = if self.creating() {
            kit_stacks(race)
        } else {
            Vec::new()
        };
        let slot = KIT_SLOT
            .min((w - 44.0 - KIT_GAP * (kit.len().max(1) as f32 - 1.0)) / kit.len().max(1) as f32);
        let kit_h = if kit.is_empty() {
            0.0
        } else {
            14.0 + 22.0 + slot + 6.0
        };
        let h = 130.0 + rows * 26.0 + perk.size().y + kit_h;
        let r = Rect::from_min_size(
            Pos2::new(screen.max.x - w - 40.0, screen.center().y - h / 2.0 - 20.0),
            Vec2::new(w, h),
        );
        panel(p, r, accent);
        // The panel takes the clicks over it, so the side zones behind do not turn the carousel (registered before
        // the slots, which then still see the pointer).
        ui.interact(r, egui::Id::new("char_panel_absorb"), Sense::click());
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
            words(accent),
        );
        y += 62.0;
        p.line_segment(
            [Pos2::new(x, y), Pos2::new(r.max.x - 22.0, y)],
            Stroke::new(1.0, look::color(accent).gamma_multiply(0.45)),
        );
        y += 16.0;
        for (stat, value) in race.buffs {
            let col = stats::colour(*stat);
            // The stat's own glyph first, then its name.
            terrane_app::menu::sprite::draw_mono_centred(
                p,
                stat.icon(),
                col,
                Pos2::new(x + 8.0, y + 8.0),
                1.0,
            );
            let label = p.layout_no_wrap(
                stat.name().to_string(),
                look::body_font(16.0),
                look::color([226, 220, 206]),
            );
            let label_end = x + 24.0 + label.size().x;
            p.galley(
                Pos2::new(x + 24.0, y + 8.0 - label.size().y / 2.0),
                label,
                Color32::WHITE,
            );
            // The value in the pixel number face and the stat's colour.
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
            // A dotted leader from the name to the value. The dots sit on one grid for the whole panel, so they line
            // up from row to row.
            let (from, to) = (label_end + 8.0, r.max.x - 22.0 - width - 8.0);
            let step = 6.0;
            let mut dx = x + ((from - x) / step).ceil() * step;
            while dx < to {
                p.circle_filled(
                    Pos2::new(dx, y + 8.0 + 6.0),
                    1.0,
                    look::color([226, 220, 206]).gamma_multiply(0.35),
                );
                dx += step;
            }
            y += 26.0;
        }
        y += 6.0;
        let perk_h = perk.size().y;
        p.galley(Pos2::new(x, y), perk, Color32::WHITE);
        if self.creating() {
            y += perk_h + 14.0;
            self.kit_row(ui, x, y, slot, &kit, accent, profile);
        }
        Some(r)
    }

    /// "Starts with" and the kit's slots in one row, each the size of a bag slot with its count, and the item's own
    /// tooltip while the pointer is on it.
    #[allow(clippy::too_many_arguments)]
    fn kit_row(
        &self,
        ui: &mut egui::Ui,
        x: f32,
        y: f32,
        slot: f32,
        kit: &[Stack],
        accent: [u8; 3],
        profile: &Profile,
    ) {
        if kit.is_empty() {
            return;
        }
        let p = ui.painter().clone();
        p.text(
            Pos2::new(x, y + 8.0),
            Align2::LEFT_CENTER,
            "Starts with",
            look::body_font(14.0),
            words(accent),
        );
        let top = y + 22.0;
        for (i, stack) in kit.iter().enumerate() {
            let r = Rect::from_min_size(
                Pos2::new(x + i as f32 * (slot + KIT_GAP), top),
                Vec2::splat(slot),
            );
            let resp = ui.interact(r, egui::Id::new(("char_kit", i)), Sense::hover());
            terrane_app::hud::paint_slot(&p, r, Some(stack), false, None, resp.hovered());
            if let (true, Some(at)) = (resp.hovered(), ui.ctx().input(|i| i.pointer.hover_pos())) {
                terrane_app::hud::show_tip(ui.ctx(), stack, at, Some(profile));
            }
        }
    }

    /// The camera's right-hand direction in the world (flat), from the scene's eye and look point.
    fn screen_right(&self) -> [f32; 3] {
        let f = [
            self.scene.look[0] - self.scene.eye[0],
            0.0,
            self.scene.look[2] - self.scene.eye[2],
        ];
        let l = (f[0] * f[0] + f[2] * f[2]).sqrt().max(1e-6);
        // right = forward x up
        [-f[2] / l, 0.0, f[0] / l]
    }

    /// Turn the carousel one place towards the left (-1) or right (+1) of the SCREEN. Whether the next card stands
    /// on the right depends on the ring and the camera, so it is read from where the figures are: the card after the
    /// front one against the card before it.
    fn turn(&mut self, screen_dir: isize) {
        let creating = self.creating();
        let n = if creating {
            Kind::ALL.len()
        } else {
            self.cards.len()
        } as isize;
        if n < 2 {
            return;
        }
        let front = if creating {
            self.stage.race()
        } else {
            self.stage.card()
        } as isize;
        let right = self.screen_right();
        let side = |slot: isize| -> Option<f32> {
            let slot = slot.rem_euclid(n) as usize;
            self.figs
                .iter()
                .find(|f| f.0 == slot && ((f.1[0] < race_split()) != creating))
                .map(|f| f.1[0] * right[0] + f.1[2] * right[2])
        };
        // +1 is on the right when the next card sits further right on the screen than the previous one.
        let plus_is_right = match (side(front + 1), side(front - 1)) {
            (Some(a), Some(b)) if (a - b).abs() > 1e-3 => a > b,
            _ => true,
        };
        let d = if plus_is_right {
            screen_dir
        } else {
            -screen_dir
        };
        if creating {
            self.stage.step_race(d);
        } else {
            self.stage.step_card(d);
        }
    }

    /// The two side zones: a click on the left 28% of the screen turns to the previous character, on the right 28%
    /// to the next. A soft edge glow shows the zone under the pointer.
    fn side_zones(&mut self, ui: &mut egui::Ui, screen: Rect, creating: bool) {
        let count = if creating {
            Kind::ALL.len()
        } else {
            self.cards.len()
        };
        if count < 2 {
            return;
        }
        let w = screen.width() * 0.28;
        for dir in [-1isize, 1] {
            let r = if dir < 0 {
                Rect::from_min_size(screen.min, Vec2::new(w, screen.height()))
            } else {
                Rect::from_min_size(
                    Pos2::new(screen.max.x - w, screen.min.y),
                    Vec2::new(w, screen.height()),
                )
            };
            let resp = ui.interact(r, egui::Id::new(("char_side", dir)), Sense::click());
            let hot = ui.ctx().animate_bool_with_time(
                egui::Id::new(("char_side_hot", dir)),
                resp.hovered(),
                0.15,
            );
            if resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if hot > 0.0 {
                // A strip of fading light along the screen's edge.
                let n = 12;
                for i in 0..n {
                    let k = i as f32 / n as f32;
                    let a = (1.0 - k) * (1.0 - k) * 46.0 * hot;
                    let sw = w * 0.35 / n as f32;
                    let x = if dir < 0 {
                        r.min.x + sw * i as f32
                    } else {
                        r.max.x - sw * (i + 1) as f32
                    };
                    ui.painter().rect_filled(
                        Rect::from_min_size(Pos2::new(x, r.min.y), Vec2::new(sw + 1.0, r.height())),
                        0.0,
                        Color32::from_rgba_unmultiplied(255, 236, 196, a as u8),
                    );
                }
            }
            if resp.clicked() {
                self.turn(dir);
            }
        }
    }

    /// A plate over the chosen character and over its neighbours (smaller and dimmer): the name, then the race's skill
    /// glyph with the race and level. Placed by projecting the figure's head through the scene's camera.
    fn nameplates(
        &self,
        ui: &mut egui::Ui,
        screen: Rect,
        fov_deg: f32,
        fade: f32,
        avoid: Option<Rect>,
    ) -> Option<usize> {
        type V = [f32; 3];
        let sub = |a: V, b: V| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
        let dot = |a: V, b: V| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let cross = |a: V, b: V| {
            [
                a[1] * b[2] - a[2] * b[1],
                a[2] * b[0] - a[0] * b[2],
                a[0] * b[1] - a[1] * b[0],
            ]
        };
        let unit = |a: V| {
            let l = dot(a, a).sqrt();
            if l > 1e-6 {
                [a[0] / l, a[1] / l, a[2] / l]
            } else {
                a
            }
        };
        let eye = self.scene.eye;
        let to_look = sub(self.scene.look, eye);
        if dot(to_look, to_look) < 1e-6 {
            return None;
        }
        let fwd = unit(to_look);
        let right = unit(cross(fwd, [0.0, 1.0, 0.0]));
        let up = cross(right, fwd);
        let tan_y = (fov_deg.to_radians() / 2.0).tan();
        let aspect = screen.width() / screen.height().max(1.0);
        let project = |w: V| -> Option<Pos2> {
            let v = sub(w, eye);
            let z = dot(v, fwd);
            if z < 0.5 {
                return None;
            }
            Some(Pos2::new(
                screen.center().x + dot(v, right) / (z * tan_y * aspect) * screen.width() / 2.0,
                screen.center().y - dot(v, up) / (z * tan_y) * screen.height() / 2.0,
            ))
        };
        // Each plate with its figure's feet, for the click areas after they are all placed.
        let mut spots: Vec<(usize, Rect, Pos2, bool)> = Vec::new();
        let p = ui.painter().clone();
        let p = &p;
        // The back figures first, so a near plate lies over a far one.
        let mut order: Vec<&(usize, [f32; 3], f32, f32)> = self.plates.iter().collect();
        order.sort_by(|a, b| {
            let d = |f: &(usize, [f32; 3], f32, f32)| {
                let v = sub(f.1, eye);
                dot(v, v)
            };
            d(b).total_cmp(&d(a))
        });
        for &&(slot, at, size, grey) in &order {
            // The chosen one and the ones beside it: the ring's own sizes are 1.0, 0.87, 0.74.
            if size < 0.8 {
                continue;
            }
            let Some(card) = self.cards.get(slot) else {
                continue;
            };
            let head = [at[0], at[1] + 1.95 * size + 0.35, at[2]];
            let Some(top) = project(head) else {
                continue;
            };
            let (sx, sy) = (top.x, top.y);
            if size > 0.95 {
                // The chosen figure stands in a pool of warm light on the floor.
                let ground = unit([fwd[0], 0.0, fwd[2]]);
                let at_r = [at[0] + right[0] * 1.1, at[1], at[2] + right[2] * 1.1];
                let at_f = [at[0] + ground[0] * 1.1, at[1], at[2] + ground[2] * 1.1];
                if let (Some(c), Some(pr), Some(pf)) = (project(at), project(at_r), project(at_f)) {
                    let (rx, ry) = (
                        (pr.x - c.x).abs(),
                        (pf.y - c.y).abs().max(rx_floor(pr.x - c.x)),
                    );
                    let n = 16;
                    for i in 0..n {
                        let k = 1.0 - i as f32 / n as f32;
                        p.add(egui::Shape::ellipse_filled(
                            c,
                            Vec2::new(rx * k, ry * k),
                            Color32::from_rgba_unmultiplied(255, 206, 128, (3.0 * fade) as u8),
                        ));
                    }
                }
            }
            // The chosen plate is full size, the neighbours' smaller and dimmer.
            let chosen = size > 0.95;
            let k = if chosen { 1.0 } else { 0.86 };
            let a = fade * (1.0 - 0.45 * grey);
            let race = race::of(card.kind);
            let accent = race.colour();
            let name_font = look::display_font(21.0 * k);
            let sub_font = look::body_font(13.5 * k);
            let name = p.layout_no_wrap(
                card.name.clone(),
                name_font,
                look::color([244, 234, 208]).gamma_multiply(a),
            );
            let line = format!("{} \u{b7} Lv {}", race.name, card.level);
            let sub = p.layout_no_wrap(line, sub_font, words(accent).gamma_multiply(a));
            let glyph_w = 22.0 * k;
            let w = name.size().x.max(sub.size().x + glyph_w) + 26.0 * k;
            let h = name.size().y + sub.size().y + 16.0 * k;
            let mut r = Rect::from_center_size(Pos2::new(sx, sy - h / 2.0 - 6.0), Vec2::new(w, h));
            // A plate that would lie under the stats panel slides left of it; its pointer still finds the head.
            if let Some(av) = avoid {
                if r.expand(6.0).intersects(av) {
                    r = r.translate(Vec2::new(av.min.x - 10.0 - r.max.x, 0.0));
                }
            }
            if let Some(feet) = project(at) {
                spots.push((slot, r, feet, chosen));
            }
            let round = CornerRadius::same((8.0 * k) as u8);
            p.rect_filled(
                r.translate(Vec2::new(0.0, 3.0)),
                round,
                Color32::from_black_alpha((80.0 * a) as u8),
            );
            p.rect_filled(
                r,
                round,
                Color32::from_rgba_unmultiplied(22, 18, 34, (218.0 * a) as u8),
            );
            p.rect_stroke(
                r,
                round,
                Stroke::new(
                    if chosen { 1.5 } else { 1.0 },
                    look::color(accent).gamma_multiply(if chosen { 0.9 * a } else { 0.55 * a }),
                ),
                egui::StrokeKind::Inside,
            );
            let top = r.min.y + 6.0 * k;
            p.galley(
                Pos2::new(r.center().x - name.size().x / 2.0, top),
                name.clone(),
                Color32::WHITE,
            );
            let row_w = glyph_w + sub.size().x;
            let row_x = r.center().x - row_w / 2.0;
            let row_y = top + name.size().y + 2.0 * k;
            if let Some(g) = orvale_core::glyphs::skill_glyph(&skill_key(race.skill)) {
                terrane_app::menu::sprite::draw_mono_centred(
                    p,
                    g,
                    accent,
                    Pos2::new(row_x + glyph_w / 2.0 - 3.0 * k, row_y + sub.size().y / 2.0),
                    1.3 * k,
                );
            }
            p.galley(Pos2::new(row_x + glyph_w, row_y), sub, Color32::WHITE);
            // A small pointer down to the head.
            let tip = Pos2::new(
                sx.clamp(r.min.x + 10.0 * k, r.max.x - 10.0 * k),
                r.max.y + 5.0 * k,
            );
            p.add(egui::Shape::convex_polygon(
                vec![
                    Pos2::new(tip.x - 5.0 * k, r.max.y - 0.5),
                    Pos2::new(tip.x + 5.0 * k, r.max.y - 0.5),
                    tip,
                ],
                Color32::from_rgba_unmultiplied(22, 18, 34, (218.0 * a) as u8),
                Stroke::NONE,
            ));
        }
        // A click area for every neighbour: its plate, its figure down to the feet and some clearance round both, cut
        // back so it never covers the chosen character's own area, the stats panel or the buttons.
        let chosen_zone = spots.iter().find(|s| s.3).map(|&(_, r, feet, _)| {
            let half = r.width() / 2.0;
            Rect::from_min_max(
                Pos2::new(r.min.x.min(feet.x - half), r.min.y),
                Pos2::new(r.max.x.max(feet.x + half), feet.y),
            )
        });
        let mut clicked = None;
        for &(slot, r, feet, chosen) in &spots {
            if chosen {
                continue;
            }
            let half = r.width() / 2.0;
            let mut z = Rect::from_min_max(
                Pos2::new(r.min.x.min(feet.x - half), r.min.y),
                Pos2::new(r.max.x.max(feet.x + half), feet.y.max(r.max.y)),
            )
            .expand(26.0);
            let left_of = |a: Rect, b: Rect| a.center().x < b.center().x;
            if let Some(c) = chosen_zone {
                if z.intersects(c) {
                    if left_of(z, c) {
                        z.max.x = z.max.x.min(c.min.x - 6.0);
                    } else {
                        z.min.x = z.min.x.max(c.max.x + 6.0);
                    }
                }
            }
            if let Some(av) = avoid {
                if z.intersects(av) {
                    z.max.x = z.max.x.min(av.min.x - 6.0);
                }
            }
            z = z.intersect(Rect::from_min_max(
                screen.min,
                Pos2::new(screen.max.x, screen.max.y - 120.0),
            ));
            if z.width() < 8.0 || z.height() < 8.0 {
                continue;
            }
            let resp = ui.interact(z, egui::Id::new(("char_neighbour", slot)), Sense::click());
            let hot = ui.ctx().animate_bool_with_time(
                egui::Id::new(("char_neighbour_hot", slot)),
                resp.hovered(),
                0.15,
            );
            if resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if hot > 0.0 {
                let accent = self
                    .cards
                    .get(slot)
                    .map(|c| race::of(c.kind).colour())
                    .unwrap_or([255, 236, 196]);
                p.rect_filled(
                    z,
                    CornerRadius::same(14),
                    look::color(accent).gamma_multiply(0.16 * hot * fade),
                );
                p.rect_stroke(
                    z,
                    CornerRadius::same(14),
                    Stroke::new(1.5, look::color(accent).gamma_multiply(0.6 * hot * fade)),
                    egui::StrokeKind::Inside,
                );
            }
            if resp.clicked() {
                clicked = Some(slot);
            }
        }
        clicked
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
                self.turn(dir);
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
        // The buttons ease with the screen instead of popping: in with the entrance, out as the camera travels or
        // Play pushes in. They take no clicks until they are nearly in, or once they are leaving.
        let leaving = self.stage.travelling() || self.play_at.is_some();
        let target = if leaving { 0.0 } else { fade };
        self.btn += (target - self.btn) * (1.0 - (-self.dt * 16.0).exp());
        if self.btn < 0.01 {
            self.btn = if leaving { 0.0 } else { self.btn };
            if leaving || target < 0.01 {
                return;
            }
        }
        let live = !leaving && self.btn > 0.85;
        let fade = self.btn;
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
            // Enter in the field creates (the arrows keep turning the races until the field is clicked).
            if edit.lost_focus()
                && ui.input(|i| i.key_pressed(egui::Key::Enter))
                && !self.name.trim().is_empty()
            {
                act = Some("Create");
            }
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
            let full =
                *label == "New" && self.cards.len() >= orvale_core::character_stage::MAX_CARDS;
            let enabled = (*label != "Create" || !self.name.trim().is_empty()) && !full && live;
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(slot)
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            child.set_opacity(self.btn);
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
                // `TERRANE_CHARACTER_NAME=<name>` fills the name field, for scripted runs (typing does not reach it).
                self.name = std::env::var("TERRANE_CHARACTER_NAME")
                    .map(|n| n.chars().take(NAME_MAX).collect())
                    .unwrap_or_default();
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
        if self.cards.len() >= orvale_core::character_stage::MAX_CARDS {
            return;
        }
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
        // The new character is not played yet: its file holds its kit, and Play reads it from there.
        *profile = fresh;
        let at = self.cards.len();
        self.cards.push(Card {
            id,
            name,
            kind,
            level: 1,
        });
        self.stage.add_card(kind, at);
        self.stage.select_card(at);
        // Back through the corridor to the rotunda, where the new character stands in front: Play enters the game.
        self.name.clear();
        self.stage.go_pick();
    }
}

fn look_accent(skill: Option<orvale_core::hub::skills::HubSkill>) -> [u8; 3] {
    skill
        .map(orvale_core::hub::accent::of)
        .unwrap_or([236, 228, 206])
}

/// A race's starting kit as the stacks a bag would hold: each gear piece, then each pouch item with its count.
fn kit_stacks(race: &Race) -> Vec<Stack> {
    use orvale_core::gameplay::{data, inventory::find_giveable, item::Gear};
    let mut out = Vec::new();
    for key in race.gear {
        if data::item(key).is_some() {
            out.push(Stack::Gear(Gear::new(key)));
        } else if let Some(g) = find_giveable(key) {
            out.push(Stack::Material {
                key: g.key,
                count: 1,
            });
        }
    }
    for (key, n) in race.loot {
        if let Some(g) = find_giveable(key) {
            out.push(Stack::Material {
                key: g.key,
                count: *n,
            });
        }
    }
    out
}

/// The kit's slot size at most, and the gap between them.
const KIT_SLOT: f32 = 46.0;
const KIT_GAP: f32 = 6.0;

fn item_name(key: &str) -> String {
    let bare = key.rsplit(':').next().unwrap_or(key).replace('_', " ");
    let mut c = bare.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => bare,
    }
}

/// A floor pool seen from a low camera is flat; keep at least a third of its width in height.
fn rx_floor(rx: f32) -> f32 {
    rx.abs() * 0.33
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
        // The hall full: eight characters on eight points round the fire.
        "characters_eight" => {
            let mut cards = s.cards.clone();
            for (name, kind, level) in [
                ("Ivo", Kind::Warden, 31),
                ("Lune", Kind::Elder, 3),
                ("Garr", Kind::Delver, 48),
            ] {
                cards.push(Card {
                    id: 0,
                    name: name.into(),
                    kind,
                    level,
                });
            }
            s = Select::new(cards);
            s.stage.select_card(1);
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    fn cards(n: usize) -> Vec<Card> {
        (0..n)
            .map(|i| Card {
                id: i as u64,
                name: format!("c{i}"),
                kind: Kind::ALL[i % Kind::ALL.len()],
                level: 1,
            })
            .collect()
    }

    /// Where a slot's figure stands across the screen (positive = right), from the camera.
    fn across(s: &Select, slot: usize) -> f32 {
        let r = s.screen_right();
        let f = s
            .figs
            .iter()
            .find(|f| f.0 == slot && f.1[0] < race_split())
            .unwrap();
        f.1[0] * r[0] + f.1[2] * r[2]
    }

    #[test]
    fn a_turn_to_the_right_brings_the_figure_on_the_right_to_the_front() {
        for n in 3..=8 {
            for dir in [-1isize, 1] {
                let mut s = Select::new(cards(n));
                s.settle();
                let front = s.stage.card();
                let here = across(&s, front);
                s.turn(dir);
                let to = s.stage.card();
                let there = across(&s, to);
                assert!(
                    (there - here) * dir as f32 > 0.0,
                    "n {n} dir {dir}: card {front} -> {to} moved the wrong way ({here} -> {there})"
                );
            }
        }
    }
}
