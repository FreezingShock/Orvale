//! Orvale's chat commands: the names, their arguments and what each one asks the game to do. The
//! generic parts (parsing, suggestions, the error text) live in `terrane_core::command`. The app
//! acts on the `Action` this returns.
//!
//! Commands in the table are the ones the game can carry out today. `/give` is not listed: items come
//! with the inventory.
use crate::cheats::{self, Op};
use crate::gameplay::inventory;
use crate::mode::GameMode;
use crate::stats::Stat;
use std::sync::OnceLock;
use terrane_core::command::{parse, Arg, ArgSpec, Choice, Error, Parsed, Spec, Value};
use terrane_core::coord::Coord;

/// Most of one item `/give` hands out in one line.
pub const GIVE_MAX: u64 = 1000;
/// The slowest and fastest `/speed` takes. 1 is normal.
pub const SPEED_RANGE: (f64, f64) = (0.25, 8.0);

/// Play styles. The game modes change lands with the character update.
pub const MODES: &[Choice] = &[
    Choice {
        value: "creative",
        blurb: "Fly, build freely, no damage",
    },
    Choice {
        value: "survival",
        blurb: "Gather, craft, take damage",
    },
    Choice {
        value: "adventure",
        blurb: "Play the world, no block breaking",
    },
    Choice {
        value: "spectator",
        blurb: "Fly through blocks, unseen",
    },
];

const GAMEMODE_ARGS: &[ArgSpec] = &[ArgSpec {
    name: "mode",
    kind: Arg::Choice(MODES),
    optional: false,
}];
const TP_ARGS: &[ArgSpec] = &[
    ArgSpec {
        name: "x",
        kind: Arg::Coord,
        optional: false,
    },
    ArgSpec {
        name: "y",
        kind: Arg::Coord,
        optional: false,
    },
    ArgSpec {
        name: "z",
        kind: Arg::Coord,
        optional: false,
    },
];
/// Every item `/give` accepts, as the box lists it: its bare name, and its name as the hint. Built from the item
/// registry once (`inventory::giveable`), so a new item shows up here with no edit.
fn give_choices() -> &'static [Choice] {
    static LIST: OnceLock<Vec<Choice>> = OnceLock::new();
    LIST.get_or_init(|| {
        let mut out: Vec<Choice> = Vec::new();
        for g in inventory::giveable() {
            let value = crate::ids::bare(g.key);
            if !out.iter().any(|c| c.value == value) {
                out.push(Choice {
                    value,
                    blurb: g.name,
                });
            }
        }
        out
    })
    .as_slice()
}
fn prefix_choices() -> &'static [Choice] {
    static LIST: OnceLock<Vec<Choice>> = OnceLock::new();
    LIST.get_or_init(|| {
        crate::gameplay::data::PREFIXES
            .iter()
            .map(|p| Choice {
                value: crate::ids::bare(p.key),
                blurb: p.name,
            })
            .collect()
    })
    .as_slice()
}

/// Every enchant `/enchant` takes, by bare name, with its in-game max as the hint ("Keenedge · Swords · max V, anvil
/// VI"), plus `clear`. Built once from `enchant::ENCHANTS`, so a new enchant shows up here with no edit.
fn enchant_choices() -> &'static [Choice] {
    use crate::gameplay::enchant::{self, Kind};
    static LIST: OnceLock<Vec<Choice>> = OnceLock::new();
    LIST.get_or_init(|| {
        let mut out = vec![Choice {
            value: "clear",
            blurb: "Take every enchant off the held item",
        }];
        for d in enchant::ENCHANTS {
            let fits: Vec<&str> = d.fits.iter().map(|f| f.name()).collect();
            let kind = match d.kind {
                Kind::Normal => "",
                Kind::Pact => " (Pact)",
                Kind::Gilded => " (Gilded)",
            };
            let max = if d.peak() > d.max {
                format!(
                    "max {}, anvil {}",
                    enchant::roman(d.max),
                    enchant::roman(d.peak())
                )
            } else {
                format!("max {}", enchant::roman(d.max))
            };
            let blurb = format!("{}{kind} · {} · {max}", d.name, fits.join(", "));
            out.push(Choice {
                value: crate::ids::bare(d.key),
                blurb: Box::leak(blurb.into_boxed_str()),
            });
        }
        out
    })
    .as_slice()
}
const ENCHANT_ARGS: &[ArgSpec] = &[
    ArgSpec {
        name: "enchant",
        kind: Arg::Built(enchant_choices),
        optional: false,
    },
    ArgSpec {
        name: "level",
        kind: Arg::Whole,
        optional: true,
    },
];

const ADMIN_SUBS: &[Choice] = &[Choice {
    value: "structure",
    blurb: "Fly into a hand-built structure, change it, save it",
}];
const STRUCTURE_NAMES: &[Choice] = &[Choice {
    value: "character_select",
    blurb: "The forge hall behind the character select",
}];
const STRUCTURE_VERBS: &[Choice] = &[
    Choice {
        value: "visit",
        blurb: "Fly there in creative mode to look or build (the default)",
    },
    Choice {
        value: "export",
        blurb: "Write it to one file you can send back, and show where the file is",
    },
    Choice {
        value: "folder",
        blurb: "Show the exported file in Explorer or Finder",
    },
    Choice {
        value: "reset",
        blurb: "Delete the exported file so the built-in version is used again",
    },
];
const ADMIN_ARGS: &[ArgSpec] = &[
    ArgSpec {
        name: "area",
        kind: Arg::Choice(ADMIN_SUBS),
        optional: false,
    },
    ArgSpec {
        name: "name",
        kind: Arg::Choice(STRUCTURE_NAMES),
        optional: false,
    },
    ArgSpec {
        name: "verb",
        kind: Arg::Choice(STRUCTURE_VERBS),
        optional: true,
    },
];

