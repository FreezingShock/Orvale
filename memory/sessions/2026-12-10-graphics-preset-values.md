# Session: retune graphics preset values from PC bisect runs (10 Dec 2026)

## Made
- `Preset::values`: Medium clouds High to Low, High render distance 8 to 10. Blurbs updated. Module doc now says where
  the numbers come from. Tests updated (Medium equals the Mac default; High over Medium changes four settings; the 3060 Ti
  test uses the forest-view floors 93 and 73).
- `Settings::default()` cloud_quality is 1 on every platform (was 2 on Windows and Linux), so a fresh install reads as Medium.
- Decision `memory/decisions/2026-12-10-graphics-preset-values.md`.

## Verified (and how)
- `cargo test --release -p orvale_core graphics_preset` (12 pass) on Linux.
- The design rests on the PC thread's runs: repeats of the old presets, and Medium with one setting changed at a time
  (2 runs each). Their numbers are in the decision. I did not run any of it myself.

## Not verified
- The new Medium and High were not run as presets; their fps (about 94 and 73 to 77 in the forest view) are read from the
  one-change runs and the earlier High at view 10 run. GPU check pending: one run of the launcher's Test this PC.
- Load time and memory at render distance 10 (the test measures settled frames only).
- Mac, and any weaker GPU.

## Next
- PC: run Test this PC once and read `graphics_bench.txt` (expect Medium recommended).
- Check streaming and memory of High (view 10) with the load log; decide whether High stays at 10.
- Nate: whether the Windows and Linux default clouds should stay Low (changed here on the coordinator's call).
