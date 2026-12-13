# 2026-12-13 Sigil and crest shapes

## Made
- Sigils: ten silhouettes by attribute family (Vitality, Aegis, Fury, Precision, Ruin, Swift, Delve, Harvest, Grove, Arcane), `SigilFamily` in `talisman_forge.rs`. Stepped bevel plate, glyph raised off the front and carved into the back, bail on every piece. The rank now shows (stone, silver, gold); it was fixed at 2.
- Crests: one silhouette per skill (shield with blade, rock slab, leaf, pennant, scale, arch), same relief, rank 3 crown.

## Verified
- `cargo test -p orvale_core talisman` (model size and determinism tests). Seen only in a CPU voxel preview (oblique, not the game renderer): /mnt/project-files/talismans/plan2/engine_sigil_crest_v3.png.

## Not verified
- In-game look on a GPU, held and dropped views, icon bake glow.

## Next
- Family set bonus (waits on Nate), effects for existing talismans, rank II/III sources.

## Added later (same PR)
- Sigil Bond (`talisman::BOND`): 3, 6 or 9 different sigils add +6 Health; +4 Defense and Strength; +3 Crit Chance and +8 Crit Damage, shown as "Sigil Bond (n)" in the talisman part of stat breakdowns. Numbers are my first picks. Each sigil is its own family and each attribute family has its own shape, so a per-shape bonus could never trigger; the bond counts sigils overall instead.

## Talisman effects (my picks, Nate to tweak)
The app crate can't be compiled in the cloud container (no ALSA headers), so effects use stats the game already reads, the way enchants do. Added lines: Cairn +Fall Guard; Fang, Geode, Acorn, Sheaf, Bobber, Eye +the skill's Wisdom (Combat, Mining, Foraging, Farming, Fishing, Enchanting); Pearl +Respiration (Dusk also Pressure Resist); Die +Magic Find; Sandglass +Regeneration (no hunger in the game); Feather +Fall Guard; Spyglass +Magic Find; Seedling +Chop Power.