const GIVE_ARGS: &[ArgSpec] = &[
    ArgSpec {
        name: "item",
        kind: Arg::Built(give_choices),
        optional: false,
    },
    ArgSpec {
        name: "count",
        kind: Arg::Whole,
        optional: true,
    },
    ArgSpec {
        name: "prefix",
        kind: Arg::Built(prefix_choices),
        optional: true,
    },
];
/// Creatures `/summon` puts down, by name (`creatures::Kind::from_name`).
pub const CREATURES: &[Choice] = &[
    Choice {
        value: "sheep",
        blurb: "A woolly grazer (shear it for wool)",
    },
    Choice {
        value: "zombie",
        blurb: "A lost Delver that walks at you and swings",
    },
    Choice {
        value: "skeleton",
        blurb: "An archer that keeps its distance and shoots",
    },
    Choice {
        value: "hare",
        blurb: "A skittish hare that bolts when you come close",
    },
    Choice {
        value: "deer",
        blurb: "A shy deer: hide, antlers and venison",
    },
    Choice {
        value: "chicken",
        blurb: "A hen: raw chicken, feathers and eggs",
    },
    Choice {
        value: "pig",
        blurb: "A pig: raw pork and sometimes hide",
    },
];
/// Most creatures one `/summon` puts down.
pub const SUMMON_MAX: u64 = 12;
const SUMMON_ARGS: &[ArgSpec] = &[
    ArgSpec {
        name: "creature",
        kind: Arg::Choice(CREATURES),
        optional: false,
    },
    ArgSpec {
        name: "count",
        kind: Arg::Whole,
        optional: true,
    },
    ArgSpec {
        name: "level",
        kind: Arg::Whole,
        optional: true,
    },
];
const SPEED_ARGS: &[ArgSpec] = &[ArgSpec {
    name: "multiplier",
    kind: Arg::Number,
    optional: true,
}];
const XP_ARGS: &[ArgSpec] = &[ArgSpec {
    name: "levels",
    kind: Arg::Whole,
    optional: false,
}];
const SACKS_ARGS: &[ArgSpec] = &[ArgSpec {
    name: "level",
    kind: Arg::Whole,
    optional: false,
}];
const OPS: &[Choice] = &[
    Choice {
        value: "give",
        blurb: "Add to what it is now (negative takes away)",
    },
    Choice {
        value: "set",
        blurb: "Make it exactly this",
    },
    Choice {
        value: "clear",
        blurb: "Reset it (attribute: no stat = all)",
    },
    Choice {
        value: "xp",
        blurb: "Add raw XP points",
    },
    Choice {
        value: "list",
        blurb: "Show the cheat attributes",
    },
];
fn stat_choices() -> &'static [Choice] {
    static LIST: OnceLock<Vec<Choice>> = OnceLock::new();
    LIST.get_or_init(|| {
        crate::stats::REGISTRY
            .iter()
            .map(|i| Choice {
                value: Box::leak(cheats::stat_key(i.stat).into_boxed_str()),
                blurb: i.name,
            })
            .collect()
    })
    .as_slice()
}
fn skill_choices() -> &'static [Choice] {
    static LIST: OnceLock<Vec<Choice>> = OnceLock::new();
    LIST.get_or_init(|| {
        cheats::SKILLS
            .iter()
            .map(|k| Choice {
                value: k,
                blurb: "A skill",
            })
            .collect()
    })
    .as_slice()
}
const ATTRIBUTE_ARGS: &[ArgSpec] = &[
    ArgSpec {
        name: "action",
        kind: Arg::Choice(OPS),
        optional: false,
    },
    ArgSpec {
        name: "stat",
        kind: Arg::Built(stat_choices),
        optional: true,
    },
    ArgSpec {
        name: "amount",
        kind: Arg::Number,
        optional: true,
    },
];
const SKILL_ARGS: &[ArgSpec] = &[
    ArgSpec {
        name: "action",
        kind: Arg::Choice(OPS),
        optional: false,
    },
    ArgSpec {
        name: "skill",
        kind: Arg::Built(skill_choices),
        optional: false,
    },
    ArgSpec {
        name: "amount",
        kind: Arg::Whole,
        optional: true,
    },
];
const LEVEL_ARGS: &[ArgSpec] = &[
    ArgSpec {
        name: "action",
        kind: Arg::Choice(OPS),
        optional: false,
    },
    ArgSpec {
        name: "amount",
        kind: Arg::Whole,
        optional: true,
    },
];
const SEED_ARGS: &[ArgSpec] = &[ArgSpec {
    name: "seed",
    kind: Arg::Whole,
    optional: true,
}];
const HELP_ARGS: &[ArgSpec] = &[ArgSpec {
    name: "command",
    kind: Arg::Command,
    optional: true,
}];

