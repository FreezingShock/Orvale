//! Creatures: the animals and monsters that walk Orvale. Rules only, no graphics and no clock of its own: the app
//! hands `Creatures::update` the frame time, a view of the blocks (`World`) and what it knows of the player
//! (`Senses`), and draws what `shown` lists with the engine's figure path (`actor::Frame`).
//!
//! - Bodies are the engine's (`terrane_core::entity::Body`): fixed 1/30 s ticks, collision, a one-block step up and
//!   knockback that dies away. The mind of each kind picks the body's wished speed (`sheep::think`).
//! - Spawning is deterministic (`spawn`): herds live in fixed slots of the world, chosen from the seed. A herd
//!   appears when its slot comes within `SPAWN_RANGE` of the player on loaded, grassy, dry ground, and leaves when
//!   the player is `DESPAWN_RANGE` away. Creatures are never saved; a killed one comes back after `REST_TIME`.
//! - Caps: `SHEEP_CAP` sheep at once and `HARD_CAP` creatures in all, so a crowd can never cost the frame.
//! - Far creatures think less often (`FAR`): every third tick, staggered by id. Their bodies still move every tick.
//! - Damage comes in through `hit` (the app works out the amount with `damage`), and the hit flash, the knockback,
//!   the health bar and the floating number follow from it. Shearing is `shear`.
//!
//! - Hostiles (`hostile`): zombies and skeletons come out at night on open ground, or in darkness at any hour, never
//!   within `HOSTILE_CLEAR` of the world's origin (the plaza and its village). Caps count every hostile alive, so
//!   they hold within `HOSTILE_COUNT_RANGE` of the player too. In daylight under open sky they burn and die. Skeleton arrows are real
//!   projectiles (`arrow`). What they do to the player comes back as `Event::PlayerHit`; the app runs it through Ward,
//!   Defense and the health bar.
//!
//! Numbers are Nate's (12 Dec 2026): sheep 20 health; zombie 60 health and a hit of 8; skeleton 45 health and an
//! arrow of 10; caps of 6 zombies and 4 skeletons within 48 blocks; nothing hostile within 60 blocks of spawn. The
//! rest are placeholders for the balance pass, written where the rule is.

pub mod arrow;
pub mod damage;
pub mod drops;
pub mod egg;
pub mod fx;
mod hostile;
pub mod humanoid;
pub mod level;
pub mod livestock;
pub mod look;
mod sheep;
pub mod spawn;
mod steer;

use look::{Gait, LookKey};
use terrane_core::anim::Pose;
use terrane_core::entity::{ray_box, Body, Drive, Ground, MAX_TICKS, TICK};
use terrane_core::terrain::Biome;

/// A herd-mate this close to a creature that bolts is startled too, and a flee with more than `ALARM_T` seconds left
/// is what startles it.
const ALARM_RANGE: f32 = 9.0;
const ALARM_T: f32 = 2.4;

/// Herds appear when their spot is this close to the player, in blocks (level distance).
pub const SPAWN_RANGE: f32 = 88.0;
/// The old range, used when `TERRANE_MOB_RANGE=0`.
const SPAWN_RANGE_OLD: f32 = 56.0;
/// Creatures further than this from the player leave the world.
pub const DESPAWN_RANGE: f32 = 120.0;
const DESPAWN_RANGE_OLD: f32 = 80.0;
/// Creatures further than this think every third tick.
pub const FAR: f32 = 32.0;
/// Most sheep alive at once.
pub const SHEEP_CAP: usize = 16;
/// Most hares and most deer alive at once.
pub const HARE_CAP: usize = 10;
pub const DEER_CAP: usize = 10;
/// Most foxes alive at once.
pub const FOX_CAP: usize = 6;
/// Most chickens and most pigs alive at once.
pub const CHICKEN_CAP: usize = 10;
pub const PIG_CAP: usize = 8;
/// A fox stalks a hare this close, and pounces from this close, in blocks.
pub const STALK_RANGE: f32 = 9.0;
pub const POUNCE_RANGE: f32 = 1.7;
/// Seconds before a fox hunts again.
pub const POUNCE_REST: f32 = 14.0;
/// Most creatures alive at once, of every kind.
pub const HARD_CAP: usize = 64;
const HARD_CAP_OLD: usize = 48;

/// Wide spawn and despawn ranges (herds seen from far away, far figures are drawn coarse). `TERRANE_MOB_RANGE=0`
/// brings back the old narrow ranges and caps, for A/B benches.
fn wide() -> bool {
    static W: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *W.get_or_init(|| std::env::var("TERRANE_MOB_RANGE").map_or(true, |v| v != "0"))
}
fn spawn_range() -> f32 {
    if wide() {
        SPAWN_RANGE
    } else {
        SPAWN_RANGE_OLD
    }
}
fn despawn_range() -> f32 {
    if wide() {
        DESPAWN_RANGE
    } else {
        DESPAWN_RANGE_OLD
    }
}
fn hard_cap() -> usize {
    if wide() {
        HARD_CAP
    } else {
        HARD_CAP_OLD
    }
}
/// Seconds before a herd that lost members to the player is whole again.
pub const REST_TIME: f32 = 300.0;
/// Seconds between looks for herd slots coming into range.
pub const SPAWN_EVERY: f32 = 1.0;
/// No herd spawns closer to the world's origin than this (the spawn plaza).
pub const PLAZA_CLEAR: f32 = 18.0;
/// Seconds a hit creature cannot be hit again.
pub const HIT_COOLDOWN: f32 = 0.2;
/// Seconds of the red hit flash.
pub const FLASH: f32 = 0.22;
/// Seconds a hit shows as a flinch in the pose (a recoil that eases back).
pub const FLINCH: f32 = 0.38;
/// Seconds a hit zombie or skeleton staggers: it stops thinking and moving, so the knockback reads.
pub const STAGGER_ZOMBIE: f32 = 0.26;
pub const STAGGER_SKELETON: f32 = 0.34;
/// Seconds the bow arm kicks after a shot.
pub const SHOT_KICK: f32 = 0.3;
/// Seconds a dying creature takes to fall on its side and go.
pub const DEATH_TIME: f32 = 0.9;
/// Seconds the health bar stays after the last hit, the last of them fading.
pub const BAR_TIME: f32 = 4.0;
/// Seconds a floating damage number rises and fades.
pub const POPUP_TIME: f32 = 1.2;
/// The highest block a creature may stand on: one above the sea (sea level 47, water top 48).
pub const SEA_TOP: i32 = 48;
/// A player holding wheat draws sheep within this many blocks.
pub const LURE_RANGE: f32 = 10.0;
/// Falls longer than this many blocks hurt a creature.
pub const SAFE_FALL: f32 = 3.5;
/// No hostile spawns closer to the world's origin than this (the plaza and its village sit inside it).
pub const HOSTILE_CLEAR: f32 = 60.0;
/// Nate's caps hold within this many blocks of the player; the game holds them for every hostile alive, which keeps
/// them here too.
pub const HOSTILE_COUNT_RANGE: f32 = 48.0;
pub const ZOMBIE_CAP: usize = 6;
pub const SKELETON_CAP: usize = 4;
/// Hostiles spawn this far from the player, in blocks (level distance).
pub const HOSTILE_NEAR: f32 = 22.0;
pub const HOSTILE_FAR: f32 = 44.0;
/// Hostiles spawn on open ground while the daylight (0 night to 1 day) is under this.
pub const NIGHT_LIGHT: f32 = 0.3;
/// Hostiles under open sky burn while the daylight is over this, and a burning one dies within `BURN_TIME` seconds.
pub const BURN_LIGHT: f32 = 0.4;
pub const BURN_TIME: f32 = 5.0;
/// A zombie's blow and a skeleton's arrow, before the player's Ward and Defense.
pub const ZOMBIE_HIT: f32 = 8.0;
pub const ARROW_DAMAGE: f32 = 10.0;
/// The player's body box, as the hostiles see it: half width and height, in blocks.
pub const PLAYER_HALF: f32 = 0.3;
pub const PLAYER_HEIGHT: f32 = 1.8;

/// A kind of creature.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Sheep,
    Zombie,
    Skeleton,
    Hare,
    Deer,
    Fox,
    Chicken,
    Pig,
}

/// A kind's fixed numbers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Def {
    pub name: &'static str,
    pub health: f32,
    /// Half width and height of the body box, in blocks.
    pub half: f32,
    pub height: f32,
    /// Walking and running speed, blocks per second.
    pub walk: f32,
    pub run: f32,
    /// Combat XP for a kill.
    pub xp: u64,
    /// A passive kind bolts when the player comes this close (0: it only runs once hit).
    pub skittish: f32,
    /// The box a blow or an arrow has to find: wider and taller than the body that collides, so a creature is easy to
    /// hit. Half width (x and z) and height, from the feet.
    pub hit_half: f32,
    pub hit_height: f32,
}

const SHEEP: Def = Def {
    name: "Sheep",
    health: 20.0,
    half: 0.42,
    height: 1.25,
    walk: 1.1,
    run: 3.4,
    xp: 12,
    skittish: 0.0,
    hit_half: 0.55,
    hit_height: 1.5,
};

const ZOMBIE: Def = Def {
    name: "Zombie",
    health: 60.0,
    half: 0.3,
    height: 1.9,
    walk: 0.9,
    run: 2.6,
    xp: 48,
    skittish: 0.0,
    hit_half: 0.5,
    hit_height: 2.15,
};

const SKELETON: Def = Def {
    name: "Skeleton",
    health: 45.0,
    half: 0.3,
    height: 1.95,
    walk: 1.0,
    run: 1.7,
    xp: 60,
    skittish: 0.0,
    hit_half: 0.5,
    hit_height: 2.15,
};

/// A hare: small, fragile, and gone the moment a player comes close.
const HARE: Def = Def {
    name: "Hare",
    health: 8.0,
    half: 0.16,
    height: 0.4,
    walk: 1.3,
    run: 5.6,
    xp: 6,
    skittish: 7.0,
    hit_half: 0.42,
    hit_height: 0.75,
};

/// A deer: shy, long-legged, and quick over open ground once it runs.
const DEER: Def = Def {
    name: "Deer",
    health: 40.0,
    half: 0.38,
    height: 1.55,
    walk: 1.3,
    run: 5.0,
    xp: 24,
    skittish: 13.0,
    hit_half: 0.62,
    hit_height: 2.2,
};

