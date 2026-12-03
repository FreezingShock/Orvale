# Hotbar, Pack and item drops

Status: Decided, 3 Dec 2026 (Nate chose "do A" on the mockups, then asked for the gear column and the craft list).

## Decisions
- **Layout: the Pack (mockup A), not the Ledger (B).** Nate said "do A". Revised on Nate's pin on the first capture:
  the panel is 600 by 508, centred on the screen, so it sits around the hotbar's centre line. Gear is one row of four
  above the bag (three armour, the first accessory; the second accessory is not shown yet). The bag is 27 slots, three
  rows of nine (`DEFAULT_SLOTS` is now 27). The bag and the hotbar are one grid of nine columns: three bag rows, then the hotbar row with its key numbers, with no labels. A 2 by 2 crafting grid sits beside the gear row: pick a bag material, click a cell to place its kind, and the output shows the recipe the cells make from the bag (a click crafts it). The bag's and the hotbar's labels are gone; the gear label stays. The craft list is gone: a
  crafting button at the top right opens a separate crafting window, right of the Pack, with a search bar over the
  recipes (by recipe name or ingredient) and a click to craft from the bag. It slides in from the right when it opens. While that window is open the game takes
  no keys, so typing does not walk the dwarf or close the Pack. The dwarf preview moved to the left of the Pack, so the crafting window has the right side. The Pack's header no longer
  carries the key hint.
- **Hotbar:** keys 1 to 9 select, the scroll wheel steps the selection. A fresh bag binds key N to bag slot N.
  Clicking a bag slot in the Pack binds it to the selected key.
- **E** opens the Pack (the mouse is freed), **Esc** or **E** closes it, **Q** drops one unit of the selected stack.
  Right click in the Pack equips gear. While the Pack is open, clicks do not dig or place.
- **Breaking a block** drops one item from `loot::material_for_block`: a trunk gives an oak log, leaves give a
  sapling one time in four (chosen from the cell, so the same block always gives the same answer). Other blocks
  give nothing until their materials exist. The worker sends `Msg::Broke(block, cell)` after `Cmd::Break`.
- **Drops** are small voxel models (`hud/model.rs`) that hover, bob, spin and glow. A ring of sparkles turns the other
  way, in the rarity colour. A soft shadow sits on the ground under each. A drop can be picked up 0.6 s after it lands,
  within 1.5 blocks across and 2 blocks up. A full bag leaves it on the ground. At most 256 drops are kept.
- **Rarity** (`orvale::gameplay::rarity`): materials are Common, gem dust is Rare. Gear climbs one step per tier above
  one, and a reforge prefix adds one step. Tier 1 plain is Common, tier 1 with a prefix is Uncommon, tier 2 is Rare,
  tier 3 is Epic, tier 3 with a prefix is Legendary. The colours are in `theme.rs` (`RARITY_*`), on the same shade.
- **Preview:** the dwarf (the character thread's model, read only) stands 5 blocks ahead and 2.6 to the right of the
  feet, on the ground there. At 2.2 blocks it filled the frame and was cropped, so it moved out. Its head eases toward
  the pointer, nodding and turning (`HEAD_TWIST`, `HEAD_NOD`), and its body turns a little after (`BODY_TURN`). It is
  drawn with `actor::Frame::figure`.
- **Ground:** drops and the preview are set down on the terrain, not at the feet's height. `app::frame::floor_of`
  asks the collision for the top of the solid block under a spot. A sample drop from a capture waits until the capture
  has synced, because the ground is unknown before the chunks arrive.
- **Captures:** presets `hud_hotbar`, `hud_pack` and `hud_drops`. They stand where `stand_plaza` does, fill the bag
  with a demo set and spawn three drops. Every other preset hides the HUD, so the scenery captures are unchanged.

## Not decided
- Stone and other blocks give no material, because the data has none for them yet.
- Items are not saved. The bag and drops reset when the app restarts.
- Crafting uses the recipes in the data. There is no craft time and no station.
- The second accessory slot is not shown in the Pack.
