# Banners

Banners (13 Dec 2026, Nate's ask): a two-cell, walk-through cloth in sixteen colours, hung on a wall or standing on a
pole, with any glyph of the game painted on it in any palette colour.

- **Blocks**: `blocks::BANNERS`, sixteen colours x eight states (`banners::Banner`: standing or wall, four facings), last
  of all after the carpets. Both cells hold the same state; the upper cell is the one with the same banner below it.
- **Art**: `orvale_core/src/banners.rs`. Code-made voxels: cloth with folds and a rod shadow, one-voxel edge, a metal trim
  (brass, or pewter on pale and warm cloths) that follows the pointed tail, a dark wood rod with metal caps.
- **Placing**: a side face hangs it from the cell beside the face into the cell below; a top face stands it in the cell
  above, reaching one more cell up. Both cells must be free. Breaking either cell takes both and drops one banner.
- **Painting**: right-click opens the Banner menu in the Pack's block-menu well (`orvale_game/src/menu/banner.rs`): all
  glyphs, 18 inks (16 wool colours, gold, silver), 16 cloth colours (a block change sent to the world), a live preview
  and Clear glyph. Designs live in `saves/seed_<n>/banners.dat` (`banner_designs`), by the banner's lower cell. The app
  paints the glyph as thin depth-tested boxes in the world (`sign_view::decal_boxes`), up to 40 blocks away.
- **Creative pick**: Ctrl + pick-block on a painted banner gives a stack keyed `red_banner@E05A.gold`: it shows the glyph
  and ink in its tooltip and places that exact banner. Breaking a painted banner drops it painted.
- **Recipes**: 3 wool -> 1 cloth; 2 tattered cloth -> 1 cloth (switches on by itself once `orvale:tattered_cloth` exists);
  6 cloth + 1 stick -> white banner; + a dye -> that colour.
- **Lab**: `TERRANE_DOOR_LAB=1`, views `door_lab_banners`, `door_lab_banners_close` (painted). Script
  `docs/workflow/input-scripts/banner_menu.input`.