/// The times `/time` jumps to. Each moves the clock forward, never back, so `/time morning` in the evening
/// is the next morning.
pub const TIMES: &[Choice] = &[
    Choice {
        value: "morning",
        blurb: "6:30 AM",
    },
    Choice {
        value: "noon",
        blurb: "12:00 PM",
    },
    Choice {
        value: "evening",
        blurb: "5:45 PM, golden hour",
    },
    Choice {
        value: "night",
        blurb: "10:30 PM, stars and moon",
    },
    Choice {
        value: "skip",
        blurb: "The same time tomorrow",
    },
];
pub const SEASONS: &[Choice] = &[
    Choice {
        value: "spring",
        blurb: "Fresh green, blossom light",
    },
    Choice {
        value: "summer",
        blurb: "Deep green, the brightest sun",
    },
    Choice {
        value: "autumn",
        blurb: "Amber and red leaves",
    },
    Choice {
        value: "winter",
        blurb: "Snow, bare branches, aurora",
    },
];
/// The `/weather` choices.
pub const WEATHERS: &[Choice] = &[
    Choice {
        value: "clear",
        blurb: "Sun and open sky",
    },
    Choice {
        value: "cloudy",
        blurb: "Grey and soft, no rain",
    },
    Choice {
        value: "rain",
        blurb: "A steady, cozy rain",
    },
    Choice {
        value: "storm",
        blurb: "Heavy rain, wind and thunder",
    },
    Choice {
        value: "snow",
        blurb: "Falling snow (rain where it never snows)",
    },
    Choice {
        value: "auto",
        blurb: "Let the seasons choose again",
    },
];
const WEATHER_ARGS: &[ArgSpec] = &[
    ArgSpec {
        name: "weather",
        kind: Arg::Choice(WEATHERS),
        optional: true,
    },
    ArgSpec {
        name: "hours",
        kind: Arg::Whole,
        optional: true,
    },
];
const HIGHLIGHT_CROPS: &[Choice] = &[
    Choice {
        value: "wheat",
        blurb: "every wheat stage",
    },
    Choice {
        value: "barley",
        blurb: "every barley stage",
    },
    Choice {
        value: "carrot",
        blurb: "every carrot stage",
    },
    Choice {
        value: "potato",
        blurb: "every potato stage",
    },
    Choice {
        value: "rice",
        blurb: "every rice stage",
    },
    Choice {
        value: "corn",
        blurb: "every corn stage",
    },
    Choice {
        value: "crops",
        blurb: "every crop",
    },
    Choice {
        value: "off",
        blurb: "turn every highlight off",
    },
];
const HIGHLIGHT_ARGS: &[ArgSpec] = &[
    ArgSpec {
        name: "crop",
        kind: Arg::Choice(HIGHLIGHT_CROPS),
        optional: false,
    },
    ArgSpec {
        name: "colour",
        kind: Arg::Choice(crate::highlight::COLOUR_CHOICES),
        optional: true,
    },
];
const TIME_ARGS: &[ArgSpec] = &[ArgSpec {
    name: "when",
    kind: Arg::Choice(TIMES),
    optional: true,
}];
const SEASON_ARGS: &[ArgSpec] = &[
    ArgSpec {
        name: "season",
        kind: Arg::Choice(SEASONS),
        optional: false,
    },
    ArgSpec {
        name: "day",
        kind: Arg::Whole,
        optional: true,
    },
];

/// Every command the chat knows, in the order the box lists them.
pub const SPECS: &[Spec] = &[
    Spec {
        name: "gamemode",
        summary: "Change how you play",
        args: GAMEMODE_ARGS,
    },
    Spec {
        name: "tp",
        summary: "Move to coordinates",
        args: TP_ARGS,
    },
    Spec {
        name: "teleport",
        summary: "Same as /tp: move to coordinates",
        args: TP_ARGS,
    },
    Spec {
        name: "home",
        summary: "Go to this world's home",
        args: &[],
    },
    Spec {
        name: "sethome",
        summary: "Make this spot the home of this world",
        args: &[],
    },
    Spec {
        name: "back",
        summary: "Go back to where you were before your last move",
        args: &[],
    },
    Spec {
        name: "spawn",
        summary: "Go to the village at the spawn",
        args: &[],
    },
    Spec {
        name: "give",
        summary: "Put an item in your bag",
        args: GIVE_ARGS,
    },
    Spec {
        name: "enchant",
        summary: "Enchant the held item at any level (0 removes, no level = the in-game max)",
        args: ENCHANT_ARGS,
    },
    Spec {
        name: "admin",
        summary: "Admin tools: /admin structure character_select [visit|export|folder|reset]",
        args: ADMIN_ARGS,
    },
    Spec {
        name: "attribute",
        summary: "Cheat any attribute: give, set, clear (one or all), list. Feeds the real totals, not saved",
        args: ATTRIBUTE_ARGS,
    },
    Spec {
        name: "skill",
        summary: "Cheat a skill: give levels, set a level, clear, xp adds raw XP",
        args: SKILL_ARGS,
    },
    Spec {
        name: "level",
        summary: "Cheat your XP level: give, set, clear, xp adds raw XP",
        args: LEVEL_ARGS,
    },
    Spec {
        name: "xp",
        summary: "Set your XP level (the bar right of the hotbar)",
        args: XP_ARGS,
    },
    Spec {
        name: "sacks",
        summary: "Set every sack's level, 1 to 7 (0 puts them back); each level is a rarity",
        args: SACKS_ARGS,
    },
    Spec {
        name: "summon",
        summary: "Put a creature down in front of you",
        args: SUMMON_ARGS,
    },
    Spec {
        name: "speed",
        summary: "Show or set how fast you run on foot (1 is normal)",
        args: SPEED_ARGS,
    },
    Spec {
        name: "seed",
        summary: "Show or set the world seed",
        args: SEED_ARGS,
    },
    Spec {
        name: "time",
        summary: "Show the time or jump to a time of day",
        args: TIME_ARGS,
    },
    Spec {
        name: "season",
        summary: "Jump to a season (and a day in it, 1 to 24)",
        args: SEASON_ARGS,
    },
    Spec {
        name: "weather",
        summary: "Show the weather or set it (for some game hours)",
        args: WEATHER_ARGS,
    },
    Spec {
        name: "clear",
        summary: "Empty your inventory",
        args: &[],
    },
    Spec {
        name: "highlight",
        summary: "Outline and glint a crop (again turns it off); colour by name or rrggbb",
        args: HIGHLIGHT_ARGS,
    },
    Spec {
        name: "help",
        summary: "List commands or explain one",
        args: HELP_ARGS,
    },
];

