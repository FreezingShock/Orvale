# Session: hotbar overhaul (6 Dec 2026)

## Made
- New `crates/terrane_app/src/hud/hotbar.rs`: the hotbar's drawing and motion. Cells are code-drawn sharp beveled plates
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
- Old hotbar functions (`hotbar`, `hotbar_under`, `paint_slot_plain`) removed from `hud/mod.rs`.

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

## Next
- PC run after merge (coordinator): look at the hotbar in play, the glass tint, and the slide feel while scrolling.
- The Pack overhaul can call `hotbar::paint_cell` for its slots.
