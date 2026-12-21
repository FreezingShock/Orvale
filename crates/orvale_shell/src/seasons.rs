//! Orvale's calendar: the four seasons and their names, how long a day lasts, where a new world starts
//! (an autumn morning, so the first sight is the cozy autumn village), and the words the clock is shown in.
//! The clock itself is the engine's (`terrane_core::sky`); this file only names and sizes it.
use terrane_core::sky::{Calendar, WorldTime};

/// The seasons in calendar order. The engine's season 0 is Spring.
pub const NAMES: [&str; 4] = ["Spring", "Summer", "Autumn", "Winter"];
/// Each season's colour, in the order of `NAMES`: spring green, summer gold, autumn rust, winter icy blue. The
/// pause menu's season chip and the season pill both read it, so they always match.
pub const COLOURS: [[u8; 3]; 4] = [
    [0x8F, 0xC2, 0x7A],
    [0xE9, 0xB8, 0x4A],
    [0xC8, 0x5E, 0x2C],
    [0x7E, 0x9C, 0xCC],
];
/// The season a new world starts in.
pub const START_SEASON: u32 = 2;
/// The hour a new world starts at: half past eight in the morning.
pub const START_HOUR: f64 = 8.5;

/// The quick times on the time panel and in `/time`: name, hour.
pub const QUICK: [(&str, f64); 4] = [
    ("morning", 6.5),
    ("noon", 12.0),
    ("evening", 17.75),
    ("night", 22.5),
];

/// Orvale's calendar: a 24-minute day and 24-day seasons, so a season takes about ten hours of play.
pub fn calendar() -> Calendar {
    Calendar {
        day_seconds: 24.0 * 60.0,
        season_days: 24,
        ..Calendar::default()
    }
}

/// Orvale's weather: rainy springs, mostly fair summers with the odd thunderstorm, grey autumns, snowy winters. A
/// weather slot is 7 game hours (7 real minutes), and two slots hand over across about an hour and a half.
pub fn climate() -> terrane_core::weather::Climate {
    terrane_core::weather::Climate {
        // [clear, cloudy, rain, storm]
        chances: [
            [0.30, 0.22, 0.38, 0.10],
            [0.62, 0.18, 0.10, 0.10],
            [0.36, 0.30, 0.26, 0.08],
            [0.34, 0.30, 0.33, 0.03],
        ],
        cold: [0.15, 0.0, 0.25, 1.0],
        slot_hours: 7.0,
        blend_hours: 1.6,
        // Damp, cool mornings: misty autumn and spring, rare in high summer.
        fog_chance: [0.34, 0.12, 0.45, 0.28],
    }
}

/// What falls in each biome: the desert is nearly dry and never snows, the steppe never snows (winter rain
/// instead), the snow fields always snow, everywhere else follows the season.
pub fn weather_local(b: terrane_core::terrain::Biome) -> terrane_core::weather::Local {
    use terrane_core::terrain::Biome;
    use terrane_core::weather::Local;
    match b {
        Biome::Desert => Local {
            wet: 0.12,
            never_snow: true,
            always_snow: false,
        },
        Biome::Steppe => Local {
            wet: 0.8,
            never_snow: true,
            always_snow: false,
        },
        Biome::Snow => Local {
            wet: 1.0,
            never_snow: false,
            always_snow: true,
        },
        _ => Local {
            wet: 1.0,
            never_snow: false,
            always_snow: false,
        },
    }
}

/// The moment a new world begins.
pub fn start() -> WorldTime {
    WorldTime::at(&calendar(), START_SEASON, 0, START_HOUR)
}

/// The season named `name` (any case), as its index.
pub fn by_name(name: &str) -> Option<u32> {
    NAMES
        .iter()
        .position(|n| n.eq_ignore_ascii_case(name))
        .map(|i| i as u32)
}

/// A clock reading: "4:48" and "PM".
pub fn clock(hour: f64) -> (String, &'static str) {
    let minutes = ((hour.rem_euclid(24.0) * 60.0 + 1e-6).floor() as u32).min(24 * 60 - 1);
    let (h, m) = (minutes / 60, minutes % 60);
    let h12 = (h + 11) % 12 + 1;
    (format!("{h12}:{m:02}"), if h < 12 { "AM" } else { "PM" })
}

