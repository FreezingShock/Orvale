//! Typed commands: a table of names and arguments, parsing, and the suggestions the chat box shows
//! while the player types. Generic engine code: the game supplies the table (the game's `commands` module).
//! Plain text in, plain text out. No window, no dependencies, tested by `cargo test`.

use crate::coord::{self, Coord};

/// Examples the box offers at the first coordinate of a command, each with what it means. Each example has
/// one word per coordinate, so it fills every coordinate argument of the command at once.
const COORD_EXAMPLES: &[(&str, &str)] = &[
    ("~ ~ ~", "Right where you are"),
    ("~ ~10 ~", "Ten blocks up"),
    ("^ ^ ^", "At your feet, along your view"),
    ("^ ^ ^5", "Five blocks ahead of you"),
];

/// One value a choice argument takes, with a short line for the suggestion list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Choice {
    pub value: &'static str,
    pub blurb: &'static str,
}

/// What an argument holds.
// The derived equality compares `Built`'s function pointer. Nothing compares specs by address, so the lint is allowed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(unpredictable_function_pointer_comparisons)]
pub enum Arg {
    /// One of a fixed list. The list is also what the box suggests.
    Choice(&'static [Choice]),
    /// A whole number from 0 to 2^64 - 1.
    Whole,
    /// A finite decimal number.
    Number,
    /// One coordinate: a number, `~` with an offset from the position, or `^` with an offset along the view.
    /// A command's coordinates may not mix `^` with the others (see [`crate::coord`]).
    Coord,
    /// The name of another command, for `/help`. The box suggests command names.
    Command,
    /// One word with no list, such as an item's name. The game checks it when it acts on it.
    Word,
    /// A list the game builds once, such as every item it knows. Parsed and suggested like `Choice`.
    Built(fn() -> &'static [Choice]),
}

/// One argument of a command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArgSpec {
    pub name: &'static str,
    pub kind: Arg,
    /// An optional argument may be left out. Optional arguments come last.
    pub optional: bool,
}

/// One command: the name after the slash, a one-line summary and its arguments.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spec {
    pub name: &'static str,
    pub summary: &'static str,
    pub args: &'static [ArgSpec],
}

/// A value read from the typed line, already checked against its argument.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// The canonical spelling of a choice from its list.
    Choice(&'static str),
    Whole(u64),
    Number(f64),
    Coord(Coord),
    /// A command name, as written in the table.
    Command(&'static str),
    /// A word as typed, for an argument with no list.
    Word(String),
}

/// A line that parsed: the command's name from the table, and its values in argument order.
#[derive(Clone, Debug, PartialEq)]
pub struct Parsed {
    pub name: &'static str,
    pub values: Vec<Value>,
}

/// Why a line did not parse. `message` is the line the chat shows for it.
#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    /// Nothing after the slash, or nothing at all. Not an error to show: the box just closes.
    Empty,
    Unknown {
        name: String,
        closest: Option<&'static str>,
    },
    Missing {
        command: &'static str,
        arg: &'static str,
    },
    Bad {
        arg: &'static str,
        text: String,
        want: String,
    },
    Extra {
        command: &'static str,
        max: usize,
    },
    /// Coordinates that mix `^` with `~` or plain numbers.
    Mixed {
        command: &'static str,
    },
}

impl Error {
    pub fn message(&self) -> String {
        match self {
            Error::Empty => String::new(),
            Error::Unknown {
                name,
                closest: Some(c),
            } => format!("Unknown command /{name}. Did you mean /{c}?"),
            Error::Unknown {
                name,
                closest: None,
            } => format!("Unknown command /{name}. Type / to see the list."),
            Error::Missing { command, arg } => format!("/{command} needs <{arg}>."),
            Error::Bad { arg, text, want } => format!("<{arg}> must be {want}, not '{text}'."),
            Error::Extra { command, max: 0 } => format!("/{command} takes no values."),
            Error::Extra { command, max } => {
                format!("/{command} takes at most {max} value(s).")
            }
            Error::Mixed { command } => {
                format!("/{command} mixes ^ with ~ or plain numbers. Use ^ on all three, or none.")
            }
        }
    }
}

