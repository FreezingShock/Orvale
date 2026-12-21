# Flower model overhaul (21 Dec 2026)

## Made
- `orvale_core/src/flower_models.rs`: 16 species redrawn on a 15 grid, three models each. Old generators removed from
  `sprites.rs`. Flower families are looked up by `grass_models::variant` / `family_of`.
- Flower lab `TERRANE_FLOWER_LAB`, preset `flower_lab`. `spritesheet <dir> flowers` draws every model.
- Potted flowers use the new models with no pot code change.

## Verified
- `cargo test --release -p orvale_core`, sprite sheet, and software-Vulkan captures: flower lab, pot lab, a meadow.
- `grasscensus 7` before and after: Meadow 595 -> 712 verts per planted column (+20%), Beach +16%, Cherry +14%,
  Marsh +3%, Highland +4%, other biomes under 2%. Library 32.5 -> 33.1 MB.

## Not verified
- Not seen on a real GPU and no frame time measured. Wind sway not watched in motion (the sway step is 0.1 block,
  wider than the new 1/15 stem). Item icons not looked at.

## Next
- PC check of `flower_lab` and a meadow, frame time against main. If the cost shows, cut the second bloom and leaves.
