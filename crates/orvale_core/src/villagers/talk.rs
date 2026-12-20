//! What villagers say. Short lines, warm and a little wry, in the Orvale voice: the hearth, the Veil, the sunset light.
//! Each trade has its own lines about its work; everyone shares the greetings, frights and night lines.
//!
//! A line is picked from the villager's id and a counter, so the same villager does not repeat itself in a row and
//! two villagers greeting at once say different things. `{name}` in a line is the speaker's own name.
//!
//! HOOK (shops, later): `Topic::Trade` is where a shop or a Hearth Order board opens; for now it answers with a line
//! that says the stall is not open yet.
use super::sim::Line;
use super::Job;

/// What the player asked about, cycling with each right-click while talking.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Topic {
    Hello,
    Work,
    News,
    Trade,
}

impl Topic {
    pub const ORDER: [Topic; 4] = [Topic::Hello, Topic::Work, Topic::News, Topic::Trade];

    pub fn next(self) -> Topic {
        let i = Self::ORDER.iter().position(|t| *t == self).unwrap_or(0);
        Self::ORDER[(i + 1) % Self::ORDER.len()]
    }
}

const GREET: &[&str] = &[
    "Evening light suits the plaza, doesn't it?",
    "Well met, traveller.",
    "Mind the cairn. It minds you back.",
    "Ah, a new face. Welcome to the hearth.",
    "Good day to you!",
    "You look like you've walked far.",
    "Stay a while. The kettle's always on somewhere.",
];

const FRIGHT: &[&str] = &[
    "Zombie! Run!",
    "Not again...",
    "Back, you!",
    "Help! Someone!",
    "To the houses!",
];

const IDLE: &[&str] = &[
    "Hm.",
    "Lovely weather for it.",
    "Now where did I put that...",
    "The sky's turning gold again.",
    "Mm-hm.",
];

const NEWS: &[&str] = &[
    "They say the Veil thins past the far ridge. I don't go that way.",
    "A Delver came through at dawn, covered in grey dust. Didn't say a word.",
    "The well water's sweet this season.",
    "Lanterns burned blue last night, just for a breath. Odd.",
    "Zombies are bolder away from the plaza. Keep to the light.",
    "Someone keeps moving my barrels. I know it's you.",
];

/// Lines about each trade's work.
fn work_lines(job: Job) -> &'static [&'static str] {
    match job {
        Job::Wanderer => &[
            "No trade yet. I'm waiting for the right bench to call to me.",
            "Build a workstation and I might just take it up.",
        ],
        Job::Grower => &[
            "Compost is just patience you can smell.",
            "The barley's coming up thick this year.",
        ],
        Job::Angler => &[
            "Fish bite best when you're not looking.",
            "This barrel's half bream and half stories.",
        ],
        Job::Smokehand => &[
            "Low fire, long hours. That's the secret.",
            "Smoke gets in everything. Even my dreams.",
        ],
        Job::Cook => &[
            "A sharp knife and a dull day, that's my wish.",
            "Stew's on. It's always on.",
        ],
        Job::Smelter => &[
            "Ore in, ingots out. Simple as breathing.",
            "Keep back from the mouth, it bites.",
        ],
        Job::Armourer => &[
            "A good plate rings like a bell when it's true.",
            "Goggles down, sparks up.",
        ],
        Job::Toolwright => &[
            "A pick is only as good as the hand that tempered it.",
            "Three blows, a rest, three blows. That's the song.",
        ],
        Job::Bladewright => &[
            "Feel that edge? No, don't feel that edge.",
            "The wheel sings when the steel is right.",
        ],
        Job::Carpenter => &[
            "Measure twice. Then measure again, because I forgot.",
            "Every house here has a little of me in its beams.",
        ],
        Job::Mason => &[
            "Stone remembers. That's why we cut it kindly.",
            "Paths don't lay themselves.",
        ],
        Job::Weaver => &[
            "Warp and weft, warp and weft...",
            "This rose dye took a whole meadow of petals.",
        ],
        Job::Fletcher => &[
            "Three feathers, one straight shaft, no excuses.",
            "An arrow flies true if you make it want to.",
        ],
        Job::Lorekeeper => &[
            "Every Fold has its book. Most of them are unfinished.",
            "Quiet, please. The pages are listening.",
        ],
        Job::Wayfinder => &[
            "The map ends where your courage does.",
            "I've charted every hill but one. It keeps moving.",
        ],
        Job::Hearthseer => &[
            "The Veil writes in light. I only read it.",
            "Bring me gear and I'll tell you what it's dreaming of.",
        ],
    }
}

const TRADE: &[&str] = &[
    "My stall's not open yet. Come back when the market bell is hung.",
    "Trading? Not today, friend. Soon.",
];

const NIGHT: &[&str] = &[
    "It's late. Off to bed with you.",
    "Mind the dark out there.",
];

