//! What the player and each villager have between them, kept across quits (20 Dec 2026, Nate): the crop quest
//! taken, hand-ins made, how far the story is told, trades made. From those comes the friendship level.
//!
//! Pure data and text, no I/O: the app reads and writes `villagers.txt` in the world's save folder and applies
//! the entries to villagers as they appear. A villager is found again by `key` (a Garden post's name, or
//! "name/trade" in the village).
use std::collections::BTreeMap;

/// One villager's kept state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Bond {
    pub taken: bool,
    pub done: u32,
    pub story: usize,
    pub trades: u32,
}

/// How well a villager knows the player. Grows with hand-ins (3 points each) and trades (1 each).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Stranger = 0,
    Acquaintance = 1,
    Friend = 2,
    Trusted = 3,
}

/// Points needed for levels 1, 2 and 3.
pub const STEPS: [u32; 3] = [3, 9, 18];

impl Level {
    pub fn from_points(p: u32) -> Level {
        match STEPS.iter().filter(|&&s| p >= s).count() {
            0 => Level::Stranger,
            1 => Level::Acquaintance,
            2 => Level::Friend,
            _ => Level::Trusted,
        }
    }

    pub fn name(self) -> &'static str {
        ["Stranger", "Acquaintance", "Friend", "Trusted"][self as usize]
    }
}

impl Bond {
    pub fn points(&self) -> u32 {
        self.done * 3 + self.trades
    }

    pub fn level(&self) -> Level {
        Level::from_points(self.points())
    }
}

/// Everyone's bond, by key.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Bonds {
    pub map: BTreeMap<String, Bond>,
}

impl Bonds {
    /// One line per villager: `key|taken|done|story|trades`. Keys never hold `|` or a newline.
    pub fn to_text(&self) -> String {
        let mut s = String::from("bonds 1\n");
        for (k, b) in &self.map {
            if *b == Bond::default() {
                continue;
            }
            s.push_str(&format!(
                "{}|{}|{}|{}|{}\n",
                k.replace(['|', '\n'], " "),
                b.taken as u8,
                b.done,
                b.story,
                b.trades
            ));
        }
        s
    }

    /// Reads what `to_text` wrote. Bad lines are skipped; a wrong header gives nothing.
    pub fn from_text(t: &str) -> Bonds {
        let mut out = Bonds::default();
        let mut lines = t.lines();
        if lines.next() != Some("bonds 1") {
            return out;
        }
        for l in lines {
            let f: Vec<&str> = l.split('|').collect();
            if let [k, taken, done, story, trades] = f[..] {
                if let (Ok(done), Ok(story), Ok(trades)) =
                    (done.parse(), story.parse(), trades.parse())
                {
                    out.map.insert(
                        k.to_string(),
                        Bond {
                            taken: taken == "1",
                            done,
                            story,
                            trades,
                        },
                    );
                }
            }
        }
        out
    }
}

/// The lines a villager adds at each level on top of its usual talk (empty at Stranger). Warmer each step.
pub fn warm_line(level: Level, name: &str, n: u32) -> Option<String> {
    const KNOWN: [&str; 3] = [
        "Good to see you again.",
        "You've a face I'm starting to look for in a crowd.",
        "Oh, it's you. Sit a moment if you like.",
    ];
    const FRIEND: [&str; 3] = [
        "Between us, you're the best thing to happen to this place all season.",
        "I saved you the good seat. Don't tell the others.",
        "You'd tell me if I were being a bore, wouldn't you? Friends do.",
    ];
    const TRUSTED: [&str; 3] = [
        "{name} doesn't say this often, but I'd trust you with the keys to the place.",
        "Anything you need, you ask. I mean it. Anything.",
        "Few people I'd rather see coming up the road.",
    ];
    let pool: &[&str; 3] = match level {
        Level::Stranger => return None,
        Level::Acquaintance => &KNOWN,
        Level::Friend => &FRIEND,
        Level::Trusted => &TRUSTED,
    };
    Some(pool[n as usize % 3].replace("{name}", name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_and_skips_empty() {
        let mut b = Bonds::default();
        b.map.insert(
            "Hallie".into(),
            Bond {
                taken: true,
                done: 4,
                story: 2,
                trades: 0,
            },
        );
        b.map.insert("Nobody".into(), Bond::default());
        let back = Bonds::from_text(&b.to_text());
        assert_eq!(back.map.len(), 1);
        assert_eq!(back.map["Hallie"], b.map["Hallie"]);
    }

    #[test]
    fn junk_is_ignored() {
        assert!(Bonds::from_text("nonsense").map.is_empty());
        let b = Bonds::from_text("bonds 1\nbad\nA|1|x|0|0\nB|0|1|0|2\n");
        assert_eq!(b.map.len(), 1);
        assert_eq!(b.map["B"].trades, 2);
    }

    #[test]
    fn levels_grow_with_hand_ins() {
        let mut b = Bond::default();
        assert_eq!(b.level(), Level::Stranger);
        b.done = 1;
        assert_eq!(b.level(), Level::Acquaintance);
        b.done = 3;
        assert_eq!(b.level(), Level::Friend);
        b.done = 6;
        assert_eq!(b.level(), Level::Trusted);
        assert!(warm_line(Level::Stranger, "A", 0).is_none());
        assert!(warm_line(Level::Trusted, "Ann", 0).unwrap().contains("Ann"));
    }
}
