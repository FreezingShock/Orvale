# Screen-space god rays replace the light-shaft props

Status: Decided (9 Dec 2026). Supersedes the 4 Dec light-shaft decision for the shafts.

**Decided:** the sun's rays are one fullscreen additive pass (`godrays.rs`, `godrays.wgsl`) after the water and before the
hand and HUD. It marches from each pixel toward the sun's screen position and counts samples that see open sky (depth at
the far plane). Trees and terrain block the march, so shafts come through gaps. Underwater the pass draws radial streaks
with no depth test. Quality comes from `TERRANE_GODRAYS` (`off`, `low` 16 samples, `high` 32 samples, default).

**Why:** the old shafts were 12 quads per water chunk, so a big ocean meant hundreds of meshes and draws. The pass cost
does not depend on the ocean size. It also follows the camera and the sun, and it can be turned off as one switch.

**Removed:** `shaft_vertices`, `ShaftVertex`, the shaft pipeline and buffers in `water.rs`, `vs_shaft`/`fs_shaft` in
`water.wgsl`, the sky's `sun_shafts` and `cloud_occ` in `atmosphere.wgsl`, and the `TERRANE_SHAFTS` toggle.

**Clouds (follow-up, same day):** each sky sample of the march also takes the cloud cover along its view direction
(`cloud_cover` in godrays.wgsl, a copy of the old cheap slab test), so clouds break up the shafts at their edges.
Underwater the streaks are replaced by animated caustic bands along the sun's screen direction.

**Unverified:** the look is tuned on lavapipe captures only (no GPU here). Cost is not measured on a GPU yet.
