//! The player's figure on screen: the dwarf model, its movement effects (dust, sparks, camera kicks), the sprint
//! bar, and the capture showcases that stand dwarves on the plaza for mockup shots.
//!
//! Movement itself is `terrane_core::player`; the pose is `terrane_core::anim`; the camera is
//! `terrane_core::camera`. This file turns their events into effects and builds the frame's figure triangles.
use super::attack::Attack;
use super::hand::Hand;
use super::App;
use crate::actor::{Frame, Model, Particles};
use crate::keys::Action;
use crate::player::Perspective;
use crate::worker::Cmd;
use glam::{Vec2, Vec3};
use orvale_core::character::{dwarf, Kind};
use orvale_core::character_fx as fx;
use orvale_core::combat_moves::{self as combat, Class};
use orvale_core::sword_ability::{self as abilities, ABILITIES};
use orvale_core::theme;
use terrane_core::anim::{Animator, Motion, Pose};
use terrane_core::block::BlockId;
use terrane_core::color::mix_rgb;
use terrane_core::particles::{Anchor, Place, Timeline};
use terrane_core::player::{
    EV_AIR_JUMP, EV_EXHAUSTED, EV_HARD_LAND, EV_JUMP, EV_LAND, EV_MANTLE, EV_SLIDE_START,
    SPRINT_SPEED,
};

/// Dust kicked up from the ground: warm grey-tan, lit like the world.
/// Colours drawn without shading (the Delver's lamp).
pub(crate) const GLOWS: [[u8; 3]; 2] = [[0xFB, 0xD5, 0x8A], [0xFD, 0xFC, 0xC1]];

/// A sword ability as it plays.
struct Live {
    ability: &'static abilities::Ability,
    timeline: Timeline,
    /// The level facing at the press (radians, as `Player::yaw`). The ability keeps it, so turning mid-move does not
    /// bend a dash or a crescent.
    yaw: f32,
    dashing: bool,
    kicked: bool,
}

/// The figure, its effects and the sprint bar's state.
pub(crate) struct Character {
    models: Vec<(Kind, Model)>,
    /// Models with armour merged in, built on demand and kept (one per kind and set of worn pieces).
    armoured: Vec<((Kind, orvale_core::armour_model::Worn), Model)>,
    pub(crate) particles: Particles,
    pub(crate) frame: Frame,
    /// The first-person hand: its swing, bob and sway.
    pub(crate) hand: Hand,
    /// The arm's keyed moves: sword combo, slam, sweep, stab, guard and tool strokes.
    pub(crate) attack: Attack,
    /// The hotbar key selected last frame: a change puts any move away.
    held_key: usize,
    /// An air slam is driving the body down.
    pub(super) slamming: bool,
    /// Which foot the next footprint is under: +1 right, -1 left.
    foot_side: f32,
    /// Seconds to the next puff of the admin's camera markers (see `step`).
    hall_mark: f32,
    /// The sword ability playing: which, its burst timeline, the facing it started with and whether its dash is on.
    ability: Option<Live>,
    /// Seconds left before each ability (by its place in `sword_ability::ABILITIES`) can be used again.
    pub(crate) cooldowns: [f32; ABILITIES.len()],
    /// The held item's point and its direction from the grip, last frame, in world blocks: where `Anchor::Tip`
    /// bursts start and edge sparks run from.
    tip: Option<(Vec3, Vec3)>,
    /// The part of an edge spark owed by the glowing-edge stream.
    edge_owed: f32,
    /// The held blade's last few places on the figure (world), newest last, for the third-person slash trail.
    trail: Vec<glam::Mat4>,
    /// Seconds the stamina bar has been full (the bar fades out after a moment).
    full_for: f32,
    /// The sprint bar as drawn: its fill (eased), the drain trail behind it, and its opacity.
    bar_fill: f32,
    bar_ghost: f32,
    bar_alpha: f32,
    /// Seconds left on the refused-sprint shake: set when sprint is held while the bar is still locked.
    refuse: f32,
    pub(super) time: f32,
    /// Multiplies the body's ground speeds. The stats hook: `orvale_core::gameplay` action speed feeds this later.
    pub(crate) speed: f32,
    /// The player's bow draw (`app/bow.rs`).
    pub(crate) bow: Draw,
    /// The player's fishing line (see "The player's fishing").
    pub(crate) fishing: Fishing,
    /// The meal being eaten (`app/eating.rs`).
    pub(crate) eating: Eating,
}

impl Character {
    pub(crate) fn new() -> Character {
        Character {
            models: Kind::ALL
                .iter()
                .map(|&k| (k, Model::new(&dwarf(k), &GLOWS)))
                .collect(),
            armoured: Vec::new(),
            particles: Particles::default(),
            hall_mark: 0.0,
            frame: Frame::default(),
            hand: Hand::new(),
            attack: Attack::new(),
            held_key: 0,
            slamming: false,
            ability: None,
            cooldowns: [0.0; ABILITIES.len()],
            tip: None,
            edge_owed: 0.0,
            trail: Vec::new(),
            full_for: 0.0,
            bar_fill: 1.0,
            bar_ghost: 1.0,
            bar_alpha: 0.0,
            refuse: 0.0,
            foot_side: 1.0,
            time: 0.0,
            speed: 1.0,
            bow: Default::default(),
            fishing: Default::default(),
            eating: Default::default(),
        }
    }

    pub(crate) fn model(&self, kind: Kind) -> &Model {
        &self
            .models
            .iter()
            .find(|(k, _)| *k == kind)
            .expect("every kind is built")
            .1
    }

    /// Builds the model for `kind` wearing `worn` (set indexes: helmet, chestplate, leggings, boots) if it is new.
    pub(crate) fn ensure_worn(&mut self, kind: Kind, worn: orvale_core::armour_model::Worn) {
        if worn.is_bare() || self.armoured.iter().any(|(k, _)| *k == (kind, worn)) {
            return;
        }
        let rig = orvale_core::armour_model::dwarf_worn(kind, worn);
        self.armoured.push(((kind, worn), Model::new(&rig, &GLOWS)));
    }

    /// The model for `kind` wearing `worn`: the armoured one when `ensure_worn` built it, else the bare dwarf.
    pub(crate) fn model_worn(&self, kind: Kind, worn: orvale_core::armour_model::Worn) -> &Model {
        self.armoured
            .iter()
            .find(|(k, _)| *k == (kind, worn))
            .map_or_else(|| self.model(kind), |(_, m)| m)
    }

    fn dust(&mut self, at: Vec3, n: usize, speed: f32, up: f32, size: f32) {
        fx::dust(&mut self.particles, at.to_array(), n, speed, up, size);
    }

    /// Debris when a block breaks, in the block's own colour (`character_fx::debris`).
    pub(crate) fn break_burst(&mut self, centre: Vec3, rgb: [u8; 3]) {
        fx::debris(&mut self.particles, centre.to_array(), rgb);
    }

    fn sparks(&mut self, at: Vec3, n: usize) {
        fx::sparks(&mut self.particles, at.to_array(), n);
    }

    /// What a stroke of work at a job block throws off (`villagers::jobs::Fx`).
    pub(crate) fn work_fx(&mut self, at: Vec3, what: orvale_core::villagers::jobs::Fx) {
        use orvale_core::villagers::jobs::Fx;
        let at = at.to_array();
        match what {
            Fx::Sparks => fx::sparks(&mut self.particles, at, 7),
            Fx::Chips(rgb) => fx::chips(&mut self.particles, at, rgb, 6),
            Fx::Smoke => fx::smoke(&mut self.particles, at, 4),
            Fx::Sprout => fx::sprout(&mut self.particles, at, 5),
        }
    }

    /// Green motes over a crop that fertilizer just moved on.
    pub(super) fn sprout(&mut self, at: Vec3, n: usize) {
        fx::sprout(&mut self.particles, at.to_array(), n);
    }
}

impl App {
    /// The body the player wears: the race of the chosen character (`Profile.race`), the Delver when none was chosen
    /// (an old save, a capture).
    pub(crate) fn player_kind(&self) -> Kind {
        self.profile.race.unwrap_or(Kind::Delver)
    }

    /// Sounds for the body: footsteps by surface, landings, jumps, slides, and the layers over them (plants at the
    /// legs, water at the feet, worn armour). `sound::steps` decides when feet fall; this feeds it the body and plays
    /// what it answers. Nothing is heard while flying (Creative fly and Spectator) or in a capture run.
    pub(super) fn walk_sounds(&mut self, dt: f32) {
        // A fall of this many blocks a second lands at full force (for trampling; the sound has its own copy).
        const LAND_FULL: f32 = 30.0;
        let b = self.player.body;
        let flying = self.player.flying();
        if b.events & EV_LAND != 0 && !flying {
            // A landing on tilled dirt may trample it; a hard landing is more likely to.
            let force = (b.land_speed / LAND_FULL).clamp(0.1, 1.0);
            self.trample_under_feet(0.35 * force);
        }
        let speed = Vec3::new(b.vel[0], 0.0, b.vel[2]).length();
        let armour = self
            .profile
            .equipment
            .armour
            .iter()
            .filter(|g| g.is_some())
            .count() as f32
            / 4.0;
        let gait = orvale_core::sound::Gait {
            dt,
            speed,
            on_ground: b.on_ground,
            flying,
            crouching: b.crouching,
            sliding: b.sliding,
            feet_y: b.feet[1],
            events: b.events,
            land_speed: b.land_speed,
            ground: self.feet_ground(),
            at_feet: self.feet_blocks.1,
            armour,
            puddle: self.feet_in_puddle(),
        };
        let mut cues = std::mem::take(&mut self.step_cues);
        cues.clear();
        self.footsteps.update(&gait, &mut cues);
        for cue in &cues {
            if matches!(cue.sound, orvale_core::sound::Sound::Step { .. }) && b.on_ground {
                // Each footstep on tilled dirt has a small chance to trample it; running is harder on it.
                let run = ((speed - terrane_core::player::WALK_SPEED)
                    / (terrane_core::player::SPRINT_SPEED - terrane_core::player::WALK_SPEED))
                    .clamp(0.0, 1.0);
                self.trample_under_feet(0.03 + 0.03 * run);
            }
            if matches!(cue.sound, orvale_core::sound::Sound::Step { .. }) && self.feet_in_puddle()
            {
                self.puddle_splash(speed);
            }
            self.play_cue(*cue);
        }
        self.step_cues = cues;
    }

    /// Whether the feet stand in a puddle: dry land under open sky (not roofed, not water), where the standing water
    /// the surface shader draws lies. Footsteps there are watery and splash.
    pub(super) fn feet_in_puddle(&self) -> bool {
        let f = self.player.body.feet;
        if !self.player.body.on_ground || self.player.body.submerged {
            return false;
        }
        let Some((top, water)) = self.rain.top(f[0].floor() as i32, f[2].floor() as i32) else {
            return false;
        };
        // A roof (or a branch) over the feet keeps the rain, and so the puddle, off.
        !water && top <= f[1] + 0.3 && self.weather.puddle_at(f[0], f[2])
    }

    /// A step in a puddle: a flat ring of droplets skating out and a few that jump, at the feet.
    fn puddle_splash(&mut self, speed: f32) {
        let f = self.player.body.feet;
        let at = [f[0], f[1] + 0.03, f[2]];
        let n = 6 + (speed * 0.8) as u32;
        for k in 0..n {
            let ang = k as f32 * std::f32::consts::TAU / n as f32 + f[0];
            let out = 0.6 + 0.12 * speed.min(8.0);
            self.character.particles.add(
                terrane_core::particles::Particle::new(
                    at,
                    [
                        ang.cos() * out,
                        0.5 + 0.12 * speed.min(8.0),
                        ang.sin() * out,
                    ],
                    0.38,
                    0.04,
                    [196, 214, 236],
                )
                .gravity(7.0)
                .drag(3.0)
                .opacity(0.6)
                .curve(terrane_core::particles::Curve::Hold),
            );
        }
    }

    /// The place's sound (`sound::ambient`): asks the world to look around the eye twice a second, and feeds the
    /// ambience the biome, the hour, the season and what the world found. Its cues play like footsteps' (World
    /// slider, panned). Silent in a capture run and after death.
    pub(super) fn ambient_sounds(&mut self, dt: f32) {
        // Seconds between looks around the eye.
        const LISTEN_EVERY: f32 = 0.5;
        if self.capture.is_some() || self.vitals.dead {
            return;
        }
        let eye = self.player.pos;
        self.listen_in -= dt;
        if self.listen_in <= 0.0 {
            self.listen_in = LISTEN_EVERY;
            let _ = self.to_world.send(Cmd::Listen(eye.to_array()));
            self.listen_biome = self.terrain.column(eye.x as i32, eye.z as i32, 0).biome;
        }
        let scene = orvale_core::sound::Scene {
            dt,
            biome: self.listen_biome,
            hour: self.sky.time.hour() as f32,
            season: self.sky.time.season(&self.sky.cal),
            eye_y: eye.y,
            open: self.surround.open,
            water: self.surround.water,
            leaves: self.surround.leaves,
            // The body's own test, every frame: the world's look-around comes only twice a second, and the sound
            // must turn with the picture as the head crosses the surface.
            underwater: self.player.body.submerged,
            falls: self.falls_loud,
            weather: self.weather_scene(eye),
        };
        self.play_splashes();
        self.audio
            .set_muffle(if self.player.body.submerged { 1.0 } else { 0.0 });
        let mut cues = std::mem::take(&mut self.step_cues);
        cues.clear();
        self.ambience.update(&scene, &mut cues);
        for th in self.weather.take_thunder() {
            // Where the bolt struck, against where the camera looks: -1 hard left to 1 hard right.
            let rel = th.azimuth - self.player.yaw;
            let pan = rel.sin().clamp(-1.0, 1.0) * 0.8;
            // A close strike (under a second's delay) cracks before it rolls; a far one only rolls.
            if th.near > 0.7 {
                self.ambience.thunder_crack(th.near, pan, &scene, &mut cues);
            } else {
                self.ambience.thunder(th.near, pan, &scene, &mut cues);
            }
        }
        let ambient = self.settings.ambient_gain();
        for cue in &cues {
            self.audio
                .play_panned(cue.sound, ambient * cue.gain, cue.pan);
        }
        self.step_cues = cues;
    }

    /// Tells the music where the player is: the title screen or the world, the mode, biome, hour, season and rain.
    /// Off in a capture run and on the death screen. The music thread chooses and fades on its own.
    pub(super) fn music_frame(&mut self) {
        use orvale_core::mode::GameMode;
        use orvale_core::music::{Moment, Place};
        let place = if self.capture.is_some() || self.vitals.dead {
            Place::Off
        } else if self.title_showing() {
            Place::Title
        } else {
            Place::World
        };
        let m = Moment {
            place,
            creative: matches!(self.mode.mode(), GameMode::Creative | GameMode::Spectator),
            biome: self.listen_biome,
            hour: self.sky.time.hour() as f32,
            season: self.sky.time.season(&self.sky.cal),
            raining: self.weather.rain() > 0.25,
            realm: self.travel_dimension().unwrap_or(0),
        };
        self.music.set(m, self.settings.music_gain());
    }

    /// The weather as the ambience hears it at the eye: how hard it rains and snows, the wind, and what is over and
    /// around the eye (rain_grid.rs `Cover`).
    fn weather_scene(&self, eye: Vec3) -> orvale_core::sound::WeatherScene {
        let c = self.rain.cover(eye);
        let (_, wind) = self.weather.wind();
        orvale_core::sound::WeatherScene {
            rain: self.weather.rain(),
            snow: self.weather.snow(),
            wind,
            roof: c.covered && !c.leafy,
            under_leaves: c.leafy,
            open: c.open,
            leaves: c.leaves,
            wet: self.weather.wet(),
            fog: self.weather.fog(),
        }
    }

    /// Plays one footstep cue at the World level times its own, at its pan. Nothing in a capture run.
    pub(super) fn play_cue(&mut self, cue: orvale_core::sound::Cue) {
        if self.capture.is_some() {
            return;
        }
        let gain = self.settings.gain_for(cue.sound.category()) * cue.gain;
        self.audio.play_panned(cue.sound, gain, cue.pan);
    }

    /// The block under the feet, for its sound. The world's report (`Msg::Feet`) has the real block; the collision
    /// bits only know solid from water from air, so a full block there reads as stone. Until the world has answered,
    /// or when it says air (it lags a frame or two behind the body), the collision's own answer is used.
    fn feet_ground(&mut self) -> BlockId {
        let near = self.ground_block();
        let (reported, _) = self.feet_blocks;
        if reported == terrane_core::block::AIR {
            near
        } else {
            reported
        }
    }

    /// Asks the world to trample the tilled dirt the feet stand on, with odds `chance` (see `Cmd::Trample`).
    fn trample_under_feet(&mut self, chance: f32) {
        let f = self.player.body.feet;
        let cell = [
            f[0].floor() as i32,
            (f[1] - 0.05).floor() as i32,
            f[2].floor() as i32,
        ];
        let _ = self.to_world.send(Cmd::Trample { cell, chance });
    }

    /// The block the feet stand on, or air when there is none.
    fn ground_block(&mut self) -> BlockId {
        let f = self.player.body.feet;
        // The feet rest on the top of the block below, so look just under them.
        terrane_core::player::Blocks::block(
            &mut self.collision,
            f[0].floor() as i32,
            (f[1] - 0.05).floor() as i32,
            f[2].floor() as i32,
        )
    }

    /// Asks for one sound, at the level the settings give. Nothing is asked for in a capture run, or when there is
    /// no sound (air, or water under a foot). The limits decide whether it plays; the game does not wait for it.
    pub(super) fn play_sound(&mut self, sound: Option<orvale_core::sound::Sound>) {
        if self.capture.is_some() {
            return;
        }
        if let Some(sound) = sound {
            let gain = self.settings.gain_for(sound.category());
            self.audio.play(sound, gain);
        }
    }

    /// Plays the sound of a game event (see `sound::events`), at its category's level.
    pub(super) fn play_event(&mut self, event: orvale_core::sound::Event) {
        self.play_sound(Some(orvale_core::sound::sound_for(event)));
    }

    /// What the selected hotbar stack swings as: a sword, a tool's class, or a bare hand (blocks and materials too).
    pub(super) fn held_class(&self) -> Class {
        let stack = self.profile.hotbar.selected_stack(&self.profile.inventory);
        if stack.is_some_and(crate::hud::model::is_spear) {
            return Class::Spear;
        }
        if stack.is_some_and(crate::hud::model::is_sword) {
            return Class::Sword;
        }
        Class::of_tool(orvale_core::breaking::held(stack).class)
    }

    /// The attack button went down (or a tool is still mining and its last stroke is over): play the move for what is
    /// held and how the body stands. A sword in the air with room below slams, cutting any slash short.
    pub(super) fn attack_press(&mut self) {
        if !self.mode.mode().can_interact() {
            return;
        }
        let b = &self.player.body;
        let air = if b.on_ground || b.fly || b.in_water {
            0.0
        } else {
            self.collision
                .ground_under(b.feet)
                .map_or(f32::MAX, |g| (b.feet[1] - g).max(0.0))
        };
        let class = self.held_class();
        let stance = combat::stance(b.on_ground, b.sliding, b.crouching, air);
        let slam = class == Class::Sword && stance == combat::Stance::Air;
        let started = self.character.attack.press(
            combat::moves(class, stance),
            combat::INPUT_CAP,
            combat::COMBO_LINK,
            slam,
        );
        if slam && started.is_some() {
            self.character.slamming = true;
        }
        if class == Class::Spear && started.is_some() {
            self.own_sound(orvale_core::sound::Creature::SpearJab);
        }
    }

    /// Farming skill XP from a harvest. The Harvest Festival (last day of autumn) pays double for every harvest.
    pub(super) fn farming_xp(&mut self, xp: u64) {
        let festival = orvale_core::calendar::is_harvest_festival(&orvale_core::hub::now());
        let mult = if festival {
            orvale_core::calendar::FESTIVAL_FARMING_XP
        } else {
            1
        };
        self.award_skill_xp(
            orvale_core::buttons::Skill::Farming,
            xp.saturating_mul(mult),
        );
    }

    /// Skill XP with the skill's Wisdom and XP Gain applied, and the level-up effects when it crosses a level.
    pub(super) fn award_skill_xp(&mut self, skill: orvale_core::buttons::Skill, xp: u64) {
        if xp == 0 {
            return;
        }
        let idx = skill.index();
        let lv = |xp: u64| {
            orvale_core::buttons::level_for(xp.saturating_sub(orvale_core::buttons::BASE[idx].xp))
        };
        let before = lv(self.profile.buttons.skill_xp[idx]);
        let xp = orvale_core::stats::xp_with_wisdom(&self.profile, skill, xp);
        self.profile.buttons.skill_xp[idx] = self.profile.buttons.skill_xp[idx].saturating_add(xp);
        if lv(self.profile.buttons.skill_xp[idx]) > before {
            self.play_event(orvale_core::sound::Event::LevelUp);
            self.level_up_fx(orvale_core::buttons::look::colour(skill));
            self.skill_level_card(skill);
        }
    }

