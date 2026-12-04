# Hearthbook hub (central game menu)

- Built the hub from Nathan's approved mockup: centred grid with a big Hearth Level slot, every page built out as
  a grid of icon slots, page header icon with tooltip, skill level tracks, 39 outlined and shaded sprites,
  bordered tooltips that unroll, and a slide between pages. M opens it. Doc: `docs/game/HEARTHBOOK.md`.
- Code: `crates/orvale/src/hub/` (data, sprites, tests) and `crates/terrane_app/src/menu/hub.rs` (drawing).
- Verified: `cargo test -p orvale` passes; capture presets for the hub, all 12 pages, a level track and tooltips,
  on Linux lavapipe (not the PC GPU).
- Not verified: the M key live, animations in motion, real-GPU look. Hub icons are 42 px; long names are tight.

## Second pass (same day)
- Hub key is rebindable: `hub` is the 10th key action (default M), shown on the Controls tab.
- HUD button top right: the Hearthbook flame in a raised slot with the key under it.
- Open/close animation (rise, grow, fade; 0.24 s / 0.16 s); Esc, M and Resume play the close before resuming.
- Tooltips follow the cursor and flip near screen edges (captures still pin them beside the slot).
- Headless egui tests in `menu/hub.rs`: every hub tile opens its page and Esc comes back at 1280×720, 1920×1080 and
  1024×768; every page and level track drawn with a pointer sweep; close animation then resume.
- Capture presets `+open<pct>` and `+slide<pct>` pin animation frames.