/// What a command asks the app to do. The app owns the world, the player and the seed.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    /// Change to this game mode (the app applies it and writes the system line).
    GameMode(GameMode),
    /// Move the eye to these coordinates: plain numbers, `~` from the player, or `^` along the view.
    /// The app works out the place (see `terrane_core::coord::resolve`).
    Teleport([Coord; 3]),
    /// Show the seed in use.
    ShowSeed,
    /// Start a new world with this seed.
    SetSeed(u64),
    /// Lines for the chat to show.
    Say(Vec<String>),
    /// Toggle the highlight on a crop family (`orvale_core::highlight`), with a colour or the default green.
    /// `crop` "off" clears them all.
    Highlight {
        crop: String,
        rgb: Option<[u8; 3]>,
    },
    /// Show the date and time.
    ShowTime,
    /// Move the clock forward to this hour (0-24).
    SkipToHour(f64),
    /// Move the clock forward one whole day.
    SkipDay,
    /// Jump to a season (0 Spring .. 3 Winter) and a day in it (0-based), keeping the hour.
    Season {
        season: u32,
        day: u32,
    },
    /// Show the weather (None), give it back to the seasons (`auto`), or hold a kind for some game hours (None:
    /// until changed).
    Weather {
        kind: Option<String>,
        hours: Option<u32>,
    },
    /// Move to this world's home point. Nothing happens if none is set.
    Home,
    /// Make the spot the player stands on the home of this world, saved with the world.
    SetHome,
    /// Move back to the spot before the last move. Run again, it returns to where this one started.
    Back,
    /// Move to the village at the spawn, looking at the cairn.
    Spawn,
    /// Put `count` of the item named `item` (a canonical key or bare name from the item registry) in the bag.
    /// Put an item in the bag. A `prefix` (a reforge prefix, by its bare name) makes the piece of gear carry it.
    Give {
        item: String,
        count: u32,
        prefix: Option<String>,
    },
    /// Put `enchant` (a bare enchant name) at `level` on the held item, past the max and off its fit. Level 0 takes
    /// it off; None means the enchant's in-game max. `ClearEnchants` takes every enchant off.
    Enchant {
        enchant: String,
        level: Option<u8>,
    },
    ClearEnchants,
    /// `/admin structure <name> [verb]`: `name` is one of `structure::NAMES`.
    Structure {
        name: String,
        verb: StructureVerb,
    },
    /// `/attribute`: `stat` None means all (clear) and is ignored by list (`op` Xp stands for list).
    Attribute {
        op: Op,
        stat: Option<Stat>,
        amount: f64,
    },
    AttributeList,
    /// `/skill`: `skill` is a key from `cheats::SKILLS`.
    Skill {
        op: Op,
        skill: String,
        amount: u64,
    },
    /// `/level`.
    Level {
        op: Op,
        amount: u64,
    },
    /// Set the player's XP to the start of this level.
    XpLevel(u32),
    /// Set every sack to this level (0 clears the cheat).
    SacksLevel(u32),
    /// Put `count` creatures of the kind named `kind` down in front of the player, at `level` if given (hostiles
    /// only; otherwise the level of the ground they stand on).
    Summon {
        kind: String,
        count: u32,
        level: Option<u8>,
    },
    /// Set how fast the player runs on foot, or show it when None. Flying is not changed.
    Speed(Option<f64>),
    /// Empty the chat.
    Clear,
}

/// What `/admin structure` does with a structure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StructureVerb {
    Visit,
    /// Write the structure to its one file (`save` is the old name for it).
    Export,
    /// Show the exported file in the file manager.
    Folder,
    Reset,
}

/// The line the chat shows when a cheat command is typed with Allow cheats off.
pub const CHEATS_OFF: &str =
    "Cheats are off. Turn on Allow cheats in the launcher's Settings to use this command.";

