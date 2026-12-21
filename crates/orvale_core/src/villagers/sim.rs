//! The villagers in the world: where they are, what they are doing, and the pose to draw. One fixed tick of
//! [`TICK`] seconds; poses are worked out between ticks for drawing.
//!
//! The village fills when the player comes within [`WAKE_RANGE`] of the plaza and empties past [`SLEEP_RANGE`]:
//! the same seed always gives the same people (names, trades, faces).
//!
//! What a villager does, most urgent first:
//! 1. **Flee**: a hostile within [`FEAR_RANGE`] it can see. It runs away along the line from the threat for a few
//!    seconds, arms up, then looks back over its shoulder.
//! 2. **Greet**: the player comes close (within [`GREET_RANGE`]) after a while apart: it turns, waves and murmurs a
//!    line (an [`Event::Murmur`] for the sound and the speech bubble).
//! 3. **Glance**: the player is within [`GLANCE_RANGE`]: the head follows them, the body turns if they linger.
//! 4. **Wander**: walk a path to a spot near its anchor, stand a while with a gesture, pick another spot.
use super::anim::{self, Act, Doing, Gesture, CHAT_TIME};
use super::look::{VillagerKey, FACES};
use super::path::{self, Cell};
use super::Job;
use crate::creatures::World;
use terrane_core::anim::Pose;
use terrane_core::entity::{Body, Drive};

/// Seconds per tick.
pub const TICK: f32 = 0.05;
/// The village fills when the player is this close to the plaza (blocks), and empties past `SLEEP_RANGE`.
pub const WAKE_RANGE: f32 = 96.0;
pub const SLEEP_RANGE: f32 = 128.0;
/// Hostiles this close make a villager run.
pub const FEAR_RANGE: f32 = 12.0;
/// The player this close draws a greeting, and this close a glance.
pub const GREET_RANGE: f32 = 4.5;
pub const GLANCE_RANGE: f32 = 9.0;
/// Seconds before the same villager greets the player again.
pub const GREET_AGAIN: f32 = 45.0;
/// How far a villager wanders from its anchor, blocks.
pub const ROAM: i32 = 12;
/// How far it wanders while still keeping close to home, blocks.
const ROAM_HOME: i32 = 3;
/// Seconds a filling village waits for its job blocks to load.
const HOME_WAIT: f32 = 6.0;
/// Daylight under this is night: villagers go to bed. Over `DAWN` they get up.
pub const DUSK: f32 = 0.28;
pub const DAWN: f32 = 0.38;
/// A sleeper wakes and runs when a hostile comes this close.
pub const WAKE_FEAR: f32 = 4.0;

/// Seconds a speech bubble shows, and how long a talk holds the villager.
pub const SPEECH_TIME: f32 = 4.5;
pub const TALK_TIME: f32 = 7.0;
/// How far the player can talk from (blocks).
pub const TALK_RANGE: f32 = 4.0;

/// Seconds a change of clothes takes.
pub const CHANGE_TIME: f32 = 0.9;
/// People in the village (one per bed, once beds are claimed).
pub const POPULATION: usize = 9;
/// The elder's id (the village's own people are 1 to `POPULATION`, Garden posts start at 100).
pub const ELDER_ID: u32 = 99;
/// The elder is stood back at their place once this far from it, in blocks.
const ELDER_STRAY: f32 = 3.0;
const HALF: f32 = 0.3;
const HEIGHT: f32 = 1.85;

/// What the villager says, for the sound and the bubble. The text is chosen by the game (`talk`), not here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line {
    Greet,
    Fright,
    Idle,
}

/// Something the app should play or show.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// A villager speaks a short line: a voice blip and a speech bubble over its head.
    Murmur {
        id: u32,
        at: [f32; 3],
        line: Line,
        job: Job,
    },
    /// A foot touched the ground.
    Step { at: [f32; 3] },
    /// A villager changed trade: a small puff of cloth-coloured dust at the middle of the spin.
    Puff { at: [f32; 3], rgb: [u8; 3] },
    /// A stroke of work at a job block: `at` is the top of the block, where the work throws things off.
    Work { id: u32, at: [f32; 3], job: Job },
    /// A villager swings the door in this cell: open on the way through, shut again once past.
    Door { cell: Cell },
    /// A Grower's stroke at a crop: the crop above tilled cell `cell` is cut and resown if it is ripe. The app rolls
    /// the crop's normal loot and hands it to villager `id` (`Villagers::give`).
    Reap { id: u32, cell: Cell },
    /// A Grower re-tills the bare ground in `cell` (a gap in a crop row) and sows it: the world checks the ground, the
    /// water and the neighbours, then sets wet tilled dirt and a sprout of the neighbours' crop.
    Till { id: u32, cell: Cell },
    /// A Grower spends a bone meal on the unripe crop at `cell`.
    Fertilize { id: u32, cell: Cell },
    /// A Grower emptied its hands into the barrel at `cell` (`Villagers::take_hand` gives what it carried).
    Deposit { id: u32, cell: Cell },
}

/// What the villagers know this frame.
#[derive(Clone, Debug, Default)]
pub struct Senses {
    pub player: [f32; 3],
    /// Plaza centre (x, z): the village's anchor.
    pub plaza: [f32; 2],
    /// Feet of hostiles near the village.
    pub threats: Vec<[f32; 3]>,
    /// 0 night to 1 day.
    pub daylight: f32,
    /// The player can be greeted (playing, not in a menu or capture).
    pub social: bool,
    /// Every job block near the village this frame: its cell and the trade it serves (`jobs::job_for_block`). A
    /// claim whose block is no longer here is dropped.
    pub stations: Vec<(Cell, Job)>,
    /// Every bed head near the village: its cell and the step (x, z) from foot to head.
    pub beds: Vec<(Cell, [i32; 2])>,
    /// The village has houses with job blocks that may still be loading: an empty `stations` waits a moment
    /// (`HOME_WAIT`) before filling the village without them.
    pub expect_homes: bool,
    /// Every crop block near the village: its cell and whether it is ripe (`sites::crops_near`).
    pub crops: Vec<(Cell, bool)>,
    /// Every barrel near the village (`sites::barrels_near`): where a Grower puts its harvest.
    pub barrels: Vec<Cell>,
    /// Bare cells in crop rows (`sites::gaps_near`): where a Grower tills and sows.
    pub gaps: Vec<Cell>,
}

#[derive(Clone, Debug)]
enum Mind {
    /// Standing, maybe with a gesture, for `left` seconds.
    Idle {
        left: f32,
        gesture: Option<(Gesture, f32)>,
    },
    /// Walking a path; `at` is the next waypoint.
    Walk {
        path: Vec<Cell>,
        at: usize,
        stuck: f32,
    },
    /// Waving at the player.
    Wave { t: f32 },
    /// Running from a threat for `left` seconds.
    Flee { from: [f32; 3], left: f32 },
    /// Changing clothes for a new trade: a quick spin, the outfit swaps at the middle with a puff.
    Change { t: f32, to: Job, swapped: bool },
    /// Working at the claimed block for `left` seconds.
    Work { left: f32, beat: f32 },
    /// Asleep in its bed.
    Sleep,
    /// Talking with the player for `left` seconds.
    Talk { left: f32 },
}

impl Mind {
    fn name(&self) -> &'static str {
        match self {
            Mind::Idle { .. } => "idle",
            Mind::Walk { .. } => "walk",
            Mind::Wave { .. } => "wave",
            Mind::Flee { .. } => "flee",
            Mind::Change { .. } => "change",
            Mind::Work { .. } => "work",
            Mind::Sleep => "sleep",
            Mind::Talk { .. } => "talk",
        }
    }
}

/// One villager.
#[derive(Clone, Debug)]
pub struct Villager {
    pub id: u32,
    pub key: VillagerKey,
    pub name: String,
    pub body: Body,
    facing: f32,
    phase: f32,
    time: f32,
    seed: f32,
    mind: Mind,
    /// Where it wanders round (the plaza, later its workplace).
    pub anchor: [f32; 3],
    /// Head turn and tilt, eased toward what it looks at.
    look: [f32; 2],
    /// Seconds since it last greeted the player.
    since_greet: f32,
    /// Seconds the player has been in glance range (it turns its body after a while).
    watched: f32,
    startle: f32,
    rng: u32,
    /// The job block this villager holds: no other villager may claim it.
    pub claim: Option<Cell>,
    /// Seconds left of keeping close to home after the village fills: they potter round their house first, then
    /// range as far as anyone (`ROAM`).
    homebody: f32,
    /// A Grower out in the fields: the ground cell it stands at and what it does there (`TEND_REAP`, `TEND_TILL`,
    /// `TEND_MEAL`).
    tend: Option<(Cell, u8)>,
    /// What a Grower carries from the field: item key and count, at most `HAND` items in all.
    pub hand: Vec<(&'static str, u32)>,
    /// Bone meal a Grower carries, taken from its barrel (`Villagers::give_meal`); the hands' 16 items are only harvest.
    pub meal: u32,
    /// Walks to a field cell that found no path (for a script's log; the cell is left alone a while).
    tend_fail: u32,
    /// What the last failed walk to a field cell looked like (for a script's log).
    fail_note: String,
    /// The barrel a Grower is walking to with its hands full (or the round done).
    deposit: Option<Cell>,
    /// Crop cells it cut lately and the seconds before it looks at them again (the sprout that replaced a crop may
    /// still read ripe for a moment).
    cut: Vec<(Cell, f32)>,
    /// Seconds until a Wanderer looks for a free block again.
    seek: f32,
    /// The bed this villager sleeps in (head cell, foot-to-head step): no other villager may claim it.
    pub bed: Option<(Cell, [i32; 2])>,
    /// Seconds until it tries again to get home or under a roof at night.
    home_seek: f32,
    /// A roofed spot to stand at night when it has no bed.
    shelter: Option<Cell>,
    /// What it is saying (shown in a bubble) and seconds left to show it.
    pub speech: Option<(String, f32)>,
    /// The next topic when the player talks to it, and how many lines it has said (to vary them).
    topic: super::talk::Topic,
    said: u32,
    /// Tries to reach its claimed block that ended short of it; at `GIVE_UP` the claim is dropped and the block shunned.
    pub tries: u8,
    /// Blocks it could not reach, and seconds before it may try them again.
    shunned: Vec<(Cell, f32)>,
    /// Trades the player has made with it (Familiar at `trade::FAMILIAR`), uses left per offer, and seconds worked
    /// since the last restock.
    pub trades_done: u32,
    stock: Vec<u8>,
    worked: f32,
    /// Doors it opened and must shut behind it: the cell and the shape the door took when it opened.
    opened: Vec<(Cell, usize)>,
    /// How it spends idle time (`garden::Temper`): the village roams; Garden folk stand still or potter.
    pub temper: super::garden::Temper,
    /// The way a still villager turns back to when nobody holds its eye.
    rest_facing: Option<f32>,
    /// While chatting with a neighbour: the way to face them (radians), and who (its id).
    chat: Option<(f32, u32)>,
    /// Garden role, by post index (`garden::POSTS`).
    pub post: Option<usize>,
    /// The village elder (`garden::ELDER`), who stands in the home village on top of its own people.
    pub elder: bool,
    /// A crop quest the player has taken from it, how many times it was handed in, and how far its story is told.
    pub quest_taken: bool,
    pub quests_done: u32,
    pub story: usize,
    /// Whether its kept bond (`bond::Bonds`) has been applied yet.
    pub bonded: bool,
}

impl Villager {
    /// How well it knows the player (`bond::Level`).
    pub fn level(&self) -> super::bond::Level {
        super::bond::Level::from_points(self.quests_done * 3 + self.trades_done)
    }