/// A fox: small, quick and wary; it keeps well clear of a player and stalks hares.
const FOX: Def = Def {
    name: "Fox",
    health: 16.0,
    half: 0.2,
    height: 0.6,
    walk: 1.4,
    run: 6.6,
    xp: 12,
    skittish: 15.0,
    hit_half: 0.5,
    hit_height: 0.95,
};

/// A chicken: tiny, fragile and flighty, but it does not run far.
const CHICKEN: Def = Def {
    name: "Chicken",
    health: 6.0,
    half: 0.15,
    height: 0.5,
    walk: 1.0,
    run: 4.0,
    xp: 6,
    skittish: 6.0,
    hit_half: 0.42,
    hit_height: 0.8,
};

/// A pig: stout and slow, and not much afraid of a player.
const PIG: Def = Def {
    name: "Pig",
    health: 20.0,
    half: 0.38,
    height: 0.85,
    walk: 0.9,
    run: 3.4,
    xp: 12,
    skittish: 5.0,
    hit_half: 0.58,
    hit_height: 1.15,
};

impl Kind {
    pub const ALL: [Kind; 8] = [
        Kind::Sheep,
        Kind::Zombie,
        Kind::Skeleton,
        Kind::Hare,
        Kind::Deer,
        Kind::Fox,
        Kind::Chicken,
        Kind::Pig,
    ];

    pub fn def(self) -> &'static Def {
        match self {
            Kind::Sheep => &SHEEP,
            Kind::Zombie => &ZOMBIE,
            Kind::Skeleton => &SKELETON,
            Kind::Hare => &HARE,
            Kind::Deer => &DEER,
            Kind::Fox => &FOX,
            Kind::Chicken => &CHICKEN,
            Kind::Pig => &PIG,
        }
    }

    /// Whether it hunts the player (and burns in daylight).
    pub fn hostile(self) -> bool {
        matches!(self, Kind::Zombie | Kind::Skeleton)
    }

    pub fn name(self) -> &'static str {
        self.def().name
    }

    /// The kind named `s` (case does not matter), for `/summon`.
    pub fn from_name(s: &str) -> Option<Kind> {
        Kind::ALL
            .into_iter()
            .find(|k| k.name().eq_ignore_ascii_case(s))
    }
}

/// A sheep's fleece colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Fleece {
    Cream,
    Grey,
    Brown,
    Dusk,
    /// A fox's coat in the maple woods: deep russet with plum stockings. Foxes only, so it is not in `ALL`.
    Maple,
}

impl Fleece {
    pub const ALL: [Fleece; 4] = [Fleece::Cream, Fleece::Grey, Fleece::Brown, Fleece::Dusk];
}

/// What a creature is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Mind {
    /// Standing, for `t` more seconds.
    Idle { t: f32 },
    /// Walking to a spot, giving up after `t` seconds.
    Walk { to: [f32; 2], t: f32 },
    /// Head down in the grass for `t` more seconds.
    Graze { t: f32 },
    /// Running from `from` for `t` more seconds.
    Flee { t: f32, from: [f32; 2] },
    /// Following the player, who holds wheat.
    Follow,
    /// A zombie walking at the player: seconds it has been blocked, and seconds left on a way round.
    Hunt { stuck: f32, detour: f32 },
    /// A zombie's swing, `t` seconds from the blow.
    Strike { t: f32 },
    /// A skeleton keeping its distance: strafing to `side` (+1 or -1) for `t` more seconds.
    Keep { side: f32, t: f32 },
}

/// One creature.
#[derive(Clone, Debug)]
pub struct Creature {
    pub id: u32,
    pub kind: Kind,
    pub body: Body,
    pub health: f32,
    /// Its level (`level`): set once when a hostile spawns, from how far from the origin it stands. Passive creatures
    /// stay Lv. 1.
    pub level: u8,
    /// Where it faces, as a yaw (it looks along (cos, 0, sin)).
    pub yaw: f32,
    pub fleece: Fleece,
    pub shorn: bool,
    pub(crate) mind: Mind,
    /// The herd it belongs to (its slot's cell), if any. Summoned creatures have none.
    pub herd: Option<(i32, i32)>,
    /// A penned animal's home: the middle of its pen (x, z). It keeps to it like a herd to its middle, however far
    /// the herd's other members stray.
    home: Option<[f32; 2]>,
    /// Seconds it stays full after a feed, and seconds until it lays what it gives.
    full: f32,
    lay_in: f32,
    rng: u64,
    drive: Drive,
    phase: f32,
    graze: f32,
    turn: f32,
    /// Seconds left of the hit flash, of the hit cooldown, and since the last hit.
    flash: f32,
    cooldown: f32,
    since_hit: f32,
    /// Seconds left of a stagger, and seconds since this creature last loosed an arrow.
    stagger: f32,
    since_shot: f32,
    /// Seconds since it died, while it falls over.
    dying: Option<f32>,
    bleat_in: f32,
    /// Seconds before the next swing or shot, and how far the bow is drawn (seconds).
    reload: f32,
    draw: f32,
    /// A hostile under open daylight: seconds it has burnt, and seconds to the next flame puff.
    burning: Option<f32>,
    flames_in: f32,
    /// Called up to be fought (the village elder's practice zombie): daylight does not burn it.
    practice: bool,
    /// A facing the mind holds this tick (a skeleton watching its target while it strafes).
    face: Option<f32>,
}

impl Creature {
    fn new(id: u32, kind: Kind, feet: [f32; 3], fleece: Fleece, seed: u64) -> Creature {
        let d = kind.def();
        let mut c = Creature {
            id,
            kind,
            body: Body::new(feet, d.half, d.height),
            health: d.health,
            level: level::MIN,
            yaw: 0.0,
            fleece,
            shorn: false,
            mind: Mind::Idle { t: 1.0 },
            herd: None,
            home: None,
            full: 0.0,
            lay_in: f32::INFINITY,
            rng: spawn::mix(seed ^ u64::from(id).wrapping_mul(0x9E37_79B9)),
            drive: Drive::default(),
            phase: 0.0,
            graze: 0.0,
            turn: 0.0,
            flash: 0.0,
            cooldown: 0.0,
            since_hit: f32::INFINITY,
            stagger: 0.0,
            since_shot: f32::INFINITY,
            dying: None,
            bleat_in: 0.0,
            reload: 0.0,
            draw: 0.0,
            burning: None,
            flames_in: 0.0,
            practice: false,
            face: None,
        };
        c.yaw = c.roll() * std::f32::consts::TAU;
        c.mind = Mind::Idle {
            t: 0.5 + c.roll() * 2.0,
        };
        c.bleat_in = 6.0 + c.roll() * 14.0;
        c
    }

    /// What its level multiplies: hostiles and passive creatures each have their own table.
    pub fn scale(&self) -> level::Scale {
        if self.kind.hostile() {
            level::Scale::of(self.level)
        } else {
            level::Scale::passive(self.level)
        }
    }

    /// Full health at its level.
    pub fn max_health(&self) -> f32 {
        self.kind.def().health * self.scale().health
    }

    /// Sets its level (held to 1..=100, for every kind) and fills its health to the new full.
    pub fn set_level(&mut self, lv: u8) {
        self.level = level::clamp(i32::from(lv));
        self.health = self.max_health();
    }

    /// The box a blow, an aim or an arrow tests against: a plain box round the feet, bigger than the body.
    pub fn hitbox(&self) -> [f32; 6] {
        let d = self.kind.def();
        let [x, y, z] = self.body.feet;
        [
            x - d.hit_half,
            y,
            z - d.hit_half,
            x + d.hit_half,
            y + d.hit_height,
            z + d.hit_half,
        ]
    }

    /// A number in 0..1 from the creature's own stream.
    pub(crate) fn roll(&mut self) -> f32 {
        self.rng = spawn::mix(self.rng);
        (self.rng >> 40) as f32 / (1u64 << 24) as f32
    }

    /// Whether it is alive (not falling over after its death).
    pub fn alive(&self) -> bool {
        self.dying.is_none()
    }

    /// Horizontal distance to `p`.
    fn level_dist(&self, p: [f32; 3]) -> f32 {
        let dx = self.body.feet[0] - p[0];
        let dz = self.body.feet[2] - p[2];
        (dx * dx + dz * dz).sqrt()
    }

    pub fn look(&self) -> LookKey {
        if self.kind.hostile() {
            return LookKey::of(self.kind);
        }
        // A fox is red (Cream), grey (Grey) or maple russet (Maple); any other fleece means red.
        let fleece = match self.kind {
            Kind::Fox if !matches!(self.fleece, Fleece::Grey | Fleece::Maple) => Fleece::Cream,
            // A hen is white (Cream), brown (Brown) or speckled grey (Grey).
            Kind::Chicken if !matches!(self.fleece, Fleece::Grey | Fleece::Brown) => Fleece::Cream,
            _ => self.fleece,
        };
        LookKey {
            kind: self.kind,
            fleece,
            shorn: self.shorn,
        }
    }

    /// Whether it is on fire (a hostile in daylight).
    pub fn burning(&self) -> bool {
        self.burning.is_some()
    }
}

/// What the creatures read from the world, beyond the body's cells.
/// Whether a walking creature or villager treats cell `id` as solid, given the block `below` it. Full cubes are solid
/// (`player::is_solid`). So are stairs and slabs: a body steps up onto them like a block (one step at a time up a
/// staircase), so paths can climb to a bed or a job block upstairs. A fence or wall stands a block and a half, so its
/// cell and the one over it are both solid, and nothing walks along its top. A door is a wall, except to a walker that
/// `opens_doors` (a villager, which swings it open on its way). Beds, carpets and plants stay open.
pub fn blocks_mobs(
    id: terrane_core::block::BlockId,
    below: terrane_core::block::BlockId,
    opens_doors: bool,
) -> bool {
    use terrane_core::block::is_slab;
    if crate::doors::is_door(id) || crate::fence_gates::is_gate(id) {
        return !opens_doors;
    }
    terrane_core::player::is_solid(id)
        || is_slab(id)
        || crate::stairs::stair_of(id).is_some()
        || crate::carpentry::is_fence(id)
        || crate::carpentry::is_fence(below)
        // The cell over a gate is shut to creatures that cannot open it; a villager walking through an open gate needs it.
        || (!opens_doors && crate::fence_gates::is_gate(below))
}

