//! The gameplay core: what a press does, how stats level up, how gear and reforges change them, and how
//! the bag and hotbar hold it all.
//!
//! Pure logic: no graphics, no clock. Randomness comes only from a seeded `rng::Rng` passed in, so every
//! roll replays from its seed.
//!
//! Content is data in `data.rs` (stats, materials, items, prefixes, yields). Adding a row there is enough
//! for a new stat, item or prefix that uses an effect that already exists. A new kind of effect needs a
//! variant in `effect::Effect` and a line in `Modifiers::apply` or the pipeline.
//!
//! This is the starter set. `docs/game/STAT_GEAR_LOOP.md` lists 50 stats and 9 prefixes; this carries the
//! Oak chain and the pieces it needs. The rest are rows to add later.

pub mod action;
pub mod bestiary;
pub mod book;
pub mod collection;
pub mod companion;
pub mod creative;
pub mod creative_order;
pub mod data;
pub mod effect;
pub mod enchant;
pub mod equipment;
pub mod hearth;
pub mod inventory;
#[cfg(test)]
mod inventory_fuzz;
pub mod item;
pub mod kind;
pub mod loot;
pub mod pipeline;
pub mod profile;
pub mod quick_equip;
pub mod rarity;
pub mod recipe;
pub mod recipe_sets;
pub mod reforge;
pub mod rng;
pub mod sack;
pub mod sets;
pub mod slots;
pub mod smelting;
pub mod stat;
pub mod station;
pub mod talisman;
pub mod tip;
pub mod tip_blocks;
pub mod tip_compare;
pub mod weapons;
pub mod workbench;
pub mod xp;
