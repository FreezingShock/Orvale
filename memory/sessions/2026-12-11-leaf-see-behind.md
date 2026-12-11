# Blocks and leaves visible behind leaves (11 Dec 2026)

## Made
- terrane_core mesh: a solid face next to a leaf is drawn (leaves count as open), so ground and trunks show through
  leaf holes. Test `leaf_beside_stone_still_draws_its_face` now expects the stone face.
- worker.rs: Fancy (quality 3) builds inner leaf faces again (leaf faces next to a leaf, near the crown surface),
  plain planes with holes and no cards, so a crown has an inside.

## Verified
- cargo test terrane_core; headless leaves_close/30 vs main: trunk and ground now show through (sheets
  bushy-leaves/sheet/*_behind.png).

## Not verified
- PC cost: more solid faces under/inside crowns plus inner leaf faces on Fancy.
