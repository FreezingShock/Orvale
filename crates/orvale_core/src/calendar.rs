//! What happens on which day: the data behind the Hearthbook's Calendar page.
//!
//! Pure rules, no drawing. The world clock (`terrane_core::sky`) and the season names (`seasons`) are the inputs; the
//! output is, for any day, its events, and for the current season a grid of days to draw. Events are derived from the
//! day count alone, so the same day always has the same events.
//!
//! The events: a festival on the last day of each season, a market every `MARKET_EVERY` days, a full moon every moon
//! cycle, and the day a new season begins. Crops are not tied to a day (they grow by minutes, `crops::TICKS_PER_STAGE`),
//! so the page shows their ripening time as a note instead of a date.

use crate::crops;
use crate::seasons;
use terrane_core::sky::{Calendar, WorldTime};

/// Days between market days. Day 0 of the world is one.
pub const MARKET_EVERY: u64 = 7;
/// How many days ahead `upcoming` looks before it gives up (a full year).
const LOOK_AHEAD: u64 = 96;

/// The festival that ends each season, in season order.
pub const FESTIVALS: [&str; 4] = [
    "Blossom Fair",
    "Tide Regatta",
    "Harvest Festival",
    "Lantern Night",
];

/// What kind of event it is. The page gives each kind its own marker colour and sprite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Festival,
    Market,
    FullMoon,
    NewSeason,
}

impl Kind {
    /// The sprite that stands for the kind on the page (names in `hub::sprites`).
    pub fn sprite(self, season: u32) -> &'static str {
        match self {
            Kind::Festival => ["oak_sapling", "comb", "log", "pearl"][season as usize % 4],
            Kind::Market => "storage",
            Kind::FullMoon => "lantern",
            Kind::NewSeason => "level",
        }
    }
    /// The marker colour of the kind.
    pub fn colour(self) -> [u8; 3] {
        match self {
            Kind::Festival => [0xF6, 0xCB, 0x52],
            Kind::Market => [0x7E, 0xB6, 0xE0],
            Kind::FullMoon => [0xD8, 0xD4, 0xF2],
            Kind::NewSeason => [0x8F, 0xC2, 0x7A],
        }
    }
    /// The short name of the kind, for lists.
    pub fn label(self) -> &'static str {
        match self {
            Kind::Festival => "Festival",
            Kind::Market => "Market",
            Kind::FullMoon => "Night sky",
            Kind::NewSeason => "Season",
        }
    }
}

/// One event on one day.
#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    pub kind: Kind,
    pub name: String,
    pub blurb: &'static str,
    /// Days since the world began.
    pub day: u64,
    /// The season the day is in, 0 to 3.
    pub season: u32,
}

fn cal() -> Calendar {
    seasons::calendar()
}

/// True on the Harvest Festival: the last day of autumn, whole day. The festival square in the Garden is built for it,
/// and harvesting pays double Farming XP while it lasts (`FESTIVAL_FARMING_XP`).
pub fn is_harvest_festival(t: &WorldTime) -> bool {
    let c = cal();
    t.season(&c) == HARVEST_SEASON && t.day_of_season(&c) == c.season_days - 1
}

/// The season of the Harvest Festival: autumn.
pub const HARVEST_SEASON: u32 = 2;
/// Farming XP from a harvest is multiplied by this on the Harvest Festival.
pub const FESTIVAL_FARMING_XP: u64 = 2;

/// The time at the start of `day`.
fn at(day: u64) -> WorldTime {
    WorldTime { days: day as f64 }
}

/// The season of `day` (0 to 3) and its day within it (from 0).
pub fn locate(day: u64) -> (u32, u32) {
    let c = cal();
    let t = at(day);
    (t.season(&c), t.day_of_season(&c))
}

/// True if the moon is full on the evening of `day`.
fn full_moon(day: u64) -> bool {
    let evening = WorldTime {
        days: day as f64 + 21.0 / 24.0,
    };
    let c = cal();
    let step = 0.5 / c.moon_days;
    // Full on the evening of this day and not already closer to full on the evening before or after.
    let off = |d: f64| {
        let p = WorldTime { days: d }.moon_phase(&c);
        (p - 0.5).abs()
    };
    let here = off(evening.days);
    here <= step && here < off(evening.days - 1.0) && here <= off(evening.days + 1.0)
}

