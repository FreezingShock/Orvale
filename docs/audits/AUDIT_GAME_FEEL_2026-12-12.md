# Audit: game feel, 12 Dec 2026

Scope (Nate's ask, 12 Dec): play the core loop and list every dull or broken moment. Method: scripted runs (`TERRANE_INPUT`)
on `origin/main` 533d874 under Xvfb and lavapipe (software GPU, 2 to 8 fps), plus grep of the code for events that should make
a sound or show feedback. The run scripts are `docs/workflow/input-scripts/feel_audit_walk_mine.input` and `feel_audit_mine_fight.input`.
Pictures: `/mnt/project-files/game-feel-audit/`.

"Seen" means a headless picture showed it. "Code" means read from the source only. Nothing here was heard: the box has no sound card.
Not covered because the code is unmerged: chests and furnaces (#1130), camera feel (#1116), weather (#1123), rarity underglow (#1133).

## Ranked list

| # | Moment | What is wrong | Basis | Size | Owner and status |
|---|--------|---------------|-------|------|------------------|
| 1 | Enchanting table, "Enchant" | The button says "Set Keenedge" but does nothing: `station::enchant` takes `&Inventory`, checks the offer and returns `Ok(())`. No cost, no change to the gear, and its cue is a plain slot click. Players will think it is broken. | Code | M | Enchanting thread. Needs Nate's cost numbers (`enchant_cost` is an empty list) |
| 2 | Enchant shimmer | `Hud::enchant_bursts` and `enchant_fx` exist and the app drains them each frame, but nothing ever pushes a burst. The shimmer round the player never plays. | Code (grep) | S | Goes with 1 |
| 3 | Tier-up (collection milestone) | `Ui::CollectionTier` is synthesised but never played. The tier card appears in silence, which is the biggest reward moment in the game after a level-up. | Code (grep) | S | Needs a sound hook from `tier_up_effects`; those callers are in `frame.rs` (busy file). Proposed, not done |
| 4 | Anvil reforge | Played the armour clink (`Equip`) instead of the anvil clang (`AnvilUse`, written for it). | Code | S | **Fixed in this PR** |
| 5 | Mining a block these hands cannot break (spawn plaza marble, an ore a tier too hard) | Holding the button gives silence. Only the small name chip with a padlock tells the player. | Seen (chip) + Code (no sound) | S | **Fixed in this PR**: one dull knock per block per press (`Sound::Refused`, once, not on repeat) |
| 6 | Opening a crafting or enchanting table or anvil | `Ui::TableOpen` (wooden knock) is never played; the Pack just fades up. | Code (grep) | S | One line in `Hud::use_block` (`hud/mod.rs`), which #1130 edits. Pass to the chest and furnace thread |
| 7 | Crafting a result | Taking the craft output has only a slot click. No craft sound, no pop on the new item. | Code (`hud/craft.rs`) | S | Hotbar and slot thread (icon pop is already on Nate's list) |
| 8 | Chests and furnaces (#1130) | No open or close sound exists in `sound::Ui` (nothing like `ChestOpen`), and a furnace has no crackle while burning and no ding when a batch finishes. | Code | M | Chest and furnace thread. Nate's approval for new sounds not needed (UI sounds are look-neutral) |
| 9 | First minute of a new world | The hotbar is empty, the player stands in third person in the plaza and nothing says what to do. Mining needs a tool the player does not have, and the marble does not break at all. | Seen | M | **Look-changing, for Nate** (question A below) |
| 10 | `bed_sleep.input` | Stale: it flies to x 1034, z 1160, which is open ocean on today's seed 7, so the bed floats and three `expect aimed` checks FAIL. The sleep feature itself was not re-checked. | Seen (shots) | S | Script fix; not a game bug. Left for the beds thread |
| 11 | Falling hits, mantle and landing | Camera response is #1116's (trauma shake, bob). Not judged here. | n/a | n/a | Camera thread |
| 12 | Block pickup flight | Works: the dropped cobble drifts in the hole and is gathered, the chime plays by code. Looks good. | Seen | - | OK |
| 13 | Crack stages and tool chip | Cracks show, the chip switches to a red X when the tool is wrong for the next block. Reads well. | Seen | - | OK |
| 14 | Bow draw, loose, flight, hit | Three draw poses and the arrow flight show; count drops 8 to 7. The impact on the target has no hit spark in the frames (it may be too small at 2 fps). | Seen | S | Re-check on the PC |
| 15 | Zombie fight | Zombie reached the player (hp 92) and swings registered, but a headless frame cannot show the knockback or the hurt flash. | Seen (hp) | ? | Re-check on the PC |

## Fixed in this PR (sound only, look-neutral)

- Reforge plays `AnvilUse`, not `Equip` (finding 4).
- A held button on an unbreakable block plays `Refused` once per block (finding 5). Capture runs stay silent, as for the other sounds.

Neither was heard here. Both need a listen on the PC or the Mac.

## Questions for Nate (look-changing; I did not start these)

A. First minute (finding 9). Pick one: (1) a starter wooden pickaxe in slot 1 and a small "Hold left click to mine" hint that fades after the first break; (2) the hint only; (3) leave it, players learn from the Hearthbook.
B. Enchanting table (findings 1 and 2). What should an enchant cost? Proposal: gem dust plus XP levels, scaled by level, with the shimmer burst and the `EnchantApply` sound on success.
C. Craft result feedback (finding 7). Proposal: an icon pop on the output slot and the pickup chime when a recipe is taken.

## Not verified

- No sound was heard; every sound claim is from the code. Real GPU, Mac and frame pacing were not checked (lavapipe runs at 2 to 8 fps).
- Sleeping, smelting and the chest menus were not played (finding 10 and the unmerged PR).
