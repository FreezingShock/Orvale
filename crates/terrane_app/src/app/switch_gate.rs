//! Coalesces seed-switch requests while a plan is being built off the main thread. Pure logic, so it is tested without
//! a window. At most one plan build runs at a time; requests that arrive meanwhile keep only the newest seed.

/// What the app does when a plan build finishes.
#[derive(Debug, PartialEq, Eq)]
pub enum Done {
    /// Swap to this seed now.
    Swap(u64),
    /// A newer request is waiting: throw this plan away and build this seed next.
    Rebuild(u64),
    /// Nobody wants this plan any more.
    Drop,
}

#[derive(Default)]
pub struct SwitchGate {
    building: bool,
    queued: Option<u64>,
    discard: bool,
}

impl SwitchGate {
    /// A switch to `seed` was asked for. `true`: start a build for it now. `false`: one is running, and `seed` is
    /// kept as the next target (replacing any earlier waiting one).
    pub fn request(&mut self, seed: u64) -> bool {
        if self.building {
            self.queued = Some(seed);
            false
        } else {
            self.building = true;
            self.discard = false;
            true
        }
    }

    /// Forgets waiting requests and makes the running build's result unwanted (a synchronous switch took over).
    pub fn cancel(&mut self) {
        self.queued = None;
        self.discard = self.building;
    }

    /// The build for `seed` finished.
    pub fn done(&mut self, seed: u64) -> Done {
        let queued = self.queued.take();
        let discard = std::mem::take(&mut self.discard);
        match queued {
            Some(q) if q != seed => {
                self.building = true;
                Done::Rebuild(q)
            }
            Some(_) => {
                self.building = false;
                Done::Swap(seed)
            }
            None => {
                self.building = false;
                if discard {
                    Done::Drop
                } else {
                    Done::Swap(seed)
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spam_builds_one_at_a_time_and_swaps_to_the_newest() {
        let mut g = SwitchGate::default();
        assert!(g.request(1));
        for s in 2..=20 {
            assert!(!g.request(s));
        }
        assert_eq!(g.done(1), Done::Rebuild(20));
        assert_eq!(g.done(20), Done::Swap(20));
        assert!(g.request(21), "idle again after the swap");
    }

    #[test]
    fn a_single_request_swaps() {
        let mut g = SwitchGate::default();
        assert!(g.request(5));
        assert_eq!(g.done(5), Done::Swap(5));
    }

    #[test]
    fn requesting_the_building_seed_again_still_swaps_once() {
        let mut g = SwitchGate::default();
        assert!(g.request(5));
        assert!(!g.request(5));
        assert_eq!(g.done(5), Done::Swap(5));
        assert!(g.request(6));
    }

    #[test]
    fn cancel_drops_the_running_build() {
        let mut g = SwitchGate::default();
        assert!(g.request(5));
        assert!(!g.request(6));
        g.cancel();
        assert_eq!(g.done(5), Done::Drop);
        assert!(g.request(7));
    }

    #[test]
    fn cancel_when_idle_changes_nothing() {
        let mut g = SwitchGate::default();
        g.cancel();
        assert!(g.request(1));
        assert_eq!(g.done(1), Done::Swap(1));
    }
}