/// Every event on `day`, in the order they are listed.
pub fn events_on(day: u64) -> Vec<Event> {
    let c = cal();
    let (season, d) = locate(day);
    let mut out = Vec::new();
    let mut push = |kind, name: String, blurb| {
        out.push(Event {
            kind,
            name,
            blurb,
            day,
            season,
        })
    };
    if d == c.season_days - 1 {
        push(
            Kind::Festival,
            FESTIVALS[season as usize].into(),
            if season == HARVEST_SEASON {
                "The village gathers in the festival square, and every harvest pays double Farming XP."
            } else {
                "The season's last day: the village gathers in the square."
            },
        );
    }
    if d == 0 && day > 0 {
        push(
            Kind::NewSeason,
            format!("{} begins", seasons::NAMES[season as usize]),
            "The grass, the leaves and the weather turn with the season.",
        );
    }
    if day.is_multiple_of(MARKET_EVERY) {
        push(
            Kind::Market,
            "Market Day".into(),
            "Traders visit the square with rare materials.",
        );
    }
    if full_moon(day) {
        push(
            Kind::FullMoon,
            "Full moon".into(),
            "A bright night: the moon stands highest at midnight.",
        );
    }
    out
}

/// The next `n` events from `from` on, counting today, with how many days away each is (0 is today).
pub fn upcoming(from: &WorldTime, n: usize) -> Vec<(u64, Event)> {
    let start = from.day_count();
    let mut out = Vec::new();
    for ahead in 0..LOOK_AHEAD {
        for e in events_on(start + ahead) {
            out.push((ahead, e));
        }
        if out.len() >= n {
            break;
        }
    }
    out.truncate(n);
    out
}

/// One day of the grid.
#[derive(Clone, Debug, PartialEq)]
pub struct Day {
    /// Day within the season, from 1.
    pub number: u32,
    /// Days since the world began.
    pub day: u64,
    pub today: bool,
    pub past: bool,
    pub events: Vec<Event>,
}

/// The season `from` is in, as a grid of its days.
pub fn season_grid(from: &WorldTime) -> Vec<Day> {
    grid_for(from, from.season(&cal()))
}

/// The grid of `season` (0 Spring to 3 Winter) as it comes next: the season `from` is in, or the next one of that name.
pub fn grid_for(from: &WorldTime, season: u32) -> Vec<Day> {
    let c = cal();
    let today = from.day_count();
    let ahead = (season % 4 + 4 - from.season(&c)) % 4;
    let first = today - from.day_of_season(&c) as u64 + ahead as u64 * c.season_days as u64;
    (0..c.season_days as u64)
        .map(|i| {
            let day = first + i;
            Day {
                number: i as u32 + 1,
                day,
                today: day == today,
                past: day < today,
                events: events_on(day),
            }
        })
        .collect()
}

/// The moon's eight phases, from new to waning crescent.
pub const MOON_PHASES: [&str; 8] = [
    "New moon",
    "Waxing crescent",
    "First quarter",
    "Waxing gibbous",
    "Full moon",
    "Waning gibbous",
    "Last quarter",
    "Waning crescent",
];

/// The moon's phase at `t`: its index in `MOON_PHASES` (0 new, 4 full) and how lit it is (0 to 1, waxing then waning).
pub fn moon(t: &WorldTime) -> (usize, f64) {
    let p = t.moon_phase(&cal());
    (((p * 8.0) + 0.5).floor() as usize % 8, p)
}

/// A short phrase for a distance in days: "Today", "Tomorrow", "In 5 days".
pub fn when(ahead: u64) -> String {
    match ahead {
        0 => "Today".into(),
        1 => "Tomorrow".into(),
        n => format!("In {n} days"),
    }
}

/// How long wheat takes to ripen, in whole minutes of play.
pub fn wheat_minutes() -> u32 {
    (crops::RIPE as u64 * crops::TICKS_PER_STAGE / 20 / 60) as u32
}

