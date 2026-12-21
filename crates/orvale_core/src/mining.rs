//! Holding the left button to mine: the timing of one break in progress, and how a held button keeps mining.
//!
//! Holding the button works through a run of blocks. Each block takes `breaking::break_seconds` to break; once one
//! breaks, the next target waits a short rest before its own timing starts (a quarter of a second in Survival,
//! so a held button does not chew through a wall faster than the eye can follow). Creative has no mining time, so
//! it repeats at the rest interval for as long as the button is held. Moving the aim to another block resets the
//! progress, and releasing the button or aiming at nothing stops the run. The game's rules (hardness, modes) stay
//! in `breaking`; this module only decides when a break happens.
use crate::blocks;
use crate::breaking::{break_seconds, Held};
use crate::mode::GameMode;
use terrane_core::block::BlockId;

/// The rest after a break before the next target starts, in Survival (seconds).
pub const SURVIVAL_REST: f32 = 0.25;

/// The rest between breaks in Creative, where a block breaks at once (seconds). A steady repeat while held.
pub const CREATIVE_REST: f32 = 0.12;

/// Whether a block breaks in one hit with no mining time: the registry's `instabreak` flag (plants, roses, wheat).
/// Such a block breaks the moment the aim is on it while the button is held, with no rest, so a held button sweeps
/// across a field of them.
pub fn is_instabreak(id: BlockId) -> bool {
    blocks::def(id).is_some_and(|d| d.instabreak)
}

/// The rest after one break, in this mode.
pub fn rest_seconds(mode: GameMode) -> f32 {
    if mode.instant_break() {
        CREATIVE_REST
    } else {
        SURVIVAL_REST
    }
}

/// What one frame of mining does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Step {
    /// Nothing to show and nothing to break.
    Idle,
    /// Part of the way through a break: the crack stage to show on the aimed block (0 to 9).
    Crack(u8),
    /// The aimed block breaks now.
    Break,
}

/// The state of a held button: the block being mined, how long it has been held on it, and the rest left before
/// the next target may start.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Mining {
    /// The cell being mined, or None when no block is.
    cell: Option<[i32; 3]>,
    /// Seconds held on `cell`.
    progress: f32,
    /// Seconds left before a new target may start mining.
    rest: f32,
    /// The instabreak cell this press broke last. A plant that is back in that cell (the Garden replants at once) is
    /// not broken again until the aim leaves it or the button is let go, so holding still earns nothing.
    swept: Option<[i32; 3]>,
    /// How much faster wood breaks (Foraging Speed). 0 or 1 means normal speed.
    pub wood_speed: f32,
    /// Mining Speed as a fraction (0.09 is +9%): added to the speed of every Mining block.
    pub mine_bonus: f32,
    /// Breaking Power as a fraction: added to the speed of ores only, on top of `mine_bonus`.
    pub ore_bonus: f32,
}

impl Mining {
    /// True while a block is being mined (the hand swings). A rest after a break does not count.
    pub fn digging(&self) -> bool {
        self.cell.is_some() && self.rest <= 0.0
    }

    /// Advances the run by `dt` seconds. `aimed` is the block under the aim, as its cell and id; `holding` says the
    /// left button is down with the mouse captured. Returns what happens this frame.
    pub fn update(
        &mut self,
        dt: f32,
        mode: GameMode,
        held: Held,
        aimed: Option<([i32; 3], BlockId)>,
        holding: bool,
    ) -> Step {
        self.rest = (self.rest - dt).max(0.0);
        let instabreak = matches!(aimed, Some((_, id)) if is_instabreak(id));
        // Only letting go clears it: between the break and the replant the aim falls through to the soil behind.
        if !holding {
            self.swept = None;
        }
        let target = match (holding, aimed) {
            (true, Some((cell, _))) if instabreak && self.swept == Some(cell) => None,
            // An instabreak block has no mining time, and it ignores the rest: a sweep goes on at once.
            (true, Some((cell, _))) if instabreak && mode.can_break() => Some((cell, 0.0)),
            (true, Some((cell, id))) => {
                let speed = match crate::blocks::def(id) {
                    Some(d) if d.material == terrane_core::registry::Material::Wood => {
                        self.wood_speed.max(1.0)
                    }
                    _ if crate::gameplay::loot::is_mining_block(id) => {
                        let ore = if crate::gameplay::loot::is_ore(id) {
                            self.ore_bonus.max(0.0)
                        } else {
                            0.0
                        };
                        1.0 + self.mine_bonus.max(0.0) + ore
                    }
                    _ => 1.0,
                };
                break_seconds(id, mode, held).map(|total| (cell, total / speed))
            }
            _ => None,
        };
        let Some((cell, total)) = target else {
            self.cell = None;
            self.progress = 0.0;
            return Step::Idle;
        };
        if self.rest > 0.0 && !instabreak {
            return Step::Idle;
        }
        if self.cell != Some(cell) {
            self.cell = Some(cell);
            self.progress = 0.0;
        }
        self.progress += dt;
        if self.progress >= total {
            self.cell = None;
            self.progress = 0.0;
            self.rest = if instabreak { 0.0 } else { rest_seconds(mode) };
            // Creative keeps its steady repeat: it pays nothing to guard.
            self.swept = (instabreak && !mode.instant_break()).then_some(cell);
            return Step::Break;
        }
        Step::Crack(crack_stage(self.progress, total))
    }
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