pub trait World: Ground {
    /// The top of the highest solid block in column (x, z) at or below `from` (the y of the floor a body would stand
    /// on is this plus one), or None while the column's chunk has not arrived.
    fn top(&mut self, x: i32, z: i32, from: i32) -> Option<i32>;
    /// The top of the open ground in column (x, z), under any tree crown: where a herd may stand. The default reads
    /// from the sky down, which suits a world without trees; the game starts just above the generated surface, so a
    /// herd in a forest stands on the forest floor, not on the leaves.
    fn surface(&mut self, x: i32, z: i32) -> Option<i32> {
        self.top(x, z, 255)
    }
    /// The biome of column (x, z).
    fn biome(&mut self, x: i32, z: i32) -> Biome;
    /// Whether nothing solid stands over cell (x, y, z) up to the sky: daylight reaches it. The default reads the
    /// column's top.
    fn open_sky(&mut self, x: i32, y: i32, z: i32) -> bool {
        self.top(x, z, 255).is_none_or(|t| t < y)
    }
    /// The door in cell (x, y, z), if one stands there: which way its slab lies. Bodies pass door cells (they are not
    /// solid), so this is only for figures that open doors on their way. The default knows of none.
    fn door(&mut self, _x: i32, _y: i32, _z: i32) -> Option<terrane_core::door::Door> {
        None
    }
    /// The fence gate in cell (x, y, z), if one stands there: its state index (`fence_gates`, 0 to 3 shut) and whether
    /// it runs along z. For figures that open gates on their way. The default knows of none.
    fn gate(&mut self, _x: i32, _y: i32, _z: i32) -> Option<(usize, bool)> {
        None
    }
    /// Whether a body standing with its feet in cell (x, y, z) is in darkness (a cave, a deep shelter), where
    /// hostiles spawn at any hour. The default knows of none.
    fn dark(&mut self, _x: i32, _y: i32, _z: i32) -> bool {
        false
    }
}

/// What the creatures know of the player this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Senses {
    /// The player's feet.
    pub player: [f32; 3],
    /// The player holds wheat (sheep follow).
    pub lure: bool,
    /// New herds may appear (off in captures, in Creative's spectator, and when creatures are turned off).
    pub spawning: bool,
    /// The player's velocity, blocks per second (a skeleton leads its shots by half of it).
    pub player_vel: [f32; 3],
    /// Hostiles may hunt and hurt the player (survival, alive, no menu up).
    pub target: bool,
    /// The sky's daylight, 0 at night to 1 at noon.
    pub daylight: f32,
}

impl Senses {
    /// A player standing at `feet` in daylight, open to hostiles, holding nothing; new creatures may spawn.
    pub fn at(feet: [f32; 3]) -> Senses {
        Senses {
            player: feet,
            lure: false,
            spawning: true,
            player_vel: [0.0; 3],
            target: true,
            daylight: 1.0,
        }
    }

    /// The player's body box, min and max corners.
    pub fn player_box(&self) -> [f32; 6] {
        let [x, y, z] = self.player;
        [
            x - PLAYER_HALF,
            y,
            z - PLAYER_HALF,
            x + PLAYER_HALF,
            y + PLAYER_HEIGHT,
            z + PLAYER_HALF,
        ]
    }
}

/// Something that happened this frame, for the app's sounds and effects.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// A creature bleats (a sheep's call), at its head.
    Call { kind: Kind, at: [f32; 3] },
    /// A dead creature has fallen and goes: a puff at its body.
    Gone {
        kind: Kind,
        at: [f32; 3],
        fleece: Fleece,
    },
    /// Shorn wool grew back while grazing.
    Regrown { at: [f32; 3] },
    /// A fed farm animal gave `key` (an egg, fertilizer) at `at`.
    Laid { key: &'static str, at: [f32; 3] },
    /// A hostile's blow or arrow met the player: the amount before Ward and Defense, where it came from, and the
    /// knockback in blocks per second.
    PlayerHit {
        kind: Kind,
        amount: f32,
        from: [f32; 3],
        knock: f32,
    },
    /// A skeleton loosed an arrow from `at`.
    Shot { at: [f32; 3] },
    /// A skeleton's bow is nearly drawn (a glint at `at`, a third of a second before the arrow leaves): the warning a
    /// player reads to dodge.
    Nock { at: [f32; 3] },
    /// A flying arrow is at `at` (every tick), having been at `prev` a tick ago, with this head colour, for its trail.
    Trail {
        at: [f32; 3],
        prev: [f32; 3],
        rgb: [u8; 3],
    },
    /// The player's arrow reached creature `id` at `at`, from `from` (where it flew from): the damage it carries
    /// (already scaled by Strength), its knockback and whether it was a full-draw crit. The app lands the hit.
    ArrowStrike {
        id: u32,
        damage: f32,
        knock: f32,
        crit: bool,
        from: [f32; 3],
        at: [f32; 3],
    },
    /// An arrow went into a block at `at`.
    ArrowStuck { at: [f32; 3] },
    /// A burning hostile gives off flames (a puff every fifth of a second), at its middle.
    Burn { at: [f32; 3] },
    /// A hostile caught fire (once, when it starts burning), at its middle.
    Ignite { at: [f32; 3] },
}

/// The answer to a hit that landed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Struck {
    pub kind: Kind,
    /// The body's middle.
    pub at: [f32; 3],
    pub killed: bool,
    /// Wool a kill drops (shorn sheep drop none).
    pub wool: u32,
    /// Everything else a kill drops, from the kind's drop table (`drops`), already rolled for its level.
    pub loot: drops::Loot,
    /// The creature's level, and the Combat XP a kill gives (already scaled by level).
    pub level: u8,
    pub xp: u64,
    /// The hit was a crit, and the colour of the chips it knocks off (fleece, tunic or bone).
    pub crit: bool,
    pub rgb: [u8; 3],
}

/// A floating damage number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Popup {
    pub at: [f32; 3],
    pub amount: f32,
    pub crit: bool,
    /// Seconds since the hit.
    pub age: f32,
}

/// One creature as the app draws it.
#[derive(Clone, Copy, Debug)]
pub struct Shown {
    pub id: u32,
    pub look: LookKey,
    pub pose: Pose,
    /// Feet, between the last two ticks.
    pub feet: [f32; 3],
    /// 0 to 1: the red hit flash.
    pub flash: f32,
    /// The health bar: 0 to 1 of its fade, and the health share, when it shows.
    pub bar: Option<(f32, f32)>,
    pub health: f32,
    pub max: f32,
    pub height: f32,
    /// Its level, for its nameplate (every kind has one now).
    pub level: Option<u8>,
    /// A skeleton's bow: how far its string is drawn on the player's scale (0 slack to 1 the bow's last stage) and
    /// whether an arrow is on it. The app draws the string and arrow from `humanoid::skeleton_string`.
    pub bow: Option<(f32, bool)>,
}

/// Seconds a skeleton takes from slack to loosing (its bow's stage plus a short hold).
pub fn hostile_draw_time() -> f32 {
    hostile::DRAW
}

/// How many spots a pen tries for its animals before it settles for fewer.
const PEN_SPOTS: u32 = 64;
/// Herd cells at or above this x are farm pens (a real cell is far below it).
const PEN_CELL: i32 = 1 << 24;

/// A farm pen: where its middle is (x, z), the y of its floor, how far its animals keep to the middle, and who lives
/// in it.
#[derive(Clone, Debug, PartialEq)]
pub struct PenSpec {
    pub at: [f32; 2],
    pub top: i32,
    pub radius: f32,
    pub animals: Vec<(Kind, u8)>,
}

/// A herd in the world: its slot and the ids of its members still alive.
#[derive(Clone, Debug)]
struct Herd {
    slot: spawn::Slot,
    members: Vec<u32>,
}

/// Every creature, and the herds they came from.
pub struct Creatures {
    pub seed: u64,
    list: Vec<Creature>,
    herds: Vec<Herd>,
    /// Herd cells already looked at and found empty or unfit, with the clock time to look again.
    unfit: Vec<((i32, i32), f32)>,
    /// Herds that lost members: when they are whole again, and how many they lost.
    rest: Vec<((i32, i32), f32, u8)>,
    pub popups: Vec<Popup>,
    next_id: u32,
    acc: f32,
    spawn_in: f32,
    clock: f32,
    ticks: u64,
    /// The creature under the player's aim, which shows its bar.
    pub aimed: Option<u32>,
    rng: u64,
    arrows: Vec<arrow::Arrow>,
    /// Farm pens the world has (set by the app for a place that has them), each kept stocked while the player is near.
    pens: Vec<PenSpec>,
}

impl Creatures {
    pub fn new(seed: u64) -> Creatures {
        Creatures {
            seed,
            list: Vec::new(),
            herds: Vec::new(),
            unfit: Vec::new(),
            rest: Vec::new(),
            popups: Vec::new(),
            next_id: 1,
            acc: 0.0,
            spawn_in: 0.0,
            clock: 0.0,
            ticks: 0,
            aimed: None,
            rng: spawn::mix(seed ^ 0xC0FF_EE11),
            arrows: Vec::new(),
            pens: Vec::new(),
        }
    }

    /// A number in 0..1, for crit rolls.
    pub fn roll(&mut self) -> f32 {
        self.rng = spawn::mix(self.rng);
        (self.rng >> 40) as f32 / (1u64 << 24) as f32
    }

    /// Forget every creature (a new seed, a respawn far away, creatures turned off).
    pub fn clear(&mut self) {
        let seed = self.seed;
        *self = Creatures::new(seed);
    }

    pub fn len(&self) -> usize {
        self.list.len()
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &Creature> {
        self.list.iter()
    }

    pub fn get(&self, id: u32) -> Option<&Creature> {
        self.list.iter().find(|c| c.id == id)
    }

    fn count(&self, kind: Kind) -> usize {
        self.list.iter().filter(|c| c.kind == kind).count()
    }

    /// Arrows in flight or stuck, as the app draws them: where (between the last two ticks) and which way.
    pub fn arrows(&self) -> impl Iterator<Item = ([f32; 3], [f32; 3], f32)> + '_ {
        let alpha = self.alpha();
        self.arrows
            .iter()
            .filter(|a| a.age >= a.hide)
            .map(move |a| (a.shown(alpha), a.shown_dir(), a.shown_size()))
    }

    /// The player looses `a` (from `Arrow::fired`). The oldest of the player's arrows goes if too many are out.
    pub fn shoot(&mut self, a: arrow::Arrow) {
        let mine = self.arrows.iter().filter(|a| a.is_players()).count();
        if mine >= arrow::PLAYER_CAP {
            if let Some(i) = self.arrows.iter().position(|a| a.is_players()) {
                self.arrows.remove(i);
            }
        }
        self.arrows.push(a);
    }

