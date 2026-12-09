//! The launch splash's timing. It holds until the first frame has drawn and the spawn has settled (at least 1.8 s),
//! or 8 s at most, then fades out over 0.6 s. Captures and scripted runs never show it (see `menu_frame`).
use crate::game::SplashLook;
use std::time::{Duration, Instant};

/// The shortest time the splash holds, so a fast start still shows the card.
const MIN_HOLD: Duration = Duration::from_millis(1800);
/// The longest time it holds, so a slow start still reaches the title.
const MAX_HOLD: Duration = Duration::from_secs(8);
/// The fade out, in seconds.
const FADE: f32 = 0.6;

/// The splash's clock. `None` from `look` means it is gone for good.
#[derive(Default)]
pub struct Splash {
    fade_from: Option<Instant>,
    done: bool,
}

impl Splash {
    /// The splash for this frame, or None once it has faded out. `first_frame` is whether a frame has been drawn,
    /// and `settled` whether the window has settled (see `frame.rs`).
    pub fn look(
        &mut self,
        now: Instant,
        started: Instant,
        first_frame: bool,
        settled: bool,
    ) -> Option<SplashLook> {
        if self.done {
            return None;
        }
        let elapsed = now.duration_since(started);
        // The longest hold does not wait for a frame: a stalled start still fades out to whatever is behind it.
        let ready = elapsed >= MAX_HOLD || (first_frame && settled && elapsed >= MIN_HOLD);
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
        let (progress, status) = if settled {
            (1.0, "Ready")
        } else if first_frame {
            (0.6, "Loading the spawn plaza")
        } else {
            (0.2, "Starting up")
        };
        Some(SplashLook {
            alpha,
            progress,
            status,
        })
    }
}
