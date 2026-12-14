//! A hold-to-open radial wheel: a key held past a short wait opens a ring of slots, the pointer's drag picks one by
//! its angle, and letting go chooses it (or nothing, from the centre). This is the logic only; the app draws it.
//!
//! Slot 0 sits at the top and the slots run clockwise as seen on screen. Pointer offsets are in screen points with
//! y down, measured from the wheel's centre.

/// Seconds the key must be held before the wheel opens. A tap does nothing.
pub const HOLD: f32 = 0.15;
/// The dead zone at the centre, as a share of the wheel's radius: inside it nothing is picked.
pub const DEAD: f32 = 0.18;

/// The slot under a pointer offset (`dx`, `dy`, y down) on a wheel of `n` slots and `radius` points, if it is past
/// the dead zone.
pub fn pick(dx: f32, dy: f32, n: usize, radius: f32) -> Option<usize> {
    if n == 0 || (dx * dx + dy * dy).sqrt() < radius * DEAD {
        return None;
    }
    // Angle clockwise from straight up.
    let a = dx.atan2(-dy).rem_euclid(std::f32::consts::TAU);
    let step = std::f32::consts::TAU / n as f32;
    Some(((a + step / 2.0) / step).floor() as usize % n)
}

/// The angle of slot `i`'s centre, radians clockwise from straight up.
pub fn angle(i: usize, n: usize) -> f32 {
    i as f32 * std::f32::consts::TAU / n.max(1) as f32
}

/// What the wheel did this step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// It opened.
    Opened,
    /// The slot under the pointer changed (to a slot, or to none).
    Hover(Option<usize>),
    /// The key was let go with this slot under the pointer, or none.
    Chosen(Option<usize>),
}

/// The wheel's state: how long the key has been held, whether it is open, and the pointer.
#[derive(Clone, Debug, Default)]
pub struct Wheel {
    held: f32,
    pub open: bool,
    /// The pointer's offset from the centre, in points, kept inside the wheel.
    pub pointer: [f32; 2],
    pub hover: Option<usize>,
}

impl Wheel {
    /// Moves the pointer by a drag of (`dx`, `dy`) points while open, kept within `radius`.
    pub fn drag(&mut self, dx: f32, dy: f32, radius: f32) {
        if !self.open {
            return;
        }
        let (mut x, mut y) = (self.pointer[0] + dx, self.pointer[1] + dy);
        let len = (x * x + y * y).sqrt();
        if len > radius {
            x *= radius / len;
            y *= radius / len;
        }
        self.pointer = [x, y];
    }

    /// Steps the wheel by `dt` with the key `down` or not, for `n` slots of `radius` points.
    pub fn step(&mut self, dt: f32, down: bool, n: usize, radius: f32) -> Option<Event> {
        if down {
            self.held += dt;
            if !self.open && self.held >= HOLD {
                self.open = true;
                self.pointer = [0.0, 0.0];
                self.hover = None;
                return Some(Event::Opened);
            }
            if self.open {
                let h = pick(self.pointer[0], self.pointer[1], n, radius);
                if h != self.hover {
                    self.hover = h;
                    return Some(Event::Hover(h));
                }
            }
            None
        } else {
            self.held = 0.0;
            if self.open {
                self.open = false;
                return Some(Event::Chosen(self.hover.take()));
            }
            None
        }
    }

    /// Shut it without a choice (a menu opened, the player was hurt).
    pub fn cancel(&mut self) {
        self.open = false;
        self.hover = None;
        self.held = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slots_run_clockwise_from_the_top() {
        assert_eq!(pick(0.0, -100.0, 8, 100.0), Some(0));
        assert_eq!(pick(100.0, 0.0, 8, 100.0), Some(2));
        assert_eq!(pick(0.0, 100.0, 8, 100.0), Some(4));
        assert_eq!(pick(-100.0, 0.0, 8, 100.0), Some(6));
        assert_eq!(pick(70.0, -70.0, 8, 100.0), Some(1));
        assert_eq!(
            pick(5.0, 5.0, 8, 100.0),
            None,
            "the dead zone picks nothing"
        );
    }

    #[test]
    fn a_tap_does_nothing_and_a_hold_opens() {
        let mut w = Wheel::default();
        assert_eq!(w.step(0.05, true, 8, 100.0), None);
        assert_eq!(w.step(0.05, false, 8, 100.0), None);
        assert!(!w.open);
        assert_eq!(w.step(0.1, true, 8, 100.0), None);
        assert_eq!(w.step(0.1, true, 8, 100.0), Some(Event::Opened));
        w.drag(0.0, 300.0, 100.0);
        assert_eq!(w.pointer, [0.0, 100.0], "the pointer stays in the wheel");
        assert_eq!(w.step(0.01, true, 8, 100.0), Some(Event::Hover(Some(4))));
        assert_eq!(w.step(0.01, false, 8, 100.0), Some(Event::Chosen(Some(4))));
        assert!(!w.open);
    }

    #[test]
    fn letting_go_in_the_centre_chooses_nothing() {
        let mut w = Wheel::default();
        w.step(0.2, true, 8, 100.0);
        assert_eq!(w.step(0.01, false, 8, 100.0), Some(Event::Chosen(None)));
    }
}
