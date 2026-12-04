//! How blocks are broken: how long each one takes by hand, which blocks cannot be broken at all, and how the
//! game mode and break power change the time. The engine only knows block ids; the rules live here, in the game.
//!
//! Break power is a plain number for now. Bare hands are 0, so a block takes its full hardness. Tools will add
//! power later and shorten the time with `1 + power`. Tiers, which decide whether a tool can break a block at
//! all, are not in yet.
use crate::mode::GameMode;
use terrane_core::block::Block;

/// The blocks that cannot be broken at all: the landmark stonework that keeps the village as it was.
const UNBREAKABLE: [Block; 1] = [Block::Marble];

/// Seconds to break a block by hand, before break power. None for a block that cannot be broken.
pub fn hardness(id: u8) -> Option<f32> {
    let is = |b: Block| id == b as u8;
    if UNBREAKABLE.iter().any(|&b| is(b)) {
        return None;
    }
    let secs = if is(Block::Air) || is(Block::Water) {
        return None;
    } else if is(Block::Glass) {
        0.3
    } else if is(Block::Stone) || is(Block::DarkStone) || is(Block::Cobble) || is(Block::Tile) {
        2.0
    } else if is(Block::Plank) || is(Block::Trunk) || is(Block::Birch) || is(Block::Thatch) {
        1.2
    } else {
        // Ground, sand, snow, leaves, clay, gravel and the plants: soft enough to break quickly by hand.
        0.6
    };
    Some(secs)
}

/// Whether the game lets this block be broken at all.
pub fn breakable(id: u8) -> bool {
    hardness(id).is_some()
}

/// Seconds the player must hold to break this block in this mode with this break power. `Some(0.0)` breaks at
/// once, `None` means no break at all: Adventure, or a block that cannot be broken.
pub fn break_seconds(id: u8, mode: GameMode, power: f32) -> Option<f32> {
    if !mode.can_break() {
        return None;
    }
    if mode.instant_break() {
        return Some(0.0);
    }
    hardness(id).map(|h| h / (1.0 + power.max(0.0)))
}

/// Which of the ten crack stages (0 to 9) a break in progress shows: `progress` of `total` seconds held.
pub fn crack_stage(progress: f32, total: f32) -> u8 {
    if total <= 0.0 {
        return 9;
    }
    ((progress / total * 10.0).floor().clamp(0.0, 9.0)) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(b: Block) -> u8 {
        b as u8
    }

    #[test]
    fn soft_blocks_break_faster_than_stone() {
        assert!(hardness(id(Block::Grass)).unwrap() < hardness(id(Block::Stone)).unwrap());
        assert!(hardness(id(Block::Dirt)).unwrap() < hardness(id(Block::Plank)).unwrap());
    }

    #[test]
    fn marble_and_air_cannot_be_broken() {
        assert!(!breakable(id(Block::Marble)));
        assert!(!breakable(id(Block::Air)));
        assert!(!breakable(id(Block::Water)));
        assert!(breakable(id(Block::Stone)));
    }

    #[test]
    fn creative_breaks_at_once_and_adventure_not_at_all() {
        assert_eq!(
            break_seconds(id(Block::Stone), GameMode::Creative, 0.0),
            Some(0.0)
        );
        assert_eq!(
            break_seconds(id(Block::Stone), GameMode::Adventure, 0.0),
            None
        );
        assert_eq!(
            break_seconds(id(Block::Marble), GameMode::Creative, 0.0),
            Some(0.0)
        );
    }

    #[test]
    fn survival_takes_the_hardness_and_power_shortens_it() {
        let bare = break_seconds(id(Block::Stone), GameMode::Survival, 0.0).unwrap();
        assert_eq!(bare, 2.0);
        let powered = break_seconds(id(Block::Stone), GameMode::Survival, 1.0).unwrap();
        assert!((powered - 1.0).abs() < 1e-6);
        assert_eq!(
            break_seconds(id(Block::Marble), GameMode::Survival, 9.0),
            None
        );
    }

    #[test]
    fn crack_stage_runs_zero_to_nine_and_stops() {
        assert_eq!(crack_stage(0.0, 2.0), 0);
        assert_eq!(crack_stage(1.0, 2.0), 5);
        assert_eq!(crack_stage(1.99, 2.0), 9);
        assert_eq!(crack_stage(5.0, 2.0), 9);
        assert_eq!(crack_stage(0.0, 0.0), 9);
    }
}