    /// The item key of the selected hotbar stack, if it is gear (a sword's `orvale:<metal>_sword`).
    fn held_item_key(&self) -> Option<&'static str> {
        match self
            .profile
            .hotbar
            .selected_stack(&self.profile.inventory)?
        {
            orvale_core::gameplay::inventory::Stack::Gear(g) => g.def().map(|d| d.key),
            _ => None,
        }
    }

    /// The sword ability key: play the held sword's ability if it is off cooldown and there is the mana for it. A
    /// refused press fizzles a little grey puff at the blade so the press is not lost silently.
    pub(super) fn sword_ability(&mut self) {
        if !self.mode.mode().can_interact() || self.game.menu_open() {
            return;
        }
        let Some(ability) = self.held_item_key().and_then(abilities::of) else {
            return;
        };
        let i = ABILITIES
            .iter()
            .position(|a| a.item == ability.item)
            .expect("an ability from the table");
        let max =
            orvale_core::stats::totals(&self.profile).get(orvale_core::stats::Stat::Intelligence);
        // Creative builds and tests freely: no mana is spent there, and no cooldown waits.
        let free = !self.mode.mode().stocks_blocks();
        let ready = free
            || (self.character.cooldowns[i] <= 0.0 && self.vitals.mana(max) >= ability.mana as f32);
        if !ready {
            self.fizzle();
            return;
        }
        self.character.slamming = false;
        let started =
            self.character
                .attack
                .press(ability.moves, combat::INPUT_CAP, combat::COMBO_LINK, true);
        if started.is_none() {
            return;
        }
        if !free {
            self.vitals.spend_mana(ability.mana as f32, max);
            self.character.cooldowns[i] = ability.cooldown;
        }
        self.character.ability = Some(Live {
            ability,
            timeline: Timeline::new(),
            yaw: self.player.yaw,
            dashing: false,
            kicked: false,
        });
        use orvale_core::sound::Event;
        let sound = if ability.item == abilities::CLEAVE.item {
            Event::ArcCleave
        } else if ability.item == abilities::FROSTFALL.item {
            Event::Frostfall
        } else {
            Event::Wildstep
        };
        self.play_event(sound);
    }

    /// A refused ability press: a puff of dull grey motes at the blade.
    fn fizzle(&mut self) {
        self.play_event(orvale_core::sound::Event::Fizzle);
        let place = self.anchor_place(Anchor::Tip, self.player.yaw);
        terrane_core::particles::Burst {
            count: 8,
            speed: [0.4, 1.0],
            push: [0.0, 0.6, 0.0],
            life: [0.3, 0.45],
            size: [0.05, 0.07],
            colors: &[theme::STONE, theme::SLATE],
            gravity: -0.5,
            drag: 3.0,
            curve: terrane_core::particles::Curve::Puff,
            ..terrane_core::particles::BURST
        }
        .emit(&mut self.character.particles, &place);
    }

    /// Where an anchor is this frame, facing `yaw` (the tip faces along the blade).
    fn anchor_place(&self, anchor: Anchor, yaw: f32) -> Place {
        let feet = Vec3::from_array(self.player.body.feet);
        match (anchor, self.character.tip) {
            (Anchor::Feet, _) => Place::yaw(feet.to_array(), yaw),
            (Anchor::Tip, Some((tip, dir))) => Place::facing(tip.to_array(), dir.to_array()),
            (Anchor::Chest | Anchor::Tip, _) => Place::yaw((feet + Vec3::Y * 1.0).to_array(), yaw),
        }
    }

    /// One frame of the sword's effects: cooldowns run down, a playing ability throws its bursts and makes its dash,
    /// and a glowing edge sheds sparks through each stroke.
    fn ability_frame(&mut self, dt: f32, glow: Option<[u8; 3]>) {
        for c in self.character.cooldowns.iter_mut() {
            *c = (*c - dt).max(0.0);
        }
        // The ability playing, if its move is still the one playing.
        let live = self
            .character
            .ability
            .take()
            .filter(|l| self.character.attack.is(l.ability.moves));
        if let Some(mut live) = live {
            let share = self.character.attack.share().map_or(1.0, |(_, t)| t);
            let a = live.ability;
            let mut due = Vec::new();
            live.timeline
                .advance(a.cues, share, dt, |i, n| due.push((i, n)));
            for (i, n) in due {
                let cue = &a.cues[i];
                let place = self.anchor_place(cue.anchor, live.yaw).moved(cue.offset);
                cue.burst
                    .emit_count(&mut self.character.particles, &place, n, None);
            }
            if !live.kicked && share >= a.kick.1 {
                live.kicked = true;
                self.player.orbit.kick(a.kick.0);
                self.creature_ability_hits(a, live.yaw);
            }
            if let Some(d) = a.dash {
                let b = &mut self.player.body;
                let (fx, fz) = (live.yaw.cos(), live.yaw.sin());
                if share >= d.from && share < d.to {
                    live.dashing = true;
                    b.vel[0] = fx * d.speed;
                    b.vel[2] = fz * d.speed;
                    b.vel[1] = b.vel[1].max(-3.0);
                } else if live.dashing {
                    // The dash ends at a run, not a skid across the next ten blocks.
                    live.dashing = false;
                    b.vel[0] = fx * SPRINT_SPEED * 0.6;
                    b.vel[2] = fz * SPRINT_SPEED * 0.6;
                }
            }
            self.character.ability = Some(live);
        }
        // A glowing edge sheds sparks in its colour along the blade through every stroke's hit window.
        let striking = self.character.attack.striking() && self.sword_held();
        match (glow, striking) {
            (Some(rgb), true) => {
                self.character.edge_owed += abilities::EDGE_RATE * dt;
                let n = self.character.edge_owed.floor();
                if n >= 1.0 {
                    self.character.edge_owed -= n;
                    let place = self.anchor_place(Anchor::Tip, self.player.yaw);
                    abilities::EDGE.emit_count(
                        &mut self.character.particles,
                        &place,
                        n as u16,
                        Some(rgb),
                    );
                }
            }
            _ => self.character.edge_owed = 0.0,
        }
    }

    /// True while a fighting weapon is in the hand: a sword or a spear (both strike, trail and sweep for a target).
    pub(super) fn sword_held(&self) -> bool {
        matches!(self.held_class(), Class::Sword | Class::Spear)
    }

    /// Right-click with a sword: raise the guard. Returns true when it took the click.
    pub(super) fn guard_press(&mut self) -> bool {
        if self.held_class() != Class::Sword || !self.mode.mode().can_interact() {
            return false;
        }
        self.character.slamming = false;
        self.character.attack.hold(&combat::GUARD);
        true
    }

    /// One frame of the arm's moves: a changed hotbar key puts the move away, a tool keeps striking while it mines, an
    /// air slam drives the body down and lands with a burst of dust, and the pose offset goes to the figure.
    fn attack_frame(&mut self, dt: f32, digging: bool) {
        let sel = self.profile.hotbar.selected();
        if sel != self.character.held_key {
            self.character.held_key = sel;
            self.character.attack.cancel();
            self.character.slamming = false;
            self.character.ability = None;
        }
        if digging && !self.character.attack.playing() && !self.sword_held() {
            self.attack_press();
        }
        // Attack Speed (base 10 = normal) quickens every stroke: the move's clock runs at that share of real time.
        let swing_k = orvale_core::stats::swing_scale(
            orvale_core::stats::totals(&self.profile).get(orvale_core::stats::Stat::AttackSpeed),
        );
        let events = self
            .character
            .attack
            .update(dt * swing_k, combat::INPUT_CAP);
        // A stroke's hit window opening is when it lands on a creature. An ability lands its own hits.
        if events.hit_open && self.character.ability.is_none() {
            self.creature_strike();
        }
        let held_glow = self.held_item_key().and_then(abilities::edge_glow);
        self.ability_frame(dt, held_glow);
        let mut slam_land = false;
        if self.character.slamming {
            let feet = Vec3::from_array(self.player.body.feet);
            let b = &mut self.player.body;
            let ch = &mut self.character;
            if !ch.attack.is(&combat::SLAM) {
                ch.slamming = false;
            } else if b.on_ground || b.in_water || b.fly {
                ch.slamming = false;
                ch.attack.land();
                ch.attack.hit_stop(if self.settings.combat_feel {
                    orvale_core::combat_feel::STOP_SLAM_EMPTY
                } else {
                    combat::HIT_STOP
                });
                if b.on_ground {
                    slam_land = true;
                    ch.dust(feet, 26, 4.2, 0.35, 0.16);
                    if let Some(rgb) = held_glow {
                        abilities::SLAM_RING.emit_tinted(
                            &mut ch.particles,
                            &Place::yaw((feet + Vec3::Y * 0.15).to_array(), 0.0),
                            rgb,
                        );
                    }
                    self.player.orbit.kick(0.45);
                    slam_land = true;
                }
            } else if ch.attack.holding() {
                b.vel[1] = b.vel[1].min(-combat::SLAM_SPEED);
            } else {
                // The raise: the body hangs a moment at the top before the dive.
                b.vel[1] = b.vel[1].clamp(-1.0, 1.5);
            }
        }
        if slam_land {
            self.creature_slam_hits();
            self.player.bump(0.6);
        }
        let beat = self.character.eating.pose(self.character.attack.beat());
        self.player.act_beat = beat;
        let empty = self
            .profile
            .hotbar
            .selected_stack(&self.profile.inventory)
            .is_none();
        self.character.hand.beat = if empty {
            beat
        } else {
            terrane_core::moves::REST
        };
    }

    pub(super) fn movement_effects(&mut self, dt: f32) {
        let b = self.player.body;
        let ev = b.events;
        let feet = Vec3::from_array(b.feet);
        // The hand swings while a block is being broken (the mining hold), and keeps its bob and sway.
        let digging = self.mining.digging();
        let speed = Vec3::new(b.vel[0], 0.0, b.vel[2]).length();
        // The view is first person once the blend has mostly settled into it: the hand rises then.
        let ready = self.player.view == Perspective::First && self.player.blend >= 0.7;
        // A sword mines with the plain swing; every other hold mines with its own keyed strokes (`attack_frame`).
        let sword_digs = digging && self.sword_held() && !self.character.attack.playing();
        let swing_k = orvale_core::stats::swing_scale(
            orvale_core::stats::totals(&self.profile).get(orvale_core::stats::Stat::AttackSpeed),
        );
        self.character
            .hand
            .update(dt * swing_k, sword_digs, speed, ready);
        self.player.act_working = sword_digs;
        self.attack_frame(dt, digging);
        self.bow_frame(dt);
        self.fishing_frame(dt);
        self.eat_frame(dt);
        // Falling: how far the ground is, for the landing brace (only worked out while falling).
        self.player.ground_gap = if !b.on_ground && !b.fly && b.vel[1] < -4.0 {
            self.collision
                .ground_under(b.feet)
                .map(|g| (b.feet[1] - g).max(0.0))
        } else {
            None
        };
        // The block underfoot, read only on a step or a landing: its colour tints landing dust and footprints.
        let stepped = self.player.pose.footstep || ev & EV_HARD_LAND != 0;
        let under = if stepped && b.on_ground {
            self.ground_block()
        } else {
            terrane_core::block::AIR
        };
        let soft = orvale_core::blocks::def(under)
            .is_some_and(|d| matches!(d.name, "sand" | "snow" | "sand_slab" | "snow_slab"));
        // Sprint held while the bar is still locked below the recover mark: the bar refuses it with a red shake.
        let trying = b.exhausted && self.input.action_held(Action::Sprint);
        let ch = &mut self.character;
        ch.time += dt;
        ch.refuse = if trying && ch.refuse <= 0.0 {
            REFUSE_TIME
        } else {
            (ch.refuse - dt).max(0.0)
        };
        if ev & EV_JUMP != 0 {
            ch.dust(feet, 6, 1.6, 0.4, 0.12);
        }
        if ev & EV_AIR_JUMP != 0 {
            ch.sparks(feet + Vec3::Y * 0.2, 18);
            self.player.orbit.kick(0.25);
        }
        if ev & EV_LAND != 0 {
            let n = ((b.land_speed * 1.2) as usize).clamp(4, 26);
            ch.dust(feet, n, 1.0 + b.land_speed * 0.12, 0.6, 0.14);
            if ev & EV_HARD_LAND != 0 {
                // A big fall: a wide ring of dust and kicked-up chunks in the ground's own colour.
                let ground = orvale_core::blocks::color(under);
                fx::impact(&mut ch.particles, feet.to_array(), ground, b.land_speed);
                self.player.orbit.kick((b.land_speed / 30.0).min(1.0));
                self.player.bump((b.land_speed / 30.0).min(1.0) * 0.6);
            }
        }
        if ev & EV_SLIDE_START != 0 {
            ch.dust(feet, 10, 2.2, 0.5, 0.13);
            self.player.orbit.kick(0.12);
        }
        if ev & EV_MANTLE != 0 {
            if let Some(m) = b.mantle {
                ch.dust(Vec3::from_array(m.to), 8, 1.4, 0.8, 0.1);
            }
        }
        if ev & EV_EXHAUSTED != 0 {
            fx::winded(&mut ch.particles, (feet + Vec3::Y * 1.3).to_array());
        }
        // A dust trail behind a slide, and puffs from a sprinting footstep.
        if b.sliding && b.on_ground {
            fx::slide_trail(&mut ch.particles, feet.to_array(), b.vel);
        }
        if self.player.pose.footstep && b.sprinting && b.on_ground {
            ch.dust(feet, 3, 0.8, 0.5, 0.1);
        }
        // Footprints in soft ground (sand, snow), one per step, left and right in turn, fading over a few seconds.
        if self.player.pose.footstep && b.on_ground && soft {
            let facing = if speed > 0.1 {
                [b.vel[0], 0.0, b.vel[2]]
            } else {
                [self.player.yaw.cos(), 0.0, self.player.yaw.sin()]
            };
            let ground = orvale_core::blocks::color(under);
            fx::footprint(
                &mut ch.particles,
                feet.to_array(),
                facing,
                ground,
                ch.foot_side,
            );
            ch.foot_side = -ch.foot_side;
        }
        // While the player stands inside the character hall's box (only `/admin structure` takes them there), the two
        // places the select screen's camera rests glow: gold for the carousel, aqua for the creation view.
        let cell = [
            feet.x.floor() as i32,
            feet.y.floor() as i32,
            feet.z.floor() as i32,
        ];
        if orvale_core::character_hall::bounds().contains(cell) {
            ch.hall_mark -= dt;
            if ch.hall_mark <= 0.0 {
                ch.hall_mark = 0.1;
                for (i, (eye, _)) in orvale_core::character_stage::camera_marks()
                    .iter()
                    .enumerate()
                {
                    for drop in [0.0, 0.8, 1.6] {
                        let burst = terrane_core::particles::Burst {
                            count: 3,
                            speed: [0.1, 0.3],
                            push: [0.0, 0.5, 0.0],
                            life: [0.5, 0.8],
                            size: [0.5, 0.6],
                            // Lime for the carousel (the hall's trim is gold) and aqua for the creation view.
                            colors: if i == 0 {
                                &[[0x7C, 0xFF, 0x5A]]
                            } else {
                                &[[0x6A, 0xE0, 0xE0]]
                            },
                            glow: true,
                            ..terrane_core::particles::BURST
                        };
                        let at = [eye[0], eye[1] - drop, eye[2]];
                        burst.emit(&mut ch.particles, &Place::yaw(at, 0.0));
                    }
                }
            }
        }
        ch.particles.step(dt);
        if b.stamina >= 1.0 {
            ch.full_for += dt;
        } else {
            ch.full_for = 0.0;
        }
        // The bar: the fill follows stamina closely, a trail lags behind it while draining, and the bar eases in
        // when stamina is used and out a moment after it is full again.
        let ease = |a: f32, b: f32, rate: f32| a + (b - a) * (1.0 - (-rate * dt).exp());
        ch.bar_fill = ease(ch.bar_fill, b.stamina, 18.0);
        ch.bar_ghost = if ch.bar_ghost < ch.bar_fill {
            ch.bar_fill
        } else {
            ease(ch.bar_ghost, ch.bar_fill, 2.5)
        };
        let show = if ch.full_for < 1.0 { 1.0 } else { 0.0 };
        ch.bar_alpha = ease(ch.bar_alpha, show, if show > 0.5 { 10.0 } else { 3.0 });
    }

    /// The first-person hand, when the camera is in first person and the view has settled into it. A capture shows it
    /// only for a `hand_` preset, which also pins the swing, so the frame is the same every run.
    fn first_person_hand(&mut self, frame: &mut Frame) {
        let mut pinned = None;
        let mut pinned_share = None;
        let mut pinned_trail = Vec::new();
        let shot = self
            .capture
            .as_ref()
            .filter(|c| !c.done)
            .map(|c| c.current().name.clone());
        if let Some(name) = &shot {
            if !(name.starts_with("hand_")
                || name.starts_with("fish_")
                || name.starts_with("grip_")
                || name.starts_with("item_"))
            {
                return;
            }
            self.character.hand.settle();
            // `..._rNN` after a pinned bow draw: let go NN hundredths of a second ago (a release filmstrip).
            let (name, rel) = match name.rsplit_once("_r") {
                Some((h, n)) if n.parse::<u32>().is_ok() => (h, n.parse::<u32>().ok()),
                _ => (name.as_str(), None),
            };
            self.character.bow.snap_pull = 1.0;
            self.character.bow.shot_stage = 2;
            self.character.bow.snap_pin = rel.filter(|n| *n > 0).map(|n| n as f32 / 100.0);
            let (head, t) = crate::hud::model::split_swing(name);
            if let Some((set, step)) = crate::hud::model::split_move(head).1 {
                // A keyed move pinned at a share: the plain swing rests and the move's beat poses the item.
                self.character.hand.pin(1.0);
                if let Some((moves, _)) = combat::named(set) {
                    if let Some(mv) = moves.get(step) {
                        pinned = Some(mv.sample(t.unwrap_or(0.45)));
                        pinned_share = Some(t.unwrap_or(0.45));
                        pinned_trail = super::attack::trail_beats(mv, t.unwrap_or(0.45));
                    }
                }
            } else if let Some(t) = t {
                self.character.hand.pin(t);
            } else if name.starts_with("hand_swing") || name.starts_with("item_") {
                self.character.hand.pin(0.45);
            }
        }
        let first = self.player.view == Perspective::First && self.player.blend >= 0.7;
        // The F1 hide takes the held item away with the HUD (instant, it has no edge to slide to).
        if !first || self.game.menu_open() || !self.mode.mode().shows_body() || self.ui_hidden {
            return;
        }
        let fov = self.settings.fov_rad() * self.player.fov;
        let tan = (fov / 2.0).tan();
        let kind = self.player_kind();
        // Conjuring a Thinway: both arms come up and trace circles, and the held item tucks away meanwhile.
        if let Some(arms) = self.gateway.arms() {
            self.character.hand.build_conjure(
                frame,
                kind,
                self.player.pos,
                self.player.view_basis(),
                tan,
                arms,
            );
            return;
        }
        // As in Minecraft: with an item held the view shows the item and no arm; the bare arm is only for an empty hand.
        if self
            .profile
            .hotbar
            .selected_stack(&self.profile.inventory)
            .is_none()
        {
            if let Some(b) = pinned {
                self.character.hand.beat = b;
            }
            self.character.hand.build(
                frame,
                kind,
                self.player.anim.phase,
                self.player.pos,
                self.player.view_basis(),
                tan,
            );
        }
        if let Some(stack) = self.profile.hotbar.selected_stack(&self.profile.inventory) {
            let (arm, unit) = self.character.hand.arm_matrix(
                kind,
                self.player.anim.phase,
                self.player.pos,
                self.player.view_basis(),
                tan,
            );
            let arc = self.character.hand.swing_arc();
            let to_arm = Some(super::hand::view_to_arm());
            // The slash trail: the blade a moment ago, fading, drawn before the blade so the blade sits on top.
            if self.settings.slash_trail && self.sword_held() {
                let trail = if pinned.is_some() {
                    pinned_trail
                } else {
                    self.character.attack.trail()
                };
                for (beat, alpha) in trail.iter().rev() {
                    let m =
                        crate::hud::model::held_item_matrix(stack, arm, unit, to_arm, arc, beat);
                    crate::hud::model::draw_ghost(frame, stack, m, true, *alpha);
                }
            }
            // The hand is built round the player's own eye, so that is the viewer for the held item's outline.
            frame.eye = self.player.pos;
            let m = crate::hud::model::draw_held(
                frame,
                stack,
                arm,
                unit,
                to_arm,
                kind.hand_rgb(),
                arc,
                &pinned.unwrap_or_else(|| self.character.eating.pose(self.character.attack.beat())),
            );
            if let Some(nock) = self.nock_pieces(pinned_share) {
                crate::hud::model::draw_nock(frame, m, true, &nock);
                if let Some(def) = self.held_bow() {
                    let (pull, full, nocked) = self.nock_state(def, pinned_share);
                    let pinned_snap = self.character.bow.snap_pin.is_some();
                    if nocked || pinned_snap {
                        let (pull, full) = if pinned_snap {
                            (1.0, 1.0)
                        } else {
                            (pull, full)
                        };
                        let (t, h) = orvale_core::item_forge::bow_nock_axis(&def.look, pull, full);
                        let (t, h) = (m.transform_point3(t.into()), m.transform_point3(h.into()));
                        self.character.bow.nock_world = Some((t.into(), h.into()));
                    }
                }
            }
            self.character.tip = Some(crate::hud::model::held_tip(stack, m));
        }
    }

    /// The figures of a staged scene: each in its own pose and tint, holding its item, with a blob shadow.
    fn draw_scene_figures(&mut self, frame: &mut crate::actor::Frame, scene: &crate::game::Scene) {
        use orvale_core::gameplay::inventory::Stack;
        for f in &scene.figures {
            let kind = Kind::ALL[f.body % Kind::ALL.len()];
            let worn = orvale_core::armour_model::Worn::default();
            self.character.ensure_worn(kind, worn);
            let feet = Vec3::from_array(f.at);
            let model = self.character.model_worn(kind, worn);
            frame.figure_tinted(model, &f.pose, feet, f.tint, f.tint_amount);
            if let Some(key) = f.holds.as_deref() {
                let stack = match orvale_core::gameplay::data::item(key) {
                    Some(def) => Some(Stack::Gear(orvale_core::gameplay::item::Gear::new(def.key))),
                    None => orvale_core::gameplay::inventory::find_giveable(key).map(|g| {
                        Stack::Material {
                            key: g.key,
                            count: 1,
                        }
                    }),
                };
                if let Some(stack) = stack {
                    let arm = model.joints(&f.pose, feet)[terrane_core::anim::FORE_R];
                    crate::hud::model::draw_held(
                        frame,
                        &stack,
                        arm,
                        model.unit(),
                        None,
                        kind.hand_rgb(),
                        0.0,
                        &terrane_core::moves::REST,
                    );
                }
            }
            frame.blob(feet, 0.55 * f.pose.size, 0.45);
        }
    }

    /// Build this frame's figure, shadow, particles and HUD triangles, and hand them to the GPU.
    pub(super) fn build_character_frame(&mut self) {
        crate::char_prof::begin();
        let Some(screen) = self
            .gpu
            .as_ref()
            .map(|g| [g.config.width as f32, g.config.height.max(1) as f32])
        else {
            return;
        };
        let showcase = self
            .capture
            .as_ref()
            .filter(|c| !c.done)
            .and_then(|c| showcase(&c.current().name, self.player.pos, self.player.yaw));
        // A staged scene (the character screen) shows its own figures and no player body.
        let scene = self.game.scene().cloned();
        let showcase = if scene.is_some() {
            Some(Vec::new())
        } else {
            showcase
        };
        let kind = self.player_kind();
        let worn = orvale_core::armour_model::Worn::of(&self.profile.equipment);
        self.character.ensure_worn(kind, worn);
        for s in showcase.iter().flatten() {
            self.character.ensure_worn(s.kind, s.armour);
        }
        let mut frame = std::mem::take(&mut self.character.frame);
        frame.clear();
        frame.eye = self.camera_eye();
        crate::hud::model::set_shine_parts(
            self.settings.enchant_outline,
            self.settings.enchant_glint,
        );
        self.character.tip = None;
        if let Some(sc) = scene.as_ref() {
            self.draw_scene_figures(&mut frame, sc);
        }
        self.draw_buttons(&mut frame);
        let (stamina, exhausted) = match &showcase {
            Some(list) => {
                if let Some(name) = self.capture.as_ref().map(|c| c.current().name.clone()) {
                    self.ability_preview(&mut frame, &name);
                    self.enchant_preview(&mut frame, &name);
                    self.juicy_preview(&mut frame, &name);
                }
                for s in list {
                    let ground = self
                        .collision
                        .ground_under([s.at.x, s.at.y + 6.0, s.at.z])
                        .unwrap_or(s.at.y);
                    // Far above the ground (a flight shot) the figure stays where it was put, with no shadow.
                    let high = s.at.y - ground > 3.0;
                    let feet_y = if high { s.at.y } else { ground + s.lift };
                    let feet = Vec3::new(s.at.x, feet_y, s.at.z);
                    let pose = holding(&s.pose, s.holds.is_some(), s.moving);
                    frame.figure(self.character.model_worn(s.kind, s.armour), &pose, feet);
                    if let Some(stack) = s.holds.as_ref() {
                        let model = self.character.model_worn(s.kind, s.armour);
                        let arm = model.joints(&pose, feet)[terrane_core::anim::FORE_R];
                        let m = crate::hud::model::draw_held(
                            &mut frame,
                            stack,
                            arm,
                            model.unit(),
                            None,
                            s.kind.hand_rgb(),
                            0.0,
                            &s.beat,
                        );
                        // A held bow shows its string and arrow as far drawn as the pose's arm.
                        if let Some(nock) = showcase_nock(stack, s.moving) {
                            crate::hud::model::draw_nock(&mut frame, m, false, &nock);
                        }
                    }
                    if !high {
                        frame.blob(Vec3::new(feet.x, ground, feet.z), 0.55, 0.45);
                    }
                }
                (0.62, false)
            }
            None => {
                let body = &self.player.body;
                // Capture shots are free-camera views: the player's own figure is never in them.
                let shown =
                    self.capture.is_none() && !self.hide_body && self.mode.mode().shows_body();
                // In bed the figure lies there, seen by the circling camera. It is left out while the camera is still
                // (or again) inside its head, at the start of the pull-out from a first-person eye and the end of the
                // glide back into it.
                let sleeping = self.sleep.filter(|_| shown).map(|s| (s, s.figure()));
                let sleeping = sleeping.filter(|(_, f)| {
                    let (sl, cl) = f.lean.sin_cos();
                    let (sf, cf) = f.facing.sin_cos();
                    let head = Vec3::from_array(f.feet) + 1.35 * Vec3::new(cf * sl, cl, sf * sl);
                    let eye = self.rest_view.map_or(self.player.pos, |v| v.eye);
                    eye.distance(head) > 0.9
                });
                if let Some((s, f)) = sleeping {
                    draw_quilt(&mut frame, &s, &f);
                    let feet = Vec3::from_array(f.feet);
                    let pose = sleeping_pose(&self.player.pose, &f);
                    frame.figure(
                        self.character.model_worn(self.player_kind(), worn),
                        &pose,
                        feet,
                    );
                    if f.lying < 0.5 {
                        if let Some(g) = self.collision.ground_under(f.feet) {
                            frame.blob(
                                Vec3::new(feet.x, g, feet.z),
                                0.55,
                                0.45 * (1.0 - 2.0 * f.lying),
                            );
                        }
                    }
                }
                let visible = self.player.figure_visible() && self.sleep.is_none() && shown;
                if visible {
                    let feet = Vec3::from_array(body.feet);
                    let held = self.profile.hotbar.selected_stack(&self.profile.inventory);
                    let pose = holding(
                        &self.player.pose,
                        held.is_some(),
                        self.character.attack.weight(),
                    );
                    let pose = conjuring_pose(&pose, self.gateway.arms(), self.player.yaw);
                    frame.figure(
                        self.character.model_worn(self.player_kind(), worn),
                        &pose,
                        feet,
                    );
                    if let Some(stack) = held {
                        let model = self.character.model_worn(self.player_kind(), worn);
                        let arm = model.joints(&pose, feet)[terrane_core::anim::FORE_R];
                        let unit = model.unit();
                        // The slash trail: the blade's places on the last frames of a stroke, fading.
                        let stroke = self.settings.slash_trail
                            && self.sword_held()
                            && !self.character.attack.trail().is_empty();
                        if !stroke {
                            self.character.trail.clear();
                        }
                        let n = self.character.trail.len();
                        for (i, m) in self.character.trail.iter().enumerate() {
                            let alpha = 30 + 80 * (i + 1) / n.max(1);
                            crate::hud::model::draw_ghost(
                                &mut frame,
                                stack,
                                *m,
                                false,
                                alpha as u8,
                            );
                        }
                        let m = crate::hud::model::draw_held(
                            &mut frame,
                            stack,
                            arm,
                            unit,
                            None,
                            self.player_kind().hand_rgb(),
                            0.0,
                            &self.character.attack.beat(),
                        );
                        if let Some(nock) = self.nock_pieces(None) {
                            crate::hud::model::draw_nock(&mut frame, m, false, &nock);
                        }
                        self.character.tip = Some(crate::hud::model::held_tip(stack, m));
                        if stroke {
                            let t = &mut self.character.trail;
                            t.push(m);
                            if t.len() > 3 {
                                t.remove(0);
                            }
                        }
                    }
                    if let Some(g) = self.collision.ground_under(body.feet) {
                        let h = (feet.y - g).max(0.0);
                        frame.blob(
                            Vec3::new(feet.x, g, feet.z),
                            0.55 - 0.03 * h.min(6.0),
                            0.45 / (1.0 + 0.4 * h),
                        );
                    }
                }
                crate::char_prof::lap("player+scene");
                self.draw_creatures(&mut frame);
                crate::char_prof::lap("creatures");
                self.draw_villagers(&mut frame);
                crate::char_prof::lap("villagers");
                let body = &self.player.body;
                frame.particles(&self.character.particles, self.player.pos);
                crate::char_prof::lap("fx_character");
                frame.particles(&self.water_fx.pool, self.player.pos);
                crate::char_prof::lap("fx_water");
                frame.particles(&self.flame_fx.pool, self.player.pos);
                frame.particles(self.ambient.pool(), self.player.pos);
                crate::char_prof::lap("fx_flame_ambient");
                for h in self.ambient.halos() {
                    frame.halo(
                        Vec3::from_array(h.pos),
                        self.player.pos,
                        h.radius,
                        h.rgb,
                        h.strength,
                    );
                }
                frame.particles(&self.wind.leaves, self.player.pos);
                frame.particles(&self.leaf_pool, self.player.pos);
                let screen = self.gpu.as_ref().map_or([1280.0, 720.0], |g| {
                    [g.config.width as f32, g.config.height as f32]
                });
                self.gateway
                    .draw(&mut frame, self.player.pos, self.player.body.feet, screen);
                let (stamina, exhausted) = (body.stamina, body.exhausted);
                if self.sleep.is_none() {
                    self.first_person_hand(&mut frame);
                }
                (stamina, exhausted)
            }
        };
        let menu_open = self.game.menu_open();
        // Egui points to physical pixels: the window's scale factor times the game's menu and HUD size.
        let ppp = self
            .gpu
            .as_ref()
            .map_or(1.0, |g| g.window.scale_factor() as f32)
            * self.settings.gui_scale;
        // The HUD shows in play, and in capture only on the dwarf showcases.
        let pinned = self
            .capture
            .as_ref()
            .filter(|c| !c.done)
            .and_then(|c| stamina_shot(&c.current().name));
        crate::hud::stack::set_placement(
            self.capture
                .as_ref()
                .and_then(|c| crate::hud::stack::preset_placement(&c.current().name))
                .unwrap_or_else(|| crate::hud::stack::from_setting(self.settings.shift_bar)),
        );
        if !menu_open
            && !self.capture_clean()
            && (self.capture.is_none() || showcase.is_some() || pinned.is_some())
        {
            let ch = &self.character;
            let (fade, fill, ghost) = if showcase.is_some() {
                (1.0, stamina, stamina + 0.12)
            } else if let Some(s) = pinned {
                (1.0, s, s)
            } else {
                let _ = stamina;
                (ch.bar_alpha, ch.bar_fill, ch.bar_ghost)
            };
            let exhausted = exhausted || pinned == Some(0.0);
            let refusing = if pinned.is_some() {
                let refuse_shot = self
                    .capture
                    .as_ref()
                    .is_some_and(|c| c.current().name.starts_with("hud_stamina_refuse"));
                if refuse_shot {
                    0.5
                } else {
                    0.0
                }
            } else {
                (self.character.refuse / REFUSE_TIME).clamp(0.0, 1.0)
            };
            sprint_bar(
                &mut frame,
                screen,
                ppp,
                fill,
                ghost,
                exhausted,
                refusing,
                fade,
                self.character.time,
                egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(screen[0], screen[1]) / ppp),
            );
            if self.player.third() && self.input.grabbed && !self.ui_hidden {
                crosshair(&mut frame, screen);
            }
            // A drawn bow's reticle: ticks close in as the draw grows, three pips light with the stages.
            if let Some((pull, stage)) = self.held_bow().and_then(|d| self.character.bow.reticle(d))
            {
                bow_reticle(&mut frame, screen, pull, stage, self.character.time);
            }
        }
        {
            let now = crate::app::clock_at(self.started, self.sim_clock);
            self.swings.draw(&mut frame, now);
        }
        crate::char_prof::lap("fx_rest+hud_ui");
        self.crowd_overlay = self.creature_overlay();
        self.villager_bubbles = self.villager_plates();
        self.sync_quest_highlights();
        if let Some((id, cell)) = self.sign_to_open.take() {
            self.open_sign_editor(id, cell);
        }
        self.sign_draws = self.sign_overlay();
        self.banner_draws = self.banner_overlay();
        for d in &self.banner_draws {
            crate::sign_view::decal_boxes(&mut frame, d);
        }
        if let Some((cell, colour)) = self.hud.banner_recolour.take() {
            let _ = self
                .to_world
                .send(crate::worker::Cmd::Recolour { cell, colour });
        }
        crate::char_prof::lap("overlays");
        // The HUD's drops and preview go in before the upload, so they reach the GPU this frame.
        if !self.capture_clean() {
            self.hud_draw(&mut frame);
        }
        crate::char_prof::lap("hud_draw(drops)");
        if let Some(gpu) = self.gpu.as_mut() {
            gpu.actors.upload(&gpu.device, &gpu.queue, &frame);
        }
        crate::char_prof::lap("upload");
        crate::char_prof::report();
        self.character.frame = frame;
    }
}

