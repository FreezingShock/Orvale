//! The Garden's people (20 Dec 2026, Nate): five villagers stand about the Garden's arrival green. Three hand out
//! repeatable crop quests (wheat, barley, corn), one starts a longer story that the upgraded quest system will carry
//! on, and one keeps a market stall. Some stand where they are; the rest potter, and only now and then.
//!
//! Fixed posts, the same on every visit (the Garden is one fixed map). Words in the Orvale voice: warm, a little wry.
use super::Job;

/// The coin quests pay in.
pub const MARK: &str = "orvale:hearth_mark";

/// How a villager spends its idle time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Temper {
    /// The village's way: wanders round its anchor, gestures often.
    #[default]
    Roam,
    /// Stands at its post, turning to look about; a gesture now and then, never a walk.
    Still,
    /// Mostly idle; once in a while a few steps or a small task close by, then idle again.
    Potter,
}

/// A repeatable crop quest: bring `count` of `crop`, get `reward` Marks. Taken again as often as liked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CropQuest {
    pub key: &'static str,
    pub crop: &'static str,
    pub crop_name: &'static str,
    pub count: u32,
    pub reward: u32,
    /// What the giver wants it for, in their words.
    pub why: &'static str,
    /// The colour the quest's crops light up in while it is taken (`highlight`), and its marker over the giver.
    pub tint: [u8; 3],
}

impl CropQuest {
    /// The ripe crop of this quest as a highlight family, in the quest's colour.
    pub fn highlight(&self) -> Option<(crate::highlight::Family, [u8; 3])> {
        let word = format!("ripe_{}", self.crop.strip_prefix("orvale:")?);
        let (family, _) = crate::highlight::parse_spec(&word)?;
        Some((family, self.tint))
    }

    /// The quest crop at every growth stage in a slightly dimmed tint, then the ripe ones in full: a Grower reaps and resows the
    /// rows near the homestead, so the crop you need may stand young there and ripe only in far fields (PC, 20 Dec).
    pub fn highlights(&self) -> Vec<(crate::highlight::Family, [u8; 3])> {
        let Some((ripe, tint)) = self.highlight() else {
            return Vec::new();
        };
        let crate::highlight::Family::Ripe(crop) = ripe else {
            return vec![(ripe, tint)];
        };
        let dim = tint.map(|c| (u16::from(c) * 17 / 20) as u8);
        vec![(crate::highlight::Family::Crop(crop), dim), (ripe, tint)]
    }
}

/// What a Garden villager does when talked to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Quest(CropQuest),
    /// The start of a questline (the quest menu upgrade will carry it on).
    Story,
    /// A market stall: small talk and a shop.
    Market,
    /// The Weaver at her loom: small talk about cloth, and a shop.
    Weave,
    /// The plaza market stall (`garden_layout::market`): buys crops for Marks, sells seeds and decor.
    Stall,
    /// The village elder who leads the first hour (`hub::first_hour`).
    Elder,
}

/// One villager's fixed place in the Garden.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Post {
    /// Column (x, z) it stands on; the nearest standable cell is used.
    pub at: [i32; 2],
    /// Which way it faces when it stands (radians, 0 = +x, pi/2 = +z).
    pub facing: f32,
    pub job: Job,
    pub temper: Temper,
    pub role: Role,
    pub name: &'static str,
}

pub const WHEAT: CropQuest = CropQuest {
    key: "garden_wheat",
    crop: "orvale:wheat",
    crop_name: "Wheat",
    count: 32,
    reward: 5,
    why: "The mill by the east barn runs dry by noon.",
    tint: [96, 230, 110],
};
pub const BARLEY: CropQuest = CropQuest {
    key: "garden_barley",
    crop: "orvale:barley",
    crop_name: "Barley",
    count: 32,
    reward: 5,
    why: "Barley for the malt house, and a little for the horses if they ask nicely.",
    tint: [90, 215, 240],
};
pub const CORN: CropQuest = CropQuest {
    key: "garden_corn",
    crop: "orvale:corn",
    crop_name: "Corn",
    count: 24,
    reward: 6,
    why: "Corn for the harvest supper. Nobody's ever had too much corn at a supper.",
    tint: [245, 110, 200],
};

