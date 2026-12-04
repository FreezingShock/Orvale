# 2026-12-04: props upload hitch

Changed
- terrane_props: each chunk now has ONE instance buffer (full list, then far subset, far drawn from a byte offset) instead of two.
- terrane_props: `queue_chunk` + `pump(device, budget)`; the app queues `Msg::Props` and uploads on a 1.5 ms per-frame budget (always at least one chunk). `remove_chunk`/`clear` drop queued entries.
- capture: `plants_meadow` raised to y 133, pitch -0.7 so it no longer sits in the canopy.

Verified: cargo test (terrane_core, orvale, terrane_props, terrane_app) passes; release build ok; plants_meadow captured under lavapipe and shows plants.
Not verified: the frame-time effect. No GPU here; the PC must rerun the plant presets and compare p99/max (was 215/250 ms).
Stippled horizon: props have no dither or far fade in their shader; the stipple is the #142-style dithered LOD crossfade of terrain, not the props.
