# Session: seed switch, per-chunk rise (C)

## Made
- `pool.rs`: chunks that arrive within `ASSEMBLE_WINDOW` (12 s) of a seed switch start 24 blocks up and settle over
  0.9 s (`rise_at`, ease out cubic). The rise is packed into the record and draw instance (`instance_code`: lod in
  bits 0-3, rise 0-255 in bits 4+). `Pool::advance` ages the chunks and rewrites only the record's lod word.
- `shader.wgsl`: `vs_main` offsets each vertex up by the decoded rise, so lighting follows the position. Shadows
  still use the settled position.
- `app/mod.rs`, `render/mod.rs`, `app/frame.rs`: `TERRANE_SWITCH=assemble` starts the window at a seed switch and
  turns the ring reveal off. Default is unchanged (ring reveal, no rise).
- Tests: `rise_at` curve and `instance_code` round trip (pool.rs).

## Verified (and how)
- Game builds on Linux (`cargo build --release -p orvale_game --locked`).
- `cargo test --release -p terrane_app --lib pool`: 8 pass.
- The shader compiles in the headless run (after moving the `@vertex` attribute back onto `vs_main`).

## Not verified
- The rise itself is NOT seen. Headless shots after the switch show no terrain, for seed 2026 both by switching and
  by a fresh launch at the same pose, so the view is not usable yet. Needs a pose where seed 2026 has terrain, or a
  timed shot within 0.9 s of a chunk's arrival.
- Props and water do not rise with the chunk. The seabed and plants may appear ahead of their chunk.
- Behaviour on the GPU cull path (records rewritten per frame) is checked only by reading the code.

## Next
- Find a seed 2026 pose with terrain, then shoot during the window on the PC.
- Measure the per-frame cost of the record writes during assembly.