    /// The player at `feet` walks over their stuck arrows: each one that survived is picked up. Returns how many.
    pub fn collect_arrows(&mut self, feet: [f32; 3]) -> u32 {
        self.collect_arrow_kinds(feet).len() as u32
    }

    /// The same, answering the kind (an index into `bow::ARROWS`) of each arrow picked up.
    pub fn collect_arrow_kinds(&mut self, feet: [f32; 3]) -> Vec<u8> {
        let mut got = Vec::new();
        self.arrows.retain(|a| {
            let near = a.stuck
                && a.on.is_none()
                && a.recover
                && a.is_players()
                && a.age > 0.25
                && (a.pos[0] - feet[0]).hypot(a.pos[2] - feet[2]) < arrow::PICKUP_REACH
                && a.pos[1] > feet[1] - 0.8
                && a.pos[1] < feet[1] + 2.2;
            if near {
                got.push(a.kind);
            }
            !near
        });
        got
    }

    /// Arrows alive now (tests and the bench).
    pub fn arrow_count(&self) -> usize {
        self.arrows.len()
    }

    /// How far between the last two ticks the drawing is, 0 to 1.
    pub fn alpha(&self) -> f32 {
        (self.acc / TICK).clamp(0.0, 1.0)
    }

    /// One frame: timers, the ticks that fit in `dt`, despawning and spawning. Returns what happened.
    pub fn update(&mut self, w: &mut impl World, s: &Senses, dt: f32) -> Vec<Event> {
        let mut events = Vec::new();
        let dt = dt.clamp(0.0, 0.25);
        self.clock += dt;
        for p in &mut self.popups {
            p.age += dt;
        }
        self.popups.retain(|p| p.age < POPUP_TIME);
        for c in &mut self.list {
            c.flash = (c.flash - dt).max(0.0);
            c.cooldown = (c.cooldown - dt).max(0.0);
            c.stagger = (c.stagger - dt).max(0.0);
            c.since_hit += dt;
            c.since_shot += dt;
            c.full = (c.full - dt).max(0.0);
            if c.lay_in.is_finite() {
                c.lay_in -= dt;
                if c.lay_in <= 0.0 && c.alive() {
                    c.lay_in = f32::INFINITY;
                    if let Some(livestock::Livestock {
                        produce: livestock::Produce::Item { key, .. },
                        ..
                    }) = livestock::of(c.kind)
                    {
                        events.push(Event::Laid {
                            key,
                            at: c.body.centre(),
                        });
                    }
                }
            }
            if let Some(d) = c.dying.as_mut() {
                *d += dt;
            }
            if let Some(b) = c.burning.as_mut() {
                *b += dt;
                c.flames_in -= dt;
                if c.flames_in <= 0.0 && c.dying.is_none() {
                    c.flames_in = 0.2;
                    events.push(Event::Burn {
                        at: c.body.centre(),
                    });
                }
            }
        }
        self.acc += dt;
        let mut n = (self.acc / TICK) as u32;
        if n > MAX_TICKS {
            n = MAX_TICKS;
            self.acc = 0.0;
        } else {
            self.acc -= n as f32 * TICK;
        }
        for _ in 0..n {
            self.tick(w, s, &mut events);
        }
        // The dead go once they have fallen over.
        let mut gone = Vec::new();
        self.list.retain(|c| {
            let keep = c.dying.is_none_or(|d| d < DEATH_TIME);
            if !keep {
                gone.push(Event::Gone {
                    kind: c.kind,
                    at: c.body.centre(),
                    fleece: c.fleece,
                });
            }
            keep
        });
        events.extend(gone);
        self.despawn(s);
        self.spawn_in -= dt;
        if self.spawn_in <= 0.0 {
            self.spawn_in = SPAWN_EVERY;
            if s.spawning {
                self.spawn_herds(w, s);
                self.spawn_pens(w, s);
                self.spawn_hostiles(w, s);
            }
        }
        events
    }

    fn tick(&mut self, w: &mut impl World, s: &Senses, events: &mut Vec<Event>) {
        self.ticks += 1;
        let centres: Vec<((i32, i32), [f32; 2])> = self
            .herds
            .iter()
            .filter_map(|h| {
                let (mut x, mut z, mut n) = (0.0, 0.0, 0.0);
                for c in self
                    .list
                    .iter()
                    .filter(|c| h.members.contains(&c.id) && c.alive())
                {
                    x += c.body.feet[0];
                    z += c.body.feet[2];
                    n += 1.0;
                }
                (n > 0.0).then(|| (h.slot.cell, [x / n, z / n]))
            })
            .collect();
        // Live hares, for the foxes that stalk them; a pounce frightens one, collected and applied after the round.
        let hares: Vec<(u32, [f32; 3])> = self
            .list
            .iter()
            .filter(|c| c.kind == Kind::Hare && c.alive())
            .map(|c| (c.id, c.body.feet))
            .collect();
        let mut scares: Vec<(u32, [f32; 2])> = Vec::new();
        self.separate();
        let ticks = self.ticks;
        let arrows = &mut self.arrows;
        for c in &mut self.list {
            let dist = c.level_dist(s.player);
            if c.alive() && c.stagger > 0.0 {
                // Reeling from a hit: no thinking, no walking, a loose grip so the knock carries.
                c.drive = Drive {
                    wish: [0.0; 2],
                    accel: 3.0,
                    jump: false,
                };
            } else if c.alive() {
                // Far creatures think every third tick, staggered, and keep their last wish between.
                let think = dist < FAR || (ticks + u64::from(c.id)) % 3 == 0;
                if think {
                    let step = if dist < FAR { TICK } else { TICK * 3.0 };
                    let herd = c.home.or_else(|| {
                        c.herd
                            .and_then(|h| centres.iter().find(|e| e.0 == h).map(|e| e.1))
                    });
                    c.drive = match c.kind {
                        Kind::Sheep | Kind::Hare | Kind::Deer | Kind::Chicken | Kind::Pig => {
                            sheep::think(c, w, s, herd, step, events)
                        }
                        Kind::Fox => {
                            let drive = sheep::think(c, w, s, herd, step, events);
                            sheep::fox_hunt(c, w, drive, &hares, step, &mut scares)
                        }
                        Kind::Zombie | Kind::Skeleton => {
                            hostile::think(c, w, s, step, arrows, events)
                        }
                    };
                }
            } else {
                c.drive = Drive {
                    wish: [0.0; 2],
                    accel: 6.0,
                    jump: false,
                };
            }
            c.body.tick(w, c.drive);
            // Turn toward the way it moves (a fleeing or walking body), smoothly.
            let (vx, vz) = (c.body.vel[0], c.body.vel[2]);
            let speed = (vx * vx + vz * vz).sqrt();
            let want = (c.drive.wish[0].powi(2) + c.drive.wish[1].powi(2)).sqrt();
            if let Some(face) = c.face.filter(|_| c.alive()) {
                turn_toward(&mut c.yaw, face, 9.0 * TICK);
            } else if c.alive() && want > 0.2 && speed > 0.2 {
                turn_toward(&mut c.yaw, vz.atan2(vx), 7.0 * TICK);
            }
            // Daylight under open sky sets a hostile alight (looked at every tenth tick); water puts it out.
            if c.kind.hostile() && !c.practice && c.alive() && (ticks + u64::from(c.id)) % 10 == 0 {
                let open = s.daylight > BURN_LIGHT && !c.body.in_water && {
                    let [x, y, z] = c.body.feet;
                    let head = (y + c.body.height).floor() as i32;
                    w.open_sky(x.floor() as i32, head, z.floor() as i32)
                };
                if open && c.burning.is_none() {
                    c.burning = Some(0.0);
                    c.flames_in = 0.0;
                    events.push(Event::Ignite {
                        at: c.body.centre(),
                    });
                } else if !open {
                    c.burning = None;
                }
            }
            if c.burning.is_some() && c.alive() {
                c.health -= c.max_health() / BURN_TIME * TICK;
                if c.health <= 0.0 {
                    c.health = 0.0;
                    c.dying = Some(0.0);
                }
            }
            c.phase += speed * TICK * 4.2;
            // A long fall hurts.
            if c.body.on_ground && c.body.landed_from > SAFE_FALL && c.alive() {
                c.health -= (c.body.landed_from - SAFE_FALL) * 4.0;
                c.flash = FLASH;
                if c.health <= 0.0 {
                    c.dying = Some(0.0);
                }
            }
            if c.body.on_ground {
                c.body.landed_from = 0.0;
            }
        }
        // A herd moves as one when it is scared: a member that has just bolted (a fresh, long flee) startles the
        // herd-mates within `ALARM_RANGE`, who run from the same spot for a shorter spell (too short to alarm others in
        // turn).
        let alarms: Vec<((i32, i32), Kind, [f32; 3], [f32; 2])> = self
            .list
            .iter()
            .filter(|c| c.alive() && !c.kind.hostile())
            .filter_map(|c| match (c.herd, c.mind) {
                (Some(h), Mind::Flee { t, from }) if t > ALARM_T => {
                    Some((h, c.kind, c.body.feet, from))
                }
                _ => None,
            })
            .collect();
        for (h, kind, at, from) in alarms {
            for m in self.list.iter_mut().filter(|m| {
                m.alive()
                    && m.kind == kind
                    && m.herd == Some(h)
                    && !matches!(m.mind, Mind::Flee { .. })
                    && (m.body.feet[0] - at[0]).hypot(m.body.feet[2] - at[2]) < ALARM_RANGE
            }) {
                m.mind = Mind::Flee {
                    t: 1.2 + m.roll() * (ALARM_T - 1.4),
                    from,
                };
            }
        }
        // A hare a fox has pounced on bolts, away from the fox.
        for (id, from) in scares {
            if let Some(h) = self.list.iter_mut().find(|c| c.id == id && c.alive()) {
                h.mind = Mind::Flee {
                    t: 3.0 + h.roll(),
                    from,
                };
            }
        }
        // Arrows: fly, stick, or hit the player.
        let player = s.target.then(|| s.player_box());
        let boxes: Vec<(u32, [f32; 6])> = if self
            .arrows
            .iter()
            .any(|a| a.is_players() && (!a.stuck || a.on.is_some()))
        {
            self.list
                .iter()
                .filter(|c| c.alive())
                .map(|c| (c.id, c.hitbox()))
                .collect()
        } else {
            Vec::new()
        };
        let mut rng = self.rng;
        let mut roll = move || {
            rng = spawn::mix(rng);
            (rng >> 40) as f32 / (1u64 << 24) as f32
        };
        for a in self.arrows.iter_mut() {
            match a.step(w, player, &boxes) {
                arrow::Flight::Hit => {
                    events.push(Event::PlayerHit {
                        kind: Kind::Skeleton,
                        amount: a.damage,
                        from: a.prev,
                        knock: a.knock,
                    });
                    a.age = f32::INFINITY;
                }
                arrow::Flight::HitCreature(id) => {
                    events.push(Event::ArrowStrike {
                        id,
                        damage: a.damage,
                        knock: a.knock,
                        crit: a.crit,
                        from: a.prev,
                        at: a.pos,
                    });
                    // The arrow stays in the body until the creature dies, then drops to the ground to be picked up.
                    match boxes.iter().find(|b| b.0 == id) {
                        Some(&(_, b)) if a.is_players() => {
                            let yaw = self.list.iter().find(|c| c.id == id).map_or(0.0, |c| c.yaw);
                            a.stick_in(id, b, yaw)
                        }
                        _ => a.age = f32::INFINITY,
                    }
                }
                arrow::Flight::Stuck => {
                    if a.is_players() && roll() < crate::bow::SURVIVE {
                        a.recover = true;
                    }
                    events.push(Event::ArrowStuck { at: a.pos });
                }
                arrow::Flight::Flying => events.push(Event::Trail {
                    at: a.pos,
                    prev: a.prev,
                    rgb: if a.is_players() {
                        crate::bow::ARROWS
                            .get(usize::from(a.kind))
                            .unwrap_or(&crate::bow::FLINT_ARROW)
                            .trail
                    } else {
                        [0xEE, 0xE2, 0xCC]
                    },
                }),
                arrow::Flight::Riding => {
                    if let Some((id, _)) = a.on {
                        if let Some(c) = self.list.iter().find(|c| c.id == id) {
                            a.turn_with(c.yaw);
                        }
                    }
                }
                arrow::Flight::Resting | arrow::Flight::Dropped => {}
            }
        }
        self.rng = spawn::mix(self.rng);
        self.arrows.retain(|a| !a.done() && a.age.is_finite());
    }

