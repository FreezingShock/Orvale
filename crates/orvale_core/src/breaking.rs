//! How blocks are broken: how long each one takes, which blocks cannot be broken at all, and how the game mode and
//! the held tool change the time. The engine only knows block ids; the rules live here, in the game.
//!
//! Each block's hardness, tool class and tier come from its entry in `blocks::DEFS`. What the player breaks with is
//! a `Held`: a break tool's class and tier, or bare hands. A tool of the block's own class breaks it
//! `SPEED_PER_TIER` times faster for each tier of the tool (wood 2x, stone 4x, iron 6x). Any other tool, or no tool,
//! breaks at the block's hardness in seconds. A block with a tier needs a tool of its class at that tier or better:
//! coal needs wood, iron ore needs stone, gold ore needs iron. A block with no tier is breakable by hand.
use terrane_core::block::BlockId;
use terrane_core::registry::Tool;

use crate::blocks;
use crate::gameplay::inventory::Stack;
use crate::gameplay::item::Layer;
use crate::mode::GameMode;

/// How many times faster a tool of a block's own class breaks it, for each tier of the tool.
pub const SPEED_PER_TIER: f32 = 2.0;

/// What the player breaks with: a break tool's class and tier, or bare hands (`Held::HAND`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Held {
    pub class: Tool,
    /// 0 for bare hands, 1 wood, 2 stone, 3 iron.
    pub tier: u8,
}

impl Held {
    /// Bare hands: no class, tier 0.
    pub const HAND: Held = Held {
        class: Tool::Hand,
        tier: 0,
    };

    /// How many times faster this breaks a block whose class is `class`. Only a tool of that class, with a tier,
    /// is faster. Everything else breaks at the block's hardness.
    pub fn speed_on(self, class: Tool) -> f32 {
        if self.tier > 0 && self.class == class {
            SPEED_PER_TIER * f32::from(self.tier)
        } else {
            1.0
        }
    }
}

/// What a held bag stack breaks with. Only a break tool (a pickaxe, axe or shovel) counts. An empty hand, a
/// material, or any other gear is bare hands.
/// The Sweep of a chop: the player's total (1 at the start, plus talismans and the like) and, with an axe in the
/// hand, that axe's tier line. A held break tool is not worn, so its line is added here and never counted twice.
pub fn sweep(totals: &crate::stats::Totals, held: Held) -> f32 {
    let axe = if held.class == Tool::Axe && held.tier > 0 {
        crate::stats::sweep_of_tier(held.tier)
    } else {
        0.0
    };
    totals.get(crate::stats::Stat::ChopPower) + axe
}

pub fn held(stack: Option<&Stack>) -> Held {
    let Some(Stack::Gear(gear)) = stack else {
        return Held::HAND;
    };
    match gear.def() {
        Some(def) => match def.layer {
            Layer::Break(class) => Held {
                class,
                tier: def.tier,
            },
            _ => Held::HAND,
        },
        None => Held::HAND,
    }
}

/// Seconds to break a block by hand, before any tool. None for a block that cannot be broken.
pub fn hardness(id: BlockId) -> Option<f32> {
    blocks::def(id).and_then(|d| d.hardness)
}

/// Whether the game lets this block be broken at all.
pub fn breakable(id: BlockId) -> bool {
    hardness(id).is_some()
}