    const DT: f32 = 1.0 / 60.0;

    fn id(b: Block) -> BlockId {
        b as BlockId
    }

    /// Runs `frames` frames of `dt` with the same aim and button, returning how many breaks happened.
    fn breaks_over(
        m: &mut Mining,
        frames: usize,
        mode: GameMode,
        aimed: Option<([i32; 3], BlockId)>,
    ) -> usize {
        (0..frames)
            .filter(|_| m.update(DT, mode, Held::HAND, aimed, true) == Step::Break)
            .count()
    }

    #[test]
    fn holding_on_stone_breaks_after_its_hardness_and_no_sooner() {
        let mut m = Mining::default();
        let stone = Some(([1, 5, 1], id(Block::Stone)));
        let total = break_seconds(id(Block::Stone), GameMode::Survival, Held::HAND).unwrap();
        let before = (total / DT) as usize - 2;
        assert_eq!(breaks_over(&mut m, before, GameMode::Survival, stone), 0);
        assert_eq!(breaks_over(&mut m, 4, GameMode::Survival, stone), 1);
    }

    #[test]
    fn foraging_speed_breaks_wood_faster_and_nothing_else() {
        let wood = Some(([1, 5, 1], id(Block::Trunk)));
        let total = break_seconds(id(Block::Trunk), GameMode::Survival, Held::HAND).unwrap();
        let mut fast = Mining {
            wood_speed: 2.0,
            ..Default::default()
        };
        // At double speed the trunk breaks in about half its time.
        let half = (total / 2.0 / DT) as usize + 2;
        assert_eq!(breaks_over(&mut fast, half, GameMode::Survival, wood), 1);
        // Stone ignores Foraging Speed.
        let mut m = Mining {
            wood_speed: 2.0,
            ..Default::default()
        };
        let stone = Some(([1, 5, 1], id(Block::Stone)));
        let st = break_seconds(id(Block::Stone), GameMode::Survival, Held::HAND).unwrap();
        assert_eq!(
            breaks_over(&mut m, (st / DT) as usize - 2, GameMode::Survival, stone),
            0
        );
    }

    #[test]
    fn a_held_button_mines_the_next_block_after_the_rest() {
        let mut m = Mining::default();
        let first = ([1, 5, 1], id(Block::Dirt));
        let second = ([1, 4, 1], id(Block::Dirt));
        // Break the first block: it takes its hardness, then the rest starts.
        let total = break_seconds(id(Block::Dirt), GameMode::Survival, Held::HAND).unwrap();
        let frames = (total / DT).ceil() as usize + 1;
        assert_eq!(
            breaks_over(&mut m, frames, GameMode::Survival, Some(first)),
            1
        );
        // The aim is now on the next block. Nothing happens for the rest, then mining starts from zero.
        let rest_frames = (SURVIVAL_REST / DT) as usize - 1;
        assert_eq!(
            breaks_over(&mut m, rest_frames, GameMode::Survival, Some(second)),
            0
        );
        assert!(!m.digging(), "no hand swing during the rest");
        assert_eq!(
            breaks_over(&mut m, frames, GameMode::Survival, Some(second)),
            1
        );
    }

    #[test]
    fn moving_the_aim_resets_progress() {
        let mut m = Mining::default();
        let total = break_seconds(id(Block::Stone), GameMode::Survival, Held::HAND).unwrap();
        // Half way through one stone...
        for _ in 0..((total / DT) as usize / 2) {
            m.update(
                DT,
                GameMode::Survival,
                Held::HAND,
                Some(([0, 5, 0], id(Block::Stone))),
                true,
            );
        }
        // ...then the aim moves to another stone. It starts again from zero, so it does not break at once.
        let other = Some(([0, 5, 1], id(Block::Stone)));
        assert_eq!(breaks_over(&mut m, 2, GameMode::Survival, other), 0);
    }

    #[test]
    fn releasing_the_button_stops_the_run() {
        let mut m = Mining::default();
        let stone = Some(([2, 5, 2], id(Block::Stone)));
        let total = break_seconds(id(Block::Stone), GameMode::Survival, Held::HAND).unwrap();
        for _ in 0..((total / DT) as usize / 2) {
            m.update(DT, GameMode::Survival, Held::HAND, stone, true);
        }
        assert_eq!(
            m.update(DT, GameMode::Survival, Held::HAND, stone, false),
            Step::Idle
        );
        assert!(!m.digging());
        // Pressing again starts the block from zero.
        assert_eq!(breaks_over(&mut m, 2, GameMode::Survival, stone), 0);
    }