    /// Living bodies that overlap push each other apart, a little each tick, so a crowd does not stand in one spot.
    fn separate(&mut self) {
        let n = self.list.len();
        for i in 0..n {
            for j in i + 1..n {
                let (a, b) = (&self.list[i], &self.list[j]);
                if !a.alive() || !b.alive() {
                    continue;
                }
                let (dx, dz) = (
                    b.body.feet[0] - a.body.feet[0],
                    b.body.feet[2] - a.body.feet[2],
                );
                let reach = a.body.half + b.body.half;
                let d2 = dx * dx + dz * dz;
                let tall =
                    (b.body.feet[1] - a.body.feet[1]).abs() < a.body.height.min(b.body.height);
                if d2 >= reach * reach || !tall {
                    continue;
                }
                let d = d2.sqrt();
                // Two bodies on the same spot part along a direction fixed by their ids.
                let (ux, uz) = if d > 1e-4 {
                    (dx / d, dz / d)
                } else {
                    let a = (a.id * 7 + b.id) as f32;
                    (a.cos(), a.sin())
                };
                let push = (reach - d) * 6.0;
                for (k, sign) in [(i, -1.0), (j, 1.0)] {
                    let v = &mut self.list[k].body.vel;
                    v[0] += ux * push * sign;
                    v[2] += uz * push * sign;
                }
            }
        }
    }

    /// Removes creatures too far from the player and herds with no members left.
    fn despawn(&mut self, s: &Senses) {
        let before = self.list.len();
        self.list
            .retain(|c| c.level_dist(s.player) <= despawn_range() || c.dying.is_some());
        if self.list.len() != before || !self.herds.is_empty() {
            let alive: Vec<u32> = self.list.iter().map(|c| c.id).collect();
            for h in &mut self.herds {
                h.members.retain(|id| alive.contains(id));
            }
            self.herds.retain(|h| !h.members.is_empty());
        }
        let clock = self.clock;
        self.rest.retain(|r| r.1 > clock);
        self.unfit.retain(|u| u.1 > clock);
    }

    /// Sets the farm pens of the place the player is in (an empty list for a place with none). A change clears the
    /// penned animals so the new set stocks fresh.
    pub fn set_pens(&mut self, pens: &[PenSpec]) {
        if self.pens == pens {
            return;
        }
        self.list.retain(|c| c.home.is_none());
        self.herds.retain(|h| h.slot.cell.0 < PEN_CELL);
        self.pens = pens.to_vec();
    }

    /// Whether any pens are set.
    pub fn has_pens(&self) -> bool {
        !self.pens.is_empty()
    }