/// The village elder, on the paving between the spawn and the cairn. `at` is filled in from the plaza's centre.
pub const ELDER: Post = Post {
    at: [-12, 2],
    facing: std::f32::consts::PI,
    job: Job::Lorekeeper,
    temper: Temper::Still,
    role: Role::Elder,
    name: "Rowan",
};

/// Facing the player as they walk in from the portal (the island lies to -z).
const TO_PORTAL: f32 = std::f32::consts::FRAC_PI_2;

/// The five posts: two on the arrival plaza by the portal (`garden_layout::SPAWN` = (0, 198)), three on the paths
/// either side of the avenue going in.
pub const POSTS: [Post; 8] = [
    Post {
        at: crate::garden_layout::world_col(
            crate::garden_layout::grower_homestead::X,
            crate::garden_layout::grower_homestead::Z,
            6,
            -3,
        ),
        facing: TO_PORTAL,
        job: Job::Grower,
        temper: Temper::Still,
        role: Role::Quest(WHEAT),
        name: "Hallie",
    },
    Post {
        at: crate::garden_layout::world_col(
            crate::garden_layout::grower_homestead::X,
            crate::garden_layout::grower_homestead::Z,
            6,
            -1,
        ),
        facing: TO_PORTAL,
        job: Job::Grower,
        temper: Temper::Potter,
        role: Role::Quest(BARLEY),
        name: "Bertram",
    },
    Post {
        at: crate::garden_layout::world_col(
            crate::garden_layout::grower_homestead::X,
            crate::garden_layout::grower_homestead::Z,
            6,
            1,
        ),
        facing: TO_PORTAL,
        job: Job::Grower,
        temper: Temper::Potter,
        role: Role::Quest(CORN),
        name: "Wenna",
    },
    Post {
        // In the yard of his study (`garden_layout::study`, site (49, 178)); his house is in `HOMES`.
        at: crate::garden_layout::world_col(
            crate::garden_layout::study::X,
            crate::garden_layout::study::Z,
            0,
            6,
        ),
        facing: TO_PORTAL,
        job: Job::Lorekeeper,
        temper: Temper::Potter,
        role: Role::Story,
        name: "Old Fennick",
    },
    Post {
        // The Cook's doorstep; her home (`HOMES`) is the cookhouse behind it.
        at: crate::garden_layout::world_col(-66, 188, 0, 4),
        facing: TO_PORTAL,
        job: Job::Cook,
        temper: Temper::Potter,
        role: Role::Market,
        name: "Isabel",
    },
    // The Weaver stands at her loom inside her cottage (`garden_layout::weaver`) by day and sleeps in its bed.
    Post {
        at: crate::garden_layout::weaver::post_column(),
        facing: -std::f32::consts::FRAC_PI_2,
        job: Job::Weaver,
        temper: Temper::Potter,
        role: Role::Weave,
        name: "Maren",
    },
    // Corin lives in the Fletcher's Lodge (`garden_layout::fletcher`): bench by day, bed by night.
    Post {
        at: crate::garden_layout::world_col(
            crate::garden_layout::fletcher::FX,
            crate::garden_layout::fletcher::FZ,
            0,
            -1,
        ),
        facing: TO_PORTAL,
        job: Job::Fletcher,
        temper: Temper::Potter,
        role: Role::Market,
        name: "Corin",
    },
    // The market stall's keeper stands behind its counter (`garden_layout::market`), facing the plaza.
    Post {
        at: crate::garden_layout::world_col(
            crate::garden_layout::market::X,
            crate::garden_layout::market::Z,
            crate::garden_layout::market::KEEPER.0,
            crate::garden_layout::market::KEEPER.1,
        ),
        facing: 0.0,
        job: Job::Cook,
        temper: Temper::Still,
        role: Role::Stall,
        name: "Tobin",
    },
];

