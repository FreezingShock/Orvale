//! `--export-sky <folder>`: Orvale's sky as pictures, for use outside the game (docs/workflow/sky-export.md).
//! The engine draws it (`terrane_app::app::sky_export`); this file picks the times of day and the date.
//!
//! Options: `--sky-day <day of year>` (default 60, the middle of autumn, a full moon), `--sky-seed <seed>` (default 7),
//! `--sky-as-played` (the sun, the moon and each hour's own clouds stay in, for checking against screenshots).
use orvale_core::seasons;
use terrane_app::app::sky_export::{export, Plan, Time};

/// Autumn day 13: the season a new world starts in, at its fullest colour, with a full moon.
const DAY: f64 = 60.0;
/// The hour whose cloud cover every time shares.
const CLOUD_HOUR: f64 = 12.0;

/// The named times: the six the pause menu sets, plus Dawn and Dusk, which the clock names but the menu does not
/// offer. Those two stand in the middle of the hours that carry their name (5:00 to 7:30 and 16:30 to 18:30).
pub fn named() -> Vec<(&'static str, f64)> {
    let mut v = seasons::CHOICES.to_vec();
    v.extend([("Dawn", 6.25), ("Dusk", 17.5)]);
    v.sort_by(|a, b| a.1.total_cmp(&b.1));
    v
}

/// The named times with the halfway point of each blend between them, in clock order round the day.
pub fn times() -> Vec<Time> {
    let named = named();
    let mut out = Vec::new();
    for (i, &(name, hour)) in named.iter().enumerate() {
        let (next, next_hour) = named[(i + 1) % named.len()];
        let gap = (next_hour - hour).rem_euclid(24.0);
        let slug = |n: &str| n.to_lowercase();
        out.push(Time {
            name: slug(name),
            hour,
            halfway: false,
        });
        out.push(Time {
            name: format!("{}-to-{}", slug(name), slug(next)),
            hour: (hour + gap / 2.0).rem_euclid(24.0),
            halfway: true,
        });
    }
    out
}

/// Runs the export when the command line asks for it. The exit code, or `None` to start the game as usual.
pub fn from_args() -> Option<i32> {
    let args: Vec<String> = std::env::args().collect();
    let after = |flag: &str| {
        args.iter()
            .position(|a| a == flag)
            .map(|i| args.get(i + 1).cloned().unwrap_or_default())
    };
    let folder = after("--export-sky")?;
    let day = after("--sky-day").map_or(Some(DAY), |v| v.parse().ok());
    let seed = after("--sky-seed").map_or(Some(7), |v| v.parse().ok());
    let (Some(day), Some(seed), false) = (day, seed, folder.is_empty() || folder.starts_with("--"))
    else {
        eprintln!(
            "use: --export-sky <folder> [--sky-day <0-95>] [--sky-seed <seed>] [--sky-as-played]"
        );
        return Some(2);
    };
    let plan = Plan {
        folder: folder.into(),
        day,
        seed,
        cloud_hour: CLOUD_HOUR,
        as_played: args.iter().any(|a| a == "--sky-as-played"),
        times: times(),
    };
    Some(match export(&plan) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("sky export failed: {e}");
            1
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_name_sits_in_its_own_part_of_the_day() {
        for (name, hour) in named() {
            let want = if name == "Midnight" { "Night" } else { name };
            assert_eq!(seasons::period(hour), want, "{name} at {hour}");
        }
    }

    #[test]
    fn halfway_points_lie_between_their_neighbours() {
        let t = times();
        assert_eq!(t.len(), 16);
        assert!(t.windows(2).all(|w| w[0].hour < w[1].hour));
        assert_eq!(t[15].name, "night-to-midnight");
        assert_eq!(t[15].hour, 23.0);
    }
}