impl Action {
    /// Whether this command moves the player, changes the world's clock or seed, or changes the game mode. Those
    /// need Allow cheats (`Settings::cheats`). Showing the seed, the time and help are always allowed.
    pub fn needs_cheats(&self) -> bool {
        matches!(
            self,
            Action::GameMode(_)
                | Action::Teleport(_)
                | Action::SetSeed(_)
                | Action::SkipToHour(_)
                | Action::SkipDay
                | Action::Season { .. }
                | Action::Home
                | Action::Back
                | Action::Spawn
                | Action::Give { .. }
                | Action::Enchant { .. }
                | Action::ClearEnchants
                | Action::Clear
                | Action::Structure { .. }
                | Action::XpLevel(_)
                | Action::SacksLevel(_)
                | Action::Attribute { .. }
                | Action::AttributeList
                | Action::Skill { .. }
                | Action::Level { .. }
                | Action::Speed(Some(_))
        )
    }
}

/// Parse a typed line into what it asks for. Errors carry the text the chat shows.
pub fn parse_line(line: &str) -> Result<Action, Error> {
    let parsed = parse(line, SPECS)?;
    action_for(parsed)
}

fn action_for(p: Parsed) -> Result<Action, Error> {
    Ok(match (p.name, p.values.as_slice()) {
        ("gamemode", [Value::Choice(mode)]) => match GameMode::from_key(mode) {
            Some(m) => Action::GameMode(m),
            None => {
                return Err(Error::Unknown {
                    name: mode.to_string(),
                    closest: None,
                })
            }
        },
        ("tp" | "teleport", [Value::Coord(x), Value::Coord(y), Value::Coord(z)]) => {
            Action::Teleport([*x, *y, *z])
        }
        ("home", []) => Action::Home,
        ("sethome", []) => Action::SetHome,
        ("back", []) => Action::Back,
        ("spawn", []) => Action::Spawn,
        ("clear", []) => Action::Clear,
        ("give", [Value::Choice(item)]) => Action::Give {
            item: item.to_string(),
            count: 1,
            prefix: None,
        },
        ("give", [Value::Choice(item), Value::Whole(n)]) => Action::Give {
            item: item.to_string(),
            count: give_count(*n)?,
            prefix: None,
        },
        ("give", [Value::Choice(item), Value::Whole(n), Value::Choice(prefix)]) => Action::Give {
            item: item.to_string(),
            count: give_count(*n)?,
            prefix: Some(prefix.to_string()),
        },
        ("attribute", [Value::Choice("list")]) => Action::AttributeList,
        ("attribute", [Value::Choice("clear")]) => Action::Attribute {
            op: Op::Clear,
            stat: None,
            amount: 0.0,
        },
        ("attribute", [Value::Choice(op), Value::Choice(stat)]) if *op == "clear" => {
            Action::Attribute {
                op: Op::Clear,
                stat: Some(cheat_stat(stat)?),
                amount: 0.0,
            }
        }
        ("attribute", [Value::Choice(op), Value::Choice(stat), Value::Number(n)]) => {
            Action::Attribute {
                op: cheat_op(op, "attribute")?,
                stat: Some(cheat_stat(stat)?),
                amount: *n,
            }
        }
        ("skill", [Value::Choice(op), Value::Choice(k)]) if *op == "clear" => Action::Skill {
            op: Op::Clear,
            skill: k.to_string(),
            amount: 0,
        },
        ("skill", [Value::Choice(op), Value::Choice(k), Value::Whole(n)]) => Action::Skill {
            op: cheat_op(op, "skill")?,
            skill: k.to_string(),
            amount: *n,
        },
        ("level", [Value::Choice("clear")]) => Action::Level {
            op: Op::Clear,
            amount: 0,
        },
        ("level", [Value::Choice(op), Value::Whole(n)]) => Action::Level {
            op: cheat_op(op, "level")?,
            amount: *n,
        },
        ("enchant", [Value::Choice("clear")]) => Action::ClearEnchants,
        ("admin", [Value::Choice("structure"), Value::Choice(name)]) => Action::Structure {
            name: name.to_string(),
            verb: StructureVerb::Visit,
        },
        ("admin", [Value::Choice("structure"), Value::Choice(name), Value::Choice(verb)]) => {
            Action::Structure {
                name: name.to_string(),
                verb: match *verb {
                    "export" => StructureVerb::Export,
                    "folder" => StructureVerb::Folder,
                    "reset" => StructureVerb::Reset,
                    _ => StructureVerb::Visit,
                },
            }
        }
        ("xp", [Value::Whole(n)]) if (0..=1000).contains(n) => Action::XpLevel(*n as u32),
        ("sacks", [Value::Whole(n)]) if (0..=7).contains(n) => Action::SacksLevel(*n as u32),
        ("enchant", [Value::Choice(e)]) => Action::Enchant {
            enchant: e.to_string(),
            level: None,
        },
        ("enchant", [Value::Choice(e), Value::Whole(n)]) => Action::Enchant {
            enchant: e.to_string(),
            level: Some(enchant_level(*n)?),
        },
        ("summon", [Value::Choice(kind)]) => Action::Summon {
            kind: kind.to_string(),
            count: 1,
            level: None,
        },
        ("summon", [Value::Choice(kind), Value::Whole(n)]) => Action::Summon {
            kind: kind.to_string(),
            count: summon_count(*n)?,
            level: None,
        },
        ("summon", [Value::Choice(kind), Value::Whole(n), Value::Whole(lv)]) => {
            let (min, max) = (crate::creatures::level::MIN, crate::creatures::level::MAX);
            if !(u64::from(min)..=u64::from(max)).contains(lv) {
                return Err(Error::Bad {
                    arg: "level",
                    text: lv.to_string(),
                    want: format!("from {min} to {max}"),
                });
            }
            Action::Summon {
                kind: kind.to_string(),
                count: summon_count(*n)?,
                level: Some(*lv as u8),
            }
        }
        ("speed", []) => Action::Speed(None),
        ("speed", [Value::Number(m)]) => Action::Speed(Some(speed_multiplier(*m)?)),
        ("seed", []) => Action::ShowSeed,
        ("seed", [Value::Whole(n)]) => Action::SetSeed(*n),
        ("highlight", [Value::Choice(c)]) => Action::Highlight {
            crop: c.to_string(),
            rgb: None,
        },
        ("highlight", [Value::Choice(c), Value::Choice(col)]) => Action::Highlight {
            crop: c.to_string(),
            rgb: crate::highlight::colour(col),
        },
        ("time", []) => Action::ShowTime,
        ("time", [Value::Choice("skip")]) => Action::SkipDay,
        ("time", [Value::Choice(when)]) => {
            match crate::seasons::QUICK.iter().find(|q| q.0 == *when) {
                Some(&(_, hour)) => Action::SkipToHour(hour),
                None => {
                    return Err(Error::Unknown {
                        name: when.to_string(),
                        closest: None,
                    })
                }
            }
        }
        ("season", [Value::Choice(name)]) => season(name, 1)?,
        ("season", [Value::Choice(name), Value::Whole(day)]) => season(name, *day)?,
        ("weather", []) => Action::Weather {
            kind: None,
            hours: None,
        },
        ("weather", [Value::Choice(k)]) => Action::Weather {
            kind: Some(k.to_string()),
            hours: None,
        },
        ("weather", [Value::Choice(k), Value::Whole(h)]) => {
            if !(1..=240).contains(h) {
                return Err(Error::Bad {
                    arg: "hours",
                    text: h.to_string(),
                    want: "from 1 to 240".to_string(),
                });
            }
            Action::Weather {
                kind: Some(k.to_string()),
                hours: Some(*h as u32),
            }
        }
        ("help", []) => Action::Say(help(None)),
        ("help", [Value::Command(name)]) => Action::Say(help(Some(*name))),
        // The table and this match agree; a mismatch is a bug in the table, not in what the player typed.
        (name, _) => {
            return Err(Error::Unknown {
                name: name.to_string(),
                closest: None,
            })
        }
    })
}

