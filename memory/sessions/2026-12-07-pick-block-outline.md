# Session: creative pick-block and the target outline (7 Dec 2026)

## Made
- Middle-click pick-block in Creative. The aimed block goes into the selected hotbar slot if it is empty, else the
  first empty hotbar slot, and that slot is selected. A block already in the hotbar is selected, not copied. With no
  free slot, nothing changes. Survival and Adventure do nothing. A lantern in any state picks the base lantern item.
  Code: `orvale_core::gameplay::inventory::pick_block` (unit tests in `pick_tests`), handler `on_pick_block` in
  `app/input.rs`.
- Rebindable: new action `pick_block` (default `MouseMiddle`), appended last in `KEY_ACTIONS`/`DEFAULT_KEYS` so
  old settings files keep their binds. Shown under Controls, Gameplay: "Pick block (Creative): middle click".
- Outline: was a 1 px cream line list. On pale ground (the plaza, snow, sand) it nearly vanished. Now the outline is
  rebuilt each frame as quads sized in screen pixels for the eye's distance: a 2 px cream line over a dark
  blue-purple halo (`OUTLINE_HALO`, never black). Code: `Gpu::build_outline` in `render/mod.rs`, pipelines in
  `render/setup.rs`, draw order in `render/draw.rs`, `fs_outline_halo` in `shader.wgsl`.
- TERRANE_INPUT: `docs/workflow/input-scripts/pick_block.input` (8 checks, all pass on Linux). New script lines:
  `click`/`mouse` `middle`, `expect held <item>`, `expect aimed <name>`. The `log` line now shows the mode and aimed name.

## Verified (and how)
- `cargo test -p orvale_core`: 532 pass (includes the new pick tests). `cargo test -p terrane_app --lib`: all pass except
  `hud::pack::tests::the_pack_clears_the_hotbar_at_common_sizes`, which also fails on origin/main (adcb21d), so it is not from this PR.
- `cargo fmt --all -- --check`: clean.
- Linux headless (xvfb, debug build): `TERRANE_CAPTURE=preset:fps_aim,edit_break,edit_place,stand_plaza`. The outline
  shows as a dark-haloed cream line on pale paving and round the aimed block's edges, and is hidden only where a
  trunk stands in front of it. Images in /mnt/project-files/pick-block/.
- `TERRANE_INPUT=docs/workflow/input-scripts/pick_block.input`: report in /mnt/project-files/pick-block/pick_block_report.txt, 8 PASS, exit 0.

## Not verified
- GPU (PC or Mac) render of the new outline. Headless Linux is software GL; the PC run after merge must check it.
- The lantern outline. The script does not stand next to a lantern. The lantern uses the model bounds from
  `model::info(id)`, same as before.
- Windows and macOS builds: not run here (Linux only). CI's app-windows and app-macos checks are the first run.
- Whether this is the only reason the outline was ever missing. The depth test was checked by arithmetic, not by a
  repro: the 0.004 block grow is about 180 times the Depth32 resolution at 6 blocks (reach), so depth is not the
  cause. A missing outline I could reproduce was the pale-ground case only.
- Third-person views: the outline follows the player's aim, not the camera, as before.

## Next
- PC GPU check after merge: outline on grass, paving, snow and a lantern; `pick_block.input` with TERRANE_INPUT only
  when Nate's game is closed (his settings file).
- If the lantern outline is still wrong, add a lantern step to the script.