/// A villager's own house: the cells of its job block and its bed, as columns (the floor's y comes from the layout).
/// A post with a home holds that block and bed from the start, so its routine runs there: work by day, idle,
/// sleep by night. Looked up by name so each trade's thread adds one line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Home {
    /// The job block's column (x, z).
    pub block: [i32; 2],
    /// The bed's head column and the step from foot to head.
    pub bed: [i32; 2],
    pub bed_step: [i32; 2],
}

const fn grower_home(i: usize) -> Home {
    use crate::garden_layout::grower_homestead as g;
    Home {
        block: crate::garden_layout::world_col(g::X, g::Z, g::BINS[i][0], g::BINS[i][1]),
        bed: crate::garden_layout::world_col(g::X, g::Z, g::BED_HEADS[i][0], g::BED_HEADS[i][1]),
        bed_step: crate::garden_layout::world_step(g::X, g::Z, g::BED_STEP[0], g::BED_STEP[1]),
    }
}

const fn weaver_home() -> Home {
    use crate::garden_layout::weaver as w;
    Home {
        block: crate::garden_layout::world_col(w::X, w::Z, w::LOOM.0, w::LOOM.1),
        bed: crate::garden_layout::world_col(w::X, w::Z, w::BED_HEAD.0, w::BED_HEAD.1),
        bed_step: crate::garden_layout::world_step(w::X, w::Z, 0, -1),
    }
}

const fn fletcher_home() -> Home {
    use crate::garden_layout::fletcher as f;
    Home {
        block: crate::garden_layout::world_col(f::FX, f::FZ, f::BENCH[0], f::BENCH[1]),
        bed: crate::garden_layout::world_col(f::FX, f::FZ, f::BED_HEAD[0], f::BED_HEAD[1]),
        bed_step: crate::garden_layout::world_step(
            f::FX,
            f::FZ,
            f::BED_HEAD[0] - f::BED_FOOT[0],
            f::BED_HEAD[1] - f::BED_FOOT[1],
        ),
    }
}

/// The homes, by villager name.
pub const HOMES: &[(&str, Home)] = &[
    ("Hallie", grower_home(0)),
    ("Bertram", grower_home(1)),
    ("Wenna", grower_home(2)),
    // The study's lectern (floor row dz -2) and the bed along its east wall (head south, foot north).
    ("Old Fennick", fennick_home()),
    // The cookhouse (`garden_layout::cookhouse`): cutting board on the back wall, bed on the east side.
    (
        "Isabel",
        Home {
            block: crate::garden_layout::world_col(-66, 188, -1, -2),
            bed: crate::garden_layout::world_col(-66, 188, 3, -1),
            bed_step: crate::garden_layout::world_step(-66, 188, 0, -1),
        },
    ),
    ("Maren", weaver_home()),
    ("Corin", fletcher_home()),
];

const fn fennick_home() -> Home {
    use crate::garden_layout::study as s;
    Home {
        block: crate::garden_layout::world_col(s::X, s::Z, 0, s::LECTERN_DZ),
        bed: crate::garden_layout::world_col(s::X, s::Z, s::BED_DX, s::BED_HEAD_DZ),
        bed_step: crate::garden_layout::world_step(s::X, s::Z, 0, 1),
    }
}

/// The home of the villager called `name`.
pub fn home_of(name: &str) -> Option<Home> {
    HOMES.iter().find(|(n, _)| *n == name).map(|(_, h)| *h)
}

