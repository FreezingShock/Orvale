# Dimension sky: golden-hour cloud sea (18 Dec 2026)
## Made
- A "realm sky" any dimension can have (`orvale_core::sky_look::realm(id)`; the Garden is the first): fixed golden-hour sun 12 degrees up and ahead of the arrival view, honey-and-rose gradient, golden fog, and a raymarched sea of fluffy cumulus all around and below the island (`atmosphere.wgsl`: `realm_sky`, `deck_density`, `realm_deck`, `realm_sky_full`).
- Whole sun: bigger, soft-edged disc, bright core, corona; it stands clear of the horizon so no terrain cuts it in half.
- Sky, fog, water reflections and ambient/sun colour all read the same `realm_sky`, so they agree. Geometry under the cloud tops fades into cloud colour.
- No new uniform: `Globals.look.z` is 1 in a realm, `look.w` the cloud-top height (104). `app/sky.rs` `Sky.realm`, set in `sky_step` from `travel_dimension()`; snaps on arrival and on the way home. The engine names no game; the game supplies the numbers.
- Cloud cache path (`cloud_cache.wgsl`) and the full-res `sky_full` both draw the sea per pixel (it depends on the eye position, so it is not cached).
## Verified
- `cargo test -p orvale_core sky_look`, terrane_app shader validation tests and `globals_match_the_shader_struct` pass; release build ok.
- Walked into the Garden headless (lavapipe) and looked at six views: /mnt/project-files/dimension-sky/. Script `docs/workflow/input-scripts/garden_sky.input`. The cloud look was tuned in a CPU port first (cpu_preview_cloud_sea.png).
## Not verified
- Not seen on a real GPU. Cost of the sea (24 steps + 2 light taps per hit step, only on empty-sky pixels) is not benched; the main world is unchanged (branch is off). Needs a PC GPU time check in the Garden.
- Fog may read heavy on the far island; tune `tint[3]` (1.7) in `sky_look::realm`. Weather and time commands do nothing in the Garden (fixed sky by design).
## Next
- Bench on the PC (TERRANE_GPU_TIME) in the Garden; a second dimension would add its own `realm` arm.

## Follow-up: night and seasons (same day)
- The realm sun now follows the world clock: it holds its golden spot while the world's sun is up, sinks through its own sunset as that sun sets, and night, moon, stars and aurora come as everywhere (`Sky::uniforms`, `sky_color` blends `sky_color_world` by `daylight()`). `/time` works in the Garden again.
- Seasons tint the realm sky (peach and cherry-rose, honey and clear blue, deep amber, pearl and lilac) and the cloud tones (`realm_sky`, `realm_deck`). Moonlit sea: indigo shade, pale silver-blue tops, the full moon lifts it.
- Verified headless: night in all four seasons, winter dusk, arrival at night. Seasons differ gently at noon by design. Not on a real GPU; the Garden island itself is dark and blue at night (moon-only light), lanterns carry the warmth.