/// What the sky is doing as a villager talks: time of day, season (0 spring to 3 winter) and weather.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sky {
    pub night: bool,
    /// Hour of the day, 0 to 24.
    pub hour: f32,
    pub season: u8,
    pub rain: bool,
    pub snow: bool,
}

const RAIN: &[&str] = &[
    "Rain on the roofs. I do love the sound of it.",
    "Mind the mud, the paths drink the rain.",
    "The crops are glad of this rain, whatever the rest of us think.",
];
const SNOW: &[&str] = &[
    "Snow again! The lanterns look lovely in it.",
    "Keep your hands warm out there. Snow bites.",
    "Hear that hush? That's the snow.",
];
const MORNING: &[&str] = &[
    "Early light on the cairn. A good start to the day.",
    "Up with the sun, are we? Me too.",
];
const EVENING: &[&str] = &[
    "The sunset's something tonight, isn't it?",
    "Soon the lanterns need lighting. I like that hour.",
];
const SEASONS: [&[&str]; 4] = [
    &[
        "Everything's budding. Even the old hedge is trying.",
        "Spring air smells of turned earth.",
    ],
    &[
        "Long days, short shadows. Summer suits this place.",
        "Too hot to haggle, but I'll try.",
    ],
    &[
        "Leaves are turning. The whole valley's gone gold.",
        "Autumn harvest, my favourite noise: baskets filling.",
    ],
    &[
        "Winter's settling in. Stay close to a hearth.",
        "Frost on the water barrels this morning.",
    ],
];

/// A line about the weather, the hour or the season, or None when it has nothing to add. Weather wins over the hour,
/// and the hour over the season, so a rainy dusk talks about the rain; `n` rotates which of the three it falls on.
pub fn sky_line(s: Sky, id: u32, n: u32) -> Option<&'static str> {
    if s.night {
        return None;
    }
    let set: &[&str] = if s.snow {
        SNOW
    } else if s.rain {
        RAIN
    } else {
        match (id.wrapping_add(n)) % 3 {
            0 if (5.0..10.0).contains(&s.hour) => MORNING,
            0 if (17.0..21.0).contains(&s.hour) => EVENING,
            _ => SEASONS[(s.season as usize).min(3)],
        }
    };
    Some(pick(set, id, n))
}

fn pick<'a>(lines: &[&'a str], id: u32, n: u32) -> &'a str {
    let h = id
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add(n.wrapping_mul(0x85EB_CA77));
    lines[(h >> 7) as usize % lines.len()]
}

/// A short murmur for an event line.
pub fn murmur(line: Line, job: Job, id: u32, n: u32) -> String {
    let set = match line {
        Line::Greet => GREET,
        Line::Fright => FRIGHT,
        Line::Idle => IDLE,
    };
    let _ = job;
    pick(set, id, n).to_string()
}

/// What a villager answers on `topic`. `night` swaps the greeting for a night line.
pub fn answer(topic: Topic, job: Job, name: &str, id: u32, n: u32, night: bool) -> String {
    let line = match topic {
        Topic::Hello if night => pick(NIGHT, id, n).to_string(),
        Topic::Hello => format!(
            "I'm {name}, the {}. {}",
            job.name().to_lowercase(),
            pick(GREET, id, n)
        ),
        Topic::Work => pick(work_lines(job), id, n).to_string(),
        Topic::News => pick(NEWS, id, n).to_string(),
        Topic::Trade => pick(TRADE, id, n).to_string(),
    };
    line.replace("{name}", name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_trade_has_work_lines() {
        for j in Job::ALL {
            assert!(!work_lines(j).is_empty());
            let a = answer(Topic::Hello, j, "Mara", 3, 0, false);
            assert!(
                a.contains("Mara") && a.contains(&j.name().to_lowercase()),
                "{a}"
            );
        }
    }

    #[test]
    fn the_sky_changes_what_they_say() {
        let dry = Sky {
            hour: 12.0,
            season: 2,
            ..Sky::default()
        };
        let wet = Sky { rain: true, ..dry };
        let snow = Sky { snow: true, ..dry };
        assert!(RAIN.contains(&sky_line(wet, 3, 1).unwrap()));
        assert!(SNOW.contains(&sky_line(snow, 3, 1).unwrap()));
        assert!(SEASONS[2].contains(&sky_line(dry, 3, 1).unwrap()));
        assert_eq!(sky_line(Sky { night: true, ..dry }, 3, 1), None);
        for season in 0..4 {
            assert!(sky_line(Sky { season, ..dry }, 1, 0).is_some());
        }
    }

    #[test]
    fn topics_cycle_and_lines_vary() {
        assert_eq!(Topic::Trade.next(), Topic::Hello);
        let lines: std::collections::BTreeSet<_> = (0..20)
            .map(|n| murmur(Line::Greet, Job::Cook, 4, n))
            .collect();
        assert!(lines.len() > 2);
    }
}
