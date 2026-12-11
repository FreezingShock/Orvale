# 2026-12-08 Water and glass follow the reveal gate

## Made
- `Pool::chunk_gate`: hidden state and rise for a chunk's water or glass (own entry, else the ground below in the column, else shown).
- `water::Renderer::draw` and `glass::Pass::draw` skip hidden chunks and draw with the instance code; `vs_surface` and `vs_glass` apply the rise.
- Unit test `water_and_glass_follow_the_ground_they_sit_on`. Audit page `docs/audits/AUDIT_RENDER_2026-12-08.md`.

## Verified (and how)
- `cargo test --release -p terrane_app`: 262 passed.
- Teleport script on seed 7 under lavapipe, before and after: the cyan sheet is gone during load, the settled frame is the same.

## Not verified
- Real GPU (PC or Mac). Water-only chunk gating (follows the chunk below, up to 4 down) was not seen in a capture. Headless run is about 4 fps.

## Next
- Double blend during level swaps (audit item 2), upload shaping after teleports (item 3), then a PC check of `stream_teleport` and `stream_fly_up`.
