# Session 2026-12-07: gear slot art shared with Your Profile

## Made
- The Pack's empty gear and Equipment slots draw the Your Profile page's own sprites (`gear_helmet`, `gear_chestplate`,
  `gear_leggings`, `gear_boots`, `trinket_necklace`, `trinket_cloak`, `trinket_belt`, `trinket_gloves`).
- One drawing function: `terrane_app::menu::sprite::draw` (with `size`). The Pack and the profile page both call it.
  `orvale_game/src/menu/book.rs`'s `sprite` now delegates to it. That is the one touch in the profile page's code;
  the rest of the profile page is unchanged.
- The Pack's own 8 by 8 silhouettes and `grey_of` copy in `book.rs` are removed.

## Verified (and how)
- `cargo check -p orvale_game -p terrane_app` clean (one pre-existing lint in `menu/versions.rs`, not this change).
- `cargo test --release -p terrane_app pack` (10 pass, including the sprite-exists test).
- Headless `TERRANE_INPUT` run (`hearthbook_profile_gear_art.input`): the profile page and the Inventory show the same art.
  Side-by-side: `/mnt/project-files/armor-equip/gear_art_side_by_side.png`.

## Not verified
- Not on Windows, macOS or the PC GPU.

## Next
- The profile-page thread should know `book.rs` `sprite` now calls the shared function.