    /// Stocks each pen near the player that has no animals alive in it. Each pen's herd is keyed by a cell no real
    /// herd cell can be (`PEN_CELL` plus its number).
    fn spawn_pens(&mut self, w: &mut impl World, s: &Senses) {
        for (n, pen) in self.pens.clone().iter().enumerate() {
            let cell = (PEN_CELL + n as i32, 0);
            if self.herds.iter().any(|h| h.slot.cell == cell) {
                continue;
            }
            let d = (pen.at[0] - s.player[0]).hypot(pen.at[1] - s.player[2]);
            if d > spawn_range() || self.list.len() >= hard_cap() {
                continue;
            }
            let mut members = Vec::new();
            let mut waiting = false;
            let mut i = 0u32;
            'stock: for &(kind, count) in &pen.animals {
                for _ in 0..count {
                    // A spiral of spots about the middle, so the animals start apart. Only the pen's own floor will do:
                    // a spot on the shade roof, the hay, the trough or in the pool is passed over for the next one.
                    while i < PEN_SPOTS {
                        let a = i as f32 * 2.4 + n as f32;
                        let r = (0.6 + 0.55 * (i as f32).sqrt()).min(pen.radius - 0.6);
                        i += 1;
                        let (fx, fz) = (pen.at[0] + a.cos() * r, pen.at[1] + a.sin() * r);
                        let Some(t) = w.top(fx.floor() as i32, fz.floor() as i32, pen.top + 3)
                        else {
                            waiting = true;
                            break 'stock;
                        };
                        if t != pen.top {
                            continue;
                        }
                        let id = self.next_id;
                        let mut c = Creature::new(
                            id,
                            kind,
                            [fx, t as f32 + 1.0, fz],
                            spawn::fleece(
                                &spawn::Slot {
                                    cell,
                                    at: [0, 0],
                                    size: 1,
                                    salt: spawn::mix(self.seed ^ n as u64),
                                },
                                members.len() as u8 + 1,
                            ),
                            self.seed ^ n as u64,
                        );
                        c.herd = Some(cell);
                        c.home = Some(pen.at);
                        c.body.on_ground = true;
                        if c.body.overlaps(w) {
                            continue;
                        }
                        self.next_id += 1;
                        members.push(id);
                        self.list.push(c);
                        break;
                    }
                }
            }
            if waiting {
                // Its ground is not loaded yet: drop what stood and look again next time.
                self.list.retain(|c| !members.contains(&c.id));
                continue;
            }
            if !members.is_empty() {
                self.herds.push(Herd {
                    slot: spawn::Slot {
                        cell,
                        at: [pen.at[0] as i32, pen.at[1] as i32],
                        size: members.len() as u8,
                        salt: 0,
                    },
                    members,
                });
            }
        }
    }

    /// Feeds creature `id` the material `key`. Returns what it gives, or None if it is not a farm animal, does not
    /// eat `key`, is still full, or is not alive. A sheep's fleece grows back at once (`Fed::Fleece`); a hen will
    /// lay (`Event::Laid`).
    pub fn feed(&mut self, id: u32, key: &str) -> Option<livestock::Produce> {
        let c = self.list.iter_mut().find(|c| c.id == id && c.alive())?;
        let row = livestock::of(c.kind)?;
        if row.feed != key || c.full > 0.0 {
            return None;
        }
        c.full = row.full_for;
        match row.produce {
            livestock::Produce::Fleece => c.shorn = false,
            livestock::Produce::Item { after, .. } => c.lay_in = after,
            livestock::Produce::Nothing => {}
        }
        Some(row.produce)
    }

    /// Looks for herd slots within `SPAWN_RANGE` that have no herd yet, and puts their sheep down.
    fn spawn_herds(&mut self, w: &mut impl World, s: &Senses) {
        let r = (spawn_range() / spawn::CELL as f32).ceil() as i32;
        let (pcx, pcz) = spawn::cell_of(s.player[0], s.player[2]);
        for cx in pcx - r..=pcx + r {
            for cz in pcz - r..=pcz + r {
                let cell = (cx, cz);
                if self.list.len() >= hard_cap() {
                    return;
                }
                if self.herds.iter().any(|h| h.slot.cell == cell)
                    || self.unfit.iter().any(|u| u.0 == cell)
                {
                    continue;
                }
                let Some(slot) = spawn::slot(self.seed, cell) else {
                    self.unfit.push((cell, f32::INFINITY));
                    continue;
                };
                let (x, z) = (slot.at[0] as f32 + 0.5, slot.at[1] as f32 + 0.5);
                let d = ((x - s.player[0]).powi(2) + (z - s.player[2]).powi(2)).sqrt();
                if d > spawn_range() {
                    continue;
                }
                match self.place_herd(w, &slot) {
                    Placed::Done => {}
                    // Not loaded yet: try again on the next look.
                    Placed::Waiting => {}
                    // Wrong ground: do not read the biome again for a while.
                    Placed::Unfit => self.unfit.push((cell, self.clock + 30.0)),
                }
            }
        }
    }

    fn place_herd(&mut self, w: &mut impl World, slot: &spawn::Slot) -> Placed {
        let [x, z] = slot.at;
        if ((x * x + z * z) as f32).sqrt() < PLAZA_CLEAR {
            return Placed::Unfit;
        }
        let Some(top) = w.surface(x, z) else {
            return Placed::Waiting;
        };
        let biome = w.biome(x, z);
        if top < SEA_TOP || !grassy(biome) {
            return Placed::Unfit;
        }
        let kind = species(slot, biome);
        if self.count(kind) >= cap_of(kind) {
            return Placed::Waiting;
        }
        let size = match kind {
            Kind::Hare => slot.size.min(2),
            Kind::Deer => slot.size.min(3),
            Kind::Fox => slot.size.min(2),
            Kind::Chicken => slot.size.min(4),
            Kind::Pig => slot.size.min(3),
            _ => slot.size,
        };
        let lost = self
            .rest
            .iter()
            .find(|r| r.0 == slot.cell)
            .map_or(0, |r| r.2);
        let mut members = Vec::new();
        for i in 0..size.saturating_sub(lost) {
            if self.count(kind) >= cap_of(kind) {
                break;
            }
            let o = spawn::offset(slot, i);
            let (fx, fz) = (x as f32 + 0.5 + o[0], z as f32 + 0.5 + o[1]);
            let Some(t) = w.top(fx.floor() as i32, fz.floor() as i32, top + 2) else {
                continue;
            };
            if t < SEA_TOP || (t - top).abs() > 3 {
                continue;
            }
            let id = self.next_id;
            self.next_id += 1;
            let mut c = Creature::new(
                id,
                kind,
                [fx, t as f32 + 1.0, fz],
                if kind == Kind::Fox {
                    fox_coat(slot, biome)
                } else {
                    spawn::fleece(slot, i)
                },
                self.seed ^ slot.salt,
            );
            c.herd = Some(slot.cell);
            c.body.on_ground = true;
            if c.body.overlaps(w) {
                continue;
            }
            members.push(id);
            self.list.push(c);
        }
        if members.is_empty() {
            return Placed::Unfit;
        }
        self.herds.push(Herd {
            slot: *slot,
            members,
        });
        Placed::Done
    }

    /// One try per hostile kind under its cap: a spot `HOSTILE_NEAR` to `HOSTILE_FAR` blocks from the player, at least
    /// `HOSTILE_CLEAR` from the origin, on dry loaded ground with room for the body. Open ground needs the night;
    /// a dark spot (a cave under the surface) takes any hour.
    fn spawn_hostiles(&mut self, w: &mut impl World, s: &Senses) {
        let night = s.daylight < NIGHT_LIGHT;
        for (kind, cap) in [(Kind::Zombie, ZOMBIE_CAP), (Kind::Skeleton, SKELETON_CAP)] {
            // The cap counts every one alive, not only those within `HOSTILE_COUNT_RANGE`: the ones that wander
            // out to the despawn range would otherwise make room for more, and the crowd would grow all night.
            if self.list.len() >= hard_cap() || self.count(kind) >= cap {
                continue;
            }
            let a = self.roll() * std::f32::consts::TAU;
            let r = HOSTILE_NEAR + self.roll() * (HOSTILE_FAR - HOSTILE_NEAR);
            let x = (s.player[0] + a.cos() * r).floor() as i32;
            let z = (s.player[2] + a.sin() * r).floor() as i32;
            if (((x * x + z * z) as f32).sqrt()) < HOSTILE_CLEAR {
                continue;
            }
            let Some(top) = w.surface(x, z) else {
                continue;
            };
            let open = w.open_sky(x, top + 1, z);
            let floor = if night && open && top >= SEA_TOP && !w.water(x, top + 1, z) {
                Some(top + 1)
            } else {
                // A cave below: the first floor with two clear cells over it, in the dark.
                (top - 40..top - 3).rev().find_map(|y| {
                    (w.solid(x, y, z)
                        && !w.solid(x, y + 1, z)
                        && !w.solid(x, y + 2, z)
                        && !w.water(x, y + 1, z)
                        && w.dark(x, y + 1, z))
                    .then_some(y + 1)
                })
            };
            let Some(feet_y) = floor else {
                continue;
            };
            let id = self.next_id;
            let mut c = Creature::new(
                id,
                kind,
                [x as f32 + 0.5, feet_y as f32, z as f32 + 0.5],
                Fleece::Cream,
                self.seed ^ spawn::mix(self.rng),
            );
            c.body.on_ground = true;
            c.set_level(level::roll(c.body.feet, self.seed));
            if c.body.overlaps(w) {
                continue;
            }
            self.next_id += 1;
            self.list.push(c);
        }
    }

    /// Puts a creature down at `feet` (a command, a capture). Returns its id, or None at the cap.
    pub fn summon(&mut self, kind: Kind, feet: [f32; 3], fleece: Fleece) -> Option<u32> {
        if self.list.len() >= hard_cap() {
            return None;
        }
        let id = self.next_id;
        self.next_id += 1;
        let mut c = Creature::new(id, kind, feet, fleece, self.seed);
        c.body.on_ground = true;
        c.set_level(level::roll(feet, self.seed));
        self.list.push(c);
        Some(id)
    }

    /// A level 1 zombie to practise on, at `feet`. It takes the place of an earlier one and does not burn in daylight.
    pub fn summon_practice(&mut self, feet: [f32; 3]) -> Option<u32> {
        self.list.retain(|c| !c.practice);
        let id = self.summon(Kind::Zombie, feet, Fleece::Cream)?;
        let c = self.list.iter_mut().find(|c| c.id == id)?;
        c.practice = true;
        c.set_level(level::MIN);
        Some(id)
    }

    /// Sets creature `id`'s level (a command, a capture, a test) and fills its health. False if there is none.
    pub fn set_level(&mut self, id: u32, lv: u8) -> bool {
        match self.list.iter_mut().find(|c| c.id == id) {
            Some(c) => {
                c.set_level(lv);
                true
            }
            None => false,
        }
    }

    /// Sets a creature's facing and what it is doing, for a capture's still scene.
    pub fn pose_for_capture(&mut self, id: u32, yaw: f32, grazing: bool, shorn: bool, hurt: f32) {
        if let Some(c) = self.list.iter_mut().find(|c| c.id == id) {
            c.yaw = yaw;
            c.shorn = shorn;
            c.graze = if grazing { 1.0 } else { 0.0 };
            c.mind = if grazing {
                Mind::Graze { t: 1e9 }
            } else {
                Mind::Idle { t: 1e9 }
            };
            if hurt > 0.0 {
                c.health = (c.max_health() - hurt).max(1.0);
                c.since_hit = 0.5;
            }
        }
    }

    /// Sets a hostile's facing and how far into its attack it is, for a capture's still scene: `alert` (arms up,
    /// bow out), `strike` 0 to 1 through a zombie's swing, `draw` 0 to 1 of a skeleton's bow.
    pub fn pose_hostile_for_capture(
        &mut self,
        id: u32,
        yaw: f32,
        alert: bool,
        strike: f32,
        draw: f32,
    ) {
        if let Some(c) = self.list.iter_mut().find(|c| c.id == id) {
            c.yaw = yaw;
            c.mind = if strike > 0.0 {
                Mind::Strike {
                    t: hostile::WINDUP * (1.0 - strike.clamp(0.0, 1.0)),
                }
            } else if alert && c.kind == Kind::Skeleton {
                Mind::Keep { side: 1.0, t: 1e9 }
            } else if alert {
                Mind::Hunt {
                    stuck: 0.0,
                    detour: 0.0,
                }
            } else {
                Mind::Idle { t: 1e9 }
            };
            c.draw = draw.clamp(0.0, 1.0) * hostile::DRAW;
            // A still shot shows the bar of a hit, not its red flash.
            c.flash = 0.0;
        }
    }

    /// Sets a creature mid-motion for a capture's still scene: `hurt` 0 to 1 of the flinch, `shot` 0 to 1 of the
    /// bow kick, `fleeing` (a sheep at a run, legs mid-stride), `dying` 0 to 1 through the fall.
    pub fn pose_motion_for_capture(
        &mut self,
        id: u32,
        hurt: f32,
        shot: f32,
        fleeing: bool,
        dying: f32,
    ) {
        if let Some(c) = self.list.iter_mut().find(|c| c.id == id) {
            c.since_hit = (1.0 - hurt.clamp(0.0, 1.0)) * FLINCH;
            c.since_shot = (1.0 - shot.clamp(0.0, 1.0)) * SHOT_KICK;
            c.flash = 0.0;
            if fleeing {
                let d = c.kind.def();
                c.mind = Mind::Flee {
                    t: 1e9,
                    from: [0.0, 0.0],
                };
                c.body.vel[0] = d.run;
                c.body.on_ground = true;
                c.phase = std::f32::consts::FRAC_PI_2;
            }
            if dying > 0.0 {
                c.dying = Some(dying.clamp(0.0, 1.0) * DEATH_TIME * 0.5);
            }
        }
    }

    /// An arrow shot from `at` toward `target`, already `flown` seconds into its flight (a capture's still scene).
    pub fn arrow_for_capture(&mut self, at: [f32; 3], target: [f32; 3], flown: f32) {
        if let Some(mut a) = arrow::Arrow::aimed(0, at, target, [0.0; 2]) {
            let t = flown.max(0.0);
            a.pos = [
                at[0] + a.vel[0] * t,
                at[1] + a.vel[1] * t - 0.5 * arrow::GRAVITY * t * t,
                at[2] + a.vel[2] * t,
            ];
            a.vel[1] -= arrow::GRAVITY * t;
            a.prev = a.pos;
            self.arrows.push(a);
        }
    }

    /// A player's arrow of the oak bow at 0-based draw `stage`, loosed from `at` along unit `dir` and already `flown`
    /// seconds into its flight (a capture's still scene). Returns the points along its path so far, for a trail.
    pub fn player_arrow_for_capture(
        &mut self,
        stage: usize,
        at: [f32; 3],
        dir: [f32; 3],
        flown: f32,
    ) -> Vec<[f32; 3]> {
        let shot = crate::bow::shot(
            &crate::bow::OAK_BOW,
            &crate::bow::FLINT_ARROW,
            stage,
            dir,
            [0.0; 2],
        );
        let mut a = arrow::Arrow::fired(shot, shot.damage, at, crate::bow::FLINT_ARROW.head);
        let mut path = vec![at];
        let t = flown.max(0.0);
        let g = shot.gravity;
        for i in 1..=12 {
            let u = t * i as f32 / 12.0;
            path.push([
                at[0] + shot.vel[0] * u,
                at[1] + shot.vel[1] * u - 0.5 * g * u * u,
                at[2] + shot.vel[2] * u,
            ]);
        }
        a.pos = *path.last().unwrap_or(&at);
        a.vel[1] -= g * t;
        a.prev = a.pos;
        self.arrows.push(a);
        path
    }

    /// A full-draw arrow of the oak bow loosed `since` seconds ago from the nocked arrow (`tail` and `head`, world
    /// blocks) toward the point 30 blocks down `dir` from `eye`, as the game's release does (a capture's still frame).
    pub fn release_arrow_for_capture(
        &mut self,
        tail: [f32; 3],
        head: [f32; 3],
        eye: [f32; 3],
        dir: [f32; 3],
        since: f32,
    ) {
        let mid = [
            (tail[0] + head[0]) * 0.5,
            (tail[1] + head[1]) * 0.5,
            (tail[2] + head[2]) * 0.5,
        ];
        let g = [
            eye[0] + dir[0] * 30.0 - mid[0],
            eye[1] + dir[1] * 30.0 - mid[1],
            eye[2] + dir[2] * 30.0 - mid[2],
        ];
        let n = (g[0] * g[0] + g[1] * g[1] + g[2] * g[2]).sqrt().max(1e-3);
        let aim = [g[0] / n, g[1] / n, g[2] / n];
        let shot = crate::bow::shot(
            &crate::bow::OAK_BOW,
            &crate::bow::FLINT_ARROW,
            2,
            aim,
            [0.0; 2],
        );
        let mut a = arrow::Arrow::fired(shot, shot.damage, mid, crate::bow::FLINT_ARROW.head)
            .leaving([head[0] - tail[0], head[1] - tail[1], head[2] - tail[2]]);
        let t = since.max(0.0);
        for i in 0..3 {
            a.pos[i] = mid[i] + shot.vel[i] * t;
        }
        a.pos[1] -= 0.5 * shot.gravity * t * t;
        a.vel[1] -= shot.gravity * t;
        a.prev = a.pos;
        a.age = t;
        self.arrows.push(a);
    }

    /// A player's arrow stuck in the ground at `at`, leaning along unit `dir`, waiting to be picked up (a capture).
    pub fn stuck_arrow_for_capture(&mut self, at: [f32; 3], dir: [f32; 3]) {
        let shot = crate::bow::shot(
            &crate::bow::OAK_BOW,
            &crate::bow::FLINT_ARROW,
            1,
            dir,
            [0.0; 2],
        );
        let mut a = arrow::Arrow::fired(shot, 0.0, at, crate::bow::FLINT_ARROW.head);
        a.stuck = true;
        a.recover = true;
        a.age = 1.0;
        self.arrows.push(a);
    }

    /// A player's arrow stuck in creature `id`, come in along unit `dir` at `lift` (0 feet to 1 head) and `side`
    /// (blocks across its body), as a capture shows it.
    pub fn arrow_in_creature_for_capture(&mut self, id: u32, dir: [f32; 3], lift: f32, side: f32) {
        let Some(b) = self.get(id).map(|c| c.body.bounds()) else {
            return;
        };
        let mid = [
            (b[0] + b[3]) * 0.5,
            b[1] + (b[4] - b[1]) * lift,
            (b[2] + b[5]) * 0.5,
        ];
        let across = [-dir[2], 0.0, dir[0]];
        let half = (b[3] - b[0]).max(b[5] - b[2]) * 0.5;
        let at = [
            mid[0] - dir[0] * half + across[0] * side,
            mid[1] - dir[1] * half,
            mid[2] - dir[2] * half + across[2] * side,
        ];
        let shot = crate::bow::shot(
            &crate::bow::OAK_BOW,
            &crate::bow::FLINT_ARROW,
            2,
            dir,
            [0.0; 2],
        );
        let mut a = arrow::Arrow::fired(shot, 0.0, at, crate::bow::FLINT_ARROW.head);
        let yaw = self.get(id).map_or(0.0, |c| c.yaw);
        a.stick_in(id, b, yaw);
        a.prev = a.pos;
        self.arrows.push(a);
    }

    /// The nearest living creature along the ray (origin, unit `dir`) within `max` blocks, and its distance.
    pub fn aim(&self, origin: [f32; 3], dir: [f32; 3], max: f32) -> Option<(u32, f32)> {
        self.list
            .iter()
            .filter(|c| c.alive())
            .filter_map(|c| {
                ray_box(origin, dir, c.hitbox())
                    .filter(|&t| t <= max)
                    .map(|t| (c.id, t))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// Living creatures whose middle is within `radius` of `at` and inside the cone of half-angle `cone` (radians)
    /// around the level direction `dir` (x, z); `cone` at PI or more takes every direction. Nearest first.
    pub fn around(&self, at: [f32; 3], dir: [f32; 2], radius: f32, cone: f32) -> Vec<u32> {
        let len = (dir[0] * dir[0] + dir[1] * dir[1]).sqrt().max(1e-5);
        let (fx, fz) = (dir[0] / len, dir[1] / len);
        let mut hits: Vec<(u32, f32)> = self
            .list
            .iter()
            .filter(|c| c.alive())
            .filter_map(|c| {
                let m = c.body.centre();
                let (dx, dy, dz) = (m[0] - at[0], m[1] - at[1], m[2] - at[2]);
                let d = (dx * dx + dy * dy + dz * dz).sqrt();
                let reach = radius + c.kind.def().hit_half;
                if d > reach {
                    return None;
                }
                let flat = (dx * dx + dz * dz).sqrt();
                if cone < std::f32::consts::PI && flat > c.kind.def().hit_half {
                    let cos = (dx * fx + dz * fz) / flat;
                    if cos < cone.cos() {
                        return None;
                    }
                }
                Some((c.id, d))
            })
            .collect();
        hits.sort_by(|a, b| a.1.total_cmp(&b.1));
        hits.into_iter().map(|h| h.0).collect()
    }

    /// Stops creature `id` thinking, walking and striking for `secs`: its swing or draw is lost.
    pub fn stun(&mut self, id: u32, secs: f32) {
        if let Some(c) = self.list.iter_mut().find(|c| c.id == id && c.alive()) {
            c.stagger = c.stagger.max(secs);
            c.mind = Mind::Idle { t: 0.0 };
            c.draw = 0.0;
            c.reload = c.reload.max(secs);
        }
    }

    /// Living creatures held still for more than `secs` yet: a perk's stun, not the short stagger of a plain hit.
    pub fn stunned(&self, secs: f32) -> usize {
        self.list
            .iter()
            .filter(|c| c.alive() && c.stagger > secs)
            .count()
    }

    /// Creatures that have lost health, the dying among them.
    pub fn wounded(&self) -> usize {
        self.list
            .iter()
            .filter(|c| c.health < c.max_health())
            .count()
    }

    /// Yanks the creature within `reach` of `at` toward `to`, stunning it for a moment. Answers whether one was caught.
    pub fn grapple(&mut self, at: [f32; 3], reach: f32, to: [f32; 3]) -> bool {
        let near = self.around(at, [1.0, 0.0], reach, std::f32::consts::PI);
        let Some(&id) = near.first() else {
            return false;
        };
        self.stun(id, 1.0);
        if let Some(c) = self.list.iter_mut().find(|c| c.id == id) {
            let dir = [to[0] - c.body.feet[0], to[2] - c.body.feet[2]];
            let far = (dir[0] * dir[0] + dir[1] * dir[1]).sqrt();
            c.body.knock(dir, (far * 2.2).min(16.0), 6.0);
        }
        true
    }

    /// The living creature of `kind` nearest `at`, within `radius`.
    pub fn nearest(&self, kind: Kind, at: [f32; 3], radius: f32) -> Option<u32> {
        self.list
            .iter()
            .filter(|c| c.kind == kind && c.alive())
            .map(|c| (c.id, c.level_dist(at)))
            .filter(|c| c.1 <= radius)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|c| c.0)
    }

    /// A hit of `amount` on creature `id` from a point `from` (the attacker's feet), pushing it `knock` blocks a
    /// second. Ignored (None) inside the creature's hit cooldown or when it is already dying.
    pub fn hit(
        &mut self,
        id: u32,
        amount: f32,
        from: [f32; 3],
        crit: bool,
        knock: f32,
    ) -> Option<Struck> {
        let i = self.list.iter().position(|c| c.id == id)?;
        let c = &mut self.list[i];
        if !c.alive() || c.cooldown > 0.0 {
            return None;
        }
        c.health -= amount;
        c.flash = FLASH;
        c.cooldown = HIT_COOLDOWN;
        c.since_hit = 0.0;
        c.stagger = match c.kind {
            Kind::Zombie => STAGGER_ZOMBIE,
            Kind::Skeleton => STAGGER_SKELETON,
            Kind::Sheep | Kind::Hare | Kind::Deer | Kind::Fox | Kind::Chicken | Kind::Pig => 0.0,
        };
        if knock > 0.0 {
            let dir = [c.body.feet[0] - from[0], c.body.feet[2] - from[2]];
            c.body.knock(dir, knock, 4.5);
        }
        // The number starts above the health bar, nudged sideways so quick hits do not stack.
        let side = (c.roll() - 0.5) * 0.6;
        let top = [
            c.body.feet[0] + side,
            c.body.feet[1] + c.body.height + 0.95,
            c.body.feet[2] - side,
        ];
        self.popups.push(Popup {
            at: top,
            amount,
            crit,
            age: 0.0,
        });
        let c = &mut self.list[i];
        let kind = c.kind;
        let at = c.body.centre();
        let rgb = match kind {
            Kind::Sheep => look::fleece_rgb(c.fleece),
            Kind::Zombie => [0x86, 0x9E, 0x76],
            Kind::Skeleton => [0xE8, 0xE0, 0xCE],
            Kind::Hare => [0xA8, 0x84, 0x60],
            Kind::Deer => [0x9C, 0x70, 0x52],
            Kind::Fox => [0xD0, 0x74, 0x3A],
            Kind::Chicken => [0xF0, 0xE8, 0xDA],
            Kind::Pig => [0xE8, 0xA8, 0xA4],
        };
        let killed = c.health <= 0.0;
        let mut wool = 0;
        let mut loot = drops::Loot::default();
        let lv = c.level;
        let scale = c.scale();
        if killed {
            c.dying = Some(0.0);
            c.health = 0.0;
            if kind == Kind::Sheep && !c.shorn {
                wool = 1 + (c.roll() < 0.5) as u32;
            }
            let kill = drops::Kill { kind, level: lv };
            loot = drops::roll(&kill, || c.roll());
            // Passive drops grow with level (a Lv. 1 kill draws nothing extra, so the old rolls are unchanged).
            if scale.drops != 1.0 {
                wool = drops::fortune_count(wool, scale.drops, || c.roll());
                loot = drops::fortune(&loot, scale.drops, || c.roll());
            }
            if let Some(cell) = c.herd {
                match self.rest.iter_mut().find(|r| r.0 == cell) {
                    Some(r) => {
                        r.1 = self.clock + REST_TIME;
                        r.2 = r.2.saturating_add(1);
                    }
                    None => self.rest.push((cell, self.clock + REST_TIME, 1)),
                }
            }
        } else if kind.hostile() {
            // A hit hostile turns on whoever hit it.
            match kind {
                Kind::Zombie if !matches!(c.mind, Mind::Hunt { .. } | Mind::Strike { .. }) => {
                    c.mind = Mind::Hunt {
                        stuck: 0.0,
                        detour: 0.0,
                    };
                }
                Kind::Skeleton if !matches!(c.mind, Mind::Keep { .. }) => {
                    c.mind = Mind::Keep { side: 1.0, t: 1.5 };
                }
                _ => {}
            }
        } else {
            c.mind = Mind::Flee {
                t: 4.0,
                from: [from[0], from[2]],
            };
            // The herd scatters too.
            if let Some(cell) = c.herd {
                let centre = c.body.feet;
                for o in self.list.iter_mut() {
                    if o.id != id
                        && o.alive()
                        && o.herd == Some(cell)
                        && o.level_dist(centre) < 10.0
                    {
                        o.mind = Mind::Flee {
                            t: 3.0,
                            from: [from[0], from[2]],
                        };
                    }
                }
            }
        }
        Some(Struck {
            kind,
            at,
            killed,
            wool,
            loot,
            level: lv,
            xp: if killed {
                (kind.def().xp as f32 * scale.xp).round() as u64
            } else {
                0
            },
            crit,
            rgb,
        })
    }

    /// Shears sheep `id`: returns the wool it gives (1 to 3), or None if it is not a sheep with a fleece.
    pub fn shear(&mut self, id: u32) -> Option<u32> {
        let c = self.list.iter_mut().find(|c| c.id == id)?;
        if c.kind != Kind::Sheep || c.shorn || !c.alive() {
            return None;
        }
        c.shorn = true;
        let n = 1 + (c.roll() * 3.0).min(2.99) as u32;
        Some(n)
    }

    /// Every creature as it should be drawn this frame.
    pub fn shown(&self) -> Vec<Shown> {
        let alpha = self.alpha();
        self.list
            .iter()
            .map(|c| {
                let d = c.kind.def();
                let (vx, vz) = (c.body.vel[0], c.body.vel[2]);
                let gait = Gait {
                    phase: c.phase,
                    speed: if c.body.on_ground {
                        (vx * vx + vz * vz).sqrt()
                    } else {
                        0.0
                    },
                    walk: d.walk * c.scale().speed,
                    graze: c.graze,
                    turn: c.turn,
                    airborne: !c.body.on_ground && !c.body.in_water && c.body.vel[1].abs() > 1.0,
                    dying: c.dying.map_or(0.0, |t| (t / (DEATH_TIME * 0.5)).min(1.0)),
                    time: self.clock + c.id as f32 * 1.7,
                    strike: match c.mind {
                        Mind::Strike { t } => (1.0 - t / hostile::WINDUP).clamp(0.0, 1.0),
                        _ => 0.0,
                    },
                    draw: (c.draw / hostile::DRAW).clamp(0.0, 1.0),
                    hurt: (1.0 - c.since_hit / FLINCH).clamp(0.0, 1.0),
                    shot: (1.0 - c.since_shot / SHOT_KICK).clamp(0.0, 1.0),
                    fleeing: matches!(c.mind, Mind::Flee { .. }),
                    seed: (c.id.wrapping_mul(2654435761) >> 8 & 0xFFFF) as f32 / 65536.0,
                    level: if c.kind.hostile() {
                        f32::from(c.level - level::MIN) / f32::from(level::MAX - level::MIN)
                    } else {
                        0.0
                    },
                    alert: matches!(
                        c.mind,
                        Mind::Hunt { .. } | Mind::Strike { .. } | Mind::Keep { .. }
                    ),
                };
                let aimed = self.aimed == Some(c.id) && c.alive();
                let bar = if c.since_hit < BAR_TIME || aimed {
                    let fade = if aimed {
                        1.0
                    } else {
                        ((BAR_TIME - c.since_hit) / 1.0).clamp(0.0, 1.0)
                    };
                    Some((fade, (c.health / c.max_health()).clamp(0.0, 1.0)))
                } else {
                    None
                };
                let bow = (c.kind == Kind::Skeleton && c.alive()).then(|| {
                    let full = crate::bow::OAK_BOW.stages[2].at;
                    ((c.draw / full).clamp(0.0, 1.0), c.draw > 0.02)
                });
                Shown {
                    bow,
                    id: c.id,
                    look: c.look(),
                    pose: look::pose(c.kind, c.yaw, &gait),
                    feet: c.body.shown(alpha),
                    flash: (c.flash / FLASH).clamp(0.0, 1.0),
                    bar,
                    health: c.health.max(0.0),
                    max: c.max_health(),
                    height: d.height,
                    level: Some(c.level),
                }
            })
            .collect()
    }
}

enum Placed {
    Done,
    Waiting,
    Unfit,
}

/// Most of `kind` alive at once.
pub fn cap_of(kind: Kind) -> usize {
    match kind {
        Kind::Hare => HARE_CAP,
        Kind::Deer => DEER_CAP,
        Kind::Fox => FOX_CAP,
        Kind::Chicken => CHICKEN_CAP,
        Kind::Pig => PIG_CAP,
        _ => SHEEP_CAP,
    }
}

/// What lives in a herd slot: a function of the slot's salt and the biome under it, so the same hillside holds the
/// same animals whichever way the player comes up to it. Open grass gives hares, forest and high ground deer.
pub fn species(slot: &spawn::Slot, biome: Biome) -> Kind {
    let roll = (spawn::mix(slot.salt ^ 0xDEE5_0BAD) % 100) as u32;
    let (deer, hare) = match biome {
        Biome::PineForest => (60, 10),
        Biome::Highland => (45, 15),
        Biome::Forest => (30, 15),
        Biome::Autumn => (30, 15),
        Biome::Steppe => (5, 40),
        Biome::Meadow => (0, 30),
        // Cool mixed wood: deer and hares, foxes below, a rare sheep. No farm flock in the maples.
        Biome::MapleSpruce => (45, 25),
        // Blossom uplands: hares and the odd deer, then flocks.
        Biome::Cherry => (10, 30),
        // Deep old woods: mostly deer.
        Biome::OldGrowth => (55, 5),
        _ => (0, 0),
    };
    if roll < deer {
        Kind::Deer
    } else if roll < deer + hare {
        Kind::Hare
    } else if fox_roll(slot) < fox_share(biome) {
        // Foxes take over some of the flock slots in wooded country; deer and hare slots stay as they were.
        Kind::Fox
    } else {
        // Farm animals take some of the remaining flock slots in the gentler country.
        let (pig, hen) = farm_share(biome);
        let farm = (spawn::mix(slot.salt ^ 0xFA23_0A11) % 100) as u32;
        if farm < pig {
            Kind::Pig
        } else if farm < pig + hen {
            Kind::Chicken
        } else {
            Kind::Sheep
        }
    }
}

/// Percent of a biome's remaining sheep slots that hold pigs, and that hold chickens.
fn farm_share(biome: Biome) -> (u32, u32) {
    match biome {
        Biome::Meadow => (20, 25),
        Biome::Forest => (20, 10),
        Biome::Autumn => (15, 10),
        Biome::MapleSpruce => (10, 5),
        Biome::PineForest => (5, 0),
        Biome::Steppe => (5, 15),
        _ => (0, 0),
    }
}

/// Percent of a biome's sheep slots that hold foxes instead: woods first, then the autumn and high country.
fn fox_share(biome: Biome) -> u32 {
    match biome {
        Biome::PineForest => 45,
        Biome::Forest => 40,
        Biome::Autumn => 40,
        Biome::Highland => 20,
        Biome::Steppe => 10,
        Biome::MapleSpruce => 60,
        Biome::Cherry => 15,
        Biome::OldGrowth => 30,
        _ => 0,
    }
}

/// A fox herd's coat: the maple woods get russet foxes; grey in the high and dry country, mostly red in the woods.
/// The whole herd matches.
fn fox_coat(slot: &spawn::Slot, biome: Biome) -> Fleece {
    if biome == Biome::MapleSpruce {
        return Fleece::Maple;
    }
    let grey = match biome {
        Biome::Highland | Biome::Steppe => 70,
        _ => 25,
    };
    if ((spawn::mix(slot.salt ^ 0x009E_F0C5) % 100) as u32) < grey {
        Fleece::Grey
    } else {
        Fleece::Cream
    }
}

fn fox_roll(slot: &spawn::Slot) -> u32 {
    (spawn::mix(slot.salt ^ 0xF0C5_7A11) % 100) as u32
}

/// Biomes with grass for a flock.
pub fn grassy(b: Biome) -> bool {
    matches!(
        b,
        Biome::Meadow
            | Biome::Forest
            | Biome::Autumn
            | Biome::Steppe
            | Biome::Highland
            | Biome::PineForest
            | Biome::MapleSpruce
            | Biome::Cherry
            | Biome::OldGrowth
    )
}

/// Turns `yaw` toward `want` by at most `step` radians, the short way round.
pub(crate) fn turn_toward(yaw: &mut f32, want: f32, step: f32) {
    use std::f32::consts::{PI, TAU};
    let d = (want - *yaw + PI).rem_euclid(TAU) - PI;
    *yaw += d.clamp(-step, step);
    *yaw = yaw.rem_euclid(TAU);
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod mob_solid_tests {
    use super::blocks_mobs;
    use crate::blocks::REGISTRY;
    use terrane_core::block::AIR;

    #[test]
    fn stairs_slabs_and_fences_are_solid_to_walkers_doors_are_not() {
        let id = |n: &str| REGISTRY.id_of(n).unwrap_or_else(|| panic!("{n}"));
        assert!(blocks_mobs(id("cobble"), AIR, false));
        assert!(blocks_mobs(id("cobble_slab"), AIR, false));
        let stair = crate::stairs::stair_id(
            0,
            crate::stairs::place_from_aim([0, 1, 0], 0.0, [1.0, 0.0, 0.0]),
        );
        assert!(blocks_mobs(stair, AIR, false));
        let fence = crate::carpentry::fence_id(0);
        assert!(blocks_mobs(fence, AIR, false));
        assert!(blocks_mobs(AIR, fence, true), "the cell over a fence");
        assert!(
            blocks_mobs(crate::doors::door_id(0, 0), AIR, false),
            "a zombie meets a shut door"
        );
        assert!(
            !blocks_mobs(crate::doors::door_id(0, 0), AIR, true),
            "a villager opens it"
        );
        assert!(!blocks_mobs(AIR, AIR, false));
    }
}