/// Seconds the player must hold to break this block in this mode with this held tool. `Some(0.0)` breaks at once,
/// `None` means no break at all: Adventure, a block that cannot be broken, or a block that needs a better tool.
pub fn break_seconds(id: BlockId, mode: GameMode, held: Held) -> Option<f32> {
    if !mode.can_break() {
        return None;
    }
    if mode.instant_break() {
        return Some(0.0);
    }
    let def = blocks::def(id)?;
    if def.power > 0 && (held.class != def.tool || held.tier < def.power) {
        return None;
    }
    if def.instabreak {
        return Some(0.0);
    }
    def.hardness.map(|h| h / held.speed_on(def.tool))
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
    use crate::gameplay::item::Gear;
    use terrane_core::block::Block;

    fn id(b: Block) -> BlockId {
        b as BlockId
    }

    fn tool(key: &'static str) -> Held {
        held(Some(&Stack::Gear(Gear::new(key))))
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
            break_seconds(id(Block::Stone), GameMode::Creative, Held::HAND),
            Some(0.0)
        );
        assert_eq!(
            break_seconds(id(Block::Stone), GameMode::Adventure, Held::HAND),
            None
        );
        assert_eq!(
            break_seconds(id(Block::Marble), GameMode::Creative, Held::HAND),
            Some(0.0)
        );
    }

    #[test]
    fn bare_hands_take_the_hardness_and_a_matching_tool_shortens_it() {
        let stone = id(Block::Stone);
        assert_eq!(
            break_seconds(stone, GameMode::Survival, Held::HAND),
            Some(2.0)
        );
        // A wood pickaxe is tier 1 (2x) and a stone pickaxe tier 2 (4x) on stone.
        let wood_pick =
            break_seconds(stone, GameMode::Survival, tool("orvale:wood_pickaxe")).unwrap();
        assert!((wood_pick - 1.0).abs() < 1e-6);
        let stone_pick =
            break_seconds(stone, GameMode::Survival, tool("orvale:stone_pickaxe")).unwrap();
        assert!((stone_pick - 0.5).abs() < 1e-6);
        // An axe is no faster on stone than bare hands.
        assert_eq!(
            break_seconds(stone, GameMode::Survival, tool("orvale:wood_axe")),
            Some(2.0)
        );
        assert_eq!(
            break_seconds(
                id(Block::Marble),
                GameMode::Survival,
                tool("orvale:iron_pickaxe")
            ),
            None
        );
    }

    #[test]
    fn an_axe_breaks_wood_and_a_shovel_breaks_earth_faster() {
        let trunk = break_seconds(
            id(Block::Trunk),
            GameMode::Survival,
            tool("orvale:wood_axe"),
        )
        .unwrap();
        assert!((trunk - 0.6).abs() < 1e-6, "trunk 1.2 s at 2x, got {trunk}");
        let dirt = break_seconds(
            id(Block::Dirt),
            GameMode::Survival,
            tool("orvale:stone_shovel"),
        )
        .unwrap();
        assert!((dirt - 0.15).abs() < 1e-6, "dirt 0.6 s at 4x, got {dirt}");
        // A pickaxe is no use on dirt.
        assert_eq!(
            break_seconds(
                id(Block::Dirt),
                GameMode::Survival,
                tool("orvale:iron_pickaxe")
            ),
            Some(0.6)
        );
    }

    #[test]
    fn ores_need_their_tier_of_the_right_tool_before_they_break() {
        let coal = crate::blocks::REGISTRY.id_of("coal_ore").unwrap();
        let iron = crate::blocks::REGISTRY.id_of("iron_ore").unwrap();
        let gold = crate::blocks::REGISTRY.id_of("gold_ore").unwrap();
        // Coal needs a wood pickaxe or better. Bare hands, or an axe or shovel, cannot break it.
        assert_eq!(break_seconds(coal, GameMode::Survival, Held::HAND), None);
        assert_eq!(
            break_seconds(coal, GameMode::Survival, tool("orvale:wood_axe")),
            None
        );
        assert_eq!(
            break_seconds(coal, GameMode::Survival, tool("orvale:wood_shovel")),
            None
        );
        assert!(break_seconds(coal, GameMode::Survival, tool("orvale:wood_pickaxe")).is_some());
        // Iron needs stone, gold needs iron.
        assert_eq!(
            break_seconds(iron, GameMode::Survival, tool("orvale:wood_pickaxe")),
            None
        );
        assert!(break_seconds(iron, GameMode::Survival, tool("orvale:stone_pickaxe")).is_some());
        assert_eq!(
            break_seconds(gold, GameMode::Survival, tool("orvale:stone_pickaxe")),
            None
        );
        assert!(break_seconds(gold, GameMode::Survival, tool("orvale:iron_pickaxe")).is_some());
        // Creative still breaks an ore at once, as it breaks any block.
        assert_eq!(
            break_seconds(gold, GameMode::Creative, Held::HAND),
            Some(0.0)
        );
    }

    #[test]
    fn instant_plants_break_at_once_in_survival_and_stone_is_still_timed() {
        let rose = crate::blocks::REGISTRY.id_of("rose").unwrap();
        assert_eq!(
            break_seconds(rose, GameMode::Survival, Held::HAND),
            Some(0.0)
        );
        assert!(breakable(rose));
        assert_eq!(
            break_seconds(id(Block::Stone), GameMode::Survival, Held::HAND),
            Some(2.0)
        );
        assert_eq!(break_seconds(rose, GameMode::Adventure, Held::HAND), None);
    }

    #[test]
    fn new_stone_is_hand_breakable() {
        let brick = crate::blocks::REGISTRY.id_of("brick").unwrap();
        assert_eq!(hardness(brick), Some(2.0));
        assert!(break_seconds(brick, GameMode::Survival, Held::HAND).is_some());
    }

    #[test]
    fn only_a_break_tool_in_the_hand_is_a_held_tool() {
        assert_eq!(held(None), Held::HAND);
        let stack = Stack::Material {
            key: "orvale:oak_log",
            count: 3,
        };
        assert_eq!(held(Some(&stack)), Held::HAND);
        // The Oak Axe is a Chop press tool, not a break tool.
        assert_eq!(tool("orvale:oak_axe"), Held::HAND);
        assert_eq!(tool("orvale:wood_pickaxe").tier, 1);
        assert_eq!(tool("orvale:iron_shovel").tier, 3);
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
