//! How blocks are broken: how long each one takes by hand, which blocks cannot be broken at all, and how the
//! game mode and break power change the time. The engine only knows block ids; the rules live here, in the game.
//!
//! Each block's hardness and break power come from its entry in `blocks::DEFS`. Break power is a plain number:
//! bare hands are 0, so a block takes its full hardness. A block that needs more power than the player has is not
//! broken at all (ores need a tier). Tools will add power later and shorten the time with `1 + power`.
use crate::blocks;
use crate::mode::GameMode;

/// Seconds to break a block by hand, before break power. None for a block that cannot be broken.
pub fn hardness(id: u8) -> Option<f32> {
    blocks::def(id).and_then(|d| d.hardness)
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
    let def = blocks::def(id)?;
    if power < f32::from(def.power) {
        return None;
    }
    if def.instabreak {
        return Some(0.0);
    }
    def.hardness.map(|h| h / (1.0 + power.max(0.0)))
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
    use terrane_core::block::Block;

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
    fn ores_need_their_tier_before_they_break() {
        let coal = crate::blocks::REGISTRY.id_of("coal_ore").unwrap();
        let gold = crate::blocks::REGISTRY.id_of("gold_ore").unwrap();
        assert_eq!(break_seconds(coal, GameMode::Survival, 0.0), None);
        assert!(break_seconds(coal, GameMode::Survival, 1.0).is_some());
        assert_eq!(break_seconds(gold, GameMode::Survival, 2.0), None);
        assert!(break_seconds(gold, GameMode::Survival, 3.0).is_some());
        // Creative still breaks an ore at once, as it breaks any block.
        assert_eq!(break_seconds(gold, GameMode::Creative, 0.0), Some(0.0));
    }

    #[test]
    fn instant_plants_break_at_once_in_survival_and_stone_is_still_timed() {
        let rose = crate::blocks::REGISTRY.id_of("rose").unwrap();
        assert_eq!(break_seconds(rose, GameMode::Survival, 0.0), Some(0.0));
        assert!(breakable(rose));
        assert_eq!(
            break_seconds(id(Block::Stone), GameMode::Survival, 0.0),
            Some(2.0)
        );
        assert_eq!(break_seconds(rose, GameMode::Adventure, 0.0), None);
    }

    #[test]
    fn new_stone_is_hand_breakable() {
        let brick = crate::blocks::REGISTRY.id_of("brick").unwrap();
        assert_eq!(hardness(brick), Some(2.0));
        assert!(break_seconds(brick, GameMode::Survival, 0.0).is_some());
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
