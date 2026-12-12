# Beds and wool: Minecraft rules, Orvale art

Status: Decided (Nathan asked for beds of all colours, sleeping and wool, 12 Dec 2026). Details: docs/game/BEDS.md.

- Beds follow Minecraft's rules: two cells (foot clicked, head in the look direction), both halves break together with
  one drop, sleep only at night, too-far and obstructed refusals, any use sets the respawn point, sleep skips to morning.
- One block id per state like doors: 16 colours x 4 facings x 2 halves = 128 ids, appended after 16 wool ids.
- Sleep is client-side (single player): about 3 s lying, then a fade to blue-purple and a jump to the first morning step;
  moving gets up early with no skip. Wake beside the head half, facing away from the bed, level.
- Wool fibre (`orvale:wool`) drops from bushes one in three until sheep exist. Colours come from pigments in the recipe
  (no dye items yet). Beds take oak-style "plank" only, like the other plank recipes.
- Respawn bed lives in `saves/seed_<n>/bed.txt`, separate from player.sav, so no save version bump.
- Engine fix found on the way: the mesher read 8 bits of the 16-bit block id, so every id above 255 drew with the art of
  id - 256 (wool looked like logs). Fixed in terrane_app mesh.rs with a test.
