//! The cactus (13 Dec 2026): a ribbed green block that grows in desert sand and pricks whoever stands against it.
//!
//! Where it grows is the engine's rule (`terrane_core::cactus`); this file is what the block does. Decisions:
//! - Touching means the body's box, grown by `REACH` on each side, overlaps a cactus block. The block is solid, so a
//!   body can only ever stand against it; the margin makes brushing past it count and walking into it certain.
//! - A prick costs `DAMAGE` health before Defense every `INTERVAL` seconds while touching (a 100-health body lasts
//!   half a minute against one cactus). It goes through Ward like every other damage source and does nothing in
//!   creative mode, and it is not a fall, so Fall Guard does not soften it.
//! - Breaking it by hand is quick (a plant) and drops itself, one item. It never pricks a body that only looks at it
//!   or hits it from reach: only standing against it hurts.
use terrane_core::block::BlockId;

/// Health lost per prick, before Defense.
pub const DAMAGE: f32 = 3.0;
/// Seconds between pricks while the body stays against the cactus. The first prick lands the moment it touches.
pub const INTERVAL: f32 = 0.6;
/// How far outside the body's box a cactus still pricks, in blocks.
pub const REACH: f32 = 0.08;

/// The id of the cactus block.
pub fn id() -> BlockId {
    crate::blocks::REGISTRY
        .id_of("cactus")
        .expect("cactus block")
}

/// Gives the world its cactus block (`terrane_core::cactus::set_block_id`). Called with `ground::mark_prop_blocks`.
pub fn register() {
    terrane_core::cactus::set_block_id(id());
}

/// Whether a body standing with its feet at `feet` touches a cactus. `block(x, y, z)` reads the world. The body is
/// `terrane_core::player::HALF_WIDTH` either side of its feet and `HEIGHT` tall, so a column of cells is checked at
/// every block height it spans.
pub fn touching(feet: [f32; 3], block: &mut dyn FnMut(i32, i32, i32) -> BlockId) -> bool {
    use terrane_core::player::{HALF_WIDTH, HEIGHT};
    let cactus = id();
    let r = HALF_WIDTH + REACH;
    let (x0, x1) = ((feet[0] - r).floor() as i32, (feet[0] + r).floor() as i32);
    let (z0, z1) = ((feet[2] - r).floor() as i32, (feet[2] + r).floor() as i32);
    let (y0, y1) = (
        (feet[1] + 0.05).floor() as i32,
        (feet[1] + HEIGHT - 0.05).floor() as i32,
    );
    for y in y0..=y1 {
        for z in z0..=z1 {
            for x in x0..=x1 {
                if block(x, y, z) == cactus {
                    return true;
                }
            }
        }
    }
    false
}

/// The prick timer of a body against a cactus. `step` returns true on the frames a prick lands.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Prick {
    /// Seconds until the next prick while touching. 0 while clear of every cactus, so the first prick is at once.
    wait: f32,
}

impl Prick {
    /// Advance by `dt` seconds. `touching`: the body is against a cactus this frame.
    pub fn step(&mut self, touching: bool, dt: f32) -> bool {
        if !touching {
            self.wait = 0.0;
            return false;
        }
        self.wait -= dt;
        if self.wait <= 0.0 {
            self.wait = INTERVAL;
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cactus_is_a_quick_plant_that_drops_itself() {
        let d = crate::blocks::def(id()).unwrap();
        assert_eq!(d.material, terrane_core::registry::Material::Plant);
        assert!(d.solid && d.hardness.unwrap() < 1.0);
    }

    #[test]
    fn standing_against_one_pricks_and_standing_clear_does_not() {
        let c = id();
        // A cactus at cell (5, 10, 5); feet at (5.5, 10, 4.3): the body's edge (4.3 + 0.3 = 4.6) is 0.4 short of it.
        let mut at = |x: i32, y: i32, z: i32| if (x, y, z) == (5, 10, 5) { c } else { 0 };
        assert!(!touching([5.5, 10.0, 4.3], &mut at));
        // Pressed against its south face: the body's edge is at the block's edge.
        assert!(touching([5.5, 10.0, 4.69], &mut at));
        // A body standing above or below it, at another height, is clear.
        assert!(!touching([5.5, 12.0, 4.69], &mut at));
        assert!(!touching([5.5, 8.0, 4.69], &mut at));
    }

    #[test]
    fn a_prick_lands_at_once_then_every_interval() {
        let mut p = Prick::default();
        assert!(p.step(true, 0.016));
        let mut pricks = 0;
        for _ in 0..100 {
            if p.step(true, 0.016) {
                pricks += 1;
            }
        }
        // 1.6 s against it: pricks at 0.6 and 1.2 s.
        assert_eq!(pricks, 2);
        assert!(!p.step(false, 0.016));
        assert!(p.step(true, 0.016), "stepping away resets the timer");
    }
}
