# Session: hotbar overhaul (6 Dec 2026)

## Made
- New `crates/terrane_app/src/hud/hotbar.rs`: the hotbar's motion and cell drawing, with no game names (CI's
  boundary guard requires that for engine crates). The bag-aware bar (`show_hotbar`, `hotbar_under`) stays in `hud/mod.rs`. Cells are code-drawn sharp beveled plates
  (lined border, lit top edge, gold corner ticks on the selection, rarity border kept). The back panel is the glass
  style (`liquid::reserve` + `sheet_at`), with the sharp plate as fallback when glass is off.
- Motion, all from `terrane_ui::motion`: the selection is one damped spring (`motion::spring`, damping ratio about 0.74)
  on a continuous slide position, so number keys, scroll steps and jumps glide with a hair of overshoot. Each cell lifts
  by how close the slide is to it. A gold frame slides between cells and is drawn last. Hover is a per-cell spring.
  State is a fixed array (no per-frame allocation).
- `paint_cell` is reusable for any slot strip. The Pack still draws with `paint_slot_scaled`, unchanged.
- Held-item title (`hud/item_title.rs`): the rise eases out (`motion::out_cubic`), DROP 6 to 10 points, and gold accent
  rules sit either side of the name (new `Look::accent`, set in `app/chat_keys.rs`).
- Under-glass hotbar (Pack open) now takes the live motion state (`hotbar_under` gets `&Motion`).
- Capture presets: `hud_hotbar_slide` (selection on key 6, frame held at slide 2.4) and `hud_title_rise` (title held at
  0.45). `capture_pose` in hotbar.rs and a hold hook on `ItemTitle` drive them.
- Old hotbar functions (`hotbar`, `hotbar_under`, `paint_slot_plain`) replaced in `hud/mod.rs`.
- CI failure on the first push: `core-tests` boundary guard. `hotbar.rs` named the game (a doc word and the
  `orvale_core` imports). Fixed by moving the bag-aware code to `hud/mod.rs` (already a listed break) and giving
  `hotbar.rs` a palette and a closure. No new entry in `KNOWN_BREAKS`.
- Follow-up from Nate's comments: wider padding (slot gap 10, back panel pad 18 sideways and 10 up and down). The hover
  rise is gone (`HOVER_RISE` 0): hover only brightens. `BAR_LIFT` stays 12 so the chat stack keeps clear of the bar.
- `hotbar_draw_bench` (ignored test): about 0.02 ms of egui work and 0.03 ms of tessellation a frame on the test box.
  The earlier module doc claimed no allocation, which was not checked; it now states the bench result.

## Verified (and how)
- `cargo fmt --all -- --check` clean.
- `cargo test --release -p terrane_app --no-default-features`: 171 passed, 0 failed (includes new hotbar tests: landing,
  overshoot bound, lit weights, held pose, hover settle, NaN clock).
- Built `orvale_game` on Linux (Ubuntu, ALSA headers installed).
- Headless captures on Xvfb with Mesa lavapipe (software Vulkan), seed 7, saved to /mnt/project-files/hotbar/:
  hud_hotbar.png (rest), hud_hotbar_slide.png (mid-move), hud_title_rise.png (title mid-rise), plus a zoom of the bar.
  Read them: bevels, glass back panel, gold selection and the sliding frame all show.

## Not verified
- Not seen on a real GPU. Glass blur is software-rendered here, so the glass look is judged roughly only.
- Not built or run on Windows or Mac. CI is the first check there.
- Real motion (springs over frames, scroll and number keys) not watched live. Only the held mid-move poses were captured.
- Hover lift only shows while the Pack is open (the hotbar is a drop target then), so no capture of hover.
- Pack and Hearthbook slots still use the old drawing, by design.
- The selected key number is now a gold blend (it was pale yellow): a small visible change in the captures.
- A first push failed `chat::bench::the_box_never_touches_the_hotbar_at_common_sizes` (the taller bar). Fixed by restoring
  `BAR_LIFT` to 12. Final run: 171 passed, 0 failed.

## Next
- PC run after merge (coordinator): look at the hotbar in play, the glass tint, and the slide feel while scrolling.
- The Pack overhaul can call `hotbar::paint_cell` for its slots.