/// Parse a typed line against `specs`. A leading slash is optional. Names match without regard to case.
pub fn parse(line: &str, specs: &'static [Spec]) -> Result<Parsed, Error> {
    let body = line.trim();
    let body = body.strip_prefix('/').unwrap_or(body);
    let mut words = body.split_whitespace();
    let name = words.next().ok_or(Error::Empty)?;
    let spec = find(name, specs).ok_or_else(|| Error::Unknown {
        name: name.to_string(),
        closest: closest(name, specs),
    })?;
    let rest: Vec<&str> = words.collect();
    let mut values = Vec::with_capacity(spec.args.len());
    for (i, arg) in spec.args.iter().enumerate() {
        match rest.get(i) {
            Some(word) => values.push(convert(arg, word, specs)?),
            None if arg.optional => break,
            None => {
                return Err(Error::Missing {
                    command: spec.name,
                    arg: arg.name,
                })
            }
        }
    }
    if rest.len() > spec.args.len() {
        return Err(Error::Extra {
            command: spec.name,
            max: spec.args.len(),
        });
    }
    let coords: Vec<Coord> = values
        .iter()
        .filter_map(|v| match v {
            Value::Coord(c) => Some(*c),
            _ => None,
        })
        .collect();
    if coord::mixes_local(&coords) {
        return Err(Error::Mixed { command: spec.name });
    }
    Ok(Parsed {
        name: spec.name,
        values,
    })
}

/// One line the box offers. `insert` is the whole line it turns into when taken.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Suggestion {
    pub insert: String,
    /// What the row shows on the left, such as `/gamemode creative`.
    pub label: String,
    /// What the row shows on the right, such as the choice's blurb or the command's summary.
    pub hint: String,
}

/// The suggestions for a line that is still being typed. Empty unless the line starts with a slash.
/// Command names are offered until a space is typed; after that, the arguments of the command
/// are offered in turn. An argument with no list shows its usage as one row.
/// A row's label is the whole command as it would be written, so the second or later argument
/// shows `/tp Alice 10 64`, not just the value.
pub fn suggest(line: &str, specs: &'static [Spec]) -> Vec<Suggestion> {
    let Some(body) = line.strip_prefix('/') else {
        return Vec::new();
    };
    if !body.contains(' ') {
        return specs
            .iter()
            .filter(|s| starts_with_ci(s.name, body))
            .map(|s| Suggestion {
                insert: format!("/{}{}", s.name, if s.args.is_empty() { "" } else { " " }),
                label: format!("/{}", s.name),
                hint: s.summary.to_string(),
            })
            .collect();
    }
    let words: Vec<&str> = body.split(' ').collect();
    let Some(spec) = find(words[0], specs) else {
        return Vec::new();
    };
    // `words` has at least two pieces here. The last piece is the one being typed.
    let index = words.len() - 2;
    let Some(arg) = spec.args.get(index) else {
        return Vec::new();
    };
    let partial = words[words.len() - 1];
    // Everything before the argument being typed, kept as it was typed, with its slash.
    let before = format!("/{}", words[..words.len() - 1].join(" "));
    let next_sep = if index + 1 < spec.args.len() { " " } else { "" };
    let mut out = Vec::new();
    match arg.kind {
        Arg::Choice(_) | Arg::Built(_) => {
            let list = choices(arg.kind).unwrap_or(&[]);
            for c in list.iter().filter(|c| starts_with_ci(c.value, partial)) {
                out.push(Suggestion {
                    insert: format!("{before} {}{next_sep}", c.value),
                    label: format!("{before} {}", c.value),
                    hint: c.blurb.to_string(),
                });
            }
        }
        Arg::Coord if starts_coords(spec, index) => {
            // The first coordinate offers whole examples. Each fills every coordinate of the run.
            let run = coord_run(spec, index);
            for (example, blurb) in COORD_EXAMPLES
                .iter()
                .filter(|(e, _)| e.split(' ').count() == run && starts_with_ci(e, partial))
            {
                out.push(Suggestion {
                    insert: format!("{before} {example}"),
                    label: format!("{before} {example}"),
                    hint: blurb.to_string(),
                });
            }
        }
        Arg::Command => {
            for s in specs.iter().filter(|s| starts_with_ci(s.name, partial)) {
                out.push(Suggestion {
                    insert: format!("{before} {}", s.name),
                    label: format!("{before} {}", s.name),
                    hint: s.summary.to_string(),
                });
            }
        }
        Arg::Whole | Arg::Number | Arg::Coord | Arg::Word => {}
    }
    // A number argument has no list, so the row shows the command's usage: the shape of the command.
    if out.is_empty()
        && matches!(arg.kind, Arg::Whole | Arg::Number | Arg::Coord | Arg::Word)
        && partial.is_empty()
    {
        out.push(Suggestion {
            insert: line.to_string(),
            label: usage(spec),
            hint: spec.summary.to_string(),
        });
    }
    out
}

