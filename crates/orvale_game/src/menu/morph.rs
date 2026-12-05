//! Page changes between the pause-family panels (Pause, Seed, Time, Season). Each page is a layer with an opacity
//! that a spring drives toward 1 (shown) or 0 (leaving). A change never restarts a layer: a page that is already
//! fading is retargeted from its current value and velocity, so a fast reversal carries on from where it is.
use super::Page;

/// The spring: stiffness and damping per second. Slightly under critical damping, so the panel settles with a
/// small, soft overshoot.
const STIFFNESS: f32 = 170.0;
const DAMPING: f32 = 22.0;
/// The longest step the spring takes at once, so a long frame cannot make it unstable.
const MAX_STEP: f32 = 1.0 / 30.0;
/// A layer is gone once it is leaving and this faint.
const GONE: f32 = 0.002;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layer {
    pub page: Page,
    /// Where the spring is: 0 hidden, 1 shown. It may briefly pass either end.
    pub value: f32,
    velocity: f32,
    /// 1 while the page is the current one, 0 while it is leaving.
    pub target: f32,
}

impl Layer {
    /// The opacity to draw with, held between 0 and 1.
    pub fn opacity(&self) -> f32 {
        self.value.clamp(0.0, 1.0)
    }

    /// The scale to draw at: a page grows in from 96% and shrinks away to 96%, with a little spring past 100%.
    pub fn scale(&self) -> f32 {
        0.96 + 0.04 * self.value
    }

    /// Whether this page takes input: only the current page does.
    pub fn active(&self) -> bool {
        self.target >= 1.0
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Morph {
    /// Bottom to top: the newest page is last, so it draws over the others.
    layers: Vec<Layer>,
}

impl Morph {
    /// Change the current page. A page already on screen is brought back from where it is; a new one starts from
    /// nothing. Every other page starts leaving from where it is.
    pub fn go(&mut self, page: Page) {
        if self.current() == Some(page) {
            return;
        }
        for l in &mut self.layers {
            if l.page != page {
                l.target = 0.0;
            }
        }
        match self.layers.iter().position(|l| l.page == page) {
            Some(i) => {
                let mut l = self.layers.remove(i);
                l.target = 1.0;
                self.layers.push(l);
            }
            None => self.layers.push(Layer {
                page,
                value: 0.0,
                velocity: 0.0,
                target: 1.0,
            }),
        }
    }

    /// Every page starts leaving, for a screen that does not morph (the title, the hub). Pages that are already
    /// leaving keep going; the next `go` to a family page starts it again from where it is.
    pub fn leave_all(&mut self) {
        for l in &mut self.layers {
            l.target = 0.0;
        }
    }

    /// The page that is current, or None when nothing is.
    pub fn current(&self) -> Option<Page> {
        self.layers.iter().find(|l| l.target >= 1.0).map(|l| l.page)
    }

    /// Advance the springs by `dt` seconds, and drop the layers that have left.
    pub fn step(&mut self, dt: f32) {
        let mut left = dt.max(0.0);
        while left > 0.0 {
            let h = left.min(MAX_STEP);
            for l in &mut self.layers {
                let force = (l.target - l.value) * STIFFNESS - DAMPING * l.velocity;
                l.velocity += force * h;
                l.value += l.velocity * h;
            }
            left -= h;
        }
        self.layers
            .retain(|l| !(l.target <= 0.0 && l.opacity() <= GONE));
    }

    /// The layers to draw this frame, bottom to top.
    pub fn layers(&self) -> &[Layer] {
        &self.layers
    }

    /// True when only the current page is on screen, at rest.
    pub fn settled(&self) -> bool {
        self.layers.len() == 1
            && self.layers[0].target >= 1.0
            && (self.layers[0].value - 1.0).abs() < 1e-3
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use orvale_core::hub::Tile;

    const PAGES: [Page; 4] = [
        Page::Pause,
        Page::Seed,
        Page::Hub,
        Page::HubPage(Tile::Skills),
    ];

    fn settle(m: &mut Morph) {
        for _ in 0..600 {
            m.step(1.0 / 60.0);
        }
    }

    /// A morph that has shown `page` and come to rest.
    fn resting(page: Page) -> Morph {
        let mut m = Morph::default();
        m.go(page);
        settle(&mut m);
        m
    }

    #[test]
    fn a_new_page_fades_in_and_settles_alone() {
        let mut m = resting(Page::Pause);
        assert!(m.settled());
        m.go(Page::Seed);
        settle(&mut m);
        assert!(m.settled());
        assert_eq!(m.current(), Some(Page::Seed));
        assert_eq!(m.layers().len(), 1);
    }

    #[test]
    fn a_reversal_carries_on_from_the_current_value() {
        let mut m = resting(Page::Pause);
        m.go(Page::Seed);
        m.step(0.1);
        let seed_before = m
            .layers()
            .iter()
            .find(|l| l.page == Page::Seed)
            .unwrap()
            .value;
        assert!(seed_before > 0.0 && seed_before < 1.0);
        // Going back to Pause mid-fade must not restart Seed or snap Pause to 0.
        m.go(Page::Pause);
        let pause = m.layers().iter().find(|l| l.page == Page::Pause).unwrap();
        assert!(
            pause.value > 0.0,
            "Pause restarted from 0 instead of continuing"
        );
        assert_eq!(pause.target, 1.0);
        let seed = m.layers().iter().find(|l| l.page == Page::Seed).unwrap();
        assert_eq!(seed.target, 0.0);
        assert!((seed.value - seed_before).abs() < 1e-6);
    }

    #[test]
    fn rapid_random_changes_stay_valid() {
        // A small fixed generator, so the test is the same on every run.
        let mut seed = 0x2545_F491_4F6C_DD1Du64;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        let mut m = Morph::default();
        let mut last = Page::Pause;
        m.go(last);
        for _ in 0..5000 {
            let r = next();
            if r % 3 == 0 {
                last = PAGES[(r / 3) as usize % PAGES.len()];
                m.go(last);
            }
            let dt = (next() % 100) as f32 / 1000.0; // 0 to 0.1 s
            m.step(dt);
            assert!(
                m.layers().len() <= PAGES.len(),
                "layers piled up: {:?}",
                m.layers()
            );
            assert_eq!(m.layers().iter().filter(|l| l.target >= 1.0).count(), 1);
            assert_eq!(m.current(), Some(last));
            for l in m.layers() {
                assert!(l.value.is_finite() && l.velocity.is_finite());
                assert!(l.value > -0.5 && l.value < 1.5, "spring ran away: {l:?}");
            }
        }
        settle(&mut m);
        assert!(m.settled());
    }

    #[test]
    fn a_long_frame_is_split_so_the_spring_stays_stable() {
        let mut m = Morph::default();
        m.go(Page::Pause);
        m.step(5.0);
        assert!(m.settled());
    }

    #[test]
    fn leaving_every_page_empties_the_morph() {
        let mut m = resting(Page::Options);
        m.leave_all();
        settle(&mut m);
        assert!(m.layers().is_empty());
        assert_eq!(m.current(), None);
    }
}