/// The bed's quilt over the sleeper (`beds::quilt`), pulled up as far as the figure says, in the bed's frame: from
/// the foot end toward the head, across from the middle line, up from the blanket's top.
fn draw_quilt(frame: &mut Frame, s: &orvale_core::sleep::Sleep, f: &orvale_core::sleep::Figure) {
    use crate::actor::{Bx, Layer};
    use glam::Mat4;
    let boxes = orvale_core::beds::quilt(s.rest.colour, f.quilt, 0.5 * (f.breath - 1.0));
    if boxes.is_empty() {
        return;
    }
    let [dx, dz] = s.rest.facing.step();
    let along = Vec3::new(dx as f32, 0.0, dz as f32);
    let across = Vec3::Y.cross(along);
    let foot = s.rest.foot;
    let origin = Vec3::new(
        foot[0] as f32 + 0.5 - 0.5 * along.x,
        foot[1] as f32 + terrane_core::bed::HEIGHT,
        foot[2] as f32 + 0.5 - 0.5 * along.z,
    );
    let m = Mat4::from_cols(
        along.extend(0.0),
        across.extend(0.0),
        Vec3::Y.extend(0.0),
        origin.extend(1.0),
    );
    let bx: Vec<Bx> = boxes
        .iter()
        .map(|q| Bx {
            min: q.min,
            max: q.max,
            rgb: q.rgb,
            glow: false,
        })
        .collect();
    frame.boxes(Layer::World, m, &bx, 255);
}

/// The player's own pose (`base`, as it stood) turned and tipped onto the bed by the sleep's figure: lying on the
/// back with the arms in, breathing, the head rolling on the pillow, the eyes shut once down. At `lying` 0 it is
/// `base` unchanged, so climbing out ends on exactly the pose the body walks on with.
fn sleeping_pose(base: &Pose, f: &orvale_core::sleep::Figure) -> Pose {
    use terrane_core::anim::{FORE_L, FORE_R, HEAD, LIDS};
    let k = f.lying;
    let mut p = *base;
    p.facing = f.facing;
    p.lean = f.lean;
    p.lift = 0.0;
    p.bank = 0.0;
    p.roll = 0.0;
    p.squash = f.breath;
    p.footstep = false;
    // Every joint eases to straight (a walking stride or a swing frozen at the moment of lying down would leave a
    // leg sticking up off the bed); the eyelids keep their own state.
    for (j, jt) in p.joints.iter_mut().enumerate() {
        if j != LIDS {
            jt.swing *= 1.0 - k;
            jt.twist *= 1.0 - k;
            jt.spread *= 1.0 - k;
            jt.raise *= 1.0 - k;
        }
    }
    // Forearms fold a little over the belly.
    p.joints[FORE_L].swing += 0.5 * k;
    p.joints[FORE_R].swing += 0.5 * k;
    p.joints[HEAD].twist += f.head_roll;
    if f.asleep {
        p.joints[LIDS].raise = -1.0;
    }
    p
}

/// The figure seen from outside while it conjures a Thinway: both arms raised before it, the hands tracing circles
/// (right clockwise, left counter-clockwise), eased in and out with the first-person arms (`Hand::build_conjure`).
fn conjuring_pose(base: &Pose, arms: Option<terrane_core::gateway::Arms>, yaw: f32) -> Pose {
    use terrane_core::anim::{ARM_L, ARM_R, FORE_L, FORE_R};
    let Some(a) = arms else {
        return *base;
    };
    let k = terrane_core::noise::smoothstep(0.0, 1.0, a.raise);
    let mut p = *base;
    // The body turns to face the gateway (the way the view looks), by the shortest way round.
    let turn = (yaw - p.facing + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
        - std::f32::consts::PI;
    p.facing += turn * k;
    for (arm, fore, side) in [(ARM_R, FORE_R, 1.0_f32), (ARM_L, FORE_L, -1.0_f32)] {
        let t = side * a.turn;
        let swing = 1.75 + 0.3 * t.sin() * a.reach;
        let spread = 0.2 + 0.3 * t.cos() * a.reach;
        let j = &mut p.joints[arm];
        j.swing += (swing - j.swing) * k;
        j.spread += (spread - j.spread) * k;
        j.twist *= 1.0 - k;
        let f = &mut p.joints[fore];
        f.swing += (0.35 - f.swing) * k;
    }
    p
}

fn rgba(c: [u8; 3], a: f32) -> [u8; 4] {
    [c[0], c[1], c[2], (a.clamp(0.0, 1.0) * 255.0) as u8]
}

/// How long a refused sprint shakes the bar, in seconds, and the red it tints to.
const REFUSE_TIME: f32 = 0.45;
const REFUSE_RED: [u8; 3] = [0xE0, 0x4A, 0x4A];

/// The stamina a `hud_stamina_*` capture preset pins the bar to: full, half, or empty (out of breath).
fn stamina_shot(name: &str) -> Option<f32> {
    match name.split('+').next().unwrap_or("") {
        "hud_stamina_full" => Some(1.0),
        "hud_shift_stack" | "hud_shift_beside" | "hud_stack_all" => Some(0.5),
        "hud_stamina_half" => Some(0.5),
        "hud_stamina_empty" => Some(0.0),
        "hud_stamina_refuse" => Some(0.2),
        _ => None,
    }
}

/// The health a `hud_health_*` capture preset pins the bar to, and the damage label it shows: full, low, or a fresh hit.
fn health_shot(name: &str) -> Option<(f32, f32)> {
    match name.split('+').next().unwrap_or("") {
        "hud_health_full" => Some((1.0, 0.0)),
        "hud_health_low" => Some((0.3, 0.0)),
        "hud_health_hit" | "hud_full" => Some((0.6, 12.0)),
        _ => None,
    }
}

/// A beveled, sharp-cornered rectangle, filled: its corners cut at `cut`, the same silhouette as the hotbar's slot plates.
fn bevel(f: &mut Frame, screen: [f32; 2], min: [f32; 2], max: [f32; 2], cut: f32, rgba: [u8; 4]) {
    f.poly(
        screen,
        &terrane_core::chamfer::chamfer_corners(min, max, cut),
        rgba,
    );
}

/// A thick line from `a` to `b`, as a convex quad.
fn limb(f: &mut Frame, screen: [f32; 2], a: [f32; 2], b: [f32; 2], width: f32, rgba: [u8; 4]) {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let len = (dx * dx + dy * dy).sqrt().max(1e-4);
    let hw = width * 0.5;
    let (nx, ny) = (-dy / len * hw, dx / len * hw);
    f.poly(
        screen,
        &[
            [a[0] + nx, a[1] + ny],
            [b[0] + nx, b[1] + ny],
            [b[0] - nx, b[1] - ny],
            [a[0] - nx, a[1] - ny],
        ],
        rgba,
    );
}

/// The running dwarf for the stamina chip: a head, a torso, two swinging arms and two legs, drawn in a sprint lean.
/// `(cx, cy)` is the figure's centre and `u` one unit (one pixel at scale 1).
fn sprint_icon(f: &mut Frame, screen: [f32; 2], cx: f32, cy: f32, u: f32, rgba: [u8; 4]) {
    // Points are drawn in a 9 by 11 unit box, centred on (0.8, 0.4), so the figure sits in the middle of its chip.
    let p = |x: f32, y: f32| [cx + (x - 0.8) * u, cy + (y - 0.4) * u];
    // Head: a round-cornered square above the shoulders, leaning with the body.
    let head_min = p(1.5, -5.9);
    let head_max = p(4.3, -3.2);
    bevel(f, screen, head_min, head_max, 1.1 * u, rgba);
    // Torso: hips to shoulders, leaning forward into the run.
    limb(f, screen, p(-0.4, 2.0), p(1.4, -2.0), 2.4 * u, rgba);
    // Arms oppose the legs: the front arm reaches forward and up, the back arm drives down and back.
    limb(f, screen, p(1.4, -1.6), p(5.0, -0.8), 1.9 * u, rgba);
    limb(f, screen, p(1.0, -1.8), p(-2.4, 0.6), 1.9 * u, rgba);
    // Legs: one stretched forward from the hip, one kicked back.
    limb(f, screen, p(-0.4, 2.0), p(3.6, 5.2), 2.2 * u, rgba);
    limb(f, screen, p(-0.4, 2.0), p(-3.2, 5.2), 2.2 * u, rgba);
}

/// The shift bar: a sharp, beveled bar of ember with a running-dwarf chip at its start, in a dusk frame. Where it sits
/// comes from `hud::stack`: a bar in the strip above the vitals row (the default), or a tall bar beside the hotbar. Its fill drains with a trail that lags behind it, and it turns rose and pulses while
/// the dwarf is out of breath. Positions are egui points; `ppp` turns them into the frame's pixels.
#[allow(clippy::too_many_arguments)]
fn sprint_bar(
    f: &mut Frame,
    screen: [f32; 2],
    ppp: f32,
    stamina: f32,
    ghost: f32,
    exhausted: bool,
    refusing: f32,
    fade: f32,
    time: f32,
    screen_pts: egui::Rect,
) {
    if fade <= 0.01 {
        return;
    }
    use crate::hud::stack;
    let placement = stack::placement();
    let a = |c: f32| (c * fade).clamp(0.0, 1.0);
    let rgb = |c: [u8; 3], al: f32| rgba(c, a(al));
    let fill = stamina.clamp(0.0, 1.0);
    let trail = ghost.clamp(0.0, 1.0);
    let red = refusing;
    let pulse = 0.75 + 0.25 * (time * 7.0).sin();
    // The body, the lit top edge and the shaded foot of the fill.
    let (main, top, foot) = if red > 0.0 {
        let tint = |c: [u8; 3]| mix_rgb(c, REFUSE_RED, red);
        (
            tint(theme::EMBER),
            tint(theme::GLOW),
            tint(shade(theme::EMBER, 0.55)),
        )
    } else if exhausted {
        (
            shade(theme::ROSE, pulse),
            shade(theme::ROSE, 1.1),
            shade(theme::ROSE, 0.55 * pulse),
        )
    } else {
        (theme::EMBER, theme::GLOW, shade(theme::EMBER, 0.55))
    };
    let icon_col = if red > 0.0 {
        rgba(mix_rgb(theme::CREAM, REFUSE_RED, red), a(0.95))
    } else if exhausted {
        rgba(theme::ROSE, a(pulse))
    } else {
        rgb(theme::CREAM, 0.95)
    };
    let trail_col = rgb(theme::EMBER_PRESSED, 0.55);
    let hotbar = crate::hud::hotbar_rect(screen_pts);

    let Some(mut ax) = stack::bar_axis(hotbar, placement) else {
        return;
    };
    // A refused sprint shakes the bar sideways, decaying, and tints it red.
    let shake = refusing * 4.0 * (refusing * 60.0).sin();
    if ax.vertical {
        ax.c0 += shake;
    } else {
        ax.a0 += shake;
    }
    let len = stack::bar_len(placement);
    let (chip_a0, chip_a1) = if ax.vertical {
        (len + 6.0, len + 22.0)
    } else {
        (-22.0, -6.0)
    };
    // Drop shadow, then the outer frame, then the trough inside it.
    let (m, x) = ax.px_rect(ppp, -2.0, len + 2.0, 1.0, 17.0);
    bevel(f, screen, m, x, 3.0 * ppp, rgb(theme::NIGHT, 0.45));
    let (m, x) = ax.px_rect(ppp, -2.0, len + 2.0, -2.0, 14.0);
    bevel(f, screen, m, x, 3.0 * ppp, rgb(theme::STROKE, 0.9));
    let (m, x) = ax.px_rect(ppp, 0.0, len, 0.0, 12.0);
    bevel(f, screen, m, x, 1.5 * ppp, rgb(theme::NIGHT, 0.92));
    // The drain trail: what was just spent, fading behind the fill.
    if trail > fill + 0.005 {
        let (m, x) = ax.px_rect(ppp, fill * len, trail * len, 0.0, 12.0);
        f.rect(screen, m, x, trail_col);
    }
    // The fill: a lit top band, the body, and a shaded foot.
    if fill > 0.0 {
        let (m, x) = ax.px_rect(ppp, 0.0, fill * len, 0.0, 12.0);
        f.rect(screen, m, x, rgba(main, a(1.0)));
        let (m, x) = ax.px_rect(ppp, 0.0, fill * len, 0.0, 3.0);
        f.rect(screen, m, x, rgba(top, a(1.0)));
        let (m, x) = ax.px_rect(ppp, 0.0, fill * len, 9.0, 12.0);
        f.rect(screen, m, x, rgba(foot, a(1.0)));
    }
    // The chip: the same frame, holding the running dwarf.
    let (m, x) = ax.px_rect(ppp, chip_a0, chip_a1, -2.0, 14.0);
    bevel(f, screen, m, x, 3.0 * ppp, rgb(theme::STROKE, 0.9));
    let (m2, x2) = ax.px_rect(ppp, chip_a0 + 2.0, chip_a1 - 2.0, 0.0, 12.0);
    bevel(f, screen, m2, x2, 1.5 * ppp, rgb(theme::NIGHT, 0.92));
    let mid = [(m[0] + x[0]) * 0.5, (m[1] + x[1]) * 0.5];
    sprint_icon(f, screen, mid[0], mid[1], 1.5 * ppp, icon_col);
}

/// A colour with its brightness scaled by `k` (never below black).
fn shade(c: [u8; 3], k: f32) -> [u8; 3] {
    [0, 1, 2].map(|i| (c[i] as f32 * k).clamp(0.0, 255.0) as u8)
}

/// A small dot with four ticks in the middle of the screen, for aiming in third person.
fn crosshair(f: &mut Frame, screen: [f32; 2]) {
    let s = (screen[1] / 1080.0).clamp(0.7, 2.0);
    let (cx, cy) = (screen[0] * 0.5, screen[1] * 0.5);
    let c = rgba(theme::CREAM, 0.85);
    let shade = rgba(theme::NIGHT, 0.5);
    f.rect(
        screen,
        [cx - 2.0 * s, cy - 2.0 * s],
        [cx + 2.0 * s, cy + 2.0 * s],
        shade,
    );
    f.rect(
        screen,
        [cx - 1.0 * s, cy - 1.0 * s],
        [cx + 1.0 * s, cy + 1.0 * s],
        c,
    );
    for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0f32)] {
        let a = [cx + dx * 5.0 * s, cy + dy * 5.0 * s];
        let b = [cx + dx * 9.0 * s, cy + dy * 9.0 * s];
        let min = [a[0].min(b[0]) - 0.75 * s, a[1].min(b[1]) - 0.75 * s];
        let max = [a[0].max(b[0]) + 0.75 * s, a[1].max(b[1]) + 0.75 * s];
        f.rect(screen, min, max, c);
    }
}

/// The bow's reticle: four ticks that close in on the centre as the draw grows (`pull`, 0 to 1), and three pips under
/// them, one lit for each stage reached. The full draw turns gold and pulses, so it reads without a number.
fn bow_reticle(f: &mut Frame, screen: [f32; 2], pull: f32, stage: usize, time: f32) {
    let s = (screen[1] / 1080.0).clamp(0.7, 2.0);
    let (cx, cy) = (screen[0] * 0.5, screen[1] * 0.5);
    let full = stage >= 3;
    let pulse = if full {
        0.75 + 0.25 * (time * 12.0).sin()
    } else {
        1.0
    };
    let tone = if full { theme::GLOW } else { theme::CREAM };
    let c = rgba(tone, 0.95 * pulse);
    let shade = rgba(theme::NIGHT, 0.55);
    let gap = (26.0 - 19.0 * pull) * s;
    for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0f32)] {
        let a = [cx + dx * gap, cy + dy * gap];
        let b = [cx + dx * (gap + 7.0 * s), cy + dy * (gap + 7.0 * s)];
        let (lo, hi) = (
            [a[0].min(b[0]), a[1].min(b[1])],
            [a[0].max(b[0]), a[1].max(b[1])],
        );
        f.rect(
            screen,
            [lo[0] - 2.0 * s, lo[1] - 2.0 * s],
            [hi[0] + 2.0 * s, hi[1] + 2.0 * s],
            shade,
        );
        f.rect(
            screen,
            [lo[0] - 1.0 * s, lo[1] - 1.0 * s],
            [hi[0] + 1.0 * s, hi[1] + 1.0 * s],
            c,
        );
    }
    for i in 0..3usize {
        let x = cx + (i as f32 - 1.0) * 11.0 * s;
        let y = cy + 44.0 * s;
        let lit = i < stage;
        f.rect(
            screen,
            [x - 4.0 * s, y - 4.0 * s],
            [x + 4.0 * s, y + 4.0 * s],
            shade,
        );
        let col = if lit {
            rgba(theme::GLOW, 1.0)
        } else {
            rgba(theme::CREAM, 0.25)
        };
        f.rect(
            screen,
            [x - 3.0 * s, y - 3.0 * s],
            [x + 3.0 * s, y + 3.0 * s],
            col,
        );
    }
}

/// One dwarf placed for a capture showcase.
pub(crate) struct Shown {
    kind: Kind,
    at: Vec3,
    lift: f32,
    pose: Pose,
    /// What the figure holds in its right hand (the `dwarf_hold` capture).
    holds: Option<orvale_core::gameplay::inventory::Stack>,
    /// Armour set indexes worn (helmet, chestplate, leggings, boots).
    armour: orvale_core::armour_model::Worn,
    /// A keyed move frozen on the figure (the `combat_*` captures), and how far it has taken over the carry pose.
    beat: terrane_core::moves::Beat,
    moving: f32,
}

/// The string and nocked arrow of a bow held by a showcase figure, drawn as far as `share` of the draw move.
fn showcase_nock(
    stack: &orvale_core::gameplay::inventory::Stack,
    share: f32,
) -> Option<Vec<orvale_core::item_look::Piece>> {
    let orvale_core::gameplay::inventory::Stack::Gear(g) = stack else {
        return None;
    };
    let def = bow::def(g.item)?;
    let pull = (share / 0.9).clamp(0.0, 1.0);
    Some(orvale_core::item_forge::bow_string(
        &def.look,
        bow::FLINT_ARROW.head,
        pull,
        ((share - 0.9) / 0.1).clamp(0.0, 1.0),
        share > 0.05,
    ))
}

/// A sword ability capture name, `ability_<name>_<pct>` (`ability_cleave_50`), as the ability and the share of its move
/// to freeze at. Without `_<pct>` it is half way.
pub(crate) fn ability_shot(name: &str) -> Option<(&'static abilities::Ability, f32)> {
    let rest = name.strip_prefix("ability_")?;
    let (which, share) = match rest.rsplit_once('_') {
        Some((w, pct)) => (w, pct.parse::<f32>().ok()? / 100.0),
        None => (rest, 0.5),
    };
    Some((abilities::named(which)?, share.clamp(0.0, 1.0)))
}

/// An enchant burst capture name, `enchant_burst_<kind>_<pct>` (`enchant_burst_gilded_40`): the shimmer colour (normal,
/// gilded, pact; or surge, which is a normal burst with the second ring) and the share of one second to freeze at.
pub(crate) fn enchant_shot(name: &str) -> Option<([u8; 3], bool, f32)> {
    use orvale_core::gameplay::enchant::{name_rgb, Kind};
    let rest = name.strip_prefix("enchant_burst_")?;
    let (kind, pct) = rest.rsplit_once('_')?;
    let share = pct.parse::<f32>().ok()? / 100.0;
    let (rgb, surged) = match kind {
        "normal" => (name_rgb(Kind::Normal), false),
        "surge" => (name_rgb(Kind::Normal), true),
        "gilded" => (name_rgb(Kind::Gilded), false),
        "pact" => (name_rgb(Kind::Pact), false),
        _ => return None,
    };
    Some((rgb, surged, share.clamp(0.0, 1.0)))
}

/// A feedback effect capture name, `juicy_<kind>_<pct>` (`juicy_break_15`): which effect (break, impact, crit,
/// levelup, prints) and the share of one second to freeze at.
pub(crate) fn juicy_shot(name: &str) -> Option<(&str, f32)> {
    let (kind, pct) = name.strip_prefix("juicy_")?.rsplit_once('_')?;
    let ok = matches!(
        kind,
        "break" | "impact" | "crit" | "levelup" | "prints" | "glow" | "critglow"
    );
    ok.then_some((kind, (pct.parse::<f32>().ok()? / 100.0).clamp(0.0, 1.0)))
}

impl App {
    /// Capture only: one feedback effect 3.2 blocks ahead on the ground (`juicy_shot`), simulated to its moment at 120
    /// steps a second. Block break and impact use stone grey and sand; prints are a short trail in sand walking right.
    fn juicy_preview(&mut self, frame: &mut Frame, name: &str) {
        let Some((kind, share)) = juicy_shot(name) else {
            return;
        };
        let eye = self.player.pos;
        let yaw = self.player.yaw;
        let fwd = Vec3::new(yaw.cos(), 0.0, yaw.sin());
        let start = eye + fwd * 3.2;
        let ground = self
            .collision
            .ground_under([start.x, start.y + 6.0, start.z])
            .unwrap_or(start.y - 3.0);
        let feet = [start.x, ground, start.z];
        let mut pool = Particles::default();
        let sand = [214, 201, 140];
        match kind {
            "break" => fx::debris(&mut pool, [feet[0], ground + 0.5, feet[2]], [150, 140, 150]),
            "impact" => fx::impact(&mut pool, feet, sand, 28.0),
            "crit" => fx::crit_burst(&mut pool, [feet[0], ground + 1.0, feet[2]]),
            "levelup" => fx::level_up(&mut pool, feet, [0xE8, 0x6A, 0x4A], 0.0),
            // The screen-edge glow alone, as a level up (`glow`) or a crit (`critglow`) shows it `pct`% through.
            "glow" | "critglow" => {
                let (rgb, peak, hold, add) = if kind == "glow" {
                    ([0xE8, 0x6A, 0x4A], 0.8, 0.0, false)
                } else {
                    (super::frame::CRIT_GLOW, 0.75, 0.12, true)
                };
                self.hud.edge_add = add;
                let fade = (share - hold).max(0.0) / super::frame::EDGE_FLASH;
                self.hud.edge_rgb = rgb;
                self.hud.edge_flash = (peak - fade).max(0.0);
                self.hud.edge_hold = 1.0;
                return;
            }
            _ => {
                let right = [-fwd.z, 0.0, fwd.x];
                for k in 0..8 {
                    let d = (k as f32 - 4.0) * 0.45;
                    let at = [feet[0] + right[0] * d, ground, feet[2] + right[2] * d];
                    let side = if k % 2 == 0 { 1.0 } else { -1.0 };
                    fx::footprint(&mut pool, at, right, sand, side);
                    pool.step(0.4);
                }
            }
        }
        let dt = 1.0 / 120.0;
        for _ in 0..(share / dt).round() as usize {
            pool.step(dt);
        }
        frame.particles(&pool, eye);
    }

    /// Capture only: a dwarf 4.5 blocks ahead, facing the camera, with the enchant burst frozen `pct`% through its
    /// second, simulated at 120 steps a second as the game plays it (`orvale_core::enchant_fx::play`).
    fn enchant_preview(&mut self, frame: &mut Frame, name: &str) {
        let Some((rgb, surged, share)) = enchant_shot(name) else {
            return;
        };
        let eye = self.player.pos;
        let yaw = self.player.yaw;
        let fwd = Vec3::new(yaw.cos(), 0.0, yaw.sin());
        let start = eye + fwd * 3.2;
        let ground = self
            .collision
            .ground_under([start.x, start.y + 6.0, start.z])
            .unwrap_or(start.y - 3.0);
        let feet = Vec3::new(start.x, ground, start.z);
        let facing = (yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU);
        let model = self.character.model(Kind::Delver);
        let rest = Motion {
            on_ground: true,
            look_yaw: facing,
            ..Motion::default()
        };
        let mut anim = Animator::new(facing);
        let mut pose = Pose::default();
        for _ in 0..40 {
            pose = anim.update(&rest, 1.0 / 60.0);
        }
        let mut pool = Particles::default();
        orvale_core::enchant_fx::play(&mut pool, feet.to_array(), rgb, surged);
        let dt = 1.0 / 120.0;
        for _ in 0..(share / dt).round() as usize {
            pool.step(dt);
        }
        frame.figure(model, &pose, feet);
        frame.blob(feet, 0.55, 0.45);
        frame.particles(&pool, eye);
    }