/// The part of the day as a name, for labels and chips: Night, Dawn, Morning, Noon, Afternoon, Dusk, Evening.
pub fn period(hour: f64) -> &'static str {
    match hour.rem_euclid(24.0) {
        h if h < 5.0 => "Night",
        h if h < 7.5 => "Dawn",
        h if h < 11.0 => "Morning",
        h if h < 13.5 => "Noon",
        h if h < 16.5 => "Afternoon",
        h if h < 18.5 => "Dusk",
        h if h < 21.0 => "Evening",
        _ => "Night",
    }
}

/// The six times the pause menu offers: name, and the hour it sets the clock to.
pub const CHOICES: [(&str, f64); 6] = [
    ("Morning", 8.5),
    ("Noon", 12.5),
    ("Afternoon", 15.5),
    ("Evening", 19.0),
    ("Night", 22.0),
    ("Midnight", 0.0),
];

/// The choice the clock is nearest to, by name, so the pause menu can show the live time.
pub fn choice(hour: f64) -> &'static str {
    let h = hour.rem_euclid(24.0);
    CHOICES
        .iter()
        .min_by(|a, b| {
            let d = |c: f64| {
                let x = (h - c).abs();
                x.min(24.0 - x)
            };
            d(a.1).total_cmp(&d(b.1))
        })
        .map(|c| c.0)
        .unwrap_or("Noon")
}

/// The current season's name.
pub fn season_name(t: &WorldTime) -> &'static str {
    NAMES[t.season(&calendar()) as usize]
}

/// "Autumn, Day 13": the season and the day within it (counted from 1).
pub fn date(t: &WorldTime) -> String {
    let cal = calendar();
    format!(
        "{}, Day {}",
        NAMES[t.season(&cal) as usize],
        t.day_of_season(&cal) + 1
    )
}

/// "Autumn, Day 13, 4:48 PM": the whole reading, for chat lines.
pub fn reading(t: &WorldTime) -> String {
    let (c, ampm) = clock(t.hour());
    format!("{}, {c} {ampm}", date(t))
}

/// The reading of a saved world's clock, from the text of its `time.txt`. None if the text is not a time.
pub fn saved_reading(text: &str) -> Option<String> {
    WorldTime::from_text(text).map(|t| reading(&t))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_world_starts_on_an_autumn_morning() {
        let t = start();
        assert_eq!(reading(&t), "Autumn, Day 1, 8:30 AM");
        // The sun is up.
        assert!(t.sun_dir(&calendar())[1] > 0.05);
    }

    #[test]
    fn a_saved_clock_reads_back_as_chat_reads_it() {
        let text = start().to_text();
        assert_eq!(
            saved_reading(&text).as_deref(),
            Some("Autumn, Day 1, 8:30 AM")
        );
        assert_eq!(saved_reading(""), None);
        assert_eq!(saved_reading("not a time"), None);
    }

    #[test]
    fn clock_reads_twelve_hour_time() {
        assert_eq!(clock(0.0), ("12:00".to_string(), "AM"));
        assert_eq!(clock(12.5), ("12:30".to_string(), "PM"));
        assert_eq!(clock(16.8), ("4:48".to_string(), "PM"));
        assert_eq!(clock(23.99), ("11:59".to_string(), "PM"));
    }

    #[test]
    fn each_choice_reads_back_as_itself() {
        for (name, hour) in CHOICES {
            assert_eq!(choice(hour), name);
        }
        assert_eq!(choice(23.9), "Midnight");
        assert_eq!(choice(13.0), "Noon");
    }

    #[test]
    fn periods_cover_the_day() {
        assert_eq!(period(6.0), "Dawn");
        assert_eq!(period(12.0), "Noon");
        assert_eq!(period(17.6), "Dusk");
        assert_eq!(period(23.0), "Night");
        assert_eq!(period(2.0), "Night");
    }

    #[test]
    fn season_names_match_any_case() {
        assert_eq!(by_name("winter"), Some(3));
        assert_eq!(by_name("AUTUMN"), Some(2));
        assert_eq!(by_name("fall"), None);
    }

    #[test]
    fn quick_times_are_in_order_and_in_the_day() {
        for w in QUICK.windows(2) {
            assert!(w[0].1 < w[1].1);
        }
        assert!(QUICK.iter().all(|q| (0.0..24.0).contains(&q.1)));
    }
}
