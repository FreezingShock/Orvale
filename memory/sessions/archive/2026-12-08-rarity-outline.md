# Session: rarity outline mockups (8 Dec 2026)

## Made
- Rarity is now drawn by one painter, `paint_rarity` in `crates/terrane_app/src/hud/hotbar.rs`, called from the shared
  `paint_cell`. The slot's own bevel and lined border are no longer recoloured by the rarity.
- Six treatments: `Halo`, `Glow`, `Tint`, `Corners`, `Strip`, `InnerRing` (the old look, kept as the baseline).
  `RARITY_LOOK` is the switch. It is set to `Halo` as a placeholder until Nate picks.
- Capture presets `hud_rarity_<surface>_<look>` (18 shots) with `hud::rarity_demo` (one item per rarity, Common to
  Divine; Mythic and Divine are armour tiers 6 and 7). Documented in `docs/REFERENCE.md`.
- The hotbar's rarity edge used to show only on the selected key (`edge_alpha`). The mockup captures show it on every
  key. The game still shows it only on the selected key: Nate has to say whether every key should show it.
- Sheets: `/mnt/project-files/rarity-outline/sheet_hotbar.png`, `sheet_pack.png`, `sheet_creative.png`; raw shots in `raw/`.

## Verified (and how)
- `cargo build --release -p orvale_game --locked` passes (Linux). `cargo test --release -p terrane_app`: 248 passed.
- `cargo fmt --all -- --check` passes; `sh tools/check_drift.sh --strict` passes, same as main.
- All 18 captures ran under Xvfb with Mesa lavapipe and were looked at: the hotbar, Pack and creative rows show each
  treatment and all rarities.

## Not verified
- Not seen on Nate's PC GPU. Captures are headless software rendering, so the GPU check is still pending.
- Not seen on the Mac build (CI builds it, nothing run there).
- The Pack's halo and glow nearly touch neighbours (the Pack gap is small). Not fixed.
- The corner brackets overlap the key number at top left. Not fixed.

## Next
- Nate picks one treatment. Then set `RARITY_LOOK`, delete the `InnerRing` path or keep it as a debug look, and
  decide whether the hotbar shows rarity on every key.
