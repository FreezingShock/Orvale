# 2026-12-19: aimed crops and props outline along their own model

## Made
- Aiming at any block the prop layer draws (crops at every stage, plants, model blocks, two-cell props) now draws a thin white outline along the model's silhouette instead of the cube box. Cubes and slabs keep the box.
- terrane_props: `PropLayer::set_target` / `draw_target`, pipeline `vs_hl_target` (the rim pass, thinner, only instances in the aimed cell(s)); one extra colour slot. Only chunks holding the cell are walked. Not tied to TERRANE_HIGHLIGHT.
- terrane_app `set_outline` routes prop blocks to it; `draw.rs` draws it after the highlight pass.

- Nate (19 Dec): the outline must cover the whole model and show through it. The target pass now draws the ring with no depth test, then redraws the aimed model over it (`vs_prop_target`), so the whole model is outlined even where other props stand in front. The aimed model is therefore drawn on top of anything overlapping it.
- Checked every family: stairs, panes, fences, doors, beds, banners, trapdoors, gates, signs, candles, lanterns are all prop blocks (scan of the block table); double-tall plants are one prop anchored in the lower cell, so one cell covers both halves. Slabs and cubes keep the box. Seabed props cannot be aimed (aim only finds land plants), so nothing to outline.

## Verified (and how)
- `cargo test -p terrane_props` (shader validates), `cargo check -p terrane_app`, release build of orvale_game.
- Lavapipe capture `farm_lab_big_field_close` with the aim on ripe wheat: thin white silhouette round the aimed stalks (/mnt/project-files/model-outline/aimed_wheat.png).

## Not verified
- Real GPU look and thickness at distance; doors, beds, banners, tall plants (each only if drawn by the prop layer; the other half is outlined through `Aimed.other`, which only doors, beds and banners set). Seabed props (own layer) are not outlined.

## Next
- If a tall plant is two blocks, set `other` for it in worker.rs. Tune HL_TARGET width on the PC.