    /// Capture only: one dwarf playing a sword ability, frozen `pct`% through its move, with the ability's particles
    /// simulated up to that moment at 120 steps a second: the same cues, anchors, dash and edge sparks the game plays,
    /// with the figure's own pose and blade tip at every step. The dwarf stands 6.5 blocks ahead of the camera; for the
    /// crescent and the dash it stands left of centre facing right, so the effect crosses the picture.
    fn ability_preview(&mut self, frame: &mut Frame, name: &str) {
        use terrane_core::moves::REST;
        let Some((a, share)) = ability_shot(name) else {
            return;
        };
        let eye = self.player.pos;
        let yaw = self.player.yaw;
        let fwd = Vec3::new(yaw.cos(), 0.0, yaw.sin());
        let right = Vec3::new(-fwd.z, 0.0, fwd.x);
        let (off, facing) = if a.dash.is_some() || a.capture == "cleave" {
            (
                if a.dash.is_some() { -4.4 } else { -3.6 },
                right.z.atan2(right.x),
            )
        } else {
            // Frostfall: centred, turned three-quarters toward the camera, so the rings read round.
            (
                0.0,
                (yaw + std::f32::consts::PI - 0.7).rem_euclid(std::f32::consts::TAU),
            )
        };
        let start = eye + fwd * 6.5 + right * off;
        let ground = self
            .collision
            .ground_under([start.x, start.y + 6.0, start.z])
            .unwrap_or(start.y - 3.0);
        let Some(stack) = orvale_core::gameplay::creative::stack_for(a.item, 1) else {
            return;
        };
        let model = self.character.model(Kind::Delver);
        let unit = model.unit();
        let mv = &a.moves[0];
        let rest = Motion {
            on_ground: true,
            look_yaw: facing,
            run_speed: SPRINT_SPEED,
            ..Motion::default()
        };
        let mut anim = Animator::new(facing);
        let mut pose = Pose::default();
        for _ in 0..40 {
            pose = anim.update(&rest, 1.0 / 60.0);
        }
        let dt = 1.0 / 120.0;
        let ahead = Vec3::new(facing.cos(), 0.0, facing.sin());
        let glow = abilities::edge_glow(a.item);
        let mut pool = Particles::default();
        let mut timeline = Timeline::new();
        let mut owed = 0.0_f32;
        let mut feet = Vec3::new(start.x, ground, start.z);
        let mut beat = REST;
        let steps = (share * mv.seconds / dt).round() as usize;
        for k in 0..=steps {
            let t = (k as f32 * dt / mv.seconds).min(share);
            if let Some(d) = a.dash {
                if t >= d.from && t < d.to {
                    feet += ahead * d.speed * dt;
                }
            }
            beat = mv.sample(t);
            pose = anim.update(&Motion { beat, ..rest }, dt);
            let carried = holding(&pose, true, super::attack::weight_at(mv, t));
            let arm = model.joints(&carried, feet)[terrane_core::anim::FORE_R];
            let m = crate::hud::model::held_world_matrix(&stack, arm, unit, &beat);
            let (tip, dir) = crate::hud::model::held_tip(&stack, m);
            let place = |anchor: Anchor| match anchor {
                Anchor::Feet => Place::yaw(feet.to_array(), facing),
                Anchor::Chest => Place::yaw((feet + Vec3::Y).to_array(), facing),
                Anchor::Tip => Place::facing(tip.to_array(), dir.to_array()),
            };
            timeline.advance(a.cues, t, dt, |i, n| {
                let c = &a.cues[i];
                c.burst
                    .emit_count(&mut pool, &place(c.anchor).moved(c.offset), n, None);
            });
            if let (Some(rgb), true) = (glow, t >= mv.hit.0 && t <= mv.hit.1) {
                owed += abilities::EDGE_RATE * dt;
                if owed >= 1.0 {
                    let n = owed.floor();
                    owed -= n;
                    abilities::EDGE.emit_count(&mut pool, &place(Anchor::Tip), n as u16, Some(rgb));
                }
            }
            if k < steps {
                pool.step(dt);
            }
        }
        let carried = holding(&pose, true, super::attack::weight_at(mv, share));
        frame.figure(model, &carried, feet);
        let arm = model.joints(&carried, feet)[terrane_core::anim::FORE_R];
        crate::hud::model::draw_held(
            frame,
            &stack,
            arm,
            unit,
            None,
            Kind::Delver.hand_rgb(),
            0.0,
            &beat,
        );
        frame.blob(Vec3::new(feet.x, ground, feet.z), 0.55, 0.45);
        frame.particles(&pool, self.player.pos);
    }
}

/// The pose with the right arm brought forward to carry what it holds, the way a held tool is shown: the fist out in
/// front of the hip, not hanging at the side. Added on top of the animation, so a swing or a run still moves the arm.
/// The figure carrying an item: the arm held up and forward. `moving` (0 to 1) is how far a keyed move has taken
/// the arm over; the carry fades out under it, since a move's keys are written from a hanging arm.
fn holding(pose: &Pose, holds: bool, moving: f32) -> Pose {
    let mut p = *pose;
    if holds {
        let k = 1.0 - moving.clamp(0.0, 1.0);
        p.joints[terrane_core::anim::ARM_R].swing += 0.55 * k;
        // The elbow bends so the fist and tool come up and forward.
        p.joints[terrane_core::anim::FORE_R].swing += 0.45 * k;
    }
    p
}

/// Run the animator on a made-up motion for `frames` frames, so a showcase pose is the same on every run.
fn posed(facing: f32, frames: usize, mut m: impl FnMut(usize) -> Motion) -> Pose {
    let mut a = Animator::new(facing);
    let mut p = Pose::default();
    for i in 0..frames {
        p = a.update(&m(i), 1.0 / 60.0);
    }
    p
}

