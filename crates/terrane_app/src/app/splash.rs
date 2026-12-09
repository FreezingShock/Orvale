//! The launch splash's timing. It holds until the first frame has drawn, the chunks near the player have loaded
//! their share (`READY_SHARE`), and at least 1.8 s have passed. It never holds past 8 s, then it fades out over
//! 0.6 s. Captures and scripted runs never show it (see `menu_frame`).
use crate::game::SplashLook;
use std::time::{Duration, Instant};

/// The shortest time the splash holds, so a fast start still shows the card.
const MIN_HOLD: Duration = Duration::from_millis(1800);
/// The longest time it holds, so a slow start still reaches the title.
const MAX_HOLD: Duration = Duration::from_secs(8);
/// The fade out, in seconds.
const FADE: f32 = 0.6;
/// How far from the player a chunk counts as "near", in blocks (squared distance is compared, see `loaded_near`).
pub const NEAR_BLOCKS: f32 = 48.0;
/// The number of finest chunks within `NEAR_BLOCKS` of the spawn once it has settled. Measured on Xvfb: the count
/// stops at 14 from about 3 s on, and the chunks come from the seed, so the count does not depend on the GPU.
pub const NEAR_TARGET: usize = 14;
/// The share of `NEAR_TARGET` that lets the splash go, once the minimum hold has passed.
const READY_SHARE: f32 = 0.9;

/// The splash's clock. `None` from `look` means it is gone for good.
#[derive(Default)]
pub struct Splash {
    fade_from: Option<Instant>,
    done: bool,
}

impl Splash {
    /// The splash for this frame, or None once it has faded out. `first_frame` is whether a frame has been drawn,
    /// and `loaded` is the share of `NEAR_TARGET` loaded near the player (0 to 1).
    pub fn look(
        &mut self,
        now: Instant,
        started: Instant,
        first_frame: bool,
        loaded: f32,
    ) -> Option<SplashLook> {
        if self.done {
            return None;
        }
        let elapsed = now.duration_since(started);
        let ready =
            elapsed >= MAX_HOLD || (first_frame && elapsed >= MIN_HOLD && loaded >= READY_SHARE);
        if ready && self.fade_from.is_none() {
            self.fade_from = Some(now);
        }
        let alpha = match self.fade_from {
            None => 1.0,
            Some(t) => {
                let left = 1.0 - now.duration_since(t).as_secs_f32() / FADE;
                if left <= 0.0 {
                    self.done = true;
                    return None;
                }
                left
            }
        };
        let loaded = loaded.clamp(0.0, 1.0);
        let (progress, status) = if !first_frame {
            (0.05, "Starting up")
        } else if loaded >= 1.0 {
            (1.0, "Ready")
        } else {
            (0.1 + 0.9 * loaded, "Loading the spawn plaza")
        };
        Some(SplashLook {
            alpha,
            progress,
            status,
        })
    }
}