/// The start of the story villager's questline, one page of talk per ask. The rest comes with the quest menu upgrade.
pub const STORY: &[&str] = &[
    "Troubled? Hm. Perhaps. The Garden grows whatever you cut, you've seen that. Cut a stalk and it's back before you blink. \
     It wasn't always so.",
    "When I was young the fields were ordinary. Seasons, weeds, bad years. Then the old keeper planted something at the \
     heart of the island, under the big oak, and the soil has been generous ever since.",
    "Generous soil asks for something back. Lately the regrowth's come slower in the far plots, and the scarecrows \
     face the wrong way of a morning. I don't like it.",
    "I'll need a pair of steady hands to look into it. Not today. Come back when the fields are settled and I'll tell \
     you where to start.",
];

/// What the story villager says once the tale is told, by how many of the Garden chapter's quests are done (the
/// Hearthbook's Quests page, `hub::quests`). Index 0 to 4.
pub const STAGE: [&str; 5] = [
    "Start with the rows. Wheat, barley and corn in good numbers from every one, and the Hearthbook will keep the count. \
     Then we'll talk about the far plots.",
    "Settled, then. Good. The far plots next: work them, wheat mostly, and let your hands learn the trade.",
    "The scarecrows turned again last night. Keep the barley and the corn coming, and watch which way they face.",
    "Only the big oak is left. I can't ask more of you than that, but I'd not go down without a steady hand.",
    "You've done all of it. The soil's generous again, or generous enough. Thank you, friend.",
];

/// The story villager's line at `done` finished Garden quests.
pub fn stage_line(done: usize) -> &'static str {
    STAGE[done.min(STAGE.len() - 1)]
}

const FAREWELL: &[&str] = &[
    "Mind how you go.",
    "Sun on your back, friend.",
    "Off you go, then. Don't trample the rows.",
    "Come by again.",
    "Safe roads.",
];

/// The opening words for a Garden role.
pub fn greeting(role: Role, name: &str, taken: bool, done: u32) -> String {
    match role {
        // The elder's words follow the guide's step (`dialogue::elder_line`).
        Role::Elder => String::new(),
        Role::Quest(q) if taken => format!(
            "Back already? I'm still after {} {}. No rush, the fields aren't going anywhere.",
            q.count, q.crop_name
        ),
        Role::Quest(q) if done > 0 => format!(
            "There's my favourite pair of hands. {} {} you've brought me so far, I'm counting.",
            done * q.count,
            q.crop_name
        ),
        Role::Quest(_) => format!("Morning! I'm {name}. These are my rows, more or less."),
        Role::Story => format!(
            "Ah. Another visitor through the portal. I'm {name}. I've tended this Garden longer than it's had a name."
        ),
        Role::Weave => format!(
            "Mind the thread, it's wet from the vat. I'm {name}. Every cloth in the Garden passed through this loom."
        ),
        Role::Stall => format!(
            "Bring me your harvest and I'll pay in Marks, fair weight. Seeds and a little colour for the plaza too. I'm {name}."
        ),
        Role::Market => format!(
            "Fresh bread, warm pies, the odd jar of something. I'm {name}, and this is the best stall in the Garden."
        ),
    }
}

/// The ask when a quest is taken.
pub fn ask(q: CropQuest, done: u32) -> String {
    let again = if done > 0 { "Same again? " } else { "" };
    format!(
        "{again}Bring me {} {} and I'll pay you {} Hearth Marks. {}",
        q.count, q.crop_name, q.reward, q.why
    )
}

/// The thanks on a hand-in.
pub fn thanks(q: CropQuest, done: u32) -> String {
    let extra = match done % 3 {
        0 => "Lovely, every one of them.",
        1 => "You've a good eye for a ripe stalk.",
        _ => "I'll put the kettle on for you next time.",
    };
    format!(
        "{} {}, counted and sound. {extra} Here's your {} Marks.",
        q.count, q.crop_name, q.reward
    )
}

/// The answer when the bag is short.
pub fn short(q: CropQuest, have: u32) -> String {
    match have {
        0 => format!(
            "You've no {} on you. The fields are just there, help yourself.",
            q.crop_name
        ),
        n => format!(
            "That's {n} {}. I need {}, so another {} will do it.",
            q.crop_name,
            q.count,
            q.count - n
        ),
    }
}

