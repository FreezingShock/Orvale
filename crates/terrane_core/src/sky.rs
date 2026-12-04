//! The world clock: time of day, the day count, the seasons, and where the sun and moon stand.
//! Pure math with no dependencies. The renderer turns these into the sky, the light and the fog;
//! the game picks the calendar (day length, season length) and gives the seasons their names.
//!
//! Time is one number, `WorldTime::days`: whole days since the world began plus the fraction of the
//! current day (0.0 is midnight, 0.5 is noon). Season 0 begins the year; the year is four seasons of
//! `Calendar::season_days` days. The sun's height follows a simple orbit at `Calendar::latitude`, so
//! days are longer and noons higher in season 1 and shorter and lower in season 3.
use core::f64::consts::TAU;

/// Seasons per year.
pub const SEASONS: u32 = 4;

/// How long things take. The game chooses these; the engine only does the arithmetic.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Calendar {
    /// Real seconds in one full day at normal speed.
    pub day_seconds: f64,
    /// Days in each season.
    pub season_days: u32,
    /// Latitude of the world in radians. Higher means a bigger swing in day length across the year.
    pub latitude: f64,
    /// Days from one full moon to the next.
    pub moon_days: f64,
    /// Largest tilt of the sun's path over the year, in radians (Earth's is 0.41).
    pub tilt: f64,
}

impl Default for Calendar {
    fn default() -> Self {
        Self {
            day_seconds: 1440.0,
            season_days: 24,
            latitude: 0.78,
            moon_days: 8.0,
            tilt: 0.41,
        }
    }
}

impl Calendar {
    /// Days in one year.
    pub fn year_days(&self) -> u32 {
        self.season_days * SEASONS
    }
}

/// A moment in the world.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Default)]
pub struct WorldTime {
    /// Days since the world began. The fraction is the time of day: 0.0 midnight, 0.5 noon.
    pub days: f64,
}

impl WorldTime {
    /// A moment from a season (0-3), a day in it (0-based) and an hour (0-24), in the first year.
    pub fn at(cal: &Calendar, season: u32, day: u32, hour: f64) -> Self {
        let d = (season % SEASONS) * cal.season_days + day.min(cal.season_days.saturating_sub(1));
        Self {
            days: d as f64 + (hour / 24.0).clamp(0.0, 0.999_999),
        }
    }
    /// Hours since midnight, 0.0 to 24.0.
    pub fn hour(&self) -> f64 {
        self.days.rem_euclid(1.0) * 24.0
    }
    /// Whole days since the world began.
    pub fn day_count(&self) -> u64 {
        self.days.max(0.0).floor() as u64
    }
    /// Day within the year, counting from 0.
    pub fn day_of_year(&self, cal: &Calendar) -> u32 {
        (self.day_count() % cal.year_days() as u64) as u32
    }
    /// Which season it is, 0 to 3.
    pub fn season(&self, cal: &Calendar) -> u32 {
        self.day_of_year(cal) / cal.season_days
    }
    /// Day within the season, counting from 0.
    pub fn day_of_season(&self, cal: &Calendar) -> u32 {
        self.day_of_year(cal) % cal.season_days
    }
    /// How far through the year, 0.0 to 1.0, including the time of day.
    pub fn year_phase(&self, cal: &Calendar) -> f64 {
        (self.days / cal.year_days() as f64).rem_euclid(1.0)
    }
    /// How much each season shows right now. Each peaks at 1.0 in the middle of its season and hands
    /// over smoothly to the next, so colours drift across the season boundary instead of snapping.
    /// The four weights add up to 1.
    pub fn season_weights(&self, cal: &Calendar) -> [f32; 4] {
        let s = self.year_phase(cal) * SEASONS as f64; // 0..4, season i covers i..i+1
        let mut w = [0.0f64; 4];
        for (i, wi) in w.iter_mut().enumerate() {
            // Distance from the middle of season i, around the year.
            let d = (s - i as f64 - 0.5).rem_euclid(4.0);
            let d = d.min(4.0 - d);
            *wi = (1.0 - d).max(0.0);
        }
        let sum: f64 = w.iter().sum();
        w.map(|x| (x / sum) as f32)
    }
    /// Moves the clock on by `seconds` of real time at `speed` (1.0 is normal).
    pub fn advance(&mut self, cal: &Calendar, seconds: f64, speed: f64) {
        self.days += seconds * speed / cal.day_seconds;
    }
    /// Keeps the day and sets the hour.
    pub fn set_hour(&mut self, hour: f64) {
        self.days = self.days.floor() + (hour / 24.0).rem_euclid(1.0);
    }
    /// Moves forward to the next time the clock reads `hour` (today if it is still ahead, else tomorrow).
    pub fn skip_to_hour(&mut self, hour: f64) {
        let target = self.days.floor() + (hour / 24.0).rem_euclid(1.0);
        self.days = if target > self.days {
            target
        } else {
            target + 1.0
        };
    }
    /// Keeps the year and the hour and jumps to `day` (0-based) of `season`.
    pub fn set_season_day(&mut self, cal: &Calendar, season: u32, day: u32) {
        let year = (self.day_count() / cal.year_days() as u64) as f64;
        let hour = self.hour();
        let d = (season % SEASONS) * cal.season_days + day.min(cal.season_days - 1);
        self.days = year * cal.year_days() as f64 + d as f64 + hour / 24.0;
    }
    /// The time as one line of text for a save file: the day count with its fraction.
    pub fn to_text(&self) -> String {
        format!("{:.6}\n", self.days)
    }
    /// Reads a line written by `to_text`. Anything else (empty, garbled, negative or not finite) is None.
    pub fn from_text(text: &str) -> Option<Self> {
        let days: f64 = text.trim().parse().ok()?;
        (days.is_finite() && days >= 0.0).then_some(Self { days })
    }
    /// Tilt of the sun's path today, radians. Highest in the middle of season 1, lowest in the middle
    /// of season 3, zero in the middle of seasons 0 and 2.
    pub fn declination(&self, cal: &Calendar) -> f64 {
        cal.tilt * (TAU * (self.year_phase(cal) - 0.125)).sin()
    }
    /// Unit direction toward the sun. x is east, y is up, z is south. Below the horizon y < 0.
    pub fn sun_dir(&self, cal: &Calendar) -> [f32; 3] {
        let h = TAU * (self.hour() / 24.0) - core::f64::consts::PI; // 0 at noon
        let dec = self.declination(cal);
        low_mornings(
            orbit(cal.latitude, dec, h),
            orbit(cal.latitude, dec, 0.0)[1],
        )
    }
    /// Moon phase, 0.0 to 1.0: 0 new, 0.5 full.
    pub fn moon_phase(&self, cal: &Calendar) -> f64 {
        (self.days / cal.moon_days).rem_euclid(1.0)
    }
    /// Unit direction toward the moon. It trails the sun by its phase, so a full moon rises at sunset
    /// and stands highest at midnight. Its path tilts the other way from the sun's.
    pub fn moon_dir(&self, cal: &Calendar) -> [f32; 3] {
        let h = TAU * (self.hour() / 24.0) - core::f64::consts::PI - TAU * self.moon_phase(cal);
        orbit(cal.latitude, -0.7 * self.declination(cal), h)
    }
    /// How light the sky is, 0.0 (deep night) to 1.0 (full day), from the sun's height.
    pub fn daylight(&self, cal: &Calendar) -> f32 {
        let y = self.sun_dir(cal)[1];
        smooth(-0.12, 0.22, y)
    }
}

