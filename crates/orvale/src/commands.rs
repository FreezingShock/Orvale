//! Orvale's chat commands: the names, their arguments and what each one asks the game to do. The
//! generic parts (parsing, suggestions, the error text) live in `terrane_core::command`. The app
//! acts on the `Action` this returns.
//!
//! Commands in the table are the ones the game can carry out today. `/give` is not listed: items come
//! with the inventory.
use crate::mode::GameMode;
use terrane_core::command::{parse, Arg, ArgSpec, Choice, Error, Parsed, Spec, Value};
use terrane_core::coord::Coord;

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
    /// Show the date and time.
    ShowTime,
    /// Move the clock forward to this hour (0-24).
    SkipToHour(f64),
    /// Move the clock forward one whole day.
    SkipDay,
    /// Jump to a season (0 Spring .. 3 Winter) and a day in it (0-based), keeping the hour.
    Season { season: u32, day: u32 },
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
        ("tp", [Value::Coord(x), Value::Coord(y), Value::Coord(z)]) => {
            Action::Teleport([*x, *y, *z])
        }
        ("seed", []) => Action::ShowSeed,
        ("seed", [Value::Whole(n)]) => Action::SetSeed(*n),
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

    #[test]
    fn game_mode_names_are_canonical() {
        assert_eq!(
            parse_line("/gamemode Survival"),
            Ok(Action::GameMode(GameMode::Survival))
        );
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
}
