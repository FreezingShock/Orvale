# Double-tall grass and ferns (14 Dec 2026)

## Made
- Two sprites that stand two blocks high as ONE prop, so there is no seam between halves: `grass_double` (the same blades, bands and colours as `grass_tall`, drawn up 20 cells) and `fern_double` (three ranks of arching fronds with leaflets). Both live in a 10 x 20 x 10 piece inside a cubic prop box of 20 (`sprites::TALL_SIDE`, `side_of`, `DOUBLE_TALL`); the library adds them with `Library::add_box`.
- Both are in `placement::TINTED`, so they take the biome and season ground colour like the plain plants.
- Wind: the existing single field (`fine.wgsl` lean grows with height squared), so `sway_of` is 0.5 (grass) and 0.35 (fern), which puts the tip at about twice a block-high plant's reach.
- Placement hook for the spruce thread: `Rules.tall` in `placement::rules` is the share (0 to 1) of a biome's dense `grass_tall` and `fern` that grow double. Set per biome: Pine 0.35, Marsh 0.30, Forest 0.25, Meadow 0.22, Autumn 0.12, Steppe 0.12, Highland 0.06, bare biomes 0. `doubled` maps the plain name to its double. A hash of the cell decides, so load order does not matter.
- Aiming and breaking: `ground::plant_at` also finds the plant from its upper cell, and `plant_along` returns the lower (anchor) cell for the edit, so breaking either half removes the whole plant. Drops the same `tall_grass` as the plain ones.
- Capture presets `tall_meadow` and `tall_pine` (seed 7). `spritesheet` draws the tall boxes.

## Verified (and how)
- `cargo test --release -p orvale_core` passes (new test: doubles appear in pine forest, are tinted, never in desert, snow or beach; sprite count test now 277 base).
- `cargo build --release -p orvale_game` (Linux). Headless lavapipe captures of both presets: the grass and the fern stand two blocks high, tinted, leaning in the wind. Pictures: /mnt/project-files/tall-plants/.
- `placebench` (seed 7, 5000 chunks, 105,180 plants): 16.1 and 16.5 us per chunk after, 15.9 and 17.0 before. Same plant count: doubles replace plain plants one for one.

## Not verified
- Real GPU look and frame time. Doubles have about 2.4x the vertices of a plain fern (3.5k against 1.4k full detail), so a GPU A/B of a dense fern patch is the check (plants_pine vs a pre-change build).
- Wind motion by eye (captures are single frames). Mac build (CI).
- (Fixed in the same PR) A block placed in the upper cell of a double plant removes the plant (`worker::place_block`, `ground::double_plant_above`); not seen in game, only built.

## Next
- The spruce thread tunes `Rules.tall` and the fern share for spruce biomes (the plants are ready; ferns already exist in `PineForest` and `Forest`).