/// Dwarves to stand in front of the camera for capture presets named `dwarf_*`. The camera is `eye`, looking along
/// `yaw`; the dwarves stand ahead of it facing back toward it.
pub(crate) fn showcase(name: &str, eye: Vec3, yaw: f32) -> Option<Vec<Shown>> {
    let fwd = Vec3::new(yaw.cos(), 0.0, yaw.sin());
    let right = Vec3::new(-fwd.z, 0.0, fwd.x);
    let toward = (yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU);
    let row = |dist: f32, n: usize, gap: f32| -> Vec<Vec3> {
        (0..n)
            .map(|i| {
                let off = (i as f32 - (n as f32 - 1.0) * 0.5) * gap;
                eye + fwd * dist + right * off - Vec3::Y * 2.0
            })
            .collect()
    };
    let run = SPRINT_SPEED;
    let still = |facing: f32| {
        posed(facing, 40, |_| Motion {
            on_ground: true,
            look_yaw: facing,
            run_speed: run,
            ..Motion::default()
        })
    };
    let vel = |facing: f32, s: f32| [facing.cos() * s, 0.0, facing.sin() * s];
    match name {
        // Drawn by `App::ability_preview`, which simulates the ability's particles; no figure comes from here.
        n if ability_shot(n).is_some() || enchant_shot(n).is_some() || juicy_shot(n).is_some() => {
            Some(Vec::new())
        }
        "dwarf_lineup" | "dwarf_lineup_far" | "dwarf_hold" | "dwarf_hold_forge"
        | "dwarf_hold_forge2" | "dwarf_hold_hoe" => {
            let dist = if name == "dwarf_lineup_far" { 6.0 } else { 3.6 };
            // dwarf_hold gives each dwarf something to hold: grass, a block, the axe and a sapling.
            let held = |i: usize| -> Option<orvale_core::gameplay::inventory::Stack> {
                use orvale_core::gameplay::inventory::Stack;
                // The forge sets: tools and materials of the higher tiers, to check how they sit in the fist.
                let forge: &[&'static str] = match name {
                    "dwarf_hold_forge" => &[
                        "orvale:glow_steel_pickaxe",
                        "orvale:verdant_sword",
                        "orvale:iron_axe",
                        "orvale:diamond",
                    ],
                    "dwarf_hold_forge2" => &[
                        "orvale:rime_sword",
                        "orvale:sunbrass_pickaxe",
                        "orvale:verdant_ingot",
                        "orvale:redspark_dust",
                    ],
                    // The hoes of four tiers, to check the hoe's head in the fist from the third-person camera.
                    "dwarf_hold_hoe" => &[
                        "orvale:iron_hoe",
                        "orvale:sunbrass_hoe",
                        "orvale:glow_steel_hoe",
                        "orvale:verdant_hoe",
                    ],
                    _ => &[],
                };
                if let Some(&key) = forge.get(i) {
                    return Some(match orvale_core::gameplay::data::item(key) {
                        Some(def) => Stack::Gear(orvale_core::gameplay::item::Gear::new(def.key)),
                        None => Stack::Material { key, count: 1 },
                    });
                }
                if name != "dwarf_hold" {
                    return None;
                }
                Some(match i {
                    0 => Stack::Material {
                        key: "grass_tuft",
                        count: 1,
                    },
                    1 => Stack::Material {
                        key: "cobble",
                        count: 1,
                    },
                    2 => Stack::Gear(orvale_core::gameplay::item::Gear::new("oak_axe")),
                    _ => Stack::Material {
                        key: "sapling",
                        count: 1,
                    },
                })
            };
            Some(
                row(dist, Kind::ALL.len(), 1.35)
                    .into_iter()
                    .zip(Kind::ALL)
                    .enumerate()
                    .map(|(i, (at, kind))| Shown {
                        kind,
                        at,
                        lift: 0.0,
                        pose: still(toward),
                        holds: held(i),
                        armour: orvale_core::armour_model::Worn::default(),
                        beat: terrane_core::moves::REST,
                        moving: 0.0,
                    })
                    .collect(),
            )
        }
        // `combat_<set>` and `combat_<set><step>` (e.g. combat_combo3): five dwarves in a row, turned three-quarters to
        // the camera, each frozen at a later share of one keyed move (see `orvale_core::combat_moves::named`), holding
        // the move's item. Read left to right: wind-up, strike, hit, follow-through, recovery.
        n if n.starts_with("combat_") => {
            // `_side` on the end turns the row side-on to the camera (the bow's draw reads from there).
            let (n, side) = match n.strip_suffix("_side") {
                Some(head) => (head, true),
                None => (n, false),
            };
            // `_kN` on the end shows only the Nth figure of the row, close up.
            let (n, only) = match n.rsplit_once("_k") {
                Some((head, k)) => (head, k.parse::<usize>().ok()),
                None => (n, None),
            };
            let rest = &n["combat_".len()..];
            let digits = rest.trim_start_matches(|c: char| !c.is_ascii_digit());
            let set_name = &rest[..rest.len() - digits.len()];
            let step = digits.parse::<usize>().map_or(0, |d| d.saturating_sub(1));
            let (set, item) = combat::named(set_name)?;
            let mv = set.get(step)?;
            let mut shares: Vec<f32> = mv
                .keys
                .iter()
                .map(|k| k.at)
                .filter(|&a| a > 0.0 && a < 1.0)
                .collect();
            if shares.len() >= 2 {
                // Halfway through the strike, the fastest part, between the wind-up and the hit.
                shares.insert(1, (shares[0] + shares[1]) * 0.5);
            }
            shares.push(0.85);
            shares.truncate(5);
            if let Some(k) = only {
                shares = vec![*shares.get(k)?];
            }
            let dist = if only.is_some() { 3.4 } else { 4.6 };
            let turn = if side {
                std::f32::consts::FRAC_PI_2
            } else {
                0.75
            };
            let facing = (toward - turn).rem_euclid(std::f32::consts::TAU);
            let stack = orvale_core::gameplay::creative::stack_for(&format!("orvale:{item}"), 1);
            Some(
                row(dist, shares.len(), 1.75)
                    .into_iter()
                    .zip(shares)
                    .zip(Kind::ALL.iter().cycle())
                    .map(|((at, t), &kind)| {
                        let beat = mv.sample(t);
                        Shown {
                            kind,
                            at,
                            lift: 0.0,
                            pose: posed(facing, 40, |_| Motion {
                                on_ground: true,
                                look_yaw: facing,
                                run_speed: run,
                                beat,
                                ..Motion::default()
                            }),
                            holds: stack.clone(),
                            armour: orvale_core::armour_model::Worn::default(),
                            beat,
                            moving: super::attack::weight_at(mv, t),
                        }
                    })
                    .collect(),
            )
        }
        "dwarf_action" => {
            // Seen from the side: each one moves across the view.
            let across = (yaw + std::f32::consts::FRAC_PI_2).rem_euclid(std::f32::consts::TAU);
            let spots = row(5.2, 4, 1.9);
            let running = posed(across, 37, |_| Motion {
                vel: vel(across, run),
                on_ground: true,
                sprinting: true,
                look_yaw: across,
                run_speed: run,
                ..Motion::default()
            });
            let sliding = posed(across, 24, |_| Motion {
                vel: vel(across, 9.5),
                on_ground: true,
                sliding: true,
                look_yaw: across,
                run_speed: run,
                ..Motion::default()
            });
            let flipping = posed(across, 14, |i| Motion {
                vel: [vel(across, 5.0)[0], 6.0, vel(across, 5.0)[2]],
                on_ground: false,
                air_jump: i == 0,
                look_yaw: across,
                run_speed: run,
                ..Motion::default()
            });
            let mantling = posed(across, 4, |_| Motion {
                on_ground: false,
                mantle: Some(0.2),
                look_yaw: across,
                run_speed: run,
                ..Motion::default()
            });
            let list = [
                (Kind::Delver, running, 0.0),
                (Kind::Forgewright, sliding, 0.0),
                (Kind::Warden, flipping, 0.7),
                (Kind::Elder, mantling, 0.3),
            ];
            Some(
                spots
                    .into_iter()
                    .zip(list)
                    .map(|(at, (kind, pose, lift))| Shown {
                        kind,
                        at,
                        lift,
                        pose,
                        holds: None,
                        armour: orvale_core::armour_model::Worn::default(),
                        beat: terrane_core::moves::REST,
                        moving: 0.0,
                    })
                    .collect(),
            )
        }
        "dwarf_work" => {
            // Seen from the side: wind-up, strike, a mid-hit flinch, and a crouch.
            let across = (yaw + std::f32::consts::FRAC_PI_2).rem_euclid(std::f32::consts::TAU);
            let spots = row(3.6, 4, 1.7);
            let swing = |frames: usize| {
                posed(across, frames, |i| Motion {
                    on_ground: true,
                    strike: i == 0,
                    look_yaw: across,
                    run_speed: run,
                    ..Motion::default()
                })
            };
            let hit = posed(across, 7, |i| Motion {
                on_ground: true,
                hurt: i == 0,
                look_yaw: across,
                run_speed: run,
                ..Motion::default()
            });
            let crouch = posed(across, 40, |_| Motion {
                on_ground: true,
                crouching: true,
                vel: vel(across, 1.2),
                look_yaw: across,
                run_speed: run,
                ..Motion::default()
            });
            let list = [
                (Kind::Delver, swing(10)),
                (Kind::Forgewright, swing(24)),
                (Kind::Warden, hit),
                (Kind::Elder, crouch),
            ];
            Some(
                spots
                    .into_iter()
                    .zip(list)
                    .map(|(at, (kind, pose))| Shown {
                        kind,
                        at,
                        lift: 0.0,
                        pose,
                        holds: None,
                        armour: orvale_core::armour_model::Worn::default(),
                        beat: terrane_core::moves::REST,
                        moving: 0.0,
                    })
                    .collect(),
            )
        }
        "dwarf_back" => Some(
            row(3.6, 4, 1.35)
                .into_iter()
                .zip(Kind::ALL)
                .map(|(at, kind)| Shown {
                    kind,
                    at,
                    lift: 0.0,
                    pose: still(yaw),
                    holds: None,
                    armour: orvale_core::armour_model::Worn::default(),
                    beat: terrane_core::moves::REST,
                    moving: 0.0,
                })
                .collect(),
        ),
        "dwarf_flight" => {
            // Flying, seen from the side: hovering, cruising, diving fast and climbing.
            let across = (yaw + std::f32::consts::FRAC_PI_2).rem_euclid(std::f32::consts::TAU);
            let spots = row(5.2, 4, 1.9);
            let fly = |speed: f32, up: f32| {
                posed(across, 60, move |_| Motion {
                    vel: [vel(across, speed)[0], up, vel(across, speed)[2]],
                    flying: true,
                    look_yaw: across,
                    run_speed: run,
                    ..Motion::default()
                })
            };
            let list = [
                (Kind::Delver, fly(0.0, 0.0)),
                (Kind::Forgewright, fly(7.0, 0.0)),
                (Kind::Warden, fly(30.0, 0.0)),
                (Kind::Elder, fly(3.0, 8.0)),
            ];
            Some(
                spots
                    .into_iter()
                    .zip(list)
                    .map(|(at, (kind, pose))| Shown {
                        kind,
                        at,
                        lift: 0.8,
                        pose,
                        holds: None,
                        armour: orvale_core::armour_model::Worn::default(),
                        beat: terrane_core::moves::REST,
                        moving: 0.0,
                    })
                    .collect(),
            )
        }
        _ if name.starts_with("dwarf_walk_") || name.starts_with("dwarf_run_") => {
            // One full stride cycle in eight frames: settle for a second, then step to frame i's moment.
            let i: f32 = name.rsplit('_').next()?.parse().ok()?;
            let running = name.starts_with("dwarf_run_");
            let speed = if running {
                run
            } else {
                terrane_core::player::WALK_SPEED
            };
            let across = (yaw + std::f32::consts::FRAC_PI_2).rem_euclid(std::f32::consts::TAU);
            let motion = Motion {
                vel: vel(across, speed),
                on_ground: true,
                sprinting: running,
                look_yaw: across,
                run_speed: run,
                ..Motion::default()
            };
            let mut a = Animator::new(across);
            for _ in 0..60 {
                a.update(&motion, 1.0 / 60.0);
            }
            // Advance to the start of a cycle, then by i eighths of it, in small steps.
            let start = a.phase;
            let to = (start / std::f32::consts::TAU).ceil() * std::f32::consts::TAU
                + i / 8.0 * std::f32::consts::TAU;
            let mut pose = a.update(&motion, 1.0 / 600.0);
            let mut guard = 0;
            while a.phase < to && guard < 20_000 {
                pose = a.update(&motion, 1.0 / 600.0);
                guard += 1;
            }
            Some(vec![Shown {
                kind: Kind::Delver,
                at: eye + fwd * 3.4 - Vec3::Y * 2.0,
                lift: 0.0,
                pose,
                holds: None,
                armour: orvale_core::armour_model::Worn::default(),
                beat: terrane_core::moves::REST,
                moving: 0.0,
            }])
        }
        "dwarf_third_person" => {
            // The play view: one dwarf mid-sprint, seen from the orbit camera's spot behind and over the shoulder.
            let at = eye + fwd * terrane_core::camera::DISTANCE
                - right * terrane_core::camera::SHOULDER
                - Vec3::Y * 2.0;
            let pose = posed(yaw, 41, |_| Motion {
                vel: vel(yaw, run),
                on_ground: true,
                sprinting: true,
                look_yaw: yaw,
                run_speed: run,
                ..Motion::default()
            });
            Some(vec![Shown {
                kind: Kind::Delver,
                at,
                lift: 0.0,
                pose,
                holds: None,
                armour: orvale_core::armour_model::Worn::default(),
                beat: terrane_core::moves::REST,
                moving: 0.0,
            }])
        }
        "dwarf_fly_chase" => {
            // Fast flight from the play camera: one dwarf stretched into a dive, seen from behind and above.
            let at = eye + fwd * terrane_core::camera::DISTANCE_FAST
                - right * terrane_core::camera::SHOULDER
                - Vec3::Y * 1.6;
            let pose = posed(yaw, 90, |_| Motion {
                vel: vel(yaw, 400.0),
                flying: true,
                look_yaw: yaw,
                run_speed: run,
                ..Motion::default()
            });
            Some(vec![Shown {
                kind: Kind::Warden,
                at,
                lift: 0.0,
                pose,
                holds: None,
                armour: orvale_core::armour_model::Worn::default(),
                beat: terrane_core::moves::REST,
                moving: 0.0,
            }])
        }
        n if n.starts_with("dwarf_gear_") => {
            // `dwarf_gear_<front|side|back|swing>`: four dwarves in worn equipment (necklace, cloak, belt, gloves) at
            // tier 1, 2 and 3, and tier 3 over forgeplate armour. `swing` is side on, mid-strike.
            let view = &n["dwarf_gear_".len()..];
            let across = (yaw + std::f32::consts::FRAC_PI_2).rem_euclid(std::f32::consts::TAU);
            let facing = match view {
                "front" => toward,
                "back" => yaw,
                "side" | "swing" => across,
                _ => return None,
            };
            let tier = |t: u8| {
                orvale_core::gameplay::item::Trinket::ALL.map(|slot| {
                    orvale_core::gameplay::equipment::ALL
                        .iter()
                        .position(|e| e.slot == slot && e.tier == t)
                        .map(|p| p as u8)
                })
            };
            let forgeplate = orvale_core::armour_model::SET_KEYS
                .iter()
                .position(|k| *k == "forgeplate")
                .map(|i| i as u8);
            let outfits = [
                (tier(1), [None; 4]),
                (tier(2), [None; 4]),
                (tier(3), [None; 4]),
                (tier(3), [forgeplate; 4]),
            ];
            let mut out = Vec::new();
            for (k, ((at, kind), (gear, armour))) in row(3.6, 4, 1.35)
                .into_iter()
                .zip(Kind::ALL)
                .zip(outfits)
                .enumerate()
            {
                let pose = if view == "swing" {
                    posed(facing, 8 + 4 * k, |i| Motion {
                        on_ground: true,
                        strike: i == 0,
                        look_yaw: facing,
                        run_speed: run,
                        ..Motion::default()
                    })
                } else {
                    still(facing)
                };
                out.push(Shown {
                    kind,
                    at,
                    lift: 0.0,
                    pose,
                    holds: None,
                    armour: orvale_core::armour_model::Worn { armour, gear },
                    beat: terrane_core::moves::REST,
                    moving: 0.0,
                });
            }
            Some(out)
        }
        n if n.starts_with("dwarf_race_") => {
            // `dwarf_race_<set|bare>_<front|side|back>`: all five races side by side, each in the same armour set
            // (or none, `bare`) and tier 3 worn equipment, to check that every body fits every piece.
            let rest = &n["dwarf_race_".len()..];
            let (set, view) = rest.rsplit_once('_')?;
            let facing = match view {
                "front" => toward,
                "back" => yaw,
                "side" => toward + std::f32::consts::FRAC_PI_2,
                _ => return None,
            };
            let armour = if set == "bare" {
                [None; 4]
            } else {
                let idx = orvale_core::armour_model::SET_KEYS
                    .iter()
                    .position(|k| *k == set)?;
                [Some(idx as u8); 4]
            };
            let gear = orvale_core::gameplay::item::Trinket::ALL.map(|slot| {
                orvale_core::gameplay::equipment::ALL
                    .iter()
                    .position(|e| e.slot == slot && e.tier == 3)
                    .map(|p| p as u8)
            });
            Some(
                row(3.6, Kind::ALL.len(), 1.35)
                    .into_iter()
                    .zip(Kind::ALL)
                    .map(|(at, kind)| Shown {
                        kind,
                        at,
                        lift: 0.0,
                        pose: still(facing),
                        holds: None,
                        armour: orvale_core::armour_model::Worn { armour, gear },
                        beat: terrane_core::moves::REST,
                        moving: 0.0,
                    })
                    .collect(),
            )
        }
        n if n.starts_with("dwarf_armour_") => {
            // `dwarf_armour_<set>_<front|side|back>`: four dwarves in one set, seen from one side. `dwarf_armour_pieces_`
            // wears one piece of slate each (helmet, chestplate, leggings, boots).
            let rest = &n["dwarf_armour_".len()..];
            let (set, view) = rest.rsplit_once('_')?;
            let facing = match view {
                "front" => toward,
                "back" => yaw,
                "side" => toward + std::f32::consts::FRAC_PI_2,
                _ => return None,
            };
            let slate = 1u8;
            let worn = |i: usize| -> Option<[Option<u8>; 4]> {
                if set == "pieces" {
                    let mut w = [None; 4];
                    w[i] = Some(slate);
                    return Some(w);
                }
                let idx = orvale_core::armour_model::SET_KEYS
                    .iter()
                    .position(|k| *k == set)?;
                Some([Some(idx as u8); 4])
            };
            let mut out = Vec::new();
            for (i, (at, kind)) in row(3.6, 4, 1.35).into_iter().zip(Kind::ALL).enumerate() {
                out.push(Shown {
                    kind,
                    at,
                    lift: 0.0,
                    pose: still(facing),
                    holds: None,
                    armour: orvale_core::armour_model::Worn::armour(worn(i)?),
                    beat: terrane_core::moves::REST,
                    moving: 0.0,
                });
            }
            Some(out)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_arrow_points_along_its_velocity() {
        // The arrow's long axis is its rig's +z; `arrow_pose` must turn it to every direction it can fly: along the
        // axes, up and down at an angle, and a falling diagonal.
        let m = crate::actor::Model::new(&orvale_core::creatures::humanoid::arrow(), &[]);
        for dir in [
            [1.0f32, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            [-1.0, 0.0, 0.0],
            [0.0, 0.0, -1.0],
            [0.6, 0.4, 0.69],
            [0.5, -0.5, 0.707],
            [-0.3, -0.8, -0.5],
        ] {
            let d = Vec3::from(dir).normalize();
            let pose = orvale_core::creatures::humanoid::arrow_pose(d.to_array());
            let j = m.joints(&pose, Vec3::ZERO);
            let f = j[terrane_core::anim::HIPS]
                .transform_vector3(Vec3::Z)
                .normalize();
            assert!((f - d).length() < 1e-3, "dir {d} came out {f}");
        }
    }

    #[test]
    fn showcases_place_dwarves_ahead_of_the_camera() {
        let eye = Vec3::new(0.0, 60.0, 12.0);
        let yaw = -std::f32::consts::FRAC_PI_2; // looking toward -z
        for name in [
            "dwarf_lineup",
            "dwarf_action",
            "dwarf_work",
            "dwarf_back",
            "dwarf_flight",
            "dwarf_fly_chase",
            "dwarf_third_person",
        ] {
            let list = showcase(name, eye, yaw).expect(name);
            assert!(!list.is_empty());
            for s in list {
                assert!(
                    s.at.z < eye.z - 2.0,
                    "{name}: a dwarf is not in front: {:?}",
                    s.at
                );
            }
        }
        assert!(showcase("spawn", eye, yaw).is_none());
    }

    #[test]
    #[ignore]
    fn probe_arm_directions() {
        use terrane_core::anim::*;
        let model = Model::new(&dwarf(Kind::Delver), &[]);
        for (name, swing, fore, tw) in [
            ("hang", 0.0, 0.0, 0.0),
            ("fwd", 1.57, 0.0, 0.0),
            ("up", 2.9, 0.0, 0.0),
            ("up+elbow", 2.9, 1.0, 0.0),
            ("fwd tw+", 1.57, 0.0, 1.0),
        ] {
            let mut pose = Pose::default();
            pose.joints[ARM_R].swing = swing;
            pose.joints[FORE_R].swing = fore;
            pose.joints[ARM_R].twist = tw;
            let m = model.joints(&pose, Vec3::ZERO);
            let a = m[ARM_R].transform_vector3(-Vec3::Y).normalize();
            let f = m[FORE_R].transform_vector3(-Vec3::Y).normalize();
            let s = m[ARM_R].transform_point3(model.pivot(ARM_R));
            eprintln!("{name}: arm {a:.2} fore {f:.2} shoulder {s:.2} (facing 0 looks along +x)");
        }
        let mv = &combat::SWORD_COMBO[2];
        for t in [0.0, 0.36, 0.52] {
            let beat = mv.sample(t);
            let p = posed(0.0, 40, |_| Motion {
                on_ground: true,
                run_speed: SPRINT_SPEED,
                beat,
                ..Motion::default()
            });
            eprintln!(
                "t {t}: lean {:.2} lift {:.2} roll {:.2} bank {:.2} torso {:?} arm {:?} hips {:?}",
                p.lean,
                p.lift,
                p.roll,
                p.bank,
                p.joints[terrane_core::anim::TORSO],
                p.joints[terrane_core::anim::ARM_R],
                p.joints[terrane_core::anim::HIPS]
            );
        }
    }

    #[test]
    fn a_sleeping_dwarf_lies_flat_on_the_bed_even_from_mid_stride() {
        use orvale_core::beds::Rest;
        use orvale_core::sleep::{Sleep, BACK};
        use terrane_core::anim::{LEG_L, SHIN_R};
        let c = Character::new();
        let rest = Rest {
            foot: [0, 5, 0],
            head: [1, 5, 0],
            facing: terrane_core::model::Dir::East,
            colour: 5,
            obstructed: false,
            stand: Some([0, 5, 1]),
        };
        let mut s = Sleep::new(rest, [0.5, 5.0, 1.5], 0.0, 0.0, 0.0);
        s.step(orvale_core::sleep::LIE_DOWN + 1.0);
        let mut stride = Pose::default();
        stride.joints[LEG_L].swing = 0.9;
        stride.joints[SHIN_R].swing = -0.7;
        let f = s.figure();
        let pose = sleeping_pose(&stride, &f);
        let spine = 5.0 + terrane_core::bed::HEIGHT + BACK;
        for k in Kind::ALL {
            let joints = c.model(k).joints(&pose, Vec3::from_array(f.feet));
            // Each joint's pivot, and the soles at the ends of the shins.
            // (Not the eyelids: they sit on the face, which looks up.)
            let mut points: Vec<(usize, Vec3)> = (0..joints.len())
                .filter(|&j| j != terrane_core::anim::LIDS)
                .map(|j| (j, c.model(k).pivot(j)))
                .collect();
            points.push((terrane_core::anim::SHIN_L, Vec3::new(2.0, 0.0, 0.5)));
            points.push((SHIN_R, Vec3::new(-2.0, 0.0, 0.5)));
            for (j, at) in points {
                let p = joints[j].transform_point3(at);
                assert!((p.y - spine).abs() < 0.25, "{k:?} joint {j} at {p:?}");
                // Inside the bed's length, head toward the headboard (x = 2).
                assert!(p.x > 0.0 && p.x < 2.0, "{k:?} joint {j} at {p:?}");
            }
        }
    }

    #[test]
    fn every_dwarf_meshes() {
        let c = Character::new();
        for k in Kind::ALL {
            let t = c.model(k).triangles();
            assert!(t > 500 && t < 20_000, "{k:?}: {t} triangles");
        }
    }
}

// ---- The button line beside the plaza (rules in `orvale_core::buttons`) ----

use orvale_core::buttons::{self as btn, layout, look as blook, Outcome};

/// How far from the pad (blocks) the line is drawn and its stat panel shows.
const LINE_DRAW: f32 = 160.0;
/// Seconds a floating "+1 Grain" stays up.
const POPUP_LIFE: f32 = 1.1;

/// A floating line of text over a button after a press.
pub(crate) struct Popup {
    pub at: Vec3,
    pub text: String,
    pub rgb: [u8; 3],
    pub born: f32,
}

/// The button line's state on the window side: the ledger and the one press clock, the click latch, and the
/// press effects. The ledger is saved in the player save.
#[derive(Default)]
pub(crate) struct ButtonLine {
    presser: btn::Presser,
    /// The seed whose ledger is loaded, and its plaza ground.
    seed: Option<u64>,
    ground: f32,
    /// A right-click went down on this button since the last frame.
    pub clicked: Option<usize>,
    /// The right button is held (set by the window's mouse events).
    pub right_held: bool,
    /// Game time of each button's last press, for its animation.
    last_press: [Option<f64>; 6],
    /// Game time of each button's last refused press, for its shake.
    last_refused: [Option<f64>; 6],
    /// Each model's eased facing (yaw, radians), turning towards a nearby player.
    facing: [f32; 6],
    /// Which plate the feet are on, for the held-down plate.
    standing: Option<usize>,
    pub popups: Vec<Popup>,
    /// Blocks broken this session, for the extra-drop rolls.
    breaks: u64,
    /// The world-to-clip matrix of the last frame, for placing popups on screen.
    pub view_proj: glam::Mat4,
    /// The press clock at the last frame, for easing.
    last_frame: f64,
    /// The shrine under the crosshair, and the HUD clock when the aim reached it (for the tooltip's delay).
    pub aimed: Option<usize>,
    pub aimed_since: f32,
    /// The sidebar: pinned open with K, how far it has slid in (0 hidden, 1 in), and when the feet last left the pad.
    pub pinned: bool,
    pub side: f32,
    left_pad: f64,
    /// Nothing of the line's UI shows (a menu, the chat or the Pack is open).
    pub ui_blocked: bool,
    /// The sidebar's rolling numbers: stats as shown, and each skill's XP bar fill.
    pub shown_stats: [f32; 6],
    pub shown_fill: [f32; 6],
    /// Floating "+1" and "-5" ghosts beside the sidebar's stat rows.
    pub deltas: Vec<Delta>,
    /// HUD clock of each skill's last level up, for the row flash.
    pub level_up: [Option<f32>; 6],
    /// This visit: press times (press clock) for the rate graph, press count and stats gained.
    pub press_log: Vec<f64>,
    pub session_presses: u64,
    pub session_gained: [u64; 6],
    /// The press clock now, for the rate graph.
    pub clock: f64,
}

/// A ghost number beside a stat row in the sidebar.
pub(crate) struct Delta {
    pub stat: usize,
    pub text: String,
    pub gain: bool,
    pub born: f32,
}

impl ButtonLine {
    fn origin(&self) -> Vec3 {
        Vec3::new(0.0, self.ground, 0.0)
    }
}

impl App {
    /// The game clock for presses: seconds since start, as f64. Stalls never add presses (see `btn::Presser`).
    fn press_clock(&self) -> f64 {
        f64::from(crate::app::clock_at(self.started, self.sim_clock))
    }

    /// Make sure the ledger matches the current world, loading it the first time and on a seed change.
    fn line_world(&mut self) {
        if self.buttons.seed == Some(self.seed) {
            return;
        }
        // The ledger itself comes from the player save (`load_player`); only the world's place changes here.
        let ground = self.terrain.plan.landmarks[0].ground;
        let line = &mut self.buttons;
        line.seed = Some(self.seed);
        line.ground = ground;
        line.last_press = [None; 6];
        line.last_refused = [None; 6];
        line.popups.clear();
    }

    /// The button the aim points at, within reach, unless a block is closer.
    pub(super) fn aimed_button(&self) -> Option<usize> {
        let (eye, dir) = self.aim();
        let o = self.buttons.origin();
        let rel = [eye[0] - o.x, eye[1] - o.y, eye[2] - o.z];
        let (i, t) = layout::aimed(rel, dir, 5.0)?;
        // A block in front (a plinth is fine: it is part of the button) hides the button.
        match self.aimed {
            Some(a) => {
                let c = Vec3::new(
                    a.block[0] as f32 + 0.5,
                    a.block[1] as f32 + 0.5,
                    a.block[2] as f32 + 0.5,
                );
                let d = c.distance(Vec3::from_array(eye));
                let (lo, hi) = layout::hit_box(i);
                let inside = (0..3).all(|k| {
                    let v = [c.x - o.x, c.y - o.y, c.z - o.z][k];
                    v >= lo[k] - 0.5 && v <= hi[k] + 0.5
                });
                (inside || d + 0.9 >= t).then_some(i)
            }
            None => Some(i),
        }
    }

    /// Right mouse down. Returns true when it went to a button, so nothing is placed.
    pub(super) fn button_click(&mut self) -> bool {
        self.buttons.right_held = true;
        if !self.mode.mode().can_interact() {
            return false;
        }
        match self.aimed_button() {
            Some(i) => {
                self.buttons.clicked = Some(i);
                true
            }
            None => false,
        }
    }

    /// Once per frame: gather every press input, press through the shared clock, start the effects, save.
    pub(super) fn button_frame(&mut self) {
        if !layout::ENABLED {
            return;
        }
        self.line_world();
        let now = self.press_clock();
        let o = self.buttons.origin();
        let feet = Vec3::from_array(self.player.body.feet) - o;
        // The close-up capture shows Farming mid-press with its popup and the panel.
        let shot = self
            .capture
            .as_ref()
            .filter(|c| !c.done)
            .map(|c| c.current().name.clone());
        if shot.as_deref() == Some("button_close") {
            let t = crate::app::clock_at(self.started, self.sim_clock);
            let line = &mut self.buttons;
            self.profile.buttons = btn::Ledger {
                stats: [37, 12, 4, 2, 1, 0],
                skill_xp: [140, 60, 20, 8, 5, 0],
                presses: [0; 6],
            };
            line.last_press[1] = Some(now - 0.05);
            if line.popups.is_empty() {
                let c = layout::model_centre(1);
                line.popups.push(Popup {
                    at: o + Vec3::new(c[0], c[1] + 2.4, c[2]),
                    text: "+1 Grain   \u{2212}5 Sapphire".into(),
                    rgb: blook::colour(btn::Skill::Farming),
                    born: t - 0.15,
                });
            }
            line.popups.iter_mut().for_each(|p| p.born = t - 0.15);
        }
        let live = self.capture.is_none()
            && !self.game.menu_open()
            && !self.chat.open
            && !self.hud.pack_open
            && self.mode.mode().can_interact();
        // Each model eases round to face the player when within 6 blocks, else back to facing the walkway.
        let dt = (now - self.buttons.last_frame).clamp(0.0, 0.1) as f32;
        self.buttons.last_frame = now;
        for i in 0..6 {
            let c = Vec3::from_array(layout::model_centre(i));
            let d = feet - c;
            let near = Vec2::new(d.x, d.z).length() < 6.0;
            let target = if near { d.x.atan2(d.z) } else { 0.0 };
            let f = &mut self.buttons.facing[i];
            let mut diff = (target - *f).rem_euclid(std::f32::consts::TAU);
            if diff > std::f32::consts::PI {
                diff -= std::f32::consts::TAU;
            }
            *f += diff * (1.0 - (-dt / 0.15).exp());
        }
        let standing = layout::standing(feet.to_array()).filter(|_| live);
        self.buttons.standing = standing;
        self.ui_frame(now, dt, feet, live, shot.as_deref());
        let held = (self.buttons.right_held && self.input.grabbed && live)
            .then(|| self.aimed_button())
            .flatten();
        let inputs = btn::Inputs {
            clicked: self.buttons.clicked.take().filter(|_| live),
            held,
            standing,
        };
        let t = crate::app::clock_at(self.started, self.sim_clock);
        let line = &mut self.buttons;
        line.popups.retain(|p| t - p.born < POPUP_LIFE);
        let Some(out) = inputs.press(now, &mut line.presser, &mut self.profile.buttons) else {
            return;
        };
        match out {
            Outcome::Pressed {
                skill,
                gained,
                spent,
            } => {
                self.play_sound(Some(orvale_core::sound::Sound::Press(skill.index() as u8)));
                // The companion at your side shares the press's skill XP.
                let _ = orvale_core::gameplay::companion::feed(
                    &mut self.profile,
                    skill,
                    btn::BASE[skill.index()].xp,
                );
                let level = self.profile.buttons.skill_level(skill);
                let line = &mut self.buttons;
                let i = skill.index();
                line.last_press[i] = Some(now);
                line.press_log.push(now);
                line.session_presses += 1;
                line.session_gained[skill.stat().index()] += gained;
                line.deltas.push(Delta {
                    stat: skill.stat().index(),
                    text: format!("+{gained}"),
                    gain: true,
                    born: t,
                });
                if let Some((s, n)) = spent {
                    line.deltas.push(Delta {
                        stat: s.index(),
                        text: format!("\u{2212}{n}"),
                        gain: false,
                        born: t,
                    });
                }
                // A level up flashes the skill's sidebar row (the level was read after the press).
                let before = btn::level_for(
                    self.profile.buttons.skill_xp[i].saturating_sub(btn::BASE[i].xp),
                );
                if level > before {
                    self.play_event(orvale_core::sound::Event::LevelUp);
                    self.buttons.level_up[i] = Some(t);
                    self.level_up_fx(blook::colour(skill));
                    self.skill_level_card(skill);
                }
                let line = &mut self.buttons;
                let c = layout::model_centre(i);
                let at = o + Vec3::new(c[0], c[1] + 2.4, c[2]);
                let mut text = format!("+{gained} {}", skill.stat().name());
                if let Some((s, n)) = spent {
                    text += &format!("   \u{2212}{n} {}", s.name());
                }
                line.popups.push(Popup {
                    at,
                    text,
                    rgb: blook::colour(skill),
                    born: t,
                });
                // A burst of glowing motes from the model, in the skill colour.
                let at = o + Vec3::new(c[0], c[1] + 1.4, c[2]);
                fx::skill_burst(
                    &mut self.character.particles,
                    at.to_array(),
                    blook::colour(skill),
                    t,
                );
            }
            Outcome::TooPoor {
                skill,
                need,
                have,
                stat,
            } => {
                self.play_sound(Some(orvale_core::sound::Sound::Refused));
                let line = &mut self.buttons;
                line.last_refused[skill.index()] = Some(now);
                let c = layout::model_centre(skill.index());
                line.popups.push(Popup {
                    at: o + Vec3::new(c[0], c[1] + 2.4, c[2]),
                    text: format!("Need {need} {} (have {have})", stat.name()),
                    rgb: [200, 150, 170],
                    born: t,
                });
            }
            Outcome::Cooling => {}
        }
    }

    /// The line's UI state each frame: the aimed shrine, the sidebar's slide, rolling numbers and old ghosts.
    fn ui_frame(&mut self, now: f64, dt: f32, feet: Vec3, live: bool, shot: Option<&str>) {
        let t = crate::app::clock_at(self.started, self.sim_clock);
        // Health presets pin the bar and a damage label, so each one captures the same state every time.
        if let Some((fraction, label)) = shot.and_then(health_shot) {
            let max = orvale_core::health::max_health(&orvale_core::stats::totals(&self.profile));
            self.vitals.hp = max * fraction;
            self.vitals.label = label;
            self.vitals.label_age = 0.2;
            self.vitals.flash = if label > 0.0 { 1.0 } else { 0.0 };
            self.hud.vitals = self.vitals;
        }
        let blocked = self.game.menu_open() || self.chat.open || self.hud.pack_open;
        let aimed = if live { self.aimed_button() } else { None };
        // The tooltip and sidebar presets: a sample ledger, Foraging aimed, the sidebar pinned and in.
        let preset = matches!(shot, Some("button_tooltip") | Some("button_sidebar"));
        let aimed = if preset { Some(2) } else { aimed };
        if preset {
            self.profile.buttons = btn::Ledger {
                stats: [37, 12, 4, 2, 1, 0],
                skill_xp: [140, 60, 20, 8, 5, 0],
                presses: [0; 6],
            };
        }
        let line = &mut self.buttons;
        line.clock = now;
        line.ui_blocked = blocked && !preset;
        if aimed != line.aimed {
            line.aimed_since = t;
        }
        line.aimed = aimed;
        if preset {
            line.aimed_since = t - 1.0;
        }
        let on_pad = layout::ground(feet.x.floor() as i32, feet.z.floor() as i32).is_some()
            && (0.0..4.0).contains(&feet.y);
        if on_pad {
            line.left_pad = now;
        }
        let want = line.pinned
            || shot == Some("button_sidebar")
            || (line.seed.is_some() && now - line.left_pad < 1.5 && line.left_pad > 0.0);
        let want = want && !line.ui_blocked;
        if shot == Some("button_sidebar") {
            line.side = 1.0;
        } else if want {
            line.side = (line.side + dt / 0.25).min(1.0);
        } else {
            line.side = (line.side - dt / 0.18).max(0.0);
        }
        // Numbers roll toward their value: small steps tick, big ones count up over about 0.3 s.
        let ledger = &self.profile.buttons;
        for k in 0..6 {
            let target = ledger.stats[k] as f32;
            let cur = &mut line.shown_stats[k];
            if (target - *cur).abs() <= 1.0 || preset {
                *cur = target;
            } else {
                *cur += (target - *cur) * (1.0 - (-dt / 0.1).exp());
            }
            let (_, into, need) = ledger.skill_progress(btn::Skill::ALL[k]);
            let fill = into as f32 / need.max(1) as f32;
            let f = &mut line.shown_fill[k];
            *f = if fill < *f - 0.01 || preset {
                fill
            } else {
                *f + (fill - *f) * (1.0 - (-dt * 8.0).exp())
            };
        }
        line.deltas.retain(|d| t - d.born < 0.9);
        line.press_log.retain(|&p| now - p < 30.0);
        if preset && line.press_log.is_empty() {
            line.press_log = (0..60).map(|k| now - 29.0 + k as f64 * 0.45).collect();
            line.session_presses = 60;
            line.session_gained = [22, 6, 2, 1, 0, 0];
        }
    }

    /// Draw the six shrines: dais, frame and rim light, and the animated model floating over each.
    pub(super) fn draw_buttons(&self, frame: &mut Frame) {
        use crate::actor::{Bx, Layer};
        use glam::{Mat4, Quat};
        if !layout::ENABLED {
            return;
        }
        let o = self.buttons.origin();
        let eye = self.camera_eye();
        if eye.distance(o + Vec3::new(26.0, 2.0, 3.0)) > LINE_DRAW {
            return;
        }
        let t = self.wave_clock();
        let now = self.press_clock();
        let ledger = &self.profile.buttons;
        for (i, def) in btn::BASE.iter().enumerate() {
            let s = def.skill;
            let since = self.buttons.last_press[i].map(|p| (now - p) as f32);
            let refused = self.buttons.last_refused[i].map(|p| (now - p) as f32);
            let held = self.buttons.standing == Some(i);
            let pose = blook::pose(s, t, since, refused, held, self.buttons.facing[i]);
            let dim = refused
                .filter(|&x| (0.0..0.35).contains(&x))
                .map_or(0.0, |x| 1.0 - x / 0.35);
            let pulse = if held {
                0.5 + 0.5 * (now as f32 * std::f32::consts::TAU / btn::COOLDOWN as f32).cos()
            } else {
                0.0
            };
            let st = blook::ShrineState {
                progress: {
                    let (_, into, need) = ledger.skill_progress(s);
                    into as f32 / need.max(1) as f32
                },
                sink: pose.sink,
                flash: pose.flash,
                refused: dim,
                pulse,
            };
            let shrine: Vec<Bx> = blook::shrine(s, st)
                .into_iter()
                .map(|q| Bx {
                    min: q.min,
                    max: q.max,
                    rgb: q.rgb,
                    glow: q.glow,
                })
                .collect();
            let p = layout::plate_centre(i);
            frame.boxes(
                Layer::World,
                Mat4::from_translation(o + Vec3::from_array(p)),
                &shrine,
                255,
            );
            // The model floating over the dais.
            let c = layout::model_centre(i);
            let sq = pose.squash.max(0.3);
            let side = 1.0 / sq.sqrt();
            let rot = Quat::from_rotation_y(pose.yaw);
            let m = Mat4::from_scale_rotation_translation(
                Vec3::new(side, sq, side) * blook::SCALE,
                rot,
                o + Vec3::new(c[0], c[1] + pose.lift, c[2]) + rot * Vec3::new(pose.shake, 0.0, 0.0),
            );
            let parts: Vec<Bx> = blook::model(s)
                .iter()
                .map(|q| Bx {
                    min: q.min,
                    max: q.max,
                    rgb: if q.glow && pose.flash > 0.0 {
                        blook::colour(s)
                    } else {
                        q.rgb
                    },
                    glow: q.glow,
                })
                .collect();
            frame.boxes(Layer::World, m, &parts, 255);
            frame.blob(o + Vec3::new(p[0], p[1], p[2]), 1.0, 0.3);
        }
    }
}

/// How many of a broken block's main drop to give: skill attributes (Double Ore, Crop and Log Chance) can add
/// more. The roll comes from the cell and a running break count (`btn::perks::drop_count`).
pub(super) fn skill_drop_count(
    line: &mut ButtonLine,
    ledger: &btn::Ledger,
    block: BlockId,
    cell: [i32; 3],
) -> u32 {
    let Some(perk) =
        orvale_core::blocks::def(block).and_then(|d| btn::perks::drop_perk(d.material))
    else {
        return 1;
    };
    line.breaks = line.breaks.wrapping_add(1);
    btn::perks::drop_count(ledger.perk(perk), cell, line.breaks)
}

/// The floating press text and, near the pad, the stat panel. Drawn in the HUD's egui pass.
pub(super) fn buttons_ui(ctx: &egui::Context, line: &ButtonLine, ledger: &btn::Ledger, t: f32) {
    use egui::{Align2, Color32, FontFamily, FontId, Id, LayerId, Order, Pos2, Vec2};
    let painter = ctx.layer_painter(LayerId::new(Order::Background, Id::unique("button-line")));
    let screen = ctx.content_rect();
    let display = |s: f32| FontId::new(s, FontFamily::Name("display".into()));
    for p in &line.popups {
        let age = (t - p.born) / POPUP_LIFE;
        let w = p.at + Vec3::Y * (age * 1.2);
        let clip = line.view_proj * w.extend(1.0);
        if clip.w <= 0.1 {
            continue;
        }
        let ndc = clip.truncate() / clip.w;
        let pos = Pos2::new(
            screen.left() + (ndc.x * 0.5 + 0.5) * screen.width(),
            screen.top() + (0.5 - ndc.y * 0.5) * screen.height(),
        );
        let a = ((1.0 - age) * 1.6).clamp(0.0, 1.0);
        let col = Color32::from_rgba_unmultiplied(p.rgb[0], p.rgb[1], p.rgb[2], (a * 255.0) as u8);
        let shade = Color32::from_rgba_unmultiplied(22, 26, 44, (a * 200.0) as u8);
        painter.text(
            pos + Vec2::new(1.5, 1.5),
            Align2::CENTER_CENTER,
            &p.text,
            display(20.0),
            shade,
        );
        painter.text(pos, Align2::CENTER_CENTER, &p.text, display(20.0), col);
    }
    if line.ui_blocked {
        return;
    }
    if let Some(i) = line.aimed {
        let a = ((t - line.aimed_since - 0.15) / 0.12).clamp(0.0, 1.0);
        if a > 0.0 {
            button_tip(ctx, &btn::sidebar::tip(ledger, btn::Skill::ALL[i]), a);
        }
    }
}

/// Paint a row of text pieces left to right from `at`, each in its own font and colour. Returns the end x.
fn spans(
    p: &egui::Painter,
    at: egui::Pos2,
    parts: &[(String, egui::FontId, egui::Color32)],
) -> f32 {
    let mut x = at.x;
    for (text, font, col) in parts {
        let r = p.text(
            egui::Pos2::new(x, at.y),
            egui::Align2::LEFT_CENTER,
            text,
            font.clone(),
            *col,
        );
        x = r.right();
    }
    x
}

/// The shrine tooltip: style 2 (sharp chamfered plate, lined border, gold accents), right of the crosshair.
fn button_tip(ctx: &egui::Context, tip: &btn::sidebar::Tip, a: f32) {
    use crate::menu::look::{alpha, body_font, display_font};
    use egui::{Align2, Id, LayerId, Order, Pos2, Rect, Vec2};
    let p = ctx.layer_painter(LayerId::new(Order::Foreground, Id::unique("button-tip")));
    let screen = ctx.content_rect();
    let skill_c = blook::colour(tip.skill);
    let w = 330.0;
    let rows = 8.0 + tip.perks.len() as f32;
    let h = 26.0 + rows * 22.0;
    // The shared toolkit places it: it follows the pointer, flips and clamps at the screen edge. With no pointer it
    // sits at the screen centre.
    let pointer = ctx
        .input(|i| i.pointer.latest_pos())
        .unwrap_or(screen.center());
    let origin = crate::menu::tooltip::follow_pos(
        ctx,
        Id::unique("button_tip_pos"),
        pointer,
        Vec2::new(w, h),
        Vec2::new(16.0, 16.0),
    );
    let r = Rect::from_min_size(origin + Vec2::new(0.0, 6.0 * (1.0 - a)), Vec2::new(w, h));
    crate::menu::plate::tooltip_plate(&p, r, a, theme::STROKE, theme::EMBER);
    let left = r.left() + 16.0;
    let right = r.right() - 16.0;
    let mut y = r.top() + 22.0;
    let line = |y: f32| {
        crate::menu::tooltip::rule(&p, left, y, right - left, alpha(theme::RULE, a));
    };
    p.text(
        Pos2::new(left, y),
        Align2::LEFT_CENTER,
        tip.title.to_uppercase(),
        display_font(18.0),
        alpha(skill_c, a),
    );
    p.text(
        Pos2::new(right, y),
        Align2::RIGHT_CENTER,
        format!("Tier {}", tip.tier),
        display_font(14.0),
        alpha(theme::EMBER, a),
    );
    y += 28.0;
    let body = body_font(15.0);
    let cream = alpha(theme::CREAM, a);
    let muted = alpha(theme::MUTED, a);
    let poor = alpha([150, 140, 200], a);
    spans(
        &p,
        Pos2::new(left, y),
        &[
            ("Gain  ".into(), body.clone(), muted),
            (
                format!("+{} {}", tip.gain, tip.gains.name()),
                body.clone(),
                alpha(skill_c, a),
            ),
        ],
    );
    let (cost, cost_c) = match tip.cost {
        Some((n, s)) => (
            format!("{n} {}", s.name()),
            if tip.short > 0 { poor } else { cream },
        ),
        None => ("free".into(), alpha(theme::GLOW, a)),
    };
    p.text(
        Pos2::new(right, y),
        Align2::RIGHT_CENTER,
        cost,
        body.clone(),
        cost_c,
    );
    p.text(
        Pos2::new(right - 120.0, y),
        Align2::RIGHT_CENTER,
        "Cost",
        body.clone(),
        muted,
    );
    y += 22.0;
    match tip.boost {
        Some(b) => {
            let extra = b.per_point * b.points;
            spans(
                &p,
                Pos2::new(left, y),
                &[
                    ("Boost  ".into(), body.clone(), muted),
                    (
                        format!("+{extra}% from {} {}", b.points, b.from.name()),
                        body.clone(),
                        if b.points > 0 {
                            alpha(skill_c, a)
                        } else {
                            poor
                        },
                    ),
                ],
            );
            p.text(
                Pos2::new(right, y),
                Align2::RIGHT_CENTER,
                format!("+{}% each", b.per_point),
                body.clone(),
                muted,
            );
        }
        None => {
            p.text(
                Pos2::new(left, y),
                Align2::LEFT_CENTER,
                "Boost  none: the top of the chain",
                body.clone(),
                muted,
            );
        }
    }
    y += 22.0;
    let have = match (tip.cost, tip.affordable) {
        (Some((_, s)), _) if tip.short > 0 => {
            format!("Need {} more {} (have {})", tip.short, s.name(), tip.have)
        }
        (Some((_, s)), Some(n)) => {
            format!("You have {} {}  \u{2192}  {n} presses", tip.have, s.name())
        }
        _ => "Always free: the start of the chain".into(),
    };
    p.text(
        Pos2::new(left, y),
        Align2::LEFT_CENTER,
        have,
        body_font(14.0),
        if tip.short > 0 { poor } else { muted },
    );
    y += 16.0;
    line(y);
    y += 18.0;
    p.text(
        Pos2::new(left, y),
        Align2::LEFT_CENTER,
        format!("{} {}", tip.skill.name(), tip.level),
        display_font(15.0),
        cream,
    );
    let bar = Rect::from_min_max(
        Pos2::new(left + 110.0, y - 4.0),
        Pos2::new(right - 80.0, y + 4.0),
    );
    p.rect_filled(bar, 0.0, alpha(theme::SHADE, a));
    let fill = tip.xp_into as f32 / tip.xp_need.max(1) as f32;
    p.rect_filled(
        Rect::from_min_max(
            bar.min,
            Pos2::new(bar.left() + bar.width() * fill, bar.bottom()),
        ),
        0.0,
        alpha(skill_c, a),
    );
    p.text(
        Pos2::new(right, y),
        Align2::RIGHT_CENTER,
        format!("{}/{} xp", tip.xp_into, tip.xp_need),
        body_font(13.0),
        muted,
    );
    y += 24.0;
    for perk in &tip.perks {
        let c = if perk.live {
            cream
        } else {
            alpha(theme::FAINT, 0.7 * a)
        };
        p.text(
            Pos2::new(left, y),
            Align2::LEFT_CENTER,
            perk.name,
            body.clone(),
            c,
        );
        let v = if perk.live {
            format!("+{:.0}%", perk.value)
        } else {
            format!("+{:.0}%  soon", perk.value)
        };
        p.text(
            Pos2::new(right, y),
            Align2::RIGHT_CENTER,
            v,
            body.clone(),
            c,
        );
        y += 22.0;
    }
    y -= 4.0;
    line(y);
    y += 18.0;
    p.text(
        Pos2::new(left, y),
        Align2::LEFT_CENTER,
        "Stand on it or hold right-click: 4 a second",
        body_font(13.0),
        alpha(theme::FAINT, a),
    );
}

/// Where the left sidebar starts: under whatever the HUD has put in the top left corner (the F3 panel), which
/// records its bottom edge in egui memory under `hud.top_left_bottom` each frame. 16 px from the top otherwise.
pub(crate) const TOP_LEFT_BOTTOM: &str = "hud.top_left_bottom";

/// The stats sidebar on the left: the stat chain with ghost deltas, the next press, skills with tier badges,
/// skill attributes and this visit's presses. Drawn in the HUD's glass pass, so its sheet is glass.
pub(super) fn buttons_sidebar(
    ctx: &egui::Context,
    line: &ButtonLine,
    ledger: &btn::Ledger,
    t: f32,
) {
    use crate::menu::look::{self, alpha, body_font, display_font};
    use egui::{Align2, Id, LayerId, Order, Pos2, Rect, Stroke, Vec2};
    if line.side <= 0.0 || line.ui_blocked {
        return;
    }
    let ease = 1.0 - (1.0 - line.side).powi(3);
    let screen = ctx.content_rect();
    let below = ctx
        .data(|d| d.get_temp::<f32>(Id::unique(TOP_LEFT_BOTTOM)))
        .map_or(screen.top() + 16.0, |b| b + 12.0);
    let w = 300.0;
    let x0 = screen.left() + 16.0 - (1.0 - ease) * (w + 20.0);
    let avail = screen.bottom() - 16.0 - below;
    // Section heights; the lowest-priority ones drop out when the screen is short.
    let head = 46.0;
    let stats_h = 30.0 + 26.0 * 6.0;
    let next_h = 30.0 + 22.0 * 2.0 + 8.0;
    let skills_h = 30.0 + 30.0 * 6.0;
    let perks_h = 30.0 + 20.0 * 6.0;
    let session_h = 30.0 + 22.0 + 40.0;
    let mut h = head + stats_h + next_h + skills_h + 16.0;
    let show_perks = h + perks_h <= avail;
    if show_perks {
        h += perks_h;
    }
    let show_session = h + session_h <= avail;
    if show_session {
        h += session_h;
    }
    let r = Rect::from_min_size(Pos2::new(x0, below), Vec2::new(w, h.min(avail.max(200.0))));
    if crate::menu::liquid::on(ctx) {
        crate::menu::liquid::sheet(ctx, r);
    } else {
        ctx.layer_painter(LayerId::new(
            Order::Background,
            Id::unique("button-side-bg"),
        ))
        .extend(look::panel_shapes(r));
    }
    let p = ctx
        .layer_painter(LayerId::new(Order::Foreground, Id::unique("button-side")))
        .with_clip_rect(r);
    let a = ease;
    let left = r.left() + 18.0;
    let right = r.right() - 18.0;
    let cream = alpha(theme::CREAM, a);
    let muted = alpha(theme::MUTED, a);
    let faint = alpha(theme::FAINT, a);
    let gold = alpha(theme::EMBER, a);
    let rule = |y: f32| {
        p.line_segment(
            [Pos2::new(left, y), Pos2::new(right, y)],
            Stroke::new(1.0_f32, alpha(theme::RULE, a)),
        );
    };
    let heading = |y: f32, text: &str| {
        p.text(
            Pos2::new(left, y),
            Align2::LEFT_CENTER,
            text,
            display_font(14.0),
            gold,
        );
        let end = left + 8.0 + 9.0 * text.len() as f32;
        p.line_segment(
            [Pos2::new(end, y), Pos2::new(right, y)],
            Stroke::new(1.0_f32, alpha(theme::RULE, 0.8 * a)),
        );
    };
    // Header.
    let mut y = r.top() + 24.0;
    p.text(
        Pos2::new(left, y),
        Align2::LEFT_CENTER,
        "Hearth Stats",
        display_font(20.0),
        gold,
    );
    p.text(
        Pos2::new(right, y),
        Align2::RIGHT_CENTER,
        format!("Skill level {}", ledger.shown_total_level()),
        body_font(14.0),
        muted,
    );
    y += 20.0;
    rule(y);
    y += 2.0;
    // The active shrine: the one stood on, else the one aimed at.
    let active = line.standing.or(line.aimed);
    // Stats chain.
    y += 22.0;
    heading(y, "Stats");
    y += 26.0;
    for (k, s) in btn::Skill::ALL.iter().enumerate() {
        let c = blook::colour(*s);
        let row = Rect::from_min_max(
            Pos2::new(r.left() + 6.0, y - 12.0),
            Pos2::new(r.right() - 6.0, y + 12.0),
        );
        if active == Some(k) {
            p.rect_filled(row, 0.0, alpha(theme::DUSK, 0.55 * a));
            // The active row is marked by a thin gold foot rule, not a one-sided bar.
            p.rect_filled(
                Rect::from_min_size(
                    Pos2::new(row.left() + 4.0, row.bottom() - 1.0),
                    Vec2::new(row.width() - 8.0, 1.0),
                ),
                0.0,
                gold,
            );
        }
        p.rect_filled(
            Rect::from_center_size(Pos2::new(left + 5.0, y), Vec2::splat(10.0)),
            0.0,
            alpha(c, a),
        );
        if k > 0 {
            // The chain: each stat feeds the next one down.
            p.text(
                Pos2::new(left + 5.0, y - 13.0),
                Align2::CENTER_CENTER,
                "\u{2193}",
                body_font(10.0),
                alpha(theme::FAINT, 0.6 * a),
            );
        }
        p.text(
            Pos2::new(left + 20.0, y),
            Align2::LEFT_CENTER,
            s.stat().name(),
            body_font(16.0),
            cream,
        );
        let shown = line.shown_stats[k].round() as u64;
        let vr = p.text(
            Pos2::new(right - 56.0, y),
            Align2::RIGHT_CENTER,
            group(shown),
            display_font(17.0),
            alpha(c, a),
        );
        // Ghost deltas float up and fade beside the value.
        for d in line.deltas.iter().filter(|d| d.stat == k) {
            let age = ((t - d.born) / 0.9).clamp(0.0, 1.0);
            let col = if d.gain { theme::GLOW } else { theme::FAINT };
            p.text(
                Pos2::new(vr.right() + 8.0, y - 14.0 * age),
                Align2::LEFT_CENTER,
                &d.text,
                body_font(14.0),
                alpha(col, a * (1.0 - age)),
            );
        }
        y += 26.0;
    }
    // The next press.
    y += 6.0;
    heading(y, "Next press");
    y += 24.0;
    match active {
        Some(i) => {
            let tip = btn::sidebar::tip(ledger, btn::Skill::ALL[i]);
            let c = blook::colour(tip.skill);
            p.text(
                Pos2::new(left, y),
                Align2::LEFT_CENTER,
                format!("+{} {}", tip.gain, tip.gains.name()),
                body_font(15.0),
                alpha(c, a),
            );
            let cost = tip.cost.map_or("free".to_string(), |(n, s)| {
                format!("\u{2212}{n} {}", s.name())
            });
            p.text(
                Pos2::new(right, y),
                Align2::RIGHT_CENTER,
                cost,
                body_font(15.0),
                cream,
            );
            y += 22.0;
            let more = match (
                tip.affordable,
                btn::sidebar::drain_seconds(ledger, tip.skill),
            ) {
                _ if tip.short > 0 => format!("Need {} more", tip.short),
                (Some(n), Some(s)) => format!("{n} presses, {s:.1} s at full speed"),
                _ => "Free, 4 presses a second".into(),
            };
            p.text(
                Pos2::new(left, y),
                Align2::LEFT_CENTER,
                more,
                body_font(14.0),
                muted,
            );
        }
        None => {
            p.text(
                Pos2::new(left, y),
                Align2::LEFT_CENTER,
                "Stand on a shrine or aim at one",
                body_font(14.0),
                faint,
            );
            y += 22.0;
        }
    }
    y += 30.0;
    // Skills with XP bars and tier badges.
    heading(y, "Skills");
    y += 26.0;
    for (k, s) in btn::Skill::ALL.iter().enumerate() {
        let c = blook::colour(*s);
        let flash = line.level_up[k].map_or(0.0, |b| (1.0 - (t - b) / 0.8).clamp(0.0, 1.0));
        if flash > 0.0 {
            p.rect_filled(
                Rect::from_min_max(
                    Pos2::new(r.left() + 6.0, y - 13.0),
                    Pos2::new(r.right() - 6.0, y + 13.0),
                ),
                0.0,
                alpha(theme::EMBER, 0.35 * flash * a),
            );
        }
        p.text(
            Pos2::new(left, y - 4.0),
            Align2::LEFT_CENTER,
            s.name(),
            body_font(15.0),
            cream,
        );
        p.text(
            Pos2::new(left + 96.0, y - 4.0),
            Align2::LEFT_CENTER,
            btn::shown_level(ledger.skill_level(*s)).to_string(),
            display_font(15.0),
            alpha(c, a),
        );
        let bar = Rect::from_min_max(Pos2::new(left, y + 8.0), Pos2::new(left + 150.0, y + 11.0));
        p.rect_filled(bar, 0.0, alpha(theme::SHADE, 0.9 * a));
        p.rect_filled(
            Rect::from_min_max(
                bar.min,
                Pos2::new(bar.left() + bar.width() * line.shown_fill[k], bar.bottom()),
            ),
            0.0,
            alpha(c, a),
        );
        // Tier badges: lit when open, outlined with the opening level when not.
        for (j, b) in btn::sidebar::badges(ledger, *s).iter().enumerate() {
            let bx = Rect::from_min_size(
                Pos2::new(right - 104.0 + j as f32 * 27.0, y - 10.0),
                Vec2::new(24.0, 18.0),
            );
            if b.open {
                p.rect_filled(bx, 0.0, alpha(theme::DUSK, 0.9 * a));
                p.rect_stroke(
                    bx,
                    0.0,
                    Stroke::new(1.0_f32, gold),
                    egui::StrokeKind::Inside,
                );
                p.text(
                    bx.center(),
                    Align2::CENTER_CENTER,
                    btn::sidebar::roman(b.tier),
                    display_font(12.0),
                    gold,
                );
            } else {
                p.rect_stroke(
                    bx,
                    0.0,
                    Stroke::new(1.0_f32, alpha(theme::RULE, a)),
                    egui::StrokeKind::Inside,
                );
                p.text(
                    bx.center(),
                    Align2::CENTER_CENTER,
                    b.opens_at.to_string(),
                    body_font(11.0),
                    faint,
                );
            }
        }
        y += 30.0;
    }
    if show_perks {
        y += 4.0;
        heading(y, "Skill attributes");
        y += 24.0;
        for perk in btn::perks::Perk::ALL {
            let live = perk.live();
            let c = if live {
                cream
            } else {
                alpha(theme::FAINT, 0.7 * a)
            };
            p.text(
                Pos2::new(left, y),
                Align2::LEFT_CENTER,
                perk.short(),
                body_font(14.0),
                c,
            );
            p.text(
                Pos2::new(left + 128.0, y),
                Align2::LEFT_CENTER,
                format!("+{}% / {} lv", perk.per_level(), &perk.skill().name()[..3]),
                body_font(12.0),
                faint,
            );
            let v = if live {
                format!("+{:.0}%", ledger.perk(perk))
            } else {
                "soon".into()
            };
            p.text(
                Pos2::new(right, y),
                Align2::RIGHT_CENTER,
                v,
                body_font(14.0),
                c,
            );
            y += 20.0;
        }
        y += 6.0;
    }
    if show_session {
        y += 4.0;
        heading(y, "This visit");
        y += 22.0;
        let gained: u64 = line.session_gained.iter().sum();
        p.text(
            Pos2::new(left, y),
            Align2::LEFT_CENTER,
            format!(
                "{} presses, {} stats gained",
                line.session_presses,
                group(gained)
            ),
            body_font(14.0),
            muted,
        );
        y += 16.0;
        // Presses per second over the last 30 s, as a bar sparkline (oldest at the left).
        let bins = btn::sidebar::rate(&line.press_log, line.clock, 30.0, 30);
        let box_ = Rect::from_min_max(Pos2::new(left, y), Pos2::new(right, y + 30.0));
        let bw = box_.width() / bins.len() as f32;
        for (i, v) in bins.iter().enumerate() {
            let hgt = (v / 4.0).clamp(0.0, 1.0) * box_.height();
            if hgt > 0.0 {
                p.rect_filled(
                    Rect::from_min_max(
                        Pos2::new(box_.left() + i as f32 * bw + 1.0, box_.bottom() - hgt),
                        Pos2::new(box_.left() + (i + 1) as f32 * bw - 1.0, box_.bottom()),
                    ),
                    0.0,
                    alpha(theme::EMBER_SOFT, 0.85 * a),
                );
            }
        }
        p.line_segment(
            [box_.left_bottom(), box_.right_bottom()],
            Stroke::new(1.0_f32, alpha(theme::RULE, a)),
        );
    }
}

/// A count with thin spaces between thousands: 12 345.
fn group(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push('\u{2009}');
        }
        out.push(ch);
    }
    out
}

// ---- The player's bow ----------------------------------------------------------------------------------------------
// Right-click with a bow in the hand draws it (`combat_moves::BOW_DRAW` holds the arm out while the button is down);
// the longer it is held the further the draw stage (`orvale_core::bow`: three stages, each with its own speed, damage
// and knockback). Letting go looses an arrow from the bag (Creative has no limit). The arrow is one of the creature
// world's own (`creatures::arrow::Arrow::fired`), so it flies on the same fixed tick as a skeleton's and is drawn
// between the last two ticks: smooth at any frame rate. What a bow is lives in the bow table, never here.
use orvale_core::bow::{self, ArrowDef, BowDef};
use orvale_core::creatures::arrow::Arrow;
use orvale_core::gameplay::inventory::Stack;

/// The player's draw: how long the button has been held, the arrow loaded when it began, the stage last reached and
/// seconds before the bow may be drawn again.
#[derive(Default)]
pub(crate) struct Draw {
    pub(crate) held: Option<f32>,
    loaded: Option<&'static ArrowDef>,
    stage: usize,
    cool: f32,
    /// A right-click that came while the bow was recovering; it starts the draw as soon as the bow is ready.
    queued: bool,
    /// Seconds since the last "no arrows" notice, so a held click does not stack them.
    nag: f32,
    /// Seconds since the string was let go (it snaps and settles for a moment), and the pull it was let go from.
    snap: Option<f32>,
    snap_pull: f32,
    /// A capture pins the snap at this many seconds.
    snap_pin: Option<f32>,
    /// The 0-based stage of the last arrow loosed (how fast it slides off the string).
    shot_stage: usize,
    /// The nocked arrow's tail and head in world blocks, as last drawn; a loosed arrow starts exactly there.
    pub(crate) nock_world: Option<([f32; 3], [f32; 3])>,
}

/// How long the string takes to settle after a shot, seconds.
const SNAP_TIME: f32 = 0.4;

impl Draw {
    /// The reticle's state while drawing: how far (0 to 1) and the stage reached (0 to 3).
    pub(crate) fn reticle(&self, def: &BowDef) -> Option<(f32, usize)> {
        self.held
            .map(|t| (bow::pull(def, t), bow::stage_of(def, t)))
    }
}

impl App {
    /// How far the held bow is drawn, 0 to 1 (0 with no bow or no draw), for the view's zoom.
    pub(super) fn bow_pull(&self) -> f32 {
        match (self.character.bow.held, self.held_bow()) {
            (Some(t), Some(def)) => bow::pull(def, t),
            _ => 0.0,
        }
    }

    /// The bow in the selected hotbar key, if any.
    pub(super) fn held_bow(&self) -> Option<&'static BowDef> {
        match self
            .profile
            .hotbar
            .selected_stack(&self.profile.inventory)?
        {
            Stack::Gear(g) => bow::def(g.item),
            _ => None,
        }
    }

    /// Arrows the player can loose now, and which kind: the last kind in `bow::ARROWS` the bag holds (tipped first). Creative has the first kind always.
    fn arrow_loaded(&self) -> Option<&'static ArrowDef> {
        if !self.mode.mode().stocks_blocks() {
            return bow::ARROWS.first();
        }
        // Tipped arrows go first (a player who made them means to shoot them); the plain kind is the last resort.
        bow::ARROWS
            .iter()
            .rev()
            .find(|a| self.profile.inventory.count(a.key) > 0)
    }

    /// The string (and, while drawn, the arrow nocked on it) of the bow in the hand, in the bow model's frame: straight
    /// at rest, drawn back as the draw grows. A capture pinned mid-move (`pinned` holds its share) draws to that share.
    /// The string's state: pull, extra depth at full draw, and whether an arrow is nocked.
    fn nock_state(&self, def: &BowDef, pinned: Option<f32>) -> (f32, f32, bool) {
        let b = &self.character.bow;
        if let Some(t) = b.snap_pin.or(b.snap) {
            // Let go: the string springs forward past rest and rings out (damped), with no arrow on it.
            return (
                b.snap_pull * (-t * 16.0).exp() * (t * 55.0).cos(),
                0.0,
                false,
            );
        }
        match (b.held, pinned) {
            // Past the last stage the string eases three voxels deeper over a quarter second.
            (Some(t), _) => (
                bow::pull(def, t),
                ((t - def.stages[2].at) / 0.25).clamp(0.0, 1.0),
                true,
            ),
            (None, Some(share)) => (
                (share / 0.55).clamp(0.0, 1.0),
                ((share - 0.55) / 0.35).clamp(0.0, 1.0),
                share > 0.05,
            ),
            _ => (0.0, 0.0, false),
        }
    }

    pub(super) fn nock_pieces(
        &self,
        pinned: Option<f32>,
    ) -> Option<Vec<orvale_core::item_look::Piece>> {
        let def = self.held_bow()?;
        let b = &self.character.bow;
        let head = b
            .loaded
            .or_else(|| bow::ARROWS.first())
            .map_or(bow::FLINT_ARROW.head, |a| a.head);
        // Just after the release the arrow is still the hand's: it slides off the string at the shot's speed (in the
        // bow's cells: one arrow length is 16) until the flying arrow takes over (`arrow::HANDOFF`).
        if let Some(t) = b.snap_pin.or(b.snap) {
            if t < orvale_core::creatures::arrow::HANDOFF {
                let (pull, _, _) = self.nock_state(def, pinned);
                let speed = def.stages[b.shot_stage.min(2)].speed;
                let slide = speed * t / orvale_core::creatures::arrow::RIG_LENGTH * 16.0;
                return Some(orvale_core::item_forge::bow_loosed(
                    &def.look, head, pull, slide,
                ));
            }
        }
        let (pull, full, nocked) = self.nock_state(def, pinned);
        // The full-draw tremble moves the whole bow with its arrow (`bow::tremble`, through the bow's kick), never the
        // string alone.
        Some(orvale_core::item_forge::bow_string(
            &def.look, head, pull, full, nocked,
        ))
    }

    /// How many arrows the bag holds of the kind a drawn bow would loose (for the reticle's count).
    pub(crate) fn arrows_left(&self) -> Option<u32> {
        if !self.mode.mode().stocks_blocks() {
            return None;
        }
        Some(
            bow::ARROWS
                .iter()
                .map(|a| self.profile.inventory.count(a.key))
                .sum(),
        )
    }

    /// Right-click with a bow: start to draw it. Returns true when the click was the bow's.
    pub(super) fn bow_press(&mut self) -> bool {
        if self.held_bow().is_none() || !self.mode.mode().can_interact() {
            return false;
        }
        let d = &self.character.bow;
        if d.held.is_some() {
            return true;
        }
        if d.cool > 0.0 {
            // Too soon after a release: remember the click, and start the draw when the bow is ready.
            self.character.bow.queued = true;
            return true;
        }
        let Some(arrow) = self.arrow_loaded() else {
            if self.character.bow.nag <= 0.0 {
                self.character.bow.nag = 1.5;
                self.notify(orvale_core::notice::Kind::CantDo, "No arrows to draw", None);
            }
            return true;
        };
        self.character.slamming = false;
        self.character.attack.hold(&combat::BOW_DRAW);
        self.character.bow.held = Some(0.0);
        self.character.bow.snap = None;
        self.character.bow.nock_world = None;
        self.character.bow.loaded = Some(arrow);
        self.character.bow.stage = 0;
        true
    }

    /// The right button went up: a bow drawn to a stage looses its arrow; one let go too early keeps it.
    pub(super) fn bow_release(&mut self) {
        self.character.bow.queued = false;
        let Some(t) = self.character.bow.held.take() else {
            return;
        };
        self.character.attack.release_guard();
        let (Some(def), Some(arrow)) = (self.held_bow(), self.character.bow.loaded.take()) else {
            return;
        };
        let stage = bow::stage_of(def, t);
        if stage == 0 {
            self.character.bow.cool = 0.05;
            return;
        }
        self.character.bow.snap_pull = bow::pull(def, t);
        self.loose(def, arrow, stage - 1);
    }

    /// Loose an arrow at 0-based `stage`: spend it, build the shot from the table, and send it into the creature world.
    fn loose(&mut self, def: &'static BowDef, arrow: &'static ArrowDef, stage: usize) {
        use orvale_core::stats::{totals, Stat};
        if self.mode.mode().stocks_blocks()
            && self.profile.inventory.take_material(arrow.key, 1).is_err()
        {
            return;
        }
        let (eye, dir) = self.aim();
        // The arrow leaves from where the nocked one was drawn (its middle), so nothing jumps; it is aimed at the
        // point 30 blocks down the view so it still flies to the crosshair, and it turns from the nocked pose to
        // its flight line over a tenth of a second (Arrow::leaving).
        let nocked = self.character.bow.nock_world.take();
        let (start, look) = match nocked {
            Some((t, h)) => (
                Some([
                    (t[0] + h[0]) * 0.5,
                    (t[1] + h[1]) * 0.5,
                    (t[2] + h[2]) * 0.5,
                ]),
                Some([h[0] - t[0], h[1] - t[1], h[2] - t[2]]),
            ),
            None => (None, None),
        };
        let dir = match start {
            Some(s) => {
                let g = [
                    eye[0] + dir[0] * 30.0 - s[0],
                    eye[1] + dir[1] * 30.0 - s[1],
                    eye[2] + dir[2] * 30.0 - s[2],
                ];
                let n = (g[0] * g[0] + g[1] * g[1] + g[2] * g[2]).sqrt().max(1e-3);
                [g[0] / n, g[1] / n, g[2] / n]
            }
            None => dir,
        };
        let spread = def.stages[stage].spread;
        let turn = [
            (self.creatures.roll() - 0.5) * 2.0 * spread,
            (self.creatures.roll() - 0.5) * 2.0 * spread,
        ];
        let shot = bow::shot(def, arrow, stage, dir, turn);
        let strength = totals(&self.profile).get(Stat::Strength).max(0.0);
        let damage = shot.damage * (1.0 + strength / 100.0);
        // From just in front of the eye and a little low, where the bow's string is, so it reads as leaving the bow.
        let at = start.unwrap_or([
            eye[0] + dir[0] * 0.5,
            eye[1] + dir[1] * 0.5 - 0.12,
            eye[2] + dir[2] * 0.5,
        ]);
        let mut a = Arrow::fired(shot, damage, at, arrow.head)
            .of_kind(bow::arrow_index(arrow.key).unwrap_or(0));
        if let Some(l) = look {
            a = a.leaving(l);
        }
        self.character.bow.shot_stage = stage;
        self.creatures.shoot(a);
        self.character.bow.snap = Some(0.0);
        self.character.bow.cool = bow::RECOVER;
        self.character.hand.strike();
        self.player.act_strike = true;
        self.player.orbit.kick(0.12 + 0.12 * stage as f32);
        self.creature_sound(orvale_core::sound::Creature::BowShoot, at);
    }

    /// One frame of the draw: it grows while the button is held, slows the walk, and ends if the bow is put away, a
    /// menu opens or the player can no longer act. Stage steps give a glint at the bow. Also picks up arrows walked over.
    pub(super) fn bow_frame(&mut self, dt: f32) {
        // A capture pins the hold time, so its frames show the same sway each run.
        let sway = match (self.character.bow.held, self.held_bow()) {
            (Some(t), Some(def)) => bow::tremble(def, t),
            _ => [0.0; 3],
        };
        let ch = &mut self.character.bow;
        ch.cool = (ch.cool - dt).max(0.0);
        ch.nag = (ch.nag - dt).max(0.0);
        if let Some(t) = ch.snap {
            let t = t + dt;
            ch.snap = (t < SNAP_TIME).then_some(t);
        }
        // Recoil: the bow jolts back toward the player and settles.
        let kick = ch.snap.map_or(0.0, |t| 0.05 * (-t * 14.0).exp());
        crate::hud::model::set_bow_kick([sway[0], sway[1], kick + sway[2]]);
        if ch.queued && ch.cool <= 0.0 {
            ch.queued = false;
            self.bow_press();
        }
        let def = self.held_bow();
        let busy = self.game.menu_open()
            || self.chat.open
            || self.hud.pack_open
            || !self.input.grabbed
            || !self.mode.mode().can_interact();
        if self.character.bow.held.is_some() && (def.is_none() || busy || self.vitals.dead) {
            self.character.bow.held = None;
            self.character.bow.loaded = None;
            self.character.attack.release_guard();
        }
        match (self.character.bow.held, def) {
            (Some(t), Some(def)) => {
                let t = t + dt;
                self.character.bow.held = Some(t);
                self.character.speed = def.draw_slow;
                let stage = bow::stage_of(def, t);
                if stage > self.character.bow.stage {
                    self.character.bow.stage = stage;
                    // A glint at the string, a click's worth of feedback for each stage reached.
                    let (eye, dir) = self.aim();
                    let at = [
                        eye[0] + dir[0] * 0.7,
                        eye[1] + dir[1] * 0.7 - 0.15,
                        eye[2] + dir[2] * 0.7,
                    ];
                    orvale_core::creatures::fx::nock_glint(&mut self.character.particles, at);
                    self.own_sound(if stage >= 3 {
                        orvale_core::sound::Creature::BowFull
                    } else {
                        orvale_core::sound::Creature::BowDraw
                    });
                }
            }
            _ => {
                if self.character.speed < 1.0 {
                    self.character.speed = 1.0;
                }
            }
        }
        // Stuck arrows of the player's own that survived are picked up by walking over them.
        if self.mode.mode().stocks_blocks() && !self.vitals.dead {
            let got = self.creatures.collect_arrow_kinds(self.player.body.feet);
            if !got.is_empty() {
                self.own_sound(orvale_core::sound::Creature::ArrowPickup);
                // Each kind goes back into the bag as the kind it was loosed as.
                for (kind, def) in bow::ARROWS.iter().enumerate() {
                    let n = got.iter().filter(|&&k| usize::from(k) == kind).count() as u32;
                    if n == 0 {
                        continue;
                    }
                    let key = def.key;
                    if self.profile.inventory.add_material(key, n).is_err() {
                        let now = crate::app::clock_at(self.started, self.sim_clock);
                        let at = glam::Vec3::from(self.player.body.feet);
                        self.hud.spawn(
                            Stack::Material { key, count: n },
                            super::frame::floor_of(&self.collision, at),
                            now,
                        );
                    }
                }
            }
        }
    }
}