/// The line about crops under the calendar: wheat ripens by the minute, so it is not tied to a date.
pub fn crop_note() -> String {
    let c = cal();
    let days = wheat_minutes() as f64 * 60.0 / c.day_seconds;
    format!(
        "Wheat ripens {} minutes after sowing (about {:.0}% of a day), watered. Crops ignore the season.",
        wheat_minutes(),
        days * 100.0
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_day_of_each_season_is_its_festival() {
        for s in 0..4u32 {
            let day = (s as u64) * 24 + 23;
            let ev = events_on(day);
            assert!(
                ev.iter()
                    .any(|e| e.kind == Kind::Festival && e.name == FESTIVALS[s as usize]),
                "season {s}"
            );
        }
    }

    #[test]
    fn a_new_season_is_named_on_its_first_day_but_not_day_zero() {
        assert!(events_on(0).iter().all(|e| e.kind != Kind::NewSeason));
        let e = events_on(24);
        assert!(e
            .iter()
            .any(|e| e.kind == Kind::NewSeason && e.name == "Summer begins"));
    }

    #[test]
    fn market_days_come_every_seven_days() {
        let days: Vec<u64> = (0..30)
            .filter(|&d| events_on(d).iter().any(|e| e.kind == Kind::Market))
            .collect();
        assert_eq!(days, vec![0, 7, 14, 21, 28]);
    }

    #[test]
    fn a_full_moon_comes_once_a_cycle() {
        let c = cal();
        let n = (0..96).filter(|&d| full_moon(d)).count();
        let cycles = 96.0 / c.moon_days;
        assert!((n as f64 - cycles).abs() <= 1.0, "{n} full moons");
        // The moon the engine calls full is full on the evening named.
        let d = (0..16).find(|&d| full_moon(d)).unwrap();
        let p = WorldTime {
            days: d as f64 + 21.0 / 24.0,
        }
        .moon_phase(&c);
        assert!((p - 0.5).abs() < 0.07, "{p}");
    }

    #[test]
    fn upcoming_is_ordered_and_starts_today() {
        let t = seasons::start();
        let up = upcoming(&t, 6);
        assert_eq!(up.len(), 6);
        assert!(up.windows(2).all(|w| w[0].0 <= w[1].0));
        assert!(up.iter().all(|(a, e)| e.day == t.day_count() + a));
    }

    #[test]
    fn the_grid_covers_the_season_and_marks_today() {
        let t = seasons::start(); // Autumn, day 1
        let g = season_grid(&t);
        assert_eq!(g.len(), 24);
        assert_eq!(g.iter().filter(|d| d.today).count(), 1);
        assert!(g[0].today);
        assert_eq!(g[0].number, 1);
        assert!(g[23].events.iter().any(|e| e.kind == Kind::Festival));
    }

    #[test]
    fn wheat_takes_seven_minutes() {
        assert_eq!(wheat_minutes(), 7);
        assert!(crop_note().contains("7 minutes"));
    }

    #[test]
    fn a_season_grid_shows_the_next_season_of_that_name() {
        let t = seasons::start(); // Autumn, day 1
        let autumn = grid_for(&t, 2);
        assert_eq!(autumn, season_grid(&t));
        let winter = grid_for(&t, 3);
        assert_eq!(winter[0].day, autumn[23].day + 1);
        assert!(winter.iter().all(|d| !d.past && !d.today));
        // Summer is three seasons on, not the one before.
        let summer = grid_for(&t, 1);
        assert_eq!(summer[0].day, autumn[0].day + 3 * 24);
        assert_eq!(locate(summer[0].day), (1, 0));
    }

    #[test]
    fn the_moon_is_full_on_a_full_moon_evening() {
        let d = (0..16).find(|&d| full_moon(d)).unwrap();
        let (i, _) = moon(&WorldTime {
            days: d as f64 + 21.0 / 24.0,
        });
        assert_eq!(MOON_PHASES[i], "Full moon");
    }

    #[test]
    fn the_harvest_festival_is_the_last_day_of_autumn() {
        let c = cal();
        let last = 2 * c.season_days as u64 + c.season_days as u64 - 1;
        for day in 0..c.year_days() as u64 {
            let t = WorldTime {
                days: day as f64 + 0.5,
            };
            assert_eq!(is_harvest_festival(&t), day == last, "{day}");
        }
        assert!(events_on(last).iter().any(|e| e.name == "Harvest Festival"));
    }

    #[test]
    fn when_reads_plainly() {
        assert_eq!(when(0), "Today");
        assert_eq!(when(1), "Tomorrow");
        assert_eq!(when(5), "In 5 days");
    }
}
