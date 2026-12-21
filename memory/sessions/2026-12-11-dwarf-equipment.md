# 2026-12-11 Worn equipment on the dwarf

## Made
- `orvale_core::equipment_wear`: Necklace, Cloak, Belt and Gloves merged into the dwarf's rig like armour, so they follow the animated body. Shape comes from the slot, detail from the tier, colours from one `WEAR` row per item (a piece with no row falls back to its rarity colour). Pieces measure the body after armour, so they sit over a chestplate.
- Cloak: upper half on the torso joint, lower half on the hips, so it bends at the waist. Tier 3 pieces use the renderer's glow colours (`GLOW_GOLD`, `GLOW_WHITE`).
- `armour_model::Worn` (armour + gear indexes) replaces the `[Option<u8>; 4]` model cache key; `dwarf_worn` builds it. Small hook in `app/character.rs` and `app/frame.rs` (the Pack/profile preview uses `Worn::of` too).
- Capture preset `dwarf_gear_<front|side|back|swing>`: tiers 1, 2, 3 and tier 3 over forgeplate.

## Verified (and how)
- `cargo test -p orvale_core` (771 pass, 6 new) and `-p terrane_core`. No doubled cells, no black, every item has a row.
- Lavapipe captures of `dwarf_gear_front/back/swing` and `dwarf_third_person` (/mnt/project-files/dwarf-equipment/).
- Cost: full gear adds 163 cells to an 816-cell dwarf; a model builds once per outfit in about 0.27 ms and is cached. No per-frame work added, so no toggle.

## Not verified
- Real GPU (PC check after merge). Pack/profile preview with gear equipped not captured (same model path). First-person gloves not drawn (hand.rs belongs to the combat thread).
- Mid-swing the hips twist, so the cloak's lower half swings out to the side; reads as a flap, could be softened.

## Next
- Cloak sway as its own joint (needs anim.rs, combat thread). Gloves on the first-person hand.

## Rebuilt 13 Dec
Ported onto current main (PR 1002 conflicted after the character.rs showcase growth). Same design; rebuilt `Worn`, `dwarf_worn`, `equipment_wear` and the `dwarf_gear_*` showcase on today's code. Release build, `cargo test -p orvale_core` equipment_wear and armour_model (10 pass), lavapipe captures of all four presets seen. Not seen on a real GPU.

## 13 Dec follow-up (PC look at #1234)
Cloak slimmed (inset one voxel, no flare, pointed hem, centre slit low down, stars gold not lit); belt, glove and necklace gems calmed with `soft()` so only the hearthstone pendant and shoulder clasps are lit. Lavapipe captures in /mnt/project-files/dwarf-gear/v2/. Not seen on a real GPU.
