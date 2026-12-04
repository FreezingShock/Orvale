# S3: ground plants come from the game

## Made
- `terrane_core/src/content.rs`: `PlantContent` trait (candidates for one finest chunk).
- `crates/orvale/src/ground.rs`: `GroundPlants` implements it; `PLANTS` static; sprite index moved here from `mesher.rs`.
- `terrane_app/src/mesher.rs`: no `orvale` name; takes `&dyn PlantContent` in `build`. `worker.rs` passes `orvale::ground::PLANTS`.
- `gencache`: `fine.rs` added to `SOURCES` (content.rs now imports `fine::Prop`, so `fine` is reached from the generator).
- Boundary guard: `mesher.rs` off `KNOWN_BREAKS`.
- Decision file: S3 done, and the S2 sketch (small moves, one module per PR).

## Verified
- `cargo fmt --all -- --check`: clean.
- `cargo test --release -p terrane_core` (all binaries), `cargo test --release -p orvale`, the boundary guard: pass.
- `cargo build --release -p terrane_app -p orvale_launcher`: builds (Linux).
- Digests (seeds 7, 2026, 1): unchanged from the new baseline (`5dc541ee561c63fc`, `34de49f0c5a1376a`, `4421469debf37ec2`).
  The digest covers blocks only, not plants, so it does not check the plant output.

## Not verified
- Plant output is not compared before and after. The change calls the same `placement::chunk_props` with the same
  arguments (`cols.as_slice()` is the same slice `&cols` was), so the output should match. A props digest would
  confirm it; not added here.
- Not seen running. Check the grass and flowers on the PC capture (`meadow`/`plants` presets).
