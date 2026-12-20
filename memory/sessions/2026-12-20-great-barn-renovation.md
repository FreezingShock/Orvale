# Great barn renovation (20 Dec 2026)

## Made
- Great barn roof: plank stairs with a two-block drip overhang, trunk ridge and porch ridge beams, plank cupola roof, rafter ends under the drip.
- Chains: lanterns hang on `chain` stacks from the tie beams (nave), the porch beam and under the eaves.
- Leaves: hashed clumps over the roof and drooping over the eave.
- Glass: clerestory panes over the loft, tall east gable window (existing windows, hay door kept).
- Trees: none within barn radius + 12 so the barn is not buried in crowns (it was hidden from above and from the green).

- Interior: west-end hearth (`furnace_lit_e`, mouth toward the room) in a cobble breast with a stone chimney through the ridge, brown carpet rug, `chest_e`, crafting table, table with fence legs and slab top, barrel stools.
- Outside: open oak trapdoor shutters (`oak_trapdoor_11` south wall, `_10` north wall) beside each window, plank-slab flower boxes with poppies and yellow flowers.

## Verified
- `cargo test --release -p orvale_core garden_layout`: 40 pass (float/cut audit).
- Directional audit by eye (snap.sh DIM=garden): roof stairs face outward on both slopes and the porch gable; ridge beams run along their axis; tie beams run z across the nave; chains hang from a block above and end in `lantern_hanging`.
- Shots in /mnt/project-files/great-barn/.

## Not verified
- Not on a real GPU. Rear (north) and west gable only seen from above; interior seen from the door only.

## Next
- Chimney smoke particles, more furniture (bookshelf, bed) if Nate wants.
