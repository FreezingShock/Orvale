//! The launch splash's timing. It holds until the first frame has drawn, the chunks near the player have loaded
//! their share (`READY_SHARE` of `NEAR_TARGET`), and at least 1.8 s have passed. It never holds past 8 s, then it
//! fades out over 0.6 s. Captures and scripted runs never show it (see `menu_frame`).
//!
//! Two switches for checking it on a PC, both read from the environment once at start:
//! - `TERRANE_SPLASH_LOG=1` prints each state change and each change in the chunk count to stderr.
//! - `TERRANE_SPLASH_AT=0.3,1.5,fade` saves the real frame at those times (seconds from the start, or `fade` for 0.3 s
//!   into the fade) as PNGs in `TERRANE_SPLASH_OUT` (default `splash-shots` in the working directory).
use crate::game::SplashLook;
use std::time::{Duration, Instant};

/// The shortest time the splash holds, so a fast start still shows the card.
const MIN_HOLD: Duration = Duration::from_millis(1800);
/// The longest time it holds, so a slow start still reaches the title.
const MAX_HOLD: Duration = Duration::from_secs(8);
/// The fade out, in seconds.
const FADE: f32 = 0.6;
/// How far from the player a chunk counts as "near", in blocks (the squared distance is compared, see `loaded_near`).
pub const NEAR_BLOCKS: f32 = 48.0;
/// The number of finest chunks within `NEAR_BLOCKS` of the spawn once it has settled. Measured on Xvfb: the count
/// stops at 14 from about 3 s on, and the chunks come from the seed, so the count does not depend on the GPU.
pub const NEAR_TARGET: usize = 14;
/// The share of `NEAR_TARGET` that lets the splash go, once the minimum hold has passed.
const READY_SHARE: f32 = 0.9;
/// How far into the fade a `fade` shot is taken, in seconds.
const FADE_SHOT: f32 = 0.3;
/// The bar eases toward the chunk count at this rate, in bar lengths a second, so it reads as motion. A jump
/// from 0 to 13 chunks in one frame would otherwise sit still on screen until the hold ends.
const BAR_RATE: f32 = 1.0;

/// The launch steps the splash reports, in the order they finish (names from `startup::mark`).
pub const STEPS: [&str; 6] = [
    "seed",
    "world_thread",
    "window",
    "gpu",
    "first_frame",
    "near_done",
];

/// One scheduled picture of the splash.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Shot {
    /// Seconds from the app's start.
    At(f32),
    /// `FADE_SHOT` seconds into the fade.
    Fade,
}

/// The splash's clock. `None` from `look` means it is gone for good.
pub struct Splash {
    fade_from: Option<Instant>,
    done: bool,
    log: bool,
    shots: Vec<(Shot, String)>,
    next_shot: usize,
    seen_frame: bool,
    last_near: Option<usize>,
    hold: &'static str,
    /// The bar's shown length (0 to 1), eased toward its target, and the time of the last frame.
    shown: f32,
    last: Option<Instant>,
}

impl Default for Splash {
    fn default() -> Self {
        Self::from_env()
    }
}

impl Splash {
    /// A splash that reads `TERRANE_SPLASH_LOG` and `TERRANE_SPLASH_AT` once.
    pub fn from_env() -> Self {
        let log = std::env::var_os("TERRANE_SPLASH_LOG").is_some();
        let shots = std::env::var("TERRANE_SPLASH_AT")
            .ok()
            .map(|raw| parse_shots(&raw))
            .unwrap_or_default();
        Self {
            fade_from: None,
            done: false,
            log,
            shots,
            next_shot: 0,
            seen_frame: false,
            last_near: None,
            hold: "",
            shown: 0.0,
            last: None,
        }
    }

    fn note(&self, msg: &str) {
        if self.log {
            eprintln!("splash: {msg}");
        }
    }

