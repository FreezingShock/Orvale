# Drop outline: hash set for cell membership (superseded by #262)

Status: no code change shipped. Main already has the same fix from #262 ("Drops overhaul: tight rims, culling,
merging"), which replaced `outline_boxes` with a set-based version. PR 265 was in conflict with it, so its code was
dropped in favour of main's file. This log stays as the measurement of the pre-#262 code.

Thread: "Speed up launch, menus and play" (performance audit, second PR). Start: main after #263.

## Made (pre-#262 measurement; the change itself is on main via #262)
- `hud/model.rs` `outline_boxes`: the coarse-grid cells were found with `Vec::contains`, a linear scan per cell,
  and the outside-face masks did the same for six neighbours per cell. That is quadratic in the number of
  cells, and it ran every frame for every dropped item (`draw_drop`). Membership now uses a `HashSet`.
  The `cells` Vec keeps its insertion order, so the output (boxes and masks) is the same order as before.

## Verified
- Output digest (FNV over `{:?}` of the boxes and masks) identical before and after for `grass_tuft` (142 boxes,
  80c05d8ede2da433), `oak_log` (f1ae9191da71198d) and `stone` (683b2240f55297ea). The check was a temporary test,
  removed before the commit.
- Time per `outline_boxes` call, `grass_tuft`, Linux box (4 cores, not the PC), 200 calls: 43.3 us to 23.2 us.
  Single run, so treat it as roughly 2x, not exact.
- `cargo test --release -p terrane_app`: 120 pass, 2 ignored. `cargo fmt --all -- --check` clean.

## Not verified
- Not seen running. No window, no capture, no frame log. The per-frame saving depends on how many drops are in view,
  and that has not been counted in a run.
- Windows and macOS builds: CI.

## Not done here (next)
- `draw_drop` and `draw_held` still rebuild the item's look, boxes and outline every frame. Caching those per item
  needs a key that covers the whole look (gear looks may depend on more than the item id), so it is not done yet.
- `Frame::boxes` expands each box into vertices every frame. The model's local geometry could be cached.
