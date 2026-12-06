# Night sky seams and star pops (6 Dec 2026)

## Made
- Galaxy band seam: the band's noise was sampled at `atan2` longitude. atan2 jumps by 2 pi across its cut, so the
  galaxy and its dust showed a hard meridian edge. The noise is now sampled 3D on a circle (cos, sin of lon) and the
  core glow uses `cos(lon - 1.2)`. Continuous all the way round. (`crates/terrane_app/src/atmosphere.wgsl`, `stars()`)
- Star cut-off at cell walls: `star_layer` only summed the star in its own cell, so a star whose glow crossed a lattice
  wall was clipped along a straight line. It now sums the cell and the 7 neighbours toward the nearer side.
- Capture preset `night_seam` (`capture.rs`, `app/sky.rs`): night (season 2, day 4, hour 23), looking north-up at pitch 0.9.
- Only the sky shader changed. Look (palette, density, brightness) is meant to stay the same; the galaxy noise is now
  3D, so its exact pattern differs slightly.

## Verified (and how)
- `cargo test -p terrane_core`: pass.
- `cargo test -p terrane_app`: 163 passed, 3 ignored (includes the naga parse and validate tests for water.wgsl and
  shader.wgsl with the atmosphere prepended).
- Linux container: installed libasound2-dev to build the app crate.

## Not verified
- Not seen running. No GPU in this container. The seam fix and the look are unverified until the PC capture.
- Star "regenerating" over time: not reproduced by reading the code. The lattice-wall clipping is fixed, but I have not
  confirmed it is the cause Nate sees. Twinkle phase and the cloud/aurora `clock` still wrap at 10000 s (a one-off pop
  every ~2.8 h of real time). Left alone.
- Perf: star layers now do 8 cell lookups each (was 1), and the galaxy uses 3D noise with 5 octaves. Not benched.

## Next
- PC: before (main) and after (branch) captures of `night_seam`, plus a time sweep, to confirm the seam and the stars.
- If stars still pop in a time sweep, check the clock wrap first.
