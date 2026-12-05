# Button line at the hub (4 Dec 2026)

## Made
- `orvale::buttons`: skills, stats, attributes, base buttons, ledger, the shared 0.25 s `Presser`, `Inputs`.
- `buttons::layout`: pad paving and plinths (generated through `village`), plate and aim tests.
- `buttons::look`: six fine-voxel models, idle bob and turn, press squash, flash and plate sink.
- `buttons::save`: per-seed ledger file.
- App glue in `character.rs`: input gathering, effects (motes, floating text), Stats panel, drawing, saving.
- Right-click on a button presses instead of placing. Right button release tracked for holds.
- Spawn content's cache hash now includes `buttons/layout.rs`, so layout changes clear the chunk cache.
- Capture presets `button_line`, `button_close` (Farming mid-press with popup and panel), `button_plaza`.

## Verified (and how)
- `cargo test -p orvale` (22 button tests, incl. every input mix, stalls, low fps, clock reset), `-p terrane_core`
  (boundaries), `-p terrane_app`: all pass. Clippy clean for the new code.
- Headless Linux captures (xvfb, software Vulkan) of the three presets, checked by eye.

## Not verified
- Not seen on a real GPU yet, and not played with real input (clicking, holding, standing).
- Load cost not benched: the pad adds two range checks per village block call; `bench` does not run the village.

## Next
- GPU check through the Mac thread. Hearthbook Skills page reading button XP. Press sound. Upgrade tiers.