/// The usage of a command as one line: `/tp <x> <y> <z>`, optional arguments in brackets.
pub fn usage(spec: &Spec) -> String {
    let mut s = format!("/{}", spec.name);
    for a in spec.args {
        if a.optional {
            s.push_str(&format!(" [{}]", a.name));
        } else {
            s.push_str(&format!(" <{}>", a.name));
        }
    }
    s
}

/// The list a choice argument takes, when it has one.
fn choices(kind: Arg) -> Option<&'static [Choice]> {
    match kind {
        Arg::Choice(list) => Some(list),
        Arg::Built(build) => Some(build()),
        _ => None,
    }
}

fn convert(arg: &ArgSpec, word: &str, specs: &'static [Spec]) -> Result<Value, Error> {
    let bad = |want: String| Error::Bad {
        arg: arg.name,
        text: word.to_string(),
        want,
    };
    match arg.kind {
        Arg::Choice(_) | Arg::Built(_) => {
            let list = choices(arg.kind).unwrap_or(&[]);
            list.iter()
                .find(|c| c.value.eq_ignore_ascii_case(word))
                .map(|c| Value::Choice(c.value))
                .ok_or_else(|| match arg.kind {
                    // A long list would make the error unreadable, so it names the kind instead.
                    Arg::Built(_) => bad("one the box lists".to_string()),
                    _ => {
                        let names: Vec<&str> = list.iter().map(|c| c.value).collect();
                        bad(format!("one of {}", names.join(", ")))
                    }
                })
        }
        Arg::Whole => word
            .parse::<u64>()
            .map(Value::Whole)
            .map_err(|_| bad("a whole number".to_string())),
        Arg::Number => word
            .parse::<f64>()
            .ok()
            .filter(|n| n.is_finite())
            .map(Value::Number)
            .ok_or_else(|| bad("a number".to_string())),
        Arg::Coord => Coord::parse(word)
            .map(Value::Coord)
            .ok_or_else(|| bad("a number, or ~ or ^ with a number".to_string())),
        Arg::Word => Ok(Value::Word(word.to_string())),
        Arg::Command => match find(word, specs) {
            Some(s) => Ok(Value::Command(s.name)),
            None => Err(Error::Unknown {
                name: word.to_string(),
                closest: closest(word, specs),
            }),
        },
    }
}

/// Is the argument at `index` the first of a run of coordinates? Examples are offered only there.
fn starts_coords(spec: &Spec, index: usize) -> bool {
    index == 0 || !matches!(spec.args[index - 1].kind, Arg::Coord)
}

/// How many coordinate arguments run from `index` on.
fn coord_run(spec: &Spec, index: usize) -> usize {
    spec.args[index..]
        .iter()
        .take_while(|a| matches!(a.kind, Arg::Coord))
        .count()
}

