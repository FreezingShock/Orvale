# Village: wheat no longer on paths

## Why it happened
- The road generator never places Wheat. Roads use Path, Dirt, Gravel, Cobble and Stone (`path_core`).
- Two placements of ours put Wheat on paving, and I added one of them in #239:
  - The planter's band of flowers, five blocks from the cairn, sat on the cobbled plaza (Wheat at 50 per cent of its cells). Added in #239.
  - The flower beds at (12 to 13, 13 to 15) and (-18 to -16, 13 to 14) overlapped the south-east and south-west roads, and had a Wheat cell in 25 per cent. The beds were already on main before #239.
- Field furrows are the only Wheat on purpose. They sit on tilled Dirt.
- Engine note, not the village: `terrane_core/src/terrain.rs` uses Wheat as the straw ground of desert and steppe biomes. That is outside the village and was not changed.

## Made
- `crates/orvale/src/village.rs`: the planter band is Rose only. Flower beds are Rose only and skip road cells (new `on_road`: a road's core or gravel verge).
- `crates/orvale/tests/village.rs`: `wheat_only_grows_on_furrows` checks that every Wheat block above ground sits on Dirt (a furrow), for four seeds.

## Verified
- Before the fix, a scan over (-40..40)² for seeds 7, 2026, 1 and 99 found Wheat on Cobble (planter), Gravel and Path (flower beds) at dy 1. The scan was a temporary test and is deleted.
- `cargo test --release -p orvale --test village`: 6 pass, including the new test.
- `cargo test --release -p orvale`: lib 158 pass.
- `cargo fmt --all -- --check`: clean.
- Digests after this fix: seed 7 `57fa53fabaffd444`, seed 2026 `3384f9a45e297cf5`, seed 1 `469304a2a23ba31c`.
- Re-captured `spawn` and `village_aerial` (Xvfb, software renderer, seed 7): the planter is roses, and the beds are off the roads.

## Not verified
- Not seen on the PC's GPU. The software renderer only.
- Windows and macOS builds are not checked here; CI is the check.
