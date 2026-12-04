# Chat box clear of the hotbar (4 Dec 2026)

**Asked by:** Nate, via the coordinator, with a screenshot from his Mac: the open chat box at bottom left ran over the hotbar and covered slot 1 and its count (32).

## What changed

- `crates/terrane_app/src/hud/mod.rs`: `BAR_SLOT`, `BAR_GAP`, `BAR_LIFT` are the one source for the bar's size and lift (the two draw functions read them). `hotbar_rect(screen)` gives the bar's footprint.
- `crates/terrane_app/src/chat.rs`: `rest_rect` puts the box beside the bar (its width is the room left, capped at 600), or above the bar when the room is under 300 points. `stack_width` gives the lines and suggestions the full chat width, since they sit above the bar's top edge. Four tests check the layout at eleven window sizes, including the Mac logical sizes.
- `crates/terrane_app/src/app/chat_keys.rs`, `crates/terrane_app/src/capture.rs`: a `hud_chat_box` capture preset (the chat over the HUD). Captures hide the HUD for any preset not starting with `hud_` (`app/frame.rs`), so the old `chat_box` shot never showed the hotbar.
- `TERRANE_CAPTURE_SIZE`: my version was dropped in the merge with main, which already had `size_from_env` (capture.rs) doing the same job. Main's version is what ships.
- `hud_chat_box` sits in main's new HUD spot (z -14, the open paving), beside the hotbar.
- `docs/REFERENCE.md`: the preset row. The size row is main's.

## Verified

- `cargo test -p terrane_app`: 115 pass after merging main, 4 of them new. `cargo test -p terrane_core --test boundaries` passes. `cargo fmt --all -- --check` passes.
- Headless captures with `TERRANE_CAPTURE=preset:hud_chat_box` at 1440x900, 1280x800, 1512x982, 1024x768 and 1920x1080, run under Xvfb with the lavapipe software Vulkan driver. At 1440x900 the box ends at 432pt and slot 1 starts at 444pt. At 1024x768 the box sits above the bar.
- An earlier pass put the lines at the box's width. At 1440x900 that squeezed `/gamemode adventure` into its own description, so the lines and suggestions were given the full width again. The recapture shows the rows clean.

## Not verified

- The Mac itself. The captures are at 1x, so Retina pixel density is not reproduced. The layout is in points, so the positions should match Nate's screen, but that is not seen.
- The PC GPU. Lavapipe is software Vulkan, so a GPU-only difference would not show here.
- Spectator mode hides the hotbar, but the box still keeps clear of its space. The box is a little narrower than it could be there. Left as is.
- The Pack open with the chat open at the same time. The Pack's glass frame reaches 8 points past the bar, which the 12 point clear gap covers, but that combination was not captured.
