//! Frame pacing: which present mode to use, and a steady time step for movement.
//!
//! Vsync (the Fifo present mode) already locks each frame to the monitor's refresh, so nothing tears
//! and the frame rate matches the monitor. What still makes motion judder is the step the camera moves
//! by: it is measured from the clock, and that measurement wobbles by a fraction of a millisecond from
//! frame to frame. `Pacer` irons that out, so every frame on screen moves the camera the same distance.
//!
//! Nothing here touches the GPU, so the logic is unit-tested on any machine.

use wgpu::PresentMode;
use winit::window::Window;

/// Used when the monitor does not report a refresh rate.
pub const FALLBACK_HZ: f32 = 60.0;
/// The longest step ever taken. A stall (dragging the window, a long shader compile) must not fling the camera.
pub const MAX_STEP: f32 = 0.1;
/// Shortest step, so a zero-length frame cannot make the average zero.
const MIN_STEP: f32 = 0.0005;
/// How far a frame time may differ from the average and still count as on time.
const TOLERANCE: f32 = 0.15;
/// How fast the average follows on-time frames. 0.1 is roughly the last ten frames.
const ALPHA: f32 = 0.1;
/// Frames in a row that must disagree with the average before it accepts a new rate.
const RESYNC_AFTER: u32 = 6;

/// The present mode for a vsync setting.
///
/// On: Fifo, which the spec requires on every platform. The frame waits for the monitor's refresh.
/// Off: Immediate, which is uncapped and may tear. If the platform lacks it, Mailbox still avoids tearing,
/// though it stays tied to the refresh. Fifo is the last resort.
pub fn present_mode(vsync: bool, available: &[PresentMode]) -> PresentMode {
    if vsync {
        return PresentMode::Fifo;
    }
    if available.contains(&PresentMode::Immediate) {
        PresentMode::Immediate
    } else if available.contains(&PresentMode::Mailbox) {
        PresentMode::Mailbox
    } else {
        PresentMode::Fifo
    }
}

/// The refresh rate of the monitor the window is on, in hertz.
pub fn monitor_hz(window: &Window) -> f32 {
    window
        .current_monitor()
        .and_then(|m| m.refresh_rate_millihertz())
        .map(|mhz| mhz as f32 / 1000.0)
        .unwrap_or(FALLBACK_HZ)
}

fn period(hz: f32) -> f32 {
    1.0 / hz.max(1.0)
}

/// Turns the measured time between frames into the step the camera moves by.
pub struct Pacer {
    /// Smoothed seconds per frame. With vsync this settles on the monitor's refresh interval.
    avg: f32,
    /// Frames in a row that were not near `avg`.
    off_beat: u32,
    started: bool,
}

impl Pacer {
    /// Starts from the monitor's refresh rate. The first few frames correct any error in it.
    pub fn new(hz: f32) -> Pacer {
        Pacer {
            avg: period(hz),
            off_beat: 0,
            started: false,
        }
    }

    /// Moves to a new refresh rate, for example after the window goes to another monitor.
    pub fn set_hz(&mut self, hz: f32) {
        self.avg = period(hz);
        self.off_beat = 0;
    }

    /// Takes the real time since the last frame, in seconds. Returns the step to move by, in seconds.
    pub fn step(&mut self, measured: f32) -> f32 {
        let raw = measured.clamp(MIN_STEP, MAX_STEP);
        if !self.started {
            // The first frame's time includes start-up, so it is not a real frame time.
            self.started = true;
            return self.avg;
        }
        if (raw - self.avg).abs() <= self.avg * TOLERANCE {
            // On time: keep moving at the steady pace, not at this frame's wobble.
            self.off_beat = 0;
            self.avg += (raw - self.avg) * ALPHA;
            self.avg
        } else {
            // A hitch or a real change of rate. Show it as measured, so no time is lost.
            // Only accept a new rate once it keeps happening, so one hitch does not shift the pace.
            self.off_beat += 1;
            if self.off_beat >= RESYNC_AFTER {
                self.avg = raw;
                self.off_beat = 0;
            }
            raw
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HZ: f32 = 165.0;

    #[test]
    fn vsync_is_fifo_and_off_prefers_immediate() {
        let all = [
            PresentMode::Immediate,
            PresentMode::Mailbox,
            PresentMode::Fifo,
        ];
        assert_eq!(present_mode(true, &all), PresentMode::Fifo);
        assert_eq!(present_mode(false, &all), PresentMode::Immediate);
        assert_eq!(
            present_mode(false, &[PresentMode::Mailbox, PresentMode::Fifo]),
            PresentMode::Mailbox
        );
        assert_eq!(present_mode(false, &[PresentMode::Fifo]), PresentMode::Fifo);
        assert_eq!(present_mode(true, &[PresentMode::Fifo]), PresentMode::Fifo);
    }

    #[test]
    fn steady_frames_with_jitter_move_by_one_period() {
        let mut p = Pacer::new(HZ);
        let period = 1.0 / HZ;
        p.step(period);
        // Clock wobble of about half a millisecond either way, as seen with vsync.
        let jitter = [0.0003, -0.0004, 0.0002, -0.0002, 0.0005, -0.0005];
        for i in 0..600 {
            let s = p.step(period + jitter[i % jitter.len()]);
            assert!((s - period).abs() < 0.0001, "frame {i}: step {s}");
        }
    }

    #[test]
    fn first_frame_ignores_start_up_time() {
        let mut p = Pacer::new(HZ);
        assert!((p.step(0.5) - 1.0 / HZ).abs() < 1e-6);
    }

    #[test]
    fn a_stall_is_shown_but_does_not_shift_the_pace() {
        let mut p = Pacer::new(HZ);
        let period = 1.0 / HZ;
        for _ in 0..100 {
            p.step(period);
        }
        assert_eq!(p.step(5.0), MAX_STEP);
        let s = p.step(period);
        assert!((s - period).abs() < 0.0001, "after a stall: {s}");
    }

    #[test]
    fn a_real_change_of_rate_is_followed() {
        let mut p = Pacer::new(HZ);
        for _ in 0..100 {
            p.step(1.0 / HZ);
        }
        // Frames slow to 120 Hz, for example when vsync drops to a lower rate.
        let slow = 1.0 / 120.0;
        let mut last = 0.0;
        for _ in 0..60 {
            last = p.step(slow);
        }
        assert!((last - slow).abs() < 0.0002, "settled at {last}");
    }

    #[test]
    fn set_hz_resets_the_pace() {
        let mut p = Pacer::new(60.0);
        p.set_hz(HZ);
        p.step(1.0 / HZ); // consume the first-frame case
        let s = p.step(1.0 / HZ);
        assert!((s - 1.0 / HZ).abs() < 0.0001, "{s}");
    }
}