    /// Familiar: enough trades, or a friendship deep enough, to open its deeper offers.
    pub fn familiar(&self) -> bool {
        self.trades_done >= super::trade::FAMILIAR || self.level() >= super::bond::Level::Friend
    }
}

/// One villager's offers as the trade menu shows them (`Villagers::trade_view`).
#[derive(Clone, Debug, PartialEq)]
pub struct TradeView {
    pub id: u32,
    pub name: String,
    pub key: VillagerKey,
    pub trades_done: u32,
    /// The villager keeps the Garden market stall: the menu shows "Market stall", not the job's name.
    pub stall: bool,
    pub offers: Vec<super::trade::Shown>,
}

/// All the village's people.
#[derive(Default)]
pub struct Villagers {
    pub seed: u64,
    pub list: Vec<Villager>,
    acc: f32,
    events: Vec<Event>,
    /// Seconds spent waiting for the village's job blocks to load before filling it anyway.
    waited: f32,
    /// Fixed posts (the Garden): when set, these people stand there instead of the village filling from job blocks.
    pub posts: Vec<super::garden::Post>,
    /// Quest and story progress by post, kept while the people are unloaded (walking away and back).
    kept: Vec<(usize, bool, u32, usize)>,
    /// The posts stand in the home world, so their ground is the world's own, not the Garden's layout.
    home_posts: bool,
    /// Where the home village's elder was stood.
    elder_spot: Option<[f32; 3]>,
}

/// One villager as drawn this frame.
#[derive(Clone, Debug)]
pub struct Shown {
    pub id: u32,
    pub key: VillagerKey,
    pub pose: Pose,
    pub feet: [f32; 3],
    pub name: String,
    pub job: Job,
    /// A speech bubble: the words and 0 to 1 of how far through showing them it is.
    pub speech: Option<(String, f32)>,
}

fn hash(a: u64, b: u64) -> u32 {
    let mut h = a.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ b.wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    h ^= h >> 31;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    (h ^ (h >> 29)) as u32
}

fn next(r: &mut u32) -> f32 {
    *r ^= *r << 13;
    *r ^= *r >> 17;
    *r ^= *r << 5;
    (*r >> 8) as f32 / (1u32 << 24) as f32
}

/// A villager's name from the seed: two soft syllables, Orvale-sounding.
pub fn name_for(seed: u64, i: u32) -> String {
    const A: [&str; 16] = [
        "Ma", "Ber", "Ol", "Wen", "Tam", "Ri", "Hal", "Ed", "Sor", "Ny", "Cal", "Fen", "Isa",
        "Gar", "Lo", "Ann",
    ];
    const B: [&str; 16] = [
        "ra", "wick", "ric", "dle", "sin", "na", "dra", "mund", "el", "wyn", "lie", "ton", "bel",
        "eth", "ver", "ett",
    ];
    let h = hash(seed, 0x7A3E + i as u64);
    let mut n = String::from(A[(h & 15) as usize]);
    n.push_str(B[((h >> 4) & 15) as usize]);
    n
}

fn angle_to(a: f32, b: f32) -> f32 {
    (b - a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}

fn flat(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

impl Villagers {
    pub fn new(seed: u64) -> Villagers {
        Villagers {
            seed,
            ..Default::default()
        }
    }

    /// The Garden's people at their fixed posts.
    pub fn at_posts(seed: u64, posts: &[super::garden::Post]) -> Villagers {
        Villagers {
            seed,
            posts: posts.to_vec(),
            ..Default::default()
        }
    }

    /// Fills the fixed posts once every post's ground has loaded. Each stands on the nearest standable cell to its
    /// column, facing its way, with its trade already on.
    fn populate_posts(&mut self, w: &mut impl World) {
        let mut cells = Vec::new();
        for p in &self.posts {
            let found = (0..9).find_map(|k: i32| {
                let (dx, dz) = [
                    (0, 0),
                    (1, 0),
                    (-1, 0),
                    (0, 1),
                    (0, -1),
                    (2, 0),
                    (-2, 0),
                    (0, 2),
                    (0, -2),
                ][k as usize];
                let (x, z) = (p.at[0] + dx, p.at[1] + dz);
                let top = if self.home_posts {
                    w.surface(x, z)?
                } else {
                    post_ground(w, x, z)?
                };
                path::settle(w, [x, top + 1, z])
            });
            match found {
                Some(c) => cells.push(c),
                None => return,
            }
        }
        for (i, (p, c)) in self.posts.clone().iter().zip(cells).enumerate() {
            let h = hash(self.seed, 0x6A + i as u64);
            let feet = [c[0] as f32 + 0.5, c[1] as f32, c[2] as f32 + 0.5];
            let kept = self.kept.iter().find(|k| k.0 == i).copied();
            let home = own_home(p.name);
            self.list.push(Villager {
                id: 100 + i as u32,
                key: VillagerKey {
                    job: p.job,
                    face: ((h >> 16) as usize % FACES.len()) as u8,
                },
                name: p.name.to_string(),
                body: Body::new(feet, HALF, HEIGHT),
                facing: p.facing,
                phase: 0.0,
                time: 0.0,
                seed: ((h >> 24) & 255) as f32 / 255.0,
                mind: Mind::Idle {
                    left: 2.0 + (h % 5) as f32,
                    gesture: None,
                },
                anchor: home.map_or(feet, |h| cell_centre(h.0)),
                look: [0.0, 0.0],
                since_greet: GREET_AGAIN,
                watched: 0.0,
                startle: 0.0,
                rng: h | 1,
                // A villager with its own house holds that job block and bed from the start (`garden::HOMES`).
                claim: home.map(|h| h.0),
                tend: None,
                hand: Vec::new(),
                meal: 0,
                tend_fail: 0,
                fail_note: String::new(),
                deposit: None,
                cut: Vec::new(),
                seek: 1.0e9,
                bed: home.map(|h| h.1),
                // Potterers keep to a few blocks of their post for good.
                homebody: f32::MAX,
                home_seek: 0.0,
                shelter: None,
                opened: Vec::new(),
                tries: 0,
                trades_done: 0,
                stock: Vec::new(),
                worked: 0.0,
                shunned: Vec::new(),
                speech: None,
                topic: super::talk::Topic::Hello,
                said: 0,
                temper: p.temper,
                rest_facing: Some(p.facing),
                chat: None,
                post: Some(i),
                elder: false,
                quest_taken: kept.is_some_and(|k| k.1),
                quests_done: kept.map_or(0, |k| k.2),
                story: kept.map_or(0, |k| k.3),
                bonded: false,
            });
        }
    }

    /// Stands the elder at `at` in the home village, once the village is filled and the ground there is loaded.
    pub fn ensure_elder(&mut self, w: &mut impl World, at: [i32; 2]) {
        if self.list.is_empty() || !self.posts.is_empty() {
            return;
        }
        // Pushed or walked far from where they stood: stand them there again.
        let spot = self.elder_spot;
        let strayed = |v: &Villager| {
            v.elder
                && !matches!(v.mind, Mind::Talk { .. })
                && spot.is_some_and(|p| flat(p, v.body.feet) > ELDER_STRAY)
        };
        self.list.retain(|v| !strayed(v));
        if self.list.iter().any(|v| v.elder) {
            return;
        }
        let mut one = Villagers::at_posts(self.seed, &[super::garden::ELDER]);
        one.posts[0].at = at;
        one.home_posts = true;
        one.populate_posts(w);
        if let Some(mut v) = one.list.pop() {
            v.id = ELDER_ID;
            v.post = None;
            v.elder = true;
            self.elder_spot = Some(v.body.feet);
            self.list.push(v);
        }
    }

    /// What the Garden's people want from the player right now, by post: for each post that gives a crop quest, whether
    /// it is taken. Counts people who are away (unloaded) as well as those standing there.
    pub fn quest_states(&self) -> Vec<(usize, bool)> {
        let mut out: Vec<(usize, bool)> = self.kept.iter().map(|k| (k.0, k.1)).collect();
        for v in &self.list {
            if let Some(p) = v.post {
                out.retain(|o| o.0 != p);
                out.push((p, v.quest_taken));
            }
        }
        out
    }

    /// The highlight families of the quests that are taken (the ripe crop of each, in the quest's colour).
    pub fn quest_highlights(&self) -> Vec<(crate::highlight::Family, [u8; 3])> {
        let mut out = Vec::new();
        for (p, taken) in self.quest_states() {
            if !taken {
                continue;
            }
            if let Some(super::garden::Role::Quest(q)) = self.posts.get(p).map(|p| p.role) {
                out.extend(q.highlights());
            }
        }
        out
    }

    /// Keeps a Garden villager's quest and story state (also kept across the people unloading).
    pub fn set_progress(&mut self, id: u32, taken: bool, done: u32, story: usize) {
        if let Some(v) = self.list.iter_mut().find(|v| v.id == id) {
            v.quest_taken = taken;
            v.quests_done = done;
            v.story = story;
        }
    }

    /// The key a villager is kept under in `bond::Bonds`: a Garden post's name, else "name/trade".
    fn bond_key(&self, v: &Villager) -> String {
        match v.post {
            Some(_) => v.name.clone(),
            None => format!("{}/{}", v.name, v.key.job.name()),
        }
    }

    /// Everyone's current bonds (merged over `old`, so people who are away keep theirs).
    pub fn bonds(&self, old: &super::bond::Bonds) -> super::bond::Bonds {
        let mut out = old.clone();
        for v in self.list.iter().filter(|v| v.bonded) {
            out.map.insert(
                self.bond_key(v),
                super::bond::Bond {
                    taken: v.quest_taken,
                    done: v.quests_done,
                    story: v.story,
                    trades: v.trades_done,
                },
            );
        }
        out
    }

    /// Gives each newly arrived villager the bond kept for it. Call every frame; it only touches new people.
    pub fn apply_bonds(&mut self, kept: &super::bond::Bonds) {
        let keys: Vec<(usize, String)> = self
            .list
            .iter()
            .enumerate()
            .filter(|(_, v)| !v.bonded)
            .map(|(i, v)| (i, self.bond_key(v)))
            .collect();
        for (i, k) in keys {
            let v = &mut self.list[i];
            if let Some(b) = kept.map.get(&k) {
                v.quest_taken = b.taken;
                v.quests_done = b.done;
                v.story = b.story;
                v.trades_done = b.trades;
            }
            v.bonded = true;
        }
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    pub fn clear(&mut self) {
        self.list.clear();
    }

    /// Fills the village. Each person starts at home: beside one of the village's job blocks (nearest the plaza
    /// first), with that trade already taken and the nearest free bed as theirs. Only when there are fewer blocks
    /// than people does someone start on a ring round the cairn as a Wanderer.
    fn populate(&mut self, w: &mut impl World, s: &Senses) {
        let plaza = s.plaza;
        let mut homes: Vec<(Cell, Job)> = s.stations.clone();
        homes.sort_by_key(|(c, _)| {
            let (dx, dz) = (c[0] as f32 + 0.5 - plaza[0], c[2] as f32 + 0.5 - plaza[1]);
            ((dx * dx + dz * dz) as i64, c[0], c[2], c[1])
        });
        let mut beds_taken: Vec<Cell> = Vec::new();
        for i in 0..POPULATION as u32 {
            let h = hash(self.seed, 0x51 + i as u64);
            let a = (i as f32 + (h & 255) as f32 / 255.0 * 0.6) / POPULATION as f32
                * std::f32::consts::TAU;
            let home = homes.get(i as usize).copied();
            // Beside the job block, on a cell one can stand on (indoors, under its roof); else the plaza ring.
            let at_home = home.and_then(|(c, _)| {
                [
                    [1, 0],
                    [-1, 0],
                    [0, 1],
                    [0, -1],
                    [1, 1],
                    [-1, -1],
                    [1, -1],
                    [-1, 1],
                ]
                .iter()
                .find_map(|d| path::settle(w, [c[0] + d[0], c[1], c[2] + d[1]]))
            });
            let c = match at_home {
                Some(c) => c,
                None => {
                    let r = 5.0 + ((h >> 8) & 255) as f32 / 255.0 * 6.0;
                    let (x, z) = (
                        (plaza[0] + a.cos() * r).floor() as i32,
                        (plaza[1] + a.sin() * r).floor() as i32,
                    );
                    let Some(top) = w.surface(x, z) else {
                        continue;
                    };
                    let Some(c) = path::settle(w, [x, top + 1, z]) else {
                        continue;
                    };
                    c
                }
            };
            let home = home.filter(|_| at_home.is_some());
            let feet = [c[0] as f32 + 0.5, c[1] as f32, c[2] as f32 + 0.5];
            let job = home.map_or(Job::Wanderer, |(_, j)| j);
            // Their bed: the nearest one not yet given out, within a house's reach of the job block.
            let bed = home.and_then(|(hc, _)| {
                s.beds
                    .iter()
                    .filter(|(b, _)| !beds_taken.contains(b))
                    .filter(|(b, _)| flat(cell_centre(*b), cell_centre(hc)) < 12.0)
                    .min_by_key(|(b, _)| {
                        ((b[0] - hc[0]).pow(2) + (b[2] - hc[2]).pow(2), b[0], b[2])
                    })
                    .copied()
            });
            if let Some((b, _)) = bed {
                beds_taken.push(b);
            }
            let anchor = home.map_or([plaza[0], feet[1], plaza[1]], |(hc, _)| cell_centre(hc));
            let key = VillagerKey {
                job,
                face: ((h >> 16) as usize % FACES.len()) as u8,
            };
            self.list.push(Villager {
                id: i + 1,
                key,
                name: name_for(self.seed, i),
                body: Body::new(feet, HALF, HEIGHT),
                facing: a + std::f32::consts::PI,
                phase: 0.0,
                time: 0.0,
                seed: ((h >> 24) & 255) as f32 / 255.0,
                mind: Mind::Idle {
                    left: 1.0 + (h % 5) as f32,
                    gesture: None,
                },
                anchor,
                look: [0.0, 0.0],
                since_greet: GREET_AGAIN,
                watched: 0.0,
                startle: 0.0,
                rng: h | 1,
                claim: home.map(|(c, _)| c),
                tend: None,
                hand: Vec::new(),
                meal: 0,
                tend_fail: 0,
                fail_note: String::new(),
                deposit: None,
                cut: Vec::new(),
                seek: 1.0 + (h % 7) as f32,
                bed,
                homebody: 40.0 + (h % 80) as f32,
                home_seek: 0.0,
                shelter: None,
                opened: Vec::new(),
                tries: 0,
                trades_done: 0,
                stock: Vec::new(),
                worked: 0.0,
                shunned: Vec::new(),
                speech: None,
                topic: super::talk::Topic::Hello,
                said: 0,
                temper: super::garden::Temper::Roam,
                rest_facing: None,
                chat: None,
                post: None,
                elder: false,
                quest_taken: false,
                quests_done: 0,
                story: 0,
                bonded: false,
            });
        }
    }

    /// Steps the village by `dt` seconds. Returns the events of this frame.
    pub fn update(&mut self, w: &mut impl World, s: &Senses, dt: f32) -> Vec<Event> {
        let near = flat(s.player, [s.plaza[0], s.player[1], s.plaza[1]]);
        if self.list.is_empty() && !self.posts.is_empty() {
            if near < WAKE_RANGE {
                self.populate_posts(w);
            }
        } else if self.list.is_empty() && near < WAKE_RANGE {
            // Wait a little for the houses' job blocks to load, so everyone starts at home with their trade.
            self.waited += dt;
            if !s.expect_homes || !s.stations.is_empty() || self.waited > HOME_WAIT {
                self.populate(w, s);
                self.waited = 0.0;
            }
        } else if !self.list.is_empty() && near > SLEEP_RANGE {
            self.kept = self
                .list
                .iter()
                .filter_map(|v| Some((v.post?, v.quest_taken, v.quests_done, v.story)))
                .collect();
            self.list.clear();
        }
        self.acc = (self.acc + dt).min(TICK * 6.0);
        while self.acc >= TICK {
            self.acc -= TICK;
            self.claims(w, s);
            for i in 0..self.list.len() {
                let mut v = self.list[i].clone();
                think(&mut v, w, s, &mut self.events);
                move_body(&mut v, w, &mut self.events);
                self.list[i] = v;
            }
            separate(&mut self.list);
            pair_chats(&mut self.list);
        }
        std::mem::take(&mut self.events)
    }

    /// Claims and lost claims, once a tick. A claim whose block is gone starts a change back to Wanderer. A Wanderer
    /// that is due to look picks the nearest free block within `CLAIM_RANGE` it has a path to and walks there; it
    /// takes the trade on arrival (`think`).
    fn claims(&mut self, w: &mut impl World, s: &Senses) {
        for i in 0..self.list.len() {
            // A Garden villager keeps its own house's block even while the chunk is not noted (or after a break).
            let lost = self.list[i].post.is_none()
                && self.list[i].claim.is_some_and(|c| {
                    !s.stations
                        .iter()
                        .any(|(sc, j)| *sc == c && Some(*j) == job_at(&self.list[i], s, c))
                });
            let v = &mut self.list[i];
            if lost {
                v.claim = None;
                if v.key.job != Job::Wanderer && !matches!(v.mind, Mind::Change { .. }) {
                    v.mind = Mind::Change {
                        t: 0.0,
                        to: Job::Wanderer,
                        swapped: false,
                    };
                }
                v.anchor = [s.plaza[0], v.anchor[1], s.plaza[1]];
                v.seek = 4.0;
            }
        }
        // Beds: a claim whose bed is gone is dropped (a sleeper gets up); at night a villager with no bed takes the
        // nearest free one.
        for i in 0..self.list.len() {
            // A Garden villager's own bed is fixed by its house: the Garden's senses hold no beds.
            let gone = self.list[i].post.is_none()
                && self.list[i]
                    .bed
                    .is_some_and(|(c, _)| !s.beds.iter().any(|(b, _)| *b == c));
            if gone {
                let v = &mut self.list[i];
                v.bed = None;
                if matches!(v.mind, Mind::Sleep) {
                    wake(v, w);
                }
            }
        }
        if s.daylight < DUSK {
            for i in 0..self.list.len() {
                if self.list[i].bed.is_some() || self.list[i].post.is_some() {
                    continue;
                }
                let feet = self.list[i].body.feet;
                let taken: Vec<Cell> = self
                    .list
                    .iter()
                    .filter_map(|v| v.bed.map(|b| b.0))
                    .collect();
                let best = s
                    .beds
                    .iter()
                    .filter(|(c, _)| !taken.contains(c))
                    .filter(|(c, _)| flat(cell_centre(*c), feet) < CLAIM_RANGE + 8.0)
                    .min_by(|a, b| {
                        flat(cell_centre(a.0), feet).total_cmp(&flat(cell_centre(b.0), feet))
                    })
                    .copied();
                if let Some(b) = best {
                    self.list[i].bed = Some(b);
                    self.list[i].home_seek = 0.0;
                }
            }
        }
        for i in 0..self.list.len() {
            if self.list[i].claim.is_some()
                || self.list[i].post.is_some()
                || self.list[i].key.job != Job::Wanderer
                || s.daylight < DUSK
            {
                continue;
            }
            if matches!(
                self.list[i].mind,
                Mind::Flee { .. } | Mind::Change { .. } | Mind::Wave { .. }
            ) {
                continue;
            }
            self.list[i].shunned.retain_mut(|(_, t)| {
                *t -= TICK;
                *t > 0.0
            });
            self.list[i].seek -= TICK;
            if self.list[i].seek > 0.0 {
                continue;
            }
            self.list[i].seek = 6.0;
            let feet = self.list[i].body.feet;
            let taken: Vec<Cell> = self.list.iter().filter_map(|v| v.claim).collect();
            // The free Wanderers' feet: a block goes to the nearest of them, not to whoever looked first.
            let seekers: Vec<(u32, [f32; 3])> = self
                .list
                .iter()
                .filter(|v| v.claim.is_none() && v.key.job == Job::Wanderer)
                .map(|v| (v.id, v.body.feet))
                .collect();
            let me = self.list[i].id;
            let shunned: Vec<Cell> = self.list[i].shunned.iter().map(|(c, _)| *c).collect();
            let mut free: Vec<(Cell, Job)> = s
                .stations
                .iter()
                .copied()
                .filter(|(c, _)| !taken.contains(c) && !shunned.contains(c))
                .filter(|(c, _)| flat(cell_centre(*c), feet) < CLAIM_RANGE)
                .filter(|(c, _)| {
                    let mine = flat(cell_centre(*c), feet);
                    !seekers
                        .iter()
                        .any(|(id, f)| *id != me && flat(cell_centre(*c), *f) + 1.0 < mine)
                })
                .collect();
            free.sort_by(|a, b| {
                flat(cell_centre(a.0), feet).total_cmp(&flat(cell_centre(b.0), feet))
            });
            for (c, _) in free.into_iter().take(3) {
                let v = &mut self.list[i];
                if walk_to(v, w, c, 1) {
                    v.tries = 0;
                    v.claim = Some(c);
                    v.anchor = cell_centre(c);
                    break;
                }
            }
        }
    }

    /// The player talks to villager `id` (a right-click on it): it stops, turns to the player and answers on its next
    /// topic. Returns the answer, or None when it is asleep, frightened or too far.
    pub fn talk_to(&mut self, id: u32, player: [f32; 3], daylight: f32) -> Option<String> {
        let v = self.list.iter_mut().find(|v| v.id == id)?;
        if matches!(
            v.mind,
            Mind::Sleep | Mind::Flee { .. } | Mind::Change { .. }
        ) {
            return None;
        }
        if flat(v.body.feet, player) > TALK_RANGE + 0.5 {
            return None;
        }
        let topic = v.topic;
        v.topic = topic.next();
        v.said += 1;
        let line = super::talk::answer(topic, v.key.job, &v.name, v.id, v.said, daylight < DUSK);
        v.speech = Some((line.clone(), SPEECH_TIME + line.len() as f32 * 0.03));
        v.mind = Mind::Talk { left: TALK_TIME };
        v.since_greet = 0.0;
        let to = (player[2] - v.body.feet[2]).atan2(player[0] - v.body.feet[0]);
        v.facing = to;
        Some(line)
    }

    /// The player opens a conversation with villager `id`: it stops and turns to them, without a speech bubble (the
    /// talk box carries the words). False when it is asleep, frightened, changing or too far.
    pub fn listen(&mut self, id: u32, player: [f32; 3]) -> bool {
        let Some(v) = self.list.iter_mut().find(|v| v.id == id) else {
            return false;
        };
        if matches!(
            v.mind,
            Mind::Sleep | Mind::Flee { .. } | Mind::Change { .. }
        ) || flat(v.body.feet, player) > TALK_RANGE + 0.5
        {
            return false;
        }
        v.speech = None;
        v.mind = Mind::Talk { left: TALK_TIME };
        v.since_greet = 0.0;
        v.facing = (player[2] - v.body.feet[2]).atan2(player[0] - v.body.feet[0]);
        true
    }

    /// The villager whose body the ray from `eye` along `dir` meets first within `max` blocks: its id and distance.
    pub fn aimed(&self, eye: [f32; 3], dir: [f32; 3], max: f32) -> Option<(u32, f32)> {
        self.list
            .iter()
            .filter_map(|v| {
                // A little wider than the body, so a villager that steps aside mid-click still hears you.
                let b = v.body.bounds();
                let pad = [
                    b[0] - 0.25,
                    b[1],
                    b[2] - 0.25,
                    b[3] + 0.25,
                    b[4] + 0.2,
                    b[5] + 0.25,
                ];
                terrane_core::entity::ray_box(eye, dir, pad)
                    .filter(|&t| t <= max)
                    .map(|t| (v.id, t))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// Puts `n` of `key` in Grower `id`'s hands, up to `HAND` items in all (what a cut crop gives).
    pub fn give(&mut self, id: u32, key: &'static str, n: u32) {
        let Some(v) = self.list.iter_mut().find(|v| v.id == id) else {
            return;
        };
        let held: u32 = v.hand.iter().map(|(_, c)| c).sum();
        let n = n.min(HAND.saturating_sub(held));
        if n == 0 {
            return;
        }
        match v.hand.iter_mut().find(|(k, _)| *k == key) {
            Some((_, c)) => *c += n,
            None => v.hand.push((key, n)),
        }
    }

    /// Capture aid (TERRANE_GROWER_RIPE=1): nobody potters at home first, so work starts at once.
    pub fn no_homebody(&mut self) {
        for v in &mut self.list {
            v.homebody = 0.0;
        }
    }

    /// One line for a script's log: the village's job blocks, barrels, crops and gaps this frame, then each Grower's
    /// claim, position, doing, hands, the barrel it would use and the ripe crops it could reach.
    pub fn grower_report(&self, s: &Senses) -> String {
        let ripe = s.crops.iter().filter(|(_, r)| *r).count();
        let mut out = format!(
            "stations {} barrels {:?} crops {} ripe {} gaps {} |",
            s.stations.len(),
            s.barrels,
            s.crops.len(),
            ripe,
            s.gaps.len()
        );
        for v in self.list.iter().filter(|v| v.key.job == Job::Grower) {
            let (barrel, reach) = match v.claim.and_then(|h| barrel_for(s, h)) {
                Some((b, centre)) => (
                    Some(b),
                    s.crops
                        .iter()
                        .filter(|(c, r)| *r && near_flat(*c, centre, FIELD_RADIUS))
                        .count(),
                ),
                None => (None, 0),
            };
            out.push_str(&format!(
                " grower#{} claim {:?} at {:.0},{:.0},{:.0} {} tend {:?} deposit {:?} hand {:?} barrel {:?} ripe_in_reach {} no_path {} last_fail [{}] |",
                v.id,
                v.claim,
                v.body.feet[0],
                v.body.feet[1],
                v.body.feet[2],
                v.mind.name(),
                v.tend,
                v.deposit,
                v.hand,
                barrel,
                reach,
                v.tend_fail,
                v.fail_note
            ));
        }
        out
    }

    /// The barrel Grower `id` fills, from `barrels` (the ones near the village), or None.
    pub fn grower_barrel(&self, id: u32, barrels: &[Cell]) -> Option<Cell> {
        let v = self.list.iter().find(|v| v.id == id)?;
        let home = v.claim?;
        let s = Senses {
            barrels: barrels.to_vec(),
            ..Senses::default()
        };
        barrel_for(&s, home).map(|(b, _)| b)
    }

    /// The trade villager `id` holds.
    /// Whether villager `v` keeps the plaza market stall (its post's role), so it shows the stall's offers.
    pub fn keeps_stall(&self, v: &Villager) -> bool {
        v.post
            .and_then(|p| self.posts.get(p))
            .is_some_and(|p| p.role == super::garden::Role::Stall)
    }

    /// Whether villager `id` keeps the market stall.
    pub fn is_stall(&self, id: u32) -> bool {
        self.list
            .iter()
            .find(|v| v.id == id)
            .is_some_and(|v| self.keeps_stall(v))
    }

    pub fn job_of(&self, id: u32) -> Option<Job> {
        self.list.iter().find(|v| v.id == id).map(|v| v.key.job)
    }

    /// Gives Grower `id` `n` bone meal from its barrel.
    pub fn give_meal(&mut self, id: u32, n: u32) {
        if let Some(v) = self.list.iter_mut().find(|v| v.id == id) {
            v.meal += n;
        }
    }

    /// Empties villager `id`'s hands and returns what they held.
    pub fn take_hand(&mut self, id: u32) -> Vec<(&'static str, u32)> {
        self.list
            .iter_mut()
            .find(|v| v.id == id)
            .map(|v| std::mem::take(&mut v.hand))
            .unwrap_or_default()
    }

    /// Capture aid: give villager `id` trade `job` at once, with no block or walk (TERRANE_TRADE_HIRE).
    pub fn hire(&mut self, id: u32, job: Job) {
        if let Some(v) = self.list.iter_mut().find(|v| v.id == id) {
            v.key.job = job;
        }
    }

    /// Keeps villager `id` facing the player and talking while the trade menu is open.
    pub fn hold_talk(&mut self, id: u32) {
        if let Some(v) = self.list.iter_mut().find(|v| v.id == id) {
            if let Mind::Talk { left } = &mut v.mind {
                *left = left.max(1.0);
            } else if matches!(
                v.mind,
                Mind::Idle { .. } | Mind::Work { .. } | Mind::Walk { .. } | Mind::Wave { .. }
            ) {
                v.mind = Mind::Talk { left: 1.0 };
            }
        }
    }

    /// What villager `id` offers the player now: its name and trade, trades made with it, and each offer as it stands
    /// against the bag. None when there is no such villager or it has no trade.
    pub fn trade_view(
        &self,
        id: u32,
        bag: &crate::gameplay::inventory::Inventory,
    ) -> Option<TradeView> {
        use super::trade;
        let v = self.list.iter().find(|v| v.id == id)?;
        let offers = trade::offers_for(v.key.job, self.keeps_stall(v));
        if offers.is_empty() {
            return None;
        }
        let familiar = v.familiar();
        Some(TradeView {
            id,
            name: v.name.clone(),
            key: v.key,
            trades_done: v.trades_done,
            stall: self.keeps_stall(v),
            offers: offers
                .iter()
                .enumerate()
                .map(|(i, o)| trade::Shown {
                    offer: *o,
                    left: v.stock.get(i).copied().unwrap_or(trade::STOCK),
                    locked: o.deep && !familiar,
                    affordable: bag.count(o.give.0) >= o.give.1,
                })
                .collect(),
        })
    }

    /// Makes offer `index` of villager `id` with the bag. All or nothing; a refusal says why.
    pub fn trade(
        &mut self,
        id: u32,
        index: usize,
        bag: &mut crate::gameplay::inventory::Inventory,
    ) -> Result<(), super::trade::Refused> {
        use super::trade::{self, Refused};
        let stall = self
            .list
            .iter()
            .find(|v| v.id == id)
            .is_some_and(|v| self.keeps_stall(v));
        let v = self
            .list
            .iter_mut()
            .find(|v| v.id == id)
            .ok_or(Refused::NoSuchOffer)?;
        let offers = trade::offers_for(v.key.job, stall);
        let o = offers.get(index).ok_or(Refused::NoSuchOffer)?;
        if o.deep && !v.familiar() {
            return Err(Refused::Locked);
        }
        if v.stock.len() != offers.len() {
            v.stock = vec![trade::STOCK; offers.len()];
        }
        if v.stock[index] == 0 {
            return Err(Refused::SoldOut);
        }
        trade::exchange(bag, o)?;
        v.stock[index] -= 1;
        v.trades_done += 1;
        Ok(())
    }

    /// The villagers to draw, between the last two ticks.
    pub fn shown(&self) -> Vec<Shown> {
        let alpha = self.acc / TICK;
        self.list
            .iter()
            .map(|v| {
                let speed = (v.body.vel[0].powi(2) + v.body.vel[2].powi(2)).sqrt();
                let doing = match &v.mind {
                    Mind::Idle { gesture, .. } => Doing::Stand(*gesture),
                    Mind::Walk { .. } => Doing::Stand(None),
                    Mind::Wave { t } => Doing::Wave(*t),
                    Mind::Flee { .. } => Doing::Flee,
                    Mind::Change { t, .. } => Doing::Change(*t),
                    Mind::Work { .. } => Doing::Work,
                    Mind::Sleep => Doing::Sleep,
                    Mind::Talk { .. } => Doing::Talk,
                };
                let pose = anim::pose(&Act {
                    job: v.key.job,
                    doing,
                    facing: v.facing,
                    phase: v.phase,
                    speed: if v.body.on_ground { speed } else { 0.0 },
                    time: v.time + alpha * TICK,
                    seed: v.seed,
                    look: v.look,
                    startle: v.startle,
                });
                Shown {
                    id: v.id,
                    key: v.key,
                    pose,
                    feet: v.body.shown(alpha),
                    name: v.name.clone(),
                    job: v.key.job,
                    speech: v
                        .speech
                        .as_ref()
                        .map(|(t, left)| (t.clone(), 1.0 - (left / SPEECH_TIME).clamp(0.0, 1.0))),
                }
            })
            .collect()
    }
}

/// The village's crop cells from the plaza centre (`village::crop_cells`), worked out once.
fn field_cells() -> &'static [[i32; 2]] {
    static CELLS: std::sync::OnceLock<Vec<[i32; 2]>> = std::sync::OnceLock::new();
    CELLS.get_or_init(crate::village::crop_cells)
}

/// How far from its bin (and its barrel) a Grower looks for crops, and how many items its hands hold.
pub const FIELD_RADIUS: f32 = 12.0;
pub const HAND: u32 = 16;
/// A Grower hurries in the field: its walking pace is this many times the usual.
const HURRY: f32 = 2.0;
/// What a Grower does at its field cell: cut the ripe crop above, till and sow the gap above, or feed the crop above.
const TEND_REAP: u8 = 0;
const TEND_TILL: u8 = 1;
const TEND_MEAL: u8 = 2;
/// Bone meal a Grower takes from its barrel at a time.
pub const MEAL_CARRY: u32 = 4;
/// Seconds a crop it just cut is left alone.
const CUT_WAIT: f32 = 15.0;

fn near_flat(a: Cell, b: Cell, r: f32) -> bool {
    let (dx, dz) = ((a[0] - b[0]) as f32, (a[2] - b[2]) as f32);
    dx * dx + dz * dz <= r * r
}

/// How far from its bin a Grower looks for a barrel when none stands beside the bin (a house bin: the farm's barrel).
const BARREL_SEARCH: f32 = CLAIM_RANGE;

/// The barrel a Grower with the bin `home` fills and the point it works round: the nearest barrel within
/// `FIELD_RADIUS` of the bin, working round the bin; else the nearest within `BARREL_SEARCH`, working round that barrel
/// (a Grower whose bin is in a house farms the field with the barrel in it).
fn barrel_for(s: &Senses, home: Cell) -> Option<(Cell, Cell)> {
    let nearest = |r: f32| {
        s.barrels
            .iter()
            .copied()
            .filter(|b| near_flat(*b, home, r) && (b[1] - home[1]).abs() <= 8)
            .min_by_key(|b| (b[0] - home[0]).pow(2) + (b[2] - home[2]).pow(2))
    };
    if let Some(b) = nearest(FIELD_RADIUS) {
        return Some((b, home));
    }
    nearest(BARREL_SEARCH).map(|b| (b, b))
}

/// Sends a Grower to the next ripe crop within reach of its bin, or to its barrel when its hands are full or no ripe
/// crop is left and it carries something. A bin with no barrel beside it does no field work. False when there is
/// nothing to do or no way there.
fn go_tend(v: &mut Villager, w: &mut impl World, s: &Senses) -> bool {
    let Some(home) = v.claim else {
        return false;
    };
    let Some((barrel, centre)) = barrel_for(s, home) else {
        return false;
    };
    let feet = v.body.feet;
    let held: u32 = v.hand.iter().map(|(_, n)| n).sum();
    let nearest = |v: &Villager, list: &mut dyn Iterator<Item = Cell>| {
        list.filter(|c| {
            near_flat(*c, centre, FIELD_RADIUS)
                && (c[1] - centre[1]).abs() <= 4
                && !v.cut.iter().any(|(k, _)| k == c)
        })
        .min_by(|a, b| {
            let d = |c: &Cell| flat(cell_centre(*c), feet);
            d(a).total_cmp(&d(b))
        })
    };
    // Ripe crops first, then gaps in the rows, then (with bone meal) crops still growing.
    let mut job = None;
    if held + 4 <= HAND {
        let ripe = nearest(v, &mut s.crops.iter().filter(|(_, r)| *r).map(|(c, _)| *c));
        if let Some(c) = ripe {
            job = Some((c, TEND_REAP));
        } else if let Some(c) = nearest(v, &mut s.gaps.iter().copied()) {
            job = Some((c, TEND_TILL));
        } else if v.meal > 0 {
            if let Some(c) = nearest(v, &mut s.crops.iter().filter(|(_, r)| !*r).map(|(c, _)| *c)) {
                job = Some((c, TEND_MEAL));
            }
        }
    }
    if let Some((c, kind)) = job {
        // Stand on the ground cell under the crop or gap.
        let t = [c[0], c[1] - 1, c[2]];
        if walk_to(v, w, t, 1) || reach_over(v, w, t) {
            v.tend = Some((t, kind));
            let wait = if kind == TEND_REAP { CUT_WAIT } else { 40.0 };
            v.cut.push((c, wait));
            return true;
        }
        // No way there (a fence, a ditch): leave that cell for a while and try another next time.
        v.tend_fail += 1;
        v.cut.push((c, 30.0));
        let from = feet_cell(v, w);
        let ok_from = from.is_some_and(|f| path::standable(w, f));
        let mut near_stand = 0;
        for dx in -1..=1 {
            for dz in -1..=1 {
                for dy in -2..=2 {
                    if path::standable(w, [t[0] + dx, t[1] + 1 + dy, t[2] + dz]) {
                        near_stand += 1;
                    }
                }
            }
        }
        let big = from.map(|f| path::find_with(w, f, t, 1, 60000).map(|p| p.len()));
        v.fail_note = format!(
            "crop {c:?} from {from:?} from_standable {ok_from} within_1 {near_stand} big_budget {big:?}"
        );
        return false;
    }
    if held > 0 && walk_to(v, w, barrel, 1) {
        v.deposit = Some(barrel);
        return true;
    }
    false
}

/// Villagers look this far (blocks) for a free job block.
pub const CLAIM_RANGE: f32 = 40.0;

fn cell_centre(c: Cell) -> [f32; 3] {
    [c[0] as f32 + 0.5, c[1] as f32, c[2] as f32 + 0.5]
}

/// The trade of the station at `c` in this frame's list (the villager argument keeps the call sites readable).
fn job_at(_: &Villager, s: &Senses, c: Cell) -> Option<Job> {
    s.stations.iter().find(|(sc, _)| *sc == c).map(|(_, j)| *j)
}

fn feet_cell(v: &Villager, w: &mut impl World) -> Option<Cell> {
    path::settle(
        w,
        [
            v.body.feet[0].floor() as i32,
            v.body.feet[1].round() as i32,
            v.body.feet[2].floor() as i32,
        ],
    )
}

/// Sets the villager walking to a standing cell within `near` blocks of `c`. False when there is no way.
/// How far (blocks, flat) from a crop's cell a Grower may stand and still cut it: one row over a water channel.
const TEND_REACH: f32 = 3.0;

/// The way to a cell two blocks from the crop ground `t` (straight along x or z) when the cell between is open to the
/// arm (a water channel between crop rows, not a fence): the rows behind a channel cannot be reached on foot.
pub fn path_over(
    w: &mut impl terrane_core::entity::Ground,
    from: Cell,
    t: Cell,
) -> Option<Vec<Cell>> {
    for (dx, dz) in [(2, 0), (-2, 0), (0, 2), (0, -2)] {
        let Some(stand) = path::settle(w, [t[0] + dx, t[1] + 1, t[2] + dz]) else {
            continue;
        };
        let mid = [t[0] + dx / 2, stand[1], t[2] + dz / 2];
        if w.solid(mid[0], mid[1], mid[2]) || w.solid(mid[0], mid[1] + 1, mid[2]) {
            continue; // a fence or wall between
        }
        if let Some(p) = path::find(w, from, stand, 0) {
            return Some(p);
        }
    }
    None
}

fn reach_over(v: &mut Villager, w: &mut impl World, t: Cell) -> bool {
    let Some(from) = feet_cell(v, w) else {
        return false;
    };
    match path_over(w, from, t) {
        Some(p) => {
            v.mind = Mind::Walk {
                path: p,
                at: 0,
                stuck: 0.0,
            };
            true
        }
        None => false,
    }
}

fn walk_to(v: &mut Villager, w: &mut impl World, c: Cell, near: i32) -> bool {
    let Some(from) = feet_cell(v, w) else {
        return false;
    };
    let goal = [c[0], c[1], c[2]];
    match path::find(w, from, goal, near) {
        Some(p) => {
            v.mind = Mind::Walk {
                path: p,
                at: 0,
                stuck: 0.0,
            };
            true
        }
        None => false,
    }
}

/// Figures posed for a capture, standing in a row along x from `origin` and facing `facing`. `which` picks the scene:
/// `"row"`: every trade standing, each in a different gesture; `"acts"`: one trade per act (work, wave, talk, change of
/// clothes, flee, sit, sleep); `"faces"`: the eight faces of one trade. `time` sets the clock.
pub fn staged(which: &str, origin: [f32; 3], facing: f32, time: f32) -> Vec<Shown> {
    let mut out = Vec::new();
    let mut put = |i: usize, n: usize, key: VillagerKey, doing: Doing| {
        let gap = 1.15;
        let x = origin[0] + (i as f32 - (n as f32 - 1.0) / 2.0) * gap;
        let pose = anim::pose(&Act {
            job: key.job,
            doing,
            facing,
            phase: 0.0,
            speed: if doing == Doing::Flee { anim::RUN } else { 0.0 },
            time: time + i as f32 * 0.7,
            seed: (i as f32 * 0.37).fract(),
            look: [0.0, 0.0],
            startle: 0.0,
        });
        out.push(Shown {
            id: i as u32 + 1,
            key,
            pose,
            feet: [x, origin[1], origin[2]],
            name: String::new(),
            job: key.job,
            speech: None,
        });
    };
    match which {
        "acts" => {
            let acts = [
                (Job::Toolwright, Doing::Work),
                (Job::Cook, Doing::Work),
                (Job::Lorekeeper, Doing::Work),
                (Job::Weaver, Doing::Work),
                (Job::Grower, Doing::Wave(0.5)),
                (Job::Angler, Doing::Talk),
                (Job::Carpenter, Doing::Change(0.3)),
                (Job::Fletcher, Doing::Flee),
                (Job::Hearthseer, Doing::Stand(Some((Gesture::Stretch, 0.5)))),
                (Job::Mason, Doing::Stand(Some((Gesture::ArmsCrossed, 0.5)))),
            ];
            for (i, (job, d)) in acts.iter().enumerate() {
                put(
                    i,
                    acts.len(),
                    VillagerKey {
                        job: *job,
                        face: i as u8 % 8,
                    },
                    *d,
                );
            }
        }
        "talk" => {
            let cast = [
                (
                    Job::Cook,
                    Doing::Talk,
                    "Maren",
                    Some(("Bread's near done. Smell that?", 0.6)),
                ),
                (
                    Job::Grower,
                    Doing::Wave(0.5),
                    "Tobin",
                    Some(("Evening! Mind the turnips.", 0.95)),
                ),
                (Job::Lorekeeper, Doing::Stand(None), "Ilsa", None),
            ];
            for (i, (job, d, _, _)) in cast.iter().enumerate() {
                put(
                    i * 2,
                    5,
                    VillagerKey {
                        job: *job,
                        face: i as u8 * 3 % 8,
                    },
                    *d,
                );
            }
            for (v, (_, _, name, line)) in out.iter_mut().zip(cast) {
                v.name = name.to_string();
                v.speech = line.map(|(t, u)| (t.to_string(), u));
            }
        }
        "gestures" => {
            // Each trade's own idle gesture, then a chatting pair (the two halves of a talk), named; the first three
            // wear the quest markers (`villager_marks` in the app).
            let cast = [
                (Job::Grower, Gesture::CheckCrop, "Hallie"),
                (Job::Cook, Gesture::Restock, "Isabel"),
                (Job::Toolwright, Gesture::Inspect, "Bram"),
                (Job::Mason, Gesture::Measure, "Tamsin"),
                (Job::Lorekeeper, Gesture::Peruse, "Ilsa"),
                (Job::Hearthseer, Gesture::Palm, "Orrin"),
                (Job::Weaver, Gesture::Chat, "Wenna"),
                (Job::Fletcher, Gesture::Listen, "Fen"),
            ];
            for (i, (job, g, _)) in cast.iter().enumerate() {
                put(
                    i,
                    cast.len(),
                    VillagerKey {
                        job: *job,
                        face: i as u8 % 8,
                    },
                    Doing::Stand(Some((*g, 0.5))),
                );
            }
            for (v, (_, _, name)) in out.iter_mut().zip(cast) {
                v.name = name.to_string();
            }
        }
        "faces" => {
            for f in 0..FACES.len() {
                put(
                    f,
                    FACES.len(),
                    VillagerKey {
                        job: Job::Wanderer,
                        face: f as u8,
                    },
                    Doing::Stand(None),
                );
            }
        }
        _ => {
            for (i, job) in Job::ALL.into_iter().enumerate() {
                let g = Gesture::ALL[i % Gesture::ALL.len()];
                let doing = if i % 3 == 0 {
                    Doing::Stand(None)
                } else {
                    Doing::Stand(Some((g, 0.5)))
                };
                put(
                    i,
                    Job::ALL.len(),
                    VillagerKey {
                        job,
                        face: i as u8 % 8,
                    },
                    doing,
                );
            }
        }
    }
    out
}

/// The job block cell and the bed (head cell and step) of a Garden villager's own house, from the layout.
fn own_home(name: &str) -> Option<(Cell, (Cell, [i32; 2]))> {
    let h = super::garden::home_of(name)?;
    let top = |c: [i32; 2]| crate::garden_layout::column(c[0], c[1]).map(|c| c.top + 1);
    let block = [h.block[0], top(h.block)?, h.block[1]];
    let head = [h.bed[0], top(h.bed)?, h.bed[1]];
    Some((block, (head, h.bed_step)))
}

/// The ground under a Garden post's column. `World::surface` reads the home world's generated height, which is far
/// below the Garden's island (its ground is about y 131), so the Garden's own layout gives the height.
fn post_ground(w: &mut impl World, x: i32, z: i32) -> Option<i32> {
    crate::garden_layout::column(x, z)
        .map(|c| c.top)
        .or_else(|| w.surface(x, z))
}

/// Picks a spot within `ROAM` of the anchor and a path to it.
fn plan_walk(v: &mut Villager, w: &mut impl World) -> bool {
    let from = [
        v.body.feet[0].floor() as i32,
        v.body.feet[1].round() as i32,
        v.body.feet[2].floor() as i32,
    ];
    let Some(from) = path::settle(w, from) else {
        return false;
    };
    for _ in 0..3 {
        let roam = if v.homebody > 0.0 { ROAM_HOME } else { ROAM } as f32;
        let dx = ((next(&mut v.rng) * 2.0 - 1.0) * roam) as i32;
        let dz = ((next(&mut v.rng) * 2.0 - 1.0) * roam) as i32;
        let (x, z) = (v.anchor[0] as i32 + dx, v.anchor[2] as i32 + dz);
        let top = if v.post.is_some() {
            post_ground(w, x, z)
        } else {
            w.surface(x, z)
        };
        let Some(top) = top else {
            continue;
        };
        let Some(to) = path::settle(w, [x, top + 1, z]) else {
            continue;
        };
        if let Some(p) = path::find(w, from, to, 0) {
            if !p.is_empty() {
                v.mind = Mind::Walk {
                    path: p,
                    at: 0,
                    stuck: 0.0,
                };
                return true;
            }
        }
    }
    false
}

fn think(v: &mut Villager, w: &mut impl World, s: &Senses, events: &mut Vec<Event>) {
    v.time += TICK;
    v.since_greet += TICK;
    v.homebody = (v.homebody - TICK).max(0.0);
    v.startle = (v.startle - TICK * 1.6).max(0.0);
    if let Some((_, left)) = v.speech.as_mut() {
        *left -= TICK;
        if *left <= 0.0 {
            v.speech = None;
        }
    }
    let feet = v.body.feet;
    let eye = [feet[0], feet[1] + 1.6, feet[2]];

    // 1. Fear. A sleeper only wakes for one right beside the bed.
    let asleep = matches!(v.mind, Mind::Sleep);
    let fear = if asleep { WAKE_FEAR } else { FEAR_RANGE };
    let threat = s
        .threats
        .iter()
        .copied()
        // The elder keeps their place by the cairn whatever walks by: the player has to be able to find them.
        .filter(|t| !v.elder && flat(*t, feet) < fear && (t[1] - feet[1]).abs() < 6.0)
        .min_by(|a, b| flat(*a, feet).total_cmp(&flat(*b, feet)));
    if let Some(t) = threat {
        if asleep {
            wake(v, w);
        }
        let fresh = !matches!(v.mind, Mind::Flee { .. });
        if fresh {
            v.startle = 1.0;
            v.said += 1;
            v.speech = Some((
                super::talk::murmur(Line::Fright, v.key.job, v.id, v.said),
                2.5,
            ));
            events.push(Event::Murmur {
                id: v.id,
                at: eye,
                line: Line::Fright,
                job: v.key.job,
            });
        }
        v.mind = Mind::Flee { from: t, left: 3.0 };
    }

    // The player: distance, the head's target.
    let pd = flat(s.player, feet);
    let to_player = (s.player[2] - feet[2]).atan2(s.player[0] - feet[0]);
    let mut target_look = [0.0f32, 0.0];
    if s.social && pd < GLANCE_RANGE && !matches!(v.mind, Mind::Flee { .. } | Mind::Sleep) {
        // Head yaw relative to the body (positive to the left): see `anim` for the sign.
        let rel = -angle_to(v.facing, to_player);
        if rel.abs() < 2.0 {
            let pitch = ((s.player[1] + 1.6) - eye[1]).atan2(pd.max(0.5));
            target_look = [rel, pitch];
        }
        v.watched += TICK;
    } else {
        v.watched = 0.0;
    }
    let k = 1.0 - (-TICK * 6.0f32).exp();
    v.look[0] += (target_look[0] - v.look[0]) * k;
    v.look[1] += (target_look[1] - v.look[1]) * k;

    // 2. Greeting.
    let calm = !matches!(
        v.mind,
        Mind::Flee { .. }
            | Mind::Wave { .. }
            | Mind::Change { .. }
            | Mind::Sleep
            | Mind::Talk { .. }
    );
    if calm && s.social && pd < GREET_RANGE && v.since_greet > GREET_AGAIN {
        v.since_greet = 0.0;
        v.mind = Mind::Wave { t: 0.0 };
        v.said += 1;
        v.speech = Some((
            super::talk::murmur(Line::Greet, v.key.job, v.id, v.said),
            SPEECH_TIME,
        ));
        events.push(Event::Murmur {
            id: v.id,
            at: eye,
            line: Line::Greet,
            job: v.key.job,
        });
    }

    // 3. Night: home to bed, or under a roof; up again at dawn.
    if !v.elder {
        night(v, w, s);
    }

    match &mut v.mind {
        Mind::Sleep => {}
        Mind::Talk { left } => {
            *left -= TICK;
            // Keep facing the player while they talk; wander off once they leave or stop.
            v.facing += angle_to(v.facing, to_player) * (1.0 - (-TICK * 6.0f32).exp());
            if *left <= 0.0 || pd > TALK_RANGE + 2.0 {
                v.mind = Mind::Idle {
                    left: 2.0,
                    gesture: None,
                };
            }
        }
        Mind::Flee { left, .. } => {
            *left -= TICK;
            if *left <= 0.0 {
                v.mind = Mind::Idle {
                    left: 2.0,
                    gesture: Some((Gesture::LookAbout, 0.0)),
                };
            }
        }
        Mind::Change { t, to, swapped } => {
            *t += TICK / CHANGE_TIME;
            if *t >= 0.5 && !*swapped {
                *swapped = true;
                v.key.job = *to;
                // A new trade: fresh stock, and the player starts over as a stranger to its wares.
                v.stock.clear();
                v.trades_done = 0;
                events.push(Event::Puff {
                    at: [feet[0], feet[1] + 0.9, feet[2]],
                    rgb: super::look::tunic(*to),
                });
            }
            if *t >= 1.0 {
                v.mind = Mind::Idle {
                    left: 1.5,
                    gesture: Some((Gesture::DustOff, 0.0)),
                };
            }
        }
        Mind::Work { left, beat } => {
            *left -= TICK;
            v.worked += TICK;
            if v.worked >= super::trade::RESTOCK_WORK {
                v.worked = 0.0;
                v.stock.clear();
            }
            *beat -= TICK;
            let target = v.tend.map(|(c, _)| c).or(v.claim);
            if let Some(c) = target {
                let at = cell_centre(c);
                let want = (at[2] - feet[2]).atan2(at[0] - feet[0]);
                v.facing += angle_to(v.facing, want) * (1.0 - (-TICK * 6.0f32).exp());
                if *beat <= 0.0 {
                    if let Some((every, _, _)) = v.key.job.stroke() {
                        *beat = every * (0.85 + 0.3 * next(&mut v.rng));
                        events.push(Event::Work {
                            id: v.id,
                            at: [at[0], c[1] as f32 + 1.05, at[2]],
                            job: v.key.job,
                        });
                        match v.tend {
                            Some((_, TEND_TILL)) => events.push(Event::Till {
                                id: v.id,
                                cell: [c[0], c[1] + 1, c[2]],
                            }),
                            Some((_, TEND_MEAL)) => {
                                if v.meal > 0 {
                                    v.meal -= 1;
                                    events.push(Event::Fertilize {
                                        id: v.id,
                                        cell: [c[0], c[1] + 1, c[2]],
                                    });
                                }
                            }
                            Some(_) => events.push(Event::Reap { id: v.id, cell: c }),
                            None => {}
                        }
                    }
                }
            }
            if *left <= 0.0 || v.watched > 2.5 {
                v.mind = Mind::Idle {
                    left: if v.tend.is_some() {
                        0.4
                    } else {
                        2.0 + next(&mut v.rng) * 3.0
                    },
                    gesture: None,
                };
                // On to the next ripe crop, or to the barrel when the hands are full or the field is cut.
                if v.tend.is_some() {
                    v.tend = None;
                    if v.watched <= 2.5 {
                        go_tend(v, w, s);
                    }
                }
            }
        }
        Mind::Wave { t } => {
            *t += TICK / 1.6;
            // Turn the whole body to the player while waving.
            v.facing += angle_to(v.facing, to_player) * (1.0 - (-TICK * 8.0f32).exp());
            if *t >= 1.0 {
                v.mind = Mind::Idle {
                    left: 2.5,
                    gesture: None,
                };
            }
        }
        Mind::Idle { left, gesture } => {
            *left -= TICK;
            if let Some((g, u)) = gesture {
                *u += TICK / g.length();
                if *u >= 1.0 {
                    *gesture = None;
                }
            }
            if let Some((face, _)) = v.chat {
                // Chatting: face the neighbour; the player coming close ends it.
                if gesture.is_none() || v.watched > 1.5 {
                    v.chat = None;
                } else {
                    v.facing += angle_to(v.facing, face) * (1.0 - (-TICK * 4.0f32).exp());
                }
            }
            // A watched villager turns to face the player after a moment.
            if v.chat.is_some() {
            } else if v.watched > 1.5 {
                v.facing += angle_to(v.facing, to_player) * (1.0 - (-TICK * 3.0f32).exp());
            } else if let Some(rest) = v.rest_facing.filter(|_| v.watched == 0.0) {
                // A villager at its post turns slowly back to its own view once nobody holds its eye.
                v.facing += angle_to(v.facing, rest) * (1.0 - (-TICK * 1.2f32).exp());
            }
            // A Grower that reached its crop starts work there.
            if let Some((c, _)) = v.tend {
                if flat(cell_centre(c), feet) < TEND_REACH && s.daylight >= DUSK {
                    // One quick stroke: the crop is cut as soon as the villager arrives.
                    v.mind = Mind::Work {
                        left: 0.55,
                        beat: 0.12,
                    };
                    return;
                }
                if *left <= 0.0 {
                    // Could not get there: back to the bin.
                    v.tend = None;
                }
            }
            // A Grower that reached its barrel empties its hands into it, then goes back to the field.
            if let Some(b) = v.deposit {
                if flat(cell_centre(b), feet) < 2.4 {
                    events.push(Event::Deposit { id: v.id, cell: b });
                    v.deposit = None;
                    v.mind = Mind::Idle {
                        left: 0.2,
                        gesture: None,
                    };
                    go_tend(v, w, s);
                    return;
                }
                if *left <= 0.0 {
                    v.deposit = None;
                }
            }
            let done = *left <= 0.0;
            let at_claim = v.claim.is_some_and(|c| flat(cell_centre(c), feet) < 2.2);
            if at_claim {
                v.tries = 0;
            }
            if done && at_claim && v.key.job == Job::Wanderer {
                // Arrived at a free block: take the trade.
                let to = v
                    .claim
                    .and_then(|c| job_at(v, s, c))
                    .unwrap_or(Job::Wanderer);
                v.mind = Mind::Change {
                    t: 0.0,
                    to,
                    swapped: false,
                };
            } else if done
                && at_claim
                && v.key.job == Job::Grower
                && s.daylight >= DUSK
                && next(&mut v.rng) < 0.95
                && go_tend(v, w, s)
            {
                // Out to the fields (go_tend set the walk).
            } else if done && at_claim && s.daylight >= DUSK && next(&mut v.rng) < 0.85 {
                v.mind = Mind::Work {
                    left: 14.0 + next(&mut v.rng) * 22.0,
                    beat: 0.5,
                };
            } else if done
                && v.claim.is_some()
                && !at_claim
                && next(&mut v.rng) < if s.daylight > 0.5 { 0.8 } else { 0.4 }
            {
                let c = v.claim.unwrap();
                v.tries += 1;
                if v.tries > GIVE_UP {
                    // It cannot get there (a closed-in room, a block on a roof): let it go and look elsewhere.
                    v.claim = None;
                    v.tries = 0;
                    v.shunned.push((c, SHUN_TIME));
                    v.anchor = [s.plaza[0], v.anchor[1], s.plaza[1]];
                    v.seek = 1.0;
                    if v.key.job != Job::Wanderer && v.post.is_none() {
                        v.mind = Mind::Change {
                            t: 0.0,
                            to: Job::Wanderer,
                            swapped: false,
                        };
                    }
                } else if !walk_to(v, w, c, 1) {
                    v.mind = Mind::Idle {
                        left: 2.0,
                        gesture: None,
                    };
                }
            } else if done && s.daylight < DUSK {
                // Night with nowhere to go: stand, look about now and then.
                v.mind = Mind::Idle {
                    left: 4.0,
                    gesture: Some((Gesture::LookAbout, 0.0)),
                };
            } else if done && v.temper != super::garden::Temper::Roam {
                // Garden folk: mostly idle. A still one only gestures now and then; a potterer sometimes takes a few
                // steps near its post. Either way a long stand comes next.
                let still = v.temper == super::garden::Temper::Still;
                let r = next(&mut v.rng);
                if r < 0.14 {
                    let g = pick_gesture(v);
                    v.mind = Mind::Idle {
                        left: g.length() + 4.0 + next(&mut v.rng) * 5.0,
                        gesture: Some((g, 0.0)),
                    };
                } else if !still && r < 0.26 && plan_walk(v, w) {
                    // A few steps (plan_walk keeps a homebody to ROAM_HOME of its anchor).
                } else {
                    v.mind = Mind::Idle {
                        left: 6.0 + next(&mut v.rng) * 9.0,
                        gesture: None,
                    };
                }
            } else if done {
                if v.watched > 0.0 || next(&mut v.rng) < 0.35 {
                    let g = pick_gesture(v);
                    v.mind = Mind::Idle {
                        left: g.length() + 1.0 + next(&mut v.rng) * 3.0,
                        gesture: Some((g, 0.0)),
                    };
                } else if !plan_walk(v, w) {
                    v.mind = Mind::Idle {
                        left: 2.0,
                        gesture: None,
                    };
                }
            }
        }
        Mind::Walk { .. } => {
            if v.watched > 0.6 && pd < GREET_RANGE + 1.5 {
                // Stop to look at a player who walks right up.
                v.mind = Mind::Idle {
                    left: 3.0,
                    gesture: None,
                };
            }
        }
    }
}

/// A random idle gesture: half the time the trade's own (if it has one), else one of the common set.
fn pick_gesture(v: &mut Villager) -> Gesture {
    if let Some(g) = Gesture::of_job(v.key.job) {
        if next(&mut v.rng) < 0.5 {
            return g;
        }
    }
    Gesture::ALL[(next(&mut v.rng) * Gesture::ALL.len() as f32) as usize % Gesture::ALL.len()]
}

/// Two idle neighbours stop to chat now and then: close (1.4 to 3.5 blocks), both standing with nothing to do, nobody
/// watching either of them. Rare (about once in three minutes for a pair that stays close). Each faces the other, one
/// plays `Chat`, the other `Listen`; the two halves swap the floor on the same clock.
fn pair_chats(list: &mut [Villager]) {
    const NEAR: f32 = 3.5;
    const CLOSE: f32 = 1.4;
    const CHANCE: f32 = 0.0004;
    let free = |v: &Villager| {
        v.chat.is_none()
            && v.watched == 0.0
            && v.tend.is_none()
            && matches!(
                v.mind,
                Mind::Idle { left, gesture: None } if left > CHAT_NEEDS
            )
    };
    for i in 0..list.len() {
        if !free(&list[i]) {
            continue;
        }
        for j in (i + 1)..list.len() {
            if !free(&list[j]) {
                continue;
            }
            let d = flat(list[i].body.feet, list[j].body.feet);
            if !(CLOSE..NEAR).contains(&d) {
                continue;
            }
            if next(&mut list[i].rng) >= CHANCE {
                continue;
            }
            let (a, b) = (list[i].body.feet, list[j].body.feet);
            let to_b = (b[2] - a[2]).atan2(b[0] - a[0]);
            let to_a = (a[2] - b[2]).atan2(a[0] - b[0]);
            let (ia, ib) = (list[i].id, list[j].id);
            for (k, g, face, with) in [(i, Gesture::Chat, to_b, ib), (j, Gesture::Listen, to_a, ia)]
            {
                list[k].chat = Some((face, with));
                list[k].mind = Mind::Idle {
                    left: CHAT_TIME + 1.0,
                    gesture: Some((g, 0.0)),
                };
            }
            break;
        }
    }
}

/// Idle time a villager must have left to be drawn into a chat.
const CHAT_NEEDS: f32 = 1.5;

/// The night routine. At dusk a villager with a bed walks to it and lies down; one without looks for a roofed spot
/// near by and stands there. At dawn a sleeper gets up beside the bed with a stretch.
fn night(v: &mut Villager, w: &mut impl World, s: &Senses) {
    let feet = v.body.feet;
    if matches!(v.mind, Mind::Sleep) {
        if s.daylight > DAWN {
            wake(v, w);
            v.mind = Mind::Idle {
                left: 3.0,
                gesture: Some((Gesture::Stretch, 0.0)),
            };
        }
        return;
    }
    if s.daylight >= DUSK {
        v.shelter = None;
        return;
    }
    if matches!(v.mind, Mind::Flee { .. } | Mind::Change { .. }) {
        return;
    }
    v.home_seek -= TICK;
    if let Some((head, step)) = v.bed {
        let foot = [head[0] - step[0], head[1], head[2] - step[1]];
        let near = flat(cell_centre(foot), feet) < 1.8 || flat(cell_centre(head), feet) < 1.8;
        if near && !matches!(v.mind, Mind::Walk { .. }) {
            lie_down(v, head, step);
            return;
        }
        if !matches!(v.mind, Mind::Walk { .. }) && v.home_seek <= 0.0 {
            v.home_seek = 4.0;
            // Stand beside the bed: any open cell next to it.
            let _ = walk_to(v, w, foot, 1) || walk_to(v, w, head, 1);
        }
        return;
    }
    // No bed: get under a roof.
    if !w.open_sky(
        feet[0].floor() as i32,
        feet[1].floor() as i32 + 2,
        feet[2].floor() as i32,
    ) {
        return;
    }
    if matches!(v.mind, Mind::Walk { .. }) || v.home_seek > 0.0 {
        return;
    }
    v.home_seek = 5.0;
    if v.shelter.is_none() {
        for _ in 0..24 {
            let a = next(&mut v.rng) * std::f32::consts::TAU;
            let r = 3.0 + next(&mut v.rng) * 16.0;
            let (x, z) = (
                (feet[0] + a.cos() * r).floor() as i32,
                (feet[2] + a.sin() * r).floor() as i32,
            );
            let Some(top) = w.surface(x, z) else {
                continue;
            };
            let Some(c) = path::settle(w, [x, top + 1, z]) else {
                continue;
            };
            if !w.open_sky(c[0], c[1] + 2, c[2]) {
                v.shelter = Some(c);
                break;
            }
        }
    }
    if let Some(c) = v.shelter {
        if !walk_to(v, w, c, 0) {
            v.shelter = None;
        } else {
            v.anchor = cell_centre(c);
        }
    }
}

/// Lies down in the bed: the feet at the foot end, the body back along the bed toward the pillow.
fn lie_down(v: &mut Villager, head: Cell, step: [i32; 2]) {
    let foot = [head[0] - step[0], head[1], head[2] - step[1]];
    let back = [-step[0] as f32, -step[1] as f32];
    v.body.feet = [
        foot[0] as f32 + 0.5 + back[0] * 0.45,
        foot[1] as f32 + 0.76,
        foot[2] as f32 + 0.5 + back[1] * 0.45,
    ];
    v.body.prev = v.body.feet;
    v.facing = back[1].atan2(back[0]);
    v.look = [0.0, 0.0];
    v.mind = Mind::Sleep;
}

/// Gets up from the bed onto an open cell beside it.
fn wake(v: &mut Villager, w: &mut impl World) {
    let f = v.body.feet;
    let base = [
        f[0].floor() as i32,
        f[1].floor() as i32,
        f[2].floor() as i32,
    ];
    let mut spot = None;
    'find: for r in 1..=2 {
        for dx in -r..=r {
            for dz in -r..=r {
                if let Some(c) = path::settle(w, [base[0] + dx, base[1], base[2] + dz]) {
                    spot = Some(c);
                    break 'find;
                }
            }
        }
    }
    if let Some(c) = spot {
        v.body.feet = cell_centre(c);
        v.body.prev = v.body.feet;
    }
    v.mind = Mind::Idle {
        left: 1.0,
        gesture: None,
    };
}

/// Turns the mind into a drive and moves the body.
/// How near (blocks, flat) a door must be to open it, and how far past it before it is shut again.
const DOOR_REACH: f32 = 1.6;
/// Walks toward a claimed block that may end short before the claim is given up, and how long the block is shunned.
const GIVE_UP: u8 = 4;
const SHUN_TIME: f32 = 90.0;
const DOOR_PAST: f32 = 1.7;
/// The `opened` shape a fence gate is remembered by (a door's shapes are 0 to 7).
const GATE: usize = 255;

/// Opens a door that lies across the next steps of the path, and shuts the ones left behind (only if nobody changed
/// them since). A door "lies across" the way when its slab's edge faces along the step: a swing turns it side-on.
fn doors(v: &mut Villager, w: &mut impl World, events: &mut Vec<Event>) {
    let feet = v.body.feet;
    if let Mind::Walk { path, at, .. } = &v.mind {
        let mut prev = [
            feet[0].floor() as i32,
            feet[1].round() as i32,
            feet[2].floor() as i32,
        ];
        for c in path.iter().skip(*at).take(2) {
            let step = [c[0] - prev[0], c[2] - prev[2]];
            if flat(cell_centre(*c), feet) < DOOR_REACH && !v.opened.iter().any(|(o, _)| o == c) {
                if let Some(d) = w.door(c[0], c[1], c[2]) {
                    let e = d.edge.step();
                    if (step[0] != 0 && e[0] != 0) || (step[1] != 0 && e[1] != 0) {
                        v.opened.push((*c, d.toggled().index()));
                        events.push(Event::Door { cell: *c });
                    }
                }
            }
            // A shut fence gate across the way: the leaf turns open, to be shut again behind (shape 255 marks a gate).
            if flat(cell_centre(*c), feet) < DOOR_REACH && !v.opened.iter().any(|(o, _)| o == c) {
                if let Some((state, z_axis)) = w.gate(c[0], c[1], c[2]) {
                    if state < 2 && ((z_axis && step[0] != 0) || (!z_axis && step[1] != 0)) {
                        v.opened.push((*c, GATE));
                        events.push(Event::Door { cell: *c });
                    }
                }
            }
            prev = *c;
        }
    }
    let ahead: Vec<Cell> = match &v.mind {
        Mind::Walk { path, at, .. } => path.iter().skip(*at).take(3).copied().collect(),
        _ => Vec::new(),
    };
    v.opened.retain(|(c, shape)| {
        let d = flat(cell_centre(*c), feet);
        if d < DOOR_PAST || ahead.contains(c) {
            return d < 12.0;
        }
        if *shape == GATE {
            if w.gate(c[0], c[1], c[2])
                .is_some_and(|(state, _)| state >= 2)
            {
                events.push(Event::Door { cell: *c });
            }
            return false;
        }
        if w.door(c[0], c[1], c[2]).map(|d| d.index()) == Some(*shape) {
            events.push(Event::Door { cell: *c });
        }
        false
    });
}

fn move_body(v: &mut Villager, w: &mut impl World, events: &mut Vec<Event>) {
    if matches!(v.mind, Mind::Sleep) {
        // Lying still on the bed: no gravity, no collision.
        v.body.prev = v.body.feet;
        v.body.vel = [0.0; 3];
        return;
    }
    let feet = v.body.feet;
    let mut wish = [0.0f32, 0.0];
    let mut finished = false;
    // A Grower on the field round hurries; the cut crops it left are forgotten after a while.
    let pace = if v.tend.is_some() || v.deposit.is_some() {
        HURRY
    } else {
        1.0
    };
    v.cut.retain_mut(|(_, t)| {
        *t -= TICK;
        *t > 0.0
    });
    match &mut v.mind {
        Mind::Walk { path, at, stuck } => {
            if let Some(c) = path.get(*at) {
                let to = [c[0] as f32 + 0.5 - feet[0], c[2] as f32 + 0.5 - feet[2]];
                let d = (to[0] * to[0] + to[1] * to[1]).sqrt();
                if d < 0.3 {
                    *at += 1;
                } else {
                    wish = [to[0] / d * anim::WALK * pace, to[1] / d * anim::WALK * pace];
                }
                let speed = (v.body.vel[0].powi(2) + v.body.vel[2].powi(2)).sqrt();
                *stuck = if speed < 0.2 { *stuck + TICK } else { 0.0 };
                if *stuck > 1.5 {
                    finished = true;
                }
            } else {
                finished = true;
            }
        }
        Mind::Flee { from, .. } => {
            let away = [feet[0] - from[0], feet[2] - from[2]];
            let d = (away[0] * away[0] + away[1] * away[1]).sqrt().max(0.01);
            let mut dir = [away[0] / d, away[1] / d];
            // Veer from walls and drops one step ahead.
            use terrane_core::entity::{probe, Ahead};
            if !matches!(probe(w, feet, dir, HALF + 0.45, 2), Ahead::Floor(_)) {
                let side = if v.id % 2 == 0 { 1.0 } else { -1.0 };
                for a in [0.9f32, -0.9, 1.7, -1.7] {
                    let (sn, cs) = (a * side).sin_cos();
                    let d2 = [dir[0] * cs - dir[1] * sn, dir[0] * sn + dir[1] * cs];
                    if matches!(probe(w, feet, d2, HALF + 0.45, 2), Ahead::Floor(_)) {
                        dir = d2;
                        break;
                    }
                }
            }
            wish = [dir[0] * anim::RUN, dir[1] * anim::RUN];
        }
        _ => {}
    }
    doors(v, w, events);
    if finished {
        let at_claim = v
            .claim
            .is_some_and(|c| flat(cell_centre(c), v.body.feet) < 2.2);
        v.mind = Mind::Idle {
            left: if at_claim {
                0.4
            } else {
                2.0 + next(&mut v.rng) * 4.0
            },
            gesture: None,
        };
    }
    let speed = (wish[0] * wish[0] + wish[1] * wish[1]).sqrt();
    if speed > 0.01 {
        let want = wish[1].atan2(wish[0]);
        v.facing += angle_to(v.facing, want) * (1.0 - (-TICK * 10.0f32).exp());
    }
    v.body.tick(
        w,
        Drive {
            wish,
            accel: if matches!(v.mind, Mind::Flee { .. }) {
                10.0
            } else {
                7.0
            },
            jump: false,
        },
    );
    if v.body.on_ground {
        let moved = (v.body.vel[0].powi(2) + v.body.vel[2].powi(2)).sqrt() * TICK;
        let stride = if matches!(v.mind, Mind::Flee { .. }) {
            0.8
        } else {
            0.62
        };
        let before = (v.phase / std::f32::consts::PI).floor();
        v.phase += moved / stride * std::f32::consts::PI;
        if (v.phase / std::f32::consts::PI).floor() != before {
            events.push(Event::Step { at: v.body.feet });
        }
    }
}

/// Pushes overlapping villagers apart so a crowd never stands inside itself.
fn separate(list: &mut [Villager]) {
    for i in 0..list.len() {
        for j in i + 1..list.len() {
            let (a, b) = (list[i].body.feet, list[j].body.feet);
            let d = [b[0] - a[0], b[2] - a[2]];
            let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
            if len < 0.7 && len > 1e-4 && (a[1] - b[1]).abs() < 1.5 {
                let push = (0.7 - len) * 0.25 / len;
                list[i].body.feet[0] -= d[0] * push;
                list[i].body.feet[2] -= d[1] * push;
                list[j].body.feet[0] += d[0] * push;
                list[j].body.feet[2] += d[1] * push;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::villagers::path::tests::Flat;
    use std::collections::HashSet;
    use terrane_core::entity::Ground;
    use terrane_core::terrain::Biome;

    impl World for Flat {
        fn top(&mut self, x: i32, z: i32, from: i32) -> Option<i32> {
            (0..=from.min(40))
                .rev()
                .find(|&y| Ground::solid(self, x, y, z))
        }
        fn biome(&mut self, _: i32, _: i32) -> Biome {
            Biome::Meadow
        }
    }

    fn senses(player: [f32; 3]) -> Senses {
        Senses {
            player,
            plaza: [0.0, 0.0],
            threats: vec![],
            daylight: 1.0,
            social: true,
            stations: vec![],
            beds: vec![],
            expect_homes: false,
            crops: Vec::new(),
            barrels: Vec::new(),
            gaps: Vec::new(),
        }
    }

    #[test]
    fn two_idle_neighbours_chat_face_each_other_and_stop_when_watched() {
        let mut w = Flat {
            walls: HashSet::new(),
        };
        let mut vs = Villagers::new(7);
        vs.update(&mut w, &senses([0.0, 1.0, 40.0]), 0.1);
        assert!(vs.list.len() >= 2);
        for v in vs.list.iter_mut().take(2) {
            v.mind = Mind::Idle {
                left: 30.0,
                gesture: None,
            };
        }
        vs.list[0].body.feet = [0.0, 1.0, 0.0];
        vs.list[1].body.feet = [2.5, 1.0, 0.0];
        let (a, b) = (vs.list[0].id, vs.list[1].id);
        vs.list[0].watched = 0.0;
        vs.list[1].watched = 0.0;
        for i in 2..vs.list.len() {
            vs.list[i].body.feet = [300.0 + 10.0 * i as f32, 1.0, 300.0];
        }
        // Rare: tick the pairing pass until it fires.
        let mut fired = false;
        for _ in 0..40_000 {
            super::pair_chats(&mut vs.list);
            if vs.list[0].chat.is_some() {
                fired = true;
                break;
            }
        }
        assert!(fired, "a close idle pair chats in the end");
        assert_eq!(vs.list[0].chat.map(|c| c.1), Some(b));
        assert_eq!(vs.list[1].chat.map(|c| c.1), Some(a));
        assert!(matches!(
            vs.list[0].mind,
            Mind::Idle {
                gesture: Some((Gesture::Chat, _)),
                ..
            }
        ));
        assert!(matches!(
            vs.list[1].mind,
            Mind::Idle {
                gesture: Some((Gesture::Listen, _)),
                ..
            }
        ));
        // A chat is not picked from the random set, and a trade's gesture is.
        assert!(!Gesture::ALL.contains(&Gesture::Chat));
        assert_eq!(Gesture::of_job(Job::Grower), Some(Gesture::CheckCrop));
        assert_eq!(Gesture::of_job(Job::Cook), Some(Gesture::Restock));
        assert_eq!(Gesture::of_job(Job::Wanderer), None);
    }

    #[test]
    fn the_elder_joins_the_filled_village_on_its_own_ground() {
        let mut w = Flat {
            walls: HashSet::new(),
        };
        let mut vs = Villagers::new(7);
        // Nobody to join yet.
        vs.ensure_elder(&mut w, [-12, 2]);
        assert!(vs.list.is_empty());
        vs.update(&mut w, &senses([0.0, 1.0, 10.0]), 0.1);
        vs.ensure_elder(&mut w, [-12, 2]);
        vs.ensure_elder(&mut w, [-12, 2]);
        let elders: Vec<_> = vs.list.iter().filter(|v| v.elder).collect();
        assert_eq!(elders.len(), 1);
        assert_eq!(elders[0].id, ELDER_ID);
        assert!(
            elders[0].body.feet[1] < 45.0,
            "on the flat, not the Garden's island"
        );
        // Shoved across the village: back to the same place on the next look.
        let spot = elders[0].body.feet;
        vs.list.iter_mut().find(|v| v.elder).unwrap().body.feet[0] += 10.0;
        vs.ensure_elder(&mut w, [-12, 2]);
        let back: Vec<_> = vs.list.iter().filter(|v| v.elder).collect();
        assert_eq!(back.len(), 1);
        assert!(flat(back[0].body.feet, spot) < 0.5);
    }

    #[test]
    fn a_taken_garden_quest_lights_its_ripe_crop() {
        let mut vs = Villagers::at_posts(7, &super::super::garden::POSTS);
        assert!(vs.quest_highlights().is_empty());
        // Hallie (post 0) holds the wheat quest, whether she stands there or is unloaded.
        vs.kept = vec![(0, true, 0, 0)];
        let hl = vs.quest_highlights();
        assert_eq!(
            hl.len(),
            2,
            "wheat quest taken: every stage dimmed, then the ripe ones"
        );
        let list = crate::highlight::props(&hl);
        assert!(!list.is_empty());
        // A highlight is drawn only if `props` found the ripe wheat models by name.
        let entries = crate::sprites::world_entries();
        assert!(list
            .iter()
            .all(|(id, _)| entries[*id as usize].name.starts_with("crop_wheat_")));
    }

    #[test]
    fn the_village_fills_near_and_empties_far() {
        let mut w = Flat {
            walls: HashSet::new(),
        };
        let mut vs = Villagers::new(7);
        vs.update(&mut w, &senses([0.0, 1.0, 40.0]), 0.1);
        assert_eq!(vs.list.len(), POPULATION);
        vs.update(&mut w, &senses([0.0, 1.0, 400.0]), 0.1);
        assert!(vs.is_empty());
    }

    #[test]
    fn same_seed_same_people() {
        let mut w = Flat {
            walls: HashSet::new(),
        };
        let mut a = Villagers::new(42);
        let mut b = Villagers::new(42);
        a.update(&mut w, &senses([0.0, 1.0, 40.0]), 0.0);
        b.update(&mut w, &senses([0.0, 1.0, 40.0]), 0.0);
        let names = |v: &Villagers| {
            v.list
                .iter()
                .map(|x| (x.name.clone(), x.key))
                .collect::<Vec<_>>()
        };
        assert_eq!(names(&a), names(&b));
    }

    #[test]
    fn they_wander_and_stay_near_the_plaza() {
        let mut w = Flat {
            walls: HashSet::new(),
        };
        let mut vs = Villagers::new(3);
        let s = senses([0.0, 1.0, 80.0]);
        let start: Vec<_> = {
            vs.update(&mut w, &s, 0.0);
            vs.list.iter().map(|v| v.body.feet).collect()
        };
        for _ in 0..1200 {
            vs.update(&mut w, &s, 0.05);
        }
        let moved = vs
            .list
            .iter()
            .zip(&start)
            .filter(|(v, s)| flat(v.body.feet, **s) > 1.0)
            .count();
        assert!(moved >= 3, "only {moved} moved");
        for v in &vs.list {
            assert!(flat(v.body.feet, [0.0, 0.0, 0.0]) < ROAM as f32 + 14.0);
        }
    }

    #[test]
    fn a_zombie_sends_them_running() {
        let mut w = Flat {
            walls: HashSet::new(),
        };
        let mut vs = Villagers::new(5);
        let mut s = senses([0.0, 1.0, 80.0]);
        vs.update(&mut w, &s, 0.0);
        let v0 = vs.list[0].body.feet;
        s.threats = vec![[v0[0] + 2.0, v0[1], v0[2]]];
        let ev = vs.update(&mut w, &s, 0.05);
        assert!(ev.iter().any(|e| matches!(
            e,
            Event::Murmur {
                line: Line::Fright,
                ..
            }
        )));
        for _ in 0..30 {
            vs.update(&mut w, &s, 0.05);
        }
        let v1 = vs.list[0].body.feet;
        assert!(v1[0] < v0[0] - 2.0, "ran from {v0:?} to {v1:?}");
    }

    #[test]
    fn a_wanderer_claims_a_free_block_and_loses_it_when_broken() {
        let mut w = Flat {
            walls: HashSet::new(),
        };
        let mut vs = Villagers::new(11);
        let mut s = senses([0.0, 1.0, 80.0]);
        s.stations = vec![([3, 1, 3], Job::Weaver), ([-6, 1, 2], Job::Cook)];
        for _ in 0..1600 {
            vs.update(&mut w, &s, 0.05);
        }
        let weavers = vs.list.iter().filter(|v| v.key.job == Job::Weaver).count();
        let cooks = vs.list.iter().filter(|v| v.key.job == Job::Cook).count();
        assert_eq!((weavers, cooks), (1, 1), "each block has one villager");
        let claims: Vec<_> = vs.list.iter().filter_map(|v| v.claim).collect();
        assert_eq!(claims.len(), 2);
        // Break the loom: its weaver goes back to Wanderer (after a change of clothes), and may claim again.
        s.stations = vec![([-6, 1, 2], Job::Cook)];
        for _ in 0..40 {
            vs.update(&mut w, &s, 0.05);
        }
        assert_eq!(
            vs.list.iter().filter(|v| v.key.job == Job::Weaver).count(),
            0
        );
        assert_eq!(vs.list.iter().filter(|v| v.key.job == Job::Cook).count(), 1);
    }

    #[test]
    fn a_block_put_down_beside_a_wanderer_is_claimed() {
        let mut w = Flat {
            walls: HashSet::new(),
        };
        let mut vs = Villagers::new(11);
        let mut s = senses([0.0, 1.0, 80.0]);
        vs.update(&mut w, &s, 0.0);
        let f = vs.list[0].body.feet;
        let c = [f[0].floor() as i32 + 1, 1, f[2].floor() as i32];
        w.walls.insert(c);
        s.stations = vec![(c, Job::Grower)];
        let id = vs.list[0].id;
        for _ in 0..400 {
            vs.update(&mut w, &s, 0.05);
        }
        let grower = vs
            .list
            .iter()
            .find(|v| v.key.job == Job::Grower)
            .map(|v| v.id);
        assert_eq!(
            grower,
            Some(id),
            "the villager beside it takes it, within 20 s"
        );
    }

    #[test]
    fn trading_takes_stock_unlocks_deep_offers_and_restocks_with_work() {
        use crate::gameplay::inventory::Inventory;
        use crate::villagers::trade::{Refused, MARK, STOCK};
        let mut w = Flat {
            walls: HashSet::new(),
        };
        let mut vs = Villagers::new(11);
        vs.update(&mut w, &senses([0.0, 1.0, 80.0]), 0.0);
        vs.list[0].key.job = Job::Grower;
        let id = vs.list[0].id;
        let mut bag = Inventory::new(36);
        bag.add_material("orvale:wheat", 16 * 10).unwrap();
        for _ in 0..STOCK {
            assert_eq!(vs.trade(id, 0, &mut bag), Ok(()));
        }
        assert_eq!(vs.trade(id, 0, &mut bag), Err(Refused::SoldOut));
        assert_eq!(bag.count(MARK), STOCK as u32);
        // Familiar after six: the fertilizer (deep) opens.
        let view = vs.trade_view(id, &bag).unwrap();
        assert!(!view.offers[7].locked);
        assert_eq!(vs.trade(id, 7, &mut bag), Ok(()));
        assert_eq!(bag.count("orvale:fertilizer"), 8);
        // Work brings the stock back.
        vs.list[0].mind = Mind::Work {
            left: 30.0,
            beat: 1.0,
        };
        vs.list[0].claim = Some([3, 1, 3]);
        for _ in 0..((super::super::trade::RESTOCK_WORK / TICK) as usize + 2) {
            let mut ev = Vec::new();
            think(&mut vs.list[0], &mut w, &senses([0.0, 1.0, 80.0]), &mut ev);
        }
        assert_eq!(vs.trade_view(id, &bag).unwrap().offers[0].left, STOCK);
    }

    #[test]
    fn a_claimed_block_is_worked_at_by_day() {
        let mut w = Flat {
            walls: HashSet::new(),
        };
        let mut vs = Villagers::new(11);
        let mut s = senses([0.0, 1.0, 80.0]);
        s.stations = vec![([3, 1, 3], Job::Toolwright)];
        let mut strokes = 0;
        for _ in 0..4000 {
            for e in vs.update(&mut w, &s, 0.05) {
                if let Event::Work { job, at, .. } = e {
                    assert_eq!(job, Job::Toolwright);
                    assert!((at[0] - 3.5).abs() < 0.01 && (at[2] - 3.5).abs() < 0.01);
                    strokes += 1;
                }
            }
        }
        assert!(strokes >= 20, "only {strokes} strokes in 200 s");
    }

    #[test]
    fn a_new_village_starts_at_home_employed_and_bedded() {
        let mut w = Flat {
            walls: HashSet::new(),
        };
        let mut s = senses([0.0, 1.0, 10.0]);
        s.expect_homes = true;
        s.stations = vec![
            ([6, 1, 0], Job::Grower),
            ([-6, 1, 3], Job::Smelter),
            ([0, 1, 8], Job::Weaver),
        ];
        s.beds = vec![
            ([7, 1, 2], [1, 0]),
            ([-7, 1, 4], [1, 0]),
            ([1, 1, 9], [1, 0]),
        ];
        let mut vs = Villagers::new(3);
        vs.update(&mut w, &s, 0.05);
        assert_eq!(vs.list.len(), POPULATION);
        let employed: Vec<&Villager> = vs
            .list
            .iter()
            .filter(|v| v.key.job != Job::Wanderer)
            .collect();
        assert_eq!(employed.len(), 3, "one villager per job block");
        for v in employed {
            let c = v.claim.expect("an employed villager holds its block");
            assert!(
                flat(cell_centre(c), v.body.feet) < 2.0,
                "starts beside its block"
            );
            assert!(v.bed.is_some(), "and has a bed");
        }
        // With homes expected and none loaded yet, the village waits rather than filling with Wanderers.
        let mut empty = senses([0.0, 1.0, 10.0]);
        empty.expect_homes = true;
        let mut late = Villagers::new(3);
        late.update(&mut w, &empty, 0.05);
        assert!(late.list.is_empty());
    }

    #[test]
    fn a_grower_cuts_ripe_crops_carries_at_most_16_and_fills_the_barrel() {
        let mut w = Flat {
            walls: HashSet::new(),
        };
        // A bin, a barrel beside it, and a field of ripe crops 4 to 9 blocks off.
        let bin = [0, 1, 0];
        let barrel = [2, 1, 0];
        let mut vs = Villagers::new(11);
        let mut s = senses([0.0, 1.0, 80.0]);
        s.stations = vec![(bin, Job::Grower)];
        s.barrels = vec![barrel];
        for x in 4..10 {
            for z in 0..3 {
                s.crops.push(([x, 1, z], true));
            }
        }
        let total = s.crops.len();
        let (mut reaps, mut deposits, mut delivered, mut given) = (0, 0, 0, 0);
        for _ in 0..4000 {
            for e in vs.update(&mut w, &s, 0.05) {
                match e {
                    Event::Reap { id, cell } => {
                        let at = [cell[0], cell[1] + 1, cell[2]];
                        if let Some(c) = s.crops.iter_mut().find(|(c, _)| *c == at) {
                            assert!(c.1, "cut a crop that was not ripe");
                            c.1 = false;
                            reaps += 1;
                            vs.give(id, "orvale:wheat", 4);
                            given += 4;
                        }
                    }
                    Event::Deposit { id, cell } => {
                        assert_eq!(cell, barrel);
                        deposits += 1;
                        delivered += vs.take_hand(id).iter().map(|(_, n)| n).sum::<u32>();
                    }
                    _ => {}
                }
            }
            for v in &vs.list {
                let held: u32 = v.hand.iter().map(|(_, n)| n).sum();
                assert!(held <= HAND, "carries {held}");
            }
        }
        assert_eq!(reaps, total, "every ripe crop is cut once in 200 s");
        assert!(deposits >= 2, "only {deposits} trips to the barrel");
        let left: u32 = vs.list.iter().flat_map(|v| &v.hand).map(|(_, n)| n).sum();
        assert_eq!(delivered + left, given, "nothing is lost on the way");
    }

    #[test]
    fn a_grower_tills_gaps_and_feeds_growing_crops_with_bone_meal() {
        let mut w = Flat {
            walls: HashSet::new(),
        };
        let mut vs = Villagers::new(11);
        let mut s = senses([0.0, 1.0, 80.0]);
        s.stations = vec![([0, 1, 0], Job::Grower)];
        s.barrels = vec![[2, 1, 0]];
        s.crops = vec![([6, 1, 0], false), ([8, 1, 0], false)];
        s.gaps = vec![[7, 1, 0]];
        vs.update(&mut w, &s, 0.0);
        let id = vs.list[0].id;
        vs.give_meal(id, 2);
        let (mut tills, mut meals, mut gaps_filled) = (0, 0, false);
        for _ in 0..2400 {
            if gaps_filled {
                s.gaps.clear();
            }
            for e in vs.update(&mut w, &s, 0.05) {
                match e {
                    Event::Till { cell, .. } => {
                        assert_eq!(cell, [7, 1, 0]);
                        tills += 1;
                        // The world sows it, so it is a crop now and no longer a gap.
                        gaps_filled = true;
                    }
                    Event::Fertilize { cell, .. } => {
                        assert!(cell == [6, 1, 0] || cell == [8, 1, 0]);
                        meals += 1;
                    }
                    _ => {}
                }
            }
        }
        assert_eq!(tills, 1, "the gap is tilled once");
        assert_eq!(meals, 2, "one bone meal per stroke, two in hand");
    }

    #[test]
    fn a_house_grower_farms_the_field_that_has_the_barrel() {
        let mut w = Flat {
            walls: HashSet::new(),
        };
        let mut vs = Villagers::new(11);
        let mut s = senses([0.0, 1.0, 80.0]);
        s.stations = vec![([0, 1, 0], Job::Grower)];
        // The barrel and its field are 25 blocks from the bin, far beyond the bin's own 12 blocks.
        s.barrels = vec![[25, 1, 0]];
        s.crops = vec![([27, 1, 2], true)];
        let mut reaped = false;
        for _ in 0..3000 {
            reaped |= vs
                .update(&mut w, &s, 0.05)
                .iter()
                .any(|e| matches!(e, Event::Reap { .. }));
        }
        assert!(reaped, "the Grower never went out to the farm's field");
    }

    #[test]
    fn a_grower_with_no_barrel_does_no_field_work() {
        let mut w = Flat {
            walls: HashSet::new(),
        };
        let mut vs = Villagers::new(11);
        let mut s = senses([0.0, 1.0, 80.0]);
        s.stations = vec![([0, 1, 0], Job::Grower)];
        s.crops = vec![([5, 1, 0], true)];
        for _ in 0..1500 {
            for e in vs.update(&mut w, &s, 0.05) {
                assert!(!matches!(e, Event::Reap { .. }));
            }
        }
    }

    #[test]
    fn at_night_they_go_to_bed_and_get_up_at_dawn() {
        let mut w = Flat {
            walls: HashSet::new(),
        };
        let mut vs = Villagers::new(13);
        let mut s = senses([0.0, 1.0, 80.0]);
        // Two beds, heads to the north (step 0, -1).
        s.beds = vec![([4, 1, 4], [0, -1]), ([-4, 1, -6], [0, -1])];
        vs.update(&mut w, &s, 0.0);
        s.daylight = 0.1;
        for _ in 0..1200 {
            vs.update(&mut w, &s, 0.05);
        }
        let sleepers: Vec<_> = vs
            .list
            .iter()
            .filter(|v| matches!(v.mind, Mind::Sleep))
            .collect();
        assert_eq!(sleepers.len(), 2, "one sleeper per bed");
        for v in &sleepers {
            let (head, _) = v.bed.unwrap();
            assert!(flat(v.body.feet, cell_centre(head)) < 2.0);
        }
        let shown = vs.shown();
        assert!(
            shown.iter().filter(|x| x.pose.lean < -1.4).count() == 2,
            "they lie flat"
        );
        s.daylight = 1.0;
        vs.update(&mut w, &s, 0.1);
        assert!(vs.list.iter().all(|v| !matches!(v.mind, Mind::Sleep)));
    }

    #[test]
    fn a_post_with_a_bench_and_bed_works_by_day_and_sleeps_at_night() {
        // The Garden's senses hold no job blocks or beds: a post's own bench and bed must not be dropped as "lost".
        let mut w = Flat {
            walls: HashSet::new(),
        };
        let mut vs = Villagers::new(21);
        let mut s = senses([0.0, 1.0, 80.0]);
        vs.update(&mut w, &s, 0.0);
        vs.list.truncate(1);
        let v = &mut vs.list[0];
        v.post = Some(0);
        v.key.job = Job::Fletcher;
        v.temper = crate::villagers::garden::Temper::Potter;
        v.claim = Some([6, 1, 6]);
        v.bed = Some(([-6, 1, -6], [0, -1]));
        v.anchor = cell_centre([6, 1, 6]);
        v.body.feet = [0.5, 1.0, 0.5];
        // Day: it walks to the bench and works there.
        let mut worked = false;
        for _ in 0..4000 {
            vs.update(&mut w, &s, 0.05);
            worked |= matches!(vs.list[0].mind, Mind::Work { .. });
        }
        assert!(worked, "it works at its bench by day");
        assert_eq!(vs.list[0].claim, Some([6, 1, 6]));
        assert!(vs.list[0].bed.is_some());
        // Night: it goes to its bed and sleeps; at dawn it gets up.
        s.daylight = 0.1;
        for _ in 0..2400 {
            vs.update(&mut w, &s, 0.05);
        }
        assert!(matches!(vs.list[0].mind, Mind::Sleep), "asleep at night");
        s.daylight = 1.0;
        vs.update(&mut w, &s, 0.1);
        assert!(!matches!(vs.list[0].mind, Mind::Sleep));
    }

    #[test]
    fn a_zombie_at_the_bedside_wakes_a_sleeper() {
        let mut w = Flat {
            walls: HashSet::new(),
        };
        let mut vs = Villagers::new(17);
        let mut s = senses([0.0, 1.0, 80.0]);
        s.beds = vec![([4, 1, 4], [0, -1])];
        s.daylight = 0.1;
        for _ in 0..1200 {
            vs.update(&mut w, &s, 0.05);
        }
        let i = vs
            .list
            .iter()
            .position(|v| matches!(v.mind, Mind::Sleep))
            .expect("a sleeper");
        let f = vs.list[i].body.feet;
        s.threats = vec![[f[0] + 2.0, 1.0, f[2]]];
        vs.update(&mut w, &s, 0.05);
        assert!(matches!(vs.list[i].mind, Mind::Flee { .. }));
    }

    #[test]
    fn talking_cycles_topics_and_holds_them() {
        let mut w = Flat {
            walls: HashSet::new(),
        };
        let mut vs = Villagers::new(21);
        let s = senses([0.0, 1.0, 80.0]);
        vs.update(&mut w, &s, 0.0);
        let (id, f) = (vs.list[0].id, vs.list[0].body.feet);
        let me = [f[0] + 2.0, f[1], f[2]];
        let a = vs.talk_to(id, me, 1.0).expect("an answer");
        let b = vs.talk_to(id, me, 1.0).expect("an answer");
        assert_ne!(a, b);
        assert!(a.contains(&vs.list[0].name));
        assert!(
            vs.talk_to(id, [f[0] + 30.0, f[1], f[2]], 1.0).is_none(),
            "too far"
        );
        let eye = [me[0], me[1] + 1.6, me[2]];
        let aim = vs.aimed(eye, [-0.9, -0.3, 0.0], 5.0);
        assert_eq!(aim.map(|a| a.0), Some(id));
    }

    #[test]
    fn the_player_gets_a_wave() {
        let mut w = Flat {
            walls: HashSet::new(),
        };
        let mut vs = Villagers::new(9);
        let s = senses([0.0, 1.0, 80.0]);
        vs.update(&mut w, &s, 0.0);
        let v = vs.list[2].body.feet;
        let s = senses([v[0] + 2.0, v[1], v[2]]);
        let ev = vs.update(&mut w, &s, 0.05);
        assert!(ev.iter().any(
            |e| matches!(e, Event::Murmur { id, line: Line::Greet, .. } if *id == vs.list[2].id)
        ));
    }
    /// A flat world with doors in some cells.
    struct Doored {
        flat: Flat,
        doors: std::collections::HashMap<Cell, terrane_core::door::Door>,
    }
    impl Ground for Doored {
        fn solid(&mut self, x: i32, y: i32, z: i32) -> bool {
            Ground::solid(&mut self.flat, x, y, z)
        }
        fn water(&mut self, _: i32, _: i32, _: i32) -> bool {
            false
        }
    }
    impl World for Doored {
        fn top(&mut self, x: i32, z: i32, from: i32) -> Option<i32> {
            self.flat.top(x, z, from)
        }
        fn biome(&mut self, _: i32, _: i32) -> Biome {
            Biome::Meadow
        }
        fn door(&mut self, x: i32, y: i32, z: i32) -> Option<terrane_core::door::Door> {
            self.doors.get(&[x, y, z]).copied()
        }
    }

    #[test]
    fn a_door_on_the_way_is_opened_and_shut_behind() {
        use terrane_core::door::Door;
        use terrane_core::model::Dir;
        // Walking +x through (2, 1, 0): the shut door's slab faces along x.
        let shut = Door {
            edge: Dir::East,
            toward: Dir::North,
        };
        let mut w = Doored {
            flat: Flat {
                walls: HashSet::new(),
            },
            doors: [([2, 1, 0], shut)].into(),
        };
        let mut vs = Villagers::new(5);
        vs.update(&mut w.flat, &senses([0.0, 1.0, 10.0]), 0.0);
        let v = &mut vs.list[0];
        let path: Vec<Cell> = (0..6).map(|x| [x, 1, 0]).collect();
        let mut events = Vec::new();
        let mut swings = 0;
        for step in 0..60 {
            let x = step as f32 * 0.1;
            v.body.feet = [x + 0.5, 1.0, 0.5];
            let at = path
                .iter()
                .position(|c| c[0] as f32 + 0.5 > x)
                .unwrap_or(path.len());
            v.mind = Mind::Walk {
                path: path.clone(),
                at,
                stuck: 0.0,
            };
            events.clear();
            doors(v, &mut w, &mut events);
            for e in &events {
                if let Event::Door { cell } = e {
                    let d = w.doors[cell];
                    w.doors.insert(*cell, d.toggled());
                    swings += 1;
                }
            }
            if (1.0..1.8).contains(&x) {
                assert_eq!(
                    w.doors[&[2, 1, 0]],
                    shut.toggled(),
                    "open while passing at x {x}"
                );
            }
        }
        assert_eq!(swings, 2);
        assert_eq!(w.doors[&[2, 1, 0]], shut, "shut again behind");
    }
}

#[cfg(test)]
mod bench {
    use super::*;
    use crate::villagers::path::tests::Flat;
    use std::collections::HashSet;

    /// `cargo test --release -p orvale_core villager_tick_cost -- --ignored --nocapture`: the cost of one frame of the
    /// village (nine people wandering, poses for drawing) on a flat world.
    #[test]
    #[ignore]
    fn villager_tick_cost() {
        let mut w = Flat {
            walls: HashSet::new(),
        };
        let mut vs = Villagers::new(3);
        let mut s = Senses {
            player: [0.0, 1.0, 30.0],
            social: true,
            daylight: 1.0,
            ..Default::default()
        };
        s.stations = vec![
            ([3, 1, 3], Job::Weaver),
            ([-6, 1, 2], Job::Cook),
            ([8, 1, -5], Job::Smelter),
        ];
        for _ in 0..200 {
            vs.update(&mut w, &s, 1.0 / 60.0);
        }
        let n = 6000;
        let t = std::time::Instant::now();
        for _ in 0..n {
            vs.update(&mut w, &s, 1.0 / 60.0);
            std::hint::black_box(vs.shown());
        }
        let us = t.elapsed().as_secs_f64() * 1e6 / n as f64;
        println!(
            "villagers: {} people, {us:.1} us per frame (update + shown)",
            vs.list.len()
        );
    }
}