/// The ambient life setting from the environment: 1 by default, `off` for 0, or a share from 0 to 1.
pub(super) fn ambient_density_from_env() -> f32 {
    match std::env::var("TERRANE_AMBIENT") {
        Ok(v) if v == "off" => 0.0,
        Ok(v) => v.parse::<f32>().map(|d| d.clamp(0.0, 1.0)).unwrap_or(1.0),
        Err(_) => 1.0,
    }
}

impl App {
    /// The ripe tell: the world looks about four times a second for ripe crops in front of the player
    /// (`Cmd::Ripe`), and each one found lets one pale gold sparkle rise (`orvale_core::crop_fx::ripe_glint`).
    /// A field reads as ready at a glance. `TERRANE_CROP_FX=off` turns it off.
    pub(super) fn ripe_tell(&mut self, dt: f32) {
        // A capture looks three times as often, so one still frame shows the tell at its busiest (play uses 0.25 s).
        let look_every: f32 = if self.capture.is_some() { 0.08 } else { 0.25 };
        if !self.crop_fx_on || self.title_showing() || self.vitals.dead {
            self.ripe_spots.clear();
            return;
        }
        self.ripe_in -= dt;
        if self.ripe_in <= 0.0 {
            self.ripe_in = look_every;
            let _ = self
                .to_world
                .send(Cmd::Ripe(self.player.pos.to_array(), self.player.yaw));
        }
        for at in std::mem::take(&mut self.ripe_spots) {
            self.ripe_spin = self.ripe_spin.wrapping_add(1);
            orvale_core::crop_fx::ripe_glint(&mut self.character.particles, at, self.ripe_spin);
        }
    }

