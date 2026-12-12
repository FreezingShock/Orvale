# Forest floor only in forests (12 Dec 2026)

## Made
- `terrain.rs` cover pick: forest floor now needs biome Forest, Autumn or PineForest, tree density >= 0.5 (was 0.35, which hit meadow groves, marsh, banks), and no spawn zone/landmark within 24 blocks.
- Edge is a per-column dither on the patch field (speckled, deterministic); Autumn uses a higher bar (about half the coverage).

## Verified (and how)
- `cargo test -p terrane_core --lib`: 325 passed.

## Not verified
- Not seen running: no capture, no coverage measurement. Check village_aerial, plaza, shadow_close, plants_autumn on the PC GPU check.

## Next
- If autumn still reads too brown, raise the Autumn bar (0.52) in the cover pick.