/// A body on the celestial sphere at declination `dec` and hour angle `h`, seen from latitude `lat`.
fn orbit(lat: f64, dec: f64, h: f64) -> [f32; 3] {
    let east = -dec.cos() * h.sin();
    let up = lat.sin() * dec.sin() + lat.cos() * dec.cos() * h.cos();
    let north = lat.cos() * dec.sin() - lat.sin() * dec.cos() * h.cos();
    let len = (east * east + up * up + north * north).sqrt();
    [
        (east / len) as f32,
        (up / len) as f32,
        (-north / len) as f32,
    ]
}

/// How strongly the sun's height above the horizon is bent toward the horizon, away from noon. The sky reads
/// best with long golden mornings and evenings, so the sun lingers low: at 7:00 it stands at about a fifth of
/// its noon height instead of two fifths. Sunrise, sunset and noon are unchanged.
pub const LOW_SUN_POWER: f32 = 2.0;

/// Bends a sun direction's height: `y' = noon * (y / noon)^LOW_SUN_POWER` for a sun above the horizon,
/// keeping its compass direction. Below the horizon it is left alone.
fn low_mornings(v: [f32; 3], noon: f32) -> [f32; 3] {
    if v[1] <= 0.0 || noon <= 0.0 {
        return v;
    }
    let y = noon * (v[1] / noon).min(1.0).powf(LOW_SUN_POWER);
    let flat = (v[0] * v[0] + v[2] * v[2]).sqrt().max(1e-6);
    let k = (1.0 - y * y).max(0.0).sqrt() / flat;
    [v[0] * k, y, v[2] * k]
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cal() -> Calendar {
        Calendar::default()
    }

    #[test]
    fn noon_is_up_and_midnight_is_down() {
        let c = cal();
        for season in 0..4 {
            let noon = WorldTime::at(&c, season, 10, 12.0).sun_dir(&c);
            let night = WorldTime::at(&c, season, 10, 0.0).sun_dir(&c);
            assert!(noon[1] > 0.3, "season {season} noon sun {noon:?}");
            assert!(night[1] < -0.3, "season {season} midnight sun {night:?}");
            // Noon sun is due south (+z) at this latitude.
            assert!(noon[2] > 0.0 && noon[0].abs() < 1e-3);
        }
    }

    #[test]
    fn mornings_and_evenings_stay_low() {
        let c = cal();
        for season in 0..4 {
            let noon = WorldTime::at(&c, season, 12, 12.0).sun_dir(&c)[1];
            let seven = WorldTime::at(&c, season, 12, 7.0).sun_dir(&c)[1];
            let five = WorldTime::at(&c, season, 12, 17.0).sun_dir(&c)[1];
            assert!(
                seven < noon * 0.35,
                "season {season}: 7:00 {seven}, noon {noon}"
            );
            assert!((seven - five).abs() < 0.02, "mirrored: {seven} vs {five}");
        }
    }

    #[test]
    fn sun_rises_in_the_east() {
        let c = cal();
        let morning = WorldTime::at(&c, 0, 12, 7.0).sun_dir(&c);
        let evening = WorldTime::at(&c, 0, 12, 17.0).sun_dir(&c);
        assert!(morning[0] > 0.5 && evening[0] < -0.5);
    }

    #[test]
    fn summer_noon_is_higher_and_days_longer_than_winter() {
        let c = cal();
        let summer = WorldTime::at(&c, 1, 12, 12.0).sun_dir(&c)[1];
        let winter = WorldTime::at(&c, 3, 12, 12.0).sun_dir(&c)[1];
        assert!(summer > winter + 0.4, "summer {summer} winter {winter}");
        // At 6 PM the summer sun is still up and the winter sun has set.
        assert!(WorldTime::at(&c, 1, 12, 18.0).sun_dir(&c)[1] > 0.0);
        assert!(WorldTime::at(&c, 3, 12, 18.0).sun_dir(&c)[1] < 0.0);
    }

    #[test]
    fn directions_are_unit() {
        let c = cal();
        for i in 0..500 {
            let t = WorldTime {
                days: i as f64 * 0.377,
            };
            for v in [t.sun_dir(&c), t.moon_dir(&c)] {
                let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
                assert!((l - 1.0).abs() < 1e-5);
            }
        }
    }

    #[test]
    fn full_moon_is_high_at_midnight() {
        let c = cal();
        // Phase 0.5 at day 4 of an 8-day month.
        let t = WorldTime { days: 4.0 };
        assert!((t.moon_phase(&c) - 0.5).abs() < 1e-9);
        assert!(t.moon_dir(&c)[1] > 0.3);
    }

    #[test]
    fn season_weights_sum_to_one_and_peak_mid_season() {
        let c = cal();
        for i in 0..400 {
            let t = WorldTime {
                days: i as f64 * 0.31,
            };
            let w = t.season_weights(&c);
            assert!((w.iter().sum::<f32>() - 1.0).abs() < 1e-5);
        }
        let mid_autumn = WorldTime::at(&c, 2, 12, 0.0).season_weights(&c);
        assert!(mid_autumn[2] > 0.95);
    }

    #[test]
    fn season_and_day_counting() {
        let c = cal();
        let mut t = WorldTime::at(&c, 2, 5, 8.0);
        assert_eq!(t.season(&c), 2);
        assert_eq!(t.day_of_season(&c), 5);
        assert!((t.hour() - 8.0).abs() < 1e-6);
        t.set_season_day(&c, 3, 0);
        assert_eq!((t.season(&c), t.day_of_season(&c)), (3, 0));
        assert!((t.hour() - 8.0).abs() < 1e-6);
        // Rolls over into the next year.
        t.set_season_day(&c, 3, 23);
        t.days += 1.0;
        assert_eq!((t.season(&c), t.day_of_season(&c)), (0, 0));
    }

    #[test]
    fn skip_to_hour_never_goes_back() {
        let mut t = WorldTime { days: 3.75 }; // 6 PM
        t.skip_to_hour(7.0);
        assert!((t.days - 4.0 - 7.0 / 24.0).abs() < 1e-9);
        t.skip_to_hour(12.0);
        assert!((t.days - 4.5).abs() < 1e-9);
    }

    #[test]
    fn text_round_trips_and_rejects_garbage() {
        let t = WorldTime { days: 52.354_25 };
        let back = WorldTime::from_text(&t.to_text()).unwrap();
        assert!((back.days - t.days).abs() < 1e-6);
        for bad in ["", "abc", "-3", "NaN", "inf"] {
            assert!(WorldTime::from_text(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn advance_follows_the_day_length() {
        let c = cal();
        let mut t = WorldTime::default();
        t.advance(&c, c.day_seconds / 2.0, 1.0);
        assert!((t.hour() - 12.0).abs() < 1e-6);
    }
}
