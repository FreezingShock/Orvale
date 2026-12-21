# Greenhouse reads as glass, orchard fruit hangs (21 Dec 2026)

## Made
- Greenhouse: polished diorite frame and stairs, glass up to the eave (the dark log band is gone), glazing bars up the
  roof over each post. The kit's `Gable` was not used: there is no glass stair material, so it cannot glaze a roof.
- Orchard: fruit is now a hanging model under the crown (`apple_hang`/`pear_hang`), leaving a stalk (`*_stem`) that bears
  again. The four fruiting and bare leaf blocks are gone. In the Garden a hit picks like a right click, and a stalk cannot
  be broken (without this a broken fruit came back at once, so fruit was endless).
- Scripted input: `tick skip <n>` jumps the growth clock, and `TERRANE_CAPTURE_DIM` now also applies to `TERRANE_INPUT`.
  `docs/workflow/input-scripts/orchard_shake_regrow.input`.

## Verified
- Core tests pass. The input script passes all five checks on lavapipe (right click, regrowth, hit, stalk stays).
- Both sites captured with `tools/snap_site.sh` and `tools/snap.sh`, interior included.

## Not verified
- Real GPU look. The bag count after a pick (the fruit goes to its sack; the +1 toast was seen).

## Next
- Click lesson again: a scripted `click` needs `mouse move`, `wait 3`, `mouse down`, `mouse up` on a software GPU.