fn cheat_stat(key: &str) -> Result<Stat, Error> {
    cheats::stat_from_key(key).ok_or_else(|| Error::Unknown {
        name: key.to_string(),
        closest: None,
    })
}

/// The operation word, checked against what the command takes ("list" is not one; `xp` is not an attribute's).
fn cheat_op(word: &str, command: &str) -> Result<Op, Error> {
    match (word, command) {
        ("give", _) => Ok(Op::Give),
        ("set", _) => Ok(Op::Set),
        ("clear", _) => Ok(Op::Clear),
        ("xp", "skill" | "level") => Ok(Op::Xp),
        _ => Err(Error::Bad {
            arg: "action",
            text: word.to_string(),
            want: "give, set or clear (skill and level also take xp)".to_string(),
        }),
    }
}

fn give_count(n: u64) -> Result<u32, Error> {
    if (1..=GIVE_MAX).contains(&n) {
        Ok(n as u32)
    } else {
        Err(Error::Bad {
            arg: "count",
            text: n.to_string(),
            want: format!("from 1 to {GIVE_MAX}"),
        })
    }
}

fn summon_count(n: u64) -> Result<u32, Error> {
    if !(1..=SUMMON_MAX).contains(&n) {
        return Err(Error::Bad {
            arg: "count",
            text: n.to_string(),
            want: format!("from 1 to {SUMMON_MAX}"),
        });
    }
    Ok(n as u32)
}

fn enchant_level(n: u64) -> Result<u8, Error> {
    u8::try_from(n).map_err(|_| Error::Bad {
        arg: "level",
        text: n.to_string(),
        want: format!("from 0 to {}", u8::MAX),
    })
}

fn speed_multiplier(m: f64) -> Result<f64, Error> {
    let (lo, hi) = SPEED_RANGE;
    if (lo..=hi).contains(&m) {
        Ok(m)
    } else {
        Err(Error::Bad {
            arg: "multiplier",
            text: m.to_string(),
            want: format!("from {lo} to {hi}"),
        })
    }
}

fn season(name: &str, day: u64) -> Result<Action, Error> {
    let Some(season) = crate::seasons::by_name(name) else {
        return Err(Error::Unknown {
            name: name.to_string(),
            closest: None,
        });
    };
    let days = crate::seasons::calendar().season_days as u64;
    Ok(Action::Season {
        season,
        day: (day.clamp(1, days) - 1) as u32,
    })
}