    #[test]
    fn creative_repeats_at_the_rest_while_held() {
        let mut m = Mining::default();
        let stone = Some(([3, 5, 3], id(Block::Stone)));
        // One second of holding gives about one break per CREATIVE_REST.
        let breaks = breaks_over(&mut m, 60, GameMode::Creative, stone);
        let expected = (1.0 / CREATIVE_REST) as usize;
        assert!(
            breaks.abs_diff(expected) <= 1,
            "{breaks} breaks in a second, expected about {expected}"
        );
    }

    #[test]
    fn adventure_and_marble_never_break() {
        let mut m = Mining::default();
        let stone = Some(([4, 5, 4], id(Block::Stone)));
        assert_eq!(breaks_over(&mut m, 600, GameMode::Adventure, stone), 0);
        let marble = Some(([4, 5, 5], id(Block::Marble)));
        assert_eq!(breaks_over(&mut m, 600, GameMode::Survival, marble), 0);
    }

    #[test]
    fn a_sweep_breaks_instabreak_plants_at_once_and_ignores_the_rest() {
        let mut m = Mining::default();
        let stone = Some(([5, 5, 5], id(Block::Stone)));
        // Break a stone in Survival: the rest starts.
        let total = break_seconds(id(Block::Stone), GameMode::Survival, Held::HAND).unwrap();
        assert_eq!(
            breaks_over(&mut m, (total / DT) as usize + 4, GameMode::Survival, stone),
            1
        );
        // The aim moves onto a tall grass: it breaks on the next frame, inside the stone's rest.
        let grass = blocks::DEFS
            .iter()
            .position(|d| d.name == "tall_grass")
            .unwrap() as BlockId;
        let plant = Some(([5, 6, 5], grass));
        assert_eq!(breaks_over(&mut m, 1, GameMode::Survival, plant), 1);
        // And the next plant in the sweep breaks at once too.
        assert_eq!(
            breaks_over(&mut m, 1, GameMode::Survival, Some(([6, 6, 5], grass))),
            1
        );
        // Adventure never breaks a plant.
        assert_eq!(breaks_over(&mut m, 10, GameMode::Adventure, plant), 0);
    }

    #[test]
    fn holding_on_a_replanted_plant_breaks_it_once() {
        let mut m = Mining::default();
        let grass = blocks::DEFS
            .iter()
            .position(|d| d.name == "tall_grass")
            .unwrap() as BlockId;
        let plant = Some(([5, 6, 5], grass));
        let soil = Some(([5, 5, 5], id(Block::Dirt)));
        assert_eq!(breaks_over(&mut m, 1, GameMode::Survival, plant), 1);
        // The soil behind shows for a moment, then the plant is back: the same press leaves it alone.
        assert_eq!(breaks_over(&mut m, 2, GameMode::Survival, soil), 0);
        assert_eq!(breaks_over(&mut m, 60, GameMode::Survival, plant), 0);
        // Let go and press again.
        m.update(DT, GameMode::Survival, Held::HAND, plant, false);
        assert_eq!(breaks_over(&mut m, 1, GameMode::Survival, plant), 1);
    }

    #[test]
    fn mining_speed_shortens_mining_blocks_and_breaking_power_only_ores() {
        let stone = id(Block::Stone);
        let total = break_seconds(stone, GameMode::Survival, Held::HAND).unwrap();
        // +100% Mining Speed: stone breaks in half its time.
        let mut fast = Mining {
            mine_bonus: 1.0,
            ..Default::default()
        };
        let half = (total / 2.0 / DT) as usize + 2;
        assert_eq!(
            breaks_over(
                &mut fast,
                half,
                GameMode::Survival,
                Some(([7, 5, 7], stone))
            ),
            1
        );
        // Breaking Power does nothing to stone, only to an ore.
        let mut power = Mining {
            ore_bonus: 1.0,
            ..Default::default()
        };
        assert_eq!(
            breaks_over(
                &mut power,
                half,
                GameMode::Survival,
                Some(([7, 5, 8], stone))
            ),
            0
        );
        // Coal ore needs a pick (a bare hand cannot break it), so the test holds a stone-tier pick.
        let pick = Held {
            class: terrane_core::registry::Tool::Pick,
            tier: 2,
        };
        let coal = blocks::REGISTRY.id_of("coal_ore").unwrap();
        let coal_total = break_seconds(coal, GameMode::Survival, pick).unwrap();
        let mut ore = Mining {
            ore_bonus: 1.0,
            ..Default::default()
        };
        let coal_half = (coal_total / 2.0 / DT) as usize + 2;
        let mut breaks = 0;
        for _ in 0..coal_half {
            if ore.update(DT, GameMode::Survival, pick, Some(([7, 5, 9], coal)), true)
                == Step::Break
            {
                breaks += 1;
            }
        }
        assert_eq!(breaks, 1, "Breaking Power halves the coal ore's time");
    }

    #[test]
    fn crack_stages_run_from_0_to_9() {
        assert_eq!(crack_stage(0.0, 2.0), 0);
        assert_eq!(crack_stage(1.0, 2.0), 5);
        assert_eq!(crack_stage(2.0, 2.0), 9);
    }
}