    /// Leaves dropping off the canopy near the eye (`orvale_core::leaf_fall`). The world looks four times a second
    /// (`Cmd::Fall`); each drop it finds becomes a small flake that drifts on the one wind field and fades out. Runs in
    /// captures too, so a preset can show it. `TERRANE_LEAF_FALL=off` turns it off.
    pub(super) fn leaf_fall(&mut self, dt: f32) {
        const LOOK_EVERY: f32 = 0.25;
        if !self.leaf_fall_on || self.title_showing() || self.vitals.dead {
            self.leaf_drops.clear();
            self.leaf_pool.clear();
            return;
        }
        self.fall_in -= dt;
        if self.fall_in <= 0.0 {
            self.fall_in = LOOK_EVERY;
            let _ = self
                .to_world
                .send(Cmd::Fall(self.player.pos.to_array(), self.player.yaw));
        }
        // The same drift the ambient life uses: the real wind's direction, and its strength.
        let w = self.wind.pack(&[]).wind;
        let speed = 0.1 + 1.0 * w[2];
        let wind = [w[0] * speed, w[1] * speed];
        for d in std::mem::take(&mut self.leaf_drops) {
            if self.leaf_flakes.len() >= orvale_core::leaf_fall::MAX_FLAKES {
                break;
            }
            self.leaf_spin = self.leaf_spin.wrapping_add(1);
            self.leaf_flakes
                .push(orvale_core::leaf_fall::Flake::from_drop(&d, self.leaf_spin));
        }
        // A capture-only look at the silhouettes: flakes set in front of the camera, re-spawned every 0.3 s for the
        // whole capture hold, so a shot always finds some in view.
        self.leaf_demo_in -= dt;
        if self.capture.is_some()
            && self.leaf_demo_in <= 0.0
            && self.leaf_flakes.len() < 40
            && std::env::var("TERRANE_LEAF_FALL_DEMO").is_ok()
        {
            self.leaf_demo_in = 0.3;
            self.leaf_demo_round = self.leaf_demo_round.wrapping_add(1);
            let eye = self.player.pos;
            let fwd = [self.player.yaw.cos(), 0.0, self.player.yaw.sin()];
            let right = [-fwd[2], 0.0, fwd[0]];
            let kinds = [
                orvale_core::leaf_fall::Species::Cherry,
                orvale_core::leaf_fall::Species::Maple,
                orvale_core::leaf_fall::Species::Leaf,
            ];
            for (i, species) in (0..6).zip(kinds.iter().cycle()) {
                let s = i as f32;
                let at = [0, 1, 2]
                    .map(|k| eye[k] + fwd[k] * (1.6 + 0.2 * s) + right[k] * (s - 2.5) * 0.45);
                let d = orvale_core::leaf_fall::Drop {
                    pos: [at[0], at[1] - 0.6 + 0.3 * s, at[2]],
                    rgb: [226, 110, 150],
                    species: *species,
                    ground: None,
                };
                self.leaf_flakes
                    .push(orvale_core::leaf_fall::Flake::from_drop(
                        &d,
                        self.leaf_demo_round.wrapping_mul(8).wrapping_add(i as u32),
                    ));
            }
        }
        for f in &mut self.leaf_flakes {
            f.step(dt, wind);
        }
        self.leaf_flakes.retain(|f| !f.done());
        // Every flake is posed again each frame (its tumble changes), so the pool holds exactly this frame's cubes.
        self.leaf_pool.clear();
        let mut cubes = Vec::new();
        for f in &self.leaf_flakes {
            f.pixels(&mut cubes);
        }
        self.leaf_pool.extend(cubes);
        // `TERRANE_LEAF_FALL_LOG=1` prints the live flake count with each look, so a run can check that flakes exist.
        if self.fall_in == LOOK_EVERY && std::env::var("TERRANE_LEAF_FALL_LOG").is_ok() {
            eprintln!(
                "leaf fall: flakes {} cubes {}",
                self.leaf_flakes.len(),
                self.leaf_pool.len()
            );
        }
    }
}

// ---- Ambient life: fireflies, leaves, motes, butterflies and birds (`orvale_core::ambient_life`) ----

impl App {
    /// One frame of ambient life. Nothing on the title screen or while dead.
    pub(super) fn ambient_life(&mut self, dt: f32) {
        if self.title_showing() || self.vitals.dead {
            self.ambient.clear();
            return;
        }
        let b = &self.player.body;
        let scene = orvale_core::ambient_life::Scene {
            dt,
            eye: self.player.pos.to_array(),
            yaw: self.player.yaw,
            speed: (b.vel[0] * b.vel[0] + b.vel[2] * b.vel[2]).sqrt(),
            sprinting: b.sprinting,
            hour: self.sky.time.hour() as f32,
            season: self.sky.time.season(&self.sky.cal),
            open: self.surround.open,
            leaves: self.surround.leaves,
            submerged: b.submerged,
            // The real wind (`wind.rs`): its direction and strength set the drift, so motes and leaves go with the grass.
            wind: {
                let w = self.wind.pack(&[]).wind;
                let speed = 0.1 + 1.0 * w[2];
                [w[0] * speed, w[1] * speed]
            },
            rain: false,
        };
        let terrain = &self.terrain;
        // A capture run never looks around the eye (the sound's scan is off), so the trees' share stands in for the foliage.
        let mut scene = scene;
        if self.capture.is_some() {
            let mut best = 0.0f32;
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::FRAC_PI_4;
                let c = terrain.column(
                    (scene.eye[0] + a.cos() * 9.0) as i32,
                    (scene.eye[2] + a.sin() * 9.0) as i32,
                    0,
                );
                best = best.max(c.tree_density);
            }
            scene.leaves = (best * 2.5).min(1.0);
        }
        let mut ground = |x: i32, z: i32| {
            let c = terrain.column(x, z, 0);
            orvale_core::ambient_life::Ground {
                top: c.height as f32 + 1.0,
                biome: c.biome,
                trees: c.tree_density,
                grass: c.grass,
                wet: c.height < c.water,
            }
        };
        let cold = self.ambient.jumped(scene.eye);
        if cold && self.capture.is_some() {
            self.ambient.prewarm(&scene, 14.0, &mut ground);
        } else {
            self.ambient.update(&scene, &mut ground);
        }
        // A bird that took off in fright may have shed a feather where it sat (a capture lets none fall).
        let shed = self.ambient.take_shed();
        if self.capture.is_none() && self.mode.mode().can_interact() {
            for at in shed {
                self.drop_item([at[0], at[1] + 0.2, at[2]], "orvale:feather", 1);
            }
        }
        if std::env::var("TERRANE_AMBIENT_LOG").is_ok() {
            use orvale_core::ambient_life::Kind;
            let l = &self.ambient;
            eprintln!(
                "ambient: fireflies {} leaves {} motes {} butterflies {} birds {} cubes {} (leaves in scene {:.2}, hour {:.1})",
                l.count(Kind::Firefly),
                l.count(Kind::Leaf),
                l.count(Kind::Mote),
                l.count(Kind::Butterfly),
                l.count(Kind::Bird),
                l.pool().len(),
                scene.leaves,
                scene.hour
            );
        }
    }
}

// ---- The player's fishing ------------------------------------------------------------------------------------------
// Right-click with a fishing rod casts the line (`orvale_core::fishing::Line`): the bobber flies in an arc, lands on
// water, floats, nibbles and bites. Right-click again reels it in; reeling during a bite lands a fish of the water's
// biome. All rules live in `orvale_core::fishing`; this section moves the line each frame, plays its sounds and
// effects, hands out the catch with its Fishing XP, and draws the bobber and the sagging line (as figures of the
// creature crowd, like arrows).
use orvale_core::fishing::{self, Event as FishEvent, Line, Phase, Probe};

/// The cast line, if any, and what the app remembers about it.
#[derive(Default)]
pub(crate) struct Fishing {
    pub(crate) line: Option<Line>,
    /// Casts so far this run: the seed of each, so a capture repeats.
    casts: u64,
    /// Seconds since the last notice, so a held click does not stack them.
    nag: f32,
    /// Seconds to the next bubble ring while the bobber floats.
    ring: f32,
    /// The biome of the water the last bite was in.
    biome: Option<terrane_core::terrain::Biome>,
    /// A capture can pin a line here (it is drawn and stepped like a cast one).
    pub(crate) pinned: bool,
}

/// What the line asks of the world: water and solid blocks.
struct World<'a>(&'a crate::player::Collision);

impl Probe for World<'_> {
    fn water_top(&self, p: [f32; 3]) -> Option<f32> {
        self.0.water_top_at(p)
    }
    fn solid(&self, p: [f32; 3]) -> bool {
        self.0.solid_at(
            p[0].floor() as i32,
            p[1].floor() as i32,
            p[2].floor() as i32,
        )
    }
}

impl App {
    /// Whether the selected hotbar stack is a fishing rod.
    pub(super) fn rod_held(&self) -> bool {
        matches!(
            self.profile
                .hotbar
                .selected_stack(&self.profile.inventory),
            Some(Stack::Material { key, .. }) if *key == fishing::ROD
        )
    }

    /// Where the line leaves the rod: to the right of the aim and a little ahead, from the player's own eye (so it
    /// is the same in the third-person views).
    fn rod_tip(&self) -> [f32; 3] {
        let (eye, dir) = self.aim();
        let (fwd, right, up) = fishing_axes(dir);
        let at = |k: usize| eye[k] + fwd[k] * 0.9 + right[k] * 0.23 + up[k] * -0.06;
        [at(0), at(1), at(2)]
    }

    /// Right-click with a rod: cast the line, or reel it in. Returns true when the click was the rod's.
    pub(super) fn fishing_press(&mut self) -> bool {
        if !self.rod_held() || !self.mode.mode().can_interact() {
            return false;
        }
        self.character.hand.strike();
        self.player.act_strike = true;
        if let Some(line) = self.character.fishing.line.as_mut() {
            line.reel();
            self.play_event(orvale_core::sound::Event::Act(
                orvale_core::sound::Act::Reel,
            ));
            return true;
        }
        let (eye, dir) = self.aim();
        let (fwd, right, _) = fishing_axes(dir);
        let t = orvale_core::stats::totals(&self.profile);
        let speed = 1.0 + t.get(orvale_core::stats::Stat::FishingSpeed).max(0.0) / 100.0;
        self.character.fishing.casts += 1;
        let seed = self.character.fishing.casts ^ (self.player.body.feet[0].to_bits() as u64) << 20;
        let from = [
            eye[0] + right[0] * 0.3,
            eye[1] + right[1] * 0.3,
            eye[2] + right[2] * 0.3,
        ];
        let _ = fwd;
        let mut line = Line::cast(from, dir, seed, speed);
        use orvale_core::perks::{self, Perk};
        if perks::has(&self.profile, Perk::KeenEye) {
            line.window *= perks::KEEN_WINDOW;
        }
        let crouched = self.input.action_held(Action::Down)
            || self.input.held(winit::keyboard::KeyCode::ControlLeft);
        if crouched && perks::has(&self.profile, Perk::LiveBait) {
            let inventory = &mut self.profile.inventory;
            line.baited = fishing::bait_keys().any(|k| inventory.take_material(k, 1).is_ok());
        }
        self.character.fishing.line = Some(line);
        self.character.fishing.ring = 0.0;
        self.play_event(orvale_core::sound::Event::Act(
            orvale_core::sound::Act::Cast,
        ));
        true
    }

    /// One frame of the line: it flies, floats and bites; its events become sounds, droplets and rings; a line that
    /// came back with a fish lands it. The line is dropped when the rod is put away or a menu opens.
    pub(super) fn fishing_frame(&mut self, dt: f32) {
        self.character.fishing.nag = (self.character.fishing.nag - dt).max(0.0);
        if self.character.fishing.line.is_none() {
            return;
        }
        let busy = self.game.menu_open()
            || self.chat.open
            || self.hud.pack_open
            || !self.input.grabbed
            || !self.mode.mode().can_interact();
        let pinned = self.character.fishing.pinned;
        if !pinned && (!self.rod_held() || busy || self.vitals.dead) {
            if busy && self.rod_held() && !self.vitals.dead {
                return; // a menu is open: the line waits
            }
            self.character.fishing.line = None;
            return;
        }
        let anchor = self.rod_tip();
        let Some(mut line) = self.character.fishing.line.take() else {
            return;
        };
        let flew_from = (line.phase == Phase::Flying).then_some(line.pos);
        let events = line.step(dt, &World(&self.collision), anchor);
        let t = self.character.time;
        for e in events {
            match e {
                FishEvent::Splash(at, force) => {
                    orvale_core::fishing_fx::splash(&mut self.character.particles, at, force);
                    orvale_core::fishing_fx::ring(&mut self.character.particles, at, force);
                    self.splashes.push((at, force));
                    let col = self
                        .terrain
                        .column(at[0].floor() as i32, at[2].floor() as i32, 0);
                    self.character.fishing.biome = Some(col.biome);
                }
                FishEvent::Nibble(at) => {
                    orvale_core::fishing_fx::ring(&mut self.character.particles, at, 0.2);
                    orvale_core::fishing_fx::bubbles(&mut self.character.particles, at);
                    self.splashes.push((at, 0.1));
                    self.spot_sounds.push((
                        orvale_core::sound::Sound::Act(orvale_core::sound::Act::Nibble),
                        at,
                    ));
                }
                FishEvent::Bite(at) => {
                    orvale_core::fishing_fx::splash(&mut self.character.particles, at, 0.8);
                    orvale_core::fishing_fx::ring(&mut self.character.particles, at, 1.0);
                    orvale_core::fishing_fx::bubbles(&mut self.character.particles, at);
                    if orvale_core::perks::has(&self.profile, orvale_core::perks::Perk::KeenEye) {
                        self.character.fishing.nag = 0.0;
                        self.fishing_notice("Bite!");
                    }
                    self.splashes.push((at, 0.7));
                    // Heard at full level: it is the moment to click.
                    self.play_event(orvale_core::sound::Event::Act(
                        orvale_core::sound::Act::Strike,
                    ));
                    self.character.hand.strike();
                }
                FishEvent::Escaped(at) => {
                    orvale_core::fishing_fx::ring(&mut self.character.particles, at, 0.5);
                    self.splashes.push((at, 0.3));
                    self.fishing_notice("It got away");
                }
                FishEvent::Dry(_) => self.fishing_notice("Cast it onto water"),
                FishEvent::Slack => self.fishing_notice("The line went slack"),
            }
        }
        // A floating bobber sends a slow ring now and then.
        let fs = &mut self.character.fishing;
        if line.on_water() && line.phase != Phase::Bite {
            fs.ring -= dt;
            if fs.ring <= 0.0 {
                fs.ring = 2.4;
                orvale_core::fishing_fx::ring(&mut self.character.particles, line.pos, 0.0);
            }
        }
        let _ = t;
        // Grapple Line: the flying bobber takes hold of a creature or a drop and comes straight back. The whole of this
        // frame's flight is swept, so a slow frame cannot carry it past something, or land it first.
        if let Some(from) = flew_from.filter(|_| {
            !self.character.fishing.pinned
                && orvale_core::perks::has(&self.profile, orvale_core::perks::Perk::GrappleLine)
        }) {
            use orvale_core::perks::GRAPPLE_REACH;
            let feet = self.player.body.feet;
            let now = crate::app::clock_at(self.started, self.sim_clock);
            let (from, to) = (Vec3::from(from), Vec3::from(line.pos));
            let steps = (from.distance(to) / (GRAPPLE_REACH * 0.5)).ceil().max(1.0) as u32;
            let caught = (1..=steps).any(|i| {
                let at = from.lerp(to, i as f32 / steps as f32);
                self.creatures.grapple(at.to_array(), GRAPPLE_REACH, feet)
                    || self
                        .hud
                        .yank_drops(at, GRAPPLE_REACH, Vec3::from(feet), now)
                        > 0
            });
            if caught {
                line.reel();
            }
        }
        if let Phase::Done { catch } = line.phase {
            if catch {
                self.land_fish(&mut line);
                if orvale_core::perks::has(&self.profile, orvale_core::perks::Perk::QuickRecast) {
                    self.character.fishing.line = Some(line.recast());
                    return;
                }
            }
            if !self.character.fishing.pinned {
                return; // the line is dropped (it was taken out of the slot above)
            }
        }
        self.character.fishing.line = Some(line);
    }

    /// A capture's still scene of the line (presets `fish_float`, `fish_nibble`, `fish_bite`): a held line on the first
    /// water ahead of the camera, built again every frame until the water's chunks have arrived.
    pub(super) fn stage_fishing(&mut self, name: &str) {
        let eye = self.player.pos;
        let (fwd, _, _) = fishing_axes([self.player.yaw.cos(), 0.0, self.player.yaw.sin()]);
        let phase = match name.split('+').next().unwrap_or(name) {
            "fish_bite" => Phase::Bite,
            "fish_nibble" => Phase::Nibble,
            _ => Phase::Floating,
        };
        if self
            .character
            .fishing
            .line
            .as_ref()
            .is_some_and(|l| l.phase == phase)
        {
            return;
        }
        self.character.fishing.line = None;
        for k in 0..60 {
            let d = 4.0 + 0.5 * k as f32;
            let (x, z) = (eye.x + fwd[0] * d, eye.z + fwd[2] * d);
            for j in 0..24 {
                let y = eye.y - 0.25 * j as f32;
                if let Some(top) = self.collision.water_top_at([x, y, z]) {
                    self.character.fishing.pinned = true;
                    self.character.fishing.line = Some(Line::pinned([x, top, z], top, phase));
                    return;
                }
            }
        }
    }

    /// A notice, at most one every two seconds.
    fn fishing_notice(&mut self, text: &str) {
        if self.character.fishing.nag > 0.0 || self.capture.is_some() {
            return;
        }
        self.character.fishing.nag = 2.0;
        self.notify(orvale_core::notice::Kind::Fishing, text, None);
    }

    /// The fish came in: pick it from the water's biome, drop it at the angler's feet, count it for its Collection,
    /// and give Fishing XP and a few XP orbs.
    fn land_fish(&mut self, line: &mut Line) {
        let biome = self
            .character
            .fishing
            .biome
            .unwrap_or(terrane_core::terrain::Biome::Meadow);
        let luck = orvale_core::stats::totals(&self.profile)
            .get(orvale_core::stats::Stat::TreasureChance)
            .max(0.0);
        let (a, b) = (line.roll(), line.roll());
        let roll = if line.baited {
            fishing::catch_baited
        } else {
            fishing::catch
        };
        let key = roll(biome, a, b, luck);
        let feet = Vec3::from_array(self.player.body.feet);
        let (_, dir) = self.aim();
        let at = [feet.x + dir[0] * 0.8, feet.y + 0.5, feet.z + dir[2] * 0.8];
        self.drop_item(at, key, 1);
        if orvale_core::perks::has(&self.profile, orvale_core::perks::Perk::SunkenTreasure) {
            let (c, d) = (line.roll(), line.roll());
            if let Some((extra, n)) = fishing::treasure(c, d) {
                self.drop_item(at, extra, n);
            }
        }
        self.splashes.push((at, 0.4));
        let xp = fishing::catch_xp(key);
        if fishing::fish_of(key).is_some() {
            self.profile
                .hearth
                .record(orvale_core::gameplay::hearth::Find::Catch, key);
        }
        let now = crate::app::clock_at(self.started, self.sim_clock);
        self.drop_xp(
            Vec3::from(at) + Vec3::Y * 0.6,
            feet.y,
            orvale_core::gameplay::xp::amount(orvale_core::gameplay::xp::Source::Fish),
            now,
        );
        self.award_skill_xp(orvale_core::buttons::Skill::Fishing, xp);
    }

    /// The bobber and the line as crowd figures: the bobber on the water (pulled under by a bite), the line as short
    /// segments along its sag. Empty with no line.
    pub(super) fn fishing_figures(
        &self,
        bobber_model: usize,
        line_model: usize,
    ) -> Vec<crate::crowd::Figure> {
        use orvale_core::creatures::humanoid::{arrow_pose, LINE_SEG};
        let Some(line) = self.character.fishing.line.as_ref() else {
            return Vec::new();
        };
        let tip = self.rod_tip();
        let bob = line.draw_pos();
        let len =
            ((bob[0] - tip[0]).powi(2) + (bob[1] - tip[1]).powi(2) + (bob[2] - tip[2]).powi(2))
                .sqrt();
        let n = ((len / LINE_SEG).ceil() as usize).clamp(2, 56);
        let pts = fishing::line_points(tip, bob, n, fishing::slack_for(len, line.phase));
        let mut out = Vec::with_capacity(n + 1);
        for w in pts.windows(2) {
            let d = [w[1][0] - w[0][0], w[1][1] - w[0][1], w[1][2] - w[0][2]];
            let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            if l < 1e-4 {
                continue;
            }
            let mid = [
                (w[0][0] + w[1][0]) / 2.0,
                (w[0][1] + w[1][1]) / 2.0,
                (w[0][2] + w[1][2]) / 2.0,
            ];
            out.push(crate::crowd::Figure {
                model: line_model,
                pose: terrane_core::anim::Pose {
                    // A little longer than its share so neighbours overlap at the bends.
                    size: l / LINE_SEG * 1.08,
                    ..arrow_pose([d[0] / l, d[1] / l, d[2] / l])
                },
                feet: Vec3::from(mid),
                flash: 0.0,
                radius: 0.0,
                shine: None,
            });
        }
        out.push(crate::crowd::Figure {
            model: bobber_model,
            pose: terrane_core::anim::Pose::default(),
            feet: Vec3::from(bob),
            flash: 0.0,
            radius: 0.0,
            shine: None,
        });
        out
    }
}

/// The aim's forward, right and up as unit vectors.
fn fishing_axes(dir: [f32; 3]) -> ([f32; 3], [f32; 3], [f32; 3]) {
    let flat = (dir[0] * dir[0] + dir[2] * dir[2]).sqrt().max(1e-4);
    let right = [-dir[2] / flat, 0.0, dir[0] / flat];
    // up = right x forward, so it points toward the sky for a level aim.
    let up = [
        right[1] * dir[2] - right[2] * dir[1],
        right[2] * dir[0] - right[0] * dir[2],
        right[0] * dir[1] - right[1] * dir[0],
    ];
    (dir, right, up)
}

/// The wheel's slot radius in points. The same number picks and draws, so the pointer lands where the plates are.
pub(super) const WHEEL_RADIUS: f32 = 190.0;