    /// The splash for this frame, or None once it has faded out. `first_frame` is whether a frame has been drawn,
    /// and `near` is the number of finest chunks loaded near the player.
    pub fn look(
        &mut self,
        now: Instant,
        started: Instant,
        first_frame: bool,
        near: usize,
    ) -> Option<SplashLook> {
        if self.done {
            return None;
        }
        let elapsed = now.duration_since(started);
        if first_frame && !self.seen_frame {
            self.seen_frame = true;
            self.note(&format!(
                "first frame at {:.0} ms",
                elapsed.as_secs_f32() * 1e3
            ));
        }
        if self.last_near != Some(near) {
            self.last_near = Some(near);
            self.note(&format!(
                "chunks near spawn {near}/{NEAR_TARGET} at {:.2} s",
                elapsed.as_secs_f32()
            ));
        }
        let loaded = (near as f32 / NEAR_TARGET as f32).clamp(0.0, 1.0);
        let reason = if elapsed >= MAX_HOLD {
            "max hold 8 s"
        } else if first_frame && elapsed >= MIN_HOLD && loaded >= READY_SHARE {
            "chunks loaded"
        } else {
            ""
        };
        if !reason.is_empty() && self.fade_from.is_none() {
            self.fade_from = Some(now);
            self.hold = reason;
            self.note(&format!(
                "hold ends ({reason}) at {:.2} s, fade starts",
                elapsed.as_secs_f32()
            ));
        }
        let alpha = match self.fade_from {
            None => 1.0,
            Some(t) => {
                let left = 1.0 - now.duration_since(t).as_secs_f32() / FADE;
                if left <= 0.0 {
                    self.done = true;
                    self.note(&format!("fade done at {:.2} s", elapsed.as_secs_f32()));
                    return None;
                }
                left
            }
        };
        let (target, status) = if !first_frame {
            (0.05, "Starting up")
        } else if loaded >= 1.0 || self.fade_from.is_some() {
            (1.0, "Ready")
        } else {
            (0.1 + 0.9 * loaded, "Loading the spawn plaza")
        };
        // Ease the bar toward its target. It fills at BAR_RATE, and drops at once if the target falls.
        let dt = self
            .last
            .map_or(0.0, |t| now.duration_since(t).as_secs_f32());
        self.last = Some(now);
        self.shown = if target > self.shown {
            (self.shown + BAR_RATE * dt).min(target)
        } else {
            target
        };
        Some(SplashLook {
            alpha,
            progress: self.shown,
            status,
            steps: crate::startup::reached(&STEPS),
        })
    }

    /// The picture to save this frame, as its file name (without `.png`), or None. Pictures come in the order given.
    pub fn shot_due(&mut self, now: Instant, started: Instant) -> Option<String> {
        if self.done {
            return None;
        }
        let (kind, name) = self.shots.get(self.next_shot)?.clone();
        let elapsed = now.duration_since(started).as_secs_f32();
        let due = match kind {
            Shot::At(t) => elapsed >= t,
            Shot::Fade => self
                .fade_from
                .is_some_and(|t| now.duration_since(t).as_secs_f32() >= FADE_SHOT),
        };
        if !due {
            return None;
        }
        self.next_shot += 1;
        self.note(&format!("saving picture {name} at {elapsed:.2} s"));
        Some(name)
    }
}

/// Parse `TERRANE_SPLASH_AT`: a comma-separated list of seconds, or `fade`. Bad items are skipped with a note.
fn parse_shots(raw: &str) -> Vec<(Shot, String)> {
    raw.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .filter_map(|s| {
            if s == "fade" {
                return Some((Shot::Fade, "fade".to_owned()));
            }
            match s.parse::<f32>() {
                Ok(t) if t >= 0.0 => Some((Shot::At(t), format!("t{s}"))),
                _ => {
                    eprintln!(
                        "splash: TERRANE_SPLASH_AT item '{s}' is not seconds or fade; skipped"
                    );
                    None
                }
            }
        })
        .collect()
}
