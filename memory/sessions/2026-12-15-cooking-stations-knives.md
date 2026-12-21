# Cooking stations and knives (15 Dec 2026)

## Made
- `orvale_core/src/cooking.rs`: one `STATIONS` table (blast furnace, smoker, cutting board; each has a `job` string for the later function) and 12 block ids (4 facings each), appended last of all in `blocks::DEFS`. Blast furnace and smoker are cubes whose front (`Art::front`, the furnace mouth) turns to the player; the cutting board is a fine-voxel model (handle toward the player). Placement reuses the furnace/barrel branch in `terrane_app/src/worker.rs`.
- Iron, gold and diamond knives: materials like the shears (`orvale:iron_knife` ...), forge look in `item_forge::knife`, rarity, recipes (ingot or diamond + stick + plank), creative order. No use yet.
- Recipes: cutting board 2 plank + stick; smoker 6 plank + furnace; blast furnace furnace + 5 iron ingots + 3 stone. Creative entries after the furnace.

## Verified
- `cargo test -p orvale_core` (1124), `-p terrane_core` (375) and the boundary guard pass on Linux.

## Not verified
- `terrane_app` and `orvale_game` did not build here (no ALSA dev headers), so the worker.rs placement edit is uncompiled; CI will compile it.
- Nothing seen on screen: block art, cutting board model and knife icons are unchecked. Needs a capture or GPU check.
- Blast furnace and smoker reuse the furnace mouth pattern in their own colours; no lit state yet.

## Next
- Give each station a function (smoker/blast furnace open the furnace menu with fast cooking; knife + board cut food). Hook through `cooking::STATIONS`.