impl App {
    /// The Hemwheel and the Thinway each frame: the hold-to-open wheel, the conjuring, the sounds on its beats, the
    /// walk-through (a wash in the Hold's colour and a toast, since the Holds are not built yet), and the cooldown.
    /// The engine parts are `terrane_core::radial` and `terrane_core::gateway`; the slots are `orvale_core::thinway`.
    pub(super) fn gateway_frame(&mut self, dt: f32) {
        use super::gateway;
        use orvale_core::sound::Event;
        use orvale_core::thinway::HOLDS;
        use terrane_core::gateway::Cue;
        use terrane_core::radial::Event as Wheel;
        if !gateway::enabled() {
            return;
        }
        let dt = gateway::step_override().unwrap_or(dt);
        self.return_portal_step(dt);
        let g = &mut self.gateway;
        if !g.planned && !self.game.menu_open() {
            // A world's plan takes about a quarter of a second to build. Built at the first conjure it froze that frame.
            g.planned = true;
            let built = HOLDS.iter().filter_map(orvale_core::thinway::dimension);
            crate::worker::prefetch_plans(built.map(|d| d.seed).collect());
        }
        g.cooldown = (g.cooldown - dt).max(0.0);
        let blocked = self.game.menu_open()
            || self.hud.pack_open
            || self.chat.open
            || self.sleep.is_some()
            || !self.mode.mode().can_interact();
        if blocked && g.wheel.open {
            g.wheel.cancel();
        }
        let key = !blocked && self.input.map.held(Action::Gateway, &self.input.keys);
        if blocked || key {
            // A real key press takes over from a click on the HUD button; letting go of it then picks.
            g.latched = false;
        }
        let down = key || g.latched;
        let event = g.wheel.step(dt, down, HOLDS.len(), WHEEL_RADIUS);
        let target = if g.wheel.open { 1.0 } else { 0.0 };
        g.shown += (target - g.shown) * (1.0 - (-16.0 * dt).exp());
        let mut sounds: Vec<Event> = Vec::new();
        let mut chosen = None;
        let mut looked_at = None;
        match event {
            Some(Wheel::Opened) => sounds.push(Event::WheelOpen),
            Some(Wheel::Hover(Some(i))) => {
                sounds.push(Event::ButtonHover);
                looked_at = Some(i);
            }
            Some(Wheel::Chosen(Some(i))) => chosen = Some(i),
            _ => {}
        }
        // The conjured gateway: its beats are heard.
        if let Some((gate, _)) = g.live.as_mut() {
            gate.step(dt, &mut g.sparks, |c| match c {
                Cue::Begin => sounds.push(Event::ThinwayHum),
                Cue::Join => sounds.push(Event::ThinwayRise),
                Cue::Snap => sounds.push(Event::ThinwaySnap),
                Cue::Closing => sounds.push(Event::ThinwayClose),
                Cue::Gone => {}
            });
            if gate.gone() {
                g.live = None;
            }
        }
        if let Some(gate) = g.fixed.as_mut() {
            gate.step(dt, &mut g.sparks, |_| {});
        }
        if let Some(gate) = g.exit.as_mut() {
            gate.step(dt, &mut g.sparks, |_| {});
            if gate.gone() {
                g.exit = None;
            }
        }
        g.sparks.step(dt);
        // Whether the player stepped through one of them, by the body's whole move since the last frame.
        let feet = self.player.body.feet;
        let middle = [feet[0], feet[1] + 0.9, feet[2]];
        let was = g.was.replace(middle);
        let entered = was.and_then(|was| {
            let conjured = g.live.iter().map(|(gate, slot)| (gate, *slot));
            // The way home stands in Home's slot, the first.
            let fixed = g.fixed.iter().map(|gate| (gate, 0));
            conjured
                .chain(fixed)
                .find_map(|(gate, slot)| Some((gate.crossed(was, middle)?, slot, gate.clone())))
        });
        // A capture pose can stand inside a gateway (the Garden's spawn is its return portal). Stepping through would
        // swap worlds, and the shot would wait for ever on the world it left.
        if let Some((crossing, slot, gate)) = entered.filter(|_| self.capture.is_none()) {
            sounds.push(Event::ThinwayEnter);
            self.gateway.veil = Some(gateway::Veil {
                tint: gate.colours(),
                phase: gate.phase(),
                age: 0.0,
                lifting: None,
            });
            if !self.gateway_enter(crossing, &gate) {
                // It leads nowhere built yet: out of the other side, with a word about why.
                if let Some((gate, _)) = self.gateway.live.as_mut() {
                    gate.close();
                }
                let hold = &HOLDS[slot];
                let text = orvale_core::thinway::arrival_toast(hold);
                let now = self.wave_clock();
                let kind = orvale_core::notice::Kind::Thinway;
                self.notify_styled(
                    kind,
                    kind.glyph(),
                    orvale_core::notice::nearest(hold.rim),
                    &text,
                    None,
                    now,
                );
            }
        }
        if let Some(mut veil) = self.gateway.veil {
            let ready = self.veil_done(veil.age);
            let held = veil.lifting.is_none();
            let on = veil.step(dt, ready);
            if held && ready {
                super::travel::dim_log(&format!(
                    "dim: veil lifts {:.0} ms after the walk-in",
                    veil.age * 1e3
                ));
            }
            self.gateway.veil = on.then_some(veil);
        }
        // A world is loaded ahead from the moment its slot is pointed at, and let go once nothing leads there. (Inside
        // a dimension the way home decides: `return_portal_step`.)
        if self.travel_dimension().is_none() {
            let shut = !self.gateway.wheel.open && self.gateway.live.is_none();
            if let Some(i) = looked_at {
                let free = !self.mode.mode().stocks_blocks() || self.gateway.cooldown <= 0.0;
                let locked = HOLDS[i].key == "ondras_garden" && self.garden_locked();
                if free && !locked && orvale_core::thinway::open_in(&HOLDS[i], false) {
                    self.travel_preload(i);
                }
            } else if shut && chosen.is_none() && self.travel.trip.is_some() {
                self.travel_cancel();
            }
        }
        for s in sounds {
            self.play_event(s);
        }
        if let Some(i) = chosen {
            self.gateway_conjure(i);
        }
    }

    /// A slot was chosen on the Hemwheel: conjure its Thinway 2.5 blocks ahead, or fizzle if it is shut or the
    /// wheel is cooling down (creative never waits).
    pub(super) fn gateway_conjure(&mut self, i: usize) {
        use orvale_core::thinway::{COOLDOWN, HOLDS};
        use terrane_core::gateway::{Gateway, Tint, RADIUS};
        let hold = &HOLDS[i];
        let free = !self.mode.mode().stocks_blocks();
        // Inside a dimension only Home opens (gray, to the world spawn); elsewhere the open Holds.
        let in_dim = self.travel_dimension().is_some();
        if !in_dim && hold.key == "ondras_garden" && self.garden_locked() {
            self.play_event(orvale_core::sound::Event::Fizzle);
            self.notify(
                orvale_core::notice::Kind::CantDo,
                &format!(
                    "The Garden opens at Farming {}.",
                    orvale_core::hub::first_hour::GARDEN_LEVEL
                ),
                None,
            );
            return;
        }
        if !orvale_core::thinway::open_in(hold, in_dim) || (!free && self.gateway.cooldown > 0.0) {
            self.play_event(orvale_core::sound::Event::Fizzle);
            return;
        }
        let f = self.player.forward();
        let flat = Vec3::new(f.x, 0.0, f.z).normalize_or(Vec3::X);
        let feet = Vec3::from_array(self.player.body.feet);
        let centre = feet + flat * 2.5 + Vec3::Y * (RADIUS + 0.1);
        let place = Place::facing(centre.to_array(), flat.to_array());
        self.gateway.live = Some((
            Gateway::new(
                place,
                if in_dim {
                    Tint {
                        rim: orvale_core::thinway::HOME_RIM,
                        heart: orvale_core::thinway::HOME_HEART,
                    }
                } else {
                    Tint {
                        rim: hold.rim,
                        heart: hold.heart,
                    }
                },
            ),
            i,
        ));
        if !free {
            self.gateway.cooldown = COOLDOWN;
        }
        // A Thinway to a built Hold (or home, from inside one) starts that world now, so it is there at the walk-in.
        if in_dim {
            if !self.travel_staged(None) {
                self.travel_preload_home();
            }
        } else if !self.travel_preload(i) {
            self.travel_cancel();
        }
    }

    /// The Thinway of HOLDS[i] is being conjured: start the world it leads to (`travel.rs`). Inside a dimension
    /// every Thinway leads home, to the spot the player left from. False when it leads nowhere built.
    fn travel_preload(&mut self, i: usize) -> bool {
        let hold = &orvale_core::thinway::HOLDS[i];
        let Some(spec) = orvale_core::thinway::dimension(hold) else {
            return false;
        };
        if self.travel_staged(Some(spec.id)) {
            return true;
        }
        let plan = crate::worker::plan_for(spec.seed);
        let (eye, yaw, pitch) =
            orvale_core::thinway::dimension_spawn(spec.id).unwrap_or_else(|| {
                orvale_core::village::spawn_view(
                    orvale_core::village::plaza_centre(&plan),
                    plan.landmarks[0].ground,
                )
            });
        self.travel_start(Some(spec), plan, eye, yaw, pitch);
        true
    }

    /// In a dimension: a spot in front of its return portal, facing it (scripts walk home from here).
    pub(super) fn return_approach(&self) -> Option<([f32; 3], f32)> {
        self.travel_dimension()
            .and_then(orvale_core::thinway::return_approach)
    }

    /// Stages the main world at its spawn plaza, for the way home.
    fn travel_preload_home(&mut self) {
        let plan = crate::worker::plan_for(self.seed);
        let (eye, yaw, pitch) = orvale_core::village::spawn_view(
            orvale_core::village::plaza_centre(&plan),
            plan.landmarks[0].ground,
        );
        self.travel_start(None, plan, eye, yaw, pitch);
    }

    /// The body stepped through `gate`: go where it leads, the walk carried on. False when it leads nowhere built.
    fn gateway_enter(
        &mut self,
        crossing: terrane_core::gateway::Crossing,
        gate: &terrane_core::gateway::Gateway,
    ) -> bool {
        use orvale_core::thinway::{dimension_return, HOME_HEART, HOME_RIM};
        use terrane_core::gateway::{Gateway, Tint, EXIT, RADIUS};
        let inside = self.travel_dimension().is_some();
        if self.travel.trip.is_none() {
            if !inside {
                return false;
            }
            // Straight back in before the way home was loaded: the swirl covers the wait.
            self.travel_preload_home();
        }
        let [ax, _, az] = crossing.along;
        let vel = self.player.body.vel;
        let turn = self.player.yaw - az.atan2(ax);
        let carry = super::travel::Carry {
            side: crossing.side,
            turn: turn.sin().atan2(turn.cos()),
            pitch: self.player.pitch,
            vel: [vel[2] * ax - vel[0] * az, vel[1], vel[0] * ax + vel[2] * az],
        };
        if !self.travel_enter(carry) {
            return false;
        }
        let g = &mut self.gateway;
        (g.live, g.fixed, g.exit, g.was) = (None, None, None, None);
        g.sparks.clear();
        // Behind the arrival stands the far end of the gateway, still in the colours that were walked into.
        let home = Tint {
            rim: HOME_RIM,
            heart: HOME_HEART,
        };
        match self.travel_dimension().and_then(dimension_return) {
            Some((at, facing)) => {
                let centre = [at[0], at[1] + RADIUS + 0.1, at[2]];
                self.gateway.fixed =
                    Some(Gateway::standing(Place::facing(centre, facing), home).follow(gate));
            }
            None => {
                let yaw = self.player.yaw - carry.turn;
                let ahead = [yaw.cos(), 0.0, yaw.sin()];
                let feet = self.player.body.feet;
                let side = carry.side.clamp(-0.9, 0.9);
                let centre = [
                    feet[0] - ahead[0] * EXIT + ahead[2] * side,
                    feet[1] + RADIUS + 0.1,
                    feet[2] - ahead[2] * EXIT - ahead[0] * side,
                ];
                self.gateway.exit =
                    Some(Gateway::exit(Place::facing(centre, ahead), home).follow(gate));
            }
        }
        true
    }

    /// The way home inside a dimension (Nate, 18 and 21 Dec): a permanent portal that is always open. It idles calm and
    /// wakes as the player comes near, turns to them until they are about to step in, and sends them to the world
    /// spawn. The main world is loaded behind it within `RETURN_NEAR` and let go past `RETURN_FAR`.
    fn return_portal_step(&mut self, dt: f32) {
        use orvale_core::thinway::{dimension_return, RETURN_FAR, RETURN_NEAR};
        use terrane_core::gateway::{Gateway, Tint, RADIUS};
        /// It is fully awake this close and calm past the second distance; it turns to the player between the two of
        /// `TURNS`, at `TURN_RATE` radians a second at most.
        const WAKE: [f32; 2] = [5.0, 20.0];
        const TURNS: [f32; 2] = [3.5, 60.0];
        const TURN_RATE: f32 = 1.5;
        /// Seconds after an arrival before the way back is loaded: the place just reached comes first.
        const SETTLE: f32 = 3.0;
        let Some((at, facing)) = self.travel_dimension().and_then(dimension_return) else {
            self.gateway.fixed = None;
            return;
        };
        // Fell off the island (past its edge or through a hole): back to the arrival spot, unhurt.
        let id = self.travel_dimension().unwrap_or(0);
        if let (Some(void), Some((eye, yaw, pitch))) = (
            orvale_core::thinway::dimension_void_y(id),
            orvale_core::thinway::dimension_spawn(id),
        ) {
            // TERRANE_NO_VOID_RESCUE=1 (capture and scripted runs only, default off): fly under the island to look at it.
            let keep = std::env::var_os("TERRANE_NO_VOID_RESCUE").is_some();
            if !keep && self.player.body.feet[1] < void {
                self.player.set_eye(Vec3::from_array(eye));
                self.player.yaw = yaw;
                self.player.pitch = pitch;
                self.player.body.vel = [0.0; 3];
                self.fall = Default::default();
                self.sent_centre = [i32::MAX; 3];
                return;
            }
        }
        let feet = self.player.body.feet;
        let (dx, dz) = (at[0] - feet[0], at[2] - feet[2]);
        let d = dx.hypot(dz);
        let centre = [at[0], at[1] + RADIUS + 0.1, at[2]];
        let gate = self.gateway.fixed.get_or_insert_with(|| {
            Gateway::standing(
                Place::facing(centre, facing),
                Tint {
                    rim: orvale_core::thinway::HOME_RIM,
                    heart: orvale_core::thinway::HOME_HEART,
                },
            )
        });
        if d > TURNS[0] && d < TURNS[1] {
            // Both faces are alike, so it takes the shorter way round to whichever is nearer.
            let f = gate.place.forward;
            let (now, want) = (f[2].atan2(f[0]), dz.atan2(dx));
            let mut by = want - now;
            by -= (by / std::f32::consts::PI).round() * std::f32::consts::PI;
            let yaw = now + by.clamp(-TURN_RATE * dt, TURN_RATE * dt);
            gate.place = Place::facing(centre, [yaw.cos(), 0.0, yaw.sin()]);
        }
        let near = 1.0 - ((d - WAKE[0]) / (WAKE[1] - WAKE[0])).clamp(0.0, 1.0);
        let slept = gate.wake() < 0.5;
        gate.set_wake(near, dt);
        if slept && gate.wake() >= 0.5 {
            self.play_event(orvale_core::sound::Event::ThinwayHum);
        }
        let settled = self
            .travel
            .arrived
            .is_none_or(|t| t.elapsed().as_secs_f32() > SETTLE);
        let staged = self.travel.trip.is_some();
        if d < RETURN_NEAR && settled && !staged {
            self.travel_preload_home();
        } else if d > RETURN_FAR && staged && self.gateway.live.is_none() {
            self.travel_cancel();
        }
    }

    /// Hurt while the hands are still conjuring: the conjuring breaks off.
    pub(super) fn gateway_hurt(&mut self) {
        if let Some((g, _)) = self.gateway.live.as_mut() {
            if g.t < terrane_core::gateway::SNAP {
                g.close();
            }
        }
    }

    /// The Garden's Thinway is shut to a survival player below its Farming level. Creative is never locked, nor are
    /// scripted and capture runs, unless TERRANE_GARDEN_LOCK=1 asks for the lock itself.
    pub(super) fn garden_locked(&self) -> bool {
        let automated = self.capture.is_some() || std::env::var_os("TERRANE_INPUT").is_some();
        let forced = std::env::var("TERRANE_GARDEN_LOCK").as_deref() == Ok("1");
        self.mode.mode().stocks_blocks()
            && (forced || !automated)
            && !orvale_core::hub::first_hour::garden_open(&self.profile)
    }

    /// The Hemwheel's slots as the wheel draws them.
    pub(super) fn gateway_slots(
        in_dim: bool,
        locked: bool,
    ) -> Vec<crate::radial_wheel::Slot<'static>> {
        orvale_core::thinway::HOLDS
            .iter()
            .map(|h| crate::radial_wheel::Slot {
                name: h.name,
                note: if locked && !in_dim && h.key == "ondras_garden" {
                    "Needs Farming 5"
                } else {
                    orvale_core::thinway::note_in(h, in_dim)
                },
                rgb: if in_dim && h.key == "home" {
                    orvale_core::thinway::HOME_RIM
                } else {
                    h.rim
                },
                glyph: &orvale_core::glyphs::glyph(h.glyph)[..],
                open: orvale_core::thinway::open_in(h, in_dim)
                    && !(locked && !in_dim && h.key == "ondras_garden"),
            })
            .collect()
    }
}

// ---- Eating (16 Dec 2026) ----------------------------------------------------------------------------------------------
// Hold the right button on a food in the hand and it is shoved at the face four times, with crumbs; the last bite
// finishes the meal. A right-click on a food in the Pack eats it at once. The rules, the table of foods and the pose
// are `orvale_core::food`; the buffs reach the stats as `Source::Food`.
use orvale_core::food::{self, BITES, EAT_SECONDS};
use orvale_core::notice::Kind as NoticeKind;
use terrane_core::moves::Beat;

/// The meal being eaten.
#[derive(Default)]
pub(crate) struct Eating {
    /// Seconds into the meal, while the button is held on a food.
    t: Option<f32>,
    /// How much of the eating pose shows, 0 to 1, eased so a start or a cancel does not pop.
    blend: f32,
    /// The pose's own clock: it keeps running while the pose eases out.
    pose_t: f32,
    /// Bites whose crumbs have flown.
    bites: u32,
    /// Seconds before the "too many foods" notice may show again.
    nag: f32,
}

impl Eating {
    /// The beat to show: the eating pose while there is one, else `rest` (the arm's own keyed move).
    pub(crate) fn pose(&self, rest: Beat) -> Beat {
        if self.blend > 0.001 {
            food::eat_beat(self.pose_t, self.blend)
        } else {
            rest
        }
    }

    /// True while a meal is under way.
    pub(crate) fn busy(&self) -> bool {
        self.t.is_some()
    }
}

impl App {
    /// The food key in the selected hotbar slot, if it holds one.
    fn held_food(&self) -> Option<&'static str> {
        match self
            .profile
            .hotbar
            .selected_stack(&self.profile.inventory)?
        {
            Stack::Material { key, .. } if food::of(key).is_some() => Some(*key),
            _ => None,
        }
    }

    /// Right-click with a food in the hand: start eating it. True when the click was the food's (a meal starts, is
    /// refused, or is already under way).
    pub(super) fn eat_press(&mut self) -> bool {
        let Some(key) = self.held_food() else {
            return false;
        };
        if !self.mode.mode().can_interact() {
            return false;
        }
        if self.character.eating.busy() {
            return true;
        }
        if self.profile.meals.can_eat(key).is_err() {
            if self.character.eating.nag <= 0.0 {
                self.character.eating.nag = 2.0;
                self.notify(
                    NoticeKind::CantDo,
                    "Three foods at once",
                    Some("You can keep three different foods active. Eat one of those again to refresh it."),
                );
            }
            return true;
        }
        let e = &mut self.character.eating;
        e.t = Some(0.0);
        e.pose_t = 0.0;
        e.bites = 0;
        self.character.attack.cancel();
        true
    }

    /// The right button went up: the meal stops where it is and nothing is eaten.
    pub(super) fn eat_cancel(&mut self) {
        self.character.eating.t = None;
    }

    /// One frame of eating: the pose eases in or out, a bite throws crumbs, and the last bite finishes the meal.
    pub(super) fn eat_frame(&mut self, dt: f32) {
        // Every running food counts down, whatever the hand is doing.
        self.profile.meals.tick(dt);
        let e = &mut self.character.eating;
        e.nag = (e.nag - dt).max(0.0);
        let want = if e.t.is_some() { 1.0 } else { 0.0 };
        e.blend += (want - e.blend) * (1.0 - (-dt * 14.0).exp());
        if e.blend < 0.002 && want == 0.0 {
            e.blend = 0.0;
        }
        if e.blend > 0.0 {
            e.pose_t += dt;
        }
        let Some(t) = e.t else {
            return;
        };
        let busy = self.game.menu_open()
            || self.chat.open
            || self.hud.pack_open
            || !self.input.grabbed
            || !self.mode.mode().can_interact()
            || self.vitals.dead;
        let Some(key) = self.held_food().filter(|_| !busy) else {
            self.character.eating.t = None;
            return;
        };
        // Capture only: TERRANE_EAT_PIN freezes the meal at that many seconds, so a shot shows one pose.
        let pin = std::env::var("TERRANE_EAT_PIN")
            .ok()
            .and_then(|v| v.parse::<f32>().ok());
        let t = pin.unwrap_or(t + dt);
        self.character.eating.t = Some(t);
        if pin.is_some() {
            self.character.eating.pose_t = t;
        }
        // A bite lands a little past the middle of each push.
        let landed = ((t / EAT_SECONDS * BITES as f32) - 0.55).floor() as i64 + 1;
        let landed = landed.clamp(0, BITES as i64) as u32;
        while self.character.eating.bites < landed {
            self.character.eating.bites += 1;
            let last = self.character.eating.bites >= BITES;
            self.bite(key, last);
        }
        if t >= EAT_SECONDS && pin.is_none() {
            self.character.eating.t = None;
            let slot = self.profile.hotbar.selected();
            self.finish_meal(slot);
        }
    }

    /// One bite: crumbs in the food's own colours (its model's pieces) flung from the food toward the mouth, and a
    /// small sound. The last bite throws more.
    fn bite(&mut self, key: &'static str, last: bool) {
        let (eye, dir) = self.aim();
        let (eye, dir) = (Vec3::from_array(eye), Vec3::from_array(dir));
        // The food is at the bottom of the view during a bite: the crumbs fly from its upper edge, close to the eye.
        let at = eye + dir * 0.6 - Vec3::Y * 0.3;
        // The food's own colours, biggest pieces first, so the body of the food leads and a small bone or tip does not.
        let look = orvale_core::item_look::of_key(key);
        let mut pieces: Vec<_> = look.pieces.iter().filter(|p| !p.glow).collect();
        let vol = |p: &&orvale_core::item_look::Piece| {
            (p.max[0] - p.min[0]) * (p.max[1] - p.min[1]) * (p.max[2] - p.min[2])
        };
        pieces.sort_by(|a, b| vol(b).total_cmp(&vol(a)));
        let mut palette: Vec<[u8; 3]> = Vec::new();
        for piece in pieces {
            // Saturated: pushed away from grey so the crumbs read against the scene.
            let m = (piece.rgb[0] as f32 + piece.rgb[1] as f32 + piece.rgb[2] as f32) / 3.0;
            let rgb = piece
                .rgb
                .map(|c| (m + (c as f32 - m) * 1.35).clamp(30.0, 255.0) as u8);
            if !palette.contains(&rgb) && palette.len() < 3 {
                palette.push(rgb);
            }
        }
        let n = if last { 90 } else { 54 };
        orvale_core::character_fx::crumbs(
            &mut self.character.particles,
            at.to_array(),
            &palette,
            n,
        );
        use orvale_core::sound::{Act, Event};
        self.hud.cues.push(Event::Act(Act::Bite));
        if last {
            self.hud.cues.push(Event::Act(Act::Gulp));
        }
    }

    /// The Pack right-clicked a food slot (`Hud::eat_request`): eat it at once.
    pub(super) fn eat_now(&mut self, slot: usize) {
        let Some(Stack::Material { key, .. }) = self.profile.inventory.get(slot) else {
            return;
        };
        let key: &'static str = key;
        if food::of(key).is_none() {
            return;
        }
        if self.profile.meals.can_eat(key).is_err() {
            self.notify(
                NoticeKind::CantDo,
                "Three foods at once",
                Some("You can keep three different foods active. Eat one of those again to refresh it."),
            );
            return;
        }
        self.finish_meal(slot);
    }

    /// A slice was cut off the carrot cake: the slice's buffs start at once (no hold), with the same toast as any food.
    /// The click was already checked against a full table of foods (`cake_refused`), before the world lost the slice.
    pub(super) fn eat_slice(&mut self, key: &'static str) {
        if self.profile.meals.eat(key).is_ok() {
            self.meal_toast(key);
            self.hud.cues.push(orvale_core::sound::Event::Act(
                orvale_core::sound::Act::Bite,
            ));
        }
    }

    /// True (with the usual notice) when a slice of cake would be refused because three other foods are running.
    pub(super) fn cake_refused(&mut self) -> bool {
        let Some(key) = self.aimed.and_then(|a| orvale_core::cake::slice_food(a.id)) else {
            return false;
        };
        if self.profile.meals.can_eat(key).is_ok() {
            return false;
        }
        if self.character.eating.nag <= 0.0 {
            self.character.eating.nag = 2.0;
            self.notify(
                NoticeKind::CantDo,
                "Three foods at once",
                Some("You can keep three different foods active. Eat one of those again to refresh it."),
            );
        }
        true
    }

    /// The meal is done: one item is used up (not in Creative), the food's timer starts and a toast lists its buffs.
    fn finish_meal(&mut self, slot: usize) {
        let Some(Stack::Material { key, .. }) = self.profile.inventory.get(slot) else {
            return;
        };
        let key: &'static str = key;
        if food::of(key).is_none() {
            return;
        }
        if self.profile.meals.eat(key).is_err() {
            return;
        }
        if self.mode.mode().stocks_blocks() {
            self.profile.inventory.take_one(slot);
        }
        self.meal_toast(key);
    }

    /// The toast and chat line that say what a meal of `key` gives.
    fn meal_toast(&mut self, key: &'static str) {
        let Some(food) = food::of(key) else {
            return;
        };
        let name = orvale_core::gameplay::data::material(key).map_or(key, |m| m.name);
        let now = self.wave_clock();
        let chips = food
            .buffs
            .iter()
            .take(4)
            .map(|&(stat, value)| terrane_core::toast::Chip {
                icon: orvale_core::stats::ICONS
                    .iter()
                    .find(|(s, _)| *s == stat)
                    .map(|(_, code)| code.to_string())
                    .unwrap_or_default(),
                icon_rgb: orvale_core::stats::colour(stat),
                text: orvale_core::stats::amount_text(stat, value),
                text_rgb: orvale_core::chat_palette::Chat::Green.rgb(),
            })
            .collect();
        let detail = format!("{name}: buffs for {}.", food::minutes_text(food.minutes));
        let kind = NoticeKind::Food;
        let body = format!("Buffs for {}.", food::minutes_text(food.minutes));
        self.push_toast(
            kind,
            kind.glyph(),
            kind.colour(),
            name,
            Some(&body),
            chips,
            now,
        );
        self.chat
            .log
            .push(terrane_core::chat::Kind::System, &detail, now);
    }
}