/// The lines `/help` shows: every command, or one command's usage and summary.
pub fn help(topic: Option<&str>) -> Vec<String> {
    match topic.and_then(|t| SPECS.iter().find(|s| s.name == t)) {
        Some(spec) => vec![terrane_core::command::usage(spec), spec.summary.to_string()],
        None => {
            let names: Vec<String> = SPECS.iter().map(|s| format!("/{}", s.name)).collect();
            vec![format!(
                "Commands: {}. Type /help <command> for details.",
                names.join(" ")
            )]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::inventory;

    #[test]
    fn game_mode_names_are_canonical() {
        assert_eq!(
            parse_line("/gamemode Survival"),
            Ok(Action::GameMode(GameMode::Survival))
        );
    }

    #[test]
    fn summon_takes_an_optional_level() {
        assert_eq!(
            parse_line("/summon skeleton 2 30"),
            Ok(Action::Summon {
                kind: "skeleton".into(),
                count: 2,
                level: Some(30)
            })
        );
        assert_eq!(
            parse_line("/summon zombie"),
            Ok(Action::Summon {
                kind: "zombie".into(),
                count: 1,
                level: None
            })
        );
        assert!(parse_line("/summon zombie 1 0").is_err());
        assert!(parse_line("/summon zombie 1 101").is_err());
        assert!(parse_line("/summon zombie 13").is_err());
    }

    #[test]
    fn teleport_takes_three_numbers() {
        assert_eq!(
            parse_line("/tp 10 47.5 -3"),
            Ok(Action::Teleport([
                Coord::Absolute(10.0),
                Coord::Absolute(47.5),
                Coord::Absolute(-3.0)
            ]))
        );
    }

    #[test]
    fn teleport_takes_minecraft_offsets() {
        assert_eq!(
            parse_line("/tp ~ ~10 ^"),
            Err(terrane_core::command::Error::Mixed { command: "tp" })
        );
        assert_eq!(
            parse_line("/tp ~ ~10 ~-2"),
            Ok(Action::Teleport([
                Coord::Relative(0.0),
                Coord::Relative(10.0),
                Coord::Relative(-2.0)
            ]))
        );
        assert_eq!(
            parse_line("/tp ^ ^ ^5"),
            Ok(Action::Teleport([
                Coord::Local(0.0),
                Coord::Local(0.0),
                Coord::Local(5.0)
            ]))
        );
    }

    #[test]
    fn seed_shows_or_sets() {
        assert_eq!(parse_line("/seed"), Ok(Action::ShowSeed));
        assert_eq!(parse_line("/seed 2026"), Ok(Action::SetSeed(2026)));
    }

    #[test]
    fn help_lists_or_explains() {
        let Action::Say(all) = parse_line("/help").unwrap() else {
            panic!("help says something");
        };
        assert!(all[0].contains("/gamemode") && all[0].contains("/tp"));
        let Action::Say(one) = parse_line("/help tp").unwrap() else {
            panic!("help says something");
        };
        assert_eq!(
            one,
            vec![
                "/tp <x> <y> <z>".to_string(),
                "Move to coordinates".to_string()
            ]
        );
    }

    #[test]
    fn time_and_season_commands() {
        assert_eq!(parse_line("/time"), Ok(Action::ShowTime));
        assert_eq!(parse_line("/time noon"), Ok(Action::SkipToHour(12.0)));
        assert_eq!(parse_line("/time skip"), Ok(Action::SkipDay));
        assert_eq!(
            parse_line("/season Winter"),
            Ok(Action::Season { season: 3, day: 0 })
        );
        // Days count from 1 and are kept inside the season.
        assert_eq!(
            parse_line("/season spring 99"),
            Ok(Action::Season { season: 0, day: 23 })
        );
    }

    #[test]
    fn only_the_world_changing_commands_need_cheats() {
        for line in [
            "/gamemode creative",
            "/tp 1 2 3",
            "/seed 5",
            "/time skip",
            "/time noon",
            "/season winter",
        ] {
            assert!(
                parse_line(line).unwrap().needs_cheats(),
                "{line} should need cheats"
            );
        }
        for line in ["/seed", "/time", "/help", "/help tp"] {
            assert!(
                !parse_line(line).unwrap().needs_cheats(),
                "{line} should be free"
            );
        }
    }

    #[test]
    fn errors_come_back_with_their_text() {
        let e = parse_line("/gamemod creative").unwrap_err();
        assert_eq!(
            e.message(),
            "Unknown command /gamemod. Did you mean /gamemode?"
        );
        let e = parse_line("/gamemode purple").unwrap_err();
        assert_eq!(
            e.message(),
            "<mode> must be one of creative, survival, adventure, spectator, not 'purple'."
        );
    }

    #[test]
    fn home_back_spawn_and_teleport_alias() {
        assert_eq!(parse_line("/home"), Ok(Action::Home));
        assert_eq!(parse_line("/sethome"), Ok(Action::SetHome));
        assert_eq!(parse_line("/back"), Ok(Action::Back));
        assert_eq!(parse_line("/spawn"), Ok(Action::Spawn));
        assert_eq!(parse_line("/clear"), Ok(Action::Clear));
        assert_eq!(
            parse_line("/teleport 1 2 3"),
            parse_line("/tp 1 2 3"),
            "/teleport means /tp"
        );
    }

    #[test]
    fn give_takes_an_item_and_a_count() {
        assert_eq!(
            parse_line("/give oak_log"),
            Ok(Action::Give {
                item: "oak_log".into(),
                count: 1,
                prefix: None,
            })
        );
        assert_eq!(
            parse_line("/give orvale:oak_log 16"),
            Err(Error::Bad {
                arg: "item",
                text: "orvale:oak_log".into(),
                want: "one the box lists".into()
            }),
            "the box lists bare names, so a canonical key is refused"
        );
        assert_eq!(
            parse_line("/give OAK_LOG 16"),
            Ok(Action::Give {
                item: "oak_log".into(),
                count: 16,
                prefix: None,
            }),
            "names match without regard to case"
        );
        assert!(parse_line("/give nonsense").is_err());
        assert!(parse_line("/give oak_log 0").is_err());
        assert!(parse_line("/give oak_log 1001").is_err());
    }

    #[test]
    fn every_registered_item_parses_as_a_give() {
        for g in inventory::giveable() {
            let bare = crate::ids::bare(g.key);
            assert_eq!(
                parse_line(&format!("/give {bare}")),
                Ok(Action::Give {
                    item: bare.to_string(),
                    count: 1,
                    prefix: None,
                }),
                "/give {bare}"
            );
        }
    }

    #[test]
    fn give_suggests_every_registered_item() {
        let rows = terrane_core::command::suggest("/give ", SPECS);
        let names: Vec<&str> = rows.iter().map(|r| r.label.as_str()).collect();
        assert!(names.contains(&"/give oak_log"), "{names:?}");
        assert!(rows.len() >= inventory::giveable().len() / 2);
    }

    #[test]
    fn speed_sets_or_shows() {
        assert_eq!(parse_line("/speed"), Ok(Action::Speed(None)));
        assert_eq!(parse_line("/speed 2"), Ok(Action::Speed(Some(2.0))));
        assert!(parse_line("/speed 9").is_err());
        assert!(parse_line("/speed 0.1").is_err());
    }

    #[test]
    fn moves_and_gifts_need_cheats_but_home_setting_and_clear_do_not() {
        for line in [
            "/home",
            "/back",
            "/spawn",
            "/clear",
            "/give oak_log",
            "/speed 2",
        ] {
            assert!(parse_line(line).unwrap().needs_cheats(), "{line}");
        }
        for line in ["/sethome", "/speed", "/teleport 1 2 3"] {
            let cheats = parse_line(line).unwrap().needs_cheats();
            assert_eq!(cheats, line.starts_with("/teleport"), "{line}");
        }
    }

    #[test]
    fn every_command_in_the_table_maps_to_an_action() {
        for line in [
            "/gamemode creative",
            "/tp 1 2 3",
            "/seed",
            "/help",
            "/time",
            "/time noon",
            "/time skip",
            "/season winter",
            "/season spring 5",
        ] {
            assert!(parse_line(line).is_ok(), "{line}");
        }
    }

    #[test]
    fn attribute_skill_and_level_parse() {
        assert_eq!(
            parse_line("/attribute give strength -5"),
            Ok(Action::Attribute {
                op: Op::Give,
                stat: Some(Stat::Strength),
                amount: -5.0
            })
        );
        assert!(matches!(
            parse_line("/attribute clear"),
            Ok(Action::Attribute {
                op: Op::Clear,
                stat: None,
                ..
            })
        ));
        assert_eq!(parse_line("/attribute list"), Ok(Action::AttributeList));
        assert!(parse_line("/attribute give strength 5")
            .unwrap()
            .needs_cheats());
        assert!(parse_line("/attribute xp strength 5").is_err());
        assert!(parse_line("/skill set mining 10").is_ok());
        assert!(parse_line("/skill xp enchanting 500").is_ok());
        assert!(parse_line("/level give 3").is_ok());
        assert!(parse_line("/level clear").is_ok());
    }

    #[test]
    fn enchant_takes_any_level_and_lists_the_max() {
        assert_eq!(
            parse_line("/enchant keenedge 40"),
            Ok(Action::Enchant {
                enchant: "keenedge".into(),
                level: Some(40),
            })
        );
        assert_eq!(
            parse_line("/enchant keenedge"),
            Ok(Action::Enchant {
                enchant: "keenedge".into(),
                level: None,
            })
        );
        assert_eq!(parse_line("/enchant clear"), Ok(Action::ClearEnchants));
        assert_eq!(parse_line("/xp 30"), Ok(Action::XpLevel(30)));
        assert_eq!(parse_line("/sacks 4"), Ok(Action::SacksLevel(4)));
        assert!(parse_line("/sacks 8").is_err());
        assert!(Action::SacksLevel(2).needs_cheats());
        assert!(Action::XpLevel(3).needs_cheats());
        assert!(parse_line("/enchant keenedge 256").is_err());
        assert!(Action::ClearEnchants.needs_cheats());
        let keen = enchant_choices()
            .iter()
            .find(|c| c.value == "keenedge")
            .unwrap();
        assert!(keen.blurb.contains("max "), "{}", keen.blurb);
        assert_eq!(
            enchant_choices().len(),
            crate::gameplay::enchant::ENCHANTS.len() + 1
        );
    }
}