/// A goodbye line.
pub fn farewell(id: u32, n: u32) -> &'static str {
    FAREWELL[((id as usize).wrapping_mul(7) + n as usize) % FAREWELL.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_crop_quests_one_story_one_market() {
        let quests: Vec<_> = POSTS
            .iter()
            .filter_map(|p| match p.role {
                Role::Quest(q) => Some(q.crop),
                _ => None,
            })
            .collect();
        assert_eq!(quests, ["orvale:wheat", "orvale:barley", "orvale:corn"]);
        assert_eq!(POSTS.iter().filter(|p| p.role == Role::Story).count(), 1);
        assert!(POSTS.len() >= 5);
    }

    #[test]
    fn every_post_stands_on_open_ground() {
        use crate::garden_layout::{column, Zone};
        for p in POSTS {
            let c = column(p.at[0], p.at[1]).unwrap();
            assert!(
                matches!(
                    c.zone,
                    Zone::Plaza | Zone::Path | Zone::Avenue | Zone::Building
                ),
                "{} on {:?}",
                p.name,
                c.zone
            );
            assert!(c.water.is_none());
        }
    }

    #[test]
    fn each_quest_lights_its_own_ripe_crop_in_its_own_colour() {
        let tints: Vec<_> = [WHEAT, BARLEY, CORN]
            .iter()
            .map(|q| q.highlight().expect("a crop family").1)
            .collect();
        assert_eq!(tints.len(), 3);
        assert!(tints[0] != tints[1] && tints[1] != tints[2] && tints[0] != tints[2]);
        assert!(!crate::highlight::props(&[WHEAT.highlight().unwrap()]).is_empty());
    }

    #[test]
    fn quest_crops_are_the_crops_drops() {
        assert_eq!(CORN.crop, crate::crops::CORN);
    }

    #[test]
    fn only_the_five_trades_live_in_the_garden() {
        for p in POSTS {
            assert!(
                matches!(
                    p.job,
                    Job::Fletcher | Job::Cook | Job::Grower | Job::Weaver | Job::Lorekeeper
                ),
                "{} is a {:?}",
                p.name,
                p.job
            );
        }
    }

    #[test]
    fn homes_match_the_building() {
        use crate::garden_layout::{cell, column, Cell};
        let mut blocks = Vec::new();
        for (name, h) in HOMES {
            let y = |c: [i32; 2]| column(c[0], c[1]).unwrap().top + 1;
            let job = POSTS.iter().find(|p| p.name == *name).unwrap().job;
            let block = cell(h.block[0], y(h.block), h.block[1]);
            assert!(
                matches!(block, Cell::Block(n) if crate::villagers::jobs::job_for_block(n) == Some(job)),
                "{name}'s block {block:?}"
            );
            let bed_n = |c: Cell| match c {
                // Shape 0 is the plain `<colour>_bed`.
                Cell::Block(n) if n.ends_with("_bed") => Some(0),
                Cell::Block(n) => n.rsplit('_').next().and_then(|d| d.parse::<u8>().ok()),
                _ => None,
            };
            let head = bed_n(cell(h.bed[0], y(h.bed), h.bed[1]));
            let foot = bed_n(cell(
                h.bed[0] - h.bed_step[0],
                y(h.bed),
                h.bed[1] - h.bed_step[1],
            ));
            assert!(
                head.is_some_and(|n| n % 2 == 1) && foot == head.map(|n| n - 1),
                "{name}'s bed: head {head:?} foot {foot:?}"
            );
            assert!(!blocks.contains(&h.block), "one job block each");
            blocks.push(h.block);
            assert!(POSTS.iter().any(|p| p.name == *name));
        }
    }

    #[test]
    fn some_stand_still_and_some_potter() {
        assert!(POSTS.iter().any(|p| p.temper == Temper::Still));
        assert!(POSTS.iter().any(|p| p.temper == Temper::Potter));
    }
}
