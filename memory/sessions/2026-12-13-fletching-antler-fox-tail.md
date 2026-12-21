# 13 Dec 2026: fletching, flint, Stag Charm, Fox Tail Charm

## Made
Feather, Flint, Fox Tail; the new Arrow recipe; 16 tipped arrows (`bow::ARROWS`, `Arrow::kind`, per-kind pickup and trail); Stag Charm and Fox Tail Charm talismans with models; feather shed by startled birds; flint from gravel; fox tail drop. Doc: docs/game/BOWS.md.

## Verified (and how)
`cargo test -p orvale_core` passes (1005) and `cargo check -p orvale_game` compiles, on Linux.

## Not verified
Nothing was seen running: the item and talisman models, the feather drop from birds, tipped arrow colours in flight and the pickup of mixed kinds all need a GPU look.

## Next
Switch Swift Feather family recipes from wool to Feather once #1290 merges. Tipped arrow effects, banner trim from the tail, bone and leather uses.
