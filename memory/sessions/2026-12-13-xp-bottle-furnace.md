# XP bottle and furnace XP

## Made
- `orvale:xp_bottle` "Experience Bottle" (Rare, Gems family), art `item_forge::flask` (clear glass, glowing mint
  liquid, cork). Right-click shatters it up to 4 blocks ahead: 6-12 XP of orbs and a glass puff. Hostile kills drop
  one about 1 in 12.
- Furnace XP: each finished item adds `xp::Source::Smelt` to `Smelting::xp` (saved as an optional 8th word on the
  furnace line); the open furnace releases it as orbs once its output slot is emptied.
- `hud_xp` preset puts 16 bottles in hotbar key 9.

## Verified (and how)
- `cargo test -p orvale_core`, boundary test, `cargo check -p orvale_game`; headless capture of the icon
  (/mnt/project-files/xp-system/xp_bottle_icon.png).

## Not verified
- Bottle throw and furnace release not seen running. Breeding and fishing do not exist yet, so they give no XP.

## Next
- Anvil repair/combine flow; enchanting table UI feel.