fn find(name: &str, specs: &'static [Spec]) -> Option<&'static Spec> {
    specs.iter().find(|s| s.name.eq_ignore_ascii_case(name))
}

fn starts_with_ci(full: &str, partial: &str) -> bool {
    full.len() >= partial.len()
        && full.as_bytes()[..partial.len()].eq_ignore_ascii_case(partial.as_bytes())
}

/// The command name closest to `name`, if one is within two edits.
fn closest(name: &str, specs: &'static [Spec]) -> Option<&'static str> {
    specs
        .iter()
        .map(|s| {
            (
                edit_distance(&s.name.to_ascii_lowercase(), &name.to_ascii_lowercase()),
                s.name,
            )
        })
        .filter(|(d, _)| *d <= 2)
        .min_by_key(|(d, _)| *d)
        .map(|(_, n)| n)
}

/// Levenshtein distance between two strings, counted in bytes (command names are ASCII).
fn edit_distance(a: &str, b: &str) -> usize {
    let b: Vec<u8> = b.bytes().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.bytes().enumerate() {
        let mut prev = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let cur = row[j + 1];
            row[j + 1] = if ca == *cb {
                prev
            } else {
                1 + prev.min(row[j]).min(row[j + 1])
            };
            prev = cur;
        }
    }
    row[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    const MODES: &[Choice] = &[
        Choice {
            value: "creative",
            blurb: "Fly, build freely",
        },
        Choice {
            value: "survival",
            blurb: "Gather and craft",
        },
        Choice {
            value: "adventure",
            blurb: "Play, no breaking",
        },
    ];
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
    const GAMEMODE_ARGS: &[ArgSpec] = &[ArgSpec {
        name: "mode",
        kind: Arg::Choice(MODES),
        optional: false,
    }];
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
    const SPECS: &[Spec] = &[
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
            summary: "Show or set the seed",
            args: SEED_ARGS,
        },
        Spec {
            name: "help",
            summary: "List commands or explain one",
            args: HELP_ARGS,
        },
    ];

    #[test]
    fn parses_a_choice_in_any_case() {
        let p = parse("/GameMode Creative", SPECS).unwrap();
        assert_eq!(p.name, "gamemode");
        assert_eq!(p.values, vec![Value::Choice("creative")]);
    }

    #[test]
    fn slash_is_optional() {
        assert_eq!(
            parse("seed 7", SPECS).unwrap().values,
            vec![Value::Whole(7)]
        );
    }

    #[test]
    fn optional_argument_may_be_left_out() {
        assert_eq!(parse("/seed", SPECS).unwrap().values, vec![]);
    }

    #[test]
    fn numbers_are_checked() {
        use crate::coord::Coord::*;
        let p = parse("/tp 1.5 -2 0", SPECS).unwrap();
        assert_eq!(
            p.values,
            vec![
                Value::Coord(Absolute(1.5)),
                Value::Coord(Absolute(-2.0)),
                Value::Coord(Absolute(0.0))
            ]
        );
        assert!(matches!(
            parse("/tp 1 two 3", SPECS),
            Err(Error::Bad { arg: "y", .. })
        ));
        assert!(matches!(
            parse("/tp 1 nan 3", SPECS),
            Err(Error::Bad { .. })
        ));
    }

    #[test]
    fn tilde_and_caret_coordinates_parse() {
        use crate::coord::Coord::*;
        assert_eq!(
            parse("/tp ~ ~10 ~-2", SPECS).unwrap().values,
            vec![
                Value::Coord(Relative(0.0)),
                Value::Coord(Relative(10.0)),
                Value::Coord(Relative(-2.0))
            ]
        );
        assert_eq!(
            parse("/tp ^ ^ ^5", SPECS).unwrap().values,
            vec![
                Value::Coord(Local(0.0)),
                Value::Coord(Local(0.0)),
                Value::Coord(Local(5.0))
            ]
        );
    }

    #[test]
    fn caret_cannot_mix_with_other_coordinates() {
        assert_eq!(
            parse("/tp ^ 5 ^", SPECS),
            Err(Error::Mixed { command: "tp" })
        );
        assert_eq!(
            parse("/tp ~ ^1 ~", SPECS),
            Err(Error::Mixed { command: "tp" })
        );
        assert_eq!(parse("/tp ^ ^ ^", SPECS).unwrap().values.len(), 3);
        assert_eq!(
            parse("/tp ^ 5 ^", SPECS).unwrap_err().message(),
            "/tp mixes ^ with ~ or plain numbers. Use ^ on all three, or none."
        );
    }

    #[test]
    fn coordinate_refusal_names_all_three_forms() {
        let e = parse("/tp 1 ~~ 3", SPECS).unwrap_err();
        assert_eq!(
            e.message(),
            "<y> must be a number, or ~ or ^ with a number, not '~~'."
        );
    }

    #[test]
    fn missing_and_extra_values_are_errors() {
        assert_eq!(
            parse("/tp 1 2", SPECS),
            Err(Error::Missing {
                command: "tp",
                arg: "z"
            })
        );
        assert_eq!(
            parse("/seed 1 2", SPECS),
            Err(Error::Extra {
                command: "seed",
                max: 1
            })
        );
    }

    #[test]
    fn unknown_command_suggests_the_closest_name() {
        let e = parse("/gamemod", SPECS).unwrap_err();
        assert_eq!(
            e.message(),
            "Unknown command /gamemod. Did you mean /gamemode?"
        );
        let e = parse("/zzzz", SPECS).unwrap_err();
        assert_eq!(
            e.message(),
            "Unknown command /zzzz. Type / to see the list."
        );
    }

    #[test]
    fn a_bare_slash_is_empty() {
        assert_eq!(parse("/", SPECS), Err(Error::Empty));
        assert_eq!(parse("   ", SPECS), Err(Error::Empty));
    }

    #[test]
    fn help_takes_a_command_name() {
        assert_eq!(
            parse("/help tp", SPECS).unwrap().values,
            vec![Value::Command("tp")]
        );
        assert!(matches!(
            parse("/help nope", SPECS),
            Err(Error::Unknown { .. })
        ));
    }

    #[test]
    fn bare_slash_lists_every_command() {
        let s = suggest("/", SPECS);
        let labels: Vec<&str> = s.iter().map(|s| s.label.as_str()).collect();
        assert_eq!(labels, vec!["/gamemode", "/tp", "/seed", "/help"]);
        assert_eq!(s[0].insert, "/gamemode ");
    }

    #[test]
    fn partial_name_filters_and_ignores_case() {
        let s = suggest("/GA", SPECS);
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].insert, "/gamemode ");
        assert_eq!(s[0].hint, "Change how you play");
    }

    #[test]
    fn choices_are_suggested_after_the_name() {
        let s = suggest("/gamemode ", SPECS);
        let inserts: Vec<&str> = s.iter().map(|s| s.insert.as_str()).collect();
        assert_eq!(
            inserts,
            vec![
                "/gamemode creative",
                "/gamemode survival",
                "/gamemode adventure"
            ]
        );
        assert_eq!(s[0].hint, "Fly, build freely");
    }

    #[test]
    fn a_partial_choice_narrows_the_list() {
        let s = suggest("/gamemode s", SPECS);
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].insert, "/gamemode survival");
    }

    #[test]
    fn the_first_coordinate_offers_whole_examples() {
        let s = suggest("/tp ", SPECS);
        let inserts: Vec<&str> = s.iter().map(|s| s.insert.as_str()).collect();
        assert_eq!(
            inserts,
            vec!["/tp ~ ~ ~", "/tp ~ ~10 ~", "/tp ^ ^ ^", "/tp ^ ^ ^5"]
        );
        assert_eq!(s[1].label, "/tp ~ ~10 ~");
        assert_eq!(s[1].hint, "Ten blocks up");
    }

    #[test]
    fn a_typed_tilde_or_caret_narrows_the_examples() {
        let s = suggest("/tp ~", SPECS);
        let inserts: Vec<&str> = s.iter().map(|s| s.insert.as_str()).collect();
        assert_eq!(inserts, vec!["/tp ~ ~ ~", "/tp ~ ~10 ~"]);
        let s = suggest("/tp ^", SPECS);
        assert_eq!(s.len(), 2);
        assert!(suggest("/tp 5", SPECS).is_empty());
    }

    #[test]
    fn later_coordinates_show_the_usage() {
        let s = suggest("/tp 5 ", SPECS);
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].label, "/tp <x> <y> <z>");
        assert_eq!(s[0].insert, "/tp 5 ");
    }

    #[test]
    fn no_suggestions_without_a_slash_or_past_the_arguments() {
        assert!(suggest("hello", SPECS).is_empty());
        assert!(suggest("/seed 5 ", SPECS).is_empty());
        assert!(suggest("/nope ", SPECS).is_empty());
    }

    #[test]
    fn a_command_argument_suggests_command_names() {
        let s = suggest("/help t", SPECS);
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].insert, "/help tp");
    }

    #[test]
    fn a_later_argument_row_shows_the_whole_command() {
        const MODE_ARGS: &[ArgSpec] = &[
            ArgSpec {
                name: "who",
                kind: Arg::Word,
                optional: false,
            },
            ArgSpec {
                name: "mode",
                kind: Arg::Choice(MODES),
                optional: false,
            },
        ];
        const MODE_SPECS: &[Spec] = &[Spec {
            name: "give_mode",
            summary: "Set a player's mode",
            args: MODE_ARGS,
        }];
        let s = suggest("/give_mode Alice s", MODE_SPECS);
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].label, "/give_mode Alice survival");
        assert_eq!(s[0].insert, "/give_mode Alice survival");
        assert_eq!(s[0].hint, "Gather and craft");
        let s = suggest("/give_mode Alice ", MODE_SPECS);
        assert_eq!(s[0].label, "/give_mode Alice creative");
        assert_eq!(s.len(), 3);
    }

    #[test]
    fn usage_marks_optional_arguments() {
        assert_eq!(usage(&SPECS[2]), "/seed [seed]");
        assert_eq!(usage(&SPECS[1]), "/tp <x> <y> <z>");
    }
}
