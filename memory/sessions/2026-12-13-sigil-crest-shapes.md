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
